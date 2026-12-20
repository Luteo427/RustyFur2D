# Записи 1700001–1701000

[По модулям](README.md) · [Предыдущий том](symbols-1700.md) · [Следующий том](symbols-1702.md)

<a id="sym-1700001"></a>

## boost::multiprecision::backends::cpp_bin_float::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 597 · prototype

```
std::string boost::multiprecision::backends::cpp_bin_float::str(std::streamsize dig,std::ios_base::fmtflags f) const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700089)

<a id="sym-1700002"></a>

## boost::multiprecision::backends::cpp_bin_float::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 599 · function

```
void boost::multiprecision::backends::cpp_bin_float::negate()
```

AST · строки 599–603

```
601 Если (m_exponent != exponent_nan)
602   Записывает в m_sign значение !m_sign
```

<a id="sym-1700003"></a>

## boost::multiprecision::backends::cpp_bin_float::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 605 · function

```
int boost::multiprecision::backends::cpp_bin_float::compare(const cpp_bin_float & o) const
```

AST · строки 605–626

```
607 Если (m_sign != o.m_sign)
608   Возвращает (m_exponent == exponent_zero) && (m_exponent == o.m_exponent) ? 0 : m_sign ? -1 : 1
609 Объявляет — int result;
610 Если (m_exponent == exponent_nan)
611   Возвращает -1
612 Иначе
612   Если (m_exponent != o.m_exponent)
614     Если (m_exponent == exponent_zero)
615       Записывает в result значение -1
616     Иначе
616       Если (o.m_exponent == exponent_zero)
617         Записывает в result значение 1
618       Иначе
619         Записывает в result значение m_exponent > o.m_exponent ? 1 : -1
621   Иначе
622     Записывает в result значение m_data.compare(o.m_data)
623 Если (m_sign)
624   Записывает в result значение -result
625 Возвращает result
```

<a id="sym-1700004"></a>

## boost::multiprecision::backends::cpp_bin_float::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 628 · function

```
int boost::multiprecision::backends::cpp_bin_float::compare(const A & o) const
```

AST · строки 628–633

```
630 Объявляет — cpp_bin_float b;
631 Записывает в b значение o
632 Возвращает compare(b)
```

<a id="sym-1700005"></a>

## boost::multiprecision::backends::cpp_bin_float::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 635 · function

```
rep_type & boost::multiprecision::backends::cpp_bin_float::bits()
```

Границы Ctags · строки 635–635

```
635 Возвращает m_data
```

<a id="sym-1700006"></a>

## boost::multiprecision::backends::cpp_bin_float::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 636 · function

```
const rep_type & boost::multiprecision::backends::cpp_bin_float::bits() const
```

Границы Ctags · строки 636–636

```
636 Возвращает m_data
```

<a id="sym-1700007"></a>

## boost::multiprecision::backends::cpp_bin_float::exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 637 · function

```
exponent_type & boost::multiprecision::backends::cpp_bin_float::exponent()
```

Границы Ctags · строки 637–637

```
637 Возвращает m_exponent
```

<a id="sym-1700008"></a>

## boost::multiprecision::backends::cpp_bin_float::exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 638 · function

```
const exponent_type & boost::multiprecision::backends::cpp_bin_float::exponent() const
```

Границы Ctags · строки 638–638

```
638 Возвращает m_exponent
```

<a id="sym-1700009"></a>

## boost::multiprecision::backends::cpp_bin_float::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 639 · function

```
bool & boost::multiprecision::backends::cpp_bin_float::sign()
```

Границы Ctags · строки 639–639

```
639 Возвращает m_sign
```

<a id="sym-1700010"></a>

## boost::multiprecision::backends::cpp_bin_float::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 640 · function

```
const bool & boost::multiprecision::backends::cpp_bin_float::sign() const
```

Границы Ctags · строки 640–640

```
640 Возвращает m_sign
```

<a id="sym-1700011"></a>

## boost::multiprecision::backends::cpp_bin_float::check_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 641 · function

```
void boost::multiprecision::backends::cpp_bin_float::check_invariants()
```

AST · строки 641–655

```
643 Объявляет — using default_ops::eval_bit_test;
644 Объявляет — using default_ops::eval_is_zero;
645 Если ((m_exponent <= max_exponent) && (m_exponent >= min_exponent))
647   Вызывает BOOST_MP_ASSERT(eval_bit_test(m_data, bit_count - 1))
649 Иначе
651   Вызывает BOOST_MP_ASSERT(m_exponent > max_exponent)
652   Вызывает BOOST_MP_ASSERT(m_exponent <= exponent_nan)
653   Вызывает BOOST_MP_ASSERT(eval_is_zero(m_data))
```

<a id="sym-1700012"></a>

## boost::multiprecision::backends::cpp_bin_float::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 659 · function

```
void boost::multiprecision::backends::cpp_bin_float::serialize(Archive & ar,const unsigned int)
```

AST · строки 659–664

```
661 Операция — ar& boost::make_nvp("data", m_data)
662 Операция — ar& boost::make_nvp("exponent", m_exponent)
663 Операция — ar& boost::make_nvp("sign", m_sign)
```

<a id="sym-1700013"></a>

## boost::multiprecision::backends::exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 688 · prototype

```
res. boost::multiprecision::backends::exponent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1700014"></a>

## boost::multiprecision::backends::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 689 · prototype

```
res. boost::multiprecision::backends::sign()
```

Реализация для этой записи пока не установлена.

<a id="sym-1700015"></a>

## boost::multiprecision::backends::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 690 · prototype

```
res. boost::multiprecision::backends::bits()
```

[Одноимённые определения макроса](macros.md#macro-2267)

<a id="sym-1700016"></a>

## boost::multiprecision::backends::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 698 · prototype

```
res. boost::multiprecision::backends::bits()
```

[Одноимённые определения макроса](macros.md#macro-2267)

Комментарий исходника

```
Must have had cancellation in subtraction,
or be converting from a narrower type, so shift left:
```

<a id="sym-1700017"></a>

## boost::multiprecision::backends::eval_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 719 · prototype

```
boost::multiprecision::backends::eval_increment(arg)
```

Вхождение вызова · строки 719–719

```
719 В теле другой функции вызывается eval_increment(arg). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1700018"></a>

## boost::multiprecision::backends::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 744 · prototype

```
res. boost::multiprecision::backends::bits()
```

[Одноимённые определения макроса](macros.md#macro-2267)

<a id="sym-1700019"></a>

## boost::multiprecision::backends::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 748 · prototype

```
res. boost::multiprecision::backends::bits()
```

[Одноимённые определения макроса](macros.md#macro-2267)

<a id="sym-1700020"></a>

## boost::multiprecision::backends::exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 753 · prototype

```
res. boost::multiprecision::backends::exponent()
```

Комментарий исходника

```
We're keeping zero bits and did not round up, so result is zero:
```

<a id="sym-1700021"></a>

## boost::multiprecision::backends::exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 762 · prototype

```
res. boost::multiprecision::backends::exponent()
```

Комментарий исходника

```
Overflow:
```

<a id="sym-1700022"></a>

## boost::multiprecision::backends::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 763 · prototype

```
res. boost::multiprecision::backends::bits()
```

[Одноимённые определения макроса](macros.md#macro-2267)

<a id="sym-1700023"></a>

## boost::multiprecision::backends::exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 768 · prototype

```
res. boost::multiprecision::backends::exponent()
```

Комментарий исходника

```
Underflow:
```

<a id="sym-1700024"></a>

## boost::multiprecision::backends::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 769 · prototype

```
res. boost::multiprecision::backends::bits()
```

[Одноимённые определения макроса](macros.md#macro-2267)

<a id="sym-1700025"></a>

## boost::multiprecision::backends::do_eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 774 · function

```
void boost::multiprecision::backends::do_eval_add(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const BinFloat2 & a,const BinFloat3 & b)
```

AST · строки 774–853

```
777 Если (a.exponent() < b.exponent())
779   Объявляет — bool s = a.sign();
780   Вызывает do_eval_add(res, b, a)
781   Если (res.sign() != s)
782     Вызывает res.negate()
783   Завершает вызов без значения
786 Объявляет — using default_ops::eval_add;
787 Объявляет — using default_ops::eval_bit_test;
789 Операция — using exponent_type = typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type;
791 Объявляет — typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::double_rep_type dt;
794 Выбор ветви — switch (a.exponent())
796   Ветка BinFloat2::exponent_zero
798     Объявляет — bool s = a.sign();
799     Записывает в res значение b
800     Записывает в res.sign() значение s
801     Завершает вызов без значения
803   Ветка BinFloat2::exponent_infinity
804     Если (b.exponent() == cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan)
805       Записывает в res значение b
806     Иначе
807       Записывает в res значение a
808     Завершает вызов без значения
809   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
810     Записывает в res значение a
811     Завершает вызов без значения
812   Ветка default
813     Выходит из ближайшего цикла или switch — break;
815 Выбор ветви — switch (b.exponent())
817   Ветка BinFloat3::exponent_zero
818     Записывает в res значение a
819     Завершает вызов без значения
820   Ветка BinFloat3::exponent_infinity
821     Записывает в res значение b
822     Если (res.sign())
823       Вызывает res.negate()
824     Завершает вызов без значения
825   Ветка BinFloat3::exponent_nan
826     Записывает в res значение b
827     Завершает вызов без значения
828   Ветка default
829     Выходит из ближайшего цикла или switch — break;
832 Операция — static_assert((std::numeric_limits<exponent_type>::max)() - cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count > cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent, "Exponent range check failed");
834 Объявляет — bool s = a.sign();
835 Записывает в dt значение a.bits()
836 Если (a.exponent() > (std::ptrdiff_t )cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count + b.exponent())
838   Записывает в res.exponent() значение a.exponent()
840 Иначе
842   Объявляет — exponent_type e_diff = a.exponent() - b.exponent();
843   Вызывает BOOST_MP_ASSERT(e_diff >= 0)
844   Вызывает eval_left_shift(dt, static_cast<double_limb_type>(e_diff))
845   Записывает в res.exponent() значение a.exponent() - e_diff
846   Вызывает eval_add(dt, b.bits())
849 Вызывает copy_and_round(res, dt)
850 Вызывает res.check_invariants()
851 Если (res.sign() != s)
852   Вызывает res.negate()
```

<a id="sym-1700026"></a>

## boost::multiprecision::backends::do_eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 856 · function

```
void boost::multiprecision::backends::do_eval_subtract(BinFloat1 & res,const BinFloat2 & a,const BinFloat3 & b)
```

AST · строки 856–968

```
858 Объявляет — using default_ops::eval_bit_test;
859 Объявляет — using default_ops::eval_decrement;
860 Объявляет — using default_ops::eval_subtract;
862 Объявляет — typename BinFloat1::double_rep_type dt;
865 Выбор ветви — switch (a.exponent())
867   Ветка BinFloat2::exponent_zero
868     Если (b.exponent() == BinFloat3::exponent_nan)
869       Записывает в res значение std::numeric_limits<number<BinFloat1> >::quiet_NaN().backend()
870     Иначе
872       Объявляет — bool s = a.sign();
873       Записывает в res значение b
874       Если (res.exponent() == BinFloat1::exponent_zero)
875         Записывает в res.sign() значение false
876       Иначе
876         Если (res.sign() == s)
877           Вызывает res.negate()
879     Завершает вызов без значения
880   Ветка BinFloat2::exponent_infinity
881     Если ((b.exponent() == BinFloat3::exponent_nan) || (b.exponent() == BinFloat3::exponent_infinity))
882       Записывает в res значение std::numeric_limits<number<BinFloat1> >::quiet_NaN().backend()
883     Иначе
884       Записывает в res значение a
885     Завершает вызов без значения
886   Ветка BinFloat2::exponent_nan
887     Записывает в res значение a
888     Завершает вызов без значения
889   Ветка default
890     Выходит из ближайшего цикла или switch — break;
892 Выбор ветви — switch (b.exponent())
894   Ветка BinFloat3::exponent_zero
895     Записывает в res значение a
896     Завершает вызов без значения
897   Ветка BinFloat3::exponent_infinity
898     Записывает в res.exponent() значение BinFloat1::exponent_infinity
899     Записывает в res.sign() значение !a.sign()
900     Записывает в res.bits() значение static_cast<limb_type>(0u)
901     Завершает вызов без значения
902   Ветка BinFloat3::exponent_nan
903     Записывает в res значение b
904     Завершает вызов без значения
905   Ветка default
906     Выходит из ближайшего цикла или switch — break;
909 Объявляет — bool s = a.sign();
910 Если ((a.exponent() > b.exponent()) || ((a.exponent() == b.exponent()) && a.bits().compare(b.bits()) >= 0))
912   Записывает в dt значение a.bits()
913   Если (a.exponent() <= (std::ptrdiff_t )BinFloat1::bit_count + b.exponent())
915     Объявляет — typename BinFloat1::exponent_type e_diff = a.exponent() - b.exponent();
916     Вызывает eval_left_shift(dt, static_cast<double_limb_type>(e_diff))
917     Записывает в res.exponent() значение a.exponent() - e_diff
918     Вызывает eval_subtract(dt, b.bits())
920   Иначе
920     Если (a.exponent() == (std::ptrdiff_t )BinFloat1::bit_count + b.exponent() + 1)
922       Если ((eval_lsb(a.bits()) == BinFloat1::bit_count - 1) && (eval_lsb(b.bits()) != BinFloat1::bit_count - 1))
925         Вызывает eval_left_shift(dt, 1)
926         Вызывает eval_decrement(dt)
927         Записывает в res.exponent() значение a.exponent() - 1
929       Иначе
930         Записывает в res.exponent() значение a.exponent()
932     Иначе
933       Записывает в res.exponent() значение a.exponent()
935 Иначе
937   Записывает в dt значение b.bits()
938   Если (b.exponent() <= (std::ptrdiff_t )BinFloat1::bit_count + a.exponent())
940     Объявляет — typename BinFloat1::exponent_type e_diff = a.exponent() - b.exponent();
941     Вызывает eval_left_shift(dt, static_cast<double_limb_type>(-e_diff))
942     Записывает в res.exponent() значение b.exponent() + e_diff
943     Вызывает eval_subtract(dt, a.bits())
945   Иначе
945     Если (b.exponent() == (std::ptrdiff_t )BinFloat1::bit_count + a.exponent() + 1)
947       Если ((eval_lsb(a.bits()) != BinFloat1::bit_count - 1) && eval_lsb(b.bits()))
950         Вызывает eval_left_shift(dt, 1)
951         Вызывает eval_decrement(dt)
952         Записывает в res.exponent() значение b.exponent() - 1
954       Иначе
955         Записывает в res.exponent() значение b.exponent()
957     Иначе
958       Записывает в res.exponent() значение b.exponent()
959   Записывает в s значение !s
962 Вызывает copy_and_round(res, dt)
963 Если (res.exponent() == BinFloat1::exponent_zero)
964   Записывает в res.sign() значение false
965 Иначе
965   Если (res.sign() != s)
966     Вызывает res.negate()
967 Вызывает res.check_invariants()
```

<a id="sym-1700027"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 973 · function

```
void boost::multiprecision::backends::eval_add(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & a,const cpp_bin_float<Digits,DigitBase,Allocator3,Exponent3,MinE3,MaxE3> & b)
```

AST · строки 973–981

```
977 Если (a.sign() == b.sign())
978   Вызывает do_eval_add(res, a, b)
979 Иначе
980   Вызывает do_eval_subtract(res, a, b)
```

<a id="sym-1700028"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 985 · function

```
void boost::multiprecision::backends::eval_add(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & a)
```

Возвращает результат eval_add с аргументами res, res, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–989

```
988 Возвращает eval_add(res, res, a)
```

<a id="sym-1700029"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 994 · function

```
void boost::multiprecision::backends::eval_subtract(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & a,const cpp_bin_float<Digits,DigitBase,Allocator3,Exponent3,MinE3,MaxE3> & b)
```

AST · строки 994–1002

```
998 Если (a.sign() != b.sign())
999   Вызывает do_eval_add(res, a, b)
1000 Иначе
1001   Вызывает do_eval_subtract(res, a, b)
```

<a id="sym-1700030"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1006 · function

```
void boost::multiprecision::backends::eval_subtract(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & a)
```

Возвращает результат eval_subtract с аргументами res, res, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1006–1010

```
1009 Возвращает eval_subtract(res, res, a)
```

<a id="sym-1700031"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1015 · function

```
void boost::multiprecision::backends::eval_multiply(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & a,const cpp_bin_float<Digits,DigitBase,Allocator3,Exponent3,MinE3,MaxE3> & b)
```

AST · строки 1015–1098

```
1019 Объявляет — using default_ops::eval_bit_test;
1020 Объявляет — using default_ops::eval_multiply;
1023 Выбор ветви — switch (a.exponent())
1025   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_zero
1027     Если (b.exponent() == cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_nan)
1028       Записывает в res значение b
1029     Иначе
1029       Если (b.exponent() == cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_infinity)
1030         Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1031       Иначе
1033         Объявляет — bool s = a.sign() != b.sign();
1034         Записывает в res значение a
1035         Записывает в res.sign() значение s
1037     Завершает вызов без значения
1039   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_infinity
1040     Выбор ветви — switch (b.exponent())
1042       Ветка cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_zero
1043         Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1044         Выходит из ближайшего цикла или switch — break;
1045       Ветка cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_nan
1046         Записывает в res значение b
1047         Выходит из ближайшего цикла или switch — break;
1048       Ветка default
1049         Объявляет — bool s = a.sign() != b.sign();
1050         Записывает в res значение a
1051         Записывает в res.sign() значение s
1052         Выходит из ближайшего цикла или switch — break;
1054     Завершает вызов без значения
1055   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_nan
1056     Записывает в res значение a
1057     Завершает вызов без значения
1058   Ветка default
1059     Выходит из ближайшего цикла или switch — break;
1061 Если (b.exponent() > cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::max_exponent)
1063   Объявляет — bool s = a.sign() != b.sign();
1064   Записывает в res значение b
1065   Записывает в res.sign() значение s
1066   Завершает вызов без значения
1068 Если ((a.exponent() > 0) && (b.exponent() > 0))
1070   Если (cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent + 2 - a.exponent() < b.exponent())
1073     Объявляет — bool s = a.sign() != b.sign();
1074     Записывает в res.exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
1075     Записывает в res.sign() значение s
1076     Записывает в res.bits() значение static_cast<limb_type>(0u)
1077     Завершает вызов без значения
1080 Если ((a.exponent() < 0) && (b.exponent() < 0))
1082   Если (cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent - 2 - a.exponent() > b.exponent())
1085     Записывает в res.exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1086     Записывает в res.sign() значение a.sign() != b.sign()
1087     Записывает в res.bits() значение static_cast<limb_type>(0u)
1088     Завершает вызов без значения
1092 Объявляет — typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::double_rep_type dt;
1093 Вызывает eval_multiply(dt, a.bits(), b.bits())
1094 Записывает в res.exponent() значение a.exponent() + b.exponent() - (Exponent)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count + 1
1095 Вызывает copy_and_round(res, dt)
1096 Вызывает res.check_invariants()
1097 Записывает в res.sign() значение a.sign() != b.sign()
```

<a id="sym-1700032"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1102 · function

```
void boost::multiprecision::backends::eval_multiply(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & a)
```

Передаёт управление eval_multiply с аргументами res, res, a. Сам вызов записан как отдельная инструкция.

AST · строки 1102–1106

```
1105 Вызывает eval_multiply(res, res, a)
```

<a id="sym-1700033"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1110 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<U>::value>::type boost::multiprecision::backends::eval_multiply(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & a,const U & b)
```

AST · строки 1110–1147

```
1113 Объявляет — using default_ops::eval_bit_test;
1114 Объявляет — using default_ops::eval_multiply;
1116 Объявляет — bool s = a.sign();
1119 Выбор ветви — switch (a.exponent())
1121   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_zero
1123     Записывает в res значение a
1124     Записывает в res.sign() значение s
1125     Завершает вызов без значения
1127   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_infinity
1128     Если (b == 0)
1129       Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1130     Иначе
1131       Записывает в res значение a
1132     Завершает вызов без значения
1133   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_nan
1134     Записывает в res значение a
1135     Завершает вызов без значения
1136   Ветка default
1137     Выходит из ближайшего цикла или switch — break;
1140 Объявляет — typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::double_rep_type dt;
1141 Операция — using canon_ui_type = typename boost::multiprecision::detail::canonical<U, typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::double_rep_type>::type;
1142 Вызывает eval_multiply(dt, a.bits(), static_cast<canon_ui_type>(b))
1143 Записывает в res.exponent() значение a.exponent()
1144 Вызывает copy_and_round(res, dt)
1145 Вызывает res.check_invariants()
1146 Записывает в res.sign() значение s
```

<a id="sym-1700034"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1150 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<U>::value>::type boost::multiprecision::backends::eval_multiply(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const U & b)
```

Передаёт управление eval_multiply с аргументами res, res, b. Сам вызов записан как отдельная инструкция.

AST · строки 1150–1153

```
1152 Вызывает eval_multiply(res, res, b)
```

<a id="sym-1700035"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1157 · function

```
boost::multiprecision::backends::eval_multiply(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & a,const S & b)
```

AST · строки 1157–1164

```
1160 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<S>::type;
1161 Вызывает eval_multiply(res, a, static_cast<ui_type>(boost::multiprecision::detail::unsigned_abs(b)))
1162 Если (b < 0)
1163   Вызывает res.negate()
```

<a id="sym-1700036"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1167 · function

```
boost::multiprecision::backends::eval_multiply(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const S & b)
```

Передаёт управление eval_multiply с аргументами res, res, b. Сам вызов записан как отдельная инструкция.

AST · строки 1167–1170

```
1169 Вызывает eval_multiply(res, res, b)
```

<a id="sym-1700037"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1175 · function

```
void boost::multiprecision::backends::eval_divide(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & u,const cpp_bin_float<Digits,DigitBase,Allocator3,Exponent3,MinE3,MaxE3> & v)
```

AST · строки 1175–1347

```
1179 Ветка препроцессора — #ifdef BOOST_MSVC
1180   Операция — #pragma warning(push)
1181   Операция — #pragma warning(disable : 6326) // comparison of two constants
1183 Объявляет — using default_ops::eval_bit_test;
1184 Объявляет — using default_ops::eval_get_sign;
1185 Объявляет — using default_ops::eval_increment;
1186 Объявляет — using default_ops::eval_qr;
1187 Объявляет — using default_ops::eval_subtract;
1192 Выбор ветви — switch (u.exponent())
1194   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_zero
1196     Выбор ветви — switch (v.exponent())
1198       Ветка cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_zero
1199       Ветка cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_nan
1200         Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1201         Завершает вызов без значения
1202       Ветка default
1203         Выходит из ближайшего цикла или switch — break;
1205     Объявляет — bool s = u.sign() != v.sign();
1206     Записывает в res значение u
1207     Записывает в res.sign() значение s
1208     Завершает вызов без значения
1210   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_infinity
1212     Выбор ветви — switch (v.exponent())
1214       Ветка cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_infinity
1215       Ветка cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_nan
1216         Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1217         Завершает вызов без значения
1218       Ветка default
1219         Выходит из ближайшего цикла или switch — break;
1221     Объявляет — bool s = u.sign() != v.sign();
1222     Записывает в res значение u
1223     Записывает в res.sign() значение s
1224     Завершает вызов без значения
1226   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_nan
1227     Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1228     Завершает вызов без значения
1229   Ветка default
1230     Выходит из ближайшего цикла или switch — break;
1232 Выбор ветви — switch (v.exponent())
1234   Ветка cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_zero
1236     Объявляет — bool s = u.sign() != v.sign();
1237     Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::infinity().backend()
1238     Записывает в res.sign() значение s
1239     Завершает вызов без значения
1241   Ветка cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_infinity
1242     Записывает в res.exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1243     Записывает в res.bits() значение limb_type(0)
1244     Записывает в res.sign() значение u.sign() != v.sign()
1245     Завершает вызов без значения
1246   Ветка cpp_bin_float<Digits, DigitBase, Allocator3, Exponent3, MinE3, MaxE3>::exponent_nan
1247     Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1248     Завершает вызов без значения
1249   Ветка default
1250     Выходит из ближайшего цикла или switch — break;
1269 Если ((v.exponent() < 0) && (u.exponent() > 0))
1272   Если (cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent + v.exponent() < u.exponent() - 1)
1274     Записывает в res.exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
1275     Записывает в res.sign() значение u.sign() != v.sign()
1276     Записывает в res.bits() значение static_cast<limb_type>(0u)
1277     Завершает вызов без значения
1280 Иначе
1280   Если ((v.exponent() > 0) && (u.exponent() < 0))
1283     Если (cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent + v.exponent() > u.exponent())
1286       Записывает в res.exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1287       Записывает в res.sign() значение u.sign() != v.sign()
1288       Записывает в res.bits() значение static_cast<limb_type>(0u)
1289       Завершает вызов без значения
1292 Записывает в res.exponent() значение u.exponent() - v.exponent() - 1
1293 Записывает в res.sign() значение u.sign() != v.sign()
1297 Объявляет — typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::double_rep_type t(u.bits()), t2(v.bits()), q, r;
1298 Вызывает eval_left_shift(t, cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count)
1299 Вызывает eval_qr(t, t2, q, r)
1305 Объявляет — constexpr unsigned limb_bits = sizeof(limb_type) * CHAR_BIT;
1306 Если (eval_bit_test(q, cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count))
1315   Вызывает BOOST_MP_ASSERT((eval_msb(q) == cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count))
1316   Если ((q.limbs()[0] & 1u) && (eval_get_sign(r) || (q.limbs()[0] & 2u)))
1318     Вызывает eval_increment(q)
1321 Иначе
1330   Операция — using local_exponent_type = typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type;
1332   Вызывает BOOST_MP_ASSERT((eval_msb(q) == cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1))
1333   Объявляет — constexpr unsigned lshift = (cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count < limb_bits) ? 2 : limb_bits;
1334   Вызывает eval_left_shift(q, lshift)
1335   Обновляет res.exponent() операцией -= с static_cast<local_exponent_type>(lshift)
1336   Вызывает eval_left_shift(r, 1u)
1337   Объявляет — int c = r.compare(v.bits());
1338   Если (c == 0)
1339     Обновляет q.limbs()[0] операцией |= с static_cast<limb_type>(1u) << (lshift - 1)
1340   Иначе
1340     Если (c > 0)
1341       Обновляет q.limbs()[0] операцией |= с (static_cast<limb_type>(1u) << (lshift - 1)) + static_cast<limb_type>(1u)
1343 Вызывает copy_and_round(res, q)
1344 Ветка препроцессора — #ifdef BOOST_MSVC
1345   Операция — #pragma warning(pop)
```

<a id="sym-1700038"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1351 · function

```
void boost::multiprecision::backends::eval_divide(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & arg)
```

Передаёт управление eval_divide с аргументами res, res, arg. Сам вызов записан как отдельная инструкция.

AST · строки 1351–1355

```
1354 Вызывает eval_divide(res, res, arg)
```

<a id="sym-1700039"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1359 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<U>::value && (std::numeric_limits<U>::digits<=Digits)>::type boost::multiprecision::backends::eval_divide(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & u,const U & v)
```

AST · строки 1359–1473

```
1362 Ветка препроцессора — #ifdef BOOST_MSVC
1363   Операция — #pragma warning(push)
1364   Операция — #pragma warning(disable : 6326) // comparison of two constants
1366 Объявляет — using default_ops::eval_bit_test;
1367 Объявляет — using default_ops::eval_get_sign;
1368 Объявляет — using default_ops::eval_increment;
1369 Объявляет — using default_ops::eval_qr;
1370 Объявляет — using default_ops::eval_subtract;
1375 Выбор ветви — switch (u.exponent())
1377   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_zero
1379     Если (v == 0)
1381       Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1382       Завершает вызов без значения
1384     Объявляет — bool s = u.sign() != (v < 0);
1385     Записывает в res значение u
1386     Записывает в res.sign() значение s
1387     Завершает вызов без значения
1389   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_infinity
1390     Записывает в res значение u
1391     Завершает вызов без значения
1392   Ветка cpp_bin_float<Digits, DigitBase, Allocator2, Exponent2, MinE2, MaxE2>::exponent_nan
1393     Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1394     Завершает вызов без значения
1395   Ветка default
1396     Выходит из ближайшего цикла или switch — break;
1398 Если (v == 0)
1400   Объявляет — bool s = u.sign();
1401   Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::infinity().backend()
1402   Записывает в res.sign() значение s
1403   Завершает вызов без значения
1421 Объявляет — std::ptrdiff_t gb = static_cast<std::ptrdiff_t>(msb(v));
1422 Записывает в res.exponent() значение u.exponent() - static_cast<Exponent>(gb) - static_cast<Exponent>(1)
1423 Записывает в res.sign() значение u.sign()
1427 Объявляет — typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::double_rep_type t(u.bits()), q, r;
1428 Вызывает eval_left_shift(t, static_cast<double_limb_type>(gb + 1))
1429 Вызывает eval_qr(t, number<typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::double_rep_type>::canonical_value(v), q, r)
1433 Объявляет — constexpr unsigned limb_bits = sizeof(limb_type) * CHAR_BIT;
1434 Если (eval_bit_test(q, cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count))
1441   Вызывает BOOST_MP_ASSERT((eval_msb(q) == cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count))
1442   Если ((q.limbs()[0] & 1u) && eval_get_sign(r))
1444     Вызывает eval_increment(q)
1447 Иначе
1456   Операция — using local_exponent_type = typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type;
1458   Вызывает BOOST_MP_ASSERT((eval_msb(q) == cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1))
1459   Объявляет — constexpr unsigned lshift = cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count < limb_bits ? 2 : limb_bits;
1460   Вызывает eval_left_shift(q, lshift)
1461   Обновляет res.exponent() операцией -= с static_cast<local_exponent_type>(lshift)
1462   Вызывает eval_left_shift(r, 1u)
1463   Объявляет — int c = r.compare(number<typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::double_rep_type>::canonical_value(v));
1464   Если (c == 0)
1465     Обновляет q.limbs()[0] операцией |= с static_cast<limb_type>(1u) << (lshift - 1)
1466   Иначе
1466     Если (c > 0)
1467       Обновляет q.limbs()[0] операцией |= с (static_cast<limb_type>(1u) << (lshift - 1)) + static_cast<limb_type>(1u)
1469 Вызывает copy_and_round(res, q)
1470 Ветка препроцессора — #ifdef BOOST_MSVC
1471   Операция — #pragma warning(pop)
```

<a id="sym-1700040"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1476 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<U>::value && (std::numeric_limits<U>::digits<=Digits)>::type boost::multiprecision::backends::eval_divide(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const U & v)
```

Передаёт управление eval_divide с аргументами res, res, v. Сам вызов записан как отдельная инструкция.

AST · строки 1476–1479

```
1478 Вызывает eval_divide(res, res, v)
```

<a id="sym-1700041"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1483 · function

```
boost::multiprecision::backends::eval_divide(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator2,Exponent2,MinE2,MaxE2> & u,const S & v)
```

AST · строки 1483–1490

```
1486 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<S>::type;
1487 Вызывает eval_divide(res, u, static_cast<ui_type>(boost::multiprecision::detail::unsigned_abs(v)))
1488 Если (v < 0)
1489   Вызывает res.negate()
```

<a id="sym-1700042"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1493 · function

```
boost::multiprecision::backends::eval_divide(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const S & v)
```

Передаёт управление eval_divide с аргументами res, res, v. Сам вызов записан как отдельная инструкция.

AST · строки 1493–1496

```
1495 Вызывает eval_divide(res, res, v)
```

<a id="sym-1700043"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1499 · function

```
int boost::multiprecision::backends::eval_get_sign(const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 1499–1502

```
1501 Возвращает arg.exponent() == cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero ? 0 : arg.sign() ? -1 : 1
```

<a id="sym-1700044"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1505 · function

```
bool boost::multiprecision::backends::eval_is_zero(const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 1505–1508

```
1507 Возвращает arg.exponent() == cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
```

<a id="sym-1700045"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1511 · function

```
bool boost::multiprecision::backends::eval_eq(const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & a,cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & b)
```

AST · строки 1511–1520

```
1513 Если (a.exponent() == b.exponent())
1515   Если (a.exponent() == cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero)
1516     Возвращает true
1517   Возвращает (a.sign() == b.sign()) && (a.bits().compare(b.bits()) == 0) && (a.exponent() != cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan)
1519 Возвращает false
```

<a id="sym-1700046"></a>

## boost::multiprecision::backends::convert_to_signed_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1523 · function

```
void boost::multiprecision::backends::convert_to_signed_int(I * res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 1523–1588

```
1525 Объявляет — static constexpr int digits = std::numeric_limits<I>::is_specialized ? std::numeric_limits<I>::digits : sizeof(I) * CHAR_BIT - 1;
1526 Объявляет — static constexpr I max_val = std::numeric_limits<I>::is_specialized ? (std::numeric_limits<I>::max)() : (((I(1) << (sizeof(I) * CHAR_BIT - 2)) - 1) << 1) + 1;
1527 Объявляет — static constexpr I min_val = std::numeric_limits<I>::is_specialized ? (std::numeric_limits<I>::min)() : -max_val - 1;
1530 Выбор ветви — switch (arg.exponent())
1532   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1533     Записывает в *res значение 0
1534     Завершает вызов без значения
1535   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
1536     Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert NaN to integer."))
1537     Завершает вызов без значения
1538   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
1539     Записывает в *res значение max_val
1540     Если (arg.sign())
1541       Записывает в *res значение -*res
1542     Завершает вызов без значения
1543   Ветка default
1544     Выходит из ближайшего цикла или switch — break;
1546 Операция — using shift_type = typename std::conditional<sizeof(typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type) < sizeof(int), int, typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type>::type;
1547 Объявляет — typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::rep_type man(arg.bits());
1548 Объявляет — shift_type shift = (shift_type)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1 - arg.exponent();
1549 Если (shift > (shift_type)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1)
1551   Записывает в *res значение 0
1552   Завершает вызов без значения
1554 Если (arg.sign() && (arg.compare(min_val) <= 0))
1556   Записывает в *res значение min_val
1557   Завершает вызов без значения
1559 Иначе
1559   Если (!arg.sign() && (arg.compare(max_val) >= 0))
1561     Записывает в *res значение max_val
1562     Завершает вызов без значения
1565 Если (shift < 0)
1567   Если (static_cast<int>(cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count) - static_cast<int>(shift) <= digits)
1570     Вызывает eval_convert_to(res, man)
1571     Обновляет *res операцией <<= с -shift
1573   Иначе
1575     Записывает в *res значение (std::numeric_limits<I>::max)()
1576     Завершает вызов без значения
1579 Иначе
1581   Вызывает eval_right_shift(man, static_cast<double_limb_type>(shift))
1582   Вызывает eval_convert_to(res, man)
1584 Если (arg.sign())
1586   Записывает в *res значение -*res
```

<a id="sym-1700047"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1591 · function

```
void boost::multiprecision::backends::eval_convert_to(long long * res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

Передаёт управление convert_to_signed_int с аргументами res, arg. Сам вызов записан как отдельная инструкция.

AST · строки 1591–1594

```
1593 Вызывает convert_to_signed_int(res, arg)
```

<a id="sym-1700048"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1598 · function

```
void boost::multiprecision::backends::eval_convert_to(int128_type * res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

Передаёт управление convert_to_signed_int с аргументами res, arg. Сам вызов записан как отдельная инструкция.

AST · строки 1598–1601

```
1600 Вызывает convert_to_signed_int(res, arg)
```

<a id="sym-1700049"></a>

## boost::multiprecision::backends::convert_to_unsigned_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1605 · function

```
void boost::multiprecision::backends::convert_to_unsigned_int(I * res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 1605–1645

```
1607 Объявляет — static constexpr int digits = std::numeric_limits<I>::is_specialized ? std::numeric_limits<I>::digits : sizeof(I) * CHAR_BIT;
1608 Объявляет — static constexpr I max_val = std::numeric_limits<I>::is_specialized ? (std::numeric_limits<I>::max)() : ~static_cast<I>(0);
1610 Выбор ветви — switch (arg.exponent())
1612   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1613     Записывает в *res значение 0
1614     Завершает вызов без значения
1615   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
1616     Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert NaN to integer."))
1617   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
1618     Записывает в *res значение max_val
1619     Завершает вызов без значения
1620   Ветка default
1621     Выходит из ближайшего цикла или switch — break;
1623 Объявляет — typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::rep_type man(arg.bits());
1624 Операция — using shift_type = typename std::conditional<sizeof(typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type) < sizeof(int), int, typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type>::type;
1625 Объявляет — shift_type shift = (shift_type)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1 - arg.exponent();
1626 Если (shift > (shift_type)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1)
1628   Записывает в *res значение 0
1629   Завершает вызов без значения
1631 Иначе
1631   Если (shift < 0)
1633     Если (cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - shift <= digits)
1636       Вызывает eval_convert_to(res, man)
1637       Обновляет *res операцией <<= с -shift
1638       Завершает вызов без значения
1640     Записывает в *res значение max_val
1641     Завершает вызов без значения
1643 Вызывает eval_right_shift(man, shift)
1644 Вызывает eval_convert_to(res, man)
```

<a id="sym-1700050"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1648 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long long * res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

Передаёт управление convert_to_unsigned_int с аргументами res, arg. Сам вызов записан как отдельная инструкция.

AST · строки 1648–1651

```
1650 Вызывает convert_to_unsigned_int(res, arg)
```

<a id="sym-1700051"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1655 · function

```
void boost::multiprecision::backends::eval_convert_to(uint128_type * res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

Передаёт управление convert_to_unsigned_int с аргументами res, arg. Сам вызов записан как отдельная инструкция.

AST · строки 1655–1658

```
1657 Вызывает convert_to_unsigned_int(res, arg)
```

<a id="sym-1700052"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1662 · function

```
std::enable_if<std::is_floating_point<Float>::value>::type boost::multiprecision::backends::eval_convert_to(Float * res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & original_arg)
```

AST с фрагментами · строки 1662–1762

```
1664 Операция — using conv_type = cpp_bin_float<std::numeric_limits<Float>::digits, digit_base_2, void, Exponent, MinE, MaxE>;
1665 Операция — using common_exp_type = typename std::common_type<typename conv_type::exponent_type, int>::type;
1667 Объявляет — static constexpr int float_digits = boost::multiprecision::detail::is_float128<Float>::value ? 113 : std::numeric_limits<Float>::digits;
1669 Объявляет — BOOST_MP_FLOAT128_USING using std::ldexp;
1673 Выбор ветви — switch (original_arg.exponent())
1675   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1676     Записывает в *res значение 0
1677     Если (original_arg.sign())
1678       Записывает в *res значение -*res
1679     Завершает вызов без значения
1680   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
1681     Объявляет — BOOST_IF_CONSTEXPR(boost::multiprecision::detail::is_float128<Float>::value) { *res = static_cast<Float>(std::numeric_limits<double>::quiet_NaN());
1685 Операция — else { *res = std::numeric_limits<Float>::quiet_NaN()
```

<a id="sym-1700053"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1765 · function

```
void boost::multiprecision::backends::eval_frexp(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg,Exponent * e)
```

AST · строки 1765–1781

```
1767 Выбор ветви — switch (arg.exponent())
1769   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1770   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
1771   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
1772     Записывает в *e значение 0
1773     Записывает в res значение arg
1774     Завершает вызов без значения
1775   Ветка default
1776     Выходит из ближайшего цикла или switch — break;
1778 Записывает в res значение arg
1779 Записывает в *e значение arg.exponent() + 1
1780 Записывает в res.exponent() значение -1
```

<a id="sym-1700054"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1784 · function

```
void boost::multiprecision::backends::eval_frexp(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg,I * pe)
```

AST · строки 1784–1793

```
1786 Объявляет — Exponent e;
1787 Вызывает eval_frexp(res, arg, &e)
1788 Если ((e > (std::numeric_limits<I>::max)()) || (e < (std::numeric_limits<I>::min)()))
1790   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Exponent was outside of the range of the argument type to frexp."))
1792 Записывает в *pe значение static_cast<I>(e)
```

<a id="sym-1700055"></a>

## boost::multiprecision::backends::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1796 · function

```
void boost::multiprecision::backends::eval_ldexp(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg,Exponent e)
```

AST · строки 1796–1824

```
1798 Выбор ветви — switch (arg.exponent())
1800   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1801   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
1802   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
1803     Записывает в res значение arg
1804     Завершает вызов без значения
1805   Ветка default
1806     Выходит из ближайшего цикла или switch — break;
1808 Если ((e > 0) && (cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent - e < arg.exponent()))
1811   Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::infinity().backend()
1812   Записывает в res.sign() значение arg.sign()
1814 Иначе
1814   Если ((e < 0) && (cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent - e > arg.exponent()))
1817     Записывает в res значение limb_type(0)
1819   Иначе
1821     Записывает в res значение arg
1822     Обновляет res.exponent() операцией += с e
```

<a id="sym-1700056"></a>

## boost::multiprecision::backends::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1827 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<I>::value>::type boost::multiprecision::backends::eval_ldexp(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg,I e)
```

AST · строки 1827–1834

```
1829 Операция — using si_type = typename boost::multiprecision::detail::make_signed<I>::type;
1830 Если (e > static_cast<I>((std::numeric_limits<si_type>::max)()))
1831   Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::infinity().backend()
1832 Иначе
1833   Вызывает eval_ldexp(res, arg, static_cast<si_type>(e))
```

<a id="sym-1700057"></a>

## boost::multiprecision::backends::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1837 · function

```
boost::multiprecision::backends::eval_ldexp(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg,I e)
```

AST · строки 1837–1847

```
1839 Если ((e > (std::numeric_limits<Exponent>::max)()) || (e < (std::numeric_limits<Exponent>::min)()))
1841   Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::infinity().backend()
1842   Если (e < 0)
1843     Вызывает res.negate()
1845 Иначе
1846   Вызывает eval_ldexp(res, arg, static_cast<Exponent>(e))
```

<a id="sym-1700058"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1855 · function

```
void boost::multiprecision::backends::eval_abs(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits2,DigitBase2,Allocator2,Exponent2,MinE2,MaxE2> & arg)
```

AST · строки 1855–1859

```
1857 Записывает в res значение arg
1858 Записывает в res.sign() значение false
```

<a id="sym-1700059"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1861 · function

```
void boost::multiprecision::backends::eval_abs(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 1861–1865

```
1863 Записывает в res значение arg
1864 Записывает в res.sign() значение false
```

<a id="sym-1700060"></a>

## boost::multiprecision::backends::eval_fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1869 · function

```
void boost::multiprecision::backends::eval_fabs(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits2,DigitBase2,Allocator2,Exponent2,MinE2,MaxE2> & arg)
```

AST · строки 1869–1873

```
1871 Записывает в res значение arg
1872 Записывает в res.sign() значение false
```

<a id="sym-1700061"></a>

## boost::multiprecision::backends::eval_fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1875 · function

```
void boost::multiprecision::backends::eval_fabs(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 1875–1879

```
1877 Записывает в res значение arg
1878 Записывает в res.sign() значение false
```

<a id="sym-1700062"></a>

## boost::multiprecision::backends::eval_fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1882 · function

```
int boost::multiprecision::backends::eval_fpclassify(const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 1882–1896

```
1884 Выбор ветви — switch (arg.exponent())
1886   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1887     Возвращает FP_ZERO
1888   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
1889     Возвращает FP_INFINITE
1890   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
1891     Возвращает FP_NAN
1892   Ветка default
1893     Выходит из ближайшего цикла или switch — break;
1895 Возвращает FP_NORMAL
```

<a id="sym-1700063"></a>

## boost::multiprecision::backends::eval_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1899 · function

```
void boost::multiprecision::backends::eval_sqrt(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 1899–1949

```
1901 Объявляет — using default_ops::eval_bit_test;
1902 Объявляет — using default_ops::eval_increment;
1903 Объявляет — using default_ops::eval_integer_sqrt;
1904 Выбор ветви — switch (arg.exponent())
1906   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
1907     Записывает в errno значение EDOM
1908     Операция — BOOST_MP_FALLTHROUGH
1909   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1910     Записывает в res значение arg
1911     Завершает вызов без значения
1912   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
1913     Если (arg.sign())
1915       Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1916       Записывает в errno значение EDOM
1918     Иначе
1919       Записывает в res значение arg
1920     Завершает вызов без значения
1921   Ветка default
1922     Выходит из ближайшего цикла или switch — break;
1924 Если (arg.sign())
1926   Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
1927   Записывает в errno значение EDOM
1928   Завершает вызов без значения
1931 Объявляет — typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::double_rep_type t(arg.bits()), r, s;
1932 Вызывает eval_left_shift(t, arg.exponent() & 1 ? cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count : cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1)
1933 Вызывает eval_integer_sqrt(s, r, t)
1935 Если (!eval_bit_test(s, cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count))
1938   Если (s.compare(r) < 0)
1940     Вызывает eval_increment(s)
1943 Объявляет — typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type ae = arg.exponent();
1944 Записывает в res.exponent() значение ae / 2
1945 Записывает в res.sign() значение false
1946 Если ((ae & 1) && (ae < 0))
1947   Операция — --res.exponent()
1948 Вызывает copy_and_round(res, s)
```

<a id="sym-1700064"></a>

## boost::multiprecision::backends::eval_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 1952 · function

```
void boost::multiprecision::backends::eval_floor(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 1952–1999

```
1954 Объявляет — using default_ops::eval_increment;
1955 Выбор ветви — switch (arg.exponent())
1957   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
1958     Записывает в errno значение EDOM
1959     Операция — BOOST_MP_FALLTHROUGH
1960   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
1961   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
1962     Записывает в res значение arg
1963     Завершает вызов без значения
1964   Ветка default
1965     Выходит из ближайшего цикла или switch — break;
1967 Операция — using shift_type = typename std::conditional<sizeof(typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type) < sizeof(int), int, typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type>::type;
1968 Объявляет — shift_type shift = (shift_type)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - arg.exponent() - 1;
1970 Если ((arg.exponent() > (shift_type)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent) || (shift <= 0))
1973   Записывает в res значение arg
1974   Завершает вызов без значения
1976 Если (shift >= (shift_type)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count)
1978   Записывает в res значение static_cast<signed_limb_type>(arg.sign() ? -1 : 0)
1979   Завершает вызов без значения
1981 Объявляет — bool fractional = (shift_type)eval_lsb(arg.bits()) < shift;
1982 Записывает в res значение arg
1983 Вызывает eval_right_shift(res.bits(), static_cast<double_limb_type>(shift))
1984 Если (fractional && res.sign())
1986   Вызывает eval_increment(res.bits())
1988   Объявляет — const std::ptrdiff_t shift_check = static_cast<std::ptrdiff_t>(static_cast<std::ptrdiff_t>(cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count) - 1 - static_cast<std::ptrdiff_t>(shift));
1991   Если (static_cast<std::ptrdiff_t>(eval_msb(res.bits())) != shift_check)
1994     Операция — --shift
1995     Операция — ++res.exponent()
1998 Вызывает eval_left_shift(res.bits(), static_cast<double_limb_type>(shift))
```

<a id="sym-1700065"></a>

## boost::multiprecision::backends::eval_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2002 · function

```
void boost::multiprecision::backends::eval_ceil(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 2002–2046

```
2004 Объявляет — using default_ops::eval_increment;
2005 Выбор ветви — switch (arg.exponent())
2007   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
2008     Записывает в errno значение EDOM
2009     Операция — BOOST_MP_FALLTHROUGH
2010   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
2011   Ветка cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
2012     Записывает в res значение arg
2013     Завершает вызов без значения
2014   Ветка default
2015     Выходит из ближайшего цикла или switch — break;
2017 Операция — using shift_type = typename std::conditional<sizeof(typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type) < sizeof(int), int, typename cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_type>::type;
2018 Объявляет — shift_type shift = (shift_type)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - arg.exponent() - 1;
2019 Если ((arg.exponent() > (shift_type)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent) || (shift <= 0))
2022   Записывает в res значение arg
2023   Завершает вызов без значения
2025 Если (shift >= (shift_type)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count)
2027   Объявляет — bool s = arg.sign();
2028   Записывает в res значение static_cast<signed_limb_type>(arg.sign() ? 0 : 1)
2029   Записывает в res.sign() значение s
2030   Завершает вызов без значения
2032 Объявляет — bool fractional = (shift_type)eval_lsb(arg.bits()) < shift;
2033 Записывает в res значение arg
2034 Вызывает eval_right_shift(res.bits(), shift)
2035 Если (fractional && !res.sign())
2037   Вызывает eval_increment(res.bits())
2038   Если ((std::ptrdiff_t)eval_msb(res.bits()) != cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1 - shift)
2041     Операция — --shift
2042     Операция — ++res.exponent()
2045 Вызывает eval_left_shift(res.bits(), shift)
```

<a id="sym-1700066"></a>

## boost::multiprecision::backends::eval_signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2049 · function

```
int boost::multiprecision::backends::eval_signbit(const cpp_bin_float<D1,B1,A1,E1,M1,M2> & val)
```

Возвращает результат val.sign без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2049–2052

```
2051 Возвращает val.sign()
```

<a id="sym-1700067"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2055 · function

```
std::size_t boost::multiprecision::backends::hash_value(const cpp_bin_float<D1,B1,A1,E1,M1,M2> & val)
```

AST · строки 2055–2060

```
2057 Объявляет — std::size_t result = hash_value(val.bits());
2058 Вызывает boost::multiprecision::detail::hash_combine(result, val.exponent(), val.sign())
2059 Возвращает result
```

<a id="sym-1700068"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2096 · function

```
boost::multiprecision::number<boost::multiprecision::backends::cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE>,ExpressionTemplates> copysign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE>,ExpressionTemplates> & a,const boost::multiprecision::number<boost::multiprecision::backends::cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE>,ExpressionTemplates> & b)
```

AST · строки 2096–2103

```
2100 Объявляет — boost::multiprecision::number<boost::multiprecision::backends::cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>, ExpressionTemplates> res(a);
2101 Записывает в res.backend().sign() значение b.backend().sign()
2102 Возвращает res
```

<a id="sym-1700069"></a>

## std::numeric_limits::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2141 · function

```
number_type std::numeric_limits::get_min()
```

AST · строки 2141–2147

```
2143 Операция — using ui_type = typename std::tuple_element<0, typename number_type::backend_type::unsigned_types>::type;
2144 Объявляет — number_type value(ui_type(1u));
2145 Записывает в value.backend().exponent() значение boost::multiprecision::cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent
2146 Возвращает value
```

<a id="sym-1700070"></a>

## std::numeric_limits::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2152 · function

```
number_type std::numeric_limits::get_max()
```

AST с фрагментами · строки 2152–2176

```
2154 Объявляет — number_type value;
2155 Фрагмент с неоднозначным синтаксисом — BOOST_IF_CONSTEXPR(std::is_void<Allocator>::value)
2156 Вызывает eval_complement(value.backend().bits(), value.backend().bits())
2157 Операция — else { // We jump through hoops here using the backend type directly just to keep VC12 happy // (ie compiler workaround, for very strange compiler bug): using boost::multiprecision::default_ops::eval_add
2162 Объявляет — using boost::multiprecision::default_ops::eval_decrement;
2163 Объявляет — using boost::multiprecision::default_ops::eval_left_shift;
2164 Операция — using int_backend_type = typename number_type::backend_type::rep_type;
2165 Операция — using ui_type = typename std::tuple_element<0, typename int_backend_type::unsigned_types>::type;
2166 Объявляет — int_backend_type i;
2167 Записывает в i значение ui_type(1u)
2168 Вызывает eval_left_shift(i, boost::multiprecision::cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1)
2169 Объявляет — int_backend_type j(i);
2170 Вызывает eval_decrement(i)
2171 Вызывает eval_add(j, i)
2172 Записывает в value.backend().bits() значение j
```

<a id="sym-1700071"></a>

## std::numeric_limits::get_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2180 · function

```
number_type std::numeric_limits::get_epsilon()
```

AST · строки 2180–2185

```
2182 Операция — using ui_type = typename std::tuple_element<0, typename number_type::backend_type::unsigned_types>::type;
2183 Объявляет — number_type value(ui_type(1u));
2184 Возвращает ldexp(value, 1 - static_cast<int>(digits))
```

<a id="sym-1700072"></a>

## std::numeric_limits::get_round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2187 · function

```
number_type std::numeric_limits::get_round_error()
```

AST · строки 2187–2191

```
2190 Возвращает ldexp(number_type(1u), -1)
```

<a id="sym-1700073"></a>

## std::numeric_limits::get_infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2192 · function

```
number_type std::numeric_limits::get_infinity()
```

AST · строки 2192–2197

```
2194 Объявляет — number_type value;
2195 Записывает в value.backend().exponent() значение boost::multiprecision::cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
2196 Возвращает value
```

<a id="sym-1700074"></a>

## std::numeric_limits::get_quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2198 · function

```
number_type std::numeric_limits::get_quiet_NaN()
```

AST · строки 2198–2203

```
2200 Объявляет — number_type value;
2201 Записывает в value.backend().exponent() значение boost::multiprecision::cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_nan
2202 Возвращает value
```

<a id="sym-1700075"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2207 · function

```
std::numeric_limits::number_type(min)
```

AST · строки 2207–2212

```
2210 Объявляет — static number_type value = get_min();
2211 Возвращает value
```

<a id="sym-1700076"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2213 · function

```
std::numeric_limits::number_type(max)
```

AST · строки 2213–2218

```
2216 Объявляет — static number_type value = get_max();
2217 Возвращает value
```

<a id="sym-1700077"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2219 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 2219–2222

```
2221 Возвращает -(max)()
```

<a id="sym-1700078"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2231 · function

```
number_type std::numeric_limits::epsilon()
```

AST · строки 2231–2236

```
2234 Объявляет — static number_type value = get_epsilon();
2235 Возвращает value
```

<a id="sym-1700079"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2238 · function

```
number_type std::numeric_limits::round_error()
```

AST · строки 2238–2244

```
2242 Объявляет — static number_type value = get_round_error();
2243 Возвращает value
```

<a id="sym-1700080"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2261 · function

```
number_type std::numeric_limits::infinity()
```

AST · строки 2261–2266

```
2264 Объявляет — static number_type value = get_infinity();
2265 Возвращает value
```

<a id="sym-1700081"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2267 · function

```
number_type std::numeric_limits::quiet_NaN()
```

AST · строки 2267–2272

```
2270 Объявляет — static number_type value = get_quiet_NaN();
2271 Возвращает value
```

<a id="sym-1700082"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2273 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат number_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2273–2276

```
2275 Возвращает number_type(0)
```

<a id="sym-1700083"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 2277 · function

```
number_type std::numeric_limits::denorm_min()
```

Возвращает результат get_min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2277–2277

```
2277 Возвращает get_min()
```

<a id="sym-1700084"></a>

## boost::multiprecision::cpp_bf_io_detail::restricted_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float/io.hpp, строка 20 · function

```
I boost::multiprecision::cpp_bf_io_detail::restricted_multiply(cpp_int & result,const cpp_int & a,const cpp_int & b,I max_bits,std::int64_t & error)
```

AST · строки 20–53

```
22 Операция — using local_integral_type = I;
24 Записывает в result значение a * b
25 Объявляет — local_integral_type gb = static_cast<local_integral_type>(msb(result));
26 Объявляет — local_integral_type rshift = 0;
27 Если (gb > max_bits)
29   Записывает в rshift значение gb - max_bits
30   Объявляет — local_integral_type lb = static_cast<local_integral_type>(lsb(result));
31   Объявляет — int roundup = 0;
35   Если (lb < rshift)
36     Записывает в error значение error ? error * 2 : 1
37   Если (rshift)
39     Вызывает BOOST_MP_ASSERT(rshift < INT_MAX)
40     Если (bit_test(result, static_cast<unsigned>(rshift - 1)))
42       Если (lb == rshift - 1)
43         Записывает в roundup значение 1
44       Иначе
45         Записывает в roundup значение 2
47     Обновляет result операцией >>= с rshift
49   Если ((roundup == 2) || ((roundup == 1) && (result.backend().limbs()[0] & 1)))
50     Операция — ++result
52 Возвращает rshift
```

<a id="sym-1700085"></a>

## boost::multiprecision::cpp_bf_io_detail::restricted_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float/io.hpp, строка 59 · function

```
I boost::multiprecision::cpp_bf_io_detail::restricted_pow(cpp_int & result,const cpp_int & a,I e,I max_bits,std::int64_t & error)
```

AST · строки 59–85

```
61 Вызывает BOOST_MP_ASSERT(&result != &a)
62 Объявляет — I exp = 0;
63 Если (e == 1)
65   Записывает в result значение a
66   Возвращает exp
68 Иначе
68   Если (e == 2)
70     Возвращает restricted_multiply(result, a, a, max_bits, error)
72   Иначе
72     Если (e == 3)
74       Записывает в exp значение restricted_multiply(result, a, a, max_bits, error)
75       Обновляет exp операцией += с restricted_multiply(result, result, a, max_bits, error)
76       Возвращает exp
78 Объявляет — I p = e / 2;
79 Записывает в exp значение restricted_pow(result, a, p, max_bits, error)
80 Обновляет exp операцией *= с 2
81 Обновляет exp операцией += с restricted_multiply(result, result, result, max_bits, error)
82 Если (e & 1)
83   Обновляет exp операцией += с restricted_multiply(result, result, a, max_bits, error)
84 Возвращает exp
```

<a id="sym-1700086"></a>

## boost::multiprecision::cpp_bf_io_detail::get_round_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float/io.hpp, строка 87 · function

```
int boost::multiprecision::cpp_bf_io_detail::get_round_mode(const cpp_int & what,std::int64_t location,std::int64_t error)
```

AST · строки 87–120

```
98 Вызывает BOOST_MP_ASSERT(location >= 0)
99 Вызывает BOOST_MP_ASSERT(location < INT_MAX)
100 Объявляет — std::int64_t error_radius = error & 1 ? (1 + error) / 2 : error / 2;
101 Если (error_radius && (static_cast<int>(msb(error_radius)) >= location))
102   Возвращает -1
103 Если (bit_test(what, static_cast<unsigned>(location)))
105   Если (static_cast<int>(lsb(what)) == location)
106     Возвращает error ? -1 : 1
107   Если (!error)
108     Возвращает 2
109   Объявляет — cpp_int t = what - error_radius;
110   Если (static_cast<int>(lsb(t)) >= location)
111     Возвращает -1
112   Возвращает 2
114 Иначе
114   Если (error)
116     Объявляет — cpp_int t = what + error_radius;
117     Возвращает bit_test(t, static_cast<unsigned>(location)) ? -1 : 0
119 Возвращает 0
```

<a id="sym-1700087"></a>

## boost::multiprecision::cpp_bf_io_detail::get_round_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float/io.hpp, строка 122 · function

```
int boost::multiprecision::cpp_bf_io_detail::get_round_mode(cpp_int & r,cpp_int & d,std::int64_t error,const cpp_int & q)
```

AST · строки 122–166

```
147 Обновляет r операцией <<= с 1
148 Объявляет — int c = r.compare(d);
149 Если (c == 0)
150   Возвращает error ? -1 : 1
151 Если (c > 0)
153   Если (error)
155     Обновляет r операцией -= с error * q
156     Возвращает r.compare(d) > 0 ? 2 : -1
158   Возвращает 2
160 Если (error)
162   Обновляет r операцией += с error * q
163   Возвращает r.compare(d) < 0 ? 0 : -1
165 Возвращает 0
```

<a id="sym-1700088"></a>

## boost::multiprecision::backends::cpp_bin_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float/io.hpp, строка 173 · function

```
cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & boost::multiprecision::backends::cpp_bin_float::operator =(const char * s)
```

Границы Ctags · строки 173–470

```
175 Объявляет — cpp_int n;
176 Объявляет — std::intmax_t decimal_exp = 0;
177 Объявляет — std::intmax_t digits_seen = 0;
178 Объявляет — constexpr std::intmax_t max_digits_seen = 4 + (cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count * 301L) / 1000;
179 Объявляет — bool ss = false;
183 Если (*s == '-')
185   Записывает в ss значение true
186   Операция — ++s
188 Иначе
188   Если (*s == '+')
189     Операция — ++s
193 Если ((std::strcmp(s, "nan") == 0) || (std::strcmp(s, "NaN") == 0) || (std::strcmp(s, "NAN") == 0))
195   Возвращает *this = std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::quiet_NaN().backend()
197 Если ((std::strcmp(s, "inf") == 0) || (std::strcmp(s, "Inf") == 0) || (std::strcmp(s, "INF") == 0) || (std::strcmp(s, "infinity") == 0) || (std::strcmp(s, "Infinity") == 0) || (std::strcmp(s, "INFINITY") == 0))
199   Записывает в *this значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::infinity().backend()
200   Если (ss)
201     Вызывает negate()
202   Возвращает *this
207 Цикл с условием — while (*s && (*s >= '0') && (*s <= '9'))
209   Обновляет n операцией *= с 10u
210   Обновляет n операцией += с *s - '0'
211   Если (digits_seen || (*s != '0'))
212     Операция — ++digits_seen
213   Операция — ++s
216 Если (*s && (*s == '.'))
217   Операция — ++s
221 Цикл с условием — while (*s && (*s >= '0') && (*s <= '9'))
223   Обновляет n операцией *= с 10u
224   Обновляет n операцией += с *s - '0'
225   Операция — --decimal_exp
226   Если (digits_seen || (*s != '0'))
227     Операция — ++digits_seen
228   Операция — ++s
229   Если (digits_seen > max_digits_seen)
230     Выходит из ближайшего цикла или switch — break;
235 Цикл с условием — while (*s && (*s >= '0') && (*s <= '9'))
236   Операция — ++s
240 Если (*s && ((*s == 'e') || (*s == 'E')))
242   Операция — ++s
243   Объявляет — std::intmax_t e = 0;
244   Объявляет — bool es = false;
245   Если (*s && (*s == '-'))
247     Записывает в es значение true
248     Операция — ++s
250   Иначе
250     Если (*s && (*s == '+'))
251       Операция — ++s
252   Цикл с условием — while (*s && (*s >= '0') && (*s <= '9'))
254     Обновляет e операцией *= с 10u
255     Обновляет e операцией += с *s - '0'
256     Операция — ++s
258   Если (es)
259     Записывает в e значение -e
260   Обновляет decimal_exp операцией += с e
262 Если (*s)
267   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Unable to parse string as a valid floating point number."))
269 Если (n == 0)
272   Записывает в *this значение static_cast<limb_type>(0u)
273   Возвращает *this
276 Объявляет — constexpr std::size_t limb_bits = sizeof(limb_type) * CHAR_BIT;
288 Ветка препроцессора — #ifdef BOOST_MP_STRESS_IO
289   Объявляет — std::intmax_t max_bits = cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count + 32;
290   Ветка препроцессора — #else
291     Объявляет — std::intmax_t max_bits = cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count + ((cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count % limb_bits) ? (limb_bits - cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count % limb_bits) : 0) + limb_bits;
293 Объявляет — std::int64_t error = 0;
294 Объявляет — std::intmax_t calc_exp = 0;
295 Объявляет — std::intmax_t final_exponent = 0;
297 Если (decimal_exp >= 0)
300   Тело цикла — do
302     Объявляет — cpp_int t;
303     Если (decimal_exp)
305       Записывает в calc_exp значение boost::multiprecision::cpp_bf_io_detail::restricted_pow(t, cpp_int(5), decimal_exp, max_bits, error)
306       Обновляет calc_exp операцией += с boost::multiprecision::cpp_bf_io_detail::restricted_multiply(t, t, n, max_bits, error)
308     Иначе
309       Записывает в t значение n
310     Записывает в final_exponent значение (std::int64_t)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1 + decimal_exp + calc_exp
311     Объявляет — std::ptrdiff_t rshift = static_cast<std::ptrdiff_t>(static_cast<std::ptrdiff_t>(msb(t)) - static_cast<std::ptrdiff_t>(cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count) + 1);
312     Если (rshift > 0)
314       Обновляет final_exponent операцией += с rshift
315       Объявляет — int roundup = boost::multiprecision::cpp_bf_io_detail::get_round_mode(t, rshift - 1, error);
316       Обновляет t операцией >>= с rshift
317       Если ((roundup == 2) || ((roundup == 1) && t.backend().limbs()[0] & 1))
318         Операция — ++t
319       Иначе
319         Если (roundup < 0)
321           Ветка препроцессора — #ifdef BOOST_MP_STRESS_IO
322             Обновляет max_bits операцией += с 32
323             Ветка препроцессора — #else
324               Обновляет max_bits операцией *= с 2
326           Записывает в error значение 0
327           Переходит к следующей итерации — continue;
330     Иначе
332       Вызывает BOOST_MP_ASSERT(!error)
334     Если (final_exponent > cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent)
336       Записывает в exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent
337       Обновляет final_exponent операцией -= с cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent
339     Иначе
339       Если (final_exponent < cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent)
342         Записывает в exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent
343         Обновляет final_exponent операцией -= с cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent
345       Иначе
347         Записывает в exponent() значение static_cast<Exponent>(final_exponent)
348         Записывает в final_exponent значение 0
350     Вызывает copy_and_round(*this, t.backend())
351     Выходит из ближайшего цикла или switch — break;
300   Условие продолжения — (true)
354   Если (ss != sign())
355     Вызывает negate()
357 Иначе
363   Тело цикла — do
365     Объявляет — cpp_int d;
366     Записывает в calc_exp значение boost::multiprecision::cpp_bf_io_detail::restricted_pow(d, cpp_int(5), -decimal_exp, max_bits, error)
367     Объявляет — const std::ptrdiff_t shift = static_cast<std::ptrdiff_t>(static_cast<std::ptrdiff_t>(cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count) - static_cast<std::ptrdiff_t>(msb(n)) + static_cast<std::ptrdiff_t>(msb(d)));
368     Записывает в final_exponent значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1 + decimal_exp - calc_exp
369     Если (shift > 0)
371       Обновляет n операцией <<= с shift
372       Обновляет final_exponent операцией -= с static_cast<Exponent>(shift)
374     Объявляет — cpp_int q, r;
375     Вызывает divide_qr(n, d, q, r)
376     Объявляет — std::ptrdiff_t gb = static_cast<std::ptrdiff_t>(msb(q));
377     Вызывает BOOST_MP_ASSERT((gb >= static_cast<int>(cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count) - 1))
382     Объявляет — int roundup = 0;
383     Если (gb == cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1)
386       Записывает в roundup значение boost::multiprecision::cpp_bf_io_detail::get_round_mode(r, d, error, q)
388     Иначе
388       Если (bit_test(q, static_cast<std::size_t>(gb - static_cast<std::ptrdiff_t>(cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count))) && (static_cast<std::ptrdiff_t>(lsb(q)) == static_cast<std::ptrdiff_t>(gb - static_cast<std::ptrdiff_t>(cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count))))
392         Объявляет — std::ptrdiff_t lshift = gb - static_cast<int>(cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count) + 1;
393         Обновляет q операцией >>= с lshift
394         Обновляет final_exponent операцией += с static_cast<Exponent>(lshift)
395         Вызывает BOOST_MP_ASSERT((msb(q) >= cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - 1))
396         Если (error && (r < (error / 2) * q))
397           Записывает в roundup значение -1
398         Иначе
398           Если (error && (r + (error / 2) * q >= d))
399             Записывает в roundup значение -1
400           Иначе
401             Записывает в roundup значение r ? 2 : 1
403       Иначе
403         Если (error && (((error / 2) * q + r >= d) || (r < (error / 2) * q)))
406           Записывает в roundup значение -1
408     Если (roundup < 0)
410       Ветка препроцессора — #ifdef BOOST_MP_STRESS_IO
411         Обновляет max_bits операцией += с 32
412         Ветка препроцессора — #else
413           Обновляет max_bits операцией *= с 2
415       Записывает в error значение 0
416       Если (shift > 0)
418         Обновляет n операцией >>= с shift
419         Обновляет final_exponent операцией += с static_cast<Exponent>(shift)
421       Переходит к следующей итерации — continue;
423     Иначе
423       Если ((roundup == 2) || ((roundup == 1) && q.backend().limbs()[0] & 1))
424         Операция — ++q
425     Если (final_exponent > cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent)
428       Записывает в exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent
429       Обновляет final_exponent операцией -= с cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent
431     Иначе
431       Если (final_exponent < cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent)
434         Записывает в exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent
435         Обновляет final_exponent операцией -= с cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent
437       Иначе
439         Записывает в exponent() значение static_cast<Exponent>(final_exponent)
440         Записывает в final_exponent значение 0
442     Вызывает copy_and_round(*this, q.backend())
443     Если (ss != sign())
444       Вызывает negate()
445     Выходит из ближайшего цикла или switch — break;
363   Условие продолжения — (true)
451 Обновляет final_exponent операцией += с exponent()
452 Если (final_exponent > cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent)
455   Записывает в exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
456   Записывает в bits() значение limb_type(0)
458 Иначе
458   Если (final_exponent < cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent)
461     Записывает в exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
462     Записывает в bits() значение limb_type(0)
463     Вложенное определение — sign() = 0;
465   Иначе
467     Записывает в exponent() значение static_cast<Exponent>(final_exponent)
469 Возвращает *this
```

<a id="sym-1700089"></a>

## boost::multiprecision::backends::cpp_bin_float::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float/io.hpp, строка 473 · function

```
std::string boost::multiprecision::backends::cpp_bin_float::str(std::streamsize dig,std::ios_base::fmtflags f) const
```

AST · строки 473–695

```
475 Объявляет — bool scientific = (f & std::ios_base::scientific) == std::ios_base::scientific;
476 Объявляет — bool fixed = !scientific && (f & std::ios_base::fixed);
478 Если (dig == 0 && !fixed)
479   Записывает в dig значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::max_digits10
481 Объявляет — std::string s;
483 Если (exponent() <= cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent)
486   Объявляет — std::intmax_t shift = (std::intmax_t)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - (std::intmax_t)exponent() - 1;
487   Объявляет — std::intmax_t digits_wanted = static_cast<int>(dig);
488   Объявляет — std::intmax_t base10_exp = exponent() >= 0 ? static_cast<std::intmax_t>(std::floor(0.30103 * exponent())) : static_cast<std::intmax_t>(std::ceil(0.30103 * exponent()));
494   Если (fixed)
495     Обновляет digits_wanted операцией += с 1 + base10_exp
496   Если (scientific)
497     Обновляет digits_wanted операцией += с 1
498   Если (digits_wanted < -1)
501     Записывает в s значение "0"
502     Если (sign())
503       Вызывает s.insert(static_cast<std::string::size_type>(0), 1, '-')
504     Вызывает boost::multiprecision::detail::format_float_string(s, base10_exp, dig, f, true)
505     Возвращает s
511   Объявляет — std::intmax_t power10 = digits_wanted - base10_exp - 1;
516   Обновляет shift операцией -= с power10
517   Объявляет — cpp_int i;
518   Объявляет — int roundup = 0;
519   Объявляет — constexpr std::size_t limb_bits = sizeof(limb_type) * CHAR_BIT;
529   Ветка препроцессора — #ifdef BOOST_MP_STRESS_IO
530     Объявляет — std::intmax_t max_bits = cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count + 32;
531     Ветка препроцессора — #else
532       Объявляет — std::intmax_t max_bits = cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count + ((cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count % limb_bits) ? (limb_bits - cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count % limb_bits) : 0) + limb_bits;
533       Если (power10)
535         Объявляет — const std::uintmax_t abs_power10 = static_cast<std::uintmax_t>(boost::multiprecision::detail::abs(power10));
536         Объявляет — const std::intmax_t msb_div8 = static_cast<std::intmax_t>(msb(abs_power10) / 8u);
538         Обновляет max_bits операцией += с (msb_div8 * static_cast<std::intmax_t>(limb_bits))
541   Тело цикла — do
543     Объявляет — std::int64_t error = 0;
544     Объявляет — std::intmax_t calc_exp = 0;
548     Записывает в i значение bits()
549     Если (shift < 0)
551       Если (power10 >= 0)
555         Вызывает BOOST_MP_ASSERT(power10 <= (std::intmax_t)INT_MAX)
556         Обновляет i операцией <<= с -shift
557         Если (power10)
558           Обновляет i операцией *= с pow(cpp_int(5), static_cast<unsigned>(power10))
560       Иначе
560         Если (power10 < 0)
562           Объявляет — cpp_int d;
563           Записывает в calc_exp значение boost::multiprecision::cpp_bf_io_detail::restricted_pow(d, cpp_int(5), -power10, max_bits, error)
564           Обновляет shift операцией += с calc_exp
565           Вызывает BOOST_MP_ASSERT(shift < 0)
566           Обновляет i операцией <<= с -shift
567           Объявляет — cpp_int r;
568           Вызывает divide_qr(i, d, i, r)
569           Записывает в roundup значение boost::multiprecision::cpp_bf_io_detail::get_round_mode(r, d, error, i)
570           Если (roundup < 0)
572             Ветка препроцессора — #ifdef BOOST_MP_STRESS_IO
573               Обновляет max_bits операцией += с 32
574               Ветка препроцессора — #else
575                 Обновляет max_bits операцией *= с 2
577             Записывает в shift значение (std::intmax_t)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - exponent() - 1 - power10
578             Переходит к следующей итерации — continue;
582     Иначе
587       Если (power10 > 0)
589         Если (power10)
591           Объявляет — cpp_int t;
592           Записывает в calc_exp значение boost::multiprecision::cpp_bf_io_detail::restricted_pow(t, cpp_int(5), power10, max_bits, error)
593           Обновляет calc_exp операцией += с boost::multiprecision::cpp_bf_io_detail::restricted_multiply(i, i, t, max_bits, error)
594           Обновляет shift операцией -= с calc_exp
596         Если ((shift < 0) || ((shift == 0) && error))
600           Ветка препроцессора — #ifdef BOOST_MP_STRESS_IO
601             Обновляет max_bits операцией += с 32
602             Ветка препроцессора — #else
603               Обновляет max_bits операцией *= с 2
605           Записывает в shift значение (std::intmax_t)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - exponent() - 1 - power10
606           Переходит к следующей итерации — continue;
608         Если (shift)
610           Записывает в roundup значение boost::multiprecision::cpp_bf_io_detail::get_round_mode(i, shift - 1, error)
611           Если (roundup < 0)
613             Ветка препроцессора — #ifdef BOOST_MP_STRESS_IO
614               Обновляет max_bits операцией += с 32
615               Ветка препроцессора — #else
616                 Обновляет max_bits операцией *= с 2
618             Записывает в shift значение (std::intmax_t)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - exponent() - 1 - power10
619             Переходит к следующей итерации — continue;
621           Обновляет i операцией >>= с shift
624       Иначе
629         Объявляет — cpp_int r;
630         Вызывает BOOST_MP_ASSERT(-power10 < INT_MAX)
631         Объявляет — cpp_int d = pow(cpp_int(5), static_cast<unsigned>(-power10));
632         Обновляет d операцией <<= с shift
633         Вызывает divide_qr(i, d, i, r)
634         Обновляет r операцией <<= с 1
635         Объявляет — int c = r.compare(d);
636         Записывает в roundup значение c < 0 ? 0 : c == 0 ? 1 : 2
639     Записывает в s значение i.str(0, std::ios_base::fmtflags(0))
645     Объявляет — std::intmax_t digits_got = i ? static_cast<std::intmax_t>(s.size()) : 0;
646     Если (digits_got != digits_wanted)
648       Обновляет base10_exp операцией += с digits_got - digits_wanted
649       Если (fixed)
650         Записывает в digits_wanted значение digits_got
651       Записывает в power10 значение digits_wanted - base10_exp - 1
652       Записывает в shift значение (std::intmax_t)cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count - exponent() - 1 - power10
653       Если (fixed)
654         Выходит из ближайшего цикла или switch — break;
655       Записывает в roundup значение 0
657     Иначе
658       Выходит из ближайшего цикла или switch — break;
541   Условие продолжения — (true)
666   Если ((roundup == 2) || ((roundup == 1) && ((s[s.size() - 1] - '0') & 1)))
668     Вызывает boost::multiprecision::detail::round_string_up_at(s, static_cast<int>(s.size() - 1), base10_exp)
671   Если (sign())
672     Вызывает s.insert(static_cast<std::string::size_type>(0), 1, '-')
674   Вызывает boost::multiprecision::detail::format_float_string(s, base10_exp, dig, f, false)
676 Иначе
678   Выбор ветви — switch (exponent())
680     Ветка exponent_zero
681       Записывает в s значение sign() ? "-0" : f & std::ios_base::showpos ? "+0" : "0"
682       Вызывает boost::multiprecision::detail::format_float_string(s, 0, dig, f, true)
683       Выходит из ближайшего цикла или switch — break;
684     Ветка exponent_nan
685       Записывает в s значение "nan"
686       Выходит из ближайшего цикла или switch — break;
687     Ветка exponent_infinity
688       Записывает в s значение sign() ? "-inf" : f & std::ios_base::showpos ? "+inf" : "inf"
689       Выходит из ближайшего цикла или switch — break;
690     Ветка default
691       Выходит из ближайшего цикла или switch — break;
694 Возвращает s
```

<a id="sym-1700090"></a>

## boost::multiprecision::backends::eval_exp_taylor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float/transcendental.hpp, строка 14 · function

```
void boost::multiprecision::backends::eval_exp_taylor(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 14–34

```
16 Объявляет — constexpr std::ptrdiff_t bits = cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count;
20 Записывает в res значение limb_type(0)
21 Объявляет — cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> num(arg), denom, t;
22 Записывает в denom значение limb_type(1)
23 Вызывает eval_add(res, num)
25 Цикл — for (std::size_t k = 2;; ++k)
27   Вызывает eval_multiply(denom, k)
28   Вызывает eval_multiply(num, arg)
29   Вызывает eval_divide(t, num, denom)
30   Вызывает eval_add(res, t)
31   Если (eval_is_zero(t) || (res.exponent() - bits > t.exponent()))
32     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1700091"></a>

## boost::multiprecision::backends::eval_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float/transcendental.hpp, строка 37 · function

```
void boost::multiprecision::backends::eval_exp(cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & res,const cpp_bin_float<Digits,DigitBase,Allocator,Exponent,MinE,MaxE> & arg)
```

AST · строки 37–153

```
65 Объявляет — using default_ops::eval_add;
66 Объявляет — using default_ops::eval_convert_to;
67 Объявляет — using default_ops::eval_increment;
68 Объявляет — using default_ops::eval_multiply;
69 Объявляет — using default_ops::eval_subtract;
71 Объявляет — int type = eval_fpclassify(arg);
72 Объявляет — bool isneg = eval_get_sign(arg) < 0;
73 Если (type == static_cast<int>(FP_NAN))
75   Записывает в res значение arg
76   Записывает в errno значение EDOM
77   Завершает вызов без значения
79 Иначе
79   Если (type == static_cast<int>(FP_INFINITE))
81     Записывает в res значение arg
82     Если (isneg)
83       Записывает в res значение limb_type(0u)
84     Иначе
85       Записывает в res значение arg
86     Завершает вызов без значения
88   Иначе
88     Если (type == static_cast<int>(FP_ZERO))
90       Записывает в res значение limb_type(1)
91       Завершает вызов без значения
93 Объявляет — cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> t, n;
94 Если (isneg)
96   Записывает в t значение arg
97   Вызывает t.negate()
98   Вызывает eval_exp(res, t)
99   Вызывает t.swap(res)
100   Записывает в res значение limb_type(1)
101   Вызывает eval_divide(res, t)
102   Завершает вызов без значения
105 Вызывает eval_divide(n, arg, default_ops::get_constant_ln2<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> >())
106 Вызывает eval_floor(n, n)
107 Вызывает eval_multiply(t, n, default_ops::get_constant_ln2<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> >())
108 Вызывает eval_subtract(t, arg)
109 Вызывает t.negate()
110 Если (t.compare(default_ops::get_constant_ln2<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> >()) > 0)
114   Вызывает eval_increment(n)
115   Записывает в t значение limb_type(0)
117 Если (eval_get_sign(t) < 0)
121   Записывает в t значение limb_type(0)
124 Объявляет — Exponent k, nn;
125 Вызывает eval_convert_to(&nn, n)
127 Если (nn == (std::numeric_limits<Exponent>::max)())
130   Записывает в res значение std::numeric_limits<number<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> > >::infinity().backend()
131   Завершает вызов без значения
134 Вызывает BOOST_MP_ASSERT(t.compare(default_ops::get_constant_ln2<cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE> >()) < 0)
136 Записывает в k значение nn ? Exponent(1) << (msb(nn) / 2) : 0
137 Записывает в k значение (std::min)(k, (Exponent)(cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::bit_count / 4))
138 Вызывает eval_ldexp(t, t, -k)
140 Вызывает eval_exp_taylor(res, t)
144 Цикл — for (Exponent s = 0; s < k; ++s)
146   Вызывает t.swap(res)
147   Вызывает eval_multiply(res, t, t)
148   Вызывает eval_ldexp(t, t, 1)
149   Вызывает eval_add(res, t)
151 Вызывает eval_add(res, limb_type(1))
152 Вызывает eval_ldexp(res, res, nn)
```

<a id="sym-1700092"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 145 · function

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float(fpclass_type c)
```

AST · строки 145–149

```
145 Инициализирует — : data(), exp(static_cast<exponent_type>(0)), neg(false), fpclass(c), prec_elem(cpp_dec_float_elem_number)
149 Пустое тело функции.
```

<a id="sym-1700093"></a>

## boost::multiprecision::backends::cpp_dec_float::from_lst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 153 · function

```
cpp_dec_float boost::multiprecision::backends::cpp_dec_float::from_lst(std::initializer_list<std::uint32_t> lst,const exponent_type e=0,const bool n=false)
```

AST · строки 153–166

```
157 Объявляет — cpp_dec_float a;
159 Записывает в a.data значение array_type(lst)
160 Записывает в a.exp значение e
161 Записывает в a.neg значение n
162 Записывает в a.fpclass значение cpp_dec_float_finite
163 Записывает в a.prec_elem значение cpp_dec_float_elem_number
165 Возвращает a
```

<a id="sym-1700094"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 170 · function

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float()
```

AST · строки 170–174

```
170 Инициализирует — : data(), exp(static_cast<exponent_type>(0)), neg(false), fpclass(cpp_dec_float_finite), prec_elem(cpp_dec_float_elem_number)
174 Пустое тело функции.
```

<a id="sym-1700095"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 176 · function

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float(const char * s)
```

AST · строки 176–183

```
176 Инициализирует — : data(), exp(static_cast<exponent_type>(0)), neg(false), fpclass(cpp_dec_float_finite), prec_elem(cpp_dec_float_elem_number)
182 Записывает в *this значение s
```

<a id="sym-1700096"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 186 · function

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float(I i,typename std::enable_if<boost::multiprecision::detail::is_unsigned<I>::value && (sizeof (I)<=sizeof (long long))>::type * =nullptr)
```

AST · строки 186–195

```
188 Инициализирует — : data(), exp(static_cast<exponent_type>(0)), neg(false), fpclass(cpp_dec_float_finite), prec_elem(cpp_dec_float_elem_number)
194 Вызывает from_unsigned_long_long(i)
```

<a id="sym-1700097"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 198 · function

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float(I i,typename std::enable_if<(boost::multiprecision::detail::is_signed<I>::value && boost::multiprecision::detail::is_integral<I>::value && (sizeof (I)<=sizeof (long long)))>::type * =nullptr)
```

AST · строки 198–215

```
202 Инициализирует — : data(), exp(static_cast<exponent_type>(0)), neg(false), fpclass(cpp_dec_float_finite), prec_elem(cpp_dec_float_elem_number)
208 Если (i < 0)
210   Вызывает from_unsigned_long_long(boost::multiprecision::detail::unsigned_abs(i))
211   Вызывает negate()
213 Иначе
214   Вызывает from_unsigned_long_long(static_cast<unsigned long long>(i))
```

<a id="sym-1700098"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 217 · function

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float(const cpp_dec_float & f)
```

AST · строки 217–222

```
218 Инициализирует — : data(f.data), exp(f.exp), neg(f.neg), fpclass(f.fpclass), prec_elem(f.prec_elem)
222 Пустое тело функции.
```

<a id="sym-1700099"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 225 · function

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float(const cpp_dec_float<D,ET,A> & f,typename std::enable_if<D<=Digits10>::type * =nullptr)
```

AST · строки 225–233

```
226 Инициализирует — : data(), exp(f.exp), neg(f.neg), fpclass(static_cast<fpclass_type>(static_cast<int>(f.fpclass))), prec_elem(cpp_dec_float_elem_number)
232 Вызывает std::copy(f.data.begin(), f.data.begin() + f.prec_elem, data.begin())
```

<a id="sym-1700100"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 235 · function

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float(const cpp_dec_float<D,ET,A> & f,typename std::enable_if<!(D<=Digits10)>::type * =nullptr)
```

AST · строки 235–244

```
236 Инициализирует — : data(), exp(f.exp), neg(f.neg), fpclass(static_cast<fpclass_type>(static_cast<int>(f.fpclass))), prec_elem(cpp_dec_float_elem_number)
243 Вызывает std::copy(f.data.begin(), f.data.begin() + prec_elem, data.begin())
```

<a id="sym-1700101"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 247 · function

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float(const F val,typename std::enable_if<std::is_floating_point<F>::value>::type * =nullptr)
```

AST · строки 247–255

```
248 Инициализирует — : data(), exp(static_cast<exponent_type>(0)), neg(false), fpclass(cpp_dec_float_finite), prec_elem(cpp_dec_float_elem_number)
254 Записывает в *this значение val
```

<a id="sym-1700102"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 257 · prototype

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float(const double mantissa,const exponent_type exponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1700103"></a>

## boost::multiprecision::backends::cpp_dec_float::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 259 · function

```
std::size_t boost::multiprecision::backends::cpp_dec_float::hash() const
```

AST · строки 259–266

```
261 Объявляет — std::size_t result = 0;
262 Цикл — for (int i = 0; i < prec_elem; ++i)
263   Вызывает boost::multiprecision::detail::hash_combine(result, data[i])
264 Вызывает boost::multiprecision::detail::hash_combine(result, exp, neg, static_cast<std::size_t>(fpclass))
265 Возвращает result
```

<a id="sym-1700104"></a>

## boost::multiprecision::backends::cpp_dec_float::nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 269 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::nan()
```

Границы Ctags · строки 269–269

```
269 Объявляет — static const cpp_dec_float val(cpp_dec_float_NaN);
269 Возвращает val
```

<a id="sym-1700105"></a>

## boost::multiprecision::backends::cpp_dec_float::inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 270 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::inf()
```

Границы Ctags · строки 270–270

```
270 Объявляет — static const cpp_dec_float val(cpp_dec_float_inf);
270 Возвращает val
```

<a id="sym-1700106"></a>

## boost::multiprecision::backends::cpp_dec_float::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 273 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::zero()
```

Границы Ctags · строки 273–273

```
273 Объявляет — static const cpp_dec_float val(from_lst({ std::uint32_t(0u) }));
273 Возвращает val
```

<a id="sym-1700107"></a>

## boost::multiprecision::backends::cpp_dec_float::one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 274 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::one()
```

Границы Ctags · строки 274–274

```
274 Объявляет — static const cpp_dec_float val(from_lst({ std::uint32_t(1u) }));
274 Возвращает val
```

<a id="sym-1700108"></a>

## boost::multiprecision::backends::cpp_dec_float::two

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 275 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::two()
```

Границы Ctags · строки 275–275

```
275 Объявляет — static const cpp_dec_float val(from_lst({ std::uint32_t(2u) }));
275 Возвращает val
```

<a id="sym-1700109"></a>

## boost::multiprecision::backends::cpp_dec_float::half

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 276 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::half()
```

Границы Ctags · строки 276–276

```
276 Объявляет — static const cpp_dec_float val(from_lst({ std::uint32_t(cpp_dec_float_elem_mask / 2)}, -8));
276 Возвращает val
```

<a id="sym-1700110"></a>

## boost::multiprecision::backends::cpp_dec_float::double_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 278 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::double_min()
```

Границы Ctags · строки 278–278

```
278 Объявляет — static const cpp_dec_float val((std::numeric_limits<double>::min)());
278 Возвращает val
```

<a id="sym-1700111"></a>

## boost::multiprecision::backends::cpp_dec_float::double_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 279 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::double_max()
```

Границы Ctags · строки 279–279

```
279 Объявляет — static const cpp_dec_float val((std::numeric_limits<double>::max)());
279 Возвращает val
```

<a id="sym-1700112"></a>

## boost::multiprecision::backends::cpp_dec_float::long_double_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 281 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::long_double_min()
```

Границы Ctags · строки 281–289

```
283 Ветка препроцессора — #ifdef BOOST_MATH_NO_LONG_DOUBLE_MATH_FUNCTIONS
284   Объявляет — static const cpp_dec_float val(static_cast<long double>((std::numeric_limits<double>::min)()));
285   Ветка препроцессора — #else
286     Объявляет — static const cpp_dec_float val((std::numeric_limits<long double>::min)());
288 Возвращает val
```

<a id="sym-1700113"></a>

## boost::multiprecision::backends::cpp_dec_float::long_double_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 291 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::long_double_max()
```

Границы Ctags · строки 291–299

```
293 Ветка препроцессора — #ifdef BOOST_MATH_NO_LONG_DOUBLE_MATH_FUNCTIONS
294   Объявляет — static const cpp_dec_float val(static_cast<long double>((std::numeric_limits<double>::max)()));
295   Ветка препроцессора — #else
296     Объявляет — static const cpp_dec_float val((std::numeric_limits<long double>::max)());
298 Возвращает val
```

<a id="sym-1700114"></a>

## boost::multiprecision::backends::cpp_dec_float::long_long_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 301 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::long_long_max()
```

Границы Ctags · строки 301–301

```
301 Объявляет — static const cpp_dec_float val((std::numeric_limits<long long>::max)());
301 Возвращает val
```

<a id="sym-1700115"></a>

## boost::multiprecision::backends::cpp_dec_float::long_long_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 302 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::long_long_min()
```

Границы Ctags · строки 302–302

```
302 Объявляет — static const cpp_dec_float val((std::numeric_limits<long long>::min)());
302 Возвращает val
```

<a id="sym-1700116"></a>

## boost::multiprecision::backends::cpp_dec_float::ulong_long_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 303 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::ulong_long_max()
```

Границы Ctags · строки 303–303

```
303 Объявляет — static const cpp_dec_float val((std::numeric_limits<unsigned long long>::max)());
303 Возвращает val
```

<a id="sym-1700117"></a>

## boost::multiprecision::backends::cpp_dec_float::eps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 305 · function

```
const cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::eps()
```

Границы Ctags · строки 305–319

```
307 Объявляет — static const cpp_dec_float val ( from_lst ( { (std::uint32_t) detail::pow10_maker((std::uint32_t) ((std::int32_t) (INT32_C(1) + (std::int32_t) (((cpp_dec_float_digits10 / cpp_dec_float_elem_digits10) + ((cpp_dec_float_digits10 % cpp_dec_float_elem_digits10) != 0 ? 1 : 0)) * cpp_dec_float_elem_digits10)) - cpp_dec_float_digits10)) }, -(exponent_type) (((cpp_dec_float_digits10 / cpp_dec_float_elem_digits10) + ((cpp_dec_float_digits10 % cpp_dec_float_elem_digits10) != 0 ? 1 : 0)) * cpp_dec_float_elem_digits10) ) );
318 Возвращает val
```

<a id="sym-1700118"></a>

## boost::multiprecision::backends::cpp_dec_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 322 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator =(const cpp_dec_float & v)
```

Границы Ctags · строки 322–330

```
324 Записывает в data значение v.data
325 Записывает в exp значение v.exp
326 Записывает в neg значение v.neg
327 Записывает в fpclass значение v.fpclass
328 Записывает в prec_elem значение v.prec_elem
329 Возвращает *this
```

<a id="sym-1700119"></a>

## boost::multiprecision::backends::cpp_dec_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 333 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator =(const cpp_dec_float<D> & f)
```

Границы Ctags · строки 333–343

```
335 Записывает в exp значение f.exp
336 Записывает в neg значение f.neg
337 Записывает в fpclass значение static_cast<enum_fpclass_type>(static_cast<int>(f.fpclass))
338 Объявляет — unsigned elems = (std::min)(f.prec_elem, cpp_dec_float_elem_number);
339 Вызывает std::copy(f.data.begin(), f.data.begin() + elems, data.begin())
340 Вызывает std::fill(data.begin() + elems, data.end(), 0)
341 Записывает в prec_elem значение cpp_dec_float_elem_number
342 Возвращает *this
```

<a id="sym-1700120"></a>

## boost::multiprecision::backends::cpp_dec_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 345 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator =(long long v)
```

Границы Ctags · строки 345–359

```
347 Если (v < 0)
349   Вызывает from_unsigned_long_long(boost::multiprecision::detail::unsigned_abs(v))
350   Вызывает negate()
352 Иначе
354   Операция — using local_ulonglong_type = typename boost::multiprecision::detail::make_unsigned<long long>::type;
356   Вызывает from_unsigned_long_long(static_cast<local_ulonglong_type>(v))
358 Возвращает *this
```

<a id="sym-1700121"></a>

## boost::multiprecision::backends::cpp_dec_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 361 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator =(unsigned long long v)
```

Границы Ctags · строки 361–365

```
363 Вызывает from_unsigned_long_long(v)
364 Возвращает *this
```

<a id="sym-1700122"></a>

## boost::multiprecision::backends::cpp_dec_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 367 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator =(int128_type v)
```

Границы Ctags · строки 367–373

```
369 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(v)
370 Если (v < 0)
371   Вызывает negate()
372 Возвращает *this
```

<a id="sym-1700123"></a>

## boost::multiprecision::backends::cpp_dec_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 375 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator =(uint128_type v)
```

Границы Ctags · строки 375–395

```
377 Объявляет — using default_ops::eval_add;
378 Объявляет — using default_ops::eval_multiply;
380 Объявляет — constexpr unsigned bit_shift = sizeof(unsigned long long) * CHAR_BIT;
381 Объявляет — constexpr uint128_type mask = (static_cast<uint128_type>(1u) << bit_shift) - 1;
383 Записывает в *this значение static_cast<unsigned long long>(v & mask)
385 Обновляет v операцией >>= с bit_shift
387 Цикл с условием — while (v)
389   Объявляет — cpp_dec_float t(static_cast<unsigned long long>(v & mask));
390   Вызывает eval_multiply(t, cpp_dec_float::pow2(bit_shift))
391   Вызывает eval_add(*this, t)
392   Обновляет v операцией >>= с bit_shift
394 Возвращает *this
```

<a id="sym-1700124"></a>

## boost::multiprecision::backends::cpp_dec_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 399 · prototype

```
std::enable_if<std::is_floating_point<Float>::value,cpp_dec_float &>::type boost::multiprecision::backends::cpp_dec_float::operator =(Float v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1700125"></a>

## boost::multiprecision::backends::cpp_dec_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 401 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator =(const char * v)
```

Границы Ctags · строки 401–405

```
403 Вызывает rd_string(v)
404 Возвращает *this
```

<a id="sym-1700126"></a>

## boost::multiprecision::backends::cpp_dec_float::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 407 · prototype

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator +=(const cpp_dec_float & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1700127"></a>

## boost::multiprecision::backends::cpp_dec_float::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 408 · prototype

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator -=(const cpp_dec_float & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1700128"></a>

## boost::multiprecision::backends::cpp_dec_float::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 409 · prototype

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator *=(const cpp_dec_float & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1700129"></a>

## boost::multiprecision::backends::cpp_dec_float::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 410 · prototype

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator /=(const cpp_dec_float & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1700130"></a>

## boost::multiprecision::backends::cpp_dec_float::add_unsigned_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 412 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::add_unsigned_long_long(const unsigned long long n)
```

Границы Ctags · строки 412–417

```
414 Объявляет — cpp_dec_float t;
415 Вызывает t.from_unsigned_long_long(n)
416 Возвращает *this += t
```

<a id="sym-1700131"></a>

## boost::multiprecision::backends::cpp_dec_float::sub_unsigned_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 419 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::sub_unsigned_long_long(const unsigned long long n)
```

Границы Ctags · строки 419–424

```
421 Объявляет — cpp_dec_float t;
422 Вызывает t.from_unsigned_long_long(n)
423 Возвращает *this -= t
```

<a id="sym-1700132"></a>

## boost::multiprecision::backends::cpp_dec_float::mul_unsigned_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 426 · prototype

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::mul_unsigned_long_long(const unsigned long long n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1700133"></a>

## boost::multiprecision::backends::cpp_dec_float::div_unsigned_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 427 · prototype

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::div_unsigned_long_long(const unsigned long long n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1700134"></a>

## boost::multiprecision::backends::cpp_dec_float::calculate_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 430 · prototype

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::calculate_inv()
```

Комментарий исходника

```
Elementary primitives.
```

<a id="sym-1700135"></a>

## boost::multiprecision::backends::cpp_dec_float::calculate_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 431 · prototype

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::calculate_sqrt()
```

Реализация для этой записи пока не установлена.

<a id="sym-1700136"></a>

## boost::multiprecision::backends::cpp_dec_float::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 433 · function

```
void boost::multiprecision::backends::cpp_dec_float::negate()
```

AST · строки 433–437

```
435 Если (!iszero())
436   Записывает в neg значение !neg
```

<a id="sym-1700137"></a>

## boost::multiprecision::backends::cpp_dec_float::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 440 · function

```
bool isnan boost::multiprecision::backends::cpp_dec_float::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 440–440

```
440 Возвращает (fpclass == cpp_dec_float_NaN)
```

<a id="sym-1700138"></a>

## boost::multiprecision::backends::cpp_dec_float::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 441 · function

```
bool isinf boost::multiprecision::backends::cpp_dec_float::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 441–441

```
441 Возвращает (fpclass == cpp_dec_float_inf)
```

<a id="sym-1700139"></a>

## boost::multiprecision::backends::cpp_dec_float::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 442 · function

```
bool isfinite boost::multiprecision::backends::cpp_dec_float::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 442–442

```
442 Возвращает (fpclass == cpp_dec_float_finite)
```

<a id="sym-1700140"></a>

## boost::multiprecision::backends::cpp_dec_float::iszero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 444 · function

```
bool boost::multiprecision::backends::cpp_dec_float::iszero() const
```

AST · строки 444–447

```
446 Возвращает ((fpclass == cpp_dec_float_finite) && (data[0u] == 0u))
```

<a id="sym-1700141"></a>

## boost::multiprecision::backends::cpp_dec_float::isone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 449 · prototype

```
bool boost::multiprecision::backends::cpp_dec_float::isone() const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700187)

<a id="sym-1700142"></a>

## boost::multiprecision::backends::cpp_dec_float::isint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 450 · prototype

```
bool boost::multiprecision::backends::cpp_dec_float::isint() const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700188)

<a id="sym-1700143"></a>

## boost::multiprecision::backends::cpp_dec_float::isneg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 451 · function

```
bool boost::multiprecision::backends::cpp_dec_float::isneg() const
```

AST · строки 451–451

```
451 Возвращает neg
```

<a id="sym-1700144"></a>

## boost::multiprecision::backends::cpp_dec_float::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 454 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator ++()
```

Границы Ctags · строки 454–457

```
456 Возвращает *this += one()
```

<a id="sym-1700145"></a>

## boost::multiprecision::backends::cpp_dec_float::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 459 · function

```
cpp_dec_float & boost::multiprecision::backends::cpp_dec_float::operator --()
```

Границы Ctags · строки 459–462

```
461 Возвращает *this -= one()
```

<a id="sym-1700146"></a>

## boost::multiprecision::backends::cpp_dec_float::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 464 · prototype

```
std::string boost::multiprecision::backends::cpp_dec_float::str(std::intmax_t digits,std::ios_base::fmtflags f) const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700197)

<a id="sym-1700147"></a>

## boost::multiprecision::backends::cpp_dec_float::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 466 · prototype

```
int boost::multiprecision::backends::cpp_dec_float::compare(const cpp_dec_float & v) const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700186)

<a id="sym-1700148"></a>

## boost::multiprecision::backends::cpp_dec_float::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 469 · function

```
int boost::multiprecision::backends::cpp_dec_float::compare(const V & v) const
```

AST · строки 469–474

```
471 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> t;
472 Записывает в t значение v
473 Возвращает compare(t)
```

<a id="sym-1700149"></a>

## boost::multiprecision::backends::cpp_dec_float::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 476 · function

```
void boost::multiprecision::backends::cpp_dec_float::swap(cpp_dec_float & v)
```

AST · строки 476–483

```
478 Вызывает data.swap(v.data)
479 Вызывает std::swap(exp, v.exp)
480 Вызывает std::swap(neg, v.neg)
481 Вызывает std::swap(fpclass, v.fpclass)
482 Вызывает std::swap(prec_elem, v.prec_elem)
```

<a id="sym-1700150"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 485 · prototype

```
double boost::multiprecision::backends::cpp_dec_float::extract_double() const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700190)

<a id="sym-1700151"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_long_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 486 · prototype

```
long double boost::multiprecision::backends::cpp_dec_float::extract_long_double() const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700191)

<a id="sym-1700152"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_signed_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 487 · prototype

```
long long boost::multiprecision::backends::cpp_dec_float::extract_signed_long_long() const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700192)

<a id="sym-1700153"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_unsigned_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 488 · prototype

```
unsigned long long boost::multiprecision::backends::cpp_dec_float::extract_unsigned_long_long() const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700193)

<a id="sym-1700154"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_signed_int128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 490 · prototype

```
int128_type boost::multiprecision::backends::cpp_dec_float::extract_signed_int128() const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700194)

<a id="sym-1700155"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_unsigned_int128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 491 · prototype

```
uint128_type boost::multiprecision::backends::cpp_dec_float::extract_unsigned_int128() const
```

[Разбор связанной реализации](symbols-1701.md#sym-1700195)

<a id="sym-1700156"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_parts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 493 · prototype

```
void boost::multiprecision::backends::cpp_dec_float::extract_parts(double & mantissa,exponent_type & exponent) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1325](symbols-1701.md#sym-1700185)

<a id="sym-1700157"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_integer_part

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 494 · prototype

```
cpp_dec_float boost::multiprecision::backends::cpp_dec_float::extract_integer_part() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1700158"></a>

## boost::multiprecision::backends::cpp_dec_float::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 496 · function

```
void boost::multiprecision::backends::cpp_dec_float::precision(const std::int32_t prec_digits)
```

AST · строки 496–503

```
498 Объявляет — const std::int32_t elems = static_cast<std::int32_t>( static_cast<std::int32_t>(prec_digits / cpp_dec_float_elem_digits10) + (((prec_digits % cpp_dec_float_elem_digits10) != 0) ? 1 : 0));
502 Записывает в prec_elem значение (std::min)(cpp_dec_float_elem_number, (std::max)(elems, static_cast<std::int32_t>(2)))
```

<a id="sym-1700159"></a>

## boost::multiprecision::backends::cpp_dec_float::pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 504 · prototype

```
cpp_dec_float boost::multiprecision::backends::cpp_dec_float::pow2(long long i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1700160"></a>

## boost::multiprecision::backends::cpp_dec_float::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 505 · function

```
exponent_type boost::multiprecision::backends::cpp_dec_float::order() const
```

AST · строки 505–554

```
507 Объявляет — const bool bo_order_is_zero = ((!(isfinite)()) || (data[0] == static_cast<std::uint32_t>(0u)));
511 Объявляет — exponent_type prefix = 0;
513 Если (data[0] >= 100000UL)
515   Если (data[0] >= 10000000UL)
517     Если (data[0] >= 100000000UL)
519       Если (data[0] >= 1000000000UL)
520         Записывает в prefix значение 9
521       Иначе
522         Записывает в prefix значение 8
524     Иначе
525       Записывает в prefix значение 7
527   Иначе
529     Если (data[0] >= 1000000UL)
530       Записывает в prefix значение 6
531     Иначе
532       Записывает в prefix значение 5
535 Иначе
537   Если (data[0] >= 1000UL)
539     Если (data[0] >= 10000UL)
540       Записывает в prefix значение 4
541     Иначе
542       Записывает в prefix значение 3
544   Иначе
546     Если (data[0] >= 100)
547       Записывает в prefix значение 2
548     Иначе
548       Если (data[0] >= 10)
549         Записывает в prefix значение 1
553 Возвращает (bo_order_is_zero ? static_cast<exponent_type>(0) : static_cast<exponent_type>(exp + prefix))
```

<a id="sym-1700161"></a>

## boost::multiprecision::backends::cpp_dec_float::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 558 · function

```
void boost::multiprecision::backends::cpp_dec_float::serialize(Archive & ar,const unsigned int)
```

AST · строки 558–566

```
560 Цикл — for (unsigned i = 0; i < data.size(); ++i)
561   Операция — ar& boost::make_nvp("digit", data[i])
562 Операция — ar& boost::make_nvp("exponent", exp)
563 Операция — ar& boost::make_nvp("sign", neg)
564 Операция — ar& boost::make_nvp("class-type", fpclass)
565 Операция — ar& boost::make_nvp("precision", prec_elem)
```

<a id="sym-1700162"></a>

## boost::multiprecision::backends::cpp_dec_float::data_elem_is_non_zero_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 570 · function

```
bool boost::multiprecision::backends::cpp_dec_float::data_elem_is_non_zero_predicate(const std::uint32_t & d)
```

AST · строки 570–570

```
570 Возвращает (d != static_cast<std::uint32_t>(0u))
```

<a id="sym-1700163"></a>

## boost::multiprecision::backends::cpp_dec_float::data_elem_is_non_nine_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 571 · function

```
bool boost::multiprecision::backends::cpp_dec_float::data_elem_is_non_nine_predicate(const std::uint32_t & d)
```

AST · строки 571–571

```
571 Возвращает (d != static_cast<std::uint32_t>(cpp_dec_float::cpp_dec_float_elem_mask - 1))
```

<a id="sym-1700164"></a>

## boost::multiprecision::backends::cpp_dec_float::char_is_nonzero_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 572 · function

```
bool boost::multiprecision::backends::cpp_dec_float::char_is_nonzero_predicate(const char & c)
```

AST · строки 572–572

```
572 Возвращает (c != static_cast<char>('0'))
```

<a id="sym-1700165"></a>

## boost::multiprecision::backends::cpp_dec_float::from_unsigned_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 574 · prototype

```
void boost::multiprecision::backends::cpp_dec_float::from_unsigned_long_long(const unsigned long long u)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700201)

<a id="sym-1700166"></a>

## boost::multiprecision::backends::cpp_dec_float::compare_ranges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 578 · prototype

```
int boost::multiprecision::backends::cpp_dec_float::compare_ranges(InputIteratorTypeLeft a,InputIteratorTypeRight b,const std::uint32_t count=cpp_dec_float_elem_number)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700202)

<a id="sym-1700167"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_add_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 582 · prototype

```
std::uint32_t boost::multiprecision::backends::cpp_dec_float::eval_add_n(std::uint32_t * r,const std::uint32_t * u,const std::uint32_t * v,const std::int32_t count)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700203)

<a id="sym-1700168"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_subtract_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 587 · prototype

```
std::uint32_t boost::multiprecision::backends::cpp_dec_float::eval_subtract_n(std::uint32_t * r,const std::uint32_t * u,const std::uint32_t * v,const std::int32_t count)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700204)

<a id="sym-1700169"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_multiply_n_by_n_to_2n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 592 · prototype

```
void boost::multiprecision::backends::cpp_dec_float::eval_multiply_n_by_n_to_2n(std::uint32_t * r,const std::uint32_t * a,const std::uint32_t * b,const std::uint32_t count)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700205)

<a id="sym-1700170"></a>

## boost::multiprecision::backends::cpp_dec_float::mul_loop_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 597 · prototype

```
std::uint32_t boost::multiprecision::backends::cpp_dec_float::mul_loop_n(std::uint32_t * const u,std::uint32_t n,const std::int32_t p)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700206)

<a id="sym-1700171"></a>

## boost::multiprecision::backends::cpp_dec_float::div_loop_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 598 · prototype

```
std::uint32_t boost::multiprecision::backends::cpp_dec_float::div_loop_n(std::uint32_t * const u,std::uint32_t n,const std::int32_t p)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700207)

<a id="sym-1700172"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_propagate_carry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 600 · prototype

```
void boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_propagate_carry(std::uint32_t * t,const std::uint32_t n,const std::uint32_t carry)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700208)

<a id="sym-1700173"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_propagate_borrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 601 · prototype

```
void boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_propagate_borrow(std::uint32_t * t,const std::uint32_t n,const bool has_borrow)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700209)

<a id="sym-1700174"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_n_by_n_to_2n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 602 · prototype

```
void boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_n_by_n_to_2n(std::uint32_t * r,const std::uint32_t * a,const std::uint32_t * b,const std::uint32_t n,std::uint32_t * t)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700210)

<a id="sym-1700175"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_mul_dispatch_multiplication_method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 609 · function

```
void boost::multiprecision::backends::cpp_dec_float::eval_mul_dispatch_multiplication_method(const cpp_dec_float<D,ExponentType,Allocator> & v,const std::int32_t prec_elems_for_multiply,const typename std::enable_if<(D==Digits10)&& (cpp_dec_float<D,ExponentType,Allocator>::cpp_dec_float_elem_number<cpp_dec_float_elems_for_kara)>::type * =nullptr)
```

AST · строки 609–642

```
617 Операция — using array_for_mul_result_type = typename std::conditional<std::is_void<Allocator>::value, detail::static_array <std::uint32_t, std::uint32_t(cpp_dec_float_elem_number * 2)>, detail::dynamic_array<std::uint32_t, std::uint32_t(cpp_dec_float_elem_number * 2), Allocator> >::type;
622 Объявляет — array_for_mul_result_type result;
624 Вызывает eval_multiply_n_by_n_to_2n(result.data(), data.data(), v.data.data(), static_cast<std::uint32_t>(prec_elems_for_multiply))
627 Если (result[0U] != static_cast<std::uint32_t>(0U))
629   Обновляет exp операцией += с static_cast<exponent_type>(cpp_dec_float_elem_digits10)
632   Вызывает std::copy(result.cbegin(), result.cbegin() + static_cast<std::ptrdiff_t>(prec_elems_for_multiply), data.begin())
636 Иначе
638   Вызывает std::copy(result.cbegin() + static_cast<std::ptrdiff_t>(1), result.cbegin() + static_cast<std::ptrdiff_t>(1 + (std::min)(prec_elems_for_multiply, cpp_dec_float_elem_number)), data.begin())
```

<a id="sym-1700176"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_mul_dispatch_multiplication_method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 645 · function

```
void boost::multiprecision::backends::cpp_dec_float::eval_mul_dispatch_multiplication_method(const cpp_dec_float<D,ExponentType,Allocator> & v,const std::int32_t prec_elems_for_multiply,const typename std::enable_if<(D==Digits10)&&!(cpp_dec_float<D,ExponentType,Allocator>::cpp_dec_float_elem_number<cpp_dec_float_elems_for_kara)>::type * =nullptr)
```

AST · строки 645–727

```
651 Если (prec_elems_for_multiply < cpp_dec_float_elems_for_kara)
655   Операция — using array_for_mul_result_type = typename std::conditional<std::is_void<Allocator>::value, detail::static_array <std::uint32_t, std::uint32_t(cpp_dec_float_elem_number * 2)>, detail::dynamic_array<std::uint32_t, std::uint32_t(cpp_dec_float_elem_number * 2), Allocator> >::type;
660   Объявляет — array_for_mul_result_type result;
662   Вызывает eval_multiply_n_by_n_to_2n(result.data(), data.data(), v.data.data(), static_cast<std::uint32_t>(prec_elems_for_multiply))
665   Если (result[0U] != static_cast<std::uint32_t>(0U))
667     Обновляет exp операцией += с static_cast<exponent_type>(cpp_dec_float_elem_digits10)
670     Вызывает std::copy(result.cbegin(), result.cbegin() + static_cast<std::ptrdiff_t>(prec_elems_for_multiply), data.begin())
674   Иначе
676     Вызывает std::copy(result.cbegin() + static_cast<std::ptrdiff_t>(1), result.cbegin() + static_cast<std::ptrdiff_t>(1 + (std::min)(prec_elems_for_multiply, cpp_dec_float_elem_number)), data.begin())
681 Иначе
685   Операция — using array_for_kara_tmp_type = typename std::conditional<std::is_void<Allocator>::value, detail::static_array <std::uint32_t, detail::a029750::a029750_as_constexpr(static_cast<std::uint32_t>(cpp_dec_float_elem_number)) * 8U>, detail::dynamic_array<std::uint32_t, detail::a029750::a029750_as_constexpr(static_cast<std::uint32_t>(cpp_dec_float_elem_number)) * 8U, Allocator> >::type;
691   Объявляет — const std::uint32_t kara_elems_for_multiply = detail::a029750::a029750_as_runtime_value(static_cast<std::uint32_t>(prec_elems_for_multiply));
694   Объявляет — array_for_kara_tmp_type my_kara_mul_pool;
696   Объявляет — std::uint32_t* result = my_kara_mul_pool.data() + (kara_elems_for_multiply * 0U);
697   Объявляет — std::uint32_t* t = my_kara_mul_pool.data() + (kara_elems_for_multiply * 2U);
698   Объявляет — std::uint32_t* u_local = my_kara_mul_pool.data() + (kara_elems_for_multiply * 6U);
699   Объявляет — std::uint32_t* v_local = my_kara_mul_pool.data() + (kara_elems_for_multiply * 7U);
701   Вызывает std::copy( data.cbegin(), data.cbegin() + prec_elems_for_multiply, u_local)
702   Вызывает std::copy(v.data.cbegin(), v.data.cbegin() + prec_elems_for_multiply, v_local)
704   Вызывает eval_multiply_kara_n_by_n_to_2n(result, u_local, v_local, kara_elems_for_multiply, t)
711   Если (result[0U] != static_cast<std::uint32_t>(0U))
713     Обновляет exp операцией += с static_cast<exponent_type>(cpp_dec_float_elem_digits10)
716     Вызывает std::copy(result, result + static_cast<std::ptrdiff_t>(prec_elems_for_multiply), data.begin())
720   Иначе
722     Вызывает std::copy(result + static_cast<std::ptrdiff_t>(1), result + static_cast<std::ptrdiff_t>(1 + (std::min)(prec_elems_for_multiply, cpp_dec_float_elem_number)), data.begin())
```

<a id="sym-1700177"></a>

## boost::multiprecision::backends::cpp_dec_float::rd_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 729 · prototype

```
bool boost::multiprecision::backends::cpp_dec_float::rd_string(const char * const s)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700198)

<a id="sym-1700178"></a>

## boost::multiprecision::backends::cpp_dec_float::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 759 · function

```
cpp_dec_float<Digits10,ExponentType,Allocator> & boost::multiprecision::backends::cpp_dec_float::operator +=(const cpp_dec_float<Digits10,ExponentType,Allocator> & v)
```

Границы Ctags · строки 759–938

```
761 Если ((isnan)())
763   Возвращает *this
766 Если ((isinf)())
768   Если ((v.isinf)() && (isneg() != v.isneg()))
770     Записывает в *this значение nan()
772   Возвращает *this
775 Если (iszero())
777   Возвращает operator=(v)
780 Если ((v.isnan)() || (v.isinf)())
782   Записывает в *this значение v
783   Возвращает *this
787 Объявляет — constexpr exponent_type max_delta_exp = static_cast<exponent_type>((cpp_dec_float_elem_number - 1) * cpp_dec_float_elem_digits10);
790 Объявляет — const exponent_type ofs_exp = static_cast<exponent_type>(exp - v.exp);
793 Если (v.iszero() || (ofs_exp > max_delta_exp))
796   Возвращает *this
798 Иначе
798   Если (ofs_exp < -max_delta_exp)
801     Возвращает operator=(v)
806 Объявляет — typename array_type::pointer p_u = data.data();
807 Объявляет — typename array_type::const_pointer p_v = v.data.data();
808 Объявляет — bool b_copy = false;
809 Объявляет — const std::int32_t ofs = static_cast<std::int32_t>(static_cast<std::int32_t>(ofs_exp) / cpp_dec_float_elem_digits10);
810 Объявляет — array_type n_data;
812 Если (neg == v.neg)
818   Если (ofs >= static_cast<std::int32_t>(0))
820     Вызывает std::copy(v.data.cbegin(), v.data.cend() - static_cast<std::ptrdiff_t>(ofs), n_data.begin() + static_cast<std::ptrdiff_t>(ofs))
821     Вызывает std::fill(n_data.begin(), n_data.begin() + static_cast<std::ptrdiff_t>(ofs), static_cast<std::uint32_t>(0u))
822     Записывает в p_v значение n_data.data()
824   Иначе
826     Вызывает std::copy(data.cbegin(), data.cend() - static_cast<std::ptrdiff_t>(-ofs), n_data.begin() + static_cast<std::ptrdiff_t>(-ofs))
827     Вызывает std::fill(n_data.begin(), n_data.begin() + static_cast<std::ptrdiff_t>(-ofs), static_cast<std::uint32_t>(0u))
828     Записывает в p_u значение n_data.data()
829     Записывает в b_copy значение true
833   Объявляет — const std::uint32_t carry = eval_add_n(p_u, p_u, p_v, cpp_dec_float_elem_number);
835   Если (b_copy)
837     Записывает в data значение n_data
838     Записывает в exp значение v.exp
842   Если (carry != static_cast<std::uint32_t>(0u))
844     Вызывает std::copy_backward(data.cbegin(), data.cend() - static_cast<std::size_t>(1u), data.end())
845     Записывает в data[0] значение carry
846     Обновляет exp операцией += с static_cast<exponent_type>(cpp_dec_float_elem_digits10)
849 Иначе
853   Если ((ofs > static_cast<std::int32_t>(0)) || ((ofs == static_cast<std::int32_t>(0)) && (compare_ranges(data.cbegin(), v.data.cbegin()) > static_cast<std::int32_t>(0))))
859     Вызывает std::copy(v.data.cbegin(), v.data.cend() - static_cast<std::ptrdiff_t>(ofs), n_data.begin() + static_cast<std::ptrdiff_t>(ofs))
860     Вызывает std::fill(n_data.begin(), n_data.begin() + static_cast<std::ptrdiff_t>(ofs), static_cast<std::uint32_t>(0u))
861     Записывает в p_v значение n_data.data()
863   Иначе
865     Если (ofs != static_cast<std::int32_t>(0))
869       Вызывает std::copy_backward(data.cbegin(), data.cend() - static_cast<std::ptrdiff_t>(-ofs), data.end())
870       Вызывает std::fill(data.begin(), data.begin() + static_cast<std::ptrdiff_t>(-ofs), static_cast<std::uint32_t>(0u))
877     Записывает в n_data значение v.data
878     Записывает в p_u значение n_data.data()
879     Записывает в p_v значение data.data()
880     Записывает в b_copy значение true
884   Вызывает static_cast<void>(eval_subtract_n(p_u, p_u, p_v, cpp_dec_float_elem_number))
886   Если (b_copy)
888     Записывает в data значение n_data
889     Записывает в exp значение v.exp
890     Записывает в neg значение v.neg
894   Объявляет — const typename array_type::const_iterator first_nonzero_elem = std::find_if(data.begin(), data.end(), data_elem_is_non_zero_predicate);
896   Если (first_nonzero_elem != data.begin())
898     Если (first_nonzero_elem == data.end())
902       Записывает в neg значение false
903       Записывает в exp значение static_cast<exponent_type>(0)
905     Иначе
908       Объявляет — const std::size_t sj = static_cast<std::size_t>(std::distance<typename array_type::const_iterator>(data.begin(), first_nonzero_elem));
910       Вызывает std::copy(data.begin() + static_cast<std::ptrdiff_t>(sj), data.end(), data.begin())
911       Вызывает std::fill(data.end() - static_cast<std::ptrdiff_t>(sj), data.end(), static_cast<std::uint32_t>(0u))
913       Обновляет exp операцией -= с static_cast<exponent_type>(sj * static_cast<std::size_t>(cpp_dec_float_elem_digits10))
919 Если (iszero())
920   Возвращает (*this = zero())
923 Объявляет — const bool b_result_might_overflow = (exp >= static_cast<exponent_type>(cpp_dec_float_max_exp10));
926 Если (b_result_might_overflow)
928   Объявляет — const bool b_result_is_neg = neg;
929   Записывает в neg значение false
931   Если (compare((cpp_dec_float::max)()) > 0)
932     Записывает в *this значение inf()
934   Записывает в neg значение b_result_is_neg
937 Возвращает *this
```

<a id="sym-1700179"></a>

## boost::multiprecision::backends::cpp_dec_float::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 941 · function

```
cpp_dec_float<Digits10,ExponentType,Allocator> & boost::multiprecision::backends::cpp_dec_float::operator -=(const cpp_dec_float<Digits10,ExponentType,Allocator> & v)
```

Границы Ctags · строки 941–948

```
944 Вызывает negate()
945 Обновляет *this операцией += с v
946 Вызывает negate()
947 Возвращает *this
```

<a id="sym-1700180"></a>

## boost::multiprecision::backends::cpp_dec_float::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 951 · function

```
cpp_dec_float<Digits10,ExponentType,Allocator> & boost::multiprecision::backends::cpp_dec_float::operator *=(const cpp_dec_float<Digits10,ExponentType,Allocator> & v)
```

Границы Ctags · строки 951–1013

```
954 Объявляет — const bool b_result_is_neg = (neg != v.neg);
957 Записывает в neg значение false
960 Объявляет — const bool b_u_is_inf = (isinf)();
961 Объявляет — const bool b_v_is_inf = (v.isinf)();
962 Объявляет — const bool b_u_is_zero = iszero();
963 Объявляет — const bool b_v_is_zero = v.iszero();
965 Если (((isnan)() || (v.isnan)()) || (b_u_is_inf && b_v_is_zero) || (b_v_is_inf && b_u_is_zero))
967   Записывает в *this значение nan()
968   Возвращает *this
971 Если (b_u_is_inf || b_v_is_inf)
973   Записывает в *this значение inf()
974   Если (b_result_is_neg)
975     Вызывает negate()
976   Возвращает *this
979 Если (b_u_is_zero || b_v_is_zero)
981   Возвращает *this = zero()
985 Объявляет — const bool b_result_might_overflow = ((exp + v.exp) >= static_cast<exponent_type>(cpp_dec_float_max_exp10));
986 Объявляет — const bool b_result_might_underflow = ((exp + v.exp) <= static_cast<exponent_type>(cpp_dec_float_min_exp10));
989 Обновляет exp операцией += с v.exp
991 Объявляет — const std::int32_t prec_mul = (std::min)(prec_elem, v.prec_elem);
993 Вызывает eval_mul_dispatch_multiplication_method(v, prec_mul)
996 Если (b_result_might_overflow && (compare((cpp_dec_float::max)()) > 0))
998   Записывает в *this значение inf()
1002 Если (b_result_might_underflow && (compare((cpp_dec_float::min)()) < 0))
1004   Записывает в *this значение zero()
1006   Возвращает *this
1010 Записывает в neg значение b_result_is_neg
1012 Возвращает *this
```

<a id="sym-1700181"></a>

## boost::multiprecision::backends::cpp_dec_float::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1016 · function

```
cpp_dec_float<Digits10,ExponentType,Allocator> & boost::multiprecision::backends::cpp_dec_float::operator /=(const cpp_dec_float<Digits10,ExponentType,Allocator> & v)
```

Границы Ctags · строки 1016–1049

```
1018 Если (iszero())
1020   Если ((v.isnan)())
1022     Возвращает *this = v
1024   Иначе
1024     Если (v.iszero())
1026       Возвращает *this = nan()
1030 Объявляет — const bool u_and_v_are_finite_and_identical = ((isfinite)() && (fpclass == v.fpclass) && (exp == v.exp) && (compare_ranges(data.cbegin(), v.data.cbegin()) == static_cast<std::int32_t>(0)));
1032 Если (u_and_v_are_finite_and_identical)
1034   Если (neg != v.neg)
1036     Записывает в *this значение one()
1037     Вызывает negate()
1039   Иначе
1040     Записывает в *this значение one()
1041   Возвращает *this
1043 Иначе
1045   Объявляет — cpp_dec_float t(v);
1046   Вызывает t.calculate_inv()
1047   Возвращает operator*=(t)
```

<a id="sym-1700182"></a>

## boost::multiprecision::backends::cpp_dec_float::mul_unsigned_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1052 · function

```
cpp_dec_float<Digits10,ExponentType,Allocator> & boost::multiprecision::backends::cpp_dec_float::mul_unsigned_long_long(const unsigned long long n)
```

Границы Ctags · строки 1052–1129

```
1057 Объявляет — const bool b_neg = neg;
1060 Записывает в neg значение false
1063 Объявляет — const bool b_u_is_inf = (isinf)();
1064 Объявляет — const bool b_n_is_zero = (n == static_cast<std::int32_t>(0));
1066 Если ((isnan)() || (b_u_is_inf && b_n_is_zero))
1068   Возвращает (*this = nan())
1071 Если (b_u_is_inf)
1073   Записывает в *this значение inf()
1074   Если (b_neg)
1075     Вызывает negate()
1076   Возвращает *this
1079 Если (iszero() || b_n_is_zero)
1082   Возвращает *this = zero()
1085 Если (n >= static_cast<unsigned long long>(cpp_dec_float_elem_mask))
1087   Записывает в neg значение b_neg
1088   Объявляет — cpp_dec_float t;
1089   Записывает в t значение n
1090   Возвращает operator*=(t)
1093 Если (n == static_cast<unsigned long long>(1u))
1095   Записывает в neg значение b_neg
1096   Возвращает *this
1100 Объявляет — const std::uint32_t nn = static_cast<std::uint32_t>(n);
1101 Объявляет — const std::uint32_t carry = mul_loop_n(data.data(), nn, prec_elem);
1104 Если (carry != static_cast<std::uint32_t>(0u))
1106   Обновляет exp операцией += с static_cast<exponent_type>(cpp_dec_float_elem_digits10)
1109   Вызывает std::copy_backward(data.begin(), data.begin() + static_cast<std::ptrdiff_t>(prec_elem - static_cast<std::int32_t>(1)), data.begin() + static_cast<std::ptrdiff_t>(prec_elem))
1113   Записывает в data.front() значение static_cast<std::uint32_t>(carry)
1117 Объявляет — const bool b_result_might_overflow = (exp >= cpp_dec_float_max_exp10);
1120 Если (b_result_might_overflow && (compare((cpp_dec_float::max)()) > 0))
1122   Записывает в *this значение inf()
1126 Записывает в neg значение b_neg
1128 Возвращает *this
```

<a id="sym-1700183"></a>

## boost::multiprecision::backends::cpp_dec_float::div_unsigned_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1132 · function

```
cpp_dec_float<Digits10,ExponentType,Allocator> & boost::multiprecision::backends::cpp_dec_float::div_unsigned_long_long(const unsigned long long n)
```

Границы Ctags · строки 1132–1219

```
1137 Объявляет — const bool b_neg = neg;
1140 Записывает в neg значение false
1143 Если ((isnan)())
1145   Возвращает *this
1148 Если ((isinf)())
1150   Записывает в *this значение inf()
1151   Если (b_neg)
1152     Вызывает negate()
1153   Возвращает *this
1156 Если (n == static_cast<unsigned long long>(0u))
1159   Если (iszero())
1161     Записывает в *this значение nan()
1162     Возвращает *this
1164   Иначе
1166     Записывает в *this значение inf()
1167     Если (isneg())
1168       Вызывает negate()
1169     Возвращает *this
1173 Если (iszero())
1175   Возвращает *this
1178 Если (n >= static_cast<unsigned long long>(cpp_dec_float_elem_mask))
1180   Записывает в neg значение b_neg
1181   Объявляет — cpp_dec_float t;
1182   Записывает в t значение n
1183   Возвращает operator/=(t)
1186 Объявляет — const std::uint32_t nn = static_cast<std::uint32_t>(n);
1188 Если (nn > static_cast<std::uint32_t>(1u))
1191   Объявляет — const std::uint32_t prev = div_loop_n(data.data(), nn, prec_elem);
1194   Если (data[0] == static_cast<std::uint32_t>(0u))
1197     Обновляет exp операцией -= с static_cast<exponent_type>(cpp_dec_float_elem_digits10)
1200     Вызывает std::copy(data.begin() + static_cast<std::ptrdiff_t>(1), data.begin() + static_cast<std::ptrdiff_t>(prec_elem - static_cast<std::int32_t>(1)), data.begin())
1204     Записывает в data[static_cast<std::size_t>(prec_elem - static_cast<std::int32_t>(1))] значение static_cast<std::uint32_t>(static_cast<std::uint64_t>(prev * static_cast<std::uint64_t>(cpp_dec_float_elem_mask)) / nn)
1209 Объявляет — const bool b_result_might_underflow = (exp <= cpp_dec_float_min_exp10);
1212 Если (b_result_might_underflow && (compare((cpp_dec_float::min)()) < 0))
1213   Возвращает (*this = zero())
1216 Записывает в neg значение b_neg
1218 Возвращает *this
```

<a id="sym-1700184"></a>

## boost::multiprecision::backends::cpp_dec_float::calculate_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1222 · function

```
cpp_dec_float<Digits10,ExponentType,Allocator> & boost::multiprecision::backends::cpp_dec_float::calculate_inv()
```

Границы Ctags с фрагментами · строки 1222–1293

```
1225 Объявляет — const bool b_neg = neg;
1227 Записывает в neg значение false
1230 Если (iszero())
1232   Записывает в *this значение inf()
1233   Если (b_neg)
1234     Вызывает negate()
1235   Возвращает *this
1238 Если ((isnan)())
1240   Возвращает *this
1243 Если ((isinf)())
1245   Возвращает *this = zero()
1248 Если (isone())
1250   Если (b_neg)
1251     Вызывает negate()
1252   Возвращает *this
1256 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> x(*this);
1261 Объявляет — double dd;
1262 Объявляет — exponent_type ne;
1263 Вызывает x.extract_parts(dd, ne)
1266 Фрагмент с неоднозначным синтаксисом — operator=(cpp_dec_float<Digits10, ExponentType, Allocator>(
1266 Операция — 1.0 / dd, -ne
1272 Объявляет — constexpr std::int32_t double_digits10_minus_a_few = std::numeric_limits<double>::digits10 - 3;
1274 Цикл — for (std::int32_t digits = double_digits10_minus_a_few; digits <= cpp_dec_float_max_digits10; digits *= static_cast<std::int32_t>(2))
1277   Вызывает precision(static_cast<std::int32_t>((digits + 10) * static_cast<std::int32_t>(2)))
1278   Вызывает x.precision(static_cast<std::int32_t>((digits + 10) * static_cast<std::int32_t>(2)))
1281   Объявляет — cpp_dec_float t(*this);
1282   Обновляет t операцией *= с x
1283   Обновляет t операцией -= с two()
1284   Вызывает t.negate()
1285   Обновляет *this операцией *= с t
1288 Записывает в neg значение b_neg
1290 Записывает в prec_elem значение cpp_dec_float_elem_number
1292 Возвращает *this
```

<a id="sym-1700185"></a>

## boost::multiprecision::backends::cpp_dec_float::calculate_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1296 · function

```
cpp_dec_float<Digits10,ExponentType,Allocator> & boost::multiprecision::backends::cpp_dec_float::calculate_sqrt()
```

Границы Ctags · строки 1296–1381

```
1300 Если ((isinf)() && !isneg())
1302   Возвращает *this
1305 Если (isneg() || (!(isfinite)()))
1307   Записывает в *this значение nan()
1308   Записывает в errno значение EDOM
1309   Возвращает *this
1312 Если (iszero() || isone())
1314   Возвращает *this
1318 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> x(*this);
1323 Объявляет — double dd;
1324 Объявляет — exponent_type ne;
1325 Вызывает extract_parts(dd, ne)
1328 Если ((ne % static_cast<exponent_type>(2)) != static_cast<exponent_type>(0))
1330   Операция — ++ne
1331   Обновляет dd операцией /= с 10.0
1336 Объявляет — const double sqd = std::sqrt(dd);
1338 Записывает в *this значение cpp_dec_float<Digits10, ExponentType, Allocator>(sqd, static_cast<ExponentType>(ne / static_cast<ExponentType>(2)))
1341 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> vi(0.5 / sqd, static_cast<ExponentType>(-ne / static_cast<ExponentType>(2)));
1352 Объявляет — constexpr std::uint32_t double_digits10_minus_a_few = std::numeric_limits<double>::digits10 - 3;
1354 Цикл — for (std::int32_t digits = double_digits10_minus_a_few; digits <= cpp_dec_float_max_digits10; digits *= 2)
1357   Вызывает precision((digits + 10) * 2)
1358   Вызывает vi.precision((digits + 10) * 2)
1361   Объявляет — cpp_dec_float t(*this);
1362   Обновляет t операцией *= с vi
1363   Вызывает t.negate()
1364   Вызывает t.mul_unsigned_long_long(2u)
1365   Обновляет t операцией += с one()
1366   Обновляет t операцией *= с vi
1367   Обновляет vi операцией += с t
1370   Записывает в t значение *this
1371   Обновляет t операцией *= с *this
1372   Вызывает t.negate()
1373   Обновляет t операцией += с x
1374   Обновляет t операцией *= с vi
1375   Обновляет *this операцией += с t
1378 Записывает в prec_elem значение cpp_dec_float_elem_number
1380 Возвращает *this
```

<a id="sym-1700186"></a>

## boost::multiprecision::backends::cpp_dec_float::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1384 · function

```
int boost::multiprecision::backends::cpp_dec_float::compare(const cpp_dec_float & v) const
```

AST · строки 1384–1462

```
1392 Если ((!(isfinite)()) || (!(v.isfinite)()))
1397   Если ((isnan)() || (v.isnan)())
1399     Возвращает ((isnan)() ? 1 : -1)
1402   Если ((isinf)() && (v.isinf)())
1406     Возвращает ((neg == v.neg) ? 0 : (neg ? -1 : 1))
1409   Если ((isinf)())
1414     Возвращает (isneg() ? -1 : 1)
1416   Иначе
1421     Возвращает (v.neg ? 1 : -1)
1426 Если (iszero())
1429   Возвращает (v.iszero() ? 0 : (v.neg ? 1 : -1))
1432 Иначе
1432   Если (v.iszero())
1435     Возвращает (neg ? -1 : 1)
1437   Иначе
1441     Если (neg != v.neg)
1444       Возвращает (neg ? -1 : 1)
1446     Иначе
1446       Если (exp != v.exp)
1449         Объявляет — const int val_cexpression = ((exp < v.exp) ? 1 : -1);
1451         Возвращает (neg ? val_cexpression : -val_cexpression)
1453       Иначе
1457         Объявляет — const int val_cmp_data = compare_ranges(data.cbegin(), v.data.cbegin());
1459         Возвращает ((!neg) ? val_cmp_data : -val_cmp_data)
```

<a id="sym-1700187"></a>

## boost::multiprecision::backends::cpp_dec_float::isone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1465 · function

```
bool boost::multiprecision::backends::cpp_dec_float::isone() const
```

AST · строки 1465–1486

```
1469 Объявляет — const bool not_negative_and_is_finite = ((!neg) && (isfinite)());
1471 Если (not_negative_and_is_finite)
1473   Если ((data[0u] == static_cast<std::uint32_t>(1u)) && (exp == static_cast<exponent_type>(0)))
1475     Объявляет — const typename array_type::const_iterator it_non_zero = std::find_if(data.begin(), data.end(), data_elem_is_non_zero_predicate);
1476     Возвращает (it_non_zero == data.end())
1478   Иначе
1478     Если ((data[0u] == static_cast<std::uint32_t>(cpp_dec_float_elem_mask - 1)) && (exp == static_cast<exponent_type>(-cpp_dec_float_elem_digits10)))
1480       Объявляет — const typename array_type::const_iterator it_non_nine = std::find_if(data.begin(), data.end(), data_elem_is_non_nine_predicate);
1481       Возвращает (it_non_nine == data.end())
1485 Возвращает false
```

<a id="sym-1700188"></a>

## boost::multiprecision::backends::cpp_dec_float::isint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1489 · function

```
bool boost::multiprecision::backends::cpp_dec_float::isint() const
```

AST · строки 1489–1518

```
1491 Если (fpclass != cpp_dec_float_finite)
1493   Возвращает false
1496 Если (iszero())
1498   Возвращает true
1501 Если (exp < static_cast<exponent_type>(0))
1503   Возвращает false
1506 Объявляет — const typename array_type::size_type offset_decimal_part = static_cast<typename array_type::size_type>(exp / cpp_dec_float_elem_digits10) + 1u;
1508 Если (offset_decimal_part >= static_cast<typename array_type::size_type>(cpp_dec_float_elem_number))
1512   Возвращает true
1515 Объявляет — typename array_type::const_iterator it_non_zero = std::find_if(data.begin() + static_cast<std::ptrdiff_t>(offset_decimal_part), data.end(), data_elem_is_non_zero_predicate);
1517 Возвращает (it_non_zero == data.end())
```

<a id="sym-1700189"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_parts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1521 · function

```
void boost::multiprecision::backends::cpp_dec_float::extract_parts(double & mantissa,ExponentType & exponent) const
```

AST · строки 1521–1567

```
1526 Записывает в exponent значение exp
1528 Объявляет — std::uint32_t p10 = static_cast<std::uint32_t>(1u);
1529 Объявляет — std::uint32_t test = data[0u];
1531 Цикл — for (;;)
1533   Обновляет test операцией /= с static_cast<std::uint32_t>(10u)
1535   Если (test == static_cast<std::uint32_t>(0u))
1537     Выходит из ближайшего цикла или switch — break;
1540   Обновляет p10 операцией *= с static_cast<std::uint32_t>(10u)
1541   Операция — ++exponent
1545 Объявляет — const int max_elem_in_double_count = static_cast<int>(static_cast<std::int32_t>(std::numeric_limits<double>::digits10) / cpp_dec_float_elem_digits10) + (static_cast<int>(static_cast<std::int32_t>(std::numeric_limits<double>::digits10) % cpp_dec_float_elem_digits10) != 0 ? 1 : 0) + 1;
1548 Объявляет — const std::size_t max_elem_extract_count = static_cast<std::size_t>((std::min)(static_cast<std::int32_t>(max_elem_in_double_count), cpp_dec_float_elem_number));
1551 Записывает в mantissa значение static_cast<double>(data[0])
1552 Объявляет — double scale = 1.0;
1555 Цикл — for (std::size_t i = 1u; i < max_elem_extract_count; i++)
1557   Обновляет scale операцией /= с static_cast<double>(cpp_dec_float_elem_mask)
1558   Обновляет mantissa операцией += с (static_cast<double>(data[i]) * scale)
1561 Обновляет mantissa операцией /= с static_cast<double>(p10)
1563 Если (neg)
1565   Записывает в mantissa значение -mantissa
```

<a id="sym-1700190"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1570 · function

```
double boost::multiprecision::backends::cpp_dec_float::extract_double() const
```

AST · строки 1570–1614

```
1575 Если (!(isfinite)())
1577   Если ((isnan)())
1579     Возвращает std::numeric_limits<double>::quiet_NaN()
1581   Иначе
1583     Возвращает ((!neg) ? std::numeric_limits<double>::infinity() : -std::numeric_limits<double>::infinity())
1588 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> xx(*this);
1589 Если (xx.isneg())
1590   Вызывает xx.negate()
1593 Если (iszero() || (xx.compare(double_min()) < 0))
1595   Возвращает 0.0
1599 Если (xx.compare(double_max()) > 0)
1601   Возвращает ((!neg) ? std::numeric_limits<double>::infinity() : -std::numeric_limits<double>::infinity())
1605 Объявляет — std::stringstream ss;
1606 Вызывает ss.imbue(std::locale::classic())
1608 Операция — ss << str(std::numeric_limits<double>::digits10 + (2 + 1), std::ios_base::scientific)
1610 Объявляет — double d;
1611 Операция — ss >> d
1613 Возвращает d
```

<a id="sym-1700191"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_long_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1617 · function

```
long double boost::multiprecision::backends::cpp_dec_float::extract_long_double() const
```

AST · строки 1617–1661

```
1622 Если (!(isfinite)())
1624   Если ((isnan)())
1626     Возвращает std::numeric_limits<long double>::quiet_NaN()
1628   Иначе
1630     Возвращает ((!neg) ? std::numeric_limits<long double>::infinity() : -std::numeric_limits<long double>::infinity())
1635 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> xx(*this);
1636 Если (xx.isneg())
1637   Вызывает xx.negate()
1640 Если (iszero() || (xx.compare(long_double_min()) < 0))
1642   Возвращает static_cast<long double>(0.0)
1646 Если (xx.compare(long_double_max()) > 0)
1648   Возвращает ((!neg) ? std::numeric_limits<long double>::infinity() : -std::numeric_limits<long double>::infinity())
1652 Объявляет — std::stringstream ss;
1653 Вызывает ss.imbue(std::locale::classic())
1655 Операция — ss << str(std::numeric_limits<long double>::digits10 + (2 + 1), std::ios_base::scientific)
1657 Объявляет — long double ld;
1658 Операция — ss >> ld
1660 Возвращает ld
```

<a id="sym-1700192"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_signed_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1664 · function

```
long long boost::multiprecision::backends::cpp_dec_float::extract_signed_long_long() const
```

AST · строки 1664–1720

```
1670 Если (exp < static_cast<exponent_type>(0))
1672   Возвращает static_cast<long long>(0)
1675 Объявляет — const bool b_neg = isneg();
1677 Объявляет — unsigned long long val;
1679 Если ((!b_neg) && (compare(long_long_max()) > 0))
1681   Возвращает (std::numeric_limits<long long>::max)()
1683 Иначе
1683   Если (b_neg && (compare(long_long_min()) < 0))
1685     Возвращает (std::numeric_limits<long long>::min)()
1687   Иначе
1690     Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> xn(extract_integer_part());
1691     Если (xn.isneg())
1692       Вызывает xn.negate()
1694     Записывает в val значение static_cast<unsigned long long>(xn.data[0])
1696     Объявляет — const std::int32_t imax = (std::min)(static_cast<std::int32_t>(static_cast<std::int32_t>(xn.exp) / cpp_dec_float_elem_digits10), static_cast<std::int32_t>(cpp_dec_float_elem_number - static_cast<std::int32_t>(1)));
1698     Цикл — for (std::int32_t i = static_cast<std::int32_t>(1); i <= imax; i++)
1700       Обновляет val операцией *= с static_cast<unsigned long long>(cpp_dec_float_elem_mask)
1701       Обновляет val операцией += с static_cast<unsigned long long>(xn.data[static_cast<std::size_t>(i)])
1705 Если (!b_neg)
1707   Возвращает static_cast<long long>(val)
1709 Иначе
1715   Объявляет — long long sval = static_cast<long long>(val - 1);
1716   Записывает в sval значение -sval
1717   Операция — --sval
1718   Возвращает sval
```

<a id="sym-1700193"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_unsigned_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1723 · function

```
unsigned long long boost::multiprecision::backends::cpp_dec_float::extract_unsigned_long_long() const
```

AST · строки 1723–1764

```
1731 Если (isneg())
1733   Возвращает static_cast<unsigned long long>(extract_signed_long_long())
1736 Если (exp < static_cast<exponent_type>(0))
1738   Возвращает static_cast<unsigned long long>(0u)
1741 Объявляет — const cpp_dec_float<Digits10, ExponentType, Allocator> xn(extract_integer_part());
1743 Объявляет — unsigned long long val;
1745 Если (xn.compare(ulong_long_max()) > 0)
1747   Возвращает (std::numeric_limits<unsigned long long>::max)()
1749 Иначе
1752   Записывает в val значение static_cast<unsigned long long>(xn.data[0])
1754   Объявляет — const std::int32_t imax = (std::min)(static_cast<std::int32_t>(static_cast<std::int32_t>(xn.exp) / cpp_dec_float_elem_digits10), static_cast<std::int32_t>(cpp_dec_float_elem_number - static_cast<std::int32_t>(1)));
1756   Цикл — for (std::int32_t i = static_cast<std::int32_t>(1); i <= imax; i++)
1758     Обновляет val операцией *= с static_cast<unsigned long long>(cpp_dec_float_elem_mask)
1759     Обновляет val операцией += с static_cast<unsigned long long>(xn.data[i])
1763 Возвращает val
```

<a id="sym-1700194"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_signed_int128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1769 · function

```
int128_type boost::multiprecision::backends::cpp_dec_float::extract_signed_int128() const
```

AST · строки 1769–1829

```
1775 Если (exp < static_cast<exponent_type>(0))
1777   Возвращает static_cast<int128_type>(0)
1780 Объявляет — const bool b_neg = isneg();
1781 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> i128max;
1782 Записывает в i128max значение ((~static_cast<uint128_type>(0)) >> 1)
1783 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> i128min;
1784 Записывает в i128min значение (-1 - static_cast<int128_type>((static_cast<uint128_type>(1) << 127) - 1))
1786 Объявляет — uint128_type val;
1788 Если ((!b_neg) && (compare(i128max) > 0))
1790   Возвращает ((~static_cast<uint128_type>(0)) >> 1)
1792 Иначе
1792   Если (b_neg && (compare(i128min) < 0))
1794     Возвращает (-1 - static_cast<int128_type>((static_cast<uint128_type>(1) << 127) - 1))
1796   Иначе
1799     Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> xn(extract_integer_part());
1800     Если (xn.isneg())
1801       Вызывает xn.negate()
1803     Записывает в val значение static_cast<uint128_type>(xn.data[0])
1805     Объявляет — const std::int32_t imax = (std::min)(static_cast<std::int32_t>(static_cast<std::int32_t>(xn.exp) / cpp_dec_float_elem_digits10), static_cast<std::int32_t>(cpp_dec_float_elem_number - static_cast<std::int32_t>(1)));
1807     Цикл — for (std::int32_t i = static_cast<std::int32_t>(1); i <= imax; i++)
1809       Обновляет val операцией *= с static_cast<uint128_type>(cpp_dec_float_elem_mask)
1810       Обновляет val операцией += с static_cast<uint128_type>(xn.data[static_cast<std::size_t>(i)])
1814 Если (!b_neg)
1816   Возвращает static_cast<int128_type>(val)
1818 Иначе
1824   Объявляет — int128_type sval = static_cast<int128_type>(val - 1);
1825   Записывает в sval значение -sval
1826   Операция — --sval
1827   Возвращает sval
```

<a id="sym-1700195"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_unsigned_int128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1832 · function

```
uint128_type boost::multiprecision::backends::cpp_dec_float::extract_unsigned_int128() const
```

AST · строки 1832–1875

```
1840 Если (isneg())
1842   Возвращает static_cast<uint128_type>(extract_signed_int128())
1845 Если (exp < static_cast<exponent_type>(0))
1847   Возвращает 0u
1850 Объявляет — const cpp_dec_float<Digits10, ExponentType, Allocator> xn(extract_integer_part());
1851 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> i128max;
1852 Записывает в i128max значение (~static_cast<uint128_type>(0))
1854 Объявляет — uint128_type val;
1856 Если (xn.compare(i128max) > 0)
1858   Возвращает (~static_cast<uint128_type>(0))
1860 Иначе
1863   Записывает в val значение static_cast<uint128_type>(xn.data[0])
1865   Объявляет — const std::int32_t imax = (std::min)(static_cast<std::int32_t>(static_cast<std::int32_t>(xn.exp) / cpp_dec_float_elem_digits10), static_cast<std::int32_t>(cpp_dec_float_elem_number - static_cast<std::int32_t>(1)));
1867   Цикл — for (std::int32_t i = static_cast<std::int32_t>(1); i <= imax; i++)
1869     Обновляет val операцией *= с static_cast<uint128_type>(cpp_dec_float_elem_mask)
1870     Обновляет val операцией += с static_cast<uint128_type>(xn.data[i])
1874 Возвращает val
```

<a id="sym-1700196"></a>

## boost::multiprecision::backends::cpp_dec_float::extract_integer_part

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1880 · function

```
cpp_dec_float<Digits10,ExponentType,Allocator> boost::multiprecision::backends::cpp_dec_float::extract_integer_part() const
```

AST · строки 1880–1910

```
1884 Если (!(isfinite)())
1886   Возвращает *this
1889 Если (exp < static_cast<ExponentType>(0))
1893   Возвращает zero()
1900 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> x = *this;
1903 Объявляет — const std::size_t first_clear = (static_cast<std::size_t>(x.exp) / static_cast<std::size_t>(cpp_dec_float_elem_digits10)) + 1u;
1904 Объявляет — const std::size_t last_clear = static_cast<std::size_t>(cpp_dec_float_elem_number);
1906 Если (first_clear < last_clear)
1907   Вызывает std::fill(x.data.begin() + static_cast<std::ptrdiff_t>(first_clear), x.data.begin() + static_cast<std::ptrdiff_t>(last_clear), static_cast<std::uint32_t>(0u))
1909 Возвращает x
```

<a id="sym-1700197"></a>

## boost::multiprecision::backends::cpp_dec_float::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 1913 · function

```
std::string boost::multiprecision::backends::cpp_dec_float::str(std::intmax_t number_of_digits,std::ios_base::fmtflags f) const
```

AST · строки 1913–2080

```
1915 Если ((this->isinf)())
1917   Если (this->isneg())
1918     Возвращает "-inf"
1919   Иначе
1919     Если (f & std::ios_base::showpos)
1920       Возвращает "+inf"
1921     Иначе
1922       Возвращает "inf"
1924 Иначе
1924   Если ((this->isnan)())
1926     Возвращает "nan"
1929 Объявляет — std::string str;
1930 Объявляет — std::intmax_t org_digits(number_of_digits);
1931 Объявляет — exponent_type my_exp = order();
1933 Если (!(f & std::ios_base::fixed) && (number_of_digits == 0))
1934   Записывает в number_of_digits значение cpp_dec_float_max_digits10
1936 Если (f & std::ios_base::fixed)
1938   Обновляет number_of_digits операцией += с my_exp + 1
1940 Иначе
1940   Если (f & std::ios_base::scientific)
1941     Операция — ++number_of_digits
1943 Объявляет — const std::size_t number_of_elements = (std::min)(static_cast<std::size_t>(static_cast<std::size_t>(number_of_digits / static_cast<std::intmax_t>(cpp_dec_float_elem_digits10)) + 2u), static_cast<std::size_t>(cpp_dec_float_elem_number));
1947 Объявляет — std::stringstream ss;
1948 Вызывает ss.imbue(std::locale::classic())
1949 Операция — ss << data[0]
1951 Цикл — for (std::size_t i = static_cast<std::size_t>(1u); i < number_of_elements; i++)
1953   Операция — ss << std::setw(static_cast<std::streamsize>(cpp_dec_float_elem_digits10)) << std::setfill(static_cast<char>('0')) << data[i]
1957 Обновляет str операцией += с ss.str()
1959 Объявляет — bool have_leading_zeros = false;
1961 Если (number_of_digits == 0)
1965   Обновляет number_of_digits операцией -= с my_exp + 1
1966   Если (number_of_digits)
1968     Вызывает str.insert(static_cast<std::string::size_type>(0), std::string::size_type(number_of_digits), '0')
1969     Записывает в have_leading_zeros значение true
1973 Если (number_of_digits < 0)
1975   Записывает в str значение "0"
1976   Если (isneg())
1977     Вызывает str.insert(static_cast<std::string::size_type>(0), 1, '-')
1978   Вызывает boost::multiprecision::detail::format_float_string(str, 0, number_of_digits - my_exp - 1, f, this->iszero())
1979   Возвращает str
1981 Иначе
1984   Если (str.length() > static_cast<std::string::size_type>(number_of_digits))
1987     Объявляет — const std::uint32_t round = static_cast<std::uint32_t>(static_cast<std::uint32_t>(str[static_cast<std::string::size_type>(number_of_digits)]) - static_cast<std::uint32_t>('0'));
1989     Объявляет — bool need_round_up = round >= 5u;
1991     Если (round == 5u)
1993       Объявляет — const std::uint32_t ix = number_of_digits == 0 ? 0 : static_cast<std::uint32_t>(static_cast<std::uint32_t>(str[static_cast<std::string::size_type>(number_of_digits - 1)]) - static_cast<std::uint32_t>('0'));
1994       Если ((ix & 1u) == 0)
1998         Если (str.find_first_not_of('0', static_cast<std::string::size_type>(number_of_digits + 1)) == std::string::npos)
2000           Объявляет — bool all_zeros = true;
2002           Цикл — for (std::size_t i = number_of_elements; i < data.size(); i++)
2004             Если (data[i])
2006               Записывает в all_zeros значение false
2007               Выходит из ближайшего цикла или switch — break;
2010           Если (all_zeros)
2011             Записывает в need_round_up значение false
2017     Вызывает str.erase(static_cast<std::string::size_type>(number_of_digits))
2019     Если (need_round_up)
2021       Если (str.size())
2023         Объявляет — std::size_t ix = static_cast<std::size_t>(str.length() - 1u);
2026         Цикл с условием — while (ix && (static_cast<std::int32_t>(str.at(ix)) - static_cast<std::int32_t>('0') == static_cast<std::int32_t>(9)))
2028           Записывает в str.at(ix) значение static_cast<char>('0')
2029           Операция — --ix
2032         Если (!ix)
2035           Если (static_cast<std::int32_t>(static_cast<std::int32_t>(str.at(ix)) - static_cast<std::int32_t>(0x30)) == static_cast<std::int32_t>(9))
2038             Записывает в str.at(ix) значение static_cast<char>('1')
2039             Операция — ++my_exp
2041           Иначе
2044             Операция — ++str.at(ix)
2047         Иначе
2050           Операция — ++str[ix]
2053       Иначе
2055         Записывает в str значение "1"
2056         Операция — ++my_exp
2062 Если (have_leading_zeros)
2066   Если (str[std::string::size_type(number_of_digits - 1)] != '0')
2068     Операция — ++my_exp
2069     Вызывает str.erase(0, std::string::size_type(number_of_digits - 1))
2071   Иначе
2072     Вызывает str.erase(0, std::string::size_type(number_of_digits))
2075 Если (isneg())
2076   Вызывает str.insert(static_cast<std::string::size_type>(0), 1, '-')
2078 Вызывает boost::multiprecision::detail::format_float_string(str, my_exp, org_digits, f, this->iszero())
2079 Возвращает str
```

<a id="sym-1700198"></a>

## boost::multiprecision::backends::cpp_dec_float::rd_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2083 · function

```
bool boost::multiprecision::backends::cpp_dec_float::rd_string(const char * const s)
```

AST файла с фрагментами · строки 2083–3533

```
2085 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
2086   Фрагмент с неоднозначным синтаксисом — try { #endif std::string str(s); static const std::string valid_characters{"0123456789"}; // TBD: Using several regular expressions may significantly reduce // the code complexity (and perhaps the run-time) of rd_string(). // Get a possible exponent and remove it. exp = static_cast<exponent_type>(0); std::size_t pos; if (((pos = str.find('e')) != std::string::npos) || ((pos = str.find('E')) != std::string::npos)) { // Remove the exponent part from the string. #ifndef BOOST_MP_STANDALONE exp = boost::lexical_cast<exponent_type>(static_cast<const char*>(str.c_str() + (pos + 1u))); #else if (str.find_first_not_of(valid_characters, ((str[pos + 1] == '+') || (str[pos + 1] == '-')) ? pos + 2 : pos + 1) != std::string::npos) BOOST_MP_THROW_EXCEPTION(std::runtime_error("Can not construct a floating point with non-numeric content")); exp = static_cast<exponent_type>(std::atoll(static_cast<const char*>(str.c_str() + (pos + 1u)))); #endif str = str.substr(static_cast<std::size_t>(0u), pos); } // Get a possible +/- sign and remove it. neg = false; if (str.size()) { if (str[0] == '-') { neg = true; str.erase(0, 1); } else if (str[0] == '+') { str.erase(0, 1); } } // // Special cases for infinities and NaN's:
      //
      if ((str == "inf") || (str == "INF") || (str == "infinity") || (str == "INFINITY"))
      {
         if (neg)
         {
            *this = this->inf();
            this->negate();
         }
         else
            *this = this->inf();
         return true;
      }
      if ((str.size() >= 3) && ((str.substr(0, 3) == "nan") || (str.substr(0, 3) == "NAN") || (str.substr(0, 3) == "NaN")))
      {
         *this = this->nan();
         return true;
      }

      // Remove the leading zeros for all input types.
      const std::string::iterator fwd_it_leading_zero = std::find_if(str.begin(), str.end(), char_is_nonzero_predicate);

      if (fwd_it_leading_zero != str.begin())
      {
         if (fwd_it_leading_zero == str.end())
         {
            // The string contains nothing but leading zeros.
            // This string represents zero.
            operator=(zero());
            return true;
         }
         else
         {
            str.erase(str.begin(), fwd_it_leading_zero);
         }
      }

      // Put the input string into the standard cpp_dec_float<Digits10, ExponentType, Allocator> input form
      // aaa.bbbbE+/-n, where aaa has 1...cpp_dec_float_elem_digits10, bbbb has an
      // even multiple of cpp_dec_float_elem_digits10 which are possibly zero padded
      // on the right-end, and n is a signed 64-bit integer which is an
      // even multiple of cpp_dec_float_elem_digits10.

      // Find a possible decimal point.
      pos = str.find(static_cast<char>('.'));

      if (pos != std::string::npos)
      {
         // Check we have only digits either side of the point:
         if (str.find_first_not_of(valid_characters) != pos)
            BOOST_MP_THROW_EXCEPTION(std::runtime_error("Can not construct a floating point with non-numeric content"));
         if (str.find_first_not_of(valid_characters, pos + 1) != std::string::npos)
            BOOST_MP_THROW_EXCEPTION(std::runtime_error("Can not construct a floating point with non-numeric content"));

         // Remove all trailing insignificant zeros.
         const std::string::const_reverse_iterator rit_non_zero = std::find_if(str.rbegin(), str.rend(), char_is_nonzero_predicate);

         if (rit_non_zero != static_cast<std::string::const_reverse_iterator>(str.rbegin()))
         {
            const std::string::size_type ofs =
               static_cast<std::string::size_type>
               (
                    static_cast<std::ptrdiff_t>(str.length())
                  - std::distance<std::string::const_reverse_iterator>(str.rbegin(), rit_non_zero)
               );
            str.erase(str.begin() + static_cast<std::ptrdiff_t>(ofs), str.end());
         }

         // Check if the input is identically zero.
         if (str == std::string("."))
         {
            operator=(zero());
            return true;
         }

         // Remove leading significant zeros just after the decimal point
         // and adjust the exponent accordingly.
         // Note that the while-loop operates only on strings of the form ".000abcd..."
         // and peels away the zeros just after the decimal point.
         if (str.at(static_cast<std::size_t>(0u)) == static_cast<char>('.'))
         {
            const std::string::iterator it_non_zero = std::find_if(str.begin() + 1u, str.end(), char_is_nonzero_predicate);

            std::size_t delta_exp = static_cast<std::size_t>(0u);

            if (str.at(static_cast<std::size_t>(1u)) == static_cast<char>('0'))
            {
               delta_exp = static_cast<std::size_t>(std::distance<std::string::const_iterator>(str.begin() + 1u, it_non_zero));
            }

            // Bring one single digit into the mantissa and adjust the exponent accordingly.
            str.erase(str.begin(), it_non_zero);
            str.insert(static_cast<std::string::size_type>(1u), ".");
            exp -= static_cast<exponent_type>(delta_exp + 1u);
         }
      }
      else
      {
         // We should have only digits:
         if (str.find_first_not_of(valid_characters) != std::string::npos)
            BOOST_MP_THROW_EXCEPTION(std::runtime_error("Can not construct a floating point with non-numeric content"));

         // Input string has no decimal point: Append decimal point.
         str.append(".");
      }

      // Shift the decimal point such that the exponent is an even multiple of cpp_dec_float_elem_digits10.
      std::ptrdiff_t       n_shift   = static_cast<std::ptrdiff_t>(0);
      const std::ptrdiff_t n_exp_rem = static_cast<std::ptrdiff_t>(exp % static_cast<exponent_type>(cpp_dec_float_elem_digits10));

      if((exp % static_cast<exponent_type>(cpp_dec_float_elem_digits10)) != static_cast<exponent_type>(0))
      {
         n_shift = ((exp < static_cast<exponent_type>(0))
                        ? static_cast<std::ptrdiff_t>(n_exp_rem + static_cast<std::ptrdiff_t>(cpp_dec_float_elem_digits10))
                        : static_cast<std::ptrdiff_t>(n_exp_rem));
      }

      // Make sure that there are enough digits for the decimal point shift.
      pos = str.find(static_cast<char>('.'));

      std::ptrdiff_t pos_plus_one = static_cast<std::ptrdiff_t>(pos + 1);

      if ((static_cast<std::ptrdiff_t>(str.length()) - pos_plus_one) < n_shift)
      {
         const std::ptrdiff_t sz = static_cast<std::ptrdiff_t>(n_shift - (static_cast<std::ptrdiff_t>(str.length()) - pos_plus_one));

         str.append(std::string(static_cast<std::string::size_type>(sz), static_cast<char>('0')));
      }

      // Do the decimal point shift.
      if (n_shift != static_cast<std::ptrdiff_t>(0))
      {
         str.insert(static_cast<std::string::size_type>(pos_plus_one + n_shift), ".");

         str.erase(pos, static_cast<std::ptrdiff_t>(1));

         exp -= static_cast<exponent_type>(n_shift);
      }

      // Cut the size of the mantissa to <= cpp_dec_float_elem_digits10.
      pos          = str.find(static_cast<char>('.'));
      pos_plus_one = static_cast<std::ptrdiff_t>(pos + 1u);

      if (pos > static_cast<std::size_t>(cpp_dec_float_elem_digits10))
      {
         const std::int32_t n_pos         = static_cast<std::int32_t>(pos);
         const std::int32_t n_rem_is_zero = ((static_cast<std::int32_t>(n_pos % cpp_dec_float_elem_digits10) == static_cast<std::int32_t>(0)) ? static_cast<std::int32_t>(1) : static_cast<std::int32_t>(0));
         const std::int32_t n             = static_cast<std::int32_t>(static_cast<std::int32_t>(n_pos / cpp_dec_float_elem_digits10) - n_rem_is_zero);

         str.insert(static_cast<std::size_t>(static_cast<std::int32_t>(n_pos - static_cast<std::int32_t>(n * cpp_dec_float_elem_digits10))), ".");

         str.erase(static_cast<std::size_t>(pos_plus_one), static_cast<std::size_t>(1u));

         exp += static_cast<exponent_type>(static_cast<exponent_type>(n) * static_cast<exponent_type>(cpp_dec_float_elem_digits10));
      }

      // Pad the decimal part such that its value is an even
      // multiple of cpp_dec_float_elem_digits10.
      pos          = str.find(static_cast<char>('.'));
      pos_plus_one = static_cast<std::ptrdiff_t>(pos + 1u);

      // Throws an error for a strange construction like 3.14L
      if(pos != std::string::npos && (str.back() == 'L' || str.back() == 'l' || str.back() == 'u' || str.back() == 'U'))
      {
         BOOST_MP_THROW_EXCEPTION(std::runtime_error("Can not construct a floating point with an integer literal"));
      }

      const std::int32_t n_dec = static_cast<std::int32_t>(static_cast<std::int32_t>(str.length() - 1u) - static_cast<std::int32_t>(pos));
      const std::int32_t n_rem = static_cast<std::int32_t>(n_dec % cpp_dec_float_elem_digits10);

      std::int32_t n_cnt = ((n_rem != static_cast<std::int32_t>(0))
                                  ? static_cast<std::int32_t>(cpp_dec_float_elem_digits10 - n_rem)
                                  : static_cast<std::int32_t>(0));

      if (n_cnt != static_cast<std::int32_t>(0))
      {
         str.append(static_cast<std::size_t>(n_cnt), static_cast<char>('0')); } // Truncate decimal part if it is too long. const std::size_t max_dec = static_cast<std::size_t>((cpp_dec_float_elem_number - 1) * cpp_dec_float_elem_digits10); if (static_cast<std::size_t>(str.length() - pos) > max_dec) { str = str.substr(static_cast<std::size_t>(0u), static_cast<std::size_t>(pos_plus_one + static_cast<std::ptrdiff_t>(max_dec))); } // Now the input string has the standard cpp_dec_float<Digits10, ExponentType, Allocator> input form. // (See the comment above.) // Set all the data elements to 0. std::fill(data.begin(), data.end(), static_cast<std::uint32_t>(0u)); // Extract the data. // First get the digits to the left of the decimal point... data[0u] = static_cast<std::uint32_t>(std::stol(str.substr(static_cast<std::size_t>(0u), pos))); // ...then get the remaining digits to the right of the decimal point. const std::string::size_type i_end = ( static_cast<std::string::size_type>(str.length() - static_cast<std::string::size_type>(pos_plus_one)) / static_cast<std::string::size_type>(cpp_dec_float_elem_digits10) ); for (std::string::size_type i = static_cast<std::string::size_type>(0u); i < i_end; i++) { const std::string::const_iterator it = str.begin() + static_cast<std::ptrdiff_t> ( static_cast<std::string::size_type>(pos_plus_one) + static_cast<std::string::size_type>(i * static_cast<std::string::size_type>(cpp_dec_float_elem_digits10)) ); data[i + 1u] = static_cast<std::uint32_t>(std::stol(std::string(it, it + static_cast<std::string::size_type>(cpp_dec_float_elem_digits10)))); } // Check for overflow... if (exp > cpp_dec_float_max_exp10) { const bool b_result_is_neg = neg; *this = inf(); if (b_result_is_neg) negate(); } // ...and check for underflow. if (exp <= cpp_dec_float_min_exp10) { if (exp == cpp_dec_float_min_exp10) { // Check for identity with the minimum value. cpp_dec_float<Digits10, ExponentType, Allocator> test = *this; test.exp = static_cast<exponent_type>(0); if (test.isone()) { *this = zero(); } } else { *this = zero(); } } #ifndef BOOST_NO_EXCEPTIONS } #ifndef BOOST_MP_STANDALONE catch (const bad_lexical_cast&) #else catch (const std::exception&) #endif { // Rethrow with better error message: std::string msg = "Unable to parse the string \""; msg += s; msg += "\" as a floating point value."; throw std::runtime_error(msg); } #endif return true; }
2399   Операция — template <unsigned Digits10, class ExponentType, class Allocator> cpp_dec_float<Digits10, ExponentType, Allocator>::cpp_dec_float(const double mantissa, const ExponentType exponent) : data(), exp(static_cast<ExponentType>(0)), neg(false), fpclass(cpp_dec_float_finite), prec_elem(cpp_dec_float_elem_number) { // Create *this cpp_dec_float<Digits10, ExponentType, Allocator> from a given mantissa and exponent. // Note: This constructor does not maintain the full precision of double. const bool mantissa_is_iszero = (::fabs(mantissa) < ((std::numeric_limits<double>::min)() * (1.0 + std::numeric_limits<double>::epsilon()))); if (mantissa_is_iszero) { std::fill(data.begin(), data.end(), static_cast<std::uint32_t>(0u)); return; } const bool b_neg = (mantissa < 0.0); double d = ((!b_neg) ? mantissa : -mantissa); exponent_type e = exponent; while (d > 10.0) { d /= 10.0; ++e; } while (d < 1.0) { d *= 10.0; --e; } std::int32_t shift = static_cast<std::int32_t>(e % static_cast<std::int32_t>(cpp_dec_float_elem_digits10)); while (static_cast<std::int32_t>(shift-- % cpp_dec_float_elem_digits10) != static_cast<std::int32_t>(0)) { d *= 10.0; --e; } exp = e; neg = b_neg; std::fill(data.begin(), data.end(), static_cast<std::uint32_t>(0u)); constexpr std::int32_t digit_ratio = static_cast<std::int32_t>(static_cast<std::int32_t>(std::numeric_limits<double>::digits10) / static_cast<std::int32_t>(cpp_dec_float_elem_digits10)); constexpr std::int32_t digit_loops = static_cast<std::int32_t>(digit_ratio + static_cast<std::int32_t>(2)); for (std::int32_t i = static_cast<std::int32_t>(0); i < digit_loops; i++) { std::uint32_t n = static_cast<std::uint32_t>(static_cast<std::uint64_t>(d)); data[static_cast<std::size_t>(i)] = static_cast<std::uint32_t>(n); d -= static_cast<double>(n); d *= static_cast<double>(cpp_dec_float_elem_mask); } }
2459   Операция — template <unsigned Digits10, class ExponentType, class Allocator> template <class Float> typename std::enable_if<std::is_floating_point<Float>::value, cpp_dec_float<Digits10, ExponentType, Allocator>&>::type cpp_dec_float<Digits10, ExponentType, Allocator>::operator=(Float a) { // Christopher Kormanyos's original code used a cast to long long here, but that fails // when long double has more digits than a long long. BOOST_MP_FLOAT128_USING using std::floor; using std::frexp; using std::ldexp; if (a == 0) return *this = zero(); if (a == 1) return *this = one(); if (BOOST_MP_ISINF(a)) { *this = inf(); if (a < 0) this->negate(); return *this; } if (BOOST_MP_ISNAN(a)) return *this = nan(); int e; Float f, term; *this = zero(); f = frexp(a, &e); // See https://svn.boost.org/trac/boost/ticket/10924 for an example of why this may go wrong: BOOST_MP_ASSERT(!BOOST_MP_ISNAN(f) && !BOOST_MP_ISINF(f)); constexpr int shift = std::numeric_limits<int>::digits - 1; while (f != static_cast<Float>(0.0f)) { // extract int sized bits from f: f = ldexp(f, shift); BOOST_MP_ASSERT(!BOOST_MP_ISNAN(f) && !BOOST_MP_ISINF(f)); term = floor(f); e -= shift; *this *= pow2(shift); if (term > 0) add_unsigned_long_long(static_cast<unsigned>(term)); else sub_unsigned_long_long(static_cast<unsigned>(-term)); f -= term; } if (e != 0) *this *= pow2(e); return *this; }
2518   Операция — template <unsigned Digits10, class ExponentType, class Allocator> void cpp_dec_float<Digits10, ExponentType, Allocator>::from_unsigned_long_long(const unsigned long long u) { std::fill(data.begin(), data.end(), static_cast<std::uint32_t>(0u)); exp = static_cast<exponent_type>(0); neg = false; fpclass = cpp_dec_float_finite; prec_elem = cpp_dec_float_elem_number; if (u == 0) { return; } std::size_t i = static_cast<std::size_t>(0u); unsigned long long uu = u; std::uint32_t temp[(std::numeric_limits<unsigned long long>::digits10 / static_cast<int>(cpp_dec_float_elem_digits10)) + 3] = {static_cast<std::uint32_t>(0u)}; while (uu != static_cast<unsigned long long>(0u)) { temp[i] = static_cast<std::uint32_t>(uu % static_cast<unsigned long long>(cpp_dec_float_elem_mask)); uu = static_cast<unsigned long long>(uu / static_cast<unsigned long long>(cpp_dec_float_elem_mask)); ++i; } if (i > static_cast<std::size_t>(1u)) { exp += static_cast<exponent_type>((i - 1u) * static_cast<std::size_t>(cpp_dec_float_elem_digits10)); } std::reverse(temp, temp + i); std::copy(temp, temp + (std::min)(i, static_cast<std::size_t>(cpp_dec_float_elem_number)), data.begin()); }
2555   Операция — template <unsigned Digits10, class ExponentType, class Allocator> template <typename InputIteratorTypeLeft, typename InputIteratorTypeRight> int cpp_dec_float<Digits10, ExponentType, Allocator>::compare_ranges(InputIteratorTypeLeft a, InputIteratorTypeRight b, const std::uint32_t count) { using local_iterator_left_type = InputIteratorTypeLeft; using local_iterator_right_type = InputIteratorTypeRight; local_iterator_left_type begin_a(a); local_iterator_left_type end_a (a + static_cast<typename std::iterator_traits<local_iterator_left_type >::difference_type>(count)); local_iterator_right_type begin_b(b); local_iterator_right_type end_b (b + static_cast<typename std::iterator_traits<local_iterator_right_type>::difference_type>(count)); const auto mismatch_pair = std::mismatch(begin_a, end_a, begin_b); int n_return; if((mismatch_pair.first != end_a) || (mismatch_pair.second != end_b)) { const typename std::iterator_traits<local_iterator_left_type >::value_type left = *mismatch_pair.first; const typename std::iterator_traits<local_iterator_right_type>::value_type right = *mismatch_pair.second; n_return = ((left > right) ? 1 : -1); } else { n_return = 0; } return n_return; }
2588   Операция — template <unsigned Digits10, class ExponentType, class Allocator> std::uint32_t cpp_dec_float<Digits10, ExponentType, Allocator>::eval_add_n( std::uint32_t* r, const std::uint32_t* u, const std::uint32_t* v, const std::int32_t count) { // Addition algorithm std::uint_fast8_t carry = static_cast<std::uint_fast8_t>(0U); for(std::int32_t j = static_cast<std::int32_t>(count - static_cast<std::int32_t>(1)); j >= static_cast<std::int32_t>(0); --j) { const std::uint32_t t = static_cast<std::uint32_t>(static_cast<std::uint32_t>(u[j] + v[j]) + carry); carry = ((t >= static_cast<std::uint32_t>(cpp_dec_float_elem_mask)) ? static_cast<std::uint_fast8_t>(1U) : static_cast<std::uint_fast8_t>(0U)); r[j] = static_cast<std::uint32_t>(t - ((carry != 0U) ? static_cast<std::uint32_t>(cpp_dec_float_elem_mask) : static_cast<std::uint32_t>(0U))); } return static_cast<std::uint32_t>(carry); }
2611   Операция — template <unsigned Digits10, class ExponentType, class Allocator> std::uint32_t cpp_dec_float<Digits10, ExponentType, Allocator>::eval_subtract_n( std::uint32_t* r, const std::uint32_t* u, const std::uint32_t* v, const std::int32_t count) { // Subtraction algorithm std::int_fast8_t borrow = static_cast<std::int_fast8_t>(0); for(std::uint32_t j = static_cast<std::uint32_t>(count - static_cast<std::int32_t>(1)); static_cast<std::int32_t>(j) >= static_cast<std::int32_t>(0); --j) { std::int32_t t = static_cast<std::int32_t>( static_cast<std::int32_t>(u[j]) - static_cast<std::int32_t>(v[j])) - borrow; // Underflow? Borrow? if(t < 0) { // Yes, underflow and borrow t += static_cast<std::int32_t>(cpp_dec_float_elem_mask); borrow = static_cast<std::int_fast8_t>(1); } else { borrow = static_cast<std::int_fast8_t>(0); } r[j] = static_cast<std::uint32_t>(t); } return static_cast<std::uint32_t>(borrow); }
2643   Операция — template <unsigned Digits10, class ExponentType, class Allocator> void cpp_dec_float<Digits10, ExponentType, Allocator>::eval_multiply_n_by_n_to_2n( std::uint32_t* r, const std::uint32_t* a, const std::uint32_t* b, const std::uint32_t count) { using local_limb_type = std::uint32_t; using local_double_limb_type = std::uint64_t; using local_reverse_iterator_type = std::reverse_iterator<local_limb_type*>; local_reverse_iterator_type ir(r + (count * 2)); local_double_limb_type carry = 0U; for(std::int32_t j = static_cast<std::int32_t>(count - 1); j >= static_cast<std::int32_t>(1); --j) { local_double_limb_type sum = carry; for(std::int32_t i = static_cast<std::int32_t>(count - 1); i >= j; --i) { sum += local_double_limb_type( local_double_limb_type(a[i]) * b[ static_cast<std::int32_t>(count - 1) - static_cast<std::int32_t>(i - j)]); } carry = static_cast<local_double_limb_type>(sum / static_cast<local_limb_type> (cpp_dec_float_elem_mask)); *ir++ = static_cast<local_limb_type> (sum - static_cast<local_double_limb_type>(static_cast<local_double_limb_type>(carry) * static_cast<local_limb_type>(cpp_dec_float_elem_mask))); } for(std::int32_t j = static_cast<std::int32_t>(count - 1); j >= static_cast<std::int32_t>(0); --j) { local_double_limb_type sum = carry; for(std::int32_t i = j; i >= static_cast<std::int32_t>(0); --i) { sum += static_cast<local_double_limb_type>(a[j - i] * static_cast<local_double_limb_type>(b[i])); } carry = static_cast<local_double_limb_type>(sum / static_cast<local_limb_type>(cpp_dec_float_elem_mask)); *ir++ = static_cast<local_limb_type> (sum - static_cast<local_double_limb_type>(static_cast<local_double_limb_type>(carry) * static_cast<local_limb_type>(cpp_dec_float_elem_mask))); } *ir = static_cast<local_limb_type>(carry); }
2690   Операция — template <unsigned Digits10, class ExponentType, class Allocator> std::uint32_t cpp_dec_float<Digits10, ExponentType, Allocator>::mul_loop_n(std::uint32_t* const u, std::uint32_t n, const std::int32_t p) { std::uint64_t carry = static_cast<std::uint64_t>(0u); // Multiplication loop. for (std::int32_t j = p - 1; j >= static_cast<std::int32_t>(0); j--) { const std::uint64_t t = static_cast<std::uint64_t>(carry + static_cast<std::uint64_t>(u[j] * static_cast<std::uint64_t>(n))); carry = static_cast<std::uint64_t>(t / static_cast<std::uint32_t>(cpp_dec_float_elem_mask)); u[j] = static_cast<std::uint32_t>(t - static_cast<std::uint64_t>(static_cast<std::uint32_t>(cpp_dec_float_elem_mask) * static_cast<std::uint64_t>(carry))); } return static_cast<std::uint32_t>(carry); }
2706   Операция — template <unsigned Digits10, class ExponentType, class Allocator> std::uint32_t cpp_dec_float<Digits10, ExponentType, Allocator>::div_loop_n(std::uint32_t* const u, std::uint32_t n, const std::int32_t p) { std::uint64_t prev = static_cast<std::uint64_t>(0u); for (std::int32_t j = static_cast<std::int32_t>(0); j < p; j++) { const std::uint64_t t = static_cast<std::uint64_t>(u[j] + static_cast<std::uint64_t>(prev * static_cast<std::uint32_t>(cpp_dec_float_elem_mask))); u[j] = static_cast<std::uint32_t>(t / n); prev = static_cast<std::uint64_t>(t - static_cast<std::uint64_t>(n * static_cast<std::uint64_t>(u[j]))); } return static_cast<std::uint32_t>(prev); }
2721   Операция — template <unsigned Digits10, class ExponentType, class Allocator> void cpp_dec_float<Digits10, ExponentType, Allocator>::eval_multiply_kara_propagate_carry(std::uint32_t* t, const std::uint32_t n, const std::uint32_t carry) { std::uint_fast8_t carry_out = ((carry != 0U) ? static_cast<std::uint_fast8_t>(1U) : static_cast<std::uint_fast8_t>(0U)); using local_reverse_iterator_type = std::reverse_iterator<std::uint32_t*>; local_reverse_iterator_type ri_t (t + n); local_reverse_iterator_type rend_t(t); while((carry_out != 0U) && (ri_t != rend_t)) { const std::uint64_t tt = *ri_t + carry_out; carry_out = ((tt >= static_cast<std::uint32_t>(cpp_dec_float_elem_mask)) ? static_cast<std::uint_fast8_t>(1U) : static_cast<std::uint_fast8_t>(0U)); *ri_t++ = static_cast<std::uint32_t>(tt - ((carry_out != 0U) ? static_cast<std::uint32_t>(cpp_dec_float_elem_mask) : static_cast<std::uint32_t>(0U))); } }
2744   Операция — template <unsigned Digits10, class ExponentType, class Allocator> void cpp_dec_float<Digits10, ExponentType, Allocator>::eval_multiply_kara_propagate_borrow(std::uint32_t* t, const std::uint32_t n, const bool has_borrow) { std::int_fast8_t borrow = (has_borrow ? static_cast<std::int_fast8_t>(1) : static_cast<std::int_fast8_t>(0)); using local_reverse_iterator_type = std::reverse_iterator<std::uint32_t*>; local_reverse_iterator_type ri_t (t + n); local_reverse_iterator_type rend_t(t); while((borrow != 0U) && (ri_t != rend_t)) { std::int32_t tt = static_cast<std::int32_t>(static_cast<std::int32_t>(*ri_t) - borrow); // Underflow? Borrow? if(tt < 0) { // Yes, underflow and borrow tt += static_cast<std::int32_t>(cpp_dec_float_elem_mask); borrow = static_cast<int_fast8_t>(1); } else { borrow = static_cast<int_fast8_t>(0); } *ri_t++ = static_cast<std::uint32_t>(tt); } }
2775   Операция — template <unsigned Digits10, class ExponentType, class Allocator> void cpp_dec_float<Digits10, ExponentType, Allocator>::eval_multiply_kara_n_by_n_to_2n( std::uint32_t* r, const std::uint32_t* a, const std::uint32_t* b, const std::uint32_t n, std::uint32_t* t) { if(n <= 32U) { static_cast<void>(t); eval_multiply_n_by_n_to_2n(r, a, b, n); } else { // Based on "Algorithm 1.3 KaratsubaMultiply", Sect. 1.3.2, page 5 // of R.P. Brent and P. Zimmermann, "Modern Computer Arithmetic", // Cambridge University Press (2011). // The Karatsuba multipliation computes the product of a*b as: // [b^N + b^(N/2)] a1*b1 + [b^(N/2)](a1 - a0)(b0 - b1) + [b^(N/2) + 1] a0*b0 // Here we visualize a and b in two components 1,0 corresponding // to the high and low order parts, respectively. // Step 1 // Calculate a1*b1 and store it in the upper-order part of r. // Calculate a0*b0 and store it in the lower-order part of r. // copy r to t0. // Step 2 // Add a1*b1 (which is t2) to the middle two-quarters of r (which is r1) // Add a0*b0 (which is t0) to the middle two-quarters of r (which is r1) // Step 3 // Calculate |a1-a0| in t0 and note the sign (i.e., the borrow flag) // Step 4 // Calculate |b0-b1| in t1 and note the sign (i.e., the borrow flag) // Step 5 // Call kara mul to calculate |a1-a0|*|b0-b1| in (t2), // while using temporary storage in t4 along the way. // Step 6 // Check the borrow signs. If a1-a0 and b0-b1 have the same signs, // then add |a1-a0|*|b0-b1| to r1, otherwise subtract it from r1. const std::uint_fast32_t nh = n / 2U; const std::uint32_t* a0 = a + nh; const std::uint32_t* a1 = a + 0U; const std::uint32_t* b0 = b + nh; const std::uint32_t* b1 = b + 0U; std::uint32_t* r0 = r + 0U; std::uint32_t* r1 = r + nh; std::uint32_t* r2 = r + n; std::uint32_t* t0 = t + 0U; std::uint32_t* t1 = t + nh; std::uint32_t* t2 = t + n; std::uint32_t* t4 = t + (n + n); // Step 1 eval_multiply_kara_n_by_n_to_2n(r0, a1, b1, static_cast<std::uint32_t>(nh), t); eval_multiply_kara_n_by_n_to_2n(r2, a0, b0, static_cast<std::uint32_t>(nh), t); std::copy(r0, r0 + (2U * n), t0); // Step 2 std::uint32_t carry; carry = eval_add_n(r1, r1, t0, static_cast<std::int32_t>(n)); eval_multiply_kara_propagate_carry(r0, static_cast<std::uint32_t>(nh), carry); carry = eval_add_n(r1, r1, t2, static_cast<std::int32_t>(n)); eval_multiply_kara_propagate_carry(r0, static_cast<std::uint32_t>(nh), carry); // Step 3 const int cmp_result_a1a0 = compare_ranges(a1, a0, static_cast<std::uint32_t>(nh)); if(cmp_result_a1a0 == 1) static_cast<void>(eval_subtract_n(t0, a1, a0, static_cast<std::int32_t>(nh))); else if(cmp_result_a1a0 == -1) static_cast<void>(eval_subtract_n(t0, a0, a1, static_cast<std::int32_t>(nh))); // Step 4 const int cmp_result_b0b1 = compare_ranges(b0, b1, static_cast<std::uint32_t>(nh)); if(cmp_result_b0b1 == 1) static_cast<void>(eval_subtract_n(t1, b0, b1, static_cast<std::int32_t>(nh))); else if(cmp_result_b0b1 == -1) static_cast<void>(eval_subtract_n(t1, b1, b0, static_cast<std::int32_t>(nh))); // Step 5 eval_multiply_kara_n_by_n_to_2n(t2, t0, t1, static_cast<std::uint32_t>(nh), t4); // Step 6 if((cmp_result_a1a0 * cmp_result_b0b1) == 1) { carry = eval_add_n(r1, r1, t2, static_cast<std::int32_t>(n)); eval_multiply_kara_propagate_carry(r0, static_cast<std::uint32_t>(nh), carry); } else if((cmp_result_a1a0 * cmp_result_b0b1) == -1) { const bool has_borrow = eval_subtract_n(r1, r1, t2, static_cast<std::int32_t>(n)); eval_multiply_kara_propagate_borrow(r0, static_cast<std::uint32_t>(nh), has_borrow); } } }
2887   Операция — template <unsigned Digits10, class ExponentType, class Allocator> cpp_dec_float<Digits10, ExponentType, Allocator> cpp_dec_float<Digits10, ExponentType, Allocator>::pow2(const long long p) { static const std::array<cpp_dec_float<Digits10, ExponentType, Allocator>, 256u> local_pow2_data = {{ cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 29u, 38735877u, 5571876u, 99218413u, 43055614u, 19454666u, 38919302u, 18803771u, 87926569u, 60431486u, 36817932u, 12890625u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 58u, 77471754u, 11143753u, 98436826u, 86111228u, 38909332u, 77838604u, 37607543u, 75853139u, 20862972u, 73635864u, 25781250u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 117u, 54943508u, 22287507u, 96873653u, 72222456u, 77818665u, 55677208u, 75215087u, 51706278u, 41725945u, 47271728u, 51562500u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 235u, 9887016u, 44575015u, 93747307u, 44444913u, 55637331u, 11354417u, 50430175u, 3412556u, 83451890u, 94543457u, 3125000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 470u, 19774032u, 89150031u, 87494614u, 88889827u, 11274662u, 22708835u, 860350u, 6825113u, 66903781u, 89086914u, 6250000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 940u, 39548065u, 78300063u, 74989229u, 77779654u, 22549324u, 45417670u, 1720700u, 13650227u, 33807563u, 78173828u, 12500000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1880u, 79096131u, 56600127u, 49978459u, 55559308u, 45098648u, 90835340u, 3441400u, 27300454u, 67615127u, 56347656u, 25000000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3761u, 58192263u, 13200254u, 99956919u, 11118616u, 90197297u, 81670680u, 6882800u, 54600909u, 35230255u, 12695312u, 50000000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 7523u, 16384526u, 26400509u, 99913838u, 22237233u, 80394595u, 63341360u, 13765601u, 9201818u, 70460510u, 25390625u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 15046u, 32769052u, 52801019u, 99827676u, 44474467u, 60789191u, 26682720u, 27531202u, 18403637u, 40921020u, 50781250u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 30092u, 65538105u, 5602039u, 99655352u, 88948935u, 21578382u, 53365440u, 55062404u, 36807274u, 81842041u, 1562500u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 60185u, 31076210u, 11204079u, 99310705u, 77897870u, 43156765u, 6730881u, 10124808u, 73614549u, 63684082u, 3125000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 120370u, 62152420u, 22408159u, 98621411u, 55795740u, 86313530u, 13461762u, 20249617u, 47229099u, 27368164u, 6250000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 240741u, 24304840u, 44816319u, 97242823u, 11591481u, 72627060u, 26923524u, 40499234u, 94458198u, 54736328u, 12500000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 481482u, 48609680u, 89632639u, 94485646u, 23182963u, 45254120u, 53847048u, 80998469u, 88916397u, 9472656u, 25000000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 962964u, 97219361u, 79265279u, 88971292u, 46365926u, 90508241u, 7694097u, 61996939u, 77832794u, 18945312u, 50000000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1925929u, 94438723u, 58530559u, 77942584u, 92731853u, 81016482u, 15388195u, 23993879u, 55665588u, 37890625u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3851859u, 88877447u, 17061119u, 55885169u, 85463707u, 62032964u, 30776390u, 47987759u, 11331176u, 75781250u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 7703719u, 77754894u, 34122239u, 11770339u, 70927415u, 24065928u, 61552780u, 95975518u, 22662353u, 51562500u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 15407439u, 55509788u, 68244478u, 23540679u, 41854830u, 48131857u, 23105561u, 91951036u, 45324707u, 3125000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 30814879u, 11019577u, 36488956u, 47081358u, 83709660u, 96263714u, 46211123u, 83902072u, 90649414u, 6250000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 61629758u, 22039154u, 72977912u, 94162717u, 67419321u, 92527428u, 92422247u, 67804145u, 81298828u, 12500000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 23259516u, 44078309u, 45955825u, 88325435u, 34838643u, 85054857u, 84844495u, 35608291u, 62597656u, 25000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u, 46519032u, 88156618u, 91911651u, 76650870u, 69677287u, 70109715u, 69688990u, 71216583u, 25195312u, 50000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4u, 93038065u, 76313237u, 83823303u, 53301741u, 39354575u, 40219431u, 39377981u, 42433166u, 50390625u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 9u, 86076131u, 52626475u, 67646607u, 6603482u, 78709150u, 80438862u, 78755962u, 84866333u, 781250u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 19u, 72152263u, 5252951u, 35293214u, 13206965u, 57418301u, 60877725u, 57511925u, 69732666u, 1562500u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 39u, 44304526u, 10505902u, 70586428u, 26413931u, 14836603u, 21755451u, 15023851u, 39465332u, 3125000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 78u, 88609052u, 21011805u, 41172856u, 52827862u, 29673206u, 43510902u, 30047702u, 78930664u, 6250000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 157u, 77218104u, 42023610u, 82345713u, 5655724u, 59346412u, 87021804u, 60095405u, 57861328u, 12500000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 315u, 54436208u, 84047221u, 64691426u, 11311449u, 18692825u, 74043609u, 20190811u, 15722656u, 25000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 631u, 8872417u, 68094443u, 29382852u, 22622898u, 37385651u, 48087218u, 40381622u, 31445312u, 50000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1262u, 17744835u, 36188886u, 58765704u, 45245796u, 74771302u, 96174436u, 80763244u, 62890625u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2524u, 35489670u, 72377773u, 17531408u, 90491593u, 49542605u, 92348873u, 61526489u, 25781250u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5048u, 70979341u, 44755546u, 35062817u, 80983186u, 99085211u, 84697747u, 23052978u, 51562500u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 10097u, 41958682u, 89511092u, 70125635u, 61966373u, 98170423u, 69395494u, 46105957u, 3125000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 20194u, 83917365u, 79022185u, 40251271u, 23932747u, 96340847u, 38790988u, 92211914u, 6250000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 40389u, 67834731u, 58044370u, 80502542u, 47865495u, 92681694u, 77581977u, 84423828u, 12500000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 80779u, 35669463u, 16088741u, 61005084u, 95730991u, 85363389u, 55163955u, 68847656u, 25000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 161558u, 71338926u, 32177483u, 22010169u, 91461983u, 70726779u, 10327911u, 37695312u, 50000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 323117u, 42677852u, 64354966u, 44020339u, 82923967u, 41453558u, 20655822u, 75390625u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 646234u, 85355705u, 28709932u, 88040679u, 65847934u, 82907116u, 41311645u, 50781250u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1292469u, 70711410u, 57419865u, 76081359u, 31695869u, 65814232u, 82623291u, 1562500u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2584939u, 41422821u, 14839731u, 52162718u, 63391739u, 31628465u, 65246582u, 3125000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5169878u, 82845642u, 29679463u, 4325437u, 26783478u, 63256931u, 30493164u, 6250000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 10339757u, 65691284u, 59358926u, 8650874u, 53566957u, 26513862u, 60986328u, 12500000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 20679515u, 31382569u, 18717852u, 17301749u, 7133914u, 53027725u, 21972656u, 25000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 41359030u, 62765138u, 37435704u, 34603498u, 14267829u, 6055450u, 43945312u, 50000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 82718061u, 25530276u, 74871408u, 69206996u, 28535658u, 12110900u, 87890625u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 65436122u, 51060553u, 49742817u, 38413992u, 57071316u, 24221801u, 75781250u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3u, 30872245u, 2121106u, 99485634u, 76827985u, 14142632u, 48443603u, 51562500u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6u, 61744490u, 4242213u, 98971269u, 53655970u, 28285264u, 96887207u, 3125000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 13u, 23488980u, 8484427u, 97942539u, 7311940u, 56570529u, 93774414u, 6250000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 26u, 46977960u, 16968855u, 95885078u, 14623881u, 13141059u, 87548828u, 12500000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 52u, 93955920u, 33937711u, 91770156u, 29247762u, 26282119u, 75097656u, 25000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 105u, 87911840u, 67875423u, 83540312u, 58495524u, 52564239u, 50195312u, 50000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 211u, 75823681u, 35750847u, 67080625u, 16991049u, 5128479u, 390625u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 423u, 51647362u, 71501695u, 34161250u, 33982098u, 10256958u, 781250u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 847u, 3294725u, 43003390u, 68322500u, 67964196u, 20513916u, 1562500u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1694u, 6589450u, 86006781u, 36645001u, 35928392u, 41027832u, 3125000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3388u, 13178901u, 72013562u, 73290002u, 71856784u, 82055664u, 6250000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6776u, 26357803u, 44027125u, 46580005u, 43713569u, 64111328u, 12500000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 13552u, 52715606u, 88054250u, 93160010u, 87427139u, 28222656u, 25000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 27105u, 5431213u, 76108501u, 86320021u, 74854278u, 56445312u, 50000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 54210u, 10862427u, 52217003u, 72640043u, 49708557u, 12890625u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 108420u, 21724855u, 4434007u, 45280086u, 99417114u, 25781250u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 216840u, 43449710u, 8868014u, 90560173u, 98834228u, 51562500u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 433680u, 86899420u, 17736029u, 81120347u, 97668457u, 3125000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 867361u, 73798840u, 35472059u, 62240695u, 95336914u, 6250000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1734723u, 47597680u, 70944119u, 24481391u, 90673828u, 12500000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3469446u, 95195361u, 41888238u, 48962783u, 81347656u, 25000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6938893u, 90390722u, 83776476u, 97925567u, 62695312u, 50000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 13877787u, 80781445u, 67552953u, 95851135u, 25390625u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 27755575u, 61562891u, 35105907u, 91702270u, 50781250u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 55511151u, 23125782u, 70211815u, 83404541u, 1562500u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 11022302u, 46251565u, 40423631u, 66809082u, 3125000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u, 22044604u, 92503130u, 80847263u, 33618164u, 6250000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4u, 44089209u, 85006261u, 61694526u, 67236328u, 12500000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 8u, 88178419u, 70012523u, 23389053u, 34472656u, 25000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 17u, 76356839u, 40025046u, 46778106u, 68945312u, 50000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 35u, 52713678u, 80050092u, 93556213u, 37890625u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 71u, 5427357u, 60100185u, 87112426u, 75781250u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 142u, 10854715u, 20200371u, 74224853u, 51562500u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 284u, 21709430u, 40400743u, 48449707u, 3125000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 568u, 43418860u, 80801486u, 96899414u, 6250000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1136u, 86837721u, 61602973u, 93798828u, 12500000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2273u, 73675443u, 23205947u, 87597656u, 25000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4547u, 47350886u, 46411895u, 75195312u, 50000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 9094u, 94701772u, 92823791u, 50390625u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 18189u, 89403545u, 85647583u, 781250u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 36379u, 78807091u, 71295166u, 1562500u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 72759u, 57614183u, 42590332u, 3125000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 145519u, 15228366u, 85180664u, 6250000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 291038u, 30456733u, 70361328u, 12500000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 582076u, 60913467u, 40722656u, 25000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1164153u, 21826934u, 81445312u, 50000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2328306u, 43653869u, 62890625u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4656612u, 87307739u, 25781250u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 9313225u, 74615478u, 51562500u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 18626451u, 49230957u, 3125000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 37252902u, 98461914u, 6250000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 74505805u, 96923828u, 12500000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 49011611u, 93847656u, 25000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u, 98023223u, 87695312u, 50000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5u, 96046447u, 75390625u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 11u, 92092895u, 50781250u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 23u, 84185791u, 1562500u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 47u, 68371582u, 3125000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 95u, 36743164u, 6250000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 190u, 73486328u, 12500000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 381u, 46972656u, 25000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 762u, 93945312u, 50000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1525u, 87890625u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3051u, 75781250u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6103u, 51562500u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 12207u, 3125000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 24414u, 6250000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 48828u, 12500000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 97656u, 25000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 195312u, 50000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 390625u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 781250u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1562500u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3125000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6250000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 12500000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 25000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 50000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 8u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 16u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 32u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 64u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 128u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 256u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 512u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1024u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2048u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4096u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 8192u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 16384u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 32768u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 65536u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 131072u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 262144u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 524288u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1048576u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2097152u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4194304u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 8388608u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 16777216u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 33554432u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 67108864u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 34217728u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u, 68435456u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5u, 36870912u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 10u, 73741824u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 21u, 47483648u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 42u, 94967296u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 85u, 89934592u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 171u, 79869184u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 343u, 59738368u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 687u, 19476736u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1374u, 38953472u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2748u, 77906944u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5497u, 55813888u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 10995u, 11627776u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 21990u, 23255552u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 43980u, 46511104u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 87960u, 93022208u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 175921u, 86044416u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 351843u, 72088832u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 703687u, 44177664u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1407374u, 88355328u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2814749u, 76710656u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5629499u, 53421312u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 11258999u, 6842624u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 22517998u, 13685248u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 45035996u, 27370496u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 90071992u, 54740992u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 80143985u, 9481984u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3u, 60287970u, 18963968u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 7u, 20575940u, 37927936u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 14u, 41151880u, 75855872u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 28u, 82303761u, 51711744u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 57u, 64607523u, 3423488u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 115u, 29215046u, 6846976u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 230u, 58430092u, 13693952u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 461u, 16860184u, 27387904u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 922u, 33720368u, 54775808u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1844u, 67440737u, 9551616u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3689u, 34881474u, 19103232u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 7378u, 69762948u, 38206464u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 14757u, 39525896u, 76412928u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 29514u, 79051793u, 52825856u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 59029u, 58103587u, 5651712u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 118059u, 16207174u, 11303424u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 236118u, 32414348u, 22606848u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 472236u, 64828696u, 45213696u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 944473u, 29657392u, 90427392u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1888946u, 59314785u, 80854784u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3777893u, 18629571u, 61709568u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 7555786u, 37259143u, 23419136u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 15111572u, 74518286u, 46838272u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 30223145u, 49036572u, 93676544u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 60446290u, 98073145u, 87353088u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 20892581u, 96146291u, 74706176u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u, 41785163u, 92292583u, 49412352u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4u, 83570327u, 84585166u, 98824704u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 9u, 67140655u, 69170333u, 97649408u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 19u, 34281311u, 38340667u, 95298816u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 38u, 68562622u, 76681335u, 90597632u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 77u, 37125245u, 53362671u, 81195264u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 154u, 74250491u, 6725343u, 62390528u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 309u, 48500982u, 13450687u, 24781056u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 618u, 97001964u, 26901374u, 49562112u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1237u, 94003928u, 53802748u, 99124224u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2475u, 88007857u, 7605497u, 98248448u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4951u, 76015714u, 15210995u, 96496896u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 9903u, 52031428u, 30421991u, 92993792u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 19807u, 4062856u, 60843983u, 85987584u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 39614u, 8125713u, 21687967u, 71975168u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 79228u, 16251426u, 43375935u, 43950336u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 158456u, 32502852u, 86751870u, 87900672u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 316912u, 65005705u, 73503741u, 75801344u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 633825u, 30011411u, 47007483u, 51602688u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1267650u, 60022822u, 94014967u, 3205376u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2535301u, 20045645u, 88029934u, 6410752u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5070602u, 40091291u, 76059868u, 12821504u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 10141204u, 80182583u, 52119736u, 25643008u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 20282409u, 60365167u, 4239472u, 51286016u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 40564819u, 20730334u, 8478945u, 2572032u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 81129638u, 41460668u, 16957890u, 5144064u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 62259276u, 82921336u, 33915780u, 10288128u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3u, 24518553u, 65842672u, 67831560u, 20576256u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6u, 49037107u, 31685345u, 35663120u, 41152512u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 12u, 98074214u, 63370690u, 71326240u, 82305024u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 25u, 96148429u, 26741381u, 42652481u, 64610048u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 51u, 92296858u, 53482762u, 85304963u, 29220096u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 103u, 84593717u, 6965525u, 70609926u, 58440192u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 207u, 69187434u, 13931051u, 41219853u, 16880384u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 415u, 38374868u, 27862102u, 82439706u, 33760768u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 830u, 76749736u, 55724205u, 64879412u, 67521536u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1661u, 53499473u, 11448411u, 29758825u, 35043072u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3323u, 6998946u, 22896822u, 59517650u, 70086144u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6646u, 13997892u, 45793645u, 19035301u, 40172288u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 13292u, 27995784u, 91587290u, 38070602u, 80344576u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 26584u, 55991569u, 83174580u, 76141205u, 60689152u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 53169u, 11983139u, 66349161u, 52282411u, 21378304u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 106338u, 23966279u, 32698323u, 4564822u, 42756608u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 212676u, 47932558u, 65396646u, 9129644u, 85513216u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 425352u, 95865117u, 30793292u, 18259289u, 71026432u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 850705u, 91730234u, 61586584u, 36518579u, 42052864u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1701411u, 83460469u, 23173168u, 73037158u, 84105728u }, 32 ), }}; cpp_dec_float<Digits10, ExponentType, Allocator> t; if(p < -128L) default_ops::detail::pow_imp(t, cpp_dec_float<Digits10, ExponentType, Allocator>::half(), static_cast<unsigned long long>(-p), std::integral_constant<bool, false>()); else if ((p >= -128L) && (p <= 127L)) t = local_pow2_data[std::size_t(p + 128)]; else default_ops::detail::pow_imp(t, cpp_dec_float<Digits10, ExponentType, Allocator>::two(), static_cast<unsigned long long>(p), std::integral_constant<bool, false>()); return t; }
3162   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_add(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& o) { result += o; }
3167   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_subtract(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& o) { result -= o; }
3172   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_multiply(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& o) { result *= o; }
3177   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_divide(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& o) { result /= o; }
3183   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_add(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const unsigned long long& o) { result.add_unsigned_long_long(o); }
3188   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_subtract(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const unsigned long long& o) { result.sub_unsigned_long_long(o); }
3193   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_multiply(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const unsigned long long& o) { result.mul_unsigned_long_long(o); }
3198   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_divide(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const unsigned long long& o) { result.div_unsigned_long_long(o); }
3204   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_add(cpp_dec_float<Digits10, ExponentType, Allocator>& result, long long o) { if (o < 0) result.sub_unsigned_long_long(boost::multiprecision::detail::unsigned_abs(o)); else { using local_ulonglong_type = typename boost::multiprecision::detail::make_unsigned<long long>::type; result.add_unsigned_long_long(static_cast<local_ulonglong_type>(o)); } }
3216   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_subtract(cpp_dec_float<Digits10, ExponentType, Allocator>& result, long long o) { if (o < 0) result.add_unsigned_long_long(boost::multiprecision::detail::unsigned_abs(o)); else { using local_ulonglong_type = typename boost::multiprecision::detail::make_unsigned<long long>::type; result.sub_unsigned_long_long(static_cast<local_ulonglong_type>(o)); } }
3228   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_multiply(cpp_dec_float<Digits10, ExponentType, Allocator>& result, long long o) { if (o < 0) { result.mul_unsigned_long_long(boost::multiprecision::detail::unsigned_abs(o)); result.negate(); } else { using local_ulonglong_type = typename boost::multiprecision::detail::make_unsigned<long long>::type; result.mul_unsigned_long_long(static_cast<local_ulonglong_type>(o)); } }
3243   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_divide(cpp_dec_float<Digits10, ExponentType, Allocator>& result, long long o) { if (o < 0) { result.div_unsigned_long_long(boost::multiprecision::detail::unsigned_abs(o)); result.negate(); } else { using local_ulonglong_type = typename boost::multiprecision::detail::make_unsigned<long long>::type; result.div_unsigned_long_long(static_cast<local_ulonglong_type>(o)); } }
3259   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_convert_to(unsigned long long* result, const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { *result = val.extract_unsigned_long_long(); }
3264   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_convert_to(long long* result, const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { *result = val.extract_signed_long_long(); }
3269   Ветка препроцессора — #ifdef BOOST_HAS_INT128
3270     Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_convert_to(uint128_type* result, const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { *result = val.extract_unsigned_int128(); }
3275     Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_convert_to(int128_type* result, const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { *result = val.extract_signed_int128(); }
3281   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_convert_to(long double* result, const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { *result = val.extract_long_double(); }
3286   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_convert_to(double* result, const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { *result = val.extract_double(); }
3291   Ветка препроцессора — #if defined(BOOST_HAS_FLOAT128)
3292     Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_convert_to(float128_type* result, const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { *result = float128_procs::strtoflt128(val.str(0, std::ios_base::scientific).c_str(), nullptr); }
3302   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline int eval_fpclassify(const cpp_dec_float<Digits10, ExponentType, Allocator>& x) { if ((x.isinf)()) return FP_INFINITE; if ((x.isnan)()) return FP_NAN; if (x.iszero()) return FP_ZERO; return FP_NORMAL; }
3314   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_abs(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& x) { result = x; if (x.isneg()) result.negate(); }
3322   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_fabs(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& x) { result = x; if (x.isneg()) result.negate(); }
3330   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_sqrt(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& x) { result = x; result.calculate_sqrt(); }
3337   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_floor(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& x) { result = x; if (!(x.isfinite)() || x.isint()) { if ((x.isnan)()) errno = EDOM; return; } if (x.isneg()) result -= cpp_dec_float<Digits10, ExponentType, Allocator>::one(); result = result.extract_integer_part(); }
3353   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_ceil(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& x) { result = x; if (!(x.isfinite)() || x.isint()) { if ((x.isnan)()) errno = EDOM; return; } if (!x.isneg()) result += cpp_dec_float<Digits10, ExponentType, Allocator>::one(); result = result.extract_integer_part(); }
3369   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_trunc(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& x) { if (x.isint() || !(x.isfinite)()) { result = x; if ((x.isnan)()) errno = EDOM; return; } result = x.extract_integer_part(); }
3382   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline ExponentType eval_ilogb(const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { if (val.iszero()) return (std::numeric_limits<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>::min)(); if ((val.isinf)()) return INT_MAX; if ((val.isnan)()) #ifdef FP_ILOGBNAN return FP_ILOGBNAN; #else return INT_MAX; #endif // Set result, to the exponent of val: return val.order(); }
3398   Операция — template <unsigned Digits10, class ExponentType, class Allocator, class ArgType> inline void eval_scalbn(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& val, ArgType e_) { using default_ops::eval_multiply; const typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type e = static_cast<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>(e_); cpp_dec_float<Digits10, ExponentType, Allocator> t(1.0, e); eval_multiply(result, val, t); }
3407   Операция — template <unsigned Digits10, class ExponentType, class Allocator, class ArgType> inline void eval_ldexp(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& x, ArgType e) { const long long the_exp = static_cast<long long>(e); if ((the_exp > (std::numeric_limits<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>::max)()) || (the_exp < (std::numeric_limits<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>::min)())) BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("Exponent value is out of range."))); result = x; if ((the_exp > static_cast<long long>(-std::numeric_limits<long long>::digits)) && (the_exp < static_cast<long long>(0))) result.div_unsigned_long_long(1ULL << static_cast<long long>(-the_exp)); else if ((the_exp < static_cast<long long>(std::numeric_limits<long long>::digits)) && (the_exp > static_cast<long long>(0))) result.mul_unsigned_long_long(1ULL << the_exp); else if (the_exp != static_cast<long long>(0)) { if ((the_exp < cpp_dec_float<Digits10, ExponentType, Allocator>::cpp_dec_float_min_exp / 2) && (x.order() > 0)) { long long half_exp = e / 2; cpp_dec_float<Digits10, ExponentType, Allocator> t = cpp_dec_float<Digits10, ExponentType, Allocator>::pow2(half_exp); result *= t; if (2 * half_exp != e) t *= 2; result *= t; } else result *= cpp_dec_float<Digits10, ExponentType, Allocator>::pow2(e); } }
3437   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline void eval_frexp(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& x, ExponentType* e) { result = x; if (result.iszero() || (result.isinf)() || (result.isnan)()) { *e = 0; return; } if (result.isneg()) result.negate(); typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type t = result.order(); BOOST_MP_USING_ABS if (abs(t) < ((std::numeric_limits<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>::max)() / 1000)) { t *= 1000; t /= 301; } else { t /= 301; t *= 1000; }
3464   Обновляет result операцией *= с cpp_dec_float<Digits10, ExponentType, Allocator>::pow2(-t)
3466   Если (result.iszero() || (result.isinf)() || (result.isnan)())
3469     Записывает в result значение x
3470     Если (result.isneg())
3471       Вызывает result.negate()
3472     Обновляет t операцией /= с 2
3473     Обновляет result операцией *= с cpp_dec_float<Digits10, ExponentType, Allocator>::pow2(-t)
3475   Объявляет — BOOST_MP_USING_ABS if (abs(result.order()) > 5)
3479   Объявляет — typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type e2;
3480   Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> r2;
3481   Вызывает eval_frexp(r2, result, &e2)
3483   Если ((t > 0) && (e2 > 0) && (t > (std::numeric_limits<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>::max)() - e2))
3484     Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Exponent is too large to be represented as a power of 2."))
3485   Если ((t < 0) && (e2 < 0) && (t < (std::numeric_limits<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>::min)() - e2))
3486     Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Exponent is too large to be represented as a power of 2."))
3487   Обновляет t операцией += с e2
3488   Записывает в result значение r2
3491   Цикл с условием — while (result.compare(cpp_dec_float<Digits10, ExponentType, Allocator>::one()) >= 0)
3493     Обновляет result операцией /= с cpp_dec_float<Digits10, ExponentType, Allocator>::two()
3494     Операция — ++t
3496   Цикл с условием — while (result.compare(cpp_dec_float<Digits10, ExponentType, Allocator>::half()) < 0)
3498     Обновляет result операцией *= с cpp_dec_float<Digits10, ExponentType, Allocator>::two()
3499     Операция — --t
3501   Записывает в *e значение t
3502   Если (x.isneg())
3503     Вызывает result.negate()
3504   Фрагмент с неоднозначным синтаксисом — }
3506   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline typename std::enable_if< !std::is_same<ExponentType, int>::value>::type eval_frexp(cpp_dec_float<Digits10, ExponentType, Allocator>& result, const cpp_dec_float<Digits10, ExponentType, Allocator>& x, int* e) { typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type t; eval_frexp(result, x, &t); if ((t > (std::numeric_limits<int>::max)()) || (t < (std::numeric_limits<int>::min)())) BOOST_MP_THROW_EXCEPTION(std::runtime_error("Exponent is outside the range of an int")); *e = static_cast<int>(t); }
3516   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline bool eval_is_zero(const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { return val.iszero(); }
3521   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline int eval_get_sign(const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { return val.iszero() ? 0 : val.isneg() ? -1 : 1; }
3527   Операция — template <unsigned Digits10, class ExponentType, class Allocator> inline std::size_t hash_value(const cpp_dec_float<Digits10, ExponentType, Allocator>& val) { return val.hash(); }
```

<a id="sym-1700199"></a>

## boost::multiprecision::backends::cpp_dec_float::cpp_dec_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2400 · function

```
boost::multiprecision::backends::cpp_dec_float::cpp_dec_float(const double mantissa,const ExponentType exponent)
```

AST · строки 2400–2457

```
2401 Инициализирует — : data(), exp(static_cast<ExponentType>(0)), neg(false), fpclass(cpp_dec_float_finite), prec_elem(cpp_dec_float_elem_number)
2410 Объявляет — const bool mantissa_is_iszero = (::fabs(mantissa) < ((std::numeric_limits<double>::min)() * (1.0 + std::numeric_limits<double>::epsilon())));
2412 Если (mantissa_is_iszero)
2414   Вызывает std::fill(data.begin(), data.end(), static_cast<std::uint32_t>(0u))
2415   Завершает вызов без значения
2418 Объявляет — const bool b_neg = (mantissa < 0.0);
2420 Объявляет — double d = ((!b_neg) ? mantissa : -mantissa);
2421 Объявляет — exponent_type e = exponent;
2423 Цикл с условием — while (d > 10.0)
2425   Обновляет d операцией /= с 10.0
2426   Операция — ++e
2428 Цикл с условием — while (d < 1.0)
2430   Обновляет d операцией *= с 10.0
2431   Операция — --e
2434 Объявляет — std::int32_t shift = static_cast<std::int32_t>(e % static_cast<std::int32_t>(cpp_dec_float_elem_digits10));
2436 Цикл с условием — while (static_cast<std::int32_t>(shift-- % cpp_dec_float_elem_digits10) != static_cast<std::int32_t>(0))
2438   Обновляет d операцией *= с 10.0
2439   Операция — --e
2442 Записывает в exp значение e
2443 Записывает в neg значение b_neg
2445 Вызывает std::fill(data.begin(), data.end(), static_cast<std::uint32_t>(0u))
2447 Объявляет — constexpr std::int32_t digit_ratio = static_cast<std::int32_t>(static_cast<std::int32_t>(std::numeric_limits<double>::digits10) / static_cast<std::int32_t>(cpp_dec_float_elem_digits10));
2448 Объявляет — constexpr std::int32_t digit_loops = static_cast<std::int32_t>(digit_ratio + static_cast<std::int32_t>(2));
2450 Цикл — for (std::int32_t i = static_cast<std::int32_t>(0); i < digit_loops; i++)
2452   Объявляет — std::uint32_t n = static_cast<std::uint32_t>(static_cast<std::uint64_t>(d));
2453   Записывает в data[static_cast<std::size_t>(i)] значение static_cast<std::uint32_t>(n)
2454   Обновляет d операцией -= с static_cast<double>(n)
2455   Обновляет d операцией *= с static_cast<double>(cpp_dec_float_elem_mask)
```

<a id="sym-1700200"></a>

## boost::multiprecision::backends::cpp_dec_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2461 · function

```
std::enable_if<std::is_floating_point<Float>::value,cpp_dec_float<Digits10,ExponentType,Allocator> &>::type boost::multiprecision::backends::cpp_dec_float::operator =(Float a)
```

AST с фрагментами · строки 2461–2516

```
2465 Объявляет — BOOST_MP_FLOAT128_USING using std::floor;
2467 Объявляет — using std::frexp;
2468 Объявляет — using std::ldexp;
2470 Если (a == 0)
2471   Возвращает *this = zero()
2473 Если (a == 1)
2474   Возвращает *this = one()
2476 Если (BOOST_MP_ISINF(a))
2478   Записывает в *this значение inf()
2479   Если (a < 0)
2480     Вызывает this->negate()
2481   Возвращает *this
2484 Если (BOOST_MP_ISNAN(a))
2485   Возвращает *this = nan()
2487 Объявляет — int e;
2488 Объявляет — Float f, term;
2489 Записывает в *this значение zero()
2491 Записывает в f значение frexp(a, &e)
2493 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISNAN(f) && !BOOST_MP_ISINF(f))
2495 Объявляет — constexpr int shift = std::numeric_limits<int>::digits - 1;
2497 Цикл с условием — while (f != static_cast<Float>(0.0f))
2500   Записывает в f значение ldexp(f, shift)
2501   Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISNAN(f) && !BOOST_MP_ISINF(f))
2502   Записывает в term значение floor(f)
2503   Обновляет e операцией -= с shift
2504   Обновляет *this операцией *= с pow2(shift)
2505   Если (term > 0)
2506     Вызывает add_unsigned_long_long(static_cast<unsigned>(term))
2507   Иначе
2508     Вызывает sub_unsigned_long_long(static_cast<unsigned>(-term))
2509   Обновляет f операцией -= с term
2512 Если (e != 0)
2513   Обновляет *this операцией *= с pow2(e)
2515 Возвращает *this
```

<a id="sym-1700201"></a>

## boost::multiprecision::backends::cpp_dec_float::from_unsigned_long_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2519 · function

```
void boost::multiprecision::backends::cpp_dec_float::from_unsigned_long_long(const unsigned long long u)
```

AST · строки 2519–2553

```
2521 Вызывает std::fill(data.begin(), data.end(), static_cast<std::uint32_t>(0u))
2523 Записывает в exp значение static_cast<exponent_type>(0)
2524 Записывает в neg значение false
2525 Записывает в fpclass значение cpp_dec_float_finite
2526 Записывает в prec_elem значение cpp_dec_float_elem_number
2528 Если (u == 0)
2530   Завершает вызов без значения
2533 Объявляет — std::size_t i = static_cast<std::size_t>(0u);
2535 Объявляет — unsigned long long uu = u;
2537 Объявляет — std::uint32_t temp[(std::numeric_limits<unsigned long long>::digits10 / static_cast<int>(cpp_dec_float_elem_digits10)) + 3] = {static_cast<std::uint32_t>(0u)};
2539 Цикл с условием — while (uu != static_cast<unsigned long long>(0u))
2541   Записывает в temp[i] значение static_cast<std::uint32_t>(uu % static_cast<unsigned long long>(cpp_dec_float_elem_mask))
2542   Записывает в uu значение static_cast<unsigned long long>(uu / static_cast<unsigned long long>(cpp_dec_float_elem_mask))
2543   Операция — ++i
2546 Если (i > static_cast<std::size_t>(1u))
2548   Обновляет exp операцией += с static_cast<exponent_type>((i - 1u) * static_cast<std::size_t>(cpp_dec_float_elem_digits10))
2551 Вызывает std::reverse(temp, temp + i)
2552 Вызывает std::copy(temp, temp + (std::min)(i, static_cast<std::size_t>(cpp_dec_float_elem_number)), data.begin())
```

<a id="sym-1700202"></a>

## boost::multiprecision::backends::cpp_dec_float::compare_ranges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2557 · function

```
int boost::multiprecision::backends::cpp_dec_float::compare_ranges(InputIteratorTypeLeft a,InputIteratorTypeRight b,const std::uint32_t count)
```

AST · строки 2557–2586

```
2561 Операция — using local_iterator_left_type = InputIteratorTypeLeft;
2562 Операция — using local_iterator_right_type = InputIteratorTypeRight;
2564 Объявляет — local_iterator_left_type begin_a(a);
2565 Объявляет — local_iterator_left_type end_a (a + static_cast<typename std::iterator_traits<local_iterator_left_type >::difference_type>(count));
2566 Объявляет — local_iterator_right_type begin_b(b);
2567 Объявляет — local_iterator_right_type end_b (b + static_cast<typename std::iterator_traits<local_iterator_right_type>::difference_type>(count));
2569 Объявляет — const auto mismatch_pair = std::mismatch(begin_a, end_a, begin_b);
2571 Объявляет — int n_return;
2573 Если ((mismatch_pair.first != end_a) || (mismatch_pair.second != end_b))
2575   Объявляет — const typename std::iterator_traits<local_iterator_left_type >::value_type left = *mismatch_pair.first;
2576   Объявляет — const typename std::iterator_traits<local_iterator_right_type>::value_type right = *mismatch_pair.second;
2578   Записывает в n_return значение ((left > right) ? 1 : -1)
2580 Иначе
2582   Записывает в n_return значение 0
2585 Возвращает n_return
```

<a id="sym-1700203"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_add_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2589 · function

```
std::uint32_t boost::multiprecision::backends::cpp_dec_float::eval_add_n(std::uint32_t * r,const std::uint32_t * u,const std::uint32_t * v,const std::int32_t count)
```

AST · строки 2589–2609

```
2595 Объявляет — std::uint_fast8_t carry = static_cast<std::uint_fast8_t>(0U);
2597 Цикл — for(std::int32_t j = static_cast<std::int32_t>(count - static_cast<std::int32_t>(1)); j >= static_cast<std::int32_t>(0); --j)
2599   Объявляет — const std::uint32_t t = static_cast<std::uint32_t>(static_cast<std::uint32_t>(u[j] + v[j]) + carry);
2601   Записывает в carry значение ((t >= static_cast<std::uint32_t>(cpp_dec_float_elem_mask)) ? static_cast<std::uint_fast8_t>(1U) : static_cast<std::uint_fast8_t>(0U))
2604   Записывает в r[j] значение static_cast<std::uint32_t>(t - ((carry != 0U) ? static_cast<std::uint32_t>(cpp_dec_float_elem_mask) : static_cast<std::uint32_t>(0U)))
2608 Возвращает static_cast<std::uint32_t>(carry)
```

<a id="sym-1700204"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_subtract_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2612 · function

```
std::uint32_t boost::multiprecision::backends::cpp_dec_float::eval_subtract_n(std::uint32_t * r,const std::uint32_t * u,const std::uint32_t * v,const std::int32_t count)
```

AST · строки 2612–2641

```
2618 Объявляет — std::int_fast8_t borrow = static_cast<std::int_fast8_t>(0);
2620 Цикл — for(std::uint32_t j = static_cast<std::uint32_t>(count - static_cast<std::int32_t>(1)); static_cast<std::int32_t>(j) >= static_cast<std::int32_t>(0); --j)
2622   Объявляет — std::int32_t t = static_cast<std::int32_t>( static_cast<std::int32_t>(u[j]) - static_cast<std::int32_t>(v[j])) - borrow;
2626   Если (t < 0)
2629     Обновляет t операцией += с static_cast<std::int32_t>(cpp_dec_float_elem_mask)
2630     Записывает в borrow значение static_cast<std::int_fast8_t>(1)
2632   Иначе
2634     Записывает в borrow значение static_cast<std::int_fast8_t>(0)
2637   Записывает в r[j] значение static_cast<std::uint32_t>(t)
2640 Возвращает static_cast<std::uint32_t>(borrow)
```

<a id="sym-1700205"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_multiply_n_by_n_to_2n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2644 · function

```
void boost::multiprecision::backends::cpp_dec_float::eval_multiply_n_by_n_to_2n(std::uint32_t * r,const std::uint32_t * a,const std::uint32_t * b,const std::uint32_t count)
```

AST · строки 2644–2688

```
2649 Операция — using local_limb_type = std::uint32_t;
2651 Операция — using local_double_limb_type = std::uint64_t;
2653 Операция — using local_reverse_iterator_type = std::reverse_iterator<local_limb_type*>;
2655 Объявляет — local_reverse_iterator_type ir(r + (count * 2));
2657 Объявляет — local_double_limb_type carry = 0U;
2659 Цикл — for(std::int32_t j = static_cast<std::int32_t>(count - 1); j >= static_cast<std::int32_t>(1); --j)
2661   Объявляет — local_double_limb_type sum = carry;
2663   Цикл — for(std::int32_t i = static_cast<std::int32_t>(count - 1); i >= j; --i)
2665     Обновляет sum операцией += с local_double_limb_type( local_double_limb_type(a[i]) * b[ static_cast<std::int32_t>(count - 1) - static_cast<std::int32_t>(i - j)])
2670   Записывает в carry значение static_cast<local_double_limb_type>(sum / static_cast<local_limb_type> (cpp_dec_float_elem_mask))
2671   Записывает в *ir++ значение static_cast<local_limb_type> (sum - static_cast<local_double_limb_type>(static_cast<local_double_limb_type>(carry) * static_cast<local_limb_type>(cpp_dec_float_elem_mask)))
2674 Цикл — for(std::int32_t j = static_cast<std::int32_t>(count - 1); j >= static_cast<std::int32_t>(0); --j)
2676   Объявляет — local_double_limb_type sum = carry;
2678   Цикл — for(std::int32_t i = j; i >= static_cast<std::int32_t>(0); --i)
2680     Обновляет sum операцией += с static_cast<local_double_limb_type>(a[j - i] * static_cast<local_double_limb_type>(b[i]))
2683   Записывает в carry значение static_cast<local_double_limb_type>(sum / static_cast<local_limb_type>(cpp_dec_float_elem_mask))
2684   Записывает в *ir++ значение static_cast<local_limb_type> (sum - static_cast<local_double_limb_type>(static_cast<local_double_limb_type>(carry) * static_cast<local_limb_type>(cpp_dec_float_elem_mask)))
2687 Записывает в *ir значение static_cast<local_limb_type>(carry)
```

<a id="sym-1700206"></a>

## boost::multiprecision::backends::cpp_dec_float::mul_loop_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2691 · function

```
std::uint32_t boost::multiprecision::backends::cpp_dec_float::mul_loop_n(std::uint32_t * const u,std::uint32_t n,const std::int32_t p)
```

AST · строки 2691–2704

```
2693 Объявляет — std::uint64_t carry = static_cast<std::uint64_t>(0u);
2696 Цикл — for (std::int32_t j = p - 1; j >= static_cast<std::int32_t>(0); j--)
2698   Объявляет — const std::uint64_t t = static_cast<std::uint64_t>(carry + static_cast<std::uint64_t>(u[j] * static_cast<std::uint64_t>(n)));
2699   Записывает в carry значение static_cast<std::uint64_t>(t / static_cast<std::uint32_t>(cpp_dec_float_elem_mask))
2700   Записывает в u[j] значение static_cast<std::uint32_t>(t - static_cast<std::uint64_t>(static_cast<std::uint32_t>(cpp_dec_float_elem_mask) * static_cast<std::uint64_t>(carry)))
2703 Возвращает static_cast<std::uint32_t>(carry)
```

<a id="sym-1700207"></a>

## boost::multiprecision::backends::cpp_dec_float::div_loop_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2707 · function

```
std::uint32_t boost::multiprecision::backends::cpp_dec_float::div_loop_n(std::uint32_t * const u,std::uint32_t n,const std::int32_t p)
```

AST · строки 2707–2719

```
2709 Объявляет — std::uint64_t prev = static_cast<std::uint64_t>(0u);
2711 Цикл — for (std::int32_t j = static_cast<std::int32_t>(0); j < p; j++)
2713   Объявляет — const std::uint64_t t = static_cast<std::uint64_t>(u[j] + static_cast<std::uint64_t>(prev * static_cast<std::uint32_t>(cpp_dec_float_elem_mask)));
2714   Записывает в u[j] значение static_cast<std::uint32_t>(t / n)
2715   Записывает в prev значение static_cast<std::uint64_t>(t - static_cast<std::uint64_t>(n * static_cast<std::uint64_t>(u[j])))
2718 Возвращает static_cast<std::uint32_t>(prev)
```

<a id="sym-1700208"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_propagate_carry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2722 · function

```
void boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_propagate_carry(std::uint32_t * t,const std::uint32_t n,const std::uint32_t carry)
```

AST · строки 2722–2742

```
2724 Объявляет — std::uint_fast8_t carry_out = ((carry != 0U) ? static_cast<std::uint_fast8_t>(1U) : static_cast<std::uint_fast8_t>(0U));
2727 Операция — using local_reverse_iterator_type = std::reverse_iterator<std::uint32_t*>;
2729 Объявляет — local_reverse_iterator_type ri_t (t + n);
2730 Объявляет — local_reverse_iterator_type rend_t(t);
2732 Цикл с условием — while((carry_out != 0U) && (ri_t != rend_t))
2734   Объявляет — const std::uint64_t tt = *ri_t + carry_out;
2736   Записывает в carry_out значение ((tt >= static_cast<std::uint32_t>(cpp_dec_float_elem_mask)) ? static_cast<std::uint_fast8_t>(1U) : static_cast<std::uint_fast8_t>(0U))
2739   Записывает в *ri_t++ значение static_cast<std::uint32_t>(tt - ((carry_out != 0U) ? static_cast<std::uint32_t>(cpp_dec_float_elem_mask) : static_cast<std::uint32_t>(0U)))
```

<a id="sym-1700209"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_propagate_borrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2745 · function

```
void boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_propagate_borrow(std::uint32_t * t,const std::uint32_t n,const bool has_borrow)
```

AST · строки 2745–2773

```
2747 Объявляет — std::int_fast8_t borrow = (has_borrow ? static_cast<std::int_fast8_t>(1) : static_cast<std::int_fast8_t>(0));
2750 Операция — using local_reverse_iterator_type = std::reverse_iterator<std::uint32_t*>;
2752 Объявляет — local_reverse_iterator_type ri_t (t + n);
2753 Объявляет — local_reverse_iterator_type rend_t(t);
2755 Цикл с условием — while((borrow != 0U) && (ri_t != rend_t))
2757   Объявляет — std::int32_t tt = static_cast<std::int32_t>(static_cast<std::int32_t>(*ri_t) - borrow);
2760   Если (tt < 0)
2763     Обновляет tt операцией += с static_cast<std::int32_t>(cpp_dec_float_elem_mask)
2764     Записывает в borrow значение static_cast<int_fast8_t>(1)
2766   Иначе
2768     Записывает в borrow значение static_cast<int_fast8_t>(0)
2771   Записывает в *ri_t++ значение static_cast<std::uint32_t>(tt)
```

<a id="sym-1700210"></a>

## boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_n_by_n_to_2n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2776 · function

```
void boost::multiprecision::backends::cpp_dec_float::eval_multiply_kara_n_by_n_to_2n(std::uint32_t * r,const std::uint32_t * a,const std::uint32_t * b,const std::uint32_t n,std::uint32_t * t)
```

AST · строки 2776–2885

```
2782 Если (n <= 32U)
2784   Вызывает static_cast<void>(t)
2786   Вызывает eval_multiply_n_by_n_to_2n(r, a, b, n)
2788 Иначе
2823   Объявляет — const std::uint_fast32_t nh = n / 2U;
2825   Объявляет — const std::uint32_t* a0 = a + nh;
2826   Объявляет — const std::uint32_t* a1 = a + 0U;
2828   Объявляет — const std::uint32_t* b0 = b + nh;
2829   Объявляет — const std::uint32_t* b1 = b + 0U;
2831   Объявляет — std::uint32_t* r0 = r + 0U;
2832   Объявляет — std::uint32_t* r1 = r + nh;
2833   Объявляет — std::uint32_t* r2 = r + n;
2835   Объявляет — std::uint32_t* t0 = t + 0U;
2836   Объявляет — std::uint32_t* t1 = t + nh;
2837   Объявляет — std::uint32_t* t2 = t + n;
2838   Объявляет — std::uint32_t* t4 = t + (n + n);
2841   Вызывает eval_multiply_kara_n_by_n_to_2n(r0, a1, b1, static_cast<std::uint32_t>(nh), t)
2842   Вызывает eval_multiply_kara_n_by_n_to_2n(r2, a0, b0, static_cast<std::uint32_t>(nh), t)
2843   Вызывает std::copy(r0, r0 + (2U * n), t0)
2846   Объявляет — std::uint32_t carry;
2847   Записывает в carry значение eval_add_n(r1, r1, t0, static_cast<std::int32_t>(n))
2848   Вызывает eval_multiply_kara_propagate_carry(r0, static_cast<std::uint32_t>(nh), carry)
2849   Записывает в carry значение eval_add_n(r1, r1, t2, static_cast<std::int32_t>(n))
2850   Вызывает eval_multiply_kara_propagate_carry(r0, static_cast<std::uint32_t>(nh), carry)
2853   Объявляет — const int cmp_result_a1a0 = compare_ranges(a1, a0, static_cast<std::uint32_t>(nh));
2855   Если (cmp_result_a1a0 == 1)
2856     Вызывает static_cast<void>(eval_subtract_n(t0, a1, a0, static_cast<std::int32_t>(nh)))
2857   Иначе
2857     Если (cmp_result_a1a0 == -1)
2858       Вызывает static_cast<void>(eval_subtract_n(t0, a0, a1, static_cast<std::int32_t>(nh)))
2861   Объявляет — const int cmp_result_b0b1 = compare_ranges(b0, b1, static_cast<std::uint32_t>(nh));
2863   Если (cmp_result_b0b1 == 1)
2864     Вызывает static_cast<void>(eval_subtract_n(t1, b0, b1, static_cast<std::int32_t>(nh)))
2865   Иначе
2865     Если (cmp_result_b0b1 == -1)
2866       Вызывает static_cast<void>(eval_subtract_n(t1, b1, b0, static_cast<std::int32_t>(nh)))
2869   Вызывает eval_multiply_kara_n_by_n_to_2n(t2, t0, t1, static_cast<std::uint32_t>(nh), t4)
2872   Если ((cmp_result_a1a0 * cmp_result_b0b1) == 1)
2874     Записывает в carry значение eval_add_n(r1, r1, t2, static_cast<std::int32_t>(n))
2876     Вызывает eval_multiply_kara_propagate_carry(r0, static_cast<std::uint32_t>(nh), carry)
2878   Иначе
2878     Если ((cmp_result_a1a0 * cmp_result_b0b1) == -1)
2880       Объявляет — const bool has_borrow = eval_subtract_n(r1, r1, t2, static_cast<std::int32_t>(n));
2882       Вызывает eval_multiply_kara_propagate_borrow(r0, static_cast<std::uint32_t>(nh), has_borrow)
```

<a id="sym-1700211"></a>

## boost::multiprecision::backends::cpp_dec_float::pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 2888 · function

```
cpp_dec_float<Digits10,ExponentType,Allocator> boost::multiprecision::backends::cpp_dec_float::pow2(const long long p)
```

AST · строки 2888–3160

```
2890 Объявляет — static const std::array<cpp_dec_float<Digits10, ExponentType, Allocator>, 256u> local_pow2_data = {{ cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 29u, 38735877u, 5571876u, 99218413u, 43055614u, 19454666u, 38919302u, 18803771u, 87926569u, 60431486u, 36817932u, 12890625u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 58u, 77471754u, 11143753u, 98436826u, 86111228u, 38909332u, 77838604u, 37607543u, 75853139u, 20862972u, 73635864u, 25781250u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 117u, 54943508u, 22287507u, 96873653u, 72222456u, 77818665u, 55677208u, 75215087u, 51706278u, 41725945u, 47271728u, 51562500u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 235u, 9887016u, 44575015u, 93747307u, 44444913u, 55637331u, 11354417u, 50430175u, 3412556u, 83451890u, 94543457u, 3125000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 470u, 19774032u, 89150031u, 87494614u, 88889827u, 11274662u, 22708835u, 860350u, 6825113u, 66903781u, 89086914u, 6250000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 940u, 39548065u, 78300063u, 74989229u, 77779654u, 22549324u, 45417670u, 1720700u, 13650227u, 33807563u, 78173828u, 12500000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1880u, 79096131u, 56600127u, 49978459u, 55559308u, 45098648u, 90835340u, 3441400u, 27300454u, 67615127u, 56347656u, 25000000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3761u, 58192263u, 13200254u, 99956919u, 11118616u, 90197297u, 81670680u, 6882800u, 54600909u, 35230255u, 12695312u, 50000000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 7523u, 16384526u, 26400509u, 99913838u, 22237233u, 80394595u, 63341360u, 13765601u, 9201818u, 70460510u, 25390625u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 15046u, 32769052u, 52801019u, 99827676u, 44474467u, 60789191u, 26682720u, 27531202u, 18403637u, 40921020u, 50781250u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 30092u, 65538105u, 5602039u, 99655352u, 88948935u, 21578382u, 53365440u, 55062404u, 36807274u, 81842041u, 1562500u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 60185u, 31076210u, 11204079u, 99310705u, 77897870u, 43156765u, 6730881u, 10124808u, 73614549u, 63684082u, 3125000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 120370u, 62152420u, 22408159u, 98621411u, 55795740u, 86313530u, 13461762u, 20249617u, 47229099u, 27368164u, 6250000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 240741u, 24304840u, 44816319u, 97242823u, 11591481u, 72627060u, 26923524u, 40499234u, 94458198u, 54736328u, 12500000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 481482u, 48609680u, 89632639u, 94485646u, 23182963u, 45254120u, 53847048u, 80998469u, 88916397u, 9472656u, 25000000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 962964u, 97219361u, 79265279u, 88971292u, 46365926u, 90508241u, 7694097u, 61996939u, 77832794u, 18945312u, 50000000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1925929u, 94438723u, 58530559u, 77942584u, 92731853u, 81016482u, 15388195u, 23993879u, 55665588u, 37890625u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3851859u, 88877447u, 17061119u, 55885169u, 85463707u, 62032964u, 30776390u, 47987759u, 11331176u, 75781250u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 7703719u, 77754894u, 34122239u, 11770339u, 70927415u, 24065928u, 61552780u, 95975518u, 22662353u, 51562500u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 15407439u, 55509788u, 68244478u, 23540679u, 41854830u, 48131857u, 23105561u, 91951036u, 45324707u, 3125000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 30814879u, 11019577u, 36488956u, 47081358u, 83709660u, 96263714u, 46211123u, 83902072u, 90649414u, 6250000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 61629758u, 22039154u, 72977912u, 94162717u, 67419321u, 92527428u, 92422247u, 67804145u, 81298828u, 12500000u }, -40 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 23259516u, 44078309u, 45955825u, 88325435u, 34838643u, 85054857u, 84844495u, 35608291u, 62597656u, 25000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u, 46519032u, 88156618u, 91911651u, 76650870u, 69677287u, 70109715u, 69688990u, 71216583u, 25195312u, 50000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4u, 93038065u, 76313237u, 83823303u, 53301741u, 39354575u, 40219431u, 39377981u, 42433166u, 50390625u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 9u, 86076131u, 52626475u, 67646607u, 6603482u, 78709150u, 80438862u, 78755962u, 84866333u, 781250u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 19u, 72152263u, 5252951u, 35293214u, 13206965u, 57418301u, 60877725u, 57511925u, 69732666u, 1562500u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 39u, 44304526u, 10505902u, 70586428u, 26413931u, 14836603u, 21755451u, 15023851u, 39465332u, 3125000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 78u, 88609052u, 21011805u, 41172856u, 52827862u, 29673206u, 43510902u, 30047702u, 78930664u, 6250000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 157u, 77218104u, 42023610u, 82345713u, 5655724u, 59346412u, 87021804u, 60095405u, 57861328u, 12500000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 315u, 54436208u, 84047221u, 64691426u, 11311449u, 18692825u, 74043609u, 20190811u, 15722656u, 25000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 631u, 8872417u, 68094443u, 29382852u, 22622898u, 37385651u, 48087218u, 40381622u, 31445312u, 50000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1262u, 17744835u, 36188886u, 58765704u, 45245796u, 74771302u, 96174436u, 80763244u, 62890625u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2524u, 35489670u, 72377773u, 17531408u, 90491593u, 49542605u, 92348873u, 61526489u, 25781250u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5048u, 70979341u, 44755546u, 35062817u, 80983186u, 99085211u, 84697747u, 23052978u, 51562500u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 10097u, 41958682u, 89511092u, 70125635u, 61966373u, 98170423u, 69395494u, 46105957u, 3125000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 20194u, 83917365u, 79022185u, 40251271u, 23932747u, 96340847u, 38790988u, 92211914u, 6250000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 40389u, 67834731u, 58044370u, 80502542u, 47865495u, 92681694u, 77581977u, 84423828u, 12500000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 80779u, 35669463u, 16088741u, 61005084u, 95730991u, 85363389u, 55163955u, 68847656u, 25000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 161558u, 71338926u, 32177483u, 22010169u, 91461983u, 70726779u, 10327911u, 37695312u, 50000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 323117u, 42677852u, 64354966u, 44020339u, 82923967u, 41453558u, 20655822u, 75390625u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 646234u, 85355705u, 28709932u, 88040679u, 65847934u, 82907116u, 41311645u, 50781250u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1292469u, 70711410u, 57419865u, 76081359u, 31695869u, 65814232u, 82623291u, 1562500u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2584939u, 41422821u, 14839731u, 52162718u, 63391739u, 31628465u, 65246582u, 3125000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5169878u, 82845642u, 29679463u, 4325437u, 26783478u, 63256931u, 30493164u, 6250000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 10339757u, 65691284u, 59358926u, 8650874u, 53566957u, 26513862u, 60986328u, 12500000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 20679515u, 31382569u, 18717852u, 17301749u, 7133914u, 53027725u, 21972656u, 25000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 41359030u, 62765138u, 37435704u, 34603498u, 14267829u, 6055450u, 43945312u, 50000000u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 82718061u, 25530276u, 74871408u, 69206996u, 28535658u, 12110900u, 87890625u }, -32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 65436122u, 51060553u, 49742817u, 38413992u, 57071316u, 24221801u, 75781250u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3u, 30872245u, 2121106u, 99485634u, 76827985u, 14142632u, 48443603u, 51562500u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6u, 61744490u, 4242213u, 98971269u, 53655970u, 28285264u, 96887207u, 3125000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 13u, 23488980u, 8484427u, 97942539u, 7311940u, 56570529u, 93774414u, 6250000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 26u, 46977960u, 16968855u, 95885078u, 14623881u, 13141059u, 87548828u, 12500000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 52u, 93955920u, 33937711u, 91770156u, 29247762u, 26282119u, 75097656u, 25000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 105u, 87911840u, 67875423u, 83540312u, 58495524u, 52564239u, 50195312u, 50000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 211u, 75823681u, 35750847u, 67080625u, 16991049u, 5128479u, 390625u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 423u, 51647362u, 71501695u, 34161250u, 33982098u, 10256958u, 781250u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 847u, 3294725u, 43003390u, 68322500u, 67964196u, 20513916u, 1562500u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1694u, 6589450u, 86006781u, 36645001u, 35928392u, 41027832u, 3125000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3388u, 13178901u, 72013562u, 73290002u, 71856784u, 82055664u, 6250000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6776u, 26357803u, 44027125u, 46580005u, 43713569u, 64111328u, 12500000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 13552u, 52715606u, 88054250u, 93160010u, 87427139u, 28222656u, 25000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 27105u, 5431213u, 76108501u, 86320021u, 74854278u, 56445312u, 50000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 54210u, 10862427u, 52217003u, 72640043u, 49708557u, 12890625u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 108420u, 21724855u, 4434007u, 45280086u, 99417114u, 25781250u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 216840u, 43449710u, 8868014u, 90560173u, 98834228u, 51562500u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 433680u, 86899420u, 17736029u, 81120347u, 97668457u, 3125000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 867361u, 73798840u, 35472059u, 62240695u, 95336914u, 6250000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1734723u, 47597680u, 70944119u, 24481391u, 90673828u, 12500000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3469446u, 95195361u, 41888238u, 48962783u, 81347656u, 25000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6938893u, 90390722u, 83776476u, 97925567u, 62695312u, 50000000u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 13877787u, 80781445u, 67552953u, 95851135u, 25390625u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 27755575u, 61562891u, 35105907u, 91702270u, 50781250u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 55511151u, 23125782u, 70211815u, 83404541u, 1562500u }, -24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 11022302u, 46251565u, 40423631u, 66809082u, 3125000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u, 22044604u, 92503130u, 80847263u, 33618164u, 6250000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4u, 44089209u, 85006261u, 61694526u, 67236328u, 12500000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 8u, 88178419u, 70012523u, 23389053u, 34472656u, 25000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 17u, 76356839u, 40025046u, 46778106u, 68945312u, 50000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 35u, 52713678u, 80050092u, 93556213u, 37890625u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 71u, 5427357u, 60100185u, 87112426u, 75781250u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 142u, 10854715u, 20200371u, 74224853u, 51562500u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 284u, 21709430u, 40400743u, 48449707u, 3125000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 568u, 43418860u, 80801486u, 96899414u, 6250000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1136u, 86837721u, 61602973u, 93798828u, 12500000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2273u, 73675443u, 23205947u, 87597656u, 25000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4547u, 47350886u, 46411895u, 75195312u, 50000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 9094u, 94701772u, 92823791u, 50390625u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 18189u, 89403545u, 85647583u, 781250u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 36379u, 78807091u, 71295166u, 1562500u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 72759u, 57614183u, 42590332u, 3125000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 145519u, 15228366u, 85180664u, 6250000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 291038u, 30456733u, 70361328u, 12500000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 582076u, 60913467u, 40722656u, 25000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1164153u, 21826934u, 81445312u, 50000000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2328306u, 43653869u, 62890625u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4656612u, 87307739u, 25781250u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 9313225u, 74615478u, 51562500u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 18626451u, 49230957u, 3125000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 37252902u, 98461914u, 6250000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 74505805u, 96923828u, 12500000u }, -16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 49011611u, 93847656u, 25000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u, 98023223u, 87695312u, 50000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5u, 96046447u, 75390625u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 11u, 92092895u, 50781250u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 23u, 84185791u, 1562500u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 47u, 68371582u, 3125000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 95u, 36743164u, 6250000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 190u, 73486328u, 12500000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 381u, 46972656u, 25000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 762u, 93945312u, 50000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1525u, 87890625u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3051u, 75781250u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6103u, 51562500u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 12207u, 3125000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 24414u, 6250000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 48828u, 12500000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 97656u, 25000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 195312u, 50000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 390625u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 781250u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1562500u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3125000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6250000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 12500000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 25000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 50000000u }, -8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 8u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 16u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 32u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 64u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 128u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 256u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 512u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1024u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2048u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4096u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 8192u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 16384u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 32768u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 65536u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 131072u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 262144u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 524288u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1048576u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2097152u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4194304u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 8388608u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 16777216u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 33554432u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 67108864u }, 0 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 34217728u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u, 68435456u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5u, 36870912u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 10u, 73741824u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 21u, 47483648u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 42u, 94967296u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 85u, 89934592u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 171u, 79869184u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 343u, 59738368u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 687u, 19476736u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1374u, 38953472u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2748u, 77906944u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5497u, 55813888u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 10995u, 11627776u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 21990u, 23255552u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 43980u, 46511104u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 87960u, 93022208u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 175921u, 86044416u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 351843u, 72088832u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 703687u, 44177664u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1407374u, 88355328u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2814749u, 76710656u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5629499u, 53421312u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 11258999u, 6842624u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 22517998u, 13685248u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 45035996u, 27370496u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 90071992u, 54740992u }, 8 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 80143985u, 9481984u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3u, 60287970u, 18963968u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 7u, 20575940u, 37927936u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 14u, 41151880u, 75855872u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 28u, 82303761u, 51711744u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 57u, 64607523u, 3423488u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 115u, 29215046u, 6846976u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 230u, 58430092u, 13693952u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 461u, 16860184u, 27387904u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 922u, 33720368u, 54775808u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1844u, 67440737u, 9551616u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3689u, 34881474u, 19103232u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 7378u, 69762948u, 38206464u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 14757u, 39525896u, 76412928u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 29514u, 79051793u, 52825856u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 59029u, 58103587u, 5651712u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 118059u, 16207174u, 11303424u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 236118u, 32414348u, 22606848u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 472236u, 64828696u, 45213696u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 944473u, 29657392u, 90427392u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1888946u, 59314785u, 80854784u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3777893u, 18629571u, 61709568u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 7555786u, 37259143u, 23419136u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 15111572u, 74518286u, 46838272u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 30223145u, 49036572u, 93676544u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 60446290u, 98073145u, 87353088u }, 16 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 20892581u, 96146291u, 74706176u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2u, 41785163u, 92292583u, 49412352u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4u, 83570327u, 84585166u, 98824704u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 9u, 67140655u, 69170333u, 97649408u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 19u, 34281311u, 38340667u, 95298816u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 38u, 68562622u, 76681335u, 90597632u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 77u, 37125245u, 53362671u, 81195264u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 154u, 74250491u, 6725343u, 62390528u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 309u, 48500982u, 13450687u, 24781056u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 618u, 97001964u, 26901374u, 49562112u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1237u, 94003928u, 53802748u, 99124224u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2475u, 88007857u, 7605497u, 98248448u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 4951u, 76015714u, 15210995u, 96496896u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 9903u, 52031428u, 30421991u, 92993792u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 19807u, 4062856u, 60843983u, 85987584u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 39614u, 8125713u, 21687967u, 71975168u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 79228u, 16251426u, 43375935u, 43950336u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 158456u, 32502852u, 86751870u, 87900672u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 316912u, 65005705u, 73503741u, 75801344u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 633825u, 30011411u, 47007483u, 51602688u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1267650u, 60022822u, 94014967u, 3205376u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 2535301u, 20045645u, 88029934u, 6410752u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 5070602u, 40091291u, 76059868u, 12821504u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 10141204u, 80182583u, 52119736u, 25643008u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 20282409u, 60365167u, 4239472u, 51286016u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 40564819u, 20730334u, 8478945u, 2572032u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 81129638u, 41460668u, 16957890u, 5144064u }, 24 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1u, 62259276u, 82921336u, 33915780u, 10288128u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3u, 24518553u, 65842672u, 67831560u, 20576256u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6u, 49037107u, 31685345u, 35663120u, 41152512u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 12u, 98074214u, 63370690u, 71326240u, 82305024u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 25u, 96148429u, 26741381u, 42652481u, 64610048u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 51u, 92296858u, 53482762u, 85304963u, 29220096u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 103u, 84593717u, 6965525u, 70609926u, 58440192u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 207u, 69187434u, 13931051u, 41219853u, 16880384u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 415u, 38374868u, 27862102u, 82439706u, 33760768u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 830u, 76749736u, 55724205u, 64879412u, 67521536u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1661u, 53499473u, 11448411u, 29758825u, 35043072u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 3323u, 6998946u, 22896822u, 59517650u, 70086144u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 6646u, 13997892u, 45793645u, 19035301u, 40172288u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 13292u, 27995784u, 91587290u, 38070602u, 80344576u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 26584u, 55991569u, 83174580u, 76141205u, 60689152u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 53169u, 11983139u, 66349161u, 52282411u, 21378304u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 106338u, 23966279u, 32698323u, 4564822u, 42756608u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 212676u, 47932558u, 65396646u, 9129644u, 85513216u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 425352u, 95865117u, 30793292u, 18259289u, 71026432u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 850705u, 91730234u, 61586584u, 36518579u, 42052864u }, 32 ), cpp_dec_float<Digits10, ExponentType, Allocator>::from_lst( { 1701411u, 83460469u, 23173168u, 73037158u, 84105728u }, 32 ), }};
3150 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> t;
3152 Если (p < -128L)
3153   Вызывает default_ops::detail::pow_imp(t, cpp_dec_float<Digits10, ExponentType, Allocator>::half(), static_cast<unsigned long long>(-p), std::integral_constant<bool, false>())
3154 Иначе
3154   Если ((p >= -128L) && (p <= 127L))
3155     Записывает в t значение local_pow2_data[std::size_t(p + 128)]
3156   Иначе
3157     Вызывает default_ops::detail::pow_imp(t, cpp_dec_float<Digits10, ExponentType, Allocator>::two(), static_cast<unsigned long long>(p), std::integral_constant<bool, false>())
3159 Возвращает t
```

<a id="sym-1700212"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3163 · function

```
void boost::multiprecision::backends::eval_add(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & o)
```

AST · строки 3163–3166

```
3165 Обновляет result операцией += с o
```

<a id="sym-1700213"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3168 · function

```
void boost::multiprecision::backends::eval_subtract(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & o)
```

AST · строки 3168–3171

```
3170 Обновляет result операцией -= с o
```

<a id="sym-1700214"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3173 · function

```
void boost::multiprecision::backends::eval_multiply(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & o)
```

AST · строки 3173–3176

```
3175 Обновляет result операцией *= с o
```

<a id="sym-1700215"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3178 · function

```
void boost::multiprecision::backends::eval_divide(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & o)
```

AST · строки 3178–3181

```
3180 Обновляет result операцией /= с o
```

<a id="sym-1700216"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3184 · function

```
void boost::multiprecision::backends::eval_add(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const unsigned long long & o)
```

Передаёт управление result.add_unsigned_long_long с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 3184–3187

```
3186 Вызывает result.add_unsigned_long_long(o)
```

<a id="sym-1700217"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3189 · function

```
void boost::multiprecision::backends::eval_subtract(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const unsigned long long & o)
```

Передаёт управление result.sub_unsigned_long_long с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 3189–3192

```
3191 Вызывает result.sub_unsigned_long_long(o)
```

<a id="sym-1700218"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3194 · function

```
void boost::multiprecision::backends::eval_multiply(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const unsigned long long & o)
```

Передаёт управление result.mul_unsigned_long_long с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 3194–3197

```
3196 Вызывает result.mul_unsigned_long_long(o)
```

<a id="sym-1700219"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3199 · function

```
void boost::multiprecision::backends::eval_divide(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const unsigned long long & o)
```

Передаёт управление result.div_unsigned_long_long с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 3199–3202

```
3201 Вызывает result.div_unsigned_long_long(o)
```

<a id="sym-1700220"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3205 · function

```
void boost::multiprecision::backends::eval_add(cpp_dec_float<Digits10,ExponentType,Allocator> & result,long long o)
```

AST · строки 3205–3215

```
3207 Если (o < 0)
3208   Вызывает result.sub_unsigned_long_long(boost::multiprecision::detail::unsigned_abs(o))
3209 Иначе
3211   Операция — using local_ulonglong_type = typename boost::multiprecision::detail::make_unsigned<long long>::type;
3213   Вызывает result.add_unsigned_long_long(static_cast<local_ulonglong_type>(o))
```

<a id="sym-1700221"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3217 · function

```
void boost::multiprecision::backends::eval_subtract(cpp_dec_float<Digits10,ExponentType,Allocator> & result,long long o)
```

AST · строки 3217–3227

```
3219 Если (o < 0)
3220   Вызывает result.add_unsigned_long_long(boost::multiprecision::detail::unsigned_abs(o))
3221 Иначе
3223   Операция — using local_ulonglong_type = typename boost::multiprecision::detail::make_unsigned<long long>::type;
3225   Вызывает result.sub_unsigned_long_long(static_cast<local_ulonglong_type>(o))
```

<a id="sym-1700222"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3229 · function

```
void boost::multiprecision::backends::eval_multiply(cpp_dec_float<Digits10,ExponentType,Allocator> & result,long long o)
```

AST · строки 3229–3242

```
3231 Если (o < 0)
3233   Вызывает result.mul_unsigned_long_long(boost::multiprecision::detail::unsigned_abs(o))
3234   Вызывает result.negate()
3236 Иначе
3238   Операция — using local_ulonglong_type = typename boost::multiprecision::detail::make_unsigned<long long>::type;
3240   Вызывает result.mul_unsigned_long_long(static_cast<local_ulonglong_type>(o))
```

<a id="sym-1700223"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3244 · function

```
void boost::multiprecision::backends::eval_divide(cpp_dec_float<Digits10,ExponentType,Allocator> & result,long long o)
```

AST · строки 3244–3257

```
3246 Если (o < 0)
3248   Вызывает result.div_unsigned_long_long(boost::multiprecision::detail::unsigned_abs(o))
3249   Вызывает result.negate()
3251 Иначе
3253   Операция — using local_ulonglong_type = typename boost::multiprecision::detail::make_unsigned<long long>::type;
3255   Вызывает result.div_unsigned_long_long(static_cast<local_ulonglong_type>(o))
```

<a id="sym-1700224"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3260 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long long * result,const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

AST · строки 3260–3263

```
3262 Записывает в *result значение val.extract_unsigned_long_long()
```

<a id="sym-1700225"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3265 · function

```
void boost::multiprecision::backends::eval_convert_to(long long * result,const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

AST · строки 3265–3268

```
3267 Записывает в *result значение val.extract_signed_long_long()
```

<a id="sym-1700226"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3271 · function

```
void boost::multiprecision::backends::eval_convert_to(uint128_type * result,const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

AST · строки 3271–3274

```
3273 Записывает в *result значение val.extract_unsigned_int128()
```

<a id="sym-1700227"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3276 · function

```
void boost::multiprecision::backends::eval_convert_to(int128_type * result,const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

AST · строки 3276–3279

```
3278 Записывает в *result значение val.extract_signed_int128()
```

<a id="sym-1700228"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3282 · function

```
void boost::multiprecision::backends::eval_convert_to(long double * result,const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

AST · строки 3282–3285

```
3284 Записывает в *result значение val.extract_long_double()
```

<a id="sym-1700229"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3287 · function

```
void boost::multiprecision::backends::eval_convert_to(double * result,const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

AST · строки 3287–3290

```
3289 Записывает в *result значение val.extract_double()
```

<a id="sym-1700230"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3293 · function

```
void boost::multiprecision::backends::eval_convert_to(float128_type * result,const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

AST · строки 3293–3296

```
3295 Записывает в *result значение float128_procs::strtoflt128(val.str(0, std::ios_base::scientific).c_str(), nullptr)
```

<a id="sym-1700231"></a>

## boost::multiprecision::backends::eval_fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3303 · function

```
int boost::multiprecision::backends::eval_fpclassify(const cpp_dec_float<Digits10,ExponentType,Allocator> & x)
```

AST · строки 3303–3312

```
3305 Если ((x.isinf)())
3306   Возвращает FP_INFINITE
3307 Если ((x.isnan)())
3308   Возвращает FP_NAN
3309 Если (x.iszero())
3310   Возвращает FP_ZERO
3311 Возвращает FP_NORMAL
```

<a id="sym-1700232"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3315 · function

```
void boost::multiprecision::backends::eval_abs(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & x)
```

AST · строки 3315–3320

```
3317 Записывает в result значение x
3318 Если (x.isneg())
3319   Вызывает result.negate()
```

<a id="sym-1700233"></a>

## boost::multiprecision::backends::eval_fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3323 · function

```
void boost::multiprecision::backends::eval_fabs(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & x)
```

AST · строки 3323–3328

```
3325 Записывает в result значение x
3326 Если (x.isneg())
3327   Вызывает result.negate()
```

<a id="sym-1700234"></a>

## boost::multiprecision::backends::eval_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3331 · function

```
void boost::multiprecision::backends::eval_sqrt(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & x)
```

AST · строки 3331–3335

```
3333 Записывает в result значение x
3334 Вызывает result.calculate_sqrt()
```

<a id="sym-1700235"></a>

## boost::multiprecision::backends::eval_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3338 · function

```
void boost::multiprecision::backends::eval_floor(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & x)
```

AST · строки 3338–3351

```
3340 Записывает в result значение x
3341 Если (!(x.isfinite)() || x.isint())
3343   Если ((x.isnan)())
3344     Записывает в errno значение EDOM
3345   Завершает вызов без значения
3348 Если (x.isneg())
3349   Обновляет result операцией -= с cpp_dec_float<Digits10, ExponentType, Allocator>::one()
3350 Записывает в result значение result.extract_integer_part()
```

<a id="sym-1700236"></a>

## boost::multiprecision::backends::eval_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3354 · function

```
void boost::multiprecision::backends::eval_ceil(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & x)
```

AST · строки 3354–3367

```
3356 Записывает в result значение x
3357 Если (!(x.isfinite)() || x.isint())
3359   Если ((x.isnan)())
3360     Записывает в errno значение EDOM
3361   Завершает вызов без значения
3364 Если (!x.isneg())
3365   Обновляет result операцией += с cpp_dec_float<Digits10, ExponentType, Allocator>::one()
3366 Записывает в result значение result.extract_integer_part()
```

<a id="sym-1700237"></a>

## boost::multiprecision::backends::eval_trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3370 · function

```
void boost::multiprecision::backends::eval_trunc(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & x)
```

AST · строки 3370–3380

```
3372 Если (x.isint() || !(x.isfinite)())
3374   Записывает в result значение x
3375   Если ((x.isnan)())
3376     Записывает в errno значение EDOM
3377   Завершает вызов без значения
3379 Записывает в result значение x.extract_integer_part()
```

<a id="sym-1700238"></a>

## boost::multiprecision::backends::eval_ilogb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3383 · function

```
ExponentType boost::multiprecision::backends::eval_ilogb(const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

AST с фрагментами · строки 3383–3397

```
3385 Если (val.iszero())
3386   Возвращает (std::numeric_limits<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>::min)()
3387 Если ((val.isinf)())
3388   Возвращает INT_MAX
3389 Если ((val.isnan)())
3389   Операция — 
3390 Ветка препроцессора — #ifdef FP_ILOGBNAN
3391   Возвращает FP_ILOGBNAN
3392   Ветка препроцессора — #else
3393     Возвращает INT_MAX
3396 Возвращает val.order()
```

<a id="sym-1700239"></a>

## boost::multiprecision::backends::eval_scalbn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3399 · function

```
void boost::multiprecision::backends::eval_scalbn(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & val,ArgType e_)
```

AST · строки 3399–3405

```
3401 Объявляет — using default_ops::eval_multiply;
3402 Объявляет — const typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type e = static_cast<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>(e_);
3403 Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> t(1.0, e);
3404 Вызывает eval_multiply(result, val, t)
```

<a id="sym-1700240"></a>

## boost::multiprecision::backends::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3408 · function

```
void boost::multiprecision::backends::eval_ldexp(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & x,ArgType e)
```

AST · строки 3408–3435

```
3410 Объявляет — const long long the_exp = static_cast<long long>(e);
3412 Если ((the_exp > (std::numeric_limits<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>::max)()) || (the_exp < (std::numeric_limits<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>::min)()))
3413   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("Exponent value is out of range.")))
3415 Записывает в result значение x
3417 Если ((the_exp > static_cast<long long>(-std::numeric_limits<long long>::digits)) && (the_exp < static_cast<long long>(0)))
3418   Вызывает result.div_unsigned_long_long(1ULL << static_cast<long long>(-the_exp))
3419 Иначе
3419   Если ((the_exp < static_cast<long long>(std::numeric_limits<long long>::digits)) && (the_exp > static_cast<long long>(0)))
3420     Вызывает result.mul_unsigned_long_long(1ULL << the_exp)
3421   Иначе
3421     Если (the_exp != static_cast<long long>(0))
3423       Если ((the_exp < cpp_dec_float<Digits10, ExponentType, Allocator>::cpp_dec_float_min_exp / 2) && (x.order() > 0))
3425         Объявляет — long long half_exp = e / 2;
3426         Объявляет — cpp_dec_float<Digits10, ExponentType, Allocator> t = cpp_dec_float<Digits10, ExponentType, Allocator>::pow2(half_exp);
3427         Обновляет result операцией *= с t
3428         Если (2 * half_exp != e)
3429           Обновляет t операцией *= с 2
3430         Обновляет result операцией *= с t
3432       Иначе
3433         Обновляет result операцией *= с cpp_dec_float<Digits10, ExponentType, Allocator>::pow2(e)
```

<a id="sym-1700241"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3438 · function

```
void boost::multiprecision::backends::eval_frexp(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & x,ExponentType * e)
```

AST с фрагментами · строки 3438–3504

```
3440 Записывает в result значение x
3442 Если (result.iszero() || (result.isinf)() || (result.isnan)())
3444   Записывает в *e значение 0
3445   Завершает вызов без значения
3448 Если (result.isneg())
3449   Вызывает result.negate()
3451 Объявляет — typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type t = result.order();
3452 Объявляет — BOOST_MP_USING_ABS if (abs(t) < ((std::numeric_limits<typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type>::max)() / 1000))
3455 Обновляет t операцией *= с 1000
3456 Обновляет t операцией /= с 301
3458 Операция — else { t /= 301
3461 Обновляет t операцией *= с 1000
```

<a id="sym-1700242"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3507 · function

```
std::enable_if<!std::is_same<ExponentType,int>::value>::type boost::multiprecision::backends::eval_frexp(cpp_dec_float<Digits10,ExponentType,Allocator> & result,const cpp_dec_float<Digits10,ExponentType,Allocator> & x,int * e)
```

AST · строки 3507–3514

```
3509 Объявляет — typename cpp_dec_float<Digits10, ExponentType, Allocator>::exponent_type t;
3510 Вызывает eval_frexp(result, x, &t)
3511 Если ((t > (std::numeric_limits<int>::max)()) || (t < (std::numeric_limits<int>::min)()))
3512   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Exponent is outside the range of an int"))
3513 Записывает в *e значение static_cast<int>(t)
```

<a id="sym-1700243"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3517 · function

```
bool boost::multiprecision::backends::eval_is_zero(const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

Возвращает результат val.iszero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3517–3520

```
3519 Возвращает val.iszero()
```

<a id="sym-1700244"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3522 · function

```
int boost::multiprecision::backends::eval_get_sign(const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

AST · строки 3522–3525

```
3524 Возвращает val.iszero() ? 0 : val.isneg() ? -1 : 1
```

<a id="sym-1700245"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3528 · function

```
std::size_t boost::multiprecision::backends::hash_value(const cpp_dec_float<Digits10,ExponentType,Allocator> & val)
```

Возвращает результат val.hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3528–3531

```
3530 Возвращает val.hash()
```

<a id="sym-1700246"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3595 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_dec_float<Digits10,ExponentType,Allocator>,ExpressionTemplates> std::numeric_limits::lowest()
```

AST · строки 3595–3595

```
3595 Возвращает boost::multiprecision::cpp_dec_float<Digits10, ExponentType, Allocator>::zero()
```

<a id="sym-1700247"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3596 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_dec_float<Digits10,ExponentType,Allocator>,ExpressionTemplates> std::numeric_limits::epsilon()
```

AST · строки 3596–3596

```
3596 Возвращает boost::multiprecision::cpp_dec_float<Digits10, ExponentType, Allocator>::eps()
```

<a id="sym-1700248"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3597 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_dec_float<Digits10,ExponentType,Allocator>,ExpressionTemplates> std::numeric_limits::round_error()
```

AST · строки 3597–3597

```
3597 Возвращает 0.5L
```

<a id="sym-1700249"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3598 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_dec_float<Digits10,ExponentType,Allocator>,ExpressionTemplates> std::numeric_limits::infinity()
```

AST · строки 3598–3598

```
3598 Возвращает boost::multiprecision::cpp_dec_float<Digits10, ExponentType, Allocator>::inf()
```

<a id="sym-1700250"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3599 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_dec_float<Digits10,ExponentType,Allocator>,ExpressionTemplates> std::numeric_limits::quiet_NaN()
```

AST · строки 3599–3599

```
3599 Возвращает boost::multiprecision::cpp_dec_float<Digits10, ExponentType, Allocator>::nan()
```

<a id="sym-1700251"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3600 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_dec_float<Digits10,ExponentType,Allocator>,ExpressionTemplates> std::numeric_limits::signaling_NaN()
```

AST · строки 3600–3600

```
3600 Возвращает boost::multiprecision::cpp_dec_float<Digits10, ExponentType, Allocator>::zero()
```

<a id="sym-1700252"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_dec_float.hpp, строка 3601 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_dec_float<Digits10,ExponentType,Allocator>,ExpressionTemplates> std::numeric_limits::denorm_min()
```

AST · строки 3601–3601

```
3601 Возвращает (boost::multiprecision::cpp_dec_float<Digits10, ExponentType, Allocator>::min)()
```

<a id="sym-1700253"></a>

## boost::multiprecision::backends::detail::verify_new_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 163 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::detail::verify_new_size(std::size_t new_size,std::size_t min_size,const std::integral_constant<int,checked> &)
```

AST · строки 163–167

```
165 Если (new_size < min_size)
166   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Unable to allocate sufficient storage for the value of the result: value overflows the maximum allowable magnitude."))
```

<a id="sym-1700254"></a>

## boost::multiprecision::backends::detail::verify_new_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 168 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::detail::verify_new_size(std::size_t,std::size_t,const std::integral_constant<int,unchecked> &)
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1700255"></a>

## boost::multiprecision::backends::detail::verify_limb_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 171 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::detail::verify_limb_mask(bool b,U limb,U mask,const std::integral_constant<int,checked> &)
```

AST · строки 171–176

```
174 Если (b && (limb & ~mask))
175   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Overflow in cpp_int arithmetic: there is insufficient precision in the target type to hold all of the bits of the result."))
```

<a id="sym-1700256"></a>

## boost::multiprecision::backends::detail::verify_limb_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 178 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::detail::verify_limb_mask(bool,U,U,const std::integral_constant<int,unchecked> &)
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1700257"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 228 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type()
```

AST · строки 228–228

```
228 Инициализирует — : first(0)
228 Пустое тело функции.
```

<a id="sym-1700258"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 229 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(limb_type i)
```

AST · строки 229–229

```
229 Инициализирует — : first(i)
229 Пустое тело функции.
```

<a id="sym-1700259"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 230 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(signed_limb_type i)
```

AST · строки 230–230

```
230 Инициализирует — : first(static_cast<limb_type>(boost::multiprecision::detail::unsigned_abs(i)))
230 Пустое тело функции.
```

<a id="sym-1700260"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 232 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(double_limb_type i)
```

AST · строки 232–233

```
232 Инициализирует — : double_first(i)
233 Пустое тело функции.
```

<a id="sym-1700261"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 234 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(signed_double_limb_type i)
```

AST · строки 234–234

```
234 Инициализирует — : double_first(static_cast<double_limb_type>(boost::multiprecision::detail::unsigned_abs(i)))
234 Пустое тело функции.
```

<a id="sym-1700262"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 237 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(limb_type * limbs,std::size_t len)
```

AST · строки 237–238

```
237 Инициализирует — : ld{ len, limbs }
238 Пустое тело функции.
```

<a id="sym-1700263"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 240 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(limb_type * limbs,std::size_t len)
```

AST · строки 240–244

```
242 Записывает в ld.capacity значение len
243 Записывает в ld.data значение limbs
```

<a id="sym-1700264"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 256 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(limb_type i)
```

Границы Ctags · строки 256–261

```
261 Пустое тело функции.
```

<a id="sym-1700265"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 262 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(signed_limb_type i)
```

Границы Ctags · строки 262–267

```
267 Пустое тело функции.
```

<a id="sym-1700266"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 269 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(double_limb_type i)
```

Границы Ctags · строки 269–275

```
275 Пустое тело функции.
```

<a id="sym-1700267"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 276 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(signed_double_limb_type i)
```

Границы Ctags · строки 276–281

```
281 Пустое тело функции.
```

<a id="sym-1700268"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 293 · function

```
allocator_type & boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::allocator()
```

Границы Ctags · строки 293–293

```
293 Возвращает boost::multiprecision::detail::empty_value<allocator_type>::get()
```

<a id="sym-1700269"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 296 · function

```
boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage(const allocator_type & a,std::size_t len)
```

AST · строки 296–300

```
297 Инициализирует — : boost::multiprecision::detail::empty_value<allocator_type>(boost::multiprecision::detail::empty_init_t(), a), capacity(len), allocated(0), is_alias(false)
299 Записывает в data значение allocator().allocate(len)
```

<a id="sym-1700270"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 301 · function

```
boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage(const cpp_int_base & i,std::size_t len)
```

AST · строки 301–305

```
302 Инициализирует — : boost::multiprecision::detail::empty_value<allocator_type>(boost::multiprecision::detail::empty_init_t(), i.allocator()), capacity(len), allocated(0), is_alias(false)
304 Записывает в data значение allocator().allocate(len)
```

<a id="sym-1700271"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 306 · function

```
boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage(limb_type * limbs,std::size_t n)
```

AST · строки 306–306

```
306 Инициализирует — : data(limbs), capacity(n), allocated(0), is_alias(true)
306 Пустое тело функции.
```

<a id="sym-1700272"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::~scoped_shared_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 307 · function

```
boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::~scoped_shared_storage()
```

AST · строки 307–311

```
309 Если (!is_alias)
310   Вызывает allocator().deallocate(data, capacity)
```

<a id="sym-1700273"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 312 · function

```
limb_type * boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::allocate(std::size_t n)
```

AST · строки 312–318

```
314 Объявляет — limb_type* result = data + allocated;
315 Обновляет allocated операцией += с n
316 Вызывает BOOST_MP_ASSERT(allocated <= capacity)
317 Возвращает result
```

<a id="sym-1700274"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 319 · function

```
void boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::deallocate(std::size_t n)
```

AST · строки 319–323

```
321 Вызывает BOOST_MP_ASSERT(n <= allocated)
322 Обновляет allocated операцией -= с n
```

<a id="sym-1700275"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 325 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(limb_type * data,std::size_t offset,std::size_t len)
```

AST · строки 325–330

```
326 Инициализирует — : m_data(data + offset, len), m_limbs(len), m_sign(false), m_internal(false), m_alias(true)
330 Пустое тело функции.
```

<a id="sym-1700276"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 334 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(const limb_type * data,std::size_t offset,std::size_t len)
```

AST · строки 334–339

```
335 Инициализирует — : m_data(const_cast<limb_type*>(data) + offset, len), m_limbs(len), m_sign(false), m_internal(false), m_alias(true)
339 Пустое тело функции.
```

<a id="sym-1700277"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 340 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(scoped_shared_storage & data,std::size_t len)
```

AST · строки 340–345

```
341 Инициализирует — : m_data(data.allocate(len), len), m_limbs(len), m_sign(false), m_internal(false), m_alias(true)
345 Пустое тело функции.
```

<a id="sym-1700278"></a>

## boost::multiprecision::backends::cpp_int_base::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 349 · function

```
BOOST_MP_FORCEINLINE allocator_type & boost::multiprecision::backends::cpp_int_base::allocator()
```

Возвращает результат base_type::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 349–349

```
349 Возвращает base_type::get()
```

<a id="sym-1700279"></a>

## boost::multiprecision::backends::cpp_int_base::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 350 · function

```
BOOST_MP_FORCEINLINE const allocator_type & boost::multiprecision::backends::cpp_int_base::allocator() const
```

Возвращает результат base_type::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 350–350

```
350 Возвращает base_type::get()
```

<a id="sym-1700280"></a>

## boost::multiprecision::backends::cpp_int_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 351 · function

```
BOOST_MP_FORCEINLINE std::size_t boost::multiprecision::backends::cpp_int_base::size() const
```

Границы Ctags · строки 351–351

```
351 Возвращает m_limbs
```

<a id="sym-1700281"></a>

## boost::multiprecision::backends::cpp_int_base::limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 352 · function

```
BOOST_MP_FORCEINLINE limb_pointer boost::multiprecision::backends::cpp_int_base::limbs()
```

Выбирает возвращаемое выражение по условию m_internal. При истинном условии вычисляется m_data.la, при ложном — m_data.ld.data.

AST · строки 352–352

```
352 Возвращает m_internal ? m_data.la : m_data.ld.data
```

<a id="sym-1700282"></a>

## boost::multiprecision::backends::cpp_int_base::limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 353 · function

```
BOOST_MP_FORCEINLINE const_limb_pointer boost::multiprecision::backends::cpp_int_base::limbs() const
```

Выбирает возвращаемое выражение по условию m_internal. При истинном условии вычисляется m_data.la, при ложном — m_data.ld.data.

AST · строки 353–353

```
353 Возвращает m_internal ? m_data.la : m_data.ld.data
```

<a id="sym-1700283"></a>

## boost::multiprecision::backends::cpp_int_base::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 354 · function

```
BOOST_MP_FORCEINLINE std::size_t boost::multiprecision::backends::cpp_int_base::capacity() const
```

Выбирает возвращаемое выражение по условию m_internal. При истинном условии вычисляется internal_limb_count, при ложном — m_data.ld.capacity.

Границы Ctags · строки 354–354

```
354 Возвращает m_internal ? internal_limb_count : m_data.ld.capacity
```

<a id="sym-1700284"></a>

## boost::multiprecision::backends::cpp_int_base::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 355 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::backends::cpp_int_base::sign() const
```

AST · строки 355–355

```
355 Возвращает m_sign
```

<a id="sym-1700285"></a>

## boost::multiprecision::backends::cpp_int_base::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 356 · function

```
void boost::multiprecision::backends::cpp_int_base::sign(bool b)
```

AST · строки 356–365

```
358 Записывает в m_sign значение b
360 Если (m_sign && (m_limbs == 1))
362   Если (limbs()[0] == 0)
363     Записывает в m_sign значение false
```

<a id="sym-1700286"></a>

## boost::multiprecision::backends::cpp_int_base::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 366 · function

```
void boost::multiprecision::backends::cpp_int_base::resize(std::size_t new_size,std::size_t min_size)
```

AST · строки 366–395

```
368 Объявляет — constexpr std::size_t max_limbs = MaxBits / (CHAR_BIT * sizeof(limb_type)) + ((MaxBits % (CHAR_BIT * sizeof(limb_type))) ? 1 : 0);
370 Если (new_size > max_limbs)
371   Записывает в new_size значение max_limbs
372 Вызывает detail::verify_new_size(new_size, min_size, checked_type())
374 Объявляет — std::size_t cap = capacity();
375 Если (new_size > cap)
378   Вызывает BOOST_MP_ASSERT(!m_alias)
380   Записывает в cap значение (std::min)((std::max)(cap * 4, new_size), max_limbs)
381   Объявляет — limb_pointer pl = allocator().allocate(cap);
382   Вызывает std::memcpy(pl, limbs(), size() * sizeof(limbs()[0]))
383   Если (!m_internal && !m_alias)
384     Вызывает allocator().deallocate(limbs(), capacity())
385   Иначе
386     Записывает в m_internal значение false
387   Записывает в m_limbs значение new_size
388   Записывает в m_data.ld.capacity значение cap
389   Записывает в m_data.ld.data значение pl
391 Иначе
393   Записывает в m_limbs значение new_size
```

<a id="sym-1700287"></a>

## boost::multiprecision::backends::cpp_int_base::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 396 · function

```
BOOST_MP_FORCEINLINE void boost::multiprecision::backends::cpp_int_base::normalize()
```

AST · строки 396–401

```
398 Объявляет — limb_pointer p = limbs();
399 Цикл с условием — while ((m_limbs - 1) && !p[m_limbs - 1])
400   Операция — --m_limbs
```

<a id="sym-1700288"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 402 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base()
```

Границы Ctags · строки 402–402

```
402 Пустое тело функции.
```

<a id="sym-1700289"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 403 · function

```
BOOST_MP_FORCEINLINE boost::multiprecision::backends::cpp_int_base::cpp_int_base(const cpp_int_base & o)
```

Границы Ctags · строки 403–414

```
405 Если (m_alias)
407   Записывает в m_data.ld значение o.m_data.ld
409 Иначе
411   Вызывает resize(o.size(), o.size())
412   Вызывает std::memcpy(limbs(), o.limbs(), o.size() * sizeof(limbs()[0]))
```

<a id="sym-1700290"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 416 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(cpp_int_base && o)
```

AST · строки 416–429

```
417 Инициализирует — : base_type(static_cast<base_type&&>(o)), m_limbs(o.m_limbs), m_sign(o.m_sign), m_internal(o.m_internal), m_alias(o.m_alias)
419 Если (m_internal)
421   Вызывает std::memcpy(limbs(), o.limbs(), o.size() * sizeof(limbs()[0]))
423 Иначе
425   Записывает в m_data.ld значение o.m_data.ld
426   Записывает в o.m_limbs значение 0
427   Записывает в o.m_internal значение true
```

<a id="sym-1700291"></a>

## boost::multiprecision::backends::cpp_int_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 430 · function

```
cpp_int_base & boost::multiprecision::backends::cpp_int_base::operator =(cpp_int_base && o)
```

Границы Ctags · строки 430–450

```
432 Если (!m_internal && !m_alias)
433   Вызывает allocator().deallocate(m_data.ld.data, m_data.ld.capacity)
434 Записывает в *static_cast<base_type*>(this) значение static_cast<base_type&&>(o)
435 Записывает в m_limbs значение o.m_limbs
436 Записывает в m_sign значение o.m_sign
437 Записывает в m_internal значение o.m_internal
438 Записывает в m_alias значение o.m_alias
439 Если (m_internal)
441   Вызывает std::memcpy(limbs(), o.limbs(), o.size() * sizeof(limbs()[0]))
443 Иначе
445   Записывает в m_data.ld значение o.m_data.ld
446   Записывает в o.m_limbs значение 0
447   Записывает в o.m_internal значение true
449 Возвращает *this
```

<a id="sym-1700292"></a>

## boost::multiprecision::backends::cpp_int_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 452 · function

```
cpp_int_base & boost::multiprecision::backends::cpp_int_base::operator =(cpp_int_base<MinBits2,MaxBits2,signed_magnitude,Checked2,Allocator> && o)
```

Границы Ctags · строки 452–473

```
454 Если (o.m_internal)
456   Записывает в m_sign значение o.m_sign
457   Вызывает this->resize(o.size(), o.size())
458   Вызывает std::memcpy(this->limbs(), o.limbs(), o.size() * sizeof(*(o.limbs())))
459   Возвращает *this
461 Если (!m_internal && !m_alias)
462   Вызывает allocator().deallocate(m_data.ld.data, m_data.ld.capacity)
463 Записывает в *static_cast<base_type*>(this) значение static_cast<typename cpp_int_base<MinBits2, MaxBits2, signed_magnitude, Checked2, Allocator>::base_type&&>(o)
464 Записывает в m_limbs значение o.m_limbs
465 Записывает в m_sign значение o.m_sign
466 Записывает в m_internal значение o.m_internal
467 Записывает в m_alias значение o.m_alias
468 Записывает в m_data.ld.capacity значение o.m_data.ld.capacity
469 Записывает в m_data.ld.data значение o.limbs()
470 Записывает в o.m_limbs значение 0
471 Записывает в o.m_internal значение true
472 Возвращает *this
```

<a id="sym-1700293"></a>

## boost::multiprecision::backends::cpp_int_base::~cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 474 · function

```
BOOST_MP_FORCEINLINE boost::multiprecision::backends::cpp_int_base::~cpp_int_base()
```

AST · строки 474–478

```
476 Если (!m_internal && !m_alias)
477   Вызывает allocator().deallocate(limbs(), capacity())
```

<a id="sym-1700294"></a>

## boost::multiprecision::backends::cpp_int_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 479 · function

```
void boost::multiprecision::backends::cpp_int_base::assign(const cpp_int_base & o)
```

AST · строки 479–489

```
481 Если (this != &o)
483   Записывает в static_cast<base_type&>(*this) значение static_cast<const base_type&>(o)
484   Записывает в m_limbs значение 0
485   Вызывает resize(o.size(), o.size())
486   Вызывает std::memcpy(limbs(), o.limbs(), o.size() * sizeof(limbs()[0]))
487   Записывает в m_sign значение o.m_sign
```

<a id="sym-1700295"></a>

## boost::multiprecision::backends::cpp_int_base::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 490 · function

```
BOOST_MP_FORCEINLINE void boost::multiprecision::backends::cpp_int_base::negate()
```

AST · строки 490–499

```
492 Записывает в m_sign значение !m_sign
494 Если (m_sign && (m_limbs == 1))
496   Если (limbs()[0] == 0)
497     Записывает в m_sign значение false
```

<a id="sym-1700296"></a>

## boost::multiprecision::backends::cpp_int_base::isneg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 500 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::backends::cpp_int_base::isneg() const
```

AST · строки 500–503

```
502 Возвращает m_sign
```

<a id="sym-1700297"></a>

## boost::multiprecision::backends::cpp_int_base::do_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 504 · function

```
BOOST_MP_FORCEINLINE void boost::multiprecision::backends::cpp_int_base::do_swap(cpp_int_base & o)
```

AST · строки 504–511

```
506 Вызывает std::swap(m_data, o.m_data)
507 Вызывает std::swap(m_sign, o.m_sign)
508 Вызывает std::swap(m_internal, o.m_internal)
509 Вызывает std::swap(m_limbs, o.m_limbs)
510 Вызывает std::swap(m_alias, o.m_alias)
```

<a id="sym-1700298"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 515 · function

```
void boost::multiprecision::backends::cpp_int_base::check_in_range(const A &)
```

AST · строки 515–515

```
515 Пустое тело функции.
```

<a id="sym-1700299"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 549 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage(const cpp_int_base &,std::size_t)
```

AST · строки 549–549

```
549 Пустое тело функции.
```

<a id="sym-1700300"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 550 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::deallocate(std::size_t)
```

AST · строки 550–550

```
550 Пустое тело функции.
```

<a id="sym-1700301"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 573 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type()
```

AST · строки 573–575

```
574 Инициализирует — : m_data{0}
575 Пустое тело функции.
```

<a id="sym-1700302"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 576 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(limb_type i)
```

AST · строки 576–578

```
577 Инициализирует — : m_data{i}
578 Пустое тело функции.
```

<a id="sym-1700303"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 580 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(limb_type i,limb_type j)
```

AST · строки 580–581

```
580 Инициализирует — : m_data{i, j}
581 Пустое тело функции.
```

<a id="sym-1700304"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 583 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(double_limb_type i)
```

AST · строки 583–592

```
583 Инициализирует — : m_double_first_limb(i)
585 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
586   Если (BOOST_MP_IS_CONST_EVALUATED(m_double_first_limb))
588     Объявляет — data_type t(static_cast<limb_type>(i & max_limb_value), static_cast<limb_type>(i >> limb_bits));
589     Записывает в *this значение t
```

<a id="sym-1700305"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 594 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(literals::detail::value_pack<VALUES...>)
```

AST · строки 594–595

```
594 Инициализирует — : m_data{VALUES...}
595 Пустое тело функции.
```

<a id="sym-1700306"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 604 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(limb_type i)
```

Границы Ctags · строки 604–607

```
607 Пустое тело функции.
```

<a id="sym-1700307"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 608 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(signed_limb_type i)
```

Границы Ctags · строки 608–611

```
611 Пустое тело функции.
```

<a id="sym-1700308"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 613 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(double_limb_type i)
```

Границы Ctags · строки 613–617

```
617 Пустое тело функции.
```

<a id="sym-1700309"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 618 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(signed_double_limb_type i)
```

Границы Ctags · строки 618–621

```
621 Пустое тело функции.
```

<a id="sym-1700310"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 624 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(literals::detail::value_pack<VALUES...> i)
```

AST · строки 624–626

```
625 Инициализирует — : m_wrapper(i), m_limbs(sizeof...(VALUES)), m_sign(false)
626 Пустое тело функции.
```

<a id="sym-1700311"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 627 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(literals::detail::value_pack<> i)
```

AST · строки 627–628

```
628 Инициализирует — : m_wrapper(i), m_limbs(1), m_sign(false)
628 Пустое тело функции.
```

<a id="sym-1700312"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 629 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(const cpp_int_base & a,const literals::detail::negate_tag &)
```

AST · строки 629–630

```
630 Инициализирует — : m_wrapper(a.m_wrapper), m_limbs(a.m_limbs), m_sign((a.m_limbs == 1) && (*a.limbs() == 0) ? false : !a.m_sign)
630 Пустое тело функции.
```

<a id="sym-1700313"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 631 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(scoped_shared_storage &,std::size_t)
```

AST · строки 631–632

```
631 Инициализирует — : m_wrapper(), m_limbs(0), m_sign(false)
632 Пустое тело функции.
```

<a id="sym-1700314"></a>

## boost::multiprecision::backends::cpp_int_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 636 · prototype

```
BOOST_MP_CXX14_CONSTEXPR cpp_int_base & boost::multiprecision::backends::cpp_int_base::operator =(const cpp_int_base &)
```

Явное объявление · строки 636–636

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1700315"></a>

## boost::multiprecision::backends::cpp_int_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 640 · function

```
BOOST_MP_FORCEINLINE std::size_t boost::multiprecision::backends::cpp_int_base::size() const
```

Границы Ctags · строки 640–640

```
640 Возвращает m_limbs
```

<a id="sym-1700316"></a>

## boost::multiprecision::backends::cpp_int_base::limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 641 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR limb_pointer boost::multiprecision::backends::cpp_int_base::limbs()
```

AST · строки 641–641

```
641 Возвращает m_wrapper.m_data
```

<a id="sym-1700317"></a>

## boost::multiprecision::backends::cpp_int_base::limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 642 · function

```
BOOST_MP_FORCEINLINE const_limb_pointer boost::multiprecision::backends::cpp_int_base::limbs() const
```

AST · строки 642–642

```
642 Возвращает m_wrapper.m_data
```

<a id="sym-1700318"></a>

## boost::multiprecision::backends::cpp_int_base::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 643 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::backends::cpp_int_base::sign() const
```

AST · строки 643–643

```
643 Возвращает m_sign
```

<a id="sym-1700319"></a>

## boost::multiprecision::backends::cpp_int_base::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 644 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::sign(bool b)
```

AST · строки 644–653

```
646 Записывает в m_sign значение b
648 Если (m_sign && (m_limbs == 1))
650   Если (limbs()[0] == 0)
651     Записывает в m_sign значение false
```

<a id="sym-1700320"></a>

## boost::multiprecision::backends::cpp_int_base::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 654 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::resize(std::size_t new_size,std::size_t min_size)
```

AST · строки 654–658

```
656 Записывает в m_limbs значение static_cast<std::uint16_t>((std::min)(new_size, internal_limb_count))
657 Вызывает detail::verify_new_size(m_limbs, min_size, checked_type())
```

<a id="sym-1700321"></a>

## boost::multiprecision::backends::cpp_int_base::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 659 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::normalize()
```

AST · строки 659–668

```
661 Объявляет — limb_pointer p = limbs();
662 Вызывает detail::verify_limb_mask(m_limbs == internal_limb_count, p[m_limbs - 1], upper_limb_mask, checked_type())
663 Обновляет p[internal_limb_count - 1] операцией &= с upper_limb_mask
664 Цикл с условием — while ((m_limbs - 1) && !p[m_limbs - 1])
665   Операция — --m_limbs
666 Если ((m_limbs == 1) && (!*p))
667   Записывает в m_sign значение false
```

<a id="sym-1700322"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 670 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base()
```

Границы Ctags · строки 670–670

```
670 Пустое тело функции.
```

<a id="sym-1700323"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 672 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(const cpp_int_base & o)
```

Границы Ctags · строки 672–675

```
675 Пустое тело функции.
```

<a id="sym-1700324"></a>

## boost::multiprecision::backends::cpp_int_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 679 · function

```
void BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::assign(const cpp_int_base & o)
```

AST с фрагментами · строки 679–695

```
681 Если (this != &o)
683   Записывает в m_limbs значение o.m_limbs
684   Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
685     Если (BOOST_MP_IS_CONST_EVALUATED(m_limbs))
687       Цикл — for (std::size_t i = 0; i < m_limbs; ++i)
688         Записывает в limbs()[i] значение o.limbs()[i]
690     Фрагмент с неоднозначным синтаксисом — else
692   Вызывает std::memcpy(limbs(), o.limbs(), o.size() * sizeof(o.limbs()[0]))
693   Записывает в m_sign значение o.m_sign
```

<a id="sym-1700325"></a>

## boost::multiprecision::backends::cpp_int_base::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 696 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::negate()
```

AST · строки 696–705

```
698 Записывает в m_sign значение !m_sign
700 Если (m_sign && (m_limbs == 1))
702   Если (limbs()[0] == 0)
703     Записывает в m_sign значение false
```

<a id="sym-1700326"></a>

## boost::multiprecision::backends::cpp_int_base::isneg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 706 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::backends::cpp_int_base::isneg() const
```

AST · строки 706–709

```
708 Возвращает m_sign
```

<a id="sym-1700327"></a>

## boost::multiprecision::backends::cpp_int_base::do_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 710 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::do_swap(cpp_int_base & o)
```

AST · строки 710–716

```
712 Цикл — for (std::size_t i = 0; i < (std::max)(size(), o.size()); ++i)
713   Вызывает std_constexpr::swap(m_wrapper.m_data[i], o.m_wrapper.m_data[i])
714 Вызывает std_constexpr::swap(m_sign, o.m_sign)
715 Вызывает std_constexpr::swap(m_limbs, o.m_limbs)
```

<a id="sym-1700328"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 720 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::check_in_range(const A &)
```

AST · строки 720–720

```
720 Пустое тело функции.
```

<a id="sym-1700329"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 743 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage(const cpp_int_base &,std::size_t)
```

AST · строки 743–743

```
743 Пустое тело функции.
```

<a id="sym-1700330"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 744 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::deallocate(std::size_t)
```

AST · строки 744–744

```
744 Пустое тело функции.
```

<a id="sym-1700331"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 766 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type()
```

AST · строки 766–768

```
767 Инициализирует — : m_data{0}
768 Пустое тело функции.
```

<a id="sym-1700332"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 769 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(limb_type i)
```

AST · строки 769–771

```
770 Инициализирует — : m_data{i}
771 Пустое тело функции.
```

<a id="sym-1700333"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 773 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(limb_type i,limb_type j)
```

AST · строки 773–774

```
773 Инициализирует — : m_data{i, j}
774 Пустое тело функции.
```

<a id="sym-1700334"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 776 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(double_limb_type i)
```

AST · строки 776–785

```
776 Инициализирует — : m_double_first_limb(i)
778 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
779   Если (BOOST_MP_IS_CONST_EVALUATED(m_double_first_limb))
781     Объявляет — data_type t(static_cast<limb_type>(i & max_limb_value), static_cast<limb_type>(i >> limb_bits));
782     Записывает в *this значение t
```

<a id="sym-1700335"></a>

## boost::multiprecision::backends::cpp_int_base::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 787 · function

```
boost::multiprecision::backends::cpp_int_base::data_type::data_type(literals::detail::value_pack<VALUES...>)
```

AST · строки 787–788

```
787 Инициализирует — : m_data{VALUES...}
788 Пустое тело функции.
```

<a id="sym-1700336"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 796 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(limb_type i)
```

Границы Ctags · строки 796–798

```
798 Пустое тело функции.
```

<a id="sym-1700337"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 799 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::cpp_int_base(signed_limb_type i)
```

Границы Ctags · строки 799–805

```
803 Если (i < 0)
804   Вызывает negate()
```

<a id="sym-1700338"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 807 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(double_limb_type i)
```

Границы Ctags · строки 807–810

```
810 Пустое тело функции.
```

<a id="sym-1700339"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 811 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::cpp_int_base(signed_double_limb_type i)
```

Границы Ctags · строки 811–817

```
815 Если (i < 0)
816   Вызывает negate()
```

<a id="sym-1700340"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 820 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(literals::detail::value_pack<VALUES...> i)
```

AST · строки 820–822

```
821 Инициализирует — : m_wrapper(i), m_limbs(sizeof...(VALUES))
822 Пустое тело функции.
```

<a id="sym-1700341"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 823 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(literals::detail::value_pack<>)
```

AST · строки 823–824

```
824 Инициализирует — : m_wrapper(static_cast<limb_type>(0u)), m_limbs(1)
824 Пустое тело функции.
```

<a id="sym-1700342"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 825 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(scoped_shared_storage &,std::size_t)
```

AST · строки 825–826

```
825 Инициализирует — : m_wrapper(), m_limbs(1)
826 Пустое тело функции.
```

<a id="sym-1700343"></a>

## boost::multiprecision::backends::cpp_int_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 830 · function

```
BOOST_MP_FORCEINLINE std::size_t boost::multiprecision::backends::cpp_int_base::size() const
```

Границы Ctags · строки 830–830

```
830 Возвращает m_limbs
```

<a id="sym-1700344"></a>

## boost::multiprecision::backends::cpp_int_base::limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 831 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR limb_pointer boost::multiprecision::backends::cpp_int_base::limbs()
```

AST · строки 831–831

```
831 Возвращает m_wrapper.m_data
```

<a id="sym-1700345"></a>

## boost::multiprecision::backends::cpp_int_base::limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 832 · function

```
BOOST_MP_FORCEINLINE const_limb_pointer boost::multiprecision::backends::cpp_int_base::limbs() const
```

AST · строки 832–832

```
832 Возвращает m_wrapper.m_data
```

<a id="sym-1700346"></a>

## boost::multiprecision::backends::cpp_int_base::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 833 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::backends::cpp_int_base::sign() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 833–833

```
833 Возвращает false
```

<a id="sym-1700347"></a>

## boost::multiprecision::backends::cpp_int_base::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 834 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::sign(bool b)
```

AST · строки 834–838

```
836 Если (b)
837   Вызывает negate()
```

<a id="sym-1700348"></a>

## boost::multiprecision::backends::cpp_int_base::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 839 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::resize(std::size_t new_size,std::size_t min_size)
```

AST · строки 839–843

```
841 Записывает в m_limbs значение (std::min)(new_size, internal_limb_count)
842 Вызывает detail::verify_new_size(m_limbs, min_size, checked_type())
```

<a id="sym-1700349"></a>

## boost::multiprecision::backends::cpp_int_base::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 844 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::normalize()
```

AST · строки 844–858

```
846 Объявляет — limb_pointer p = limbs();
848 Объявляет — limb_type c = p[internal_limb_count - 1];
849 Объявляет — bool full_limbs = m_limbs == internal_limb_count;
851 Обновляет p[internal_limb_count - 1] операцией &= с upper_limb_mask
852 Цикл с условием — while ((m_limbs - 1) && !p[m_limbs - 1])
853   Операция — --m_limbs
857 Вызывает detail::verify_limb_mask(full_limbs, c, upper_limb_mask, checked_type())
```

<a id="sym-1700350"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 860 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base()
```

Границы Ctags · строки 860–862

```
862 Пустое тело функции.
```

<a id="sym-1700351"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 863 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(const cpp_int_base & o)
```

Границы Ctags · строки 863–865

```
865 Пустое тело функции.
```

<a id="sym-1700352"></a>

## boost::multiprecision::backends::cpp_int_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 871 · prototype

```
BOOST_MP_CXX14_CONSTEXPR cpp_int_base & boost::multiprecision::backends::cpp_int_base::operator =(const cpp_int_base &)
```

Явное объявление · строки 871–871

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1700353"></a>

## boost::multiprecision::backends::cpp_int_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 873 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::assign(const cpp_int_base & o)
```

AST с фрагментами · строки 873–888

```
875 Если (this != &o)
877   Записывает в m_limbs значение o.m_limbs
878   Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
879     Если (BOOST_MP_IS_CONST_EVALUATED(m_limbs))
881       Цикл — for (std::size_t i = 0; i < m_limbs; ++i)
882         Записывает в limbs()[i] значение o.limbs()[i]
884     Фрагмент с неоднозначным синтаксисом — else
886   Вызывает std::memcpy(limbs(), o.limbs(), o.size() * sizeof(limbs()[0]))
```

<a id="sym-1700354"></a>

## boost::multiprecision::backends::cpp_int_base::check_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 891 · function

```
void boost::multiprecision::backends::cpp_int_base::check_negate(const std::integral_constant<int,checked> &)
```

AST · строки 891–894

```
893 Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Attempt to negate an unsigned number."))
```

<a id="sym-1700355"></a>

## boost::multiprecision::backends::cpp_int_base::check_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 895 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::check_negate(const std::integral_constant<int,unchecked> &)
```

AST · строки 895–895

```
895 Пустое тело функции.
```

<a id="sym-1700356"></a>

## boost::multiprecision::backends::cpp_int_base::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 898 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::negate()
```

AST · строки 898–913

```
902 Если ((m_limbs == 1) && (m_wrapper.m_data[0] == 0))
903   Завершает вызов без значения
904 Вызывает check_negate(checked_type())
905 Объявляет — std::size_t i = m_limbs;
906 Цикл — for (; i < internal_limb_count; ++i)
907   Записывает в m_wrapper.m_data[i] значение 0
908 Записывает в m_limbs значение internal_limb_count
909 Цикл — for (i = 0; i < internal_limb_count; ++i)
910   Записывает в m_wrapper.m_data[i] значение ~m_wrapper.m_data[i]
911 Вызывает normalize()
912 Вызывает eval_increment(static_cast<cpp_int_backend<MinBits, MinBits, unsigned_magnitude, Checked, void>&>(*this))
```

<a id="sym-1700357"></a>

## boost::multiprecision::backends::cpp_int_base::isneg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 914 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::backends::cpp_int_base::isneg() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 914–917

```
916 Возвращает false
```

<a id="sym-1700358"></a>

## boost::multiprecision::backends::cpp_int_base::do_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 918 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::do_swap(cpp_int_base & o)
```

AST · строки 918–923

```
920 Цикл — for (std::size_t i = 0; i < (std::max)(size(), o.size()); ++i)
921   Вызывает std_constexpr::swap(m_wrapper.m_data[i], o.m_wrapper.m_data[i])
922 Вызывает std_constexpr::swap(m_limbs, o.m_limbs)
```

<a id="sym-1700359"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 927 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::check_in_range(const A &)
```

AST · строки 927–927

```
927 Пустое тело функции.
```

<a id="sym-1700360"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 970 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage(const cpp_int_base &,std::size_t)
```

AST · строки 970–970

```
970 Пустое тело функции.
```

<a id="sym-1700361"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 971 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::deallocate(std::size_t)
```

AST · строки 971–971

```
971 Пустое тело функции.
```

<a id="sym-1700362"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 990 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(!boost::multiprecision::detail::is_integral<T>::value||(std::numeric_limits<T>::is_specialized && (std::numeric_limits<T>::digits<=static_cast<int> (MinBits))))>::type boost::multiprecision::backends::cpp_int_base::check_in_range(T val,const std::integral_constant<int,checked> &)
```

AST · строки 990–996

```
992 Операция — using common_type = typename std::common_type<typename boost::multiprecision::detail::make_unsigned<T>::type, local_limb_type>::type;
994 Если (static_cast<common_type>(boost::multiprecision::detail::unsigned_abs(val)) > static_cast<common_type>(limb_mask))
995   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("The argument to a cpp_int constructor exceeded the largest value it can represent."))
```

<a id="sym-1700363"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 999 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(boost::multiprecision::detail::is_integral<T>::value||(std::numeric_limits<T>::is_specialized && (std::numeric_limits<T>::digits<=static_cast<int> (MinBits))))>::type boost::multiprecision::backends::cpp_int_base::check_in_range(T val,const std::integral_constant<int,checked> &)
```

AST · строки 999–1006

```
1001 Объявляет — using std::abs;
1002 Операция — using common_type = typename std::common_type<T, local_limb_type>::type;
1004 Если (static_cast<common_type>(abs(val)) > static_cast<common_type>(limb_mask))
1005   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("The argument to a cpp_int constructor exceeded the largest value it can represent."))
```

<a id="sym-1700364"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1008 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::check_in_range(T,const std::integral_constant<int,C> &)
```

AST · строки 1008–1008

```
1008 Пустое тело функции.
```

<a id="sym-1700365"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1011 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::check_in_range(T val)
```

AST · строки 1011–1014

```
1013 Вызывает check_in_range(val, checked_type())
```

<a id="sym-1700366"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1021 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(SI i,typename std::enable_if<boost::multiprecision::detail::is_signed<SI>::value && boost::multiprecision::detail::is_integral<SI>::value && (Checked==unchecked)>::type const * =nullptr)
```

Границы Ctags · строки 1021–1022

```
1022 Пустое тело функции.
```

<a id="sym-1700367"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1024 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::cpp_int_base(SI i,typename std::enable_if<boost::multiprecision::detail::is_signed<SI>::value && boost::multiprecision::detail::is_integral<SI>::value && (Checked==checked)>::type const * =nullptr)
```

Передаёт управление check_in_range с аргументами i. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1024–1028

```
1027 Вызывает check_in_range(i)
```

<a id="sym-1700368"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1030 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(UI i,typename std::enable_if<boost::multiprecision::detail::is_unsigned<UI>::value && (Checked==unchecked)>::type const * =nullptr)
```

Границы Ctags · строки 1030–1032

```
1032 Пустое тело функции.
```

<a id="sym-1700369"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1034 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::cpp_int_base(UI i,typename std::enable_if<boost::multiprecision::detail::is_unsigned<UI>::value && (Checked==checked)>::type const * =nullptr)
```

Передаёт управление check_in_range с аргументами i. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1034–1035

```
1035 Вызывает check_in_range(i)
```

<a id="sym-1700370"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1038 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(F i,typename std::enable_if<std::is_floating_point<F>::value && (Checked==unchecked)>::type const * =nullptr)
```

Границы Ctags · строки 1038–1040

```
1040 Пустое тело функции.
```

<a id="sym-1700371"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1042 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::cpp_int_base(F i,typename std::enable_if<std::is_floating_point<F>::value && (Checked==checked)>::type const * =nullptr)
```

Передаёт управление check_in_range с аргументами i. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1042–1043

```
1043 Вызывает check_in_range(i)
```

<a id="sym-1700372"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1053 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(F i,typename std::enable_if<std::is_floating_point<F>::value && (Checked==unchecked)>::type const * =nullptr)
```

Границы Ctags · строки 1053–1055

```
1055 Пустое тело функции.
```

<a id="sym-1700373"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1057 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::cpp_int_base(F i,typename std::enable_if<std::is_floating_point<F>::value && (Checked==checked)>::type const * =nullptr)
```

Передаёт управление check_in_range с аргументами i. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1057–1058

```
1058 Вызывает check_in_range(i)
```

<a id="sym-1700374"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1061 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(literals::detail::value_pack<>)
```

AST · строки 1061–1064

```
1062 Инициализирует — : m_data(static_cast<local_limb_type>(0u)), m_sign(false)
1064 Пустое тело функции.
```

<a id="sym-1700375"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1066 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(literals::detail::value_pack<a>)
```

AST · строки 1066–1068

```
1067 Инициализирует — : m_data(static_cast<local_limb_type>(a)), m_sign(false)
1068 Пустое тело функции.
```

<a id="sym-1700376"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1070 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(literals::detail::value_pack<a,b>)
```

AST · строки 1070–1072

```
1071 Инициализирует — : m_data(static_cast<local_limb_type>(a) | (static_cast<local_limb_type>(b) << bits_per_limb)), m_sign(false)
1072 Пустое тело функции.
```

<a id="sym-1700377"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1073 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(const cpp_int_base & a,const literals::detail::negate_tag &)
```

AST · строки 1073–1075

```
1074 Инициализирует — : m_data(a.m_data), m_sign(a.m_data ? !a.m_sign : false)
1075 Пустое тело функции.
```

<a id="sym-1700378"></a>

## boost::multiprecision::backends::cpp_int_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1079 · prototype

```
BOOST_MP_CXX14_CONSTEXPR cpp_int_base & boost::multiprecision::backends::cpp_int_base::operator =(const cpp_int_base &)
```

Явное объявление · строки 1079–1079

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1700379"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1081 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(scoped_shared_storage &,std::size_t)
```

AST · строки 1081–1082

```
1081 Инициализирует — : m_data(0), m_sign(false)
1082 Пустое тело функции.
```

<a id="sym-1700380"></a>

## boost::multiprecision::backends::cpp_int_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1086 · function

```
BOOST_MP_FORCEINLINE std::size_t boost::multiprecision::backends::cpp_int_base::size() const
```

Границы Ctags · строки 1086–1086

```
1086 Возвращает 1
```

<a id="sym-1700381"></a>

## boost::multiprecision::backends::cpp_int_base::limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1087 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR limb_pointer boost::multiprecision::backends::cpp_int_base::limbs()
```

Применяет унарный оператор & к m_data и возвращает результат.

AST · строки 1087–1087

```
1087 Возвращает &m_data
```

<a id="sym-1700382"></a>

## boost::multiprecision::backends::cpp_int_base::limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1088 · function

```
BOOST_MP_FORCEINLINE const_limb_pointer boost::multiprecision::backends::cpp_int_base::limbs() const
```

Применяет унарный оператор & к m_data и возвращает результат.

AST · строки 1088–1088

```
1088 Возвращает &m_data
```

<a id="sym-1700383"></a>

## boost::multiprecision::backends::cpp_int_base::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1089 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::backends::cpp_int_base::sign() const
```

AST · строки 1089–1089

```
1089 Возвращает m_sign
```

<a id="sym-1700384"></a>

## boost::multiprecision::backends::cpp_int_base::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1090 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::sign(bool b)
```

AST · строки 1090–1098

```
1092 Записывает в m_sign значение b
1094 Если (m_sign && !m_data)
1096   Записывает в m_sign значение false
```

<a id="sym-1700385"></a>

## boost::multiprecision::backends::cpp_int_base::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1099 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::resize(std::size_t,std::size_t min_size)
```

AST · строки 1099–1102

```
1101 Вызывает detail::verify_new_size(2, min_size, checked_type())
```

<a id="sym-1700386"></a>

## boost::multiprecision::backends::cpp_int_base::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1103 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::normalize()
```

AST · строки 1103–1109

```
1105 Если (!m_data)
1106   Записывает в m_sign значение false
1107 Вызывает detail::verify_limb_mask(true, m_data, limb_mask, checked_type())
1108 Обновляет m_data операцией &= с limb_mask
```

<a id="sym-1700387"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1111 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base()
```

Границы Ctags · строки 1111–1111

```
1111 Пустое тело функции.
```

<a id="sym-1700388"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1112 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(const cpp_int_base & o)
```

Границы Ctags · строки 1112–1114

```
1114 Пустое тело функции.
```

<a id="sym-1700389"></a>

## boost::multiprecision::backends::cpp_int_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1116 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::assign(const cpp_int_base & o)
```

AST · строки 1116–1120

```
1118 Записывает в m_data значение o.m_data
1119 Записывает в m_sign значение o.m_sign
```

<a id="sym-1700390"></a>

## boost::multiprecision::backends::cpp_int_base::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1121 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::negate()
```

AST · строки 1121–1129

```
1123 Записывает в m_sign значение !m_sign
1125 Если (m_data == 0)
1127   Записывает в m_sign значение false
```

<a id="sym-1700391"></a>

## boost::multiprecision::backends::cpp_int_base::isneg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1130 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::backends::cpp_int_base::isneg() const
```

AST · строки 1130–1133

```
1132 Возвращает m_sign
```

<a id="sym-1700392"></a>

## boost::multiprecision::backends::cpp_int_base::do_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1134 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::do_swap(cpp_int_base & o)
```

AST · строки 1134–1138

```
1136 Вызывает std_constexpr::swap(m_sign, o.m_sign)
1137 Вызывает std_constexpr::swap(m_data, o.m_data)
```

<a id="sym-1700393"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1152 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::scoped_shared_storage(const cpp_int_base &,std::size_t)
```

AST · строки 1152–1152

```
1152 Пустое тело функции.
```

<a id="sym-1700394"></a>

## boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1153 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::scoped_shared_storage::deallocate(std::size_t)
```

AST · строки 1153–1153

```
1153 Пустое тело функции.
```

<a id="sym-1700395"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1173 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(std::numeric_limits<T>::is_specialized && (std::numeric_limits<T>::digits<=static_cast<int> (MinBits)))>::type boost::multiprecision::backends::cpp_int_base::check_in_range(T val,const std::integral_constant<int,checked> &,const std::integral_constant<bool,false> &)
```

AST · строки 1173–1179

```
1175 Операция — using common_type = typename std::common_type<T, local_limb_type>::type;
1177 Если (static_cast<common_type>(val) > limb_mask)
1178   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("The argument to a cpp_int constructor exceeded the largest value it can represent."))
```

<a id="sym-1700396"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1181 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::check_in_range(T val,const std::integral_constant<int,checked> &,const std::integral_constant<bool,true> &)
```

AST · строки 1181–1189

```
1183 Операция — using common_type = typename std::common_type<T, local_limb_type>::type;
1185 Если (static_cast<common_type>(val) > static_cast<common_type>(limb_mask))
1186   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("The argument to a cpp_int constructor exceeded the largest value it can represent."))
1187 Если (val < 0)
1188   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("The argument to an unsigned cpp_int constructor was negative."))
```

<a id="sym-1700397"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1191 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::check_in_range(T,const std::integral_constant<int,C> &,const std::integral_constant<bool,B> &)
```

AST · строки 1191–1191

```
1191 Пустое тело функции.
```

<a id="sym-1700398"></a>

## boost::multiprecision::backends::cpp_int_base::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1194 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::check_in_range(T val)
```

AST · строки 1194–1197

```
1196 Вызывает check_in_range(val, checked_type(), boost::multiprecision::detail::is_signed<T>())
```

<a id="sym-1700399"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1205 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(SI i,typename std::enable_if<boost::multiprecision::detail::is_signed<SI>::value && boost::multiprecision::detail::is_integral<SI>::value && (Checked==unchecked)>::type const * =nullptr)
```

Границы Ctags · строки 1205–1207

```
1207 Пустое тело функции.
```

<a id="sym-1700400"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1209 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::cpp_int_base(SI i,typename std::enable_if<boost::multiprecision::detail::is_signed<SI>::value && boost::multiprecision::detail::is_integral<SI>::value && (Checked==checked)>::type const * =nullptr)
```

Передаёт управление check_in_range с аргументами i. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1209–1210

```
1210 Вызывает check_in_range(i)
```

<a id="sym-1700401"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1212 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(UI i,typename std::enable_if<boost::multiprecision::detail::is_unsigned<UI>::value && (Checked==unchecked)>::type const * =nullptr)
```

Границы Ctags · строки 1212–1213

```
1213 Пустое тело функции.
```

<a id="sym-1700402"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1215 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::cpp_int_base(UI i,typename std::enable_if<boost::multiprecision::detail::is_unsigned<UI>::value && (Checked==checked)>::type const * =nullptr)
```

Передаёт управление check_in_range с аргументами i. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1215–1216

```
1216 Вызывает check_in_range(i)
```

<a id="sym-1700403"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1233 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_base::cpp_int_base(F i,typename std::enable_if<std::is_floating_point<F>::value>::type const * =nullptr)
```

Границы Ctags · строки 1233–1239

```
1236 Вызывает check_in_range(i)
1237 Если (i < 0)
1238   Вызывает negate()
```

<a id="sym-1700404"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1240 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(literals::detail::value_pack<>)
```

AST · строки 1240–1242

```
1241 Инициализирует — : m_data(static_cast<local_limb_type>(0u))
1242 Пустое тело функции.
```

<a id="sym-1700405"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1244 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(literals::detail::value_pack<a>)
```

AST · строки 1244–1245

```
1245 Инициализирует — : m_data(static_cast<local_limb_type>(a))
1245 Пустое тело функции.
```

<a id="sym-1700406"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1247 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(literals::detail::value_pack<a,b>)
```

AST · строки 1247–1248

```
1248 Инициализирует — : m_data(static_cast<local_limb_type>(a) | (static_cast<local_limb_type>(b) << bits_per_limb))
1248 Пустое тело функции.
```

<a id="sym-1700407"></a>

## boost::multiprecision::backends::cpp_int_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1252 · prototype

```
BOOST_MP_CXX14_CONSTEXPR cpp_int_base & boost::multiprecision::backends::cpp_int_base::operator =(const cpp_int_base &)
```

Явное объявление · строки 1252–1252

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1700408"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1254 · function

```
boost::multiprecision::backends::cpp_int_base::cpp_int_base(scoped_shared_storage &,std::size_t)
```

AST · строки 1254–1255

```
1254 Инициализирует — : m_data(0)
1255 Пустое тело функции.
```

<a id="sym-1700409"></a>

## boost::multiprecision::backends::cpp_int_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1259 · function

```
BOOST_MP_FORCEINLINE std::size_t boost::multiprecision::backends::cpp_int_base::size() const
```

Границы Ctags · строки 1259–1259

```
1259 Возвращает 1
```

<a id="sym-1700410"></a>

## boost::multiprecision::backends::cpp_int_base::limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1260 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR limb_pointer boost::multiprecision::backends::cpp_int_base::limbs()
```

Применяет унарный оператор & к m_data и возвращает результат.

AST · строки 1260–1260

```
1260 Возвращает &m_data
```

<a id="sym-1700411"></a>

## boost::multiprecision::backends::cpp_int_base::limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1261 · function

```
BOOST_MP_FORCEINLINE const_limb_pointer boost::multiprecision::backends::cpp_int_base::limbs() const
```

Применяет унарный оператор & к m_data и возвращает результат.

AST · строки 1261–1261

```
1261 Возвращает &m_data
```

<a id="sym-1700412"></a>

## boost::multiprecision::backends::cpp_int_base::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1262 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::backends::cpp_int_base::sign() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1262–1262

```
1262 Возвращает false
```

<a id="sym-1700413"></a>

## boost::multiprecision::backends::cpp_int_base::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1263 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::sign(bool b)
```

AST · строки 1263–1267

```
1265 Если (b)
1266   Вызывает negate()
```

<a id="sym-1700414"></a>

## boost::multiprecision::backends::cpp_int_base::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1268 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::resize(unsigned,std::size_t min_size)
```

AST · строки 1268–1271

```
1270 Вызывает detail::verify_new_size(2, min_size, checked_type())
```

<a id="sym-1700415"></a>

## boost::multiprecision::backends::cpp_int_base::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1272 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::normalize()
```

AST · строки 1272–1281

```
1274 Объявляет — local_limb_type c = m_data;
1275 Обновляет m_data операцией &= с limb_mask
1280 Вызывает detail::verify_limb_mask(true, c, limb_mask, checked_type())
```

<a id="sym-1700416"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1283 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base()
```

Границы Ctags · строки 1283–1283

```
1283 Пустое тело функции.
```

<a id="sym-1700417"></a>

## boost::multiprecision::backends::cpp_int_base::cpp_int_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1284 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_base::cpp_int_base(const cpp_int_base & o)
```

Границы Ctags · строки 1284–1285

```
1285 Пустое тело функции.
```

<a id="sym-1700418"></a>

## boost::multiprecision::backends::cpp_int_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1287 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::assign(const cpp_int_base & o)
```

Выполняет присваивание m_data из o.m_data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1287–1290

```
1289 Записывает в m_data значение o.m_data
```

<a id="sym-1700419"></a>

## boost::multiprecision::backends::cpp_int_base::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1291 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::negate()
```

Границы Ctags с фрагментами · строки 1291–1302

```
1296 Вызывает BOOST_IF_CONSTEXPR(Checked == checked)
1298 Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Attempt to negate an unsigned type."))
1300 Записывает в m_data значение ~m_data
1301 Операция — ++m_data
```

<a id="sym-1700420"></a>

## boost::multiprecision::backends::cpp_int_base::isneg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1303 · function

```
BOOST_MP_FORCEINLINE bool boost::multiprecision::backends::cpp_int_base::isneg() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1303–1306

```
1305 Возвращает false
```

<a id="sym-1700421"></a>

## boost::multiprecision::backends::cpp_int_base::do_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1307 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_base::do_swap(cpp_int_base & o)
```

Передаёт управление std_constexpr::swap с аргументами m_data, o.m_data. Сам вызов записан как отдельная инструкция.

AST · строки 1307–1310

```
1309 Вызывает std_constexpr::swap(m_data, o.m_data)
```

<a id="sym-1700422"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1367 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_backend::cpp_int_backend()
```

AST · строки 1367–1367

```
1367 Пустое тело функции.
```

<a id="sym-1700423"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1368 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(const cpp_int_backend & o)
```

Границы Ctags · строки 1368–1368

```
1368 Пустое тело функции.
```

<a id="sym-1700424"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1370 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(cpp_int_backend && o)
```

Границы Ctags · строки 1370–1372

```
1372 Пустое тело функции.
```

<a id="sym-1700425"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1374 · function

```
BOOST_MP_FORCEINLINE BOOST_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2> && o,typename std::enable_if<is_implicit_cpp_int_conversion<cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2>,self_type>::value>::type * =nullptr)
```

AST · строки 1374–1377

```
1376 Записывает в *this значение static_cast<cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2>&&>(o)
```

<a id="sym-1700426"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1382 · function

```
BOOST_MP_FORCEINLINE  boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(Arg i,typename std::enable_if<is_allowed_cpp_int_base_conversion<Arg,base_type>::value>::type const * =nullptr)
```

Границы Ctags · строки 1382–1383

```
1383 Пустое тело функции.
```

<a id="sym-1700427"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1388 · function

```
boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(limb_type * data,std::size_t offset,std::size_t len)
```

AST · строки 1388–1389

```
1389 Инициализирует — : base_type(data, offset, len)
1389 Пустое тело функции.
```

<a id="sym-1700428"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1390 · function

```
boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(const limb_type * data,std::size_t offset,std::size_t len)
```

AST · строки 1390–1391

```
1391 Инициализирует — : base_type(data, offset, len)
1391 Вызывает this->normalize()
```

<a id="sym-1700429"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1392 · function

```
boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(typename base_type::scoped_shared_storage & data,std::size_t len)
```

AST · строки 1392–1393

```
1393 Инициализирует — : base_type(data, len)
1393 Пустое тело функции.
```

<a id="sym-1700430"></a>

## boost::multiprecision::backends::cpp_int_backend::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1397 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_backend::do_assign(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & other,std::true_type const &,std::true_type const &)
```

AST · строки 1397–1404

```
1400 Вызывает this->check_in_range(*other.limbs())
1401 Записывает в *this->limbs() значение static_cast<typename self_type::local_limb_type>(*other.limbs())
1402 Вызывает this->sign(other.sign())
1403 Вызывает this->normalize()
```

<a id="sym-1700431"></a>

## boost::multiprecision::backends::cpp_int_backend::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1406 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_backend::do_assign(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & other,std::true_type const &,std::false_type const &)
```

AST с фрагментами · строки 1406–1424

```
1409 Объявляет — double_limb_type v = *other.limbs();
1410 Если (other.size() > 1)
1412   Обновляет v операцией |= с static_cast<double_limb_type>(other.limbs()[1]) << bits_per_limb
1413   Вызывает BOOST_IF_CONSTEXPR(Checked == checked)
1415   Если (other.size() > 2)
1417     Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Assignment of a cpp_int that is out of range for the target type."))
1421 Записывает в *this значение v
1422 Вызывает this->sign(other.sign())
1423 Вызывает this->normalize()
```

<a id="sym-1700432"></a>

## boost::multiprecision::backends::cpp_int_backend::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1426 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_backend::do_assign(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & other,std::false_type const &,std::true_type const &)
```

AST · строки 1426–1434

```
1429 Записывает в *this значение static_cast< typename boost::multiprecision::detail::canonical< typename cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2>::local_limb_type, cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator> >::type>(*other.limbs())
1433 Вызывает this->sign(other.sign())
```

<a id="sym-1700433"></a>

## boost::multiprecision::backends::cpp_int_backend::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1436 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_backend::do_assign(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & other,std::false_type const &,std::false_type const &)
```

AST с фрагментами · строки 1436–1462

```
1439 Вызывает this->resize(other.size(), other.size())
1441 Ветка препроцессора — #if !defined(BOOST_MP_HAS_IS_CONSTANT_EVALUATED) && !defined(BOOST_MP_HAS_BUILTIN_IS_CONSTANT_EVALUATED) && !defined(BOOST_NO_CXX14_CONSTEXPR)
1442   Объявляет — std::size_t count = (std::min)(other.size(), this->size());
1443   Цикл — for (std::size_t i = 0; i < count; ++i)
1444     Записывает в this->limbs()[i] значение other.limbs()[i]
1445   Ветка препроцессора — #else
1446     Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
1447       Если (BOOST_MP_IS_CONST_EVALUATED(other.size()))
1449         Объявляет — std::size_t count = (std::min)(other.size(), this->size());
1450         Цикл — for (std::size_t i = 0; i < count; ++i)
1451           Записывает в this->limbs()[i] значение other.limbs()[i]
1453       Фрагмент с неоднозначным синтаксисом — else
1456     Операция — static_assert(sizeof(other.limbs()[0]) == sizeof(this->limbs()[0]), "This method requires equal limb sizes");
1457     Вызывает std::memcpy(this->limbs(), other.limbs(), (std::min)(other.size() * sizeof(other.limbs()[0]), this->size() * sizeof(this->limbs()[0])))
1460 Вызывает this->sign(other.sign())
1461 Вызывает this->normalize()
```

<a id="sym-1700434"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1466 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & other,typename std::enable_if<is_implicit_cpp_int_conversion<cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2>,self_type>::value>::type * =nullptr)
```

AST · строки 1466–1475

```
1471 Вызывает do_assign( other, std::integral_constant<bool, is_trivial_cpp_int<self_type>::value>(), std::integral_constant<bool, is_trivial_cpp_int<cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2> >::value>())
```

<a id="sym-1700435"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1477 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & other,typename std::enable_if<!(is_implicit_cpp_int_conversion<cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2>,self_type>::value)>::type * =nullptr)
```

AST · строки 1477–1486

```
1480 Инициализирует — : base_type()
1482 Вызывает do_assign( other, std::integral_constant<bool, is_trivial_cpp_int<self_type>::value>(), std::integral_constant<bool, is_trivial_cpp_int<cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2> >::value>())
```

<a id="sym-1700436"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1488 · function

```
BOOST_MP_CXX14_CONSTEXPR cpp_int_backend & boost::multiprecision::backends::cpp_int_backend::operator =(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & other)
```

Границы Ctags · строки 1488–1496

```
1491 Вызывает do_assign( other, std::integral_constant<bool, is_trivial_cpp_int<self_type>::value>(), std::integral_constant<bool, is_trivial_cpp_int<cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2> >::value>())
1495 Возвращает *this
```

<a id="sym-1700437"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1497 · function

```
boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(const cpp_int_backend & a,const literals::detail::negate_tag & tag)
```

AST · строки 1497–1499

```
1498 Инициализирует — : base_type(static_cast<const base_type&>(a), tag)
1499 Пустое тело функции.
```

<a id="sym-1700438"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1501 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR cpp_int_backend & boost::multiprecision::backends::cpp_int_backend::operator =(const cpp_int_backend & o)
```

Границы Ctags · строки 1501–1505

```
1503 Вызывает this->assign(o)
1504 Возвращает *this
```

<a id="sym-1700439"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1507 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR cpp_int_backend & boost::multiprecision::backends::cpp_int_backend::operator =(cpp_int_backend && o)
```

Границы Ctags · строки 1507–1511

```
1509 Записывает в *static_cast<base_type*>(this) значение static_cast<base_type&&>(o)
1510 Возвращает *this
```

<a id="sym-1700440"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1513 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<((MaxBits2<=MaxBits)||(MaxBits==0))&&!std::is_void<Allocator>::value,cpp_int_backend &>::type boost::multiprecision::backends::cpp_int_backend::operator =(cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator> && o)
```

Границы Ctags · строки 1513–1517

```
1515 Записывает в *static_cast<base_type*>(this) значение static_cast<typename cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2>::base_type&&>(o)
1516 Возвращает *this
```

<a id="sym-1700441"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1523 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_unsigned<A>::value && trivial_tag::value,cpp_int_backend &>::type boost::multiprecision::backends::cpp_int_backend::operator =(const A & val)
```

AST · строки 1523–1531

```
1526 Вызывает this->check_in_range(val)
1527 Записывает в *this->limbs() значение static_cast<typename self_type::local_limb_type>(val)
1528 Вызывает this->sign(false)
1529 Вызывает this->normalize()
1530 Возвращает *this
```

<a id="sym-1700442"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1536 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(boost::multiprecision::detail::is_unsigned<A>::value||!boost::multiprecision::detail::is_integral<A>::value)&& trivial_tag::value,cpp_int_backend &>::type boost::multiprecision::backends::cpp_int_backend::operator =(const A & val)
```

AST · строки 1536–1544

```
1539 Вызывает this->check_in_range(val)
1540 Записывает в *this->limbs() значение (val < 0) ? static_cast<typename self_type::local_limb_type>(boost::multiprecision::detail::unsigned_abs(val)) : static_cast<typename self_type::local_limb_type>(val)
1541 Вызывает this->sign(val < 0)
1542 Вызывает this->normalize()
1543 Возвращает *this
```

<a id="sym-1700443"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1550 · function

```
boost::multiprecision::backends::cpp_int_backend::operator =(const A & val)
```

AST · строки 1550–1557

```
1552 Вызывает this->check_in_range(val)
1553 Записывает в *this->limbs() значение (val < 0) ? static_cast<typename self_type::local_limb_type>(boost::multiprecision::detail::abs(val)) : static_cast<typename self_type::local_limb_type>(val)
1554 Вызывает this->sign(val < 0)
1555 Вызывает this->normalize()
1556 Возвращает *this
```

<a id="sym-1700444"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1561 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_same<A,limb_type>::value &&!trivial_tag::value,cpp_int_backend &>::type boost::multiprecision::backends::cpp_int_backend::operator =(A i)
```

AST · строки 1561–1567

```
1563 Вызывает this->resize(1, 1)
1564 Записывает в *this->limbs() значение i
1565 Вызывает this->sign(false)
1566 Возвращает *this
```

<a id="sym-1700445"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1571 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_same<A,signed_limb_type>::value &&!trivial_tag::value,cpp_int_backend &>::type boost::multiprecision::backends::cpp_int_backend::operator =(A i)
```

AST · строки 1571–1577

```
1573 Вызывает this->resize(1, 1)
1574 Записывает в *this->limbs() значение static_cast<limb_type>(boost::multiprecision::detail::unsigned_abs(i))
1575 Вызывает this->sign(i < 0)
1576 Возвращает *this
```

<a id="sym-1700446"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1581 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_same<A,double_limb_type>::value &&!trivial_tag::value,cpp_int_backend &>::type boost::multiprecision::backends::cpp_int_backend::operator =(A i)
```

AST · строки 1581–1595

```
1583 Операция — static_assert(sizeof(i) == 2 * sizeof(limb_type), "Failed integer size check");
1584 Операция — static_assert(base_type::internal_limb_count >= 2, "Failed internal limb count");
1585 Объявляет — typename base_type::limb_pointer p = this->limbs();
1586 Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
1587   Записывает в *p значение static_cast<limb_type>(i & ~static_cast<limb_type>(0))
1588   Ветка препроцессора — #else
1589     Записывает в *p значение static_cast<limb_type>(i)
1591 Записывает в p[1] значение static_cast<limb_type>(i >> base_type::limb_bits)
1592 Вызывает this->resize(p[1] ? 2 : 1, p[1] ? 2 : 1)
1593 Вызывает this->sign(false)
1594 Возвращает *this
```

<a id="sym-1700447"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1599 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_same<A,signed_double_limb_type>::value &&!trivial_tag::value,cpp_int_backend &>::type boost::multiprecision::backends::cpp_int_backend::operator =(A i)
```

AST · строки 1599–1617

```
1601 Операция — static_assert(sizeof(i) == 2 * sizeof(limb_type), "double limb type size check failed");
1602 Операция — static_assert(base_type::internal_limb_count >= 2, "Failed internal limb count check");
1603 Объявляет — bool s = false;
1604 Если (i < 0)
1605   Записывает в s значение true
1606 Объявляет — double_limb_type ui = static_cast<double_limb_type>(boost::multiprecision::detail::unsigned_abs(i));
1607 Объявляет — typename base_type::limb_pointer p = this->limbs();
1608 Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
1609   Записывает в *p значение static_cast<limb_type>(ui & ~static_cast<limb_type>(0))
1610   Ветка препроцессора — #else
1611     Записывает в *p значение static_cast<limb_type>(ui)
1613 Записывает в p[1] значение static_cast<limb_type>(ui >> base_type::limb_bits)
1614 Вызывает this->resize(p[1] ? 2 : 1, p[1] ? 2 : 1)
1615 Вызывает this->sign(s)
1616 Возвращает *this
```

<a id="sym-1700448"></a>

## boost::multiprecision::backends::cpp_int_backend::do_assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1620 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_backend::do_assign_float(F a)
```

AST с фрагментами · строки 1620–1689

```
1622 Объявляет — using default_ops::eval_add;
1623 Объявляет — using default_ops::eval_subtract;
1624 Объявляет — BOOST_MP_FLOAT128_USING using std::floor;
1624 Объявляет — using std::frexp;
1624 Объявляет — using std::ldexp;
1626 Если (a < 0)
1628   Вызывает do_assign_float(-a)
1629   Вызывает this->sign(true)
1630   Завершает вызов без значения
1633 Если (a == 0)
1635   Записывает в *this значение static_cast<limb_type>(0u)
1638 Если (a == 1)
1640   Записывает в *this значение static_cast<limb_type>(1u)
1643 Если (!BOOST_MP_ISFINITE(a))
1645   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Cannot convert a non-finite number to an integer."))
1648 Объявляет — int e = 0;
1649 Объявляет — F f(0), term(0);
1650 Записывает в *this значение static_cast<limb_type>(0u)
1652 Записывает в f значение frexp(a, &e)
1654 Ветка препроцессора — #if !(defined(__clang__) && (__clang_major__ <= 7))
1655   Объявляет — constexpr limb_type shift = std::numeric_limits<limb_type>::digits;
1656   Ветка препроцессора — #else
1660     Объявляет — constexpr limb_type shift = std::numeric_limits<limb_type>::digits > std::numeric_limits<double>::digits ? std::numeric_limits<double>::digits : std::numeric_limits<limb_type>::digits;
1664 Цикл с условием — while (f != static_cast<F>(0.0f))
1667   Записывает в f значение ldexp(f, shift)
1668   Записывает в term значение floor(f)
1669   Записывает в e значение e - static_cast<int>(shift)
1670   Вызывает eval_left_shift(*this, shift)
1671   Ветка препроцессора — #if !(defined(__clang__) && (__clang_major__ <= 7))
1672     Если (term > 0)
1673       Вызывает eval_add(*this, static_cast<limb_type>(term))
1674     Иначе
1675       Вызывает eval_subtract(*this, static_cast<limb_type>(-term))
1676     Ветка препроцессора — #else
1678       Если (term > 0)
1679         Вызывает eval_add(*this, static_cast<limb_type>(static_cast<double>(term)))
1680       Иначе
1681         Вызывает eval_subtract(*this, static_cast<limb_type>(static_cast<double>(-term)))
1683   Обновляет f операцией -= с term
1685 Если (e > 0)
1686   Вызывает eval_left_shift(*this, static_cast<unsigned int>(e))
1687 Иначе
1687   Если (e < 0)
1688     Вызывает eval_right_shift(*this, static_cast<unsigned int>(-e))
```

<a id="sym-1700449"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1694 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_floating_point<A>::value &&!trivial_tag::value,cpp_int_backend &>::type boost::multiprecision::backends::cpp_int_backend::operator =(A a)
```

AST · строки 1694–1698

```
1696 Вызывает do_assign_float(a)
1697 Возвращает *this
```

<a id="sym-1700450"></a>

## boost::multiprecision::backends::cpp_int_backend::do_assign_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1701 · function

```
void boost::multiprecision::backends::cpp_int_backend::do_assign_string(const char * s,const std::integral_constant<bool,true> &)
```

AST · строки 1701–1751

```
1703 Объявляет — std::size_t n = s ? std::strlen(s) : 0;
1704 Записывает в *this значение 0
1705 Объявляет — unsigned radix = 10;
1706 Объявляет — bool isneg = false;
1707 Если (n && (*s == '-'))
1709   Операция — --n
1710   Операция — ++s
1711   Записывает в isneg значение true
1713 Если (n && (*s == '0'))
1715   Если ((n > 1) && ((s[1] == 'x') || (s[1] == 'X')))
1717     Записывает в radix значение 16
1718     Обновляет s операцией += с 2
1719     Обновляет n операцией -= с 2
1721   Иначе
1723     Записывает в radix значение 8
1724     Обновляет n операцией -= с 1
1727 Если (n)
1729   Объявляет — unsigned val;
1730   Цикл с условием — while (*s)
1732     Если (*s >= '0' && *s <= '9')
1733       Записывает в val значение static_cast<unsigned>(*s - '0')
1734     Иначе
1734       Если (*s >= 'a' && *s <= 'f')
1735         Записывает в val значение 10u + static_cast<unsigned>(*s - 'a')
1736       Иначе
1736         Если (*s >= 'A' && *s <= 'F')
1737           Записывает в val значение 10u + static_cast<unsigned>(*s - 'A')
1738         Иначе
1739           Записывает в val значение radix + 1u
1740     Если (val >= radix)
1742       Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Unexpected content found while parsing character string."))
1744     Записывает в *this->limbs() значение detail::checked_multiply(*this->limbs(), static_cast<typename base_type::local_limb_type>(radix), checked_type())
1745     Записывает в *this->limbs() значение detail::checked_add(*this->limbs(), static_cast<typename base_type::local_limb_type>(val), checked_type())
1746     Операция — ++s
1749 Если (isneg)
1750   Вызывает this->negate()
```

<a id="sym-1700451"></a>

## boost::multiprecision::backends::cpp_int_backend::do_assign_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1752 · function

```
void boost::multiprecision::backends::cpp_int_backend::do_assign_string(const char * s,const std::integral_constant<bool,false> &)
```

AST · строки 1752–1922

```
1754 Объявляет — using default_ops::eval_add;
1755 Объявляет — using default_ops::eval_multiply;
1756 Объявляет — std::size_t n = s ? std::strlen(s) : 0;
1757 Записывает в *this значение static_cast<limb_type>(0u)
1758 Объявляет — unsigned radix = 10;
1759 Объявляет — bool isneg = false;
1760 Если (n && (*s == '-'))
1762   Операция — --n
1763   Операция — ++s
1764   Записывает в isneg значение true
1766 Если (n && (*s == '0'))
1768   Если ((n > 1) && ((s[1] == 'x') || (s[1] == 'X')))
1770     Записывает в radix значение 16
1771     Обновляет s операцией += с 2
1772     Обновляет n операцией -= с 2
1774   Иначе
1776     Записывает в radix значение 8
1777     Обновляет n операцией -= с 1
1785 Объявляет — cpp_int_backend result;
1786 Если (n)
1788   Если (radix == 16)
1790     Цикл с условием — while (*s == '0')
1791       Операция — ++s
1792     Объявляет — std::size_t bitcount = 4 * std::strlen(s);
1793     Объявляет — limb_type val;
1794     Объявляет — std::size_t limb, shift;
1795     Если (bitcount > 4)
1796       Обновляет bitcount операцией -= с 4
1797     Иначе
1798       Записывает в bitcount значение 0
1799     Объявляет — std::size_t newsize = bitcount / (sizeof(limb_type) * CHAR_BIT) + 1;
1800     Вызывает result.resize(static_cast<unsigned>(newsize), static_cast<unsigned>(newsize))
1801     Вызывает std::memset(result.limbs(), 0, result.size() * sizeof(limb_type))
1802     Цикл с условием — while (*s)
1804       Если (*s >= '0' && *s <= '9')
1805         Записывает в val значение static_cast<unsigned>(*s - '0')
1806       Иначе
1806         Если (*s >= 'a' && *s <= 'f')
1807           Записывает в val значение 10u + static_cast<unsigned>(*s - 'a')
1808         Иначе
1808           Если (*s >= 'A' && *s <= 'F')
1809             Записывает в val значение 10u + static_cast<unsigned>(*s - 'A')
1810           Иначе
1812             Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
1813               Записывает в val значение static_cast<unsigned>('0')
1816             Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Unexpected content found while parsing character string."))
1818       Записывает в limb значение bitcount / (sizeof(limb_type) * CHAR_BIT)
1819       Записывает в shift значение bitcount % (sizeof(limb_type) * CHAR_BIT)
1820       Обновляет val операцией <<= с shift
1821       Если (result.size() > limb)
1823         Обновляет result.limbs()[limb] операцией |= с val
1825       Операция — ++s
1826       Обновляет bitcount операцией -= с 4
1828     Вызывает result.normalize()
1830   Иначе
1830     Если (radix == 8)
1832       Цикл с условием — while (*s == '0')
1833         Операция — ++s
1834       Объявляет — std::size_t bitcount = 3 * std::strlen(s);
1835       Объявляет — limb_type val;
1836       Объявляет — std::size_t limb, shift;
1837       Если (bitcount > 3)
1838         Обновляет bitcount операцией -= с 3
1839       Иначе
1840         Записывает в bitcount значение 0
1841       Объявляет — std::size_t newsize = bitcount / (sizeof(limb_type) * CHAR_BIT) + 1;
1842       Вызывает result.resize(static_cast<unsigned>(newsize), static_cast<unsigned>(newsize))
1843       Вызывает std::memset(result.limbs(), 0, result.size() * sizeof(limb_type))
1844       Цикл с условием — while (*s)
1846         Если (*s >= '0' && *s <= '7')
1847           Записывает в val значение static_cast<unsigned>(*s - '0')
1848         Иначе
1850           Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
1851             Записывает в val значение static_cast<unsigned>('0')
1854           Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Unexpected content found while parsing character string."))
1856         Записывает в limb значение bitcount / (sizeof(limb_type) * CHAR_BIT)
1857         Записывает в shift значение bitcount % (sizeof(limb_type) * CHAR_BIT)
1858         Если (result.size() > limb)
1860           Обновляет result.limbs()[limb] операцией |= с (val << shift)
1861           Если (shift > sizeof(limb_type) * CHAR_BIT - 3)
1864             Обновляет val операцией >>= с (sizeof(limb_type) * CHAR_BIT - shift)
1865             Если (val)
1868               Если (limb + 1 == newsize)
1870                 Вызывает result.resize(static_cast<unsigned>(newsize + 1), static_cast<unsigned>(newsize + 1))
1871                 Записывает в result.limbs()[limb + 1] значение 0
1873               Если (result.size() > limb + 1)
1875                 Обновляет result.limbs()[limb + 1] операцией |= с val
1880         Операция — ++s
1881         Обновляет bitcount операцией -= с 3
1883       Вызывает result.normalize()
1885     Иначе
1889       Объявляет — limb_type block_mult = max_block_10;
1890       Цикл с условием — while (*s)
1892         Объявляет — limb_type block = 0;
1893         Цикл — for (unsigned i = 0; i < digits_per_block_10; ++i)
1895           Объявляет — limb_type val;
1896           Если (*s >= '0' && *s <= '9')
1897             Записывает в val значение static_cast<limb_type>(*s - '0')
1898           Иначе
1900             Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
1901               Записывает в val значение static_cast<unsigned>('0')
1904             Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Unexpected character encountered in input."))
1906           Обновляет block операцией *= с 10
1907           Обновляет block операцией += с val
1908           Если (!*++s)
1910             Записывает в block_mult значение block_multiplier(i)
1911             Выходит из ближайшего цикла или switch — break;
1914         Вызывает eval_multiply(result, block_mult)
1915         Вызывает eval_add(result, block)
1919 Если (isneg)
1920   Вызывает result.negate()
1921 Вызывает result.swap(*this)
```

<a id="sym-1700452"></a>

## boost::multiprecision::backends::cpp_int_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1925 · function

```
cpp_int_backend & boost::multiprecision::backends::cpp_int_backend::operator =(const char * s)
```

Границы Ctags · строки 1925–1929

```
1927 Вызывает do_assign_string(s, trivial_tag())
1928 Возвращает *this
```

<a id="sym-1700453"></a>

## boost::multiprecision::backends::cpp_int_backend::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1930 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_backend::swap(cpp_int_backend & o)
```

Передаёт управление this->do_swap с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 1930–1933

```
1932 Вызывает this->do_swap(o)
```

<a id="sym-1700454"></a>

## boost::multiprecision::backends::cpp_int_backend::do_get_trivial_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1936 · function

```
std::string boost::multiprecision::backends::cpp_int_backend::do_get_trivial_string(std::ios_base::fmtflags f,const std::integral_constant<bool,false> &) const
```

AST · строки 1936–1951

```
1938 Операция — using io_type = typename std::conditional<sizeof(typename base_type::local_limb_type) == 1, unsigned, typename base_type::local_limb_type>::type;
1939 Если (this->sign() && (((f & std::ios_base::hex) == std::ios_base::hex) || ((f & std::ios_base::oct) == std::ios_base::oct)))
1940   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Base 8 or 16 printing of negative numbers is not supported."))
1941 Объявляет — std::stringstream ss;
1942 Вызывает ss.flags(f & ~std::ios_base::showpos)
1943 Операция — ss << static_cast<io_type>(*this->limbs())
1944 Объявляет — std::string result;
1945 Если (this->sign())
1946   Обновляет result операцией += с '-'
1947 Иначе
1947   Если (f & std::ios_base::showpos)
1948     Обновляет result операцией += с '+'
1949 Обновляет result операцией += с ss.str()
1950 Возвращает result
```

<a id="sym-1700455"></a>

## boost::multiprecision::backends::cpp_int_backend::do_get_trivial_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 1952 · function

```
std::string boost::multiprecision::backends::cpp_int_backend::do_get_trivial_string(std::ios_base::fmtflags f,const std::integral_constant<bool,true> &) const
```

AST · строки 1952–2030

```
1955 Объявляет — int base = 10;
1956 Если ((f & std::ios_base::oct) == std::ios_base::oct)
1957   Записывает в base значение 8
1958 Иначе
1958   Если ((f & std::ios_base::hex) == std::ios_base::hex)
1959     Записывает в base значение 16
1960 Объявляет — std::string result;
1962 Объявляет — std::size_t Bits = sizeof(typename base_type::local_limb_type) * CHAR_BIT;
1964 Если (base == 8 || base == 16)
1966   Если (this->sign())
1967     Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Base 8 or 16 printing of negative numbers is not supported."))
1968   Объявляет — limb_type shift = base == 8 ? 3 : 4;
1969   Объявляет — limb_type mask = static_cast<limb_type>((1u << shift) - 1);
1970   Объявляет — typename base_type::local_limb_type v = *this->limbs();
1971   Вызывает result.assign(Bits / shift + (Bits % shift ? 1 : 0), '0')
1972   Объявляет — std::string::difference_type pos = static_cast<std::string::difference_type>(result.size() - 1u);
1973   Объявляет — char letter_a = f & std::ios_base::uppercase ? 'A' : 'a';
1974   Цикл — for (std::size_t i = 0; i < Bits / shift; ++i)
1976     Объявляет — char c = static_cast<char>('0' + static_cast<char>(v & mask));
1977     Если (c > '9')
1978       Записывает в c значение static_cast<char>(c + letter_a - '9' - 1)
1979     Записывает в result[static_cast<std::size_t>(pos)] значение c
1980     Операция — --pos
1981     Обновляет v операцией >>= с shift
1983   Если (Bits % shift)
1985     Записывает в mask значение static_cast<limb_type>((1u << (Bits % shift)) - 1)
1986     Объявляет — char c = static_cast<char>('0' + static_cast<char>(v & mask));
1987     Если (c > '9')
1988       Записывает в c значение static_cast<char>(c + letter_a - '9')
1989     Записывает в result[static_cast<std::size_t>(pos)] значение c
1994   Объявляет — std::string::size_type n = result.find_first_not_of('0');
1995   Если (!result.empty() && (n == std::string::npos))
1996     Записывает в n значение result.size() - 1
1997   Вызывает result.erase(0, n)
1998   Если (f & std::ios_base::showbase)
2000     Объявляет — const char* pp = base == 8 ? "0" : (f & std::ios_base::uppercase) ? "0X" : "0x";
2001     Вызывает result.insert(static_cast<std::string::size_type>(0), pp)
2004 Иначе
2006   Вызывает result.assign(Bits / 3 + 1, '0')
2007   Объявляет — std::string::difference_type pos = static_cast<std::string::difference_type>(result.size() - 1u);
2008   Объявляет — typename base_type::local_limb_type v(*this->limbs());
2009   Объявляет — bool neg = false;
2010   Если (this->sign())
2012     Записывает в neg значение true
2014   Цикл с условием — while (v)
2016     Записывает в result[static_cast<std::string::size_type>(pos)] значение static_cast<char>(static_cast<char>(v % 10) + '0')
2017     Операция — --pos
2018     Обновляет v операцией /= с 10
2020   Объявляет — std::string::size_type n = result.find_first_not_of('0');
2021   Вызывает result.erase(0, n)
2022   Если (result.empty())
2023     Записывает в result значение "0"
2024   Если (neg)
2025     Вызывает result.insert(static_cast<std::string::size_type>(0), 1, '-')
2026   Иначе
2026     Если (f & std::ios_base::showpos)
2027       Вызывает result.insert(static_cast<std::string::size_type>(0), 1, '+')
2029 Возвращает result
```

<a id="sym-1700456"></a>

## boost::multiprecision::backends::cpp_int_backend::do_get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2031 · function

```
std::string boost::multiprecision::backends::cpp_int_backend::do_get_string(std::ios_base::fmtflags f,const std::integral_constant<bool,true> &) const
```

AST · строки 2031–2038

```
2033 Ветка препроцессора — #ifdef BOOST_MP_NO_DOUBLE_LIMB_TYPE_IO
2034   Возвращает do_get_trivial_string(f, std::integral_constant<bool, std::is_same<typename base_type::local_limb_type, double_limb_type>::value>())
2035   Ветка препроцессора — #else
2036     Возвращает do_get_trivial_string(f, std::integral_constant<bool, false>())
```

<a id="sym-1700457"></a>

## boost::multiprecision::backends::cpp_int_backend::do_get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2039 · function

```
std::string boost::multiprecision::backends::cpp_int_backend::do_get_string(std::ios_base::fmtflags f,const std::integral_constant<bool,false> &) const
```

AST · строки 2039–2137

```
2041 Объявляет — using default_ops::eval_get_sign;
2042 Объявляет — int base = 10;
2043 Если ((f & std::ios_base::oct) == std::ios_base::oct)
2044   Записывает в base значение 8
2045 Иначе
2045   Если ((f & std::ios_base::hex) == std::ios_base::hex)
2046     Записывает в base значение 16
2047 Объявляет — std::string result;
2049 Объявляет — std::size_t Bits = this->size() * base_type::limb_bits;
2051 Если (base == 8 || base == 16)
2053   Если (this->sign())
2054     Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Base 8 or 16 printing of negative numbers is not supported."))
2055   Объявляет — limb_type shift = base == 8 ? 3 : 4;
2056   Объявляет — limb_type mask = static_cast<limb_type>((1u << shift) - 1);
2057   Объявляет — cpp_int_backend t(*this);
2058   Вызывает result.assign(Bits / shift + ((Bits % shift) ? 1 : 0), '0')
2059   Объявляет — std::string::difference_type pos = static_cast<std::string::difference_type>(result.size() - 1u);
2060   Объявляет — char letter_a = f & std::ios_base::uppercase ? 'A' : 'a';
2061   Цикл — for (std::size_t i = 0; i < Bits / shift; ++i)
2063     Объявляет — char c = static_cast<char>('0' + static_cast<char>(t.limbs()[0] & mask));
2064     Если (c > '9')
2065       Записывает в c значение static_cast<char>(c + letter_a - '9' - 1)
2066     Записывает в result[static_cast<std::size_t>(pos)] значение c
2067     Операция — --pos
2068     Вызывает eval_right_shift(t, shift)
2070   Если (Bits % shift)
2072     Записывает в mask значение static_cast<limb_type>((1u << (Bits % shift)) - 1)
2073     Объявляет — char c = static_cast<char>('0' + static_cast<char>(t.limbs()[0] & mask));
2074     Если (c > '9')
2075       Записывает в c значение static_cast<char>(c + letter_a - '9')
2076     Записывает в result[static_cast<std::size_t>(pos)] значение c
2081   Объявляет — std::string::size_type n = result.find_first_not_of('0');
2082   Если (!result.empty() && (n == std::string::npos))
2083     Записывает в n значение result.size() - 1
2084   Вызывает result.erase(0, n)
2085   Если (f & std::ios_base::showbase)
2087     Объявляет — const char* pp = base == 8 ? "0" : (f & std::ios_base::uppercase) ? "0X" : "0x";
2088     Вызывает result.insert(static_cast<std::string::size_type>(0), pp)
2091 Иначе
2093   Вызывает result.assign(Bits / 3 + 1, '0')
2094   Объявляет — std::string::difference_type pos = static_cast<std::string::difference_type>(result.size() - 1u);
2095   Объявляет — cpp_int_backend t(*this);
2096   Объявляет — cpp_int_backend r;
2097   Объявляет — bool neg = false;
2098   Если (t.sign())
2100     Вызывает t.negate()
2101     Записывает в neg значение true
2103   Если (this->size() == 1)
2105     Записывает в result значение std::to_string(t.limbs()[0])
2107   Иначе
2109     Объявляет — cpp_int_backend block10;
2110     Записывает в block10 значение max_block_10
2111     Цикл с условием — while (eval_get_sign(t) != 0)
2113       Объявляет — cpp_int_backend t2;
2114       Вызывает divide_unsigned_helper(&t2, t, block10, r)
2115       Записывает в t значение t2
2116       Объявляет — limb_type v = r.limbs()[0];
2117       Цикл — for (std::size_t i = 0; i < digits_per_block_10; ++i)
2119         Объявляет — char c = static_cast<char>('0' + static_cast<char>(v % 10));
2120         Обновляет v операцией /= с 10
2121         Записывает в result[static_cast<std::size_t>(pos)] значение c
2122         Если (pos-- == 0u)
2123           Выходит из ближайшего цикла или switch — break;
2127   Объявляет — std::string::size_type n = result.find_first_not_of('0');
2128   Вызывает result.erase(0, n)
2129   Если (result.empty())
2130     Записывает в result значение std::string(static_cast<std::size_t>(1u), '0')
2131   Если (neg)
2132     Вызывает result.insert(static_cast<std::string::size_type>(0), 1, '-')
2133   Иначе
2133     Если (f & std::ios_base::showpos)
2134       Вызывает result.insert(static_cast<std::string::size_type>(0), 1, '+')
2136 Возвращает result
```

<a id="sym-1700458"></a>

## boost::multiprecision::backends::cpp_int_backend::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2140 · function

```
std::string boost::multiprecision::backends::cpp_int_backend::str(std::streamsize,std::ios_base::fmtflags f) const
```

AST · строки 2140–2143

```
2142 Возвращает do_get_string(f, trivial_tag())
```

<a id="sym-1700459"></a>

## boost::multiprecision::backends::cpp_int_backend::construct_from_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2147 · function

```
void boost::multiprecision::backends::cpp_int_backend::construct_from_container(const Container & c,const std::integral_constant<bool,false> &)
```

AST · строки 2147–2173

```
2152 Объявляет — std::size_t newsize = static_cast<unsigned>(c.size() / sizeof(limb_type));
2153 Если (c.size() % sizeof(limb_type))
2155   Операция — ++newsize
2157 Если (newsize)
2159   Вызывает this->resize(newsize, newsize)
2160   Вызывает std::memset(this->limbs(), 0, this->size())
2161   Объявляет — typename Container::const_iterator i(c.begin()), j(c.end());
2162   Объявляет — std::size_t byte_location = static_cast<unsigned>(c.size() - 1);
2163   Цикл с условием — while (i != j)
2165     Объявляет — std::size_t limb = byte_location / sizeof(limb_type);
2166     Объявляет — std::size_t shift = (byte_location % sizeof(limb_type)) * CHAR_BIT;
2167     Если (this->size() > limb)
2168       Обновляет this->limbs()[limb] операцией |= с static_cast<limb_type>(static_cast<unsigned char>(*i)) << shift
2169     Операция — ++i
2170     Операция — --byte_location
```

<a id="sym-1700460"></a>

## boost::multiprecision::backends::cpp_int_backend::construct_from_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2175 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::cpp_int_backend::construct_from_container(const Container & c,const std::integral_constant<bool,true> &)
```

AST · строки 2175–2196

```
2180 Операция — using local_limb_type = typename base_type::local_limb_type;
2181 Записывает в *this->limbs() значение 0
2182 Если (c.size())
2184   Объявляет — typename Container::const_iterator i(c.begin()), j(c.end());
2185   Объявляет — std::size_t byte_location = static_cast<unsigned>(c.size() - 1);
2186   Цикл с условием — while (i != j)
2188     Объявляет — std::size_t limb = byte_location / sizeof(local_limb_type);
2189     Объявляет — std::size_t shift = (byte_location % sizeof(local_limb_type)) * CHAR_BIT;
2190     Если (limb == 0)
2191       Обновляет this->limbs()[0] операцией |= с static_cast<limb_type>(static_cast<unsigned char>(*i)) << shift
2192     Операция — ++i
2193     Операция — --byte_location
```

<a id="sym-1700461"></a>

## boost::multiprecision::backends::cpp_int_backend::cpp_int_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2200 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::cpp_int_backend::cpp_int_backend(const Container & c,typename std::enable_if<boost::multiprecision::detail::is_byte_container<Container>::value>::type const * =nullptr)
```

AST · строки 2200–2206

```
2205 Вызывает construct_from_container(c, trivial_tag())
```

<a id="sym-1700462"></a>

## boost::multiprecision::backends::cpp_int_backend::compare_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2208 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::backends::cpp_int_backend::compare_imp(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o,const std::integral_constant<bool,false> &,const std::integral_constant<bool,false> &) const
```

AST · строки 2208–2219

```
2210 Если (this->sign() != o.sign())
2211   Возвращает this->sign() ? -1 : 1
2214 Объявляет — int result = compare_unsigned(o);
2216 Если (this->sign())
2217   Записывает в result значение -result
2218 Возвращает result
```

<a id="sym-1700463"></a>

## boost::multiprecision::backends::cpp_int_backend::compare_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2221 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::backends::cpp_int_backend::compare_imp(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o,const std::integral_constant<bool,true> &,const std::integral_constant<bool,false> &) const
```

AST · строки 2221–2225

```
2223 Объявляет — cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2> t(*this);
2224 Возвращает t.compare(o)
```

<a id="sym-1700464"></a>

## boost::multiprecision::backends::cpp_int_backend::compare_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2227 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::backends::cpp_int_backend::compare_imp(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o,const std::integral_constant<bool,false> &,const std::integral_constant<bool,true> &) const
```

AST · строки 2227–2231

```
2229 Объявляет — cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator> t(o);
2230 Возвращает compare(t)
```

<a id="sym-1700465"></a>

## boost::multiprecision::backends::cpp_int_backend::compare_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2233 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::backends::cpp_int_backend::compare_imp(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o,const std::integral_constant<bool,true> &,const std::integral_constant<bool,true> &) const
```

AST · строки 2233–2250

```
2235 Если (this->sign())
2237   Если (o.sign())
2239     Возвращает *this->limbs() < *o.limbs() ? 1 : (*this->limbs() > *o.limbs() ? -1 : 0)
2241   Иначе
2242     Возвращает -1
2244 Иначе
2246   Если (o.sign())
2247     Возвращает 1
2248   Возвращает *this->limbs() < *o.limbs() ? -1 : (*this->limbs() > *o.limbs() ? 1 : 0)
```

<a id="sym-1700466"></a>

## boost::multiprecision::backends::cpp_int_backend::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2252 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::backends::cpp_int_backend::compare(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o) const
```

AST · строки 2252–2257

```
2254 Операция — using t1 = std::integral_constant<bool, is_trivial_cpp_int<cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator> >::value> ;
2255 Операция — using t2 = std::integral_constant<bool, is_trivial_cpp_int<cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2> >::value>;
2256 Возвращает compare_imp(o, t1(), t2())
```

<a id="sym-1700467"></a>

## boost::multiprecision::backends::cpp_int_backend::compare_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2259 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::backends::cpp_int_backend::compare_unsigned(const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o) const
```

AST · строки 2259–2273

```
2261 Если (this->size() != o.size())
2263   Возвращает this->size() > o.size() ? 1 : -1
2265 Объявляет — typename base_type::const_limb_pointer pa = this->limbs();
2266 Объявляет — typename base_type::const_limb_pointer pb = o.limbs();
2267 Цикл — for (std::ptrdiff_t i = static_cast<std::ptrdiff_t>(static_cast<std::ptrdiff_t>(this->size()) - 1); i >= 0; --i)
2269   Если (pa[i] != pb[i])
2270     Возвращает pa[i] > pb[i] ? 1 : -1
2272 Возвращает 0
```

<a id="sym-1700468"></a>

## boost::multiprecision::backends::cpp_int_backend::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int.hpp, строка 2275 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_arithmetic<Arithmetic>::value,int>::type boost::multiprecision::backends::cpp_int_backend::compare(Arithmetic i) const
```

Границы Ctags · строки 2275–2281

```
2278 Объявляет — cpp_int_backend t;
2279 Записывает в t значение i
2280 Возвращает compare(t)
```

<a id="sym-1700469"></a>

## boost::multiprecision::backends::add_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 20 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::add_unsigned(CppInt1 & result,const CppInt2 & a,const limb_type & o)
```

AST · строки 20–56

```
24 Если (&result != &a)
25   Вызывает result.resize(a.size(), a.size())
26 Объявляет — double_limb_type carry = o;
27 Объявляет — typename CppInt1::limb_pointer pr = result.limbs();
28 Объявляет — typename CppInt2::const_limb_pointer pa = a.limbs();
29 Объявляет — std::size_t i = 0;
31 Цикл — for (; carry && (i < result.size()); ++i)
33   Обновляет carry операцией += с static_cast<double_limb_type>(pa[i])
34   Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
35     Записывает в pr[i] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
36     Ветка препроцессора — #else
37       Записывает в pr[i] значение static_cast<limb_type>(carry)
39   Обновляет carry операцией >>= с CppInt1::limb_bits
42 Если (&a != &result)
44   Вызывает std_constexpr::copy(pa + i, pa + a.size(), pr + i)
46 Если (carry)
49   Объявляет — std::size_t x = result.size();
50   Вызывает result.resize(x + 1, x + 1)
51   Если (result.size() > x)
52     Записывает в result.limbs()[x] значение static_cast<limb_type>(carry)
54 Вызывает result.normalize()
55 Вызывает result.sign(a.sign())
```

<a id="sym-1700470"></a>

## boost::multiprecision::backends::subtract_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 61 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::subtract_unsigned(CppInt1 & result,const CppInt2 & a,const limb_type & b)
```

AST · строки 61–105

```
65 Объявляет — constexpr double_limb_type borrow = static_cast<double_limb_type>(CppInt1::max_limb_value) + 1;
66 Вызывает result.resize(a.size(), a.size())
67 Объявляет — typename CppInt1::limb_pointer pr = result.limbs();
68 Объявляет — typename CppInt2::const_limb_pointer pa = a.limbs();
69 Если (*pa >= b)
71   Записывает в *pr значение *pa - b
72   Если (&result != &a)
74     Вызывает std_constexpr::copy(pa + 1, pa + a.size(), pr + 1)
75     Вызывает result.sign(a.sign())
77   Иначе
77     Если ((result.size() == 1) && (*pr == 0))
79       Вызывает result.sign(false)
82 Иначе
82   Если (result.size() == 1)
84     Записывает в *pr значение b - *pa
85     Вызывает result.sign(!a.sign())
87   Иначе
89     Записывает в *pr значение static_cast<limb_type>((borrow + *pa) - b)
90     Объявляет — std::size_t i = 1;
91     Цикл с условием — while (!pa[i])
93       Записывает в pr[i] значение CppInt1::max_limb_value
94       Операция — ++i
96     Записывает в pr[i] значение pa[i] - 1
97     Если (&result != &a)
99       Операция — ++i
100       Вызывает std_constexpr::copy(pa + i, pa + a.size(), pr + i)
102     Вызывает result.normalize()
103     Вызывает result.sign(a.sign())
```

<a id="sym-1700471"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 112 · function

```
boost::multiprecision::backends::eval_add(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

Передаёт управление eval_add с аргументами result, result, o. Сам вызов записан как отдельная инструкция.

AST · строки 112–117

```
116 Вызывает eval_add(result, result, o)
```

<a id="sym-1700472"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 120 · function

```
boost::multiprecision::backends::eval_add(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const cpp_int_backend<MinBits3,MaxBits3,SignType3,Checked3,Allocator3> & b)
```

AST · строки 120–131

```
125 Если (a.sign() != b.sign())
127   Вызывает subtract_unsigned(result, a, b)
128   Завершает вызов без значения
130 Вызывает add_unsigned(result, a, b)
```

<a id="sym-1700473"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 134 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_add(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const limb_type & o)
```

AST · строки 134–142

```
136 Если (result.sign())
138   Вызывает subtract_unsigned(result, result, o)
140 Иначе
141   Вызывает add_unsigned(result, result, o)
```

<a id="sym-1700474"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 145 · function

```
boost::multiprecision::backends::eval_add(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const limb_type & o)
```

AST · строки 145–156

```
150 Если (a.sign())
152   Вызывает subtract_unsigned(result, a, o)
154 Иначе
155   Вызывает add_unsigned(result, a, o)
```

<a id="sym-1700475"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 159 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_add(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const signed_limb_type & o)
```

AST · строки 159–167

```
163 Если (o < 0)
164   Вызывает eval_subtract(result, static_cast<limb_type>(boost::multiprecision::detail::unsigned_abs(o)))
165 Иначе
165   Если (o > 0)
166     Вызывает eval_add(result, static_cast<limb_type>(o))
```

<a id="sym-1700476"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 170 · function

```
boost::multiprecision::backends::eval_add(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const signed_limb_type & o)
```

AST · строки 170–181

```
175 Если (o < 0)
176   Вызывает eval_subtract(result, a, static_cast<limb_type>(boost::multiprecision::detail::unsigned_abs(o)))
177 Иначе
177   Если (o > 0)
178     Вызывает eval_add(result, a, static_cast<limb_type>(o))
179   Иначе
179     Если (&result != &a)
180       Записывает в result значение a
```

<a id="sym-1700477"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 184 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_subtract(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const limb_type & o)
```

AST · строки 184–194

```
188 Если (result.sign())
190   Вызывает add_unsigned(result, result, o)
192 Иначе
193   Вызывает subtract_unsigned(result, result, o)
```

<a id="sym-1700478"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 197 · function

```
boost::multiprecision::backends::eval_subtract(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const limb_type & o)
```

AST · строки 197–210

```
202 Если (a.sign())
204   Вызывает add_unsigned(result, a, o)
206 Иначе
208   Вызывает subtract_unsigned(result, a, o)
```

<a id="sym-1700479"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 213 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_subtract(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const signed_limb_type & o)
```

AST · строки 213–224

```
217 Если (o)
219   Если (o < 0)
220     Вызывает eval_add(result, static_cast<limb_type>(boost::multiprecision::detail::unsigned_abs(o)))
221   Иначе
222     Вызывает eval_subtract(result, static_cast<limb_type>(o))
```

<a id="sym-1700480"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 227 · function

```
boost::multiprecision::backends::eval_subtract(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const signed_limb_type & o)
```

AST · строки 227–241

```
232 Если (o)
234   Если (o < 0)
235     Вызывает eval_add(result, a, static_cast<limb_type>(boost::multiprecision::detail::unsigned_abs(o)))
236   Иначе
237     Вызывает eval_subtract(result, a, static_cast<limb_type>(o))
239 Иначе
239   Если (&result != &a)
240     Записывает в result значение a
```

<a id="sym-1700481"></a>

## boost::multiprecision::backends::eval_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 245 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_increment(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result)
```

AST · строки 245–259

```
247 Объявляет — constexpr limb_type one = 1;
249 Если (!result.sign() && (result.limbs()[0] < cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::max_limb_value))
250   Операция — ++result.limbs()[0]
251 Иначе
251   Если (result.sign() && result.limbs()[0])
253     Операция — --result.limbs()[0]
254     Если (!result.limbs()[0] && (result.size() == 1))
255       Вызывает result.sign(false)
257   Иначе
258     Вызывает eval_add(result, one)
```

<a id="sym-1700482"></a>

## boost::multiprecision::backends::eval_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 262 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_decrement(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result)
```

AST · строки 262–272

```
264 Объявляет — constexpr limb_type one = 1;
266 Если (!result.sign() && result.limbs()[0])
267   Операция — --result.limbs()[0]
268 Иначе
268   Если (result.sign() && (result.limbs()[0] < cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::max_limb_value))
269     Операция — ++result.limbs()[0]
270   Иначе
271     Вызывает eval_subtract(result, one)
```

<a id="sym-1700483"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 275 · function

```
boost::multiprecision::backends::eval_subtract(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

Передаёт управление eval_subtract с аргументами result, result, o. Сам вызов записан как отдельная инструкция.

AST · строки 275–280

```
279 Вызывает eval_subtract(result, result, o)
```

<a id="sym-1700484"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 283 · function

```
boost::multiprecision::backends::eval_subtract(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const cpp_int_backend<MinBits3,MaxBits3,SignType3,Checked3,Allocator3> & b)
```

AST · строки 283–294

```
288 Если (a.sign() != b.sign())
290   Вызывает add_unsigned(result, a, b)
291   Завершает вызов без значения
293 Вызывает subtract_unsigned(result, a, b)
```

<a id="sym-1700485"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 304 · function

```
boost::multiprecision::backends::eval_add(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & o)
```

AST с фрагментами · строки 304–321

```
308 Если (result.sign() != o.sign())
310   Если (*o.limbs() > *result.limbs())
312     Записывает в *result.limbs() значение detail::checked_subtract(*o.limbs(), *result.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
313     Вызывает result.negate()
315   Иначе
316     Записывает в *result.limbs() значение detail::checked_subtract(*result.limbs(), *o.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
318 Иначе
319   Записывает в *result.limbs() значение detail::checked_add(*result.limbs(), *o.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
320 Вызывает result.normalize()
```

<a id="sym-1700486"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 326 · function

```
boost::multiprecision::backends::eval_add(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & o)
```

AST с фрагментами · строки 326–331

```
329 Записывает в *result.limbs() значение detail::checked_add(*result.limbs(), *o.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
330 Вызывает result.normalize()
```

<a id="sym-1700487"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 337 · function

```
boost::multiprecision::backends::eval_subtract(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & o)
```

AST с фрагментами · строки 337–353

```
341 Если (result.sign() != o.sign())
343   Записывает в *result.limbs() значение detail::checked_add(*result.limbs(), *o.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
345 Иначе
345   Если (*result.limbs() < *o.limbs())
347     Записывает в *result.limbs() значение detail::checked_subtract(*o.limbs(), *result.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
348     Вызывает result.negate()
350   Иначе
351     Записывает в *result.limbs() значение detail::checked_subtract(*result.limbs(), *o.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
352 Вызывает result.normalize()
```

<a id="sym-1700488"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add.hpp, строка 358 · function

```
boost::multiprecision::backends::eval_subtract(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & o)
```

AST с фрагментами · строки 358–364

```
362 Записывает в *result.limbs() значение detail::checked_subtract(*result.limbs(), *o.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
363 Вызывает result.normalize()
```

<a id="sym-1700489"></a>

## boost::multiprecision::backends::add_unsigned_constexpr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add_unsigned.hpp, строка 16 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::add_unsigned_constexpr(CppInt1 & result,const CppInt2 & a,const CppInt3 & b)
```

AST · строки 16–85

```
18 Объявляет — using ::boost::multiprecision::std_constexpr::swap;
24 Объявляет — double_limb_type carry = 0;
25 Объявляет — std::size_t m(0), x(0);
26 Объявляет — std::size_t as = a.size();
27 Объявляет — std::size_t bs = b.size();
28 Вызывает minmax(as, bs, m, x)
29 Если (x == 1)
31   Объявляет — bool s = a.sign();
32   Записывает в result значение static_cast<double_limb_type>(*a.limbs()) + static_cast<double_limb_type>(*b.limbs())
33   Вызывает result.sign(s)
34   Завершает вызов без значения
36 Вызывает result.resize(x, x)
37 Объявляет — typename CppInt2::const_limb_pointer pa = a.limbs();
38 Объявляет — typename CppInt3::const_limb_pointer pb = b.limbs();
39 Объявляет — typename CppInt1::limb_pointer pr = result.limbs();
40 Объявляет — typename CppInt1::limb_pointer pr_end = pr + m;
42 Если (as < bs)
43   Вызывает swap(pa, pb)
46 Цикл с условием — while (pr != pr_end)
48   Обновляет carry операцией += с static_cast<double_limb_type>(*pa) + static_cast<double_limb_type>(*pb)
49   Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
50     Записывает в *pr значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
51     Ветка препроцессора — #else
52       Записывает в *pr значение static_cast<limb_type>(carry)
54   Обновляет carry операцией >>= с CppInt1::limb_bits
55   Операция — ++pr, ++pa, ++pb
57 Обновляет pr_end операцией += с x - m
59 Цикл с условием — while (pr != pr_end)
61   Если (!carry)
63     Если (pa != pr)
64       Вызывает std_constexpr::copy(pa, pa + (pr_end - pr), pr)
65     Выходит из ближайшего цикла или switch — break;
67   Обновляет carry операцией += с static_cast<double_limb_type>(*pa)
68   Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
69     Записывает в *pr значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
70     Ветка препроцессора — #else
71       Записывает в *pr значение static_cast<limb_type>(carry)
73   Обновляет carry операцией >>= с CppInt1::limb_bits
74   Операция — ++pr, ++pa
76 Если (carry)
79   Вызывает result.resize(x + 1, x + 1)
80   Если (result.size() > x)
81     Записывает в result.limbs()[x] значение static_cast<limb_type>(1u)
83 Вызывает result.normalize()
84 Вызывает result.sign(a.sign())
```

<a id="sym-1700490"></a>

## boost::multiprecision::backends::subtract_unsigned_constexpr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add_unsigned.hpp, строка 90 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::subtract_unsigned_constexpr(CppInt1 & result,const CppInt2 & a,const CppInt3 & b)
```

AST · строки 90–168

```
92 Объявляет — using ::boost::multiprecision::std_constexpr::swap;
98 Объявляет — double_limb_type borrow = 0;
99 Объявляет — std::size_t m(0), x(0);
100 Вызывает minmax(a.size(), b.size(), m, x)
104 Если (x == 1)
106   Объявляет — bool s = a.sign();
107   Объявляет — limb_type al = *a.limbs();
108   Объявляет — limb_type bl = *b.limbs();
109   Если (bl > al)
111     Вызывает ::boost::multiprecision::std_constexpr::swap(al, bl)
112     Записывает в s значение !s
114   Записывает в result значение al - bl
115   Вызывает result.sign(s)
116   Завершает вызов без значения
120 Объявляет — int c = a.compare_unsigned(b);
122 Вызывает result.resize(x, x)
124 Объявляет — typename CppInt2::const_limb_pointer pa = a.limbs();
125 Объявляет — typename CppInt3::const_limb_pointer pb = b.limbs();
126 Объявляет — typename CppInt1::limb_pointer pr = result.limbs();
127 Объявляет — bool swapped = false;
128 Если (c < 0)
130   Вызывает swap(pa, pb)
131   Записывает в swapped значение true
133 Иначе
133   Если (c == 0)
135     Записывает в result значение static_cast<limb_type>(0)
136     Завершает вызов без значения
139 Объявляет — std::size_t i = 0;
141 Цикл с условием — while (i < m)
143   Записывает в borrow значение static_cast<double_limb_type>(pa[i]) - static_cast<double_limb_type>(pb[i]) - borrow
144   Записывает в pr[i] значение static_cast<limb_type>(borrow)
145   Записывает в borrow значение (borrow >> CppInt1::limb_bits) & 1u
146   Операция — ++i
149 Цикл с условием — while (borrow && (i < x))
151   Записывает в borrow значение static_cast<double_limb_type>(pa[i]) - borrow
152   Записывает в pr[i] значение static_cast<limb_type>(borrow)
153   Записывает в borrow значение (borrow >> CppInt1::limb_bits) & 1u
154   Операция — ++i
157 Если ((x != i) && (pa != pr))
158   Вызывает std_constexpr::copy(pa + i, pa + x, pr + i)
159 Вызывает BOOST_MP_ASSERT(0 == borrow)
164 Вызывает result.normalize()
165 Вызывает result.sign(a.sign())
166 Если (swapped)
167   Вызывает result.negate()
```

<a id="sym-1700491"></a>

## boost::multiprecision::backends::add_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add_unsigned.hpp, строка 189 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::add_unsigned(CppInt1 & result,const CppInt2 & a,const CppInt3 & b)
```

AST с фрагментами · строки 189–262

```
191 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
192   Если (BOOST_MP_IS_CONST_EVALUATED(a.size()))
194     Вызывает add_unsigned_constexpr(result, a, b)
196   Фрагмент с неоднозначным синтаксисом — else
199 Объявляет — using std::swap;
202 Объявляет — std::size_t m(0), x(0);
203 Объявляет — std::size_t as = a.size();
204 Объявляет — std::size_t bs = b.size();
205 Вызывает minmax(as, bs, m, x)
206 Если (x == 1)
208   Объявляет — bool s = a.sign();
209   Записывает в result значение static_cast<double_limb_type>(*a.limbs()) + static_cast<double_limb_type>(*b.limbs())
210   Вызывает result.sign(s)
211   Завершает вызов без значения
213 Вызывает result.resize(x, x)
214 Объявляет — typename CppInt2::const_limb_pointer pa = a.limbs();
215 Объявляет — typename CppInt3::const_limb_pointer pb = b.limbs();
216 Объявляет — typename CppInt1::limb_pointer pr = result.limbs();
218 Если (as < bs)
219   Вызывает swap(pa, pb)
221 Объявляет — std::size_t i = 0;
222 Объявляет — unsigned char carry = 0;
223 Ветка препроцессора — #if defined(BOOST_MSVC) && !defined(BOOST_HAS_INT128) && defined(_M_X64)
228   Цикл — for (; i + 8 <= m; i += 8)
230     Записывает в carry значение _addcarry_u64(carry, *(unsigned long long*)(pa + i + 0), *(unsigned long long*)(pb + i + 0), (unsigned long long*)(pr + i))
231     Записывает в carry значение _addcarry_u64(carry, *(unsigned long long*)(pa + i + 2), *(unsigned long long*)(pb + i + 2), (unsigned long long*)(pr + i + 2))
232     Записывает в carry значение _addcarry_u64(carry, *(unsigned long long*)(pa + i + 4), *(unsigned long long*)(pb + i + 4), (unsigned long long*)(pr + i + 4))
233     Записывает в carry значение _addcarry_u64(carry, *(unsigned long long*)(pa + i + 6), *(unsigned long long*)(pb + i + 6), (unsigned long long*)(pr + i + 6))
235   Ветка препроцессора — #else
236     Цикл — for (; i + 4 <= m; i += 4)
238       Записывает в carry значение ::boost::multiprecision::detail::addcarry_limb(carry, pa[i + 0], pb[i + 0], pr + i)
239       Записывает в carry значение ::boost::multiprecision::detail::addcarry_limb(carry, pa[i + 1], pb[i + 1], pr + i + 1)
240       Записывает в carry значение ::boost::multiprecision::detail::addcarry_limb(carry, pa[i + 2], pb[i + 2], pr + i + 2)
241       Записывает в carry значение ::boost::multiprecision::detail::addcarry_limb(carry, pa[i + 3], pb[i + 3], pr + i + 3)
244 Цикл — for (; i < m; ++i)
245   Записывает в carry значение ::boost::multiprecision::detail::addcarry_limb(carry, pa[i], pb[i], pr + i)
246 Цикл — for (; i < x && carry; ++i) // We know carry is 1, so we just need to increment pa[i] (ie add a literal 1) and capture the carry
248   Записывает в carry значение ::boost::multiprecision::detail::addcarry_limb(0, pa[i], 1, pr + i)
249 Если (i == x && carry)
252   Вызывает result.resize(x + 1, x + 1)
253   Если (result.size() > x)
254     Записывает в result.limbs()[x] значение static_cast<limb_type>(1u)
256 Иначе
256   Если ((x != i) && (pa != pr))
258     Вызывает std_constexpr::copy(pa + i, pa + x, pr + i)
259 Вызывает result.normalize()
260 Вызывает result.sign(a.sign())
```

<a id="sym-1700492"></a>

## boost::multiprecision::backends::subtract_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add_unsigned.hpp, строка 265 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::subtract_unsigned(CppInt1 & result,const CppInt2 & a,const CppInt3 & b)
```

AST с фрагментами · строки 265–364

```
267 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
268   Если (BOOST_MP_IS_CONST_EVALUATED(a.size()))
270     Вызывает subtract_unsigned_constexpr(result, a, b)
272   Фрагмент с неоднозначным синтаксисом — else
275 Объявляет — using std::swap;
278 Объявляет — std::size_t m(0), x(0);
279 Вызывает minmax(a.size(), b.size(), m, x)
283 Если (x == 1)
285   Объявляет — bool s = a.sign();
286   Объявляет — limb_type al = *a.limbs();
287   Объявляет — limb_type bl = *b.limbs();
288   Если (bl > al)
290     Вызывает ::boost::multiprecision::std_constexpr::swap(al, bl)
291     Записывает в s значение !s
293   Записывает в result значение al - bl
294   Вызывает result.sign(s)
295   Завершает вызов без значения
299 Объявляет — int c = a.compare_unsigned(b);
301 Вызывает result.resize(x, x)
303 Объявляет — typename CppInt2::const_limb_pointer pa = a.limbs();
304 Объявляет — typename CppInt3::const_limb_pointer pb = b.limbs();
305 Объявляет — typename CppInt1::limb_pointer pr = result.limbs();
306 Объявляет — bool swapped = false;
307 Если (c < 0)
309   Вызывает swap(pa, pb)
310   Записывает в swapped значение true
312 Иначе
312   Если (c == 0)
314     Записывает в result значение static_cast<limb_type>(0)
315     Завершает вызов без значения
318 Объявляет — std::size_t i = 0;
319 Объявляет — unsigned char borrow = 0;
321 Ветка препроцессора — #if defined(BOOST_MSVC) && !defined(BOOST_HAS_INT128) && defined(_M_X64)
326   Цикл — for (; i + 8 <= m; i += 8)
328     Записывает в borrow значение _subborrow_u64(borrow, *reinterpret_cast<const unsigned long long*>(pa + i), *reinterpret_cast<const unsigned long long*>(pb + i), reinterpret_cast<unsigned long long*>(pr + i))
329     Записывает в borrow значение _subborrow_u64(borrow, *reinterpret_cast<const unsigned long long*>(pa + i + 2), *reinterpret_cast<const unsigned long long*>(pb + i + 2), reinterpret_cast<unsigned long long*>(pr + i + 2))
330     Записывает в borrow значение _subborrow_u64(borrow, *reinterpret_cast<const unsigned long long*>(pa + i + 4), *reinterpret_cast<const unsigned long long*>(pb + i + 4), reinterpret_cast<unsigned long long*>(pr + i + 4))
331     Записывает в borrow значение _subborrow_u64(borrow, *reinterpret_cast<const unsigned long long*>(pa + i + 6), *reinterpret_cast<const unsigned long long*>(pb + i + 6), reinterpret_cast<unsigned long long*>(pr + i + 6))
333   Ветка препроцессора — #else
334     Цикл — for(; i + 4 <= m; i += 4)
336       Записывает в borrow значение boost::multiprecision::detail::subborrow_limb(borrow, pa[i], pb[i], pr + i)
337       Записывает в borrow значение boost::multiprecision::detail::subborrow_limb(borrow, pa[i + 1], pb[i + 1], pr + i + 1)
338       Записывает в borrow значение boost::multiprecision::detail::subborrow_limb(borrow, pa[i + 2], pb[i + 2], pr + i + 2)
339       Записывает в borrow значение boost::multiprecision::detail::subborrow_limb(borrow, pa[i + 3], pb[i + 3], pr + i + 3)
342 Цикл — for (; i < m; ++i)
343   Записывает в borrow значение boost::multiprecision::detail::subborrow_limb(borrow, pa[i], pb[i], pr + i)
346 Цикл с условием — while (borrow && (i < x))
348   Записывает в borrow значение boost::multiprecision::detail::subborrow_limb(borrow, pa[i], 0, pr + i)
349   Операция — ++i
352 Если ((x != i) && (pa != pr))
353   Вызывает std_constexpr::copy(pa + i, pa + x, pr + i)
354 Вызывает BOOST_MP_ASSERT(0 == borrow)
359 Вызывает result.normalize()
360 Вызывает result.sign(a.sign())
361 Если (swapped)
362   Вызывает result.negate()
```

<a id="sym-1700493"></a>

## boost::multiprecision::backends::add_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add_unsigned.hpp, строка 369 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::add_unsigned(CppInt1 & result,const CppInt2 & a,const CppInt3 & b)
```

Передаёт управление add_unsigned_constexpr с аргументами result, a, b. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает add_unsigned_constexpr(result, a, b)
```

<a id="sym-1700494"></a>

## boost::multiprecision::backends::subtract_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/add_unsigned.hpp, строка 375 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::subtract_unsigned(CppInt1 & result,const CppInt2 & a,const CppInt3 & b)
```

Передаёт управление subtract_unsigned_constexpr с аргументами result, a, b. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает subtract_unsigned_constexpr(result, a, b)
```

<a id="sym-1700495"></a>

## boost::multiprecision::backends::is_valid_bitwise_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 26 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::is_valid_bitwise_op(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o,const std::integral_constant<int,checked> &)
```

AST · строки 26–32

```
30 Если (result.sign() || o.sign())
31   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Bitwise operations on negative values results in undefined behavior."))
```

<a id="sym-1700496"></a>

## boost::multiprecision::backends::is_valid_bitwise_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 35 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::is_valid_bitwise_op(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> &,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> &,const std::integral_constant<int,unchecked> &)
```

AST · строки 35–37

```
37 Пустое тело функции.
```

<a id="sym-1700497"></a>

## boost::multiprecision::backends::is_valid_bitwise_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 40 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::is_valid_bitwise_op(const cpp_int_backend<MinBits1,MaxBits1,signed_magnitude,Checked1,Allocator1> & result,const std::integral_constant<int,checked> &)
```

AST · строки 40–45

```
43 Если (result.sign())
44   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Bitwise operations on negative values results in undefined behavior."))
```

<a id="sym-1700498"></a>

## boost::multiprecision::backends::is_valid_bitwise_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 48 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::is_valid_bitwise_op(const cpp_int_backend<MinBits1,MaxBits1,unsigned_magnitude,Checked1,Allocator1> &,const std::integral_constant<int,checked> &)
```

AST · строки 48–49

```
49 Пустое тело функции.
```

<a id="sym-1700499"></a>

## boost::multiprecision::backends::is_valid_bitwise_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 52 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::is_valid_bitwise_op(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> &,const std::integral_constant<int,unchecked> &)
```

AST · строки 52–53

```
53 Пустое тело функции.
```

<a id="sym-1700500"></a>

## boost::multiprecision::backends::bitwise_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 56 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::bitwise_op(CppInt1 & result,const CppInt2 & o,Op op,const std::integral_constant<bool,true> &)
```

AST с фрагментами · строки 56–193

```
74 Фрагмент с неоднозначным синтаксисом — is_valid_bitwise_op(result, o, typename CppInt1::checked_type())
74 Операция — ;
78 Объявляет — std::size_t rs = result.size();
79 Объявляет — std::size_t os = o.size();
80 Объявляет — std::size_t m(0), x(0);
81 Вызывает minmax(rs, os, m, x)
82 Вызывает result.resize(x, x)
83 Объявляет — typename CppInt1::limb_pointer pr = result.limbs();
84 Объявляет — typename CppInt2::const_limb_pointer po = o.limbs();
85 Цикл — for (std::size_t i = rs; i < x; ++i)
86   Записывает в pr[i] значение 0
88 Объявляет — limb_type next_limb = 0;
90 Если (!result.sign())
92   Если (!o.sign())
94     Цикл — for (std::size_t i = 0; i < os; ++i)
95       Записывает в pr[i] значение op(pr[i], po[i])
96     Цикл — for (std::size_t i = os; i < x; ++i)
97       Записывает в pr[i] значение op(pr[i], limb_type(0))
99   Иначе
102     Объявляет — double_limb_type carry = 1;
103     Цикл — for (std::size_t i = 0; i < os; ++i)
105       Обновляет carry операцией += с static_cast<double_limb_type>(~po[i])
106       Записывает в pr[i] значение op(pr[i], static_cast<limb_type>(carry))
107       Обновляет carry операцией >>= с CppInt1::limb_bits
109     Цикл — for (std::size_t i = os; i < x; ++i)
111       Обновляет carry операцией += с static_cast<double_limb_type>(~limb_type(0))
112       Записывает в pr[i] значение op(pr[i], static_cast<limb_type>(carry))
113       Обновляет carry операцией >>= с CppInt1::limb_bits
116     Обновляет carry операцией += с static_cast<double_limb_type>(~limb_type(0))
117     Записывает в next_limb значение op(limb_type(0), static_cast<limb_type>(carry))
120 Иначе
122   Если (!o.sign())
125     Объявляет — double_limb_type carry = 1;
126     Цикл — for (std::size_t i = 0; i < os; ++i)
128       Обновляет carry операцией += с static_cast<double_limb_type>(~pr[i])
129       Записывает в pr[i] значение op(static_cast<limb_type>(carry), po[i])
130       Обновляет carry операцией >>= с CppInt1::limb_bits
132     Цикл — for (std::size_t i = os; i < x; ++i)
134       Обновляет carry операцией += с static_cast<double_limb_type>(~pr[i])
135       Записывает в pr[i] значение op(static_cast<limb_type>(carry), limb_type(0))
136       Обновляет carry операцией >>= с CppInt1::limb_bits
139     Обновляет carry операцией += с static_cast<double_limb_type>(~limb_type(0))
140     Записывает в next_limb значение op(static_cast<limb_type>(carry), limb_type(0))
142   Иначе
145     Объявляет — double_limb_type r_carry = 1;
146     Объявляет — double_limb_type o_carry = 1;
147     Цикл — for (std::size_t i = 0; i < os; ++i)
149       Обновляет r_carry операцией += с static_cast<double_limb_type>(~pr[i])
150       Обновляет o_carry операцией += с static_cast<double_limb_type>(~po[i])
151       Записывает в pr[i] значение op(static_cast<limb_type>(r_carry), static_cast<limb_type>(o_carry))
152       Обновляет r_carry операцией >>= с CppInt1::limb_bits
153       Обновляет o_carry операцией >>= с CppInt1::limb_bits
155     Цикл — for (std::size_t i = os; i < x; ++i)
157       Обновляет r_carry операцией += с static_cast<double_limb_type>(~pr[i])
158       Обновляет o_carry операцией += с static_cast<double_limb_type>(~limb_type(0))
159       Записывает в pr[i] значение op(static_cast<limb_type>(r_carry), static_cast<limb_type>(o_carry))
160       Обновляет r_carry операцией >>= с CppInt1::limb_bits
161       Обновляет o_carry операцией >>= с CppInt1::limb_bits
164     Обновляет r_carry операцией += с static_cast<double_limb_type>(~limb_type(0))
165     Обновляет o_carry операцией += с static_cast<double_limb_type>(~limb_type(0))
166     Записывает в next_limb значение op(static_cast<limb_type>(r_carry), static_cast<limb_type>(o_carry))
172 Если (static_cast<signed_limb_type>(next_limb) < 0)
174   Объявляет — double_limb_type carry = 1;
175   Цикл — for (std::size_t i = 0; i < x; ++i)
177     Обновляет carry операцией += с static_cast<double_limb_type>(~pr[i])
178     Записывает в pr[i] значение static_cast<limb_type>(carry)
179     Обновляет carry операцией >>= с CppInt1::limb_bits
181   Если (carry)
183     Вызывает result.resize(x + 1, x)
184     Если (result.size() > x)
185       Записывает в result.limbs()[x] значение static_cast<limb_type>(carry)
187   Вызывает result.sign(true)
189 Иначе
190   Вызывает result.sign(false)
192 Вызывает result.normalize()
```

<a id="sym-1700501"></a>

## boost::multiprecision::backends::bitwise_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 196 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::bitwise_op(CppInt1 & result,const CppInt2 & o,Op op,const std::integral_constant<bool,false> &)
```

AST · строки 196–222

```
206 Объявляет — std::size_t rs = result.size();
207 Объявляет — std::size_t os = o.size();
208 Объявляет — std::size_t m(0), x(0);
209 Вызывает minmax(rs, os, m, x)
210 Вызывает result.resize(x, x)
211 Объявляет — typename CppInt1::limb_pointer pr = result.limbs();
212 Объявляет — typename CppInt2::const_limb_pointer po = o.limbs();
213 Цикл — for (std::size_t i = rs; i < x; ++i)
214   Записывает в pr[i] значение 0
216 Цикл — for (std::size_t i = 0; i < os; ++i)
217   Записывает в pr[i] значение op(pr[i], po[i])
218 Цикл — for (std::size_t i = os; i < x; ++i)
219   Записывает в pr[i] значение op(pr[i], limb_type(0))
221 Вызывает result.normalize()
```

<a id="sym-1700502"></a>

## boost::multiprecision::backends::bit_and::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 226 · function

```
BOOST_MP_CXX14_CONSTEXPR limb_type boost::multiprecision::backends::bit_and::operator ()(limb_type a,limb_type b) const
```

AST · строки 226–226

```
226 Возвращает a & b
```

<a id="sym-1700503"></a>

## boost::multiprecision::backends::bit_or::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 230 · function

```
BOOST_MP_CXX14_CONSTEXPR limb_type boost::multiprecision::backends::bit_or::operator ()(limb_type a,limb_type b) const
```

AST · строки 230–230

```
230 Возвращает a | b
```

<a id="sym-1700504"></a>

## boost::multiprecision::backends::bit_xor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 234 · function

```
BOOST_MP_CXX14_CONSTEXPR limb_type boost::multiprecision::backends::bit_xor::operator ()(limb_type a,limb_type b) const
```

AST · строки 234–234

```
234 Возвращает a ^ b
```

<a id="sym-1700505"></a>

## boost::multiprecision::backends::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 239 · function

```
boost::multiprecision::backends::eval_bitwise_and(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST · строки 239–245

```
243 Вызывает bitwise_op(result, o, bit_and(), std::integral_constant<bool, std::numeric_limits<number<cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> > >::is_signed || std::numeric_limits<number<cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2> > >::is_signed > ())
```

<a id="sym-1700506"></a>

## boost::multiprecision::backends::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 249 · function

```
boost::multiprecision::backends::eval_bitwise_or(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST · строки 249–255

```
253 Вызывает bitwise_op(result, o, bit_or(), std::integral_constant<bool, std::numeric_limits<number<cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> > >::is_signed || std::numeric_limits<number<cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2> > >::is_signed > ())
```

<a id="sym-1700507"></a>

## boost::multiprecision::backends::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 259 · function

```
boost::multiprecision::backends::eval_bitwise_xor(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST · строки 259–265

```
263 Вызывает bitwise_op(result, o, bit_xor(), std::integral_constant<bool, std::numeric_limits<number<cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> > >::is_signed || std::numeric_limits<number<cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2> > >::is_signed > ())
```

<a id="sym-1700508"></a>

## boost::multiprecision::backends::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 271 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,unsigned_magnitude,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_bitwise_and(cpp_int_backend<MinBits1,MaxBits1,unsigned_magnitude,Checked1,Allocator1> & result,limb_type l)
```

AST · строки 271–277

```
275 Обновляет result.limbs()[0] операцией &= с l
276 Вызывает result.resize(1, 1)
```

<a id="sym-1700509"></a>

## boost::multiprecision::backends::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 281 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,unsigned_magnitude,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_bitwise_or(cpp_int_backend<MinBits1,MaxBits1,unsigned_magnitude,Checked1,Allocator1> & result,limb_type l)
```

AST · строки 281–286

```
285 Обновляет result.limbs()[0] операцией |= с l
```

<a id="sym-1700510"></a>

## boost::multiprecision::backends::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 290 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,unsigned_magnitude,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_bitwise_xor(cpp_int_backend<MinBits1,MaxBits1,unsigned_magnitude,Checked1,Allocator1> & result,limb_type l)
```

AST · строки 290–295

```
294 Обновляет result.limbs()[0] операцией ^= с l
```

<a id="sym-1700511"></a>

## boost::multiprecision::backends::eval_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 299 · function

```
boost::multiprecision::backends::eval_complement(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST · строки 299–308

```
303 Операция — static_assert(((Checked1 != checked) || (Checked2 != checked)), "Attempt to take the complement of a signed type results in undefined behavior.");
305 Записывает в result значение o
306 Вызывает eval_increment(result)
307 Вызывает result.negate()
```

<a id="sym-1700512"></a>

## boost::multiprecision::backends::eval_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 312 · function

```
boost::multiprecision::backends::eval_complement(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & o)
```

AST · строки 312–323

```
316 Объявляет — std::size_t os = o.size();
317 Вызывает result.resize(SIZE_MAX, os)
318 Цикл — for (std::size_t i = 0; i < os; ++i)
319   Записывает в result.limbs()[i] значение ~o.limbs()[i]
320 Цикл — for (std::size_t i = os; i < result.size(); ++i)
321   Записывает в result.limbs()[i] значение ~static_cast<limb_type>(0)
322 Вызывает result.normalize()
```

<a id="sym-1700513"></a>

## boost::multiprecision::backends::left_shift_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 326 · function

```
void boost::multiprecision::backends::left_shift_byte(Int & result,double_limb_type s)
```

AST · строки 326–354

```
328 Объявляет — limb_type offset = static_cast<limb_type>(s / Int::limb_bits);
329 Объявляет — limb_type shift = static_cast<limb_type>(s % Int::limb_bits);
330 Объявляет — std::size_t ors = result.size();
331 Если ((ors == 1) && (!*result.limbs()))
332   Завершает вызов без значения
333 Объявляет — std::size_t rs = ors;
334 Если (shift && (result.limbs()[ors - 1] >> (Int::limb_bits - shift)))
335   Операция — ++rs
336 Обновляет rs операцией += с offset
337 Вызывает result.resize(rs, rs)
338 Записывает в rs значение result.size()
340 Объявляет — typename Int::limb_pointer pr = result.limbs();
342 Если (rs != ors)
343   Записывает в pr[rs - 1] значение 0u
344 Объявляет — std::size_t bytes = static_cast<std::size_t>(s / CHAR_BIT);
345 Объявляет — std::size_t len = (std::min)(ors * sizeof(limb_type), rs * sizeof(limb_type) - bytes);
346 Если (bytes >= rs * sizeof(limb_type))
347   Записывает в result значение static_cast<limb_type>(0u)
348 Иначе
350   Объявляет — unsigned char* pc = reinterpret_cast<unsigned char*>(pr);
351   Вызывает std::memmove(pc + bytes, pc, len)
352   Вызывает std::memset(pc, 0, bytes)
```

<a id="sym-1700514"></a>

## boost::multiprecision::backends::left_shift_limb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 357 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::left_shift_limb(Int & result,double_limb_type s)
```

AST с фрагментами · строки 357–394

```
359 Объявляет — limb_type offset = static_cast<limb_type>(s / Int::limb_bits);
360 Объявляет — limb_type shift = static_cast<limb_type>(s % Int::limb_bits);
362 Объявляет — std::size_t ors = result.size();
363 Если ((ors == 1) && (!*result.limbs()))
364   Завершает вызов без значения
365 Объявляет — std::size_t rs = ors;
366 Если (shift && (result.limbs()[ors - 1] >> (Int::limb_bits - shift)))
367   Операция — ++rs
368 Обновляет rs операцией += с offset
369 Вызывает result.resize(rs, rs)
371 Объявляет — typename Int::limb_pointer pr = result.limbs();
373 Если (offset > rs)
376   Записывает в result значение static_cast<limb_type>(0)
377   Завершает вызов без значения
380 Объявляет — std::size_t i = rs - result.size();
381 Цикл — for (; i < ors; ++i)
382   Записывает в pr[rs - 1 - i] значение pr[ors - 1 - i]
383 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
384   Если (BOOST_MP_IS_CONST_EVALUATED(s))
386     Цикл — for (; i < rs; ++i)
387       Записывает в pr[rs - 1 - i] значение 0
389   Фрагмент с неоднозначным синтаксисом — else
392 Вызывает std::memset(pr, 0, (rs - i) * sizeof(*pr))
```

<a id="sym-1700515"></a>

## boost::multiprecision::backends::left_shift_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 397 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::left_shift_generic(Int & result,double_limb_type s)
```

AST с фрагментами · строки 397–460

```
399 Объявляет — limb_type offset = static_cast<limb_type>(s / Int::limb_bits);
400 Объявляет — limb_type shift = static_cast<limb_type>(s % Int::limb_bits);
402 Объявляет — std::size_t ors = result.size();
403 Если ((ors == 1) && (!*result.limbs()))
404   Завершает вызов без значения
405 Объявляет — std::size_t rs = ors;
406 Если (shift && (result.limbs()[ors - 1] >> (Int::limb_bits - shift)))
407   Операция — ++rs
408 Обновляет rs операцией += с offset
409 Вызывает result.resize(rs, rs)
410 Объявляет — bool truncated = result.size() != rs;
412 Объявляет — typename Int::limb_pointer pr = result.limbs();
414 Если (offset > rs)
417   Записывает в result значение static_cast<limb_type>(0)
418   Завершает вызов без значения
421 Объявляет — std::size_t i = rs - result.size();
423 Вызывает BOOST_MP_ASSERT(shift)
424 Если (!truncated)
426   Если (rs > ors + offset)
428     Записывает в pr[rs - 1 - i] значение pr[ors - 1 - i] >> (Int::limb_bits - shift)
429     Операция — --rs
431   Иначе
433     Записывает в pr[rs - 1 - i] значение pr[ors - 1 - i] << shift
434     Если (ors > 1)
435       Обновляет pr[rs - 1 - i] операцией |= с pr[ors - 2 - i] >> (Int::limb_bits - shift)
436     Операция — ++i
439 Цикл — for (; rs - i >= static_cast<std::size_t>(static_cast<std::size_t>(2u) + offset); ++i)
441   Записывает в pr[rs - 1 - i] значение pr[rs - 1 - i - offset] << shift
442   Обновляет pr[rs - 1 - i] операцией |= с pr[rs - 2 - i - offset] >> (Int::limb_bits - shift)
444 Если (rs - i >= static_cast<std::size_t>(static_cast<std::size_t>(1u) + offset))
446   Записывает в pr[rs - 1 - i] значение pr[rs - 1 - i - offset] << shift
447   Операция — ++i
449 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
450   Если (BOOST_MP_IS_CONST_EVALUATED(s))
452     Цикл — for (; i < rs; ++i)
453       Записывает в pr[rs - 1 - i] значение 0
455   Фрагмент с неоднозначным синтаксисом — else
458 Вызывает std::memset(pr, 0, (rs - i) * sizeof(*pr))
```

<a id="sym-1700516"></a>

## boost::multiprecision::backends::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 464 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_left_shift(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,double_limb_type s)
```

AST с фрагментами · строки 464–518

```
468 Фрагмент с неоднозначным синтаксисом — is_valid_bitwise_op(result, typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
468 Операция — ;
469 Если (!s)
470   Завершает вызов без значения
472 Ветка препроцессора — #if BOOST_MP_ENDIAN_LITTLE_BYTE && defined(BOOST_MP_USE_LIMB_SHIFT)
473   Объявляет — constexpr limb_type limb_shift_mask = cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits - 1;
474   Объявляет — constexpr limb_type byte_shift_mask = CHAR_BIT - 1;
476   Если ((s & limb_shift_mask) == 0)
478     Вызывает left_shift_limb(result, s)
480   Ветка препроцессора — #ifdef BOOST_MP_NO_CONSTEXPR_DETECTION
481     Объявляет — else if ((s & byte_shift_mask) == 0)
482     Ветка препроцессора — #else
483       Объявляет — else if (((s & byte_shift_mask) == 0) && !BOOST_MP_IS_CONST_EVALUATED(s))
486   Вызывает left_shift_byte(result, s)
488   Ветка препроцессора — #elif BOOST_MP_ENDIAN_LITTLE_BYTE
489     Объявляет — constexpr limb_type byte_shift_mask = CHAR_BIT - 1;
491     Ветка препроцессора — #ifdef BOOST_MP_NO_CONSTEXPR_DETECTION
492       Если ((s & byte_shift_mask) == 0)
492         Операция — 
493       Ветка препроцессора — #else
494         Объявляет — constexpr limb_type limb_shift_mask = cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits - 1;
495         Если (BOOST_MP_IS_CONST_EVALUATED(s) && ((s & limb_shift_mask) == 0))
496           Вызывает left_shift_limb(result, s)
497         Иначе
497           Если (((s & byte_shift_mask) == 0) && !BOOST_MP_IS_CONST_EVALUATED(s))
500             Вызывает left_shift_byte(result, s)
502         Операция — #else
503         Объявляет — constexpr limb_type limb_shift_mask = cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits - 1;
505         Если ((s & limb_shift_mask) == 0)
507           Вызывает left_shift_limb(result, s)
510     Вызывает else { left_shift_generic(result, s); } // // We may have shifted off the end and have leading zeros: // result.normalize()
```

<a id="sym-1700517"></a>

## boost::multiprecision::backends::right_shift_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 521 · function

```
void boost::multiprecision::backends::right_shift_byte(Int & result,double_limb_type s)
```

AST · строки 521–545

```
523 Объявляет — limb_type offset = static_cast<limb_type>(s / Int::limb_bits);
524 Вызывает BOOST_MP_ASSERT((s % CHAR_BIT) == 0)
525 Объявляет — std::size_t ors = result.size();
526 Объявляет — std::size_t rs = ors;
527 Если (offset >= rs)
529   Записывает в result значение limb_type(0)
530   Завершает вызов без значения
532 Обновляет rs операцией -= с offset
533 Объявляет — typename Int::limb_pointer pr = result.limbs();
534 Объявляет — unsigned char* pc = reinterpret_cast<unsigned char*>(pr);
535 Объявляет — limb_type shift = static_cast<limb_type>(s / CHAR_BIT);
536 Вызывает std::memmove(pc, pc + shift, ors * sizeof(pr[0]) - shift)
537 Записывает в shift значение (sizeof(limb_type) - shift % sizeof(limb_type)) * CHAR_BIT
538 Если (shift < Int::limb_bits)
540   Обновляет pr[ors - offset - 1] операцией &= с (static_cast<limb_type>(1u) << shift) - 1
541   Если (!pr[ors - offset - 1] && (rs > 1))
542     Операция — --rs
544 Вызывает result.resize(rs, rs)
```

<a id="sym-1700518"></a>

## boost::multiprecision::backends::right_shift_limb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 548 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::right_shift_limb(Int & result,double_limb_type s)
```

AST · строки 548–565

```
550 Объявляет — limb_type offset = static_cast<limb_type>(s / Int::limb_bits);
551 Вызывает BOOST_MP_ASSERT((s % Int::limb_bits) == 0)
552 Объявляет — std::size_t ors = result.size();
553 Объявляет — std::size_t rs = ors;
554 Если (offset >= rs)
556   Записывает в result значение limb_type(0)
557   Завершает вызов без значения
559 Обновляет rs операцией -= с offset
560 Объявляет — typename Int::limb_pointer pr = result.limbs();
561 Объявляет — std::size_t i = 0;
562 Цикл — for (; i < rs; ++i)
563   Записывает в pr[i] значение pr[i + offset]
564 Вызывает result.resize(rs, rs)
```

<a id="sym-1700519"></a>

## boost::multiprecision::backends::right_shift_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 568 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::right_shift_generic(Int & result,double_limb_type s)
```

AST · строки 568–600

```
570 Объявляет — limb_type offset = static_cast<limb_type>(s / Int::limb_bits);
571 Объявляет — limb_type shift = static_cast<limb_type>(s % Int::limb_bits);
572 Объявляет — std::size_t ors = result.size();
573 Объявляет — std::size_t rs = ors;
574 Если (offset >= rs)
576   Записывает в result значение limb_type(0)
577   Завершает вызов без значения
579 Обновляет rs операцией -= с offset
580 Объявляет — typename Int::limb_pointer pr = result.limbs();
581 Если ((pr[ors - 1] >> shift) == 0)
583   Если (--rs == 0)
585     Записывает в result значение limb_type(0)
586     Завершает вызов без значения
589 Объявляет — std::size_t i = 0;
592 Вызывает BOOST_MP_ASSERT(shift)
593 Цикл — for (; i + offset + 1 < ors; ++i)
595   Записывает в pr[i] значение pr[i + offset] >> shift
596   Обновляет pr[i] операцией |= с pr[i + offset + 1] << (Int::limb_bits - shift)
598 Записывает в pr[i] значение pr[i + offset] >> shift
599 Вызывает result.resize(rs, rs)
```

<a id="sym-1700520"></a>

## boost::multiprecision::backends::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 604 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,unsigned_magnitude,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_right_shift(cpp_int_backend<MinBits1,MaxBits1,unsigned_magnitude,Checked1,Allocator1> & result,double_limb_type s)
```

AST с фрагментами · строки 604–644

```
608 Фрагмент с неоднозначным синтаксисом — is_valid_bitwise_op(result, typename cpp_int_backend<MinBits1, MaxBits1, unsigned_magnitude, Checked1, Allocator1>::checked_type())
608 Операция — ;
609 Если (!s)
610   Завершает вызов без значения
612 Ветка препроцессора — #if BOOST_MP_ENDIAN_LITTLE_BYTE && defined(BOOST_MP_USE_LIMB_SHIFT)
613   Объявляет — constexpr limb_type limb_shift_mask = cpp_int_backend<MinBits1, MaxBits1, signed_magnitude, Checked1, Allocator1>::limb_bits - 1;
614   Объявляет — constexpr limb_type byte_shift_mask = CHAR_BIT - 1;
616   Если ((s & limb_shift_mask) == 0)
617     Вызывает right_shift_limb(result, s)
618   Ветка препроцессора — #ifdef BOOST_MP_NO_CONSTEXPR_DETECTION
619     Объявляет — else if ((s & byte_shift_mask) == 0)
620     Ветка препроцессора — #else
621       Объявляет — else if (((s & byte_shift_mask) == 0) && !BOOST_MP_IS_CONST_EVALUATED(s))
623   Вызывает right_shift_byte(result, s)
624   Ветка препроцессора — #elif BOOST_MP_ENDIAN_LITTLE_BYTE
625     Объявляет — constexpr limb_type byte_shift_mask = CHAR_BIT - 1;
627     Ветка препроцессора — #ifdef BOOST_MP_NO_CONSTEXPR_DETECTION
628       Если ((s & byte_shift_mask) == 0)
628         Операция — 
629       Ветка препроцессора — #else
630         Объявляет — constexpr limb_type limb_shift_mask = cpp_int_backend<MinBits1, MaxBits1, signed_magnitude, Checked1, Allocator1>::limb_bits - 1;
631         Если (BOOST_MP_IS_CONST_EVALUATED(s) && ((s & limb_shift_mask) == 0))
632           Вызывает right_shift_limb(result, s)
633         Иначе
633           Если (((s & byte_shift_mask) == 0) && !BOOST_MP_IS_CONST_EVALUATED(s))
633             Операция — 
635     Вызывает right_shift_byte(result, s)
636     Ветка препроцессора — #else
637       Объявляет — constexpr limb_type limb_shift_mask = cpp_int_backend<MinBits1, MaxBits1, signed_magnitude, Checked1, Allocator1>::limb_bits - 1;
639       Если ((s & limb_shift_mask) == 0)
640         Вызывает right_shift_limb(result, s)
642 Объявляет — else right_shift_generic(result, s);
```

<a id="sym-1700521"></a>

## boost::multiprecision::backends::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 647 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,signed_magnitude,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_right_shift(cpp_int_backend<MinBits1,MaxBits1,signed_magnitude,Checked1,Allocator1> & result,double_limb_type s)
```

AST с фрагментами · строки 647–693

```
651 Фрагмент с неоднозначным синтаксисом — is_valid_bitwise_op(result, typename cpp_int_backend<MinBits1, MaxBits1, signed_magnitude, Checked1, Allocator1>::checked_type())
651 Операция — ;
652 Если (!s)
653   Завершает вызов без значения
655 Объявляет — bool is_neg = result.sign();
656 Если (is_neg)
657   Вызывает eval_increment(result)
659 Ветка препроцессора — #if BOOST_MP_ENDIAN_LITTLE_BYTE && defined(BOOST_MP_USE_LIMB_SHIFT)
660   Объявляет — constexpr limb_type limb_shift_mask = cpp_int_backend<MinBits1, MaxBits1, signed_magnitude, Checked1, Allocator1>::limb_bits - 1;
661   Объявляет — constexpr limb_type byte_shift_mask = CHAR_BIT - 1;
663   Если ((s & limb_shift_mask) == 0)
664     Вызывает right_shift_limb(result, s)
665   Ветка препроцессора — #ifdef BOOST_MP_NO_CONSTEXPR_DETECTION
666     Объявляет — else if ((s & byte_shift_mask) == 0)
667     Ветка препроцессора — #else
668       Объявляет — else if (((s & byte_shift_mask) == 0) && !BOOST_MP_IS_CONST_EVALUATED(s))
670   Вызывает right_shift_byte(result, s)
671   Ветка препроцессора — #elif BOOST_MP_ENDIAN_LITTLE_BYTE
672     Объявляет — constexpr limb_type byte_shift_mask = CHAR_BIT - 1;
674     Ветка препроцессора — #ifdef BOOST_MP_NO_CONSTEXPR_DETECTION
675       Если ((s & byte_shift_mask) == 0)
675         Операция — 
676       Ветка препроцессора — #else
677         Объявляет — constexpr limb_type limb_shift_mask = cpp_int_backend<MinBits1, MaxBits1, signed_magnitude, Checked1, Allocator1>::limb_bits - 1;
678         Если (BOOST_MP_IS_CONST_EVALUATED(s) && ((s & limb_shift_mask) == 0))
679           Вызывает right_shift_limb(result, s)
680         Иначе
680           Если (((s & byte_shift_mask) == 0) && !BOOST_MP_IS_CONST_EVALUATED(s))
680             Операция — 
682     Вызывает right_shift_byte(result, s)
683     Ветка препроцессора — #else
684       Объявляет — constexpr limb_type limb_shift_mask = cpp_int_backend<MinBits1, MaxBits1, signed_magnitude, Checked1, Allocator1>::limb_bits - 1;
686       Если ((s & limb_shift_mask) == 0)
687         Вызывает right_shift_limb(result, s)
689 Объявляет — else right_shift_generic(result, s);
691 Если (is_neg)
692   Вызывает eval_decrement(result)
```

<a id="sym-1700522"></a>

## boost::multiprecision::backends::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 700 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_left_shift(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,T s)
```

AST с фрагментами · строки 700–705

```
702 Фрагмент с неоднозначным синтаксисом — is_valid_bitwise_op(result, typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
702 Операция — ;
703 Записывает в *result.limbs() значение detail::checked_left_shift(*result.limbs(), s, typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
704 Вызывает result.normalize()
```

<a id="sym-1700523"></a>

## boost::multiprecision::backends::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 709 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_right_shift(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,T s)
```

AST с фрагментами · строки 709–716

```
712 Фрагмент с неоднозначным синтаксисом — is_valid_bitwise_op(result, typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
712 Операция — ;
713 Записывает в *result.limbs() значение (static_cast<unsigned>(s) >= sizeof(*result.limbs()) * CHAR_BIT) ? 0 : (result.sign() ? ((--*result.limbs()) >> s) + 1 : *result.limbs() >> s)
714 Если (result.sign() && (*result.limbs() == 0))
715   Записывает в result значение static_cast<signed_limb_type>(-1)
```

<a id="sym-1700524"></a>

## boost::multiprecision::backends::eval_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 721 · function

```
boost::multiprecision::backends::eval_complement(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST · строки 721–740

```
725 Операция — static_assert(((Checked1 != checked) || (Checked2 != checked)), "Attempt to take the complement of a signed type results in undefined behavior.");
729 Если (o.sign())
731   Записывает в *result.limbs() значение *o.limbs() - 1
732   Вызывает result.sign(false)
734 Иначе
736   Записывает в *result.limbs() значение 1 + *o.limbs()
737   Вызывает result.sign(true)
739 Вызывает result.normalize()
```

<a id="sym-1700525"></a>

## boost::multiprecision::backends::eval_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 745 · function

```
boost::multiprecision::backends::eval_complement(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST · строки 745–751

```
749 Записывает в *result.limbs() значение ~*o.limbs()
750 Вызывает result.normalize()
```

<a id="sym-1700526"></a>

## boost::multiprecision::backends::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 756 · function

```
boost::multiprecision::backends::eval_bitwise_and(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST · строки 756–761

```
760 Обновляет *result.limbs() операцией &= с *o.limbs()
```

<a id="sym-1700527"></a>

## boost::multiprecision::backends::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 766 · function

```
boost::multiprecision::backends::eval_bitwise_and(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST с фрагментами · строки 766–794

```
770 Фрагмент с неоднозначным синтаксисом — is_valid_bitwise_op(result, o, typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
770 Операция — ;
772 Объявляет — using default_ops::eval_bit_test;
773 Объявляет — using default_ops::eval_increment;
775 Если (result.sign() || o.sign())
777   Объявляет — constexpr std::size_t m = detail::static_unsigned_max<detail::static_unsigned_max<MinBits1, MinBits2>::value, detail::static_unsigned_max<MaxBits1, MaxBits2>::value>::value;
778   Объявляет — cpp_int_backend<m + 1, m + 1, unsigned_magnitude, unchecked, void> t1(result);
779   Объявляет — cpp_int_backend<m + 1, m + 1, unsigned_magnitude, unchecked, void> t2(o);
780   Вызывает eval_bitwise_and(t1, t2)
781   Объявляет — bool s = eval_bit_test(t1, m + 1);
782   Если (s)
784     Вызывает eval_complement(t1, t1)
785     Вызывает eval_increment(t1)
787   Записывает в result значение t1
788   Вызывает result.sign(s)
790 Иначе
792   Обновляет *result.limbs() операцией &= с *o.limbs()
```

<a id="sym-1700528"></a>

## boost::multiprecision::backends::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 799 · function

```
boost::multiprecision::backends::eval_bitwise_or(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST · строки 799–804

```
803 Обновляет *result.limbs() операцией |= с *o.limbs()
```

<a id="sym-1700529"></a>

## boost::multiprecision::backends::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 809 · function

```
boost::multiprecision::backends::eval_bitwise_or(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST с фрагментами · строки 809–838

```
813 Фрагмент с неоднозначным синтаксисом — is_valid_bitwise_op(result, o, typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
813 Операция — ;
815 Объявляет — using default_ops::eval_bit_test;
816 Объявляет — using default_ops::eval_increment;
818 Если (result.sign() || o.sign())
820   Объявляет — constexpr std::size_t m = detail::static_unsigned_max<detail::static_unsigned_max<MinBits1, MinBits2>::value, detail::static_unsigned_max<MaxBits1, MaxBits2>::value>::value;
821   Объявляет — cpp_int_backend<m + 1, m + 1, unsigned_magnitude, unchecked, void> t1(result);
822   Объявляет — cpp_int_backend<m + 1, m + 1, unsigned_magnitude, unchecked, void> t2(o);
823   Вызывает eval_bitwise_or(t1, t2)
824   Объявляет — bool s = eval_bit_test(t1, m + 1);
825   Если (s)
827     Вызывает eval_complement(t1, t1)
828     Вызывает eval_increment(t1)
830   Записывает в result значение t1
831   Вызывает result.sign(s)
833 Иначе
835   Обновляет *result.limbs() операцией |= с *o.limbs()
836   Вызывает result.normalize()
```

<a id="sym-1700530"></a>

## boost::multiprecision::backends::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 843 · function

```
boost::multiprecision::backends::eval_bitwise_xor(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST · строки 843–848

```
847 Обновляет *result.limbs() операцией ^= с *o.limbs()
```

<a id="sym-1700531"></a>

## boost::multiprecision::backends::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/bitwise.hpp, строка 853 · function

```
boost::multiprecision::backends::eval_bitwise_xor(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & o)
```

AST с фрагментами · строки 853–881

```
857 Фрагмент с неоднозначным синтаксисом — is_valid_bitwise_op(result, o, typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
857 Операция — ;
859 Объявляет — using default_ops::eval_bit_test;
860 Объявляет — using default_ops::eval_increment;
862 Если (result.sign() || o.sign())
864   Объявляет — constexpr std::size_t m = detail::static_unsigned_max<detail::static_unsigned_max<MinBits1, MinBits2>::value, detail::static_unsigned_max<MaxBits1, MaxBits2>::value>::value;
865   Объявляет — cpp_int_backend<m + 1, m + 1, unsigned_magnitude, unchecked, void> t1(result);
866   Объявляет — cpp_int_backend<m + 1, m + 1, unsigned_magnitude, unchecked, void> t2(o);
867   Вызывает eval_bitwise_xor(t1, t2)
868   Объявляет — bool s = eval_bit_test(t1, m + 1);
869   Если (s)
871     Вызывает eval_complement(t1, t1)
872     Вызывает eval_increment(t1)
874   Записывает в result значение t1
875   Вызывает result.sign(s)
877 Иначе
879   Обновляет *result.limbs() операцией ^= с *o.limbs()
```

<a id="sym-1700532"></a>

## boost::multiprecision::backends::detail::type_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 25 · function

```
T boost::multiprecision::backends::detail::type_max()
```

AST с фрагментами · строки 25–33

```
27 Фрагмент с неоднозначным синтаксисом — return
28 Ветка препроцессора — #ifdef BOOST_HAS_INT128
29   Операция — std::is_same<T, boost::multiprecision::int128_type>::value ? INT128_MAX : std::is_same<T, boost::multiprecision::uint128_type>::value ? UINT128_MAX : #endif (std::numeric_limits<T>::max)()
```

<a id="sym-1700533"></a>

## boost::multiprecision::backends::detail::type_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 36 · function

```
T boost::multiprecision::backends::detail::type_min()
```

AST с фрагментами · строки 36–44

```
38 Фрагмент с неоднозначным синтаксисом — return
39 Ветка препроцессора — #ifdef BOOST_HAS_INT128
40   Операция — std::is_same<T, boost::multiprecision::int128_type>::value ? INT128_MIN : std::is_same<T, boost::multiprecision::uint128_type>::value ? T(0) : #endif (std::numeric_limits<T>::min)()
```

<a id="sym-1700534"></a>

## boost::multiprecision::backends::detail::raise_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 46 · function

```
void boost::multiprecision::backends::detail::raise_overflow(std::string op)
```

AST · строки 46–49

```
48 Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("overflow in " + op))
```

<a id="sym-1700535"></a>

## boost::multiprecision::backends::detail::raise_add_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 50 · function

```
void boost::multiprecision::backends::detail::raise_add_overflow()
```

Передаёт управление raise_overflow с аргументами "addition". Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает raise_overflow("addition")
```

<a id="sym-1700536"></a>

## boost::multiprecision::backends::detail::raise_subtract_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 54 · function

```
void boost::multiprecision::backends::detail::raise_subtract_overflow()
```

AST · строки 54–57

```
56 Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Subtraction resulted in a negative value, but the type is unsigned"))
```

<a id="sym-1700537"></a>

## boost::multiprecision::backends::detail::raise_mul_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 58 · function

```
void boost::multiprecision::backends::detail::raise_mul_overflow()
```

Передаёт управление raise_overflow с аргументами "multiplication". Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает raise_overflow("multiplication")
```

<a id="sym-1700538"></a>

## boost::multiprecision::backends::detail::raise_div_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 62 · function

```
void boost::multiprecision::backends::detail::raise_div_overflow()
```

Передаёт управление raise_overflow с аргументами "division". Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает raise_overflow("division")
```

<a id="sym-1700539"></a>

## boost::multiprecision::backends::detail::checked_add_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 68 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_add_imp(A a,A b,const std::integral_constant<bool,true> &)
```

AST · строки 68–81

```
70 Если (a > 0)
72   Если ((b > 0) && ((type_max<A>() - b) < a))
73     Вызывает raise_add_overflow()
75 Иначе
77   Если ((b < 0) && ((type_min<A>() - b) > a))
78     Вызывает raise_add_overflow()
80 Возвращает a + b
```

<a id="sym-1700540"></a>

## boost::multiprecision::backends::detail::checked_add_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 83 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_add_imp(A a,A b,const std::integral_constant<bool,false> &)
```

AST · строки 83–88

```
85 Если ((type_max<A>() - b) < a)
86   Вызывает raise_add_overflow()
87 Возвращает a + b
```

<a id="sym-1700541"></a>

## boost::multiprecision::backends::detail::checked_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 90 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_add(A a,A b,const std::integral_constant<int,checked> &)
```

AST · строки 90–93

```
92 Возвращает checked_add_imp(a, b, std::integral_constant<bool, boost::multiprecision::detail::is_signed<A>::value && boost::multiprecision::detail::is_integral<A>::value > ())
```

<a id="sym-1700542"></a>

## boost::multiprecision::backends::detail::checked_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 95 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_add(A a,A b,const std::integral_constant<int,unchecked> &)
```

AST · строки 95–98

```
97 Возвращает a + b
```

<a id="sym-1700543"></a>

## boost::multiprecision::backends::detail::checked_subtract_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 101 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_subtract_imp(A a,A b,const std::integral_constant<bool,true> &)
```

AST · строки 101–114

```
103 Если (a > 0)
105   Если ((b < 0) && ((type_max<A>() + b) < a))
106     Вызывает raise_subtract_overflow()
108 Иначе
110   Если ((b > 0) && ((type_min<A>() + b) > a))
111     Вызывает raise_subtract_overflow()
113 Возвращает a - b
```

<a id="sym-1700544"></a>

## boost::multiprecision::backends::detail::checked_subtract_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 116 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_subtract_imp(A a,A b,const std::integral_constant<bool,false> &)
```

AST · строки 116–121

```
118 Если (a < b)
119   Вызывает raise_subtract_overflow()
120 Возвращает a - b
```

<a id="sym-1700545"></a>

## boost::multiprecision::backends::detail::checked_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 123 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_subtract(A a,A b,const std::integral_constant<int,checked> &)
```

AST · строки 123–126

```
125 Возвращает checked_subtract_imp(a, b, std::integral_constant<bool, boost::multiprecision::detail::is_signed<A>::value && boost::multiprecision::detail::is_integral<A>::value>())
```

<a id="sym-1700546"></a>

## boost::multiprecision::backends::detail::checked_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 128 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_subtract(A a,A b,const std::integral_constant<int,unchecked> &)
```

AST · строки 128–131

```
130 Возвращает a - b
```

<a id="sym-1700547"></a>

## boost::multiprecision::backends::detail::checked_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 134 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_multiply(A a,A b,const std::integral_constant<int,checked> &)
```

AST с фрагментами · строки 134–140

```
136 Объявляет — BOOST_MP_USING_ABS if (a && (type_max<A>() / abs(a) < abs(b)))
138 Вызывает raise_mul_overflow()
139 Возвращает a * b
```

<a id="sym-1700548"></a>

## boost::multiprecision::backends::detail::checked_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 142 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_multiply(A a,A b,const std::integral_constant<int,unchecked> &)
```

AST · строки 142–145

```
144 Возвращает a * b
```

<a id="sym-1700549"></a>

## boost::multiprecision::backends::detail::checked_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 148 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_divide(A a,A b,const std::integral_constant<int,checked> &)
```

AST · строки 148–153

```
150 Если (b == 0)
151   Вызывает raise_div_overflow()
152 Возвращает a / b
```

<a id="sym-1700550"></a>

## boost::multiprecision::backends::detail::checked_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 155 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_divide(A a,A b,const std::integral_constant<int,unchecked> &)
```

AST · строки 155–158

```
157 Возвращает a / b
```

<a id="sym-1700551"></a>

## boost::multiprecision::backends::detail::checked_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 161 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_left_shift(A a,unsigned long long shift,const std::integral_constant<int,checked> &)
```

AST · строки 161–169

```
163 Если (a && shift)
165   Если ((shift > sizeof(A) * CHAR_BIT) || (a >> (sizeof(A) * CHAR_BIT - shift)))
166     Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Shift out of range"))
168 Возвращает a << shift
```

<a id="sym-1700552"></a>

## boost::multiprecision::backends::detail::checked_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/checked.hpp, строка 171 · function

```
BOOST_MP_CXX14_CONSTEXPR A boost::multiprecision::backends::detail::checked_left_shift(A a,unsigned long long shift,const std::integral_constant<int,unchecked> &)
```

AST · строки 171–174

```
173 Возвращает (shift >= sizeof(A) * CHAR_BIT) ? 0 : a << shift
```

<a id="sym-1700553"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 27 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator> & a,const cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator> & b)
```

AST · строки 27–30

```
29 Возвращает (a.sign() == b.sign()) && (a.size() == b.size()) && std_constexpr::equal(a.limbs(), a.limbs() + a.size(), b.limbs())
```

<a id="sym-1700554"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 35 · function

```
boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & b)
```

AST · строки 35–38

```
37 Возвращает (a.sign() == b.sign()) && (a.size() == b.size()) && std_constexpr::equal(a.limbs(), a.limbs() + a.size(), b.limbs())
```

<a id="sym-1700555"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 43 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator> & a,limb_type b)
```

AST · строки 43–46

```
45 Возвращает (a.sign() == false) && (a.size() == 1) && (*a.limbs() == b)
```

<a id="sym-1700556"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 51 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator> & a,signed_limb_type b)
```

AST · строки 51–54

```
53 Возвращает (a.sign() == (b < 0)) && (a.size() == 1) && (*a.limbs() == boost::multiprecision::detail::unsigned_abs(b))
```

<a id="sym-1700557"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 59 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator> & a,limb_type b)
```

AST · строки 59–62

```
61 Возвращает (a.size() == 1) && (*a.limbs() == b)
```

<a id="sym-1700558"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 67 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator> & a,signed_limb_type b)
```

AST · строки 67–70

```
69 Возвращает (b < 0) ? eval_eq(a, cpp_int_backend<MinBits, MaxBits, unsigned_magnitude, Checked, Allocator>(b)) : eval_eq(a, static_cast<limb_type>(b))
```

<a id="sym-1700559"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 76 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_lt(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator> & a,limb_type b)
```

AST · строки 76–83

```
78 Если (a.sign())
79   Возвращает true
80 Если (a.size() > 1)
81   Возвращает false
82 Возвращает *a.limbs() < b
```

<a id="sym-1700560"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 88 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_lt(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator> & a,signed_limb_type b)
```

AST · строки 88–104

```
90 Если ((b == 0) || (a.sign() != (b < 0)))
91   Возвращает a.sign()
92 Если (a.sign())
94   Если (a.size() > 1)
95     Возвращает true
96   Возвращает *a.limbs() > boost::multiprecision::detail::unsigned_abs(b)
98 Иначе
100   Если (a.size() > 1)
101     Возвращает false
102   Возвращает *a.limbs() < boost::multiprecision::detail::unsigned_abs(b)
```

<a id="sym-1700561"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 110 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_lt(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator> & a,limb_type b)
```

AST · строки 110–115

```
112 Если (a.size() > 1)
113   Возвращает false
114 Возвращает *a.limbs() < b
```

<a id="sym-1700562"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 120 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_lt(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator> & a,signed_limb_type b)
```

AST · строки 120–123

```
122 Возвращает (b < 0) ? a.compare(b) < 0 : eval_lt(a, static_cast<limb_type>(b))
```

<a id="sym-1700563"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 129 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_gt(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator> & a,limb_type b)
```

AST · строки 129–136

```
131 Если (a.sign())
132   Возвращает false
133 Если (a.size() > 1)
134   Возвращает true
135 Возвращает *a.limbs() > b
```

<a id="sym-1700564"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 141 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_gt(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator> & a,signed_limb_type b)
```

AST · строки 141–159

```
143 Если (b == 0)
144   Возвращает !a.sign() && ((a.size() > 1) || *a.limbs())
145 Если (a.sign() != (b < 0))
146   Возвращает !a.sign()
147 Если (a.sign())
149   Если (a.size() > 1)
150     Возвращает false
151   Возвращает *a.limbs() < boost::multiprecision::detail::unsigned_abs(b)
153 Иначе
155   Если (a.size() > 1)
156     Возвращает true
157   Возвращает *a.limbs() > boost::multiprecision::detail::unsigned_abs(b)
```

<a id="sym-1700565"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 165 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_gt(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator> & a,limb_type b)
```

AST · строки 165–170

```
167 Если (a.size() > 1)
168   Возвращает true
169 Возвращает *a.limbs() > b
```

<a id="sym-1700566"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 175 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator>>::value,bool>::type boost::multiprecision::backends::eval_gt(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,Allocator> & a,signed_limb_type b)
```

AST · строки 175–178

```
177 Возвращает (b < 0) ? a.compare(b) > 0 : eval_gt(a, static_cast<limb_type>(b))
```

<a id="sym-1700567"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 186 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void>>::value,bool>::value boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & a,const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & b)
```

AST · строки 186–189

```
188 Возвращает (a.sign() == b.sign()) && (*a.limbs() == *b.limbs())
```

<a id="sym-1700568"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 194 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void>>::value,bool>::value boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & a,const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & b)
```

AST · строки 194–197

```
196 Возвращает *a.limbs() == *b.limbs()
```

<a id="sym-1700569"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 202 · function

```
boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & a,U b)
```

AST · строки 202–205

```
204 Возвращает !a.sign() && (*a.limbs() == b)
```

<a id="sym-1700570"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 210 · function

```
boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & a,S b)
```

AST · строки 210–213

```
212 Возвращает (a.sign() == (b < 0)) && (*a.limbs() == boost::multiprecision::detail::unsigned_abs(b))
```

<a id="sym-1700571"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 218 · function

```
boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & a,U b)
```

AST · строки 218–221

```
220 Возвращает *a.limbs() == b
```

<a id="sym-1700572"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 226 · function

```
boost::multiprecision::backends::eval_eq(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & a,S b)
```

AST · строки 226–238

```
228 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<S>::type;
229 Если (b < 0)
231   Объявляет — cpp_int_backend<MinBits, MaxBits, unsigned_magnitude, Checked, void> t(b);
232   Возвращает *a.limbs() == *t.limbs()
234 Иначе
236   Возвращает *a.limbs() == static_cast<ui_type>(b)
```

<a id="sym-1700573"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 244 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void>>::value,bool>::type boost::multiprecision::backends::eval_lt(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & a,const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & b)
```

AST · строки 244–249

```
246 Если (a.sign() != b.sign())
247   Возвращает a.sign()
248 Возвращает a.sign() ? *a.limbs() > *b.limbs() : *a.limbs() < *b.limbs()
```

<a id="sym-1700574"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 254 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void>>::value,bool>::type boost::multiprecision::backends::eval_lt(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & a,const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & b)
```

AST · строки 254–257

```
256 Возвращает *a.limbs() < *b.limbs()
```

<a id="sym-1700575"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 262 · function

```
boost::multiprecision::backends::eval_lt(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & a,U b)
```

AST · строки 262–267

```
264 Если (a.sign())
265   Возвращает true
266 Возвращает *a.limbs() < b
```

<a id="sym-1700576"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 272 · function

```
boost::multiprecision::backends::eval_lt(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & a,S b)
```

AST · строки 272–277

```
274 Если (a.sign() != (b < 0))
275   Возвращает a.sign()
276 Возвращает a.sign() ? (*a.limbs() > boost::multiprecision::detail::unsigned_abs(b)) : (*a.limbs() < boost::multiprecision::detail::unsigned_abs(b))
```

<a id="sym-1700577"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 282 · function

```
boost::multiprecision::backends::eval_lt(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & a,U b)
```

AST · строки 282–285

```
284 Возвращает *a.limbs() < b
```

<a id="sym-1700578"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 290 · function

```
boost::multiprecision::backends::eval_lt(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & a,S b)
```

AST · строки 290–302

```
292 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<S>::type;
293 Если (b < 0)
295   Объявляет — cpp_int_backend<MinBits, MaxBits, unsigned_magnitude, Checked, void> t(b);
296   Возвращает *a.limbs() < *t.limbs()
298 Иначе
300   Возвращает *a.limbs() < static_cast<ui_type>(b)
```

<a id="sym-1700579"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 308 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void>>::value,bool>::type boost::multiprecision::backends::eval_gt(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & a,const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & b)
```

AST · строки 308–313

```
310 Если (a.sign() != b.sign())
311   Возвращает !a.sign()
312 Возвращает a.sign() ? *a.limbs() < *b.limbs() : *a.limbs() > *b.limbs()
```

<a id="sym-1700580"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 318 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void>>::value,bool>::type boost::multiprecision::backends::eval_gt(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & a,const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & b)
```

AST · строки 318–321

```
320 Возвращает *a.limbs() > *b.limbs()
```

<a id="sym-1700581"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 326 · function

```
boost::multiprecision::backends::eval_gt(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & a,U b)
```

AST · строки 326–331

```
328 Если (a.sign())
329   Возвращает false
330 Возвращает *a.limbs() > b
```

<a id="sym-1700582"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 336 · function

```
boost::multiprecision::backends::eval_gt(const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,void> & a,S b)
```

AST · строки 336–341

```
338 Если (a.sign() != (b < 0))
339   Возвращает !a.sign()
340 Возвращает a.sign() ? (*a.limbs() < boost::multiprecision::detail::unsigned_abs(b)) : (*a.limbs() > boost::multiprecision::detail::unsigned_abs(b))
```

<a id="sym-1700583"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 346 · function

```
boost::multiprecision::backends::eval_gt(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & a,U b)
```

AST · строки 346–349

```
348 Возвращает *a.limbs() > b
```

<a id="sym-1700584"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/comparison.hpp, строка 354 · function

```
boost::multiprecision::backends::eval_gt(const cpp_int_backend<MinBits,MaxBits,unsigned_magnitude,Checked,void> & a,S b)
```

AST · строки 354–366

```
356 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<S>::type;
357 Если (b < 0)
359   Объявляет — cpp_int_backend<MinBits, MaxBits, unsigned_magnitude, Checked, void> t(b);
360   Возвращает *a.limbs() > *t.limbs()
362 Иначе
364   Возвращает *a.limbs() > static_cast<ui_type>(b)
```

<a id="sym-1700585"></a>

## boost::multiprecision::block_multiplier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/cpp_int_config.hpp, строка 113 · function

```
BOOST_MP_CXX14_CONSTEXPR limb_type boost::multiprecision::block_multiplier(std::size_t count)
```

AST · строки 113–118

```
115 Объявляет — constexpr limb_type values[digits_per_block_10] = {10, 100, 1000, 10000, 100000, 1000000, 10000000, 100000000, 1000000000, 10000000000, 100000000000, 1000000000000, 10000000000000, 100000000000000, 1000000000000000, 10000000000000000, 100000000000000000, 1000000000000000000};
116 Вызывает BOOST_MP_ASSERT(count < digits_per_block_10)
117 Возвращает values[count]
```

<a id="sym-1700586"></a>

## boost::multiprecision::block_multiplier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/cpp_int_config.hpp, строка 132 · function

```
limb_type boost::multiprecision::block_multiplier(std::size_t count)
```

AST · строки 132–137

```
134 Объявляет — constexpr limb_type values[digits_per_block_10] = {10, 100, 1000, 10000, 100000, 1000000, 10000000, 100000000, 1000000000};
135 Вызывает BOOST_MP_ASSERT(count < digits_per_block_10)
136 Возвращает values[count]
```

<a id="sym-1700587"></a>

## boost::multiprecision::minmax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/cpp_int_config.hpp, строка 144 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::minmax(const T & a,const T & b,T & aa,T & bb)
```

AST · строки 144–156

```
146 Если (a < b)
148   Записывает в aa значение a
149   Записывает в bb значение b
151 Иначе
153   Записывает в aa значение b
154   Записывает в bb значение a
```

<a id="sym-1700588"></a>

## boost::multiprecision::backends::divide_unsigned_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 17 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::divide_unsigned_helper(CppInt1 * result,const CppInt2 & x,const CppInt3 & y,CppInt1 & r)
```

AST с фрагментами · строки 17–313

```
23 Если (((void*)result == (void*)&x) || ((void*)&r == (void*)&x))
25   Объявляет — CppInt2 t(x);
26   Вызывает divide_unsigned_helper(result, t, y, r)
27   Завершает вызов без значения
29 Если (((void*)result == (void*)&y) || ((void*)&r == (void*)&y))
31   Объявляет — CppInt3 t(y);
32   Вызывает divide_unsigned_helper(result, x, t, r)
33   Завершает вызов без значения
54 Объявляет — using default_ops::eval_subtract;
56 Если (result == &r)
58   Объявляет — CppInt1 rem;
59   Вызывает divide_unsigned_helper(result, x, y, rem)
60   Записывает в r значение rem
61   Завершает вызов без значения
67 Объявляет — std::size_t y_order = y.size() - 1;
69 Если (y_order == 0)
76   Вызывает divide_unsigned_helper(result, x, y.limbs()[y_order], r)
77   Завершает вызов без значения
80 Объявляет — typename CppInt2::const_limb_pointer px = x.limbs();
81 Объявляет — typename CppInt3::const_limb_pointer py = y.limbs();
83 Объявляет — std::size_t r_order = x.size() - 1;
84 Если ((r_order == 0) && (*px == 0))
87   Записывает в r значение x
88   Если (result)
89     Записывает в *result значение x
90   Завершает вызов без значения
93 Записывает в r значение x
94 Вызывает r.sign(false)
95 Если (result)
96   Записывает в *result значение static_cast<limb_type>(0u)
102 Если (r_order <= y_order)
104   Если ((r_order < y_order) || (r.compare_unsigned(y) < 0))
106     Завершает вызов без значения
110 Объявляет — CppInt1 t;
111 Объявляет — bool r_neg = false;
116 Если (r_order == 0)
118   Если (result)
120     Записывает в *result значение px[0] / py[0]
122   Записывает в r значение px[0] % py[0]
123   Завершает вызов без значения
125 Иначе
125   Если (r_order == 1)
127     Объявляет — double_limb_type a = (static_cast<double_limb_type>(px[1]) << CppInt1::limb_bits) | px[0];
128     Объявляет — double_limb_type b = y_order ? (static_cast<double_limb_type>(py[1]) << CppInt1::limb_bits) | py[0] : py[0];
130     Если (result)
132       Записывает в *result значение a / b
134     Записывает в r значение a % b
135     Завершает вызов без значения
140 Если (result)
141   Вызывает result->resize(1 + r_order - y_order, 1 + r_order - y_order)
142 Объявляет — typename CppInt1::const_limb_pointer prem = r.limbs();
144 Объявляет — typename CppInt1::limb_pointer pr = typename CppInt1::limb_pointer();
145 Если (result)
147   Записывает в pr значение result->limbs()
148   Цикл — for (std::size_t i = 1; i < 1 + r_order - y_order; ++i)
149     Записывает в pr[i] значение 0
151 Объявляет — bool first_pass = true;
153 Тело цикла — do
158   Объявляет — limb_type guess = 1;
159   Если ((prem[r_order] <= py[y_order]) && (r_order > 0))
161     Объявляет — double_limb_type a = (static_cast<double_limb_type>(prem[r_order]) << CppInt1::limb_bits) | prem[r_order - 1];
162     Объявляет — double_limb_type b = py[y_order];
163     Объявляет — double_limb_type v = a / b;
164     Если (v <= CppInt1::max_limb_value)
166       Записывает в guess значение static_cast<limb_type>(v)
167       Операция — --r_order
170   Иначе
170     Если (r_order == 0)
172       Записывает в guess значение prem[0] / py[y_order]
174     Иначе
176       Объявляет — double_limb_type a = (static_cast<double_limb_type>(prem[r_order]) << CppInt1::limb_bits) | prem[r_order - 1];
177       Объявляет — double_limb_type b = (y_order > 0) ? (static_cast<double_limb_type>(py[y_order]) << CppInt1::limb_bits) | py[y_order - 1] : (static_cast<double_limb_type>(py[y_order]) << CppInt1::limb_bits);
178       Вызывает BOOST_MP_ASSERT(b)
179       Объявляет — double_limb_type v = a / b;
180       Записывает в guess значение static_cast<limb_type>(v)
182   Вызывает BOOST_MP_ASSERT(guess)
186   Объявляет — std::size_t shift = r_order - y_order;
187   Если (result)
189     Если (r_neg)
191       Если (pr[shift] > guess)
192         Обновляет pr[shift] операцией -= с guess
193       Иначе
195         Вызывает t.resize(shift + 1, shift + 1)
196         Записывает в t.limbs()[shift] значение guess
197         Цикл — for (std::size_t i = 0; i < shift; ++i)
198           Записывает в t.limbs()[i] значение 0
199         Вызывает eval_subtract(*result, t)
202     Иначе
202       Если (CppInt1::max_limb_value - pr[shift] > guess)
203         Обновляет pr[shift] операцией += с guess
204       Иначе
206         Вызывает t.resize(shift + 1, shift + 1)
207         Записывает в t.limbs()[shift] значение guess
208         Цикл — for (std::size_t i = 0; i < shift; ++i)
209           Записывает в t.limbs()[i] значение 0
210         Вызывает eval_add(*result, t)
217   Объявляет — double_limb_type carry = 0;
218   Вызывает t.resize(y.size() + shift + 1, y.size() + shift)
219   Объявляет — bool truncated_t = (t.size() != y.size() + shift + 1);
220   Объявляет — typename CppInt1::limb_pointer pt = t.limbs();
221   Цикл — for (std::size_t i = 0; i < shift; ++i)
222     Записывает в pt[i] значение 0
223   Цикл — for (std::size_t i = 0; i < y.size(); ++i)
225     Обновляет carry операцией += с static_cast<double_limb_type>(py[i]) * static_cast<double_limb_type>(guess)
226     Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
227       Записывает в pt[i + shift] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
228       Ветка препроцессора — #else
229         Записывает в pt[i + shift] значение static_cast<limb_type>(carry)
231     Обновляет carry операцией >>= с CppInt1::limb_bits
233   Если (carry && !truncated_t)
235     Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
236       Записывает в pt[t.size() - 1] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
237       Ветка препроцессора — #else
238         Записывает в pt[t.size() - 1] значение static_cast<limb_type>(carry)
241   Иначе
241     Если (!truncated_t)
243       Вызывает t.resize(t.size() - 1, t.size() - 1)
249   Если (truncated_t && carry)
256     Цикл — for (std::size_t i = 0; i <= r_order; ++i)
257       Записывает в r.limbs()[i] значение ~prem[i]
258     Вызывает r.normalize()
259     Вызывает eval_increment(r)
260     Вызывает eval_add(r, t)
261     Записывает в r_neg значение !r_neg
263   Иначе
263     Если (r.compare(t) > 0)
265       Вызывает eval_subtract(r, t)
267     Иначе
269       Вызывает r.swap(t)
270       Вызывает eval_subtract(r, t)
271       Записывает в prem значение r.limbs()
272       Записывает в r_neg значение !r_neg
278   Если (result && first_pass)
280     Записывает в first_pass значение false
281     Цикл с условием — while (pr[result->size() - 1] == 0)
282       Вызывает result->resize(result->size() - 1, result->size() - 1)
287   Записывает в r_order значение r.size() - 1
288   Если (r_order < y_order)
289     Выходит из ближайшего цикла или switch — break;
153 Условие продолжения — ((r_order > y_order) || (r.compare_unsigned(y) >= 0))
298 Если (r_neg && eval_get_sign(r))
301   Если (result)
302     Вызывает eval_decrement(*result)
303   Если (y.sign())
305     Вызывает r.negate()
306     Вызывает eval_subtract(r, y)
308   Иначе
309     Вызывает eval_subtract(r, y, r)
312 Вызывает BOOST_MP_ASSERT(r.compare_unsigned(y) < 0)
```

<a id="sym-1700589"></a>

## boost::multiprecision::backends::divide_unsigned_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 316 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::divide_unsigned_helper(CppInt1 * result,const CppInt2 & x,limb_type y,CppInt1 & r)
```

AST с фрагментами · строки 316–454

```
322 Если (((void*)result == (void*)&x) || ((void*)&r == (void*)&x))
324   Объявляет — CppInt2 t(x);
325   Вызывает divide_unsigned_helper(result, t, y, r)
326   Завершает вызов без значения
329 Если (result == &r)
331   Объявляет — CppInt1 rem;
332   Вызывает divide_unsigned_helper(result, x, y, rem)
333   Записывает в r значение rem
334   Завершает вызов без значения
339 Объявляет — using default_ops::eval_subtract;
341 Если (y == 0)
343   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Integer Division by zero."))
348 Объявляет — std::size_t r_order = x.size() - 1;
353 Записывает в r значение x
354 Вызывает r.sign(false)
355 Объявляет — typename CppInt1::limb_pointer pr = r.limbs();
361 Если ((r_order == 0) && (*pr < y))
363   Если (result)
364     Записывает в *result значение static_cast<limb_type>(0u)
365   Завершает вызов без значения
371 Если (r_order == 0)
373   Если (result)
375     Записывает в *result значение *pr / y
376     Вызывает result->sign(x.sign())
378   Обновляет *pr операцией %= с y
379   Вызывает r.sign(x.sign())
380   Завершает вызов без значения
382 Иначе
382   Если (r_order == 1)
384     Объявляет — double_limb_type a = (static_cast<double_limb_type>(pr[r_order]) << CppInt1::limb_bits) | pr[0];
385     Если (result)
387       Записывает в *result значение a / y
388       Вызывает result->sign(x.sign())
390     Записывает в r значение a % y
391     Вызывает r.sign(x.sign())
392     Завершает вызов без значения
396 Объявляет — typename CppInt1::limb_pointer pres = typename CppInt1::limb_pointer();
397 Если (result)
399   Вызывает result->resize(r_order + 1, r_order + 1)
400   Записывает в pres значение result->limbs()
401   Если (result->size() > r_order)
402     Записывает в pres[r_order] значение 0
405 Тело цикла — do
410   Если ((pr[r_order] < y) && r_order)
412     Объявляет — double_limb_type a = (static_cast<double_limb_type>(pr[r_order]) << CppInt1::limb_bits) | pr[r_order - 1];
413     Объявляет — double_limb_type b = a % y;
414     Вызывает r.resize(r.size() - 1, r.size() - 1)
415     Операция — --r_order
416     Записывает в pr[r_order] значение static_cast<limb_type>(b)
417     Если (result)
418       Записывает в pres[r_order] значение static_cast<limb_type>(a / y)
419     Если (r_order && pr[r_order] == 0)
421       Операция — --r_order
422       Вызывает r.resize(r.size() - 1, r.size() - 1)
423       Если (result)
424         Записывает в pres[r_order] значение static_cast<limb_type>(0u)
427   Иначе
429     Если (result)
430       Записывает в pres[r_order] значение pr[r_order] / y
431     Обновляет pr[r_order] операцией %= с y
432     Если (r_order && pr[r_order] == 0)
434       Операция — --r_order
435       Вызывает r.resize(r.size() - 1, r.size() - 1)
436       Если (result)
437         Записывает в pres[r_order] значение static_cast<limb_type>(0u)
405 Условие продолжения — (r_order || (pr[r_order] >= y))
445 Если (result)
447   Вызывает result->normalize()
448   Вызывает result->sign(x.sign())
450 Вызывает r.normalize()
451 Вызывает r.sign(x.sign())
453 Вызывает BOOST_MP_ASSERT(r.compare(y) < 0)
```

<a id="sym-1700590"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 458 · function

```
boost::multiprecision::backends::eval_divide(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const cpp_int_backend<MinBits3,MaxBits3,SignType3,Checked3,Allocator3> & b)
```

AST · строки 458–467

```
463 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> r;
464 Объявляет — bool s = a.sign() != b.sign();
465 Вызывает divide_unsigned_helper(&result, a, b, r)
466 Вызывает result.sign(s)
```

<a id="sym-1700591"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 471 · function

```
boost::multiprecision::backends::eval_divide(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,limb_type & b)
```

AST · строки 471–480

```
476 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> r;
477 Объявляет — bool s = a.sign();
478 Вызывает divide_unsigned_helper(&result, a, b, r)
479 Вызывает result.sign(s)
```

<a id="sym-1700592"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 484 · function

```
boost::multiprecision::backends::eval_divide(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,signed_limb_type & b)
```

AST · строки 484–493

```
489 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> r;
490 Объявляет — bool s = a.sign() != (b < 0);
491 Вызывает divide_unsigned_helper(&result, a, static_cast<limb_type>(boost::multiprecision::detail::unsigned_abs(b)), r)
492 Вызывает result.sign(s)
```

<a id="sym-1700593"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 497 · function

```
boost::multiprecision::backends::eval_divide(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & b)
```

AST · строки 497–504

```
502 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> a(result);
503 Вызывает eval_divide(result, a, b)
```

<a id="sym-1700594"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 508 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_divide(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,limb_type b)
```

AST · строки 508–515

```
513 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> a(result);
514 Вызывает eval_divide(result, a, b)
```

<a id="sym-1700595"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 519 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_divide(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,signed_limb_type b)
```

AST · строки 519–526

```
524 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> a(result);
525 Вызывает eval_divide(result, a, b)
```

<a id="sym-1700596"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 530 · function

```
boost::multiprecision::backends::eval_modulus(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const cpp_int_backend<MinBits3,MaxBits3,SignType3,Checked3,Allocator3> & b)
```

AST · строки 530–545

```
535 Объявляет — bool s = a.sign();
536 Если (b.size() == 1)
537   Вызывает eval_modulus(result, a, *b.limbs())
538 Иначе
540   Операция — using cpp_int_backend1_type = cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>;
542   Вызывает divide_unsigned_helper(static_cast<cpp_int_backend1_type*>(nullptr), a, b, result)
544 Вызывает result.sign(s)
```

<a id="sym-1700597"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 549 · function

```
boost::multiprecision::backends::eval_modulus(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const limb_type mod)
```

AST · строки 549–577

```
555 Если (mod == 0)
556   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
558 Объявляет — const std::ptrdiff_t n = static_cast<std::ptrdiff_t>(a.size());
560 Объявляет — const double_limb_type two_n_mod = static_cast<double_limb_type> ( static_cast<double_limb_type>(1u) + static_cast<limb_type>(static_cast<limb_type>(~static_cast<limb_type>(0u) - mod) % mod) );
566 Объявляет — limb_type res = a.limbs()[n - 1] % mod;
568 Цикл — for (std::ptrdiff_t i = n - 2; i >= 0; --i)
569   Записывает в res значение static_cast<limb_type>(static_cast<double_limb_type>(static_cast<double_limb_type>(res * two_n_mod) + a.limbs()[i]) % mod)
574 Вызывает result.resize(1, 1)
575 Записывает в *result.limbs() значение res
576 Вызывает result.sign(a.sign())
```

<a id="sym-1700598"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 581 · function

```
boost::multiprecision::backends::eval_modulus(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,signed_limb_type b)
```

AST · строки 581–589

```
586 Объявляет — const limb_type t = b < 0 ? static_cast<limb_type>(-b) : static_cast<limb_type>(b);
587 Вызывает eval_modulus(result, a, t)
588 Вызывает result.sign(a.sign())
```

<a id="sym-1700599"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 593 · function

```
boost::multiprecision::backends::eval_modulus(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & b)
```

AST · строки 593–600

```
598 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> a(result);
599 Вызывает eval_modulus(result, a, b)
```

<a id="sym-1700600"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 604 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_modulus(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,limb_type b)
```

Передаёт управление eval_modulus с аргументами result, result, b. Сам вызов записан как отдельная инструкция.

AST · строки 604–610

```
609 Вызывает eval_modulus(result, result, b)
```

<a id="sym-1700601"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 614 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_modulus(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,signed_limb_type b)
```

Передаёт управление eval_modulus с аргументами result, result, b. Сам вызов записан как отдельная инструкция.

AST · строки 614–620

```
619 Вызывает eval_modulus(result, result, b)
```

<a id="sym-1700602"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 628 · function

```
boost::multiprecision::backends::eval_divide(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & o)
```

AST · строки 628–636

```
632 Если (!*o.limbs())
633   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
634 Обновляет *result.limbs() операцией /= с *o.limbs()
635 Вызывает result.sign(result.sign() != o.sign())
```

<a id="sym-1700603"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 641 · function

```
boost::multiprecision::backends::eval_divide(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & o)
```

AST · строки 641–648

```
645 Если (!*o.limbs())
646   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
647 Обновляет *result.limbs() операцией /= с *o.limbs()
```

<a id="sym-1700604"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 653 · function

```
boost::multiprecision::backends::eval_modulus(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & o)
```

AST · строки 653–661

```
657 Если (!*o.limbs())
658   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
659 Обновляет *result.limbs() операцией %= с *o.limbs()
660 Вызывает result.sign(result.sign())
```

<a id="sym-1700605"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 666 · function

```
boost::multiprecision::backends::eval_modulus(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,V o)
```

AST с фрагментами · строки 666–687

```
671 Операция — using local_limb_type = typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::local_limb_type;
673 Вызывает BOOST_IF_CONSTEXPR(std::numeric_limits<V>::digits > MaxBits1)
675 Если (o >= (static_cast<V>(1u) << MaxBits1))
679   Записывает в result значение a
680   Завершает вызов без значения
683 Если (!o)
684   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
685 Записывает в *result.limbs() значение *a.limbs() % static_cast<local_limb_type>(o)
686 Вызывает result.sign(a.sign())
```

<a id="sym-1700606"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/divide.hpp, строка 692 · function

```
boost::multiprecision::backends::eval_modulus(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,V o)
```

AST · строки 692–699

```
697 Операция — using unsigned_type = typename std::make_unsigned<V>::type;
698 Вызывает eval_modulus(result, a, static_cast<unsigned_type>(o < 0 ? -o : o))
```

<a id="sym-1700607"></a>

## boost::multiprecision::detail::assign_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 19 · function

```
void boost::multiprecision::detail::assign_bits(Backend & val,Unsigned bits,std::size_t bit_location,std::size_t chunk_bits,const std::integral_constant<bool,false> & tag)
```

AST · строки 19–47

```
21 Объявляет — std::size_t limb = bit_location / (sizeof(limb_type) * CHAR_BIT);
22 Объявляет — std::size_t shift = bit_location % (sizeof(limb_type) * CHAR_BIT);
24 Объявляет — limb_type mask = chunk_bits >= sizeof(limb_type) * CHAR_BIT ? ~static_cast<limb_type>(0u) : (static_cast<limb_type>(1u) << chunk_bits) - 1;
26 Объявляет — limb_type value = static_cast<limb_type>(bits & mask) << shift;
27 Если (value)
29   Если (val.size() == limb)
31     Вызывает val.resize(limb + 1, limb + 1)
32     Если (val.size() > limb)
33       Записывает в val.limbs()[limb] значение value
35   Иначе
35     Если (val.size() > limb)
36       Обновляет val.limbs()[limb] операцией |= с value
38 Если (chunk_bits > sizeof(limb_type) * CHAR_BIT - shift)
40   Записывает в shift значение sizeof(limb_type) * CHAR_BIT - shift
41   Обновляет chunk_bits операцией -= с shift
42   Обновляет bit_location операцией += с shift
43   Обновляет bits операцией >>= с shift
44   Если (bits)
45     Вызывает assign_bits(val, bits, bit_location, chunk_bits, tag)
```

<a id="sym-1700608"></a>

## boost::multiprecision::detail::assign_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 49 · function

```
void boost::multiprecision::detail::assign_bits(Backend & val,Unsigned bits,std::size_t bit_location,std::size_t chunk_bits,const std::integral_constant<bool,true> &)
```

AST · строки 49–70

```
51 Операция — using local_limb_type = typename Backend::local_limb_type;
56 Если ((bit_location >= sizeof(local_limb_type) * CHAR_BIT) && bits)
57   Вызывает val.resize(2, 2)
58 Иначе
60   Объявляет — local_limb_type mask = chunk_bits >= sizeof(local_limb_type) * CHAR_BIT ? ~static_cast<local_limb_type>(0u) : (static_cast<local_limb_type>(1u) << chunk_bits) - 1;
61   Объявляет — local_limb_type value = (static_cast<local_limb_type>(bits) & mask) << bit_location;
62   Обновляет *val.limbs() операцией |= с value
66   Записывает в bit_location значение sizeof(local_limb_type) * CHAR_BIT - bit_location
67   Если ((bit_location < sizeof(bits) * CHAR_BIT) && (bits >>= bit_location))
68     Вызывает val.resize(2, 2)
```

<a id="sym-1700609"></a>

## boost::multiprecision::detail::resize_to_bit_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 73 · function

```
void boost::multiprecision::detail::resize_to_bit_size(cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator> & newval,std::size_t bits,const std::integral_constant<bool,false> &)
```

AST · строки 73–83

```
75 Объявляет — std::size_t limb_count = static_cast<unsigned>(bits / (sizeof(limb_type) * CHAR_BIT));
76 Если (bits % (sizeof(limb_type) * CHAR_BIT))
77   Операция — ++limb_count
78 Объявляет — constexpr std::size_t max_limbs = MaxBits ? MaxBits / (CHAR_BIT * sizeof(limb_type)) + ((MaxBits % (CHAR_BIT * sizeof(limb_type))) ? 1 : 0) : (std::numeric_limits<unsigned>::max)();
79 Если (limb_count > max_limbs)
80   Записывает в limb_count значение max_limbs
81 Вызывает newval.resize(limb_count, limb_count)
82 Вызывает std::memset(newval.limbs(), 0, newval.size() * sizeof(limb_type))
```

<a id="sym-1700610"></a>

## boost::multiprecision::detail::resize_to_bit_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 85 · function

```
void boost::multiprecision::detail::resize_to_bit_size(cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator> & newval,unsigned,const std::integral_constant<bool,true> &)
```

AST · строки 85–88

```
87 Записывает в *newval.limbs() значение 0
```

<a id="sym-1700611"></a>

## boost::multiprecision::detail::import_bits_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 92 · function

```
number<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> & boost::multiprecision::detail::import_bits_generic(number<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> & val,Iterator i,Iterator j,std::size_t chunk_size=0,bool msv_first=true)
```

AST · строки 92–125

```
95 Объявляет — typename number<cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates>::backend_type newval;
97 Операция — using value_type = typename std::iterator_traits<Iterator>::value_type ;
98 Операция — using unsigned_value_type = typename boost::multiprecision::detail::make_unsigned<value_type>::type ;
99 Операция — using difference_type = typename std::iterator_traits<Iterator>::difference_type ;
100 Операция — using size_type = typename boost::multiprecision::detail::make_unsigned<difference_type>::type ;
101 Операция — using tag_type = typename cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>::trivial_tag;
103 Если (!chunk_size)
104   Записывает в chunk_size значение std::numeric_limits<value_type>::digits
106 Объявляет — size_type limbs = std::distance(i, j);
107 Объявляет — size_type bits = limbs * chunk_size;
109 Вызывает detail::resize_to_bit_size(newval, static_cast<unsigned>(bits), tag_type())
111 Объявляет — difference_type bit_location = msv_first ? bits - chunk_size : 0;
112 Объявляет — difference_type bit_location_change = msv_first ? -static_cast<difference_type>(chunk_size) : chunk_size;
114 Цикл с условием — while (i != j)
116   Вызывает detail::assign_bits(newval, static_cast<unsigned_value_type>(*i), static_cast<std::size_t>(bit_location), chunk_size, tag_type())
117   Операция — ++i
118   Обновляет bit_location операцией += с bit_location_change
121 Вызывает newval.normalize()
123 Вызывает val.backend().swap(newval)
124 Возвращает val
```

<a id="sym-1700612"></a>

## boost::multiprecision::detail::import_bits_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 129 · function

```
boost::multiprecision::detail::import_bits_fast(number<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> & val,T * i,T * j,std::size_t chunk_size=0)
```

AST · строки 129–142

```
132 Объявляет — std::size_t byte_len = (j - i) * (chunk_size ? chunk_size / CHAR_BIT : sizeof(*i));
133 Объявляет — std::size_t limb_len = byte_len / sizeof(limb_type);
134 Если (byte_len % sizeof(limb_type))
135   Операция — ++limb_len
136 Объявляет — cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>& result = val.backend();
137 Вызывает result.resize(static_cast<unsigned>(limb_len), static_cast<unsigned>(limb_len))
138 Записывает в result.limbs()[result.size() - 1] значение 0u
139 Вызывает std::memcpy(result.limbs(), i, (std::min)(byte_len, result.size() * sizeof(limb_type)))
140 Вызывает result.normalize()
141 Возвращает val
```

<a id="sym-1700613"></a>

## boost::multiprecision::detail::import_bits_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 145 · function

```
boost::multiprecision::detail::import_bits_fast(number<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> & val,T * i,T * j,std::size_t chunk_size=0)
```

AST · строки 145–158

```
148 Объявляет — cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>& result = val.backend();
149 Объявляет — std::size_t byte_len = (j - i) * (chunk_size ? chunk_size / CHAR_BIT : sizeof(*i));
150 Объявляет — std::size_t limb_len = byte_len / sizeof(result.limbs()[0]);
151 Если (byte_len % sizeof(result.limbs()[0]))
152   Операция — ++limb_len
153 Записывает в result.limbs()[0] значение 0u
154 Вызывает result.resize(static_cast<unsigned>(limb_len), static_cast<unsigned>(limb_len))
155 Вызывает std::memcpy(result.limbs(), i, (std::min)(byte_len, result.size() * sizeof(result.limbs()[0])))
156 Вызывает result.normalize()
157 Возвращает val
```

<a id="sym-1700614"></a>

## boost::multiprecision::import_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 163 · function

```
number<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> & boost::multiprecision::import_bits(number<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> & val,Iterator i,Iterator j,std::size_t chunk_size=0,bool msv_first=true)
```

Возвращает результат detail::import_bits_generic с аргументами val, i, j, chunk_size, msv_first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–167

```
166 Возвращает detail::import_bits_generic(val, i, j, chunk_size, msv_first)
```

<a id="sym-1700615"></a>

## boost::multiprecision::import_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 171 · function

```
number<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> & boost::multiprecision::import_bits(number<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> & val,T * i,T * j,std::size_t chunk_size=0,bool msv_first=true)
```

AST · строки 171–179

```
174 Ветка препроцессора — #if BOOST_MP_ENDIAN_LITTLE_BYTE
175   Если (((chunk_size % CHAR_BIT) == 0) && !msv_first && (sizeof(*i) * CHAR_BIT == chunk_size))
176     Возвращает detail::import_bits_fast(val, i, j, chunk_size)
178 Возвращает detail::import_bits_generic(val, i, j, chunk_size, msv_first)
```

<a id="sym-1700616"></a>

## boost::multiprecision::detail::extract_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 184 · function

```
std::uintmax_t boost::multiprecision::detail::extract_bits(const Backend & val,std::size_t location,std::size_t count,const std::integral_constant<bool,false> & tag)
```

AST · строки 184–198

```
186 Объявляет — std::size_t limb = location / (sizeof(limb_type) * CHAR_BIT);
187 Объявляет — std::size_t shift = location % (sizeof(limb_type) * CHAR_BIT);
188 Объявляет — std::uintmax_t result = 0;
189 Объявляет — std::uintmax_t mask = count == std::numeric_limits<std::uintmax_t>::digits ? ~static_cast<std::uintmax_t>(0) : (static_cast<std::uintmax_t>(1u) << count) - 1;
190 Если (count > (sizeof(limb_type) * CHAR_BIT - shift))
192   Записывает в result значение extract_bits(val, location + sizeof(limb_type) * CHAR_BIT - shift, count - sizeof(limb_type) * CHAR_BIT + shift, tag)
193   Обновляет result операцией <<= с sizeof(limb_type) * CHAR_BIT - shift
195 Если (limb < val.size())
196   Обновляет result операцией |= с (val.limbs()[limb] >> shift) & mask
197 Возвращает result
```

<a id="sym-1700617"></a>

## boost::multiprecision::detail::extract_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 201 · function

```
std::uintmax_t boost::multiprecision::detail::extract_bits(const Backend & val,std::size_t location,std::size_t count,const std::integral_constant<bool,true> &)
```

AST · строки 201–206

```
203 Объявляет — typename Backend::local_limb_type result = *val.limbs();
204 Объявляет — typename Backend::local_limb_type mask = count >= std::numeric_limits<typename Backend::local_limb_type>::digits ? ~static_cast<typename Backend::local_limb_type>(0) : (static_cast<typename Backend::local_limb_type>(1u) << count) - 1;
205 Возвращает (result >> location) & mask
```

<a id="sym-1700618"></a>

## boost::multiprecision::export_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/import_export.hpp, строка 211 · function

```
OutputIterator boost::multiprecision::export_bits(const number<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> & val,OutputIterator out,std::size_t chunk_size,bool msv_first=true)
```

AST · строки 211–243

```
214 Ветка препроцессора — #ifdef BOOST_MSVC
215   Операция — #pragma warning(push)
216   Операция — #pragma warning(disable : 4244)
218 Операция — using tag_type = typename cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>::trivial_tag;
219 Если (!val)
221   Записывает в *out значение 0
222   Операция — ++out
223   Возвращает out
225 Объявляет — std::size_t bitcount = boost::multiprecision::backends::eval_msb_imp(val.backend()) + 1;
227 Объявляет — std::ptrdiff_t bit_location = msv_first ? static_cast<std::ptrdiff_t>(bitcount - chunk_size) : 0;
228 Объявляет — const std::ptrdiff_t bit_step = msv_first ? static_cast<std::ptrdiff_t>(-static_cast<std::ptrdiff_t>(chunk_size)) : static_cast<std::ptrdiff_t>(chunk_size);
229 Цикл с условием — while (bit_location % bit_step)
230   Операция — ++bit_location
232 Тело цикла — do
234   Записывает в *out значение detail::extract_bits(val.backend(), bit_location, chunk_size, tag_type())
235   Операция — ++out
236   Обновляет bit_location операцией += с bit_step
232 Условие продолжения — ((bit_location >= 0) && (bit_location < static_cast<int>(bitcount)))
239 Возвращает out
240 Ветка препроцессора — #ifdef BOOST_MSVC
241   Операция — #pragma warning(pop)
```

<a id="sym-1700619"></a>

## boost::multiprecision::detail::addcarry_limb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/intel_intrinsics.hpp, строка 96 · function

```
BOOST_MP_FORCEINLINE unsigned char boost::multiprecision::detail::addcarry_limb(unsigned char carry,limb_type a,limb_type b,limb_type * p_result)
```

AST · строки 96–104

```
98 Ветка препроцессора — #ifdef BOOST_INTEL
99   Операция — using cast_type = unsigned __int64;
100   Ветка препроцессора — #else
101     Операция — using cast_type = unsigned long long;
103 Возвращает BOOST_JOIN(BOOST_MP_ADDC, 64)(carry, a, b, reinterpret_cast<cast_type*>(p_result))
```

<a id="sym-1700620"></a>

## boost::multiprecision::detail::subborrow_limb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/intel_intrinsics.hpp, строка 106 · function

```
BOOST_MP_FORCEINLINE unsigned char boost::multiprecision::detail::subborrow_limb(unsigned char carry,limb_type a,limb_type b,limb_type * p_result)
```

AST · строки 106–114

```
108 Ветка препроцессора — #ifdef BOOST_INTEL
109   Операция — using cast_type = unsigned __int64;
110   Ветка препроцессора — #else
111     Операция — using cast_type = unsigned long long;
113 Возвращает BOOST_JOIN(BOOST_MP_SUBB, 64)(carry, a, b, reinterpret_cast<cast_type*>(p_result))
```

<a id="sym-1700621"></a>

## boost::multiprecision::detail::addcarry_limb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/intel_intrinsics.hpp, строка 122 · function

```
BOOST_MP_FORCEINLINE unsigned char boost::multiprecision::detail::addcarry_limb(unsigned char carry,limb_type a,limb_type b,limb_type * p_result)
```

AST · строки 122–125

```
124 Возвращает BOOST_JOIN(BOOST_MP_ADDC, 32)(carry, a, b, reinterpret_cast<unsigned int*>(p_result))
```

<a id="sym-1700622"></a>

## boost::multiprecision::detail::subborrow_limb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/intel_intrinsics.hpp, строка 127 · function

```
BOOST_MP_FORCEINLINE unsigned char boost::multiprecision::detail::subborrow_limb(unsigned char carry,limb_type a,limb_type b,limb_type * p_result)
```

AST · строки 127–130

```
129 Возвращает BOOST_JOIN(BOOST_MP_SUBB, 32)(carry, a, b, reinterpret_cast<unsigned int*>(p_result))
```

<a id="sym-1700623"></a>

## std::detail::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 24 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_min(const std::integral_constant<bool,true> &,const std::integral_constant<bool,true> &,const std::integral_constant<bool,true> &)
```

AST с фрагментами · строки 24–36

```
27 Операция — using result_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> ;
28 Операция — using ui_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MaxBits, MaxBits, boost::multiprecision::unsigned_magnitude, boost::multiprecision::unchecked>, ExpressionTemplates>;
29 Ветка препроцессора — #ifdef BOOST_MP_NO_CONSTEXPR_DETECTION
30   Фрагмент с неоднозначным синтаксисом — static #else constexpr
34 Объявляет — const result_type val = -result_type(~ui_type(0));
35 Возвращает val
```

<a id="sym-1700624"></a>

## std::detail::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 40 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_min(const std::integral_constant<bool,true> &,const std::integral_constant<bool,true> &,const std::integral_constant<bool,false> &)
```

AST · строки 40–47

```
43 Операция — using result_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> ;
44 Операция — using ui_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MaxBits, MaxBits, boost::multiprecision::unsigned_magnitude, boost::multiprecision::unchecked>, ExpressionTemplates>;
45 Объявляет — static const result_type val = -result_type(~ui_type(0));
46 Возвращает val
```

<a id="sym-1700625"></a>

## std::detail::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 51 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_min(const std::integral_constant<bool,true> &,const std::integral_constant<bool,false> &,const std::integral_constant<bool,true> &)
```

AST с фрагментами · строки 51–61

```
54 Фрагмент с неоднозначным синтаксисом — #ifdef BOOST_MP_NO_CONSTEXPR_DETECTION static #else constexpr #endif const boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> val(0u); return val;
```

<a id="sym-1700626"></a>

## std::detail::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 65 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_min(const std::integral_constant<bool,true> &,const std::integral_constant<bool,false> &,const std::integral_constant<bool,false> &)
```

AST · строки 65–70

```
68 Объявляет — static const boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> val(0u);
69 Возвращает val
```

<a id="sym-1700627"></a>

## std::detail::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 74 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_min(const std::integral_constant<bool,false> &,const std::integral_constant<bool,true> &,const std::integral_constant<bool,has_allocator> &)
```

AST · строки 74–80

```
78 Объявляет — static const boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> val(0u);
79 Возвращает val
```

<a id="sym-1700628"></a>

## std::detail::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 84 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_min(const std::integral_constant<bool,false> &,const std::integral_constant<bool,false> &,const std::integral_constant<bool,has_allocator> &)
```

AST · строки 84–89

```
87 Объявляет — static const boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> val(0u);
88 Возвращает val
```

<a id="sym-1700629"></a>

## std::detail::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 93 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_max(const std::integral_constant<bool,true> &,const std::integral_constant<bool,true> &,const std::integral_constant<bool,true> &)
```

AST с фрагментами · строки 93–105

```
96 Операция — using result_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> ;
97 Операция — using ui_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MaxBits, MaxBits, boost::multiprecision::unsigned_magnitude, boost::multiprecision::unchecked>, ExpressionTemplates>;
98 Ветка препроцессора — #ifdef BOOST_MP_NO_CONSTEXPR_DETECTION
99   Фрагмент с неоднозначным синтаксисом — static #else constexpr
103 Объявляет — const result_type val = ~ui_type(0);
104 Возвращает val
```

<a id="sym-1700630"></a>

## std::detail::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 109 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_max(const std::integral_constant<bool,true> &,const std::integral_constant<bool,true> &,const std::integral_constant<bool,false> &)
```

AST · строки 109–116

```
112 Операция — using result_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> ;
113 Операция — using ui_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MaxBits, MaxBits, boost::multiprecision::unsigned_magnitude, boost::multiprecision::unchecked>, ExpressionTemplates>;
114 Объявляет — static const result_type val = ~ui_type(0);
115 Возвращает val
```

<a id="sym-1700631"></a>

## std::detail::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 120 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_max(const std::integral_constant<bool,true> &,const std::integral_constant<bool,false> &,const std::integral_constant<bool,true> &)
```

AST с фрагментами · строки 120–132

```
123 Операция — using result_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> ;
124 Операция — using ui_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, boost::multiprecision::unsigned_magnitude, boost::multiprecision::unchecked, Allocator>, ExpressionTemplates>;
125 Ветка препроцессора — #ifdef BOOST_MP_NO_CONSTEXPR_DETECTION
126   Фрагмент с неоднозначным синтаксисом — static #else constexpr
130 Объявляет — const result_type val = ~ui_type(0);
131 Возвращает val
```

<a id="sym-1700632"></a>

## std::detail::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 136 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_max(const std::integral_constant<bool,true> &,const std::integral_constant<bool,false> &,const std::integral_constant<bool,false> &)
```

AST · строки 136–143

```
139 Операция — using result_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> ;
140 Операция — using ui_type = boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, boost::multiprecision::unsigned_magnitude, boost::multiprecision::unchecked, Allocator>, ExpressionTemplates>;
141 Объявляет — static const result_type val = ~ui_type(0);
142 Возвращает val
```

<a id="sym-1700633"></a>

## std::detail::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 147 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_max(const std::integral_constant<bool,false> &,const std::integral_constant<bool,true> &,const std::integral_constant<bool,has_allocator> &)
```

AST · строки 147–153

```
151 Объявляет — static const boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> val(0u);
152 Возвращает val
```

<a id="sym-1700634"></a>

## std::detail::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 157 · function

```
boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>,ExpressionTemplates> std::detail::get_max(const std::integral_constant<bool,false> &,const std::integral_constant<bool,false> &,const std::integral_constant<bool,has_allocator> &)
```

AST · строки 157–162

```
160 Объявляет — static const boost::multiprecision::number<boost::multiprecision::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>, ExpressionTemplates> val(0u);
161 Возвращает val
```

<a id="sym-1700635"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 178 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION std::numeric_limits::number_type(min)
```

AST · строки 178–181

```
180 Возвращает detail::get_min<MinBits, MaxBits, SignType, Checked, Allocator, ExpressionTemplates>(boost::multiprecision::backends::is_fixed_precision<backend_type>(), boost::multiprecision::is_signed_number<backend_type>(), std::integral_constant<bool, std::is_void<Allocator>::value>())
```

<a id="sym-1700636"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 182 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION std::numeric_limits::number_type(max)
```

AST · строки 182–185

```
184 Возвращает detail::get_max<MinBits, MaxBits, SignType, Checked, Allocator, ExpressionTemplates>(boost::multiprecision::backends::is_fixed_precision<backend_type>(), boost::multiprecision::is_signed_number<backend_type>(), std::integral_constant<bool, std::is_void<Allocator>::value>())
```

<a id="sym-1700637"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 186 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION number_type std::numeric_limits::lowest()
```

AST · строки 186–186

```
186 Возвращает (min)()
```

<a id="sym-1700638"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 194 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION number_type std::numeric_limits::epsilon()
```

AST · строки 194–194

```
194 Возвращает 0
```

<a id="sym-1700639"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 195 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION number_type std::numeric_limits::round_error()
```

AST · строки 195–195

```
195 Возвращает 0
```

<a id="sym-1700640"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 212 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION number_type std::numeric_limits::infinity()
```

AST · строки 212–212

```
212 Возвращает 0
```

<a id="sym-1700641"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 213 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION number_type std::numeric_limits::quiet_NaN()
```

AST · строки 213–213

```
213 Возвращает 0
```

<a id="sym-1700642"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 214 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION number_type std::numeric_limits::signaling_NaN()
```

AST · строки 214–214

```
214 Возвращает 0
```

<a id="sym-1700643"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/limits.hpp, строка 215 · function

```
BOOST_CXX14_CONSTEXPR_IF_DETECTION number_type std::numeric_limits::denorm_min()
```

AST · строки 215–215

```
215 Возвращает 0
```

<a id="sym-1700644"></a>

## boost::multiprecision::literals::operator ""_cppi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/literals.hpp, строка 239 · function

```
boost::multiprecision::literals::detail::signed_cpp_int_literal_result_type<static_cast<unsigned> ((sizeof...(STR))-2u)>::number_type boost::multiprecision::literals::operator ""_cppi()
```

AST · строки 239–243

```
241 Операция — using pt = typename boost::multiprecision::literals::detail::make_packed_value_from_str<STR...>::type;
242 Возвращает boost::multiprecision::literals::detail::make_backend_from_pack<pt, typename boost::multiprecision::literals::detail::signed_cpp_int_literal_result_type<static_cast<unsigned>((sizeof...(STR)) - 2u)>::backend_type>::value
```

<a id="sym-1700645"></a>

## boost::multiprecision::literals::operator ""_cppui

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/literals.hpp, строка 246 · function

```
boost::multiprecision::literals::detail::unsigned_cpp_int_literal_result_type<static_cast<unsigned> ((sizeof...(STR))-2u)>::number_type boost::multiprecision::literals::operator ""_cppui()
```

AST · строки 246–250

```
248 Операция — using pt = typename boost::multiprecision::literals::detail::make_packed_value_from_str<STR...>::type;
249 Возвращает boost::multiprecision::literals::detail::make_backend_from_pack<pt, typename boost::multiprecision::literals::detail::unsigned_cpp_int_literal_result_type<static_cast<unsigned>((sizeof...(STR)) - 2u)>::backend_type>::value
```

<a id="sym-1700646"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/literals.hpp, строка 282 · function

```
number<cpp_int_backend<MinBits,MinBits,signed_magnitude,Checked,void>,et_off> boost::multiprecision::operator -(const number<cpp_int_backend<MinBits,MinBits,signed_magnitude,Checked,void>,et_off> & a)
```

AST · строки 282–285

```
284 Возвращает cpp_int_backend<MinBits, MinBits, signed_magnitude, Checked, void>(a.backend(), boost::multiprecision::literals::detail::make_negate_tag())
```

<a id="sym-1700647"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/literals.hpp, строка 288 · function

```
number<cpp_int_backend<MinBits,MinBits,signed_magnitude,Checked,void>,et_off> boost::multiprecision::operator -(number<cpp_int_backend<MinBits,MinBits,signed_magnitude,Checked,void>,et_off> && a)
```

AST · строки 288–291

```
290 Возвращает cpp_int_backend<MinBits, MinBits, signed_magnitude, Checked, void>(static_cast<const number<cpp_int_backend<MinBits, MinBits, signed_magnitude, Checked, void>, et_off>&>(a).backend(), boost::multiprecision::literals::detail::make_negate_tag())
```

<a id="sym-1700648"></a>

## boost::multiprecision::detail::constexpr_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 47 · prototype

```
BOOST_CXX14_CONSTEXPR T boost::multiprecision::detail::constexpr_gcd(T a,T b)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700700)

<a id="sym-1700649"></a>

## boost::multiprecision::detail::constexpr_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 50 · prototype

```
BOOST_CXX14_CONSTEXPR T boost::multiprecision::detail::constexpr_lcm(T a,T b)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700701)

<a id="sym-1700650"></a>

## boost::multiprecision::backends::numeric_limits_workaround::R

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 64 · function

```
boost::multiprecision::backends::numeric_limits_workaround::R(min)
```

AST · строки 64–64

```
64 Возвращает (static_cast<R>(-1) < 0) ? static_cast<R>(1) << digits : 0
```

<a id="sym-1700651"></a>

## boost::multiprecision::backends::numeric_limits_workaround::R

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 65 · function

```
boost::multiprecision::backends::numeric_limits_workaround::R(max)
```

AST · строки 65–65

```
65 Возвращает (static_cast<R>(-1) < 0) ? ~(static_cast<R>(1) << digits) : ~static_cast<R>(0)
```

<a id="sym-1700652"></a>

## boost::multiprecision::backends::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 69 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::check_in_range(const CppInt & val,const std::integral_constant<int,checked> &)
```

AST с фрагментами · строки 69–85

```
71 Операция — using cast_type = typename boost::multiprecision::detail::canonical<R, CppInt>::type;
73 Если (val.sign())
75   Вызывает BOOST_IF_CONSTEXPR (boost::multiprecision::detail::is_signed<R>::value == false)
76   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Attempt to assign a negative value to an unsigned type."))
77   Если (val.compare(static_cast<cast_type>((numeric_limits_workaround<R>::min)())) < 0)
78     Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Could not convert to the target type - -value is out of range."))
80 Иначе
82   Если (val.compare(static_cast<cast_type>((numeric_limits_workaround<R>::max)())) > 0)
83     Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Could not convert to the target type - -value is out of range."))
```

<a id="sym-1700653"></a>

## boost::multiprecision::backends::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 87 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::check_in_range(const CppInt &,const std::integral_constant<int,unchecked> &)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1700654"></a>

## boost::multiprecision::backends::check_is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 89 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::check_is_negative(const std::integral_constant<bool,true> &)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1700655"></a>

## boost::multiprecision::backends::check_is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 90 · function

```
void boost::multiprecision::backends::check_is_negative(const std::integral_constant<bool,false> &)
```

AST · строки 90–93

```
92 Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Attempt to assign a negative value to an unsigned type."))
```

<a id="sym-1700656"></a>

## boost::multiprecision::backends::negate_integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 96 · function

```
BOOST_MP_CXX14_CONSTEXPR Integer boost::multiprecision::backends::negate_integer(Integer i,const std::integral_constant<bool,true> &)
```

AST · строки 96–99

```
98 Возвращает -i
```

<a id="sym-1700657"></a>

## boost::multiprecision::backends::negate_integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 101 · function

```
BOOST_MP_CXX14_CONSTEXPR Integer boost::multiprecision::backends::negate_integer(Integer i,const std::integral_constant<bool,false> &)
```

AST · строки 101–104

```
103 Возвращает ~(i - 1)
```

<a id="sym-1700658"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 108 · function

```
boost::multiprecision::backends::eval_convert_to(R * result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & backend)
```

AST с фрагментами · строки 108–183

```
110 Операция — using checked_type = std::integral_constant<int, Checked1>;
111 Вызывает check_in_range<R>(backend, checked_type())
113 Вложенное определение — BOOST_IF_CONSTEXPR(numeric_limits_workaround<R>::digits < cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits)
128 Объявляет — else *result = static_cast<R>(backend.limbs()[0]);
131 Вызывает BOOST_IF_CONSTEXPR(numeric_limits_workaround<R>::digits > cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits)
133 Объявляет — std::size_t shift = cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits;
134 Объявляет — std::size_t i = 1u;
136 Цикл с условием — while ((i < backend.size()) && (shift < static_cast<unsigned>(numeric_limits_workaround<R>::digits - cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits)))
138   Обновляет *result операцией += с static_cast<R>(backend.limbs()[i]) << shift
139   Обновляет shift операцией += с cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits
140   Операция — ++i
145 Если (i < backend.size())
147   Объявляет — const limb_type mask = ((numeric_limits_workaround<R>::digits - shift) == cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits) ? ~static_cast<limb_type>(0) : static_cast<limb_type>(static_cast<limb_type>(1u) << (numeric_limits_workaround<R>::digits - shift)) - 1u;
148   Объявляет — const limb_type limb_at_index_masked = static_cast<limb_type>(backend.limbs()[i] & mask);
150   Записывает в *result значение static_cast<R>(*result + static_cast<R>(static_cast<R>(limb_at_index_masked) << shift))
152   Если ((backend.limbs()[i] & static_cast<limb_type>(~mask)) || (i + 1 < backend.size()))
155     Если (backend.sign())
157       Вызывает check_is_negative(boost::multiprecision::detail::is_signed<R>())
158       Записывает в *result значение (numeric_limits_workaround<R>::min)()
160     Иначе
160       Если (boost::multiprecision::detail::is_signed<R>::value)
161         Записывает в *result значение (numeric_limits_workaround<R>::max)()
162     Завершает вызов без значения
166 Объявляет — else if (backend.size() > 1)
169 Если (backend.sign())
171   Вызывает check_is_negative(boost::multiprecision::detail::is_signed<R>())
172   Записывает в *result значение (numeric_limits_workaround<R>::min)()
174 Иначе
174   Если (boost::multiprecision::detail::is_signed<R>::value)
175     Записывает в *result значение (numeric_limits_workaround<R>::max)()
176 Завершает вызов без значения
178 Если (backend.sign())
180   Вызывает check_is_negative(std::integral_constant<bool, boost::multiprecision::detail::is_signed<R>::value && boost::multiprecision::detail::is_integral<R>::value>())
181   Записывает в *result значение negate_integer(*result, std::integral_constant<bool, boost::multiprecision::detail::is_signed<R>::value && boost::multiprecision::detail::is_integral<R>::value>())
```

<a id="sym-1700659"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 187 · function

```
boost::multiprecision::backends::eval_convert_to(R * result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & backend)
```

AST с фрагментами · строки 187–279

```
191 Объявляет — BOOST_MP_FLOAT128_USING using std::ldexp;
192 Если (eval_is_zero(backend))
194   Записывает в *result значение 0.0f
195   Завершает вызов без значения
198 Ветка препроцессора — #ifdef BOOST_HAS_FLOAT128
199   Объявляет — std::ptrdiff_t bits_to_keep = static_cast<std::ptrdiff_t>(std::is_same<R, float128_type>::value ? 113 : std::numeric_limits<R>::digits);
200   Ветка препроцессора — #else
201     Объявляет — std::ptrdiff_t bits_to_keep = static_cast<std::ptrdiff_t>(std::numeric_limits<R>::digits);
203 Объявляет — std::ptrdiff_t bits = static_cast<std::ptrdiff_t>(eval_msb_imp(backend) + 1);
205 Если (bits > bits_to_keep)
208   Записывает в *result значение 0.0f
209   Объявляет — typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::const_limb_pointer p = backend.limbs();
210   Объявляет — limb_type mask = ~static_cast<limb_type>(0u);
211   Объявляет — std::size_t index = backend.size() - 1;
212   Объявляет — std::size_t shift = cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits * index;
213   Цикл с условием — while (bits_to_keep > 0)
215     Если (bits_to_keep < (std::ptrdiff_t)cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits)
217       Если (index != backend.size() - 1)
219         Объявляет — const std::ptrdiff_t left_shift_amount = static_cast<std::ptrdiff_t>(static_cast<std::ptrdiff_t>(cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits) - bits_to_keep);
221         Обновляет mask операцией <<= с left_shift_amount
223       Иначе
225         Объявляет — std::ptrdiff_t bits_in_first_limb = static_cast<std::ptrdiff_t>(bits % static_cast<std::ptrdiff_t>(cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits));
226         Если (bits_in_first_limb == 0)
227           Записывает в bits_in_first_limb значение cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits
228         Если (bits_in_first_limb > bits_to_keep)
229           Обновляет mask операцией <<= с bits_in_first_limb - bits_to_keep
232     Обновляет *result операцией += с ldexp(static_cast<R>(p[index] & mask), static_cast<int>(shift))
233     Обновляет shift операцией -= с cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits
235     Объявляет — const bool bits_has_non_zero_remainder = (bits % static_cast<std::ptrdiff_t>(cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits) != 0);
237     Обновляет bits_to_keep операцией -= с ((index == backend.size() - 1) && bits_has_non_zero_remainder) ? bits % static_cast<std::ptrdiff_t>(cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits) : static_cast<std::ptrdiff_t>(cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits)
240     Операция — --index
243   Обновляет bits операцией -= с 1 + std::numeric_limits<R>::digits
244   Если (eval_bit_test(backend, static_cast<unsigned>(bits)))
246     Если ((eval_lsb_imp(backend) < static_cast<std::size_t>(bits)) || eval_bit_test(backend, static_cast<std::size_t>(bits + 1)))
248       Ветка препроцессора — #ifdef BOOST_MP_MATH_AVAILABLE
249         Вызывает BOOST_IF_CONSTEXPR(std::numeric_limits<R>::has_infinity || std::numeric_limits<R>::has_quiet_NaN)
252         Записывает в *result значение boost::math::float_next(*result, boost::math::policies::make_policy(boost::math::policies::overflow_error<boost::math::policies::ignore_error>(), boost::math::policies::domain_error<boost::math::policies::ignore_error>()))
255         Операция — else { *result = boost::math::float_next(*result); }
259         Ветка препроцессора — #else
260           Объявляет — using std::nextafter;
260           Объявляет — BOOST_MP_FLOAT128_USING *result = nextafter(*result, *result * 2);
266 Иначе
268   Объявляет — typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::const_limb_pointer p = backend.limbs();
269   Объявляет — std::size_t shift = cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits;
270   Записывает в *result значение static_cast<R>(*p)
271   Цикл — for (std::size_t i = 1; i < backend.size(); ++i)
273     Обновляет *result операцией += с static_cast<R>(ldexp(static_cast<long double>(p[i]), static_cast<int>(shift)))
274     Обновляет shift операцией += с cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits
277 Если (backend.sign())
278   Записывает в *result значение -*result
```

<a id="sym-1700660"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 283 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value,bool>::type boost::multiprecision::backends::eval_is_zero(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val)
```

AST · строки 283–286

```
285 Возвращает (val.size() == 1) && (val.limbs()[0] == 0)
```

<a id="sym-1700661"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 289 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value,int>::type boost::multiprecision::backends::eval_get_sign(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val)
```

AST · строки 289–292

```
291 Возвращает eval_is_zero(val) ? 0 : val.sign() ? -1 : 1
```

<a id="sym-1700662"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 295 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_abs(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val)
```

AST · строки 295–299

```
297 Записывает в result значение val
298 Вызывает result.sign(false)
```

<a id="sym-1700663"></a>

## boost::multiprecision::backends::eval_lsb_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 306 · function

```
boost::multiprecision::backends::eval_lsb_imp(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a)
```

AST · строки 306–320

```
311 Объявляет — std::size_t index = 0;
312 Цикл с условием — while (!a.limbs()[index] && (index < a.size()))
313   Операция — ++index
317 Объявляет — std::size_t result = boost::multiprecision::detail::find_lsb(a.limbs()[index]);
319 Возвращает result + index * cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits
```

<a id="sym-1700664"></a>

## boost::multiprecision::backends::eval_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 324 · function

```
boost::multiprecision::backends::eval_lsb(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a)
```

AST · строки 324–336

```
326 Объявляет — using default_ops::eval_get_sign;
327 Если (eval_get_sign(a) == 0)
329   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
331 Если (a.sign())
333   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
335 Возвращает eval_lsb_imp(a)
```

<a id="sym-1700665"></a>

## boost::multiprecision::backends::eval_msb_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 343 · function

```
boost::multiprecision::backends::eval_msb_imp(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a)
```

AST · строки 343–349

```
348 Возвращает (a.size() - 1) * cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits + boost::multiprecision::detail::find_msb(a.limbs()[a.size() - 1])
```

<a id="sym-1700666"></a>

## boost::multiprecision::backends::eval_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 353 · function

```
boost::multiprecision::backends::eval_msb(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a)
```

AST · строки 353–365

```
355 Объявляет — using default_ops::eval_get_sign;
356 Если (eval_get_sign(a) == 0)
358   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
360 Если (a.sign())
362   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
364 Возвращает eval_msb_imp(a)
```

<a id="sym-1700667"></a>

## boost::multiprecision::backends::eval_bit_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 378 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value,bool>::type boost::multiprecision::backends::eval_bit_test(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val,std::size_t index)
```

AST · строки 378–386

```
380 Объявляет — std::size_t offset = index / cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits;
381 Объявляет — std::size_t shift = index % cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits;
382 Объявляет — limb_type mask = shift ? limb_type(1u) << shift : limb_type(1u);
383 Если (offset >= val.size())
384   Возвращает false
385 Возвращает val.limbs()[offset] & mask ? true : false
```

<a id="sym-1700668"></a>

## boost::multiprecision::backends::eval_bit_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 394 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_bit_set(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val,std::size_t index)
```

AST · строки 394–409

```
396 Объявляет — std::size_t offset = index / cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits;
397 Объявляет — std::size_t shift = index % cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits;
398 Объявляет — limb_type mask = shift ? limb_type(1u) << shift : limb_type(1u);
399 Если (offset >= val.size())
401   Объявляет — std::size_t os = val.size();
402   Вызывает val.resize(offset + 1, offset + 1)
403   Если (offset >= val.size())
404     Завершает вызов без значения
405   Цикл — for (std::size_t i = os; i <= offset; ++i)
406     Записывает в val.limbs()[i] значение 0
408 Обновляет val.limbs()[offset] операцией |= с mask
```

<a id="sym-1700669"></a>

## boost::multiprecision::backends::eval_bit_unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 413 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_bit_unset(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val,std::size_t index)
```

AST · строки 413–422

```
415 Объявляет — std::size_t offset = index / cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits;
416 Объявляет — std::size_t shift = index % cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits;
417 Объявляет — limb_type mask = shift ? limb_type(1u) << shift : limb_type(1u);
418 Если (offset >= val.size())
419   Завершает вызов без значения
420 Обновляет val.limbs()[offset] операцией &= с ~mask
421 Вызывает val.normalize()
```

<a id="sym-1700670"></a>

## boost::multiprecision::backends::eval_bit_flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 426 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_bit_flip(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val,std::size_t index)
```

AST · строки 426–442

```
428 Объявляет — std::size_t offset = index / cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits;
429 Объявляет — std::size_t shift = index % cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits;
430 Объявляет — limb_type mask = shift ? limb_type(1u) << shift : limb_type(1u);
431 Если (offset >= val.size())
433   Объявляет — std::size_t os = val.size();
434   Вызывает val.resize(offset + 1, offset + 1)
435   Если (offset >= val.size())
436     Завершает вызов без значения
437   Цикл — for (std::size_t i = os; i <= offset; ++i)
438     Записывает в val.limbs()[i] значение 0
440 Обновляет val.limbs()[offset] операцией ^= с mask
441 Вызывает val.normalize()
```

<a id="sym-1700671"></a>

## boost::multiprecision::backends::eval_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 446 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_qr(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & x,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & y,cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & q,cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & r)
```

AST · строки 446–455

```
452 Вызывает divide_unsigned_helper(&q, x, y, r)
453 Вызывает q.sign(x.sign() != y.sign())
454 Вызывает r.sign(x.sign())
```

<a id="sym-1700672"></a>

## boost::multiprecision::backends::eval_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 459 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_qr(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & x,limb_type y,cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & q,cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & r)
```

AST · строки 459–468

```
465 Вызывает divide_unsigned_helper(&q, x, y, r)
466 Вызывает q.sign(x.sign())
467 Вызывает r.sign(x.sign())
```

<a id="sym-1700673"></a>

## boost::multiprecision::backends::eval_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 471 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<U>::value>::type boost::multiprecision::backends::eval_qr(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & x,U y,cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & q,cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & r)
```

Границы Ctags · строки 471–481

```
477 Объявляет — using default_ops::eval_qr;
478 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t;
479 Записывает в t значение y
480 Вызывает eval_qr(x, t, q, r)
```

<a id="sym-1700674"></a>

## boost::multiprecision::backends::eval_integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 485 · function

```
boost::multiprecision::backends::eval_integer_modulus(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,Integer mod)
```

AST с фрагментами · строки 485–506

```
487 Вызывает BOOST_IF_CONSTEXPR (sizeof(Integer) <= sizeof(limb_type))
489 Если (mod <= (std::numeric_limits<limb_type>::max)())
491   Объявляет — const std::ptrdiff_t n = a.size();
492   Объявляет — const double_limb_type two_n_mod = static_cast<limb_type>(1u) + (~static_cast<limb_type>(0u) - mod) % mod;
493   Объявляет — limb_type res = a.limbs()[n - 1] % mod;
495   Цикл — for (std::ptrdiff_t i = n - 2; i >= 0; --i)
496     Записывает в res значение static_cast<limb_type>((res * two_n_mod + a.limbs()[i]) % mod)
497   Возвращает res
499 Иначе
500   Возвращает default_ops::eval_integer_modulus(a, mod)
502 Операция — else { return default_ops::eval_integer_modulus(a, mod); }
```

<a id="sym-1700675"></a>

## boost::multiprecision::backends::eval_integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 510 · function

```
boost::multiprecision::backends::eval_integer_modulus(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & x,Integer val)
```

AST · строки 510–513

```
512 Возвращает eval_integer_modulus(x, boost::multiprecision::detail::unsigned_abs(val))
```

<a id="sym-1700676"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 515 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR limb_type boost::multiprecision::backends::eval_gcd(limb_type u,limb_type v)
```

AST · строки 515–534

```
518 Если (!u || !v)
519   Возвращает u | v
520 Ветка препроцессора — #if (defined(__cpp_lib_gcd_lcm) && (__cpp_lib_gcd_lcm >= 201606L))
521   Возвращает std::gcd(u, v)
522   Ветка препроцессора — #else
523     Объявляет — std::size_t shift = boost::multiprecision::detail::find_lsb(u | v);
524     Обновляет u операцией >>= с boost::multiprecision::detail::find_lsb(u)
525     Тело цикла — do
527       Обновляет v операцией >>= с boost::multiprecision::detail::find_lsb(v)
528       Если (u > v)
529         Вызывает std_constexpr::swap(u, v)
530       Обновляет v операцией -= с u
525     Условие продолжения — (v)
532     Возвращает u << shift
```

<a id="sym-1700677"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 536 · function

```
BOOST_MP_CXX14_CONSTEXPR double_limb_type boost::multiprecision::backends::eval_gcd(double_limb_type u,double_limb_type v)
```

AST · строки 536–555

```
538 Ветка препроцессора — #if (defined(__cpp_lib_gcd_lcm) && (__cpp_lib_gcd_lcm >= 201606L)) && (!defined(BOOST_HAS_INT128) || !defined(__STRICT_ANSI__))
539   Возвращает std::gcd(u, v)
540   Ветка препроцессора — #else
541     Если (u == 0)
542       Возвращает v
544     Объявляет — std::size_t shift = boost::multiprecision::detail::find_lsb(u | v);
545     Обновляет u операцией >>= с boost::multiprecision::detail::find_lsb(u)
546     Тело цикла — do
548       Обновляет v операцией >>= с boost::multiprecision::detail::find_lsb(v)
549       Если (u > v)
550         Вызывает std_constexpr::swap(u, v)
551       Обновляет v операцией -= с u
546     Условие продолжения — (v)
553     Возвращает u << shift
```

<a id="sym-1700678"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 559 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_gcd(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,limb_type b)
```

AST · строки 559–577

```
564 Объявляет — int s = eval_get_sign(a);
565 Если (!b || !s)
567   Записывает в result значение a
568   Обновляет *result.limbs() операцией |= с b
570 Иначе
572   Вызывает eval_modulus(result, a, b)
573   Объявляет — limb_type& res = *result.limbs();
574   Записывает в res значение eval_gcd(res, b)
576 Вызывает result.sign(false)
```

<a id="sym-1700679"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 581 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_gcd(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,double_limb_type b)
```

AST · строки 581–607

```
586 Объявляет — int s = eval_get_sign(a);
587 Если (!b || !s)
589   Если (!s)
590     Записывает в result значение b
591   Иначе
592     Записывает в result значение a
593   Завершает вызов без значения
595 Объявляет — double_limb_type res = 0;
596 Если (a.sign() == 0)
597   Записывает в res значение eval_integer_modulus(a, b)
598 Иначе
600   Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t(a);
601   Вызывает t.negate()
602   Записывает в res значение eval_integer_modulus(t, b)
604 Записывает в res значение eval_gcd(res, b)
605 Записывает в result значение res
606 Вызывает result.sign(false)
```

<a id="sym-1700680"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 610 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_gcd(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,signed_double_limb_type v)
```

AST · строки 610–616

```
615 Вызывает eval_gcd(result, a, static_cast<double_limb_type>(v < 0 ? -v : v))
```

<a id="sym-1700681"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 622 · function

```
boost::multiprecision::backends::eval_gcd(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,const Integer & v)
```

AST · строки 622–628

```
627 Вызывает eval_gcd(result, a, static_cast<limb_type>(v))
```

<a id="sym-1700682"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 631 · function

```
boost::multiprecision::backends::eval_gcd(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,const Integer & v)
```

AST · строки 631–637

```
636 Вызывает eval_gcd(result, a, static_cast<limb_type>(v < 0 ? -v : v))
```

<a id="sym-1700683"></a>

## boost::multiprecision::backends::eval_gcd_lehmer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 673 · function

```
void boost::multiprecision::backends::eval_gcd_lehmer(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & U,cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & V,std::size_t lu,Storage & storage)
```

AST · строки 673–848

```
678 Объявляет — std::size_t h = lu % bits_per_limb;
679 Объявляет — double_limb_type u = (static_cast<double_limb_type>((U.limbs()[U.size() - 1])) << bits_per_limb) | U.limbs()[U.size() - 2];
680 Объявляет — double_limb_type v = (static_cast<double_limb_type>((V.size() < U.size() ? 0 : V.limbs()[V.size() - 1])) << bits_per_limb) | V.limbs()[U.size() - 2];
681 Если (h)
683   Обновляет u операцией <<= с bits_per_limb - h
684   Обновляет u операцией |= с U.limbs()[U.size() - 3] >> h
685   Обновляет v операцией <<= с bits_per_limb - h
686   Обновляет v операцией |= с V.limbs()[U.size() - 3] >> h
698 Объявляет — double_limb_type x[3] = {1, 0};
699 Объявляет — double_limb_type y[3] = {0, 1};
700 Объявляет — std::size_t i = 0;
702 Ветка препроцессора — #ifdef BOOST_MP_GCD_DEBUG
703   Объявляет — cpp_int UU, VV;
704   Записывает в UU значение U
705   Записывает в VV значение V
708 Цикл с условием — while (true)
710   Объявляет — double_limb_type q = u / v;
711   Записывает в x[2] значение x[0] + q * x[1]
712   Записывает в y[2] значение y[0] + q * y[1]
713   Объявляет — double_limb_type tu = u;
714   Записывает в u значение v
715   Записывает в v значение tu - q * v
716   Операция — ++i
723   Если (y[2] >> bits_per_limb)
724     Выходит из ближайшего цикла или switch — break;
728   Если ((i & 1u) == 0)
730     Вызывает BOOST_MP_ASSERT(u > v)
731     Если ((v < x[2]) || ((u - v) < (y[2] + y[1])))
732       Выходит из ближайшего цикла или switch — break;
734   Иначе
736     Вызывает BOOST_MP_ASSERT(u > v)
737     Если ((v < y[2]) || ((u - v) < (x[2] + x[1])))
738       Выходит из ближайшего цикла или switch — break;
740   Ветка препроцессора — #ifdef BOOST_MP_GCD_DEBUG
741     Вызывает BOOST_MP_ASSERT(q == UU / VV)
742     Обновляет UU операцией %= с VV
743     Вызывает UU.swap(VV)
745   Записывает в x[0] значение x[1]
746   Записывает в x[1] значение x[2]
747   Записывает в y[0] значение y[1]
748   Записывает в y[1] значение y[2]
750 Если (i == 1)
753   Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t;
754   Вызывает eval_modulus(t, U, V)
755   Вызывает U.swap(V)
756   Вызывает V.swap(t)
757   Завершает вызов без значения
771 Объявляет — std::size_t ts = U.size() + 1;
772 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t1(storage, ts), t2(storage, ts), t3(storage, ts);
773 Вызывает eval_multiply(t1, U, static_cast<limb_type>(x[0]))
774 Вызывает eval_multiply(t2, V, static_cast<limb_type>(y[0]))
775 Вызывает eval_multiply(t3, U, static_cast<limb_type>(x[1]))
776 Если ((i & 1u) == 0)
778   Если (x[0] == 0)
779     Записывает в U значение t2
780   Иначе
782     Вызывает BOOST_MP_ASSERT(t2.compare(t1) >= 0)
783     Вызывает eval_subtract(U, t2, t1)
784     Вызывает BOOST_MP_ASSERT(U.sign() == false)
787 Иначе
789   Вызывает BOOST_MP_ASSERT(t1.compare(t2) >= 0)
790   Вызывает eval_subtract(U, t1, t2)
791   Вызывает BOOST_MP_ASSERT(U.sign() == false)
793 Вызывает eval_multiply(t2, V, static_cast<limb_type>(y[1]))
794 Если (i & 1u)
796   Если (x[1] == 0)
797     Записывает в V значение t2
798   Иначе
800     Вызывает BOOST_MP_ASSERT(t2.compare(t3) >= 0)
801     Вызывает eval_subtract(V, t2, t3)
802     Вызывает BOOST_MP_ASSERT(V.sign() == false)
805 Иначе
807   Вызывает BOOST_MP_ASSERT(t3.compare(t2) >= 0)
808   Вызывает eval_subtract(V, t3, t2)
809   Вызывает BOOST_MP_ASSERT(V.sign() == false)
811 Вызывает BOOST_MP_ASSERT(U.compare(V) >= 0)
812 Вызывает BOOST_MP_ASSERT(lu > eval_msb(U))
813 Ветка препроцессора — #ifdef BOOST_MP_GCD_DEBUG
815   Вызывает BOOST_MP_ASSERT(UU == U)
816   Вызывает BOOST_MP_ASSERT(VV == V)
818   Объявляет — extern std::size_t total_lehmer_gcd_calls;
819   Объявляет — extern std::size_t total_lehmer_gcd_bits_saved;
820   Объявляет — extern std::size_t total_lehmer_gcd_cycles;
822   Операция — ++total_lehmer_gcd_calls
823   Обновляет total_lehmer_gcd_bits_saved операцией += с lu - eval_msb(U)
824   Обновляет total_lehmer_gcd_cycles операцией += с i
826 Если (lu < 2048)
836   Если ((U.limbs()[0] & 1u) == 0)
838     Вызывает eval_right_shift(U, eval_lsb(U))
839     Если (U.compare(V) < 0)
840       Вызывает U.swap(V)
842   Иначе
842     Если ((V.limbs()[0] & 1u) == 0)
844       Вызывает eval_right_shift(V, eval_lsb(V))
847 Вызывает storage.deallocate(ts * 3)
```

<a id="sym-1700684"></a>

## boost::multiprecision::backends::divide_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 860 · function

```
BOOST_FORCEINLINE void boost::multiprecision::backends::divide_subtract(double_limb_type & q,double_limb_type & u,const double_limb_type & v)
```

AST · строки 860–874

```
862 Вызывает BOOST_MP_ASSERT(q == 1)
863 Обновляет u операцией -= с v
864 Цикл с условием — while (u >= v)
866   Обновляет u операцией -= с v
867   Если (++q > 30)
869     Объявляет — double_limb_type t = u / v;
870     Обновляет u операцией -= с t * v
871     Обновляет q операцией += с t
```

<a id="sym-1700685"></a>

## boost::multiprecision::backends::eval_gcd_lehmer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 877 · function

```
void boost::multiprecision::backends::eval_gcd_lehmer(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & U,cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & V,std::size_t lu,Storage & storage)
```

AST · строки 877–1115

```
882 Объявляет — std::size_t h = lu % bits_per_limb;
883 Объявляет — double_limb_type u, v;
884 Если (h)
886   Записывает в u значение (static_cast<double_limb_type>((U.limbs()[U.size() - 1])) << bits_per_limb) | U.limbs()[U.size() - 2]
887   Записывает в v значение (static_cast<double_limb_type>((V.size() < U.size() ? 0 : V.limbs()[V.size() - 1])) << bits_per_limb) | V.limbs()[U.size() - 2]
888   Обновляет u операцией <<= с bits_per_limb - h
889   Обновляет u операцией |= с U.limbs()[U.size() - 3] >> h
890   Обновляет v операцией <<= с bits_per_limb - h
891   Обновляет v операцией |= с V.limbs()[U.size() - 3] >> h
893 Иначе
895   Записывает в u значение (static_cast<double_limb_type>(U.limbs()[U.size() - 1]) << bits_per_limb) | U.limbs()[U.size() - 2]
896   Записывает в v значение (static_cast<double_limb_type>(V.limbs()[U.size() - 1]) << bits_per_limb) | V.limbs()[U.size() - 2]
906 Объявляет — limb_type x[3] = { 1, 0 };
907 Объявляет — limb_type y[3] = { 0, 1 };
908 Объявляет — std::size_t i = 0;
910 Ветка препроцессора — #ifdef BOOST_MP_GCD_DEBUG
911   Объявляет — cpp_int UU, VV;
912   Записывает в UU значение U
913   Записывает в VV значение V
923 Объявляет — double_limb_type old_u, old_v;
924 Цикл с условием — while (true)
926   Объявляет — limb_type q = static_cast<limb_type>(u >> bits_per_limb) / static_cast<limb_type>(v >> bits_per_limb);
927   Записывает в x[2] значение x[0] + q * x[1]
928   Записывает в y[2] значение y[0] + q * y[1]
929   Объявляет — double_limb_type tu = u;
930   Записывает в old_u значение u
931   Записывает в old_v значение v
932   Записывает в u значение v
933   Объявляет — double_limb_type t = q * v;
934   Если (tu < t)
936     Операция — ++i
937     Выходит из ближайшего цикла или switch — break;
939   Записывает в v значение tu - t
940   Операция — ++i
941   Вызывает BOOST_MP_ASSERT((u <= v) || (t / q == old_v))
942   Если (u <= v)
945     Выходит из ближайшего цикла или switch — break;
947   Если ((i & 1u) == 0)
949     Если ((static_cast<limb_type>(v >> bits_per_limb) < x[2]) || ((static_cast<limb_type>(u >> bits_per_limb) - static_cast<limb_type>(v >> bits_per_limb)) < (y[2] + y[1])))
950       Выходит из ближайшего цикла или switch — break;
952   Иначе
954     Если ((static_cast<limb_type>(v >> bits_per_limb) < y[2]) || ((static_cast<limb_type>(u >> bits_per_limb) - static_cast<limb_type>(v >> bits_per_limb)) < (x[2] + x[1])))
955       Выходит из ближайшего цикла или switch — break;
957   Ветка препроцессора — #ifdef BOOST_MP_GCD_DEBUG
958     Вызывает BOOST_MP_ASSERT(q == UU / VV)
959     Обновляет UU операцией %= с VV
960     Вызывает UU.swap(VV)
962   Записывает в x[0] значение x[1]
963   Записывает в x[1] значение x[2]
964   Записывает в y[0] значение y[1]
965   Записывает в y[1] значение y[2]
970 Операция — --i
971 Записывает в u значение old_u
972 Записывает в v значение old_v
976 Цикл с условием — while (true)
978   Объявляет — double_limb_type q = 1u;
979   Объявляет — double_limb_type tt = u;
980   Вызывает divide_subtract(q, u, v)
981   Вызывает std::swap(u, v)
982   Записывает в tt значение y[0] + q * static_cast<double_limb_type>(y[1])
987   Если (tt >> bits_per_limb)
989     Операция — ++i
990     Выходит из ближайшего цикла или switch — break;
992   Записывает в x[2] значение static_cast<limb_type>(x[0] + static_cast<double_limb_type>(q * x[1]))
993   Записывает в y[2] значение static_cast<limb_type>(tt)
994   Операция — ++i
995   Если ((i & 1u) == 0)
997     Вызывает BOOST_MP_ASSERT(u > v)
998     Если ((v < x[2]) || ((u - v) < (static_cast<double_limb_type>(y[2]) + y[1])))
999       Выходит из ближайшего цикла или switch — break;
1001   Иначе
1003     Вызывает BOOST_MP_ASSERT(u > v)
1004     Если ((v < y[2]) || ((u - v) < (static_cast<double_limb_type>(x[2]) + x[1])))
1005       Выходит из ближайшего цикла или switch — break;
1007   Ветка препроцессора — #ifdef BOOST_MP_GCD_DEBUG
1008     Вызывает BOOST_MP_ASSERT(q == UU / VV)
1009     Обновляет UU операцией %= с VV
1010     Вызывает UU.swap(VV)
1012   Записывает в x[0] значение x[1]
1013   Записывает в x[1] значение x[2]
1014   Записывает в y[0] значение y[1]
1015   Записывает в y[1] значение y[2]
1017 Если (i == 1)
1020   Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t;
1021   Вызывает eval_modulus(t, U, V)
1022   Вызывает U.swap(V)
1023   Вызывает V.swap(t)
1024   Завершает вызов без значения
1038 Объявляет — std::size_t ts = U.size() + 1;
1039 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t1(storage, ts), t2(storage, ts), t3(storage, ts);
1040 Вызывает eval_multiply(t1, U, x[0])
1041 Вызывает eval_multiply(t2, V, y[0])
1042 Вызывает eval_multiply(t3, U, x[1])
1043 Если ((i & 1u) == 0)
1045   Если (x[0] == 0)
1046     Записывает в U значение t2
1047   Иначе
1049     Вызывает BOOST_MP_ASSERT(t2.compare(t1) >= 0)
1050     Вызывает eval_subtract(U, t2, t1)
1051     Вызывает BOOST_MP_ASSERT(U.sign() == false)
1054 Иначе
1056   Вызывает BOOST_MP_ASSERT(t1.compare(t2) >= 0)
1057   Вызывает eval_subtract(U, t1, t2)
1058   Вызывает BOOST_MP_ASSERT(U.sign() == false)
1060 Вызывает eval_multiply(t2, V, y[1])
1061 Если (i & 1u)
1063   Если (x[1] == 0)
1064     Записывает в V значение t2
1065   Иначе
1067     Вызывает BOOST_MP_ASSERT(t2.compare(t3) >= 0)
1068     Вызывает eval_subtract(V, t2, t3)
1069     Вызывает BOOST_MP_ASSERT(V.sign() == false)
1072 Иначе
1074   Вызывает BOOST_MP_ASSERT(t3.compare(t2) >= 0)
1075   Вызывает eval_subtract(V, t3, t2)
1076   Вызывает BOOST_MP_ASSERT(V.sign() == false)
1078 Вызывает BOOST_MP_ASSERT(U.compare(V) >= 0)
1079 Вызывает BOOST_MP_ASSERT(lu > eval_msb(U))
1080 Ветка препроцессора — #ifdef BOOST_MP_GCD_DEBUG
1082   Вызывает BOOST_MP_ASSERT(UU == U)
1083   Вызывает BOOST_MP_ASSERT(VV == V)
1085   Объявляет — extern std::size_t total_lehmer_gcd_calls;
1086   Объявляет — extern std::size_t total_lehmer_gcd_bits_saved;
1087   Объявляет — extern std::size_t total_lehmer_gcd_cycles;
1089   Операция — ++total_lehmer_gcd_calls
1090   Обновляет total_lehmer_gcd_bits_saved операцией += с lu - eval_msb(U)
1091   Обновляет total_lehmer_gcd_cycles операцией += с i
1093 Если (lu < 2048)
1103   Если ((U.limbs()[0] & 1u) == 0)
1105     Вызывает eval_right_shift(U, eval_lsb(U))
1106     Если (U.compare(V) < 0)
1107       Вызывает U.swap(V)
1109   Иначе
1109     Если ((V.limbs()[0] & 1u) == 0)
1111       Вызывает eval_right_shift(V, eval_lsb(V))
1114 Вызывает storage.deallocate(ts * 3)
```

<a id="sym-1700686"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1121 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_gcd(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & b)
```

AST с фрагментами · строки 1121–1224

```
1126 Объявляет — using default_ops::eval_get_sign;
1127 Объявляет — using default_ops::eval_is_zero;
1128 Объявляет — using default_ops::eval_lsb;
1130 Если (a.size() == 1)
1132   Вызывает eval_gcd(result, b, *a.limbs())
1133   Завершает вызов без значения
1135 Если (b.size() == 1)
1137   Вызывает eval_gcd(result, a, *b.limbs())
1138   Завершает вызов без значения
1140 Объявляет — std::size_t temp_size = (std::max)(a.size(), b.size()) + 1;
1141 Объявляет — typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::scoped_shared_storage storage(a, temp_size * 6);
1143 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> U(storage, temp_size);
1144 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> V(storage, temp_size);
1145 Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t(storage, temp_size);
1146 Записывает в U значение a
1147 Записывает в V значение b
1149 Объявляет — int s = eval_get_sign(U);
1152 Если (s < 0)
1154   Вызывает U.negate()
1156 Иначе
1156   Если (s == 0)
1158     Записывает в result значение V
1159     Завершает вызов без значения
1161 Записывает в s значение eval_get_sign(V)
1162 Если (s < 0)
1164   Вызывает V.negate()
1166 Иначе
1166   Если (s == 0)
1168     Записывает в result значение U
1169     Завершает вызов без значения
1174 Объявляет — std::size_t us = eval_lsb(U);
1175 Объявляет — std::size_t vs = eval_lsb(V);
1176 Объявляет — std::size_t shift = (std::min)(us, vs);
1177 Если (us)
1178   Вызывает eval_right_shift(U, us)
1179 Если (vs)
1180   Вызывает eval_right_shift(V, vs)
1182 Если (U.compare(V) < 0)
1183   Вызывает U.swap(V)
1185 Цикл с условием — while (!eval_is_zero(V))
1187   Если (U.size() <= 2)
1194     Если (U.size() == 1)
1195       Записывает в U значение eval_gcd(*V.limbs(), *U.limbs())
1196     Иначе
1198       Объявляет — double_limb_type i = U.limbs()[0] | (static_cast<double_limb_type>(U.limbs()[1]) << sizeof(limb_type) * CHAR_BIT);
1199       Объявляет — double_limb_type j = (V.size() == 1) ? *V.limbs() : V.limbs()[0] | (static_cast<double_limb_type>(V.limbs()[1]) << sizeof(limb_type) * CHAR_BIT);
1200       Записывает в U значение eval_gcd(i, j)
1202     Выходит из ближайшего цикла или switch — break;
1204   Объявляет — std::size_t lu = eval_msb(U) + 1;
1205   Объявляет — std::size_t lv = eval_msb(V) + 1;
1206   Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
1207     Если (!BOOST_MP_IS_CONST_EVALUATED(lu) && (lu - lv <= bits_per_limb / 2))
1209       Если (lu - lv <= bits_per_limb / 2)
1212         Вызывает eval_gcd_lehmer(U, V, lu, storage)
1214       Иначе
1216         Вызывает eval_modulus(t, U, V)
1217         Вызывает U.swap(V)
1218         Вызывает V.swap(t)
1221 Записывает в result значение U
1222 Если (shift)
1223   Вызывает eval_left_shift(result, shift)
```

<a id="sym-1700687"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1230 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_gcd(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & b)
```

AST · строки 1230–1234

```
1232 Записывает в *result.limbs() значение boost::multiprecision::detail::constexpr_gcd(*a.limbs(), *b.limbs())
1233 Вызывает result.sign(false)
```

<a id="sym-1700688"></a>

## boost::multiprecision::backends::eval_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1238 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value && (Checked1==unchecked)>::type boost::multiprecision::backends::eval_lcm(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & b)
```

AST · строки 1238–1243

```
1240 Записывает в *result.limbs() значение boost::multiprecision::detail::constexpr_lcm(*a.limbs(), *b.limbs())
1241 Вызывает result.normalize()
1242 Вызывает result.sign(false)
```

<a id="sym-1700689"></a>

## boost::multiprecision::backends::conversion_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1245 · function

```
void boost::multiprecision::backends::conversion_overflow(const std::integral_constant<int,checked> &)
```

AST · строки 1245–1248

```
1247 Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Overflow in conversion to narrower type"))
```

<a id="sym-1700690"></a>

## boost::multiprecision::backends::conversion_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1249 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::conversion_overflow(const std::integral_constant<int,unchecked> &)
```

AST · строки 1249–1249

```
1249 Пустое тело функции.
```

<a id="sym-1700691"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1260 · function

```
boost::multiprecision::backends::eval_convert_to(float * result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val)
```

AST · строки 1260–1267

```
1262 Объявляет — float f = static_cast<std::uint64_t>((*val.limbs()) >> 64);
1263 Записывает в *result значение std::ldexp(f, 64)
1264 Обновляет *result операцией += с static_cast<std::uint64_t>((*val.limbs()))
1265 Если (val.sign())
1266   Записывает в *result значение -*result
```

<a id="sym-1700692"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1271 · function

```
boost::multiprecision::backends::eval_convert_to(double * result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val)
```

AST · строки 1271–1278

```
1273 Объявляет — float f = static_cast<std::uint64_t>((*val.limbs()) >> 64);
1274 Записывает в *result значение std::ldexp(f, 64)
1275 Обновляет *result операцией += с static_cast<std::uint64_t>((*val.limbs()))
1276 Если (val.sign())
1277   Записывает в *result значение -*result
```

<a id="sym-1700693"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1282 · function

```
boost::multiprecision::backends::eval_convert_to(long double * result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val)
```

AST · строки 1282–1289

```
1284 Объявляет — float f = static_cast<std::uint64_t>((*val.limbs()) >> 64);
1285 Записывает в *result значение std::ldexp(f, 64)
1286 Обновляет *result операцией += с static_cast<std::uint64_t>((*val.limbs()))
1287 Если (val.sign())
1288   Записывает в *result значение -*result
```

<a id="sym-1700694"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1295 · function

```
boost::multiprecision::backends::eval_convert_to(R * result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val)
```

AST с фрагментами · строки 1295–1335

```
1297 Вложенное определение — BOOST_IF_CONSTEXPR(std::numeric_limits<R>::is_specialized)
1326 Операция — else { *result = static_cast<R>(*val.limbs())
1329 Если (val.isneg())
1331   Вызывает check_is_negative(std::integral_constant<bool, (boost::multiprecision::detail::is_signed<R>::value && boost::multiprecision::detail::is_integral<R>::value) || (number_category<R>::value == number_kind_floating_point) > ())
1332   Записывает в *result значение negate_integer(*result, std::integral_constant<bool, is_signed_number<R>::value || (number_category<R>::value == number_kind_floating_point) > ())
```

<a id="sym-1700695"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1340 · function

```
boost::multiprecision::backends::eval_convert_to(R * result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val)
```

AST с фрагментами · строки 1340–1356

```
1342 Вложенное определение — BOOST_IF_CONSTEXPR(std::numeric_limits<R>::is_specialized)
1354 Объявляет — else *result = static_cast<R>(*val.limbs());
```

<a id="sym-1700696"></a>

## boost::multiprecision::backends::eval_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1360 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value,std::size_t>::type boost::multiprecision::backends::eval_lsb(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a)
```

AST · строки 1360–1375

```
1362 Объявляет — using default_ops::eval_get_sign;
1363 Если (eval_get_sign(a) == 0)
1365   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
1367 Если (a.sign())
1369   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
1374 Возвращает boost::multiprecision::detail::find_lsb(*a.limbs())
```

<a id="sym-1700697"></a>

## boost::multiprecision::backends::eval_msb_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1379 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value,std::size_t>::type boost::multiprecision::backends::eval_msb_imp(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a)
```

AST · строки 1379–1385

```
1384 Возвращает boost::multiprecision::detail::find_msb(*a.limbs())
```

<a id="sym-1700698"></a>

## boost::multiprecision::backends::eval_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1389 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value,std::size_t>::type boost::multiprecision::backends::eval_msb(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a)
```

AST · строки 1389–1401

```
1391 Объявляет — using default_ops::eval_get_sign;
1392 Если (eval_get_sign(a) == 0)
1394   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
1396 Если (a.sign())
1398   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
1400 Возвращает eval_msb_imp(a)
```

<a id="sym-1700699"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1404 · function

```
BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::backends::hash_value(const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & val)
```

Границы Ctags · строки 1404–1413

```
1406 Объявляет — std::size_t result = 0;
1407 Цикл — for (std::size_t i = 0; i < val.size(); ++i)
1409   Вызывает boost::multiprecision::detail::hash_combine(result, val.limbs()[i])
1411 Вызывает boost::multiprecision::detail::hash_combine(result, val.sign())
1412 Возвращает result
```

<a id="sym-1700700"></a>

## boost::multiprecision::detail::constexpr_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1425 · function

```
BOOST_CXX14_CONSTEXPR T boost::multiprecision::detail::constexpr_gcd(T a,T b)
```

Возвращает результат boost::integer::gcd с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1425–1428

```
1427 Возвращает boost::integer::gcd(a, b)
```

<a id="sym-1700701"></a>

## boost::multiprecision::detail::constexpr_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/misc.hpp, строка 1431 · function

```
BOOST_CXX14_CONSTEXPR T boost::multiprecision::detail::constexpr_lcm(T a,T b)
```

Возвращает результат boost::integer::lcm с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1431–1434

```
1433 Возвращает boost::integer::lcm(a, b)
```

<a id="sym-1700702"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 30 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const limb_type & val)
```

AST · строки 30–67

```
35 Если (!val)
37   Записывает в result значение static_cast<limb_type>(0)
38   Завершает вызов без значения
40 Если ((void*)&a != (void*)&result)
41   Вызывает result.resize(a.size(), a.size())
42 Объявляет — double_limb_type carry = 0;
43 Объявляет — typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_pointer p = result.limbs();
44 Объявляет — typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_pointer pe = result.limbs() + result.size();
45 Объявляет — typename cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2>::const_limb_pointer pa = a.limbs();
46 Цикл с условием — while (p != pe)
48   Обновляет carry операцией += с static_cast<double_limb_type>(*pa) * static_cast<double_limb_type>(val)
49   Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
50     Записывает в *p значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
51     Ветка препроцессора — #else
52       Записывает в *p значение static_cast<limb_type>(carry)
54   Обновляет carry операцией >>= с cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits
55   Операция — ++p, ++pa
57 Если (carry)
59   Объявляет — std::size_t i = result.size();
60   Вызывает result.resize(i + 1, i + 1)
61   Если (result.size() > i)
62     Записывает в result.limbs()[i] значение static_cast<limb_type>(carry)
64 Вызывает result.sign(a.sign())
65 Если (is_fixed_precision<cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> >::value)
66   Вызывает result.normalize()
```

<a id="sym-1700703"></a>

## boost::multiprecision::backends::resize_for_carry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 75 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::resize_for_carry(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> &,std::size_t)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1700704"></a>

## boost::multiprecision::backends::resize_for_carry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 78 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::resize_for_carry(cpp_int_backend<MinBits1,MaxBits1,SignType1,checked,Allocator1> & result,std::size_t required)
```

AST · строки 78–82

```
80 Если (result.size() < required)
81   Вызывает result.resize(required, required)
```

<a id="sym-1700705"></a>

## boost::multiprecision::backends::multiply_karatsuba

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 98 · function

```
void boost::multiprecision::backends::multiply_karatsuba(cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator> & result,const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator> & a,const cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator> & b,typename cpp_int_backend<MinBits,MaxBits,signed_magnitude,Checked,Allocator>::scoped_shared_storage & storage)
```

AST · строки 98–215

```
104 Операция — using cpp_int_type = cpp_int_backend<MinBits, MaxBits, signed_magnitude, Checked, Allocator>;
106 Объявляет — std::size_t as = a.size();
107 Объявляет — std::size_t bs = b.size();
112 Если ((as < karatsuba_cutoff) || (bs < karatsuba_cutoff))
114   Вызывает eval_multiply(result, a, b)
115   Завершает вызов без значения
120 Объявляет — std::size_t n = (as > bs ? as : bs) / 2 + 1;
135 Объявляет — std::size_t sz = (std::min)(as, n);
136 Объявляет — const cpp_int_type a_l(a.limbs(), 0, sz);
138 Записывает в sz значение (std::min)(bs, n)
139 Объявляет — const cpp_int_type b_l(b.limbs(), 0, sz);
141 Объявляет — limb_type zero = 0;
142 Объявляет — const cpp_int_type a_h(as > n ? a.limbs() + n : &zero, 0, as > n ? as - n : 1);
143 Объявляет — const cpp_int_type b_h(bs > n ? b.limbs() + n : &zero, 0, bs > n ? bs - n : 1);
154 Объявляет — cpp_int_type t1(storage, 2 * n + 2);
155 Объявляет — cpp_int_type t2(storage, n + 1);
156 Объявляет — cpp_int_type t3(storage, n + 1);
165 Объявляет — cpp_int_type result_low(result.limbs(), 0, 2 * n);
166 Объявляет — cpp_int_type result_high(result.limbs(), 2 * n, result.size() - 2 * n);
170 Вызывает multiply_karatsuba(result_low, a_l, b_l, storage)
178 Цикл — for (std::size_t i = result_low.size(); i < 2 * n; ++i)
179   Записывает в result.limbs()[i] значение 0
183 Вызывает multiply_karatsuba(result_high, a_h, b_h, storage)
184 Цикл — for (std::size_t i = result_high.size() + 2 * n; i < result.size(); ++i)
185   Записывает в result.limbs()[i] значение 0
189 Вызывает add_unsigned(t2, a_l, a_h)
190 Вызывает add_unsigned(t3, b_l, b_h)
191 Вызывает multiply_karatsuba(t1, t2, t3, storage)
200 Вызывает subtract_unsigned(t1, t1, result_high)
201 Вызывает subtract_unsigned(t1, t1, result_low)
207 Объявляет — cpp_int_type result_alias(result.limbs(), n, result.size() - n);
208 Вызывает add_unsigned(result_alias, result_alias, t1)
212 Вызывает storage.deallocate(t1.capacity() + t2.capacity() + t3.capacity())
214 Вызывает result.normalize()
```

<a id="sym-1700706"></a>

## boost::multiprecision::backends::karatsuba_storage_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 217 · function

```
std::size_t boost::multiprecision::backends::karatsuba_storage_size(std::size_t s)
```

AST · строки 217–230

```
229 Возвращает 5 * s
```

<a id="sym-1700707"></a>

## boost::multiprecision::backends::setup_karatsuba

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 241 · function

```
std::enable_if<!is_fixed_precision<cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator>>::value>::type boost::multiprecision::backends::setup_karatsuba(cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator> & result,const cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator> & a,const cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator> & b)
```

AST · строки 241–266

```
246 Объявляет — std::size_t as = a.size();
247 Объявляет — std::size_t bs = b.size();
248 Объявляет — std::size_t s = as > bs ? as : bs;
249 Объявляет — std::size_t storage_size = karatsuba_storage_size(s);
250 Если (storage_size < 300)
257   Объявляет — limb_type limbs[300];
258   Объявляет — typename cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>::scoped_shared_storage storage(limbs, storage_size);
259   Вызывает multiply_karatsuba(result, a, b, storage)
261 Иначе
263   Объявляет — typename cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator>::scoped_shared_storage storage(result.allocator(), storage_size);
264   Вызывает multiply_karatsuba(result, a, b, storage)
```

<a id="sym-1700708"></a>

## boost::multiprecision::backends::setup_karatsuba

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 270 · function

```
boost::multiprecision::backends::setup_karatsuba(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const cpp_int_backend<MinBits3,MaxBits3,SignType3,Checked3,Allocator3> & b)
```

AST · строки 270–314

```
283 Операция — using variable_precision_type = cpp_int_backend<0, 0, signed_magnitude, unchecked, std::allocator<limb_type> >;
284 Объявляет — variable_precision_type a_t(a.limbs(), 0, a.size()), b_t(b.limbs(), 0, b.size());
285 Объявляет — std::size_t as = a.size();
286 Объявляет — std::size_t bs = b.size();
287 Объявляет — std::size_t s = as > bs ? as : bs;
288 Объявляет — std::size_t sz = as + bs;
289 Объявляет — std::size_t storage_size = karatsuba_storage_size(s);
291 Если (!is_fixed_precision<cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> >::value || (sz * sizeof(limb_type) * CHAR_BIT <= MaxBits1))
294   Вызывает result.resize(sz, sz)
295   Объявляет — variable_precision_type t(result.limbs(), 0, result.size());
296   Объявляет — typename variable_precision_type::scoped_shared_storage storage(t.allocator(), storage_size);
297   Вызывает multiply_karatsuba(t, a_t, b_t, storage)
298   Вызывает result.resize(t.size(), t.size())
300 Иначе
306   Объявляет — typename variable_precision_type::scoped_shared_storage storage(variable_precision_type::allocator_type(), sz + storage_size);
307   Объявляет — variable_precision_type t(storage, sz);
308   Вызывает multiply_karatsuba(t, a_t, b_t, storage)
312   Записывает в result значение t
```

<a id="sym-1700709"></a>

## boost::multiprecision::backends::setup_karatsuba

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 317 · function

```
boost::multiprecision::backends::setup_karatsuba(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const cpp_int_backend<MinBits3,MaxBits3,SignType3,Checked3,Allocator3> & b)
```

AST · строки 317–337

```
325 Операция — using variable_precision_type = cpp_int_backend<0, 0, signed_magnitude, unchecked, std::allocator<limb_type> >;
326 Объявляет — variable_precision_type a_t(a.limbs(), 0, a.size()), b_t(b.limbs(), 0, b.size());
327 Объявляет — std::size_t as = a.size();
328 Объявляет — std::size_t bs = b.size();
329 Объявляет — std::size_t s = as > bs ? as : bs;
330 Объявляет — std::size_t sz = as + bs;
331 Объявляет — std::size_t storage_size = karatsuba_storage_size(s);
333 Вызывает result.resize(sz, sz)
334 Объявляет — variable_precision_type t(result.limbs(), 0, result.size());
335 Объявляет — typename variable_precision_type::scoped_shared_storage storage(t.allocator(), storage_size);
336 Вызывает multiply_karatsuba(t, a_t, b_t, storage)
```

<a id="sym-1700710"></a>

## boost::multiprecision::backends::eval_multiply_comba

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 341 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_multiply_comba(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const cpp_int_backend<MinBits3,MaxBits3,SignType3,Checked3,Allocator3> & b)
```

AST · строки 341–388

```
351 Объявляет — std::ptrdiff_t as = a.size(), bs = b.size(), rs = result.size();
354 Объявляет — typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_pointer pr = result.limbs();
356 Объявляет — double_limb_type carry = 0, temp = 0;
358 Объявляет — limb_type overflow = 0;
359 Объявляет — const std::size_t limb_bits = sizeof(limb_type) * CHAR_BIT;
360 Объявляет — const bool must_throw = rs < as + bs - 1;
361 Цикл — for (std::ptrdiff_t r = 0, lim = (std::min)(rs, as + bs - 1); r < lim; ++r, overflow = 0)
363   Объявляет — std::ptrdiff_t i = r >= as ? as - 1 : r, j = r - i, k = i < bs - j ? i + 1 : bs - j;
367   Объявляет — typename cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2>::const_limb_pointer pa = a.limbs() + i;
368   Объявляет — typename cpp_int_backend<MinBits3, MaxBits3, SignType3, Checked3, Allocator3>::const_limb_pointer pb = b.limbs() + j;
370   Записывает в temp значение carry
371   Обновляет carry операцией += с static_cast<double_limb_type>(*(pa)) * (*(pb))
372   Обновляет overflow операцией += с carry < temp
373   Цикл — for (--k; k; k--)
375     Записывает в temp значение carry
376     Обновляет carry операцией += с static_cast<double_limb_type>(*(--pa)) * (*(++pb))
377     Обновляет overflow операцией += с carry < temp
379   Записывает в *(pr++) значение static_cast<limb_type>(carry)
380   Записывает в carry значение (static_cast<double_limb_type>(overflow) << limb_bits) | (carry >> limb_bits)
382 Если (carry || must_throw)
384   Вызывает resize_for_carry(result, as + bs)
385   Если (static_cast<int>(result.size()) >= as + bs)
386     Записывает в *pr значение static_cast<limb_type>(carry)
```

<a id="sym-1700711"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 391 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const cpp_int_backend<MinBits3,MaxBits3,SignType3,Checked3,Allocator3> & b)
```

AST с фрагментами · строки 391–528

```
405 Объявляет — std::size_t as = a.size();
406 Объявляет — std::size_t bs = b.size();
407 Объявляет — typename cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2>::const_limb_pointer pa = a.limbs();
408 Объявляет — typename cpp_int_backend<MinBits3, MaxBits3, SignType3, Checked3, Allocator3>::const_limb_pointer pb = b.limbs();
409 Если (as == 1)
411   Объявляет — bool s = b.sign() != a.sign();
412   Если (bs == 1)
414     Записывает в result значение static_cast<double_limb_type>(*pa) * static_cast<double_limb_type>(*pb)
416   Иначе
418     Объявляет — limb_type l = *pa;
419     Вызывает eval_multiply(result, b, l)
421   Вызывает result.sign(s)
422   Завершает вызов без значения
424 Если (bs == 1)
426   Объявляет — bool s = b.sign() != a.sign();
427   Объявляет — limb_type l = *pb;
428   Вызывает eval_multiply(result, a, l)
429   Вызывает result.sign(s)
430   Завершает вызов без значения
433 Если ((void*)&result == (void*)&a)
435   Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t(a);
436   Вызывает eval_multiply(result, t, b)
437   Завершает вызов без значения
439 Если ((void*)&result == (void*)&b)
441   Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t(b);
442   Вызывает eval_multiply(result, a, t)
443   Завершает вызов без значения
446 Объявляет — constexpr double_limb_type limb_max = static_cast<double_limb_type>(~static_cast<limb_type>(0u));
447 Объявляет — constexpr double_limb_type double_limb_max = static_cast<double_limb_type>(~static_cast<double_limb_type>(0u));
449 Вызывает result.resize(as + bs, as + bs - 1)
450 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
451   Если (!BOOST_MP_IS_CONST_EVALUATED(as) && (as >= karatsuba_cutoff && bs >= karatsuba_cutoff))
453     Если (as >= karatsuba_cutoff && bs >= karatsuba_cutoff)
456       Вызывает setup_karatsuba(result, a, b)
460       Вызывает result.sign(a.sign() != b.sign())
461       Завершает вызов без значения
463   Объявляет — typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_pointer pr = result.limbs();
464   Операция — static_assert(double_limb_max - 2 * limb_max >= limb_max * limb_max, "failed limb size sanity check");
466   Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
467     Если (BOOST_MP_IS_CONST_EVALUATED(as))
469       Цикл — for (std::size_t i = 0; i < result.size(); ++i)
470         Записывает в pr[i] значение 0
472     Фрагмент с неоднозначным синтаксисом — else
474   Вызывает std::memset(pr, 0, result.size() * sizeof(limb_type))
476   Ветка препроцессора — #if defined(BOOST_MP_COMBA)
482     Вызывает eval_multiply_comba(result, a, b)
483     Ветка препроцессора — #else
485       Объявляет — double_limb_type carry = 0;
486       Цикл — for (std::size_t i = 0; i < as; ++i)
488         Вызывает BOOST_MP_ASSERT(result.size() > i)
489         Объявляет — std::size_t inner_limit = !is_fixed_precision<cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> >::value ? bs : (std::min)(result.size() - i, bs);
490         Объявляет — std::size_t j = 0;
491         Цикл — for (; j < inner_limit; ++j)
493           Вызывает BOOST_MP_ASSERT(i + j < result.size())
494           Ветка препроцессора — #if (!defined(__GLIBCXX__) && !defined(__GLIBCPP__)) || !BOOST_WORKAROUND(BOOST_GCC_VERSION, <= 50100)
495             Вызывает BOOST_MP_ASSERT(!std::numeric_limits<double_limb_type>::is_specialized || ((std::numeric_limits<double_limb_type>::max)() - carry > static_cast<double_limb_type>(cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::max_limb_value) * static_cast<double_limb_type>(cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::max_limb_value)))
498           Обновляет carry операцией += с static_cast<double_limb_type>(pa[i]) * static_cast<double_limb_type>(pb[j])
499           Вызывает BOOST_MP_ASSERT(!std::numeric_limits<double_limb_type>::is_specialized || ((std::numeric_limits<double_limb_type>::max)() - carry >= pr[i + j]))
500           Обновляет carry операцией += с pr[i + j]
501           Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
502             Записывает в pr[i + j] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
503             Ветка препроцессора — #else
504               Записывает в pr[i + j] значение static_cast<limb_type>(carry)
506           Обновляет carry операцией >>= с cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::limb_bits
507           Вызывает BOOST_MP_ASSERT(carry <= (cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::max_limb_value))
509         Если (carry)
511           Вызывает resize_for_carry(result, i + j + 1)
512           Если (i + j < result.size())
512             Операция — 
513           Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
514             Записывает в pr[i + j] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
515             Ветка препроцессора — #else
516               Записывает в pr[i + j] значение static_cast<limb_type>(carry)
519         Записывает в carry значение 0
523   Вызывает result.normalize()
527   Вызывает result.sign(a.sign() != b.sign())
```

<a id="sym-1700712"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 532 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a)
```

Передаёт управление eval_multiply с аргументами result, result, a. Сам вызов записан как отдельная инструкция.

AST · строки 532–538

```
537 Вызывает eval_multiply(result, result, a)
```

<a id="sym-1700713"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 542 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const limb_type & val)
```

Передаёт управление eval_multiply с аргументами result, result, val. Сам вызов записан как отдельная инструкция.

AST · строки 542–546

```
545 Вызывает eval_multiply(result, result, val)
```

<a id="sym-1700714"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 550 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const double_limb_type & val)
```

AST · строки 550–573

```
559 Если (val <= (std::numeric_limits<limb_type>::max)())
561   Вызывает eval_multiply(result, a, static_cast<limb_type>(val))
563 Иначе
565   Ветка препроцессора — #if BOOST_MP_ENDIAN_LITTLE_BYTE && !defined(BOOST_MP_TEST_NO_LE)
566     Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t(val);
567     Ветка препроцессора — #else
568       Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t;
569       Записывает в t значение val
571   Вызывает eval_multiply(result, a, t)
```

<a id="sym-1700715"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 577 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const double_limb_type & val)
```

Передаёт управление eval_multiply с аргументами result, result, val. Сам вызов записан как отдельная инструкция.

AST · строки 577–581

```
580 Вызывает eval_multiply(result, result, val)
```

<a id="sym-1700716"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 585 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const signed_limb_type & val)
```

AST · строки 585–598

```
591 Если (val > 0)
592   Вызывает eval_multiply(result, a, static_cast<limb_type>(val))
593 Иначе
595   Вызывает eval_multiply(result, a, static_cast<limb_type>(boost::multiprecision::detail::unsigned_abs(val)))
596   Вызывает result.negate()
```

<a id="sym-1700717"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 602 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const signed_limb_type & val)
```

Передаёт управление eval_multiply с аргументами result, result, val. Сам вызов записан как отдельная инструкция.

AST · строки 602–606

```
605 Вызывает eval_multiply(result, result, val)
```

<a id="sym-1700718"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 610 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> & a,const signed_double_limb_type & val)
```

AST · строки 610–640

```
619 Если (val > 0)
621   Если (val <= (std::numeric_limits<limb_type>::max)())
623     Вызывает eval_multiply(result, a, static_cast<limb_type>(val))
624     Завершает вызов без значения
627 Иначе
627   Если (val >= -static_cast<signed_double_limb_type>((std::numeric_limits<limb_type>::max)()))
629     Вызывает eval_multiply(result, a, static_cast<limb_type>(boost::multiprecision::detail::unsigned_abs(val)))
630     Вызывает result.negate()
631     Завершает вызов без значения
633 Ветка препроцессора — #if BOOST_MP_ENDIAN_LITTLE_BYTE && !defined(BOOST_MP_TEST_NO_LE)
634   Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t(val);
635   Ветка препроцессора — #else
636     Объявляет — cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> t;
637     Записывает в t значение val
639 Вызывает eval_multiply(result, a, t)
```

<a id="sym-1700719"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 644 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const signed_double_limb_type & val)
```

Передаёт управление eval_multiply с аргументами result, result, val. Сам вызов записан как отдельная инструкция.

AST · строки 644–651

```
650 Вызывает eval_multiply(result, result, val)
```

<a id="sym-1700720"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 659 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & o)
```

AST с фрагментами · строки 659–666

```
663 Записывает в *result.limbs() значение detail::checked_multiply(*result.limbs(), *o.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
664 Вызывает result.sign(result.sign() != o.sign())
665 Вызывает result.normalize()
```

<a id="sym-1700721"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 671 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & o)
```

AST с фрагментами · строки 671–677

```
675 Записывает в *result.limbs() значение detail::checked_multiply(*result.limbs(), *o.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
676 Вызывает result.normalize()
```

<a id="sym-1700722"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 682 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & b)
```

AST с фрагментами · строки 682–690

```
687 Записывает в *result.limbs() значение detail::checked_multiply(*a.limbs(), *b.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
688 Вызывает result.sign(a.sign() != b.sign())
689 Вызывает result.normalize()
```

<a id="sym-1700723"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 695 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & a,const cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & b)
```

AST с фрагментами · строки 695–702

```
700 Записывает в *result.limbs() значение detail::checked_multiply(*a.limbs(), *b.limbs(), typename cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1>::checked_type())
701 Вызывает result.normalize()
```

<a id="sym-1700724"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 710 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,signed_double_limb_type a,signed_double_limb_type b)
```

AST · строки 710–758

```
714 Объявляет — constexpr signed_double_limb_type mask = static_cast<signed_double_limb_type>(~static_cast<limb_type>(0));
715 Объявляет — constexpr std::size_t limb_bits = static_cast<std::size_t>(sizeof(limb_type) * CHAR_BIT);
717 Объявляет — bool s = false;
718 Если (a < 0)
720   Записывает в a значение -a
721   Записывает в s значение true
723 Если (b < 0)
725   Записывает в b значение -b
726   Записывает в s значение !s
728 Объявляет — double_limb_type w = a & mask;
729 Объявляет — double_limb_type x = static_cast<double_limb_type>(a >> limb_bits);
730 Объявляет — double_limb_type y = b & mask;
731 Объявляет — double_limb_type z = static_cast<double_limb_type>(b >> limb_bits);
733 Вызывает result.resize(4, 4)
734 Объявляет — limb_type* pr = result.limbs();
736 Объявляет — double_limb_type carry = w * y;
737 Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
738   Записывает в pr[0] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
739   Обновляет carry операцией >>= с limb_bits
740   Обновляет carry операцией += с w * z + x * y
741   Записывает в pr[1] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
742   Обновляет carry операцией >>= с limb_bits
743   Обновляет carry операцией += с x * z
744   Записывает в pr[2] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
745   Записывает в pr[3] значение static_cast<limb_type>(carry >> limb_bits)
746   Ветка препроцессора — #else
747     Записывает в pr[0] значение static_cast<limb_type>(carry)
748     Обновляет carry операцией >>= с limb_bits
749     Обновляет carry операцией += с w * z + x * y
750     Записывает в pr[1] значение static_cast<limb_type>(carry)
751     Обновляет carry операцией >>= с limb_bits
752     Обновляет carry операцией += с x * z
753     Записывает в pr[2] значение static_cast<limb_type>(carry)
754     Записывает в pr[3] значение static_cast<limb_type>(carry >> limb_bits)
756 Вызывает result.sign(s)
757 Вызывает result.normalize()
```

<a id="sym-1700725"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 763 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!is_trivial_cpp_int<cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1>>::value>::type boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,double_limb_type a,double_limb_type b)
```

AST · строки 763–808

```
767 Объявляет — constexpr signed_double_limb_type mask = static_cast<signed_double_limb_type>(~static_cast<limb_type>(0));
768 Объявляет — constexpr std::size_t limb_bits = static_cast<std::size_t>(sizeof(limb_type) * CHAR_BIT);
770 Объявляет — double_limb_type w = a & mask;
771 Объявляет — double_limb_type x = a >> limb_bits;
772 Объявляет — double_limb_type y = b & mask;
773 Объявляет — double_limb_type z = b >> limb_bits;
775 Вызывает result.resize(4, 4)
776 Объявляет — limb_type* pr = result.limbs();
778 Объявляет — double_limb_type carry = w * y;
779 Ветка препроцессора — #ifdef __MSVC_RUNTIME_CHECKS
780   Записывает в pr[0] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
781   Обновляет carry операцией >>= с limb_bits
782   Обновляет carry операцией += с w * z
783   Записывает в pr[1] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
784   Обновляет carry операцией >>= с limb_bits
785   Записывает в pr[2] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
786   Записывает в carry значение x * y + pr[1]
787   Записывает в pr[1] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
788   Обновляет carry операцией >>= с limb_bits
789   Обновляет carry операцией += с pr[2] + x * z
790   Записывает в pr[2] значение static_cast<limb_type>(carry & ~static_cast<limb_type>(0))
791   Записывает в pr[3] значение static_cast<limb_type>(carry >> limb_bits)
792   Ветка препроцессора — #else
793     Записывает в pr[0] значение static_cast<limb_type>(carry)
794     Обновляет carry операцией >>= с limb_bits
795     Обновляет carry операцией += с w * z
796     Записывает в pr[1] значение static_cast<limb_type>(carry)
797     Обновляет carry операцией >>= с limb_bits
798     Записывает в pr[2] значение static_cast<limb_type>(carry)
799     Записывает в carry значение x * y + pr[1]
800     Записывает в pr[1] значение static_cast<limb_type>(carry)
801     Обновляет carry операцией >>= с limb_bits
802     Обновляет carry операцией += с pr[2] + x * z
803     Записывает в pr[2] значение static_cast<limb_type>(carry)
804     Записывает в pr[3] значение static_cast<limb_type>(carry >> limb_bits)
806 Вызывает result.sign(false)
807 Вызывает result.normalize()
```

<a id="sym-1700726"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 814 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> const & a,cpp_int_backend<MinBits2,MaxBits2,SignType2,Checked2,Allocator2> const & b)
```

AST · строки 814–822

```
819 Операция — using canonical_type = typename boost::multiprecision::detail::canonical<typename cpp_int_backend<MinBits2, MaxBits2, SignType2, Checked2, Allocator2>::local_limb_type, cpp_int_backend<MinBits1, MaxBits1, SignType1, Checked1, Allocator1> >::type;
820 Вызывает eval_multiply(result, static_cast<canonical_type>(*a.limbs()), static_cast<canonical_type>(*b.limbs()))
821 Вызывает result.sign(a.sign() != b.sign())
```

<a id="sym-1700727"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 826 · function

```
boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,SI a,SI b)
```

AST · строки 826–831

```
830 Записывает в result значение static_cast<signed_double_limb_type>(a) * static_cast<signed_double_limb_type>(b)
```

<a id="sym-1700728"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/multiply.hpp, строка 835 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_unsigned<UI>::value && (sizeof (UI)<=sizeof (signed_double_limb_type)/2)>::type boost::multiprecision::backends::eval_multiply(cpp_int_backend<MinBits1,MaxBits1,SignType1,Checked1,Allocator1> & result,UI a,UI b)
```

AST · строки 835–840

```
839 Записывает в result значение static_cast<double_limb_type>(a) * static_cast<double_limb_type>(b)
```

<a id="sym-1700729"></a>

## boost::serialization::cpp_int_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/serialize.hpp, строка 46 · function

```
void boost::serialization::cpp_int_detail::do_serialize(Archive & ar,Int & val,std::integral_constant<bool,false> const &,std::integral_constant<bool,false> const &,std::integral_constant<bool,false> const &)
```

AST · строки 46–75

```
52 Объявляет — using boost::make_nvp;
53 Объявляет — bool s;
54 Операция — ar& make_nvp("sign", s)
55 Объявляет — std::size_t limb_count;
56 Объявляет — std::size_t byte_count;
57 Операция — ar& make_nvp("byte-count", byte_count)
58 Записывает в limb_count значение byte_count / sizeof(limb_type) + ((byte_count % sizeof(limb_type)) ? 1 : 0)
59 Вызывает val.resize(limb_count, limb_count)
60 Объявляет — limb_type* pl = val.limbs();
61 Цикл — for (std::size_t i = 0; i < limb_count; ++i)
63   Записывает в pl[i] значение 0
64   Цикл — for (std::size_t j = 0; (j < sizeof(limb_type)) && byte_count; ++j)
66     Объявляет — unsigned char byte;
67     Операция — ar& make_nvp("byte", byte)
68     Обновляет pl[i] операцией |= с static_cast<limb_type>(byte) << (j * CHAR_BIT)
69     Операция — --byte_count
72 Если (s != val.sign())
73   Вызывает val.negate()
74 Вызывает val.normalize()
```

<a id="sym-1700730"></a>

## boost::serialization::cpp_int_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/serialize.hpp, строка 77 · function

```
void boost::serialization::cpp_int_detail::do_serialize(Archive & ar,Int & val,std::integral_constant<bool,true> const &,std::integral_constant<bool,false> const &,std::integral_constant<bool,false> const &)
```

AST · строки 77–100

```
83 Объявляет — using boost::make_nvp;
84 Объявляет — bool s = val.sign();
85 Операция — ar& make_nvp("sign", s)
86 Объявляет — limb_type* pl = val.limbs();
87 Объявляет — std::size_t limb_count = val.size();
88 Объявляет — std::size_t byte_count = limb_count * sizeof(limb_type);
89 Операция — ar& make_nvp("byte-count", byte_count)
91 Цикл — for (std::size_t i = 0; i < limb_count; ++i)
93   Объявляет — limb_type l = pl[i];
94   Цикл — for (std::size_t j = 0; j < sizeof(limb_type); ++j)
96     Объявляет — unsigned char byte = static_cast<unsigned char>((l >> (j * CHAR_BIT)) & ((1u << CHAR_BIT) - 1));
97     Операция — ar& make_nvp("byte", byte)
```

<a id="sym-1700731"></a>

## boost::serialization::cpp_int_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/serialize.hpp, строка 102 · function

```
void boost::serialization::cpp_int_detail::do_serialize(Archive & ar,Int & val,std::integral_constant<bool,false> const &,std::integral_constant<bool,true> const &,std::integral_constant<bool,false> const &)
```

AST · строки 102–122

```
107 Объявляет — using boost::make_nvp;
108 Объявляет — bool s;
109 Объявляет — typename Int::local_limb_type l = 0;
110 Операция — ar& make_nvp("sign", s)
111 Объявляет — std::size_t byte_count;
112 Операция — ar& make_nvp("byte-count", byte_count)
113 Цикл — for (std::size_t i = 0; i < byte_count; ++i)
115   Объявляет — unsigned char b;
116   Операция — ar& make_nvp("byte", b)
117   Обновляет l операцией |= с static_cast<typename Int::local_limb_type>(b) << (i * CHAR_BIT)
119 Записывает в *val.limbs() значение l
120 Если (s != val.sign())
121   Вызывает val.negate()
```

<a id="sym-1700732"></a>

## boost::serialization::cpp_int_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/serialize.hpp, строка 124 · function

```
void boost::serialization::cpp_int_detail::do_serialize(Archive & ar,Int & val,std::integral_constant<bool,true> const &,std::integral_constant<bool,true> const &,std::integral_constant<bool,false> const &)
```

AST · строки 124–140

```
129 Объявляет — using boost::make_nvp;
130 Объявляет — bool s = val.sign();
131 Объявляет — typename Int::local_limb_type l = *val.limbs();
132 Операция — ar& make_nvp("sign", s)
133 Объявляет — std::size_t limb_count = sizeof(l);
134 Операция — ar& make_nvp("byte-count", limb_count)
135 Цикл — for (std::size_t i = 0; i < limb_count; ++i)
137   Объявляет — unsigned char b = static_cast<unsigned char>(static_cast<typename Int::local_limb_type>(l >> (i * CHAR_BIT)) & static_cast<typename Int::local_limb_type>((1u << CHAR_BIT) - 1));
138   Операция — ar& make_nvp("byte", b)
```

<a id="sym-1700733"></a>

## boost::serialization::cpp_int_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/serialize.hpp, строка 142 · function

```
void boost::serialization::cpp_int_detail::do_serialize(Archive & ar,Int & val,std::integral_constant<bool,false> const &,std::integral_constant<bool,false> const &,std::integral_constant<bool,true> const &)
```

AST · строки 142–156

```
147 Объявляет — bool s;
148 Объявляет — std::size_t c;
149 Объявляет — ar& s;
150 Объявляет — ar& c;
151 Вызывает val.resize(c, c)
152 Вызывает ar.load_binary(val.limbs(), c * sizeof(limb_type))
153 Если (s != val.sign())
154   Вызывает val.negate()
155 Вызывает val.normalize()
```

<a id="sym-1700734"></a>

## boost::serialization::cpp_int_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/serialize.hpp, строка 158 · function

```
void boost::serialization::cpp_int_detail::do_serialize(Archive & ar,Int & val,std::integral_constant<bool,true> const &,std::integral_constant<bool,false> const &,std::integral_constant<bool,true> const &)
```

AST · строки 158–168

```
163 Объявляет — bool s = val.sign();
164 Объявляет — std::size_t c = val.size();
165 Объявляет — ar& s;
166 Объявляет — ar& c;
167 Вызывает ar.save_binary(val.limbs(), c * sizeof(limb_type))
```

<a id="sym-1700735"></a>

## boost::serialization::cpp_int_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/serialize.hpp, строка 170 · function

```
void boost::serialization::cpp_int_detail::do_serialize(Archive & ar,Int & val,std::integral_constant<bool,false> const &,std::integral_constant<bool,true> const &,std::integral_constant<bool,true> const &)
```

AST · строки 170–180

```
175 Объявляет — bool s;
176 Объявляет — ar& s;
177 Вызывает ar.load_binary(val.limbs(), sizeof(*val.limbs()))
178 Если (s != val.sign())
179   Вызывает val.negate()
```

<a id="sym-1700736"></a>

## boost::serialization::cpp_int_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/serialize.hpp, строка 182 · function

```
void boost::serialization::cpp_int_detail::do_serialize(Archive & ar,Int & val,std::integral_constant<bool,true> const &,std::integral_constant<bool,true> const &,std::integral_constant<bool,true> const &)
```

AST · строки 182–190

```
187 Объявляет — bool s = val.sign();
188 Объявляет — ar& s;
189 Вызывает ar.save_binary(val.limbs(), sizeof(*val.limbs()))
```

<a id="sym-1700737"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/serialize.hpp, строка 195 · function

```
void boost::serialization::serialize(Archive & ar,mp::cpp_int_backend<MinBits,MaxBits,SignType,Checked,Allocator> & val,const unsigned int)
```

AST · строки 195–204

```
197 Операция — using archive_save_tag = typename Archive::is_saving ;
198 Операция — using save_tag = std::integral_constant<bool, archive_save_tag::value> ;
199 Операция — using trivial_tag = std::integral_constant<bool, mp::backends::is_trivial_cpp_int<mp::cpp_int_backend<MinBits, MaxBits, SignType, Checked, Allocator> >::value>;
200 Операция — using binary_tag = typename cpp_int_detail::is_binary_archive<Archive>::type ;
203 Вызывает cpp_int_detail::do_serialize(ar, val, save_tag(), trivial_tag(), binary_tag())
```

<a id="sym-1700738"></a>

## boost::multiprecision::literals::detail::value_pack::value_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/value_pack.hpp, строка 17 · function

```
boost::multiprecision::literals::detail::value_pack::value_pack()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1700739"></a>

## boost::multiprecision::literals::detail::make_negate_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_int/value_pack.hpp, строка 35 · function

```
negate_tag boost::multiprecision::literals::detail::make_negate_tag()
```

Возвращает результат negate_tag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает negate_tag()
```

<a id="sym-1700740"></a>

## boost::multiprecision::backends::debug_adaptor::update_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 30 · function

```
void boost::multiprecision::backends::debug_adaptor::update_view()
```

AST с фрагментами · строки 30–46

```
32 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
33   Защищённый блок — try
35     Операция — #endif
36     Записывает в debug_value значение m_value.str(0, static_cast<std::ios_base::fmtflags>(0))
37     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
39     Обработчик исключения — catch (const std::exception& e)
41       Записывает в debug_value значение "String conversion failed with message: \""
42       Обновляет debug_value операцией += с e.what()
43       Обновляет debug_value операцией += с "\""
```

<a id="sym-1700741"></a>

## boost::multiprecision::backends::debug_adaptor::debug_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 47 · function

```
boost::multiprecision::backends::debug_adaptor::debug_adaptor()
```

Передаёт управление update_view без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает update_view()
```

<a id="sym-1700742"></a>

## boost::multiprecision::backends::debug_adaptor::debug_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 51 · function

```
boost::multiprecision::backends::debug_adaptor::debug_adaptor(const debug_adaptor & o)
```

AST · строки 51–53

```
51 Инициализирует — : debug_value(o.debug_value), m_value(o.m_value)
52 Пустое тело функции.
```

<a id="sym-1700743"></a>

## boost::multiprecision::backends::debug_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 54 · function

```
debug_adaptor & boost::multiprecision::backends::debug_adaptor::operator =(const debug_adaptor & o)
```

Границы Ctags · строки 54–59

```
56 Записывает в debug_value значение o.debug_value
57 Записывает в m_value значение o.m_value
58 Возвращает *this
```

<a id="sym-1700744"></a>

## boost::multiprecision::backends::debug_adaptor::debug_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 61 · function

```
boost::multiprecision::backends::debug_adaptor::debug_adaptor(const T & i,const typename std::enable_if<std::is_convertible<T,Backend>::value>::type * =nullptr)
```

AST · строки 61–65

```
62 Инициализирует — : m_value(i)
64 Вызывает update_view()
```

<a id="sym-1700745"></a>

## boost::multiprecision::backends::debug_adaptor::debug_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 67 · function

```
boost::multiprecision::backends::debug_adaptor::debug_adaptor(const debug_adaptor<T> & i,const typename std::enable_if<std::is_convertible<T,Backend>::value>::type * =nullptr)
```

AST · строки 67–71

```
68 Инициализирует — : m_value(i.value())
70 Вызывает update_view()
```

<a id="sym-1700746"></a>

## boost::multiprecision::backends::debug_adaptor::debug_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 73 · function

```
boost::multiprecision::backends::debug_adaptor::debug_adaptor(const T & i,const U & j,typename std::enable_if<std::is_constructible<Backend,const T &,const U &>::value>::type * =nullptr)
```

AST · строки 73–77

```
74 Инициализирует — : m_value(i, j)
76 Вызывает update_view()
```

<a id="sym-1700747"></a>

## boost::multiprecision::backends::debug_adaptor::debug_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 79 · function

```
boost::multiprecision::backends::debug_adaptor::debug_adaptor(const B2 & i,unsigned digits10,typename std::enable_if<std::is_same<B2,Backend>::value && std::is_constructible<Backend,const Backend &,unsigned>::value>::type * =nullptr)
```

AST · строки 79–83

```
80 Инициализирует — : m_value(i, digits10)
82 Вызывает update_view()
```

<a id="sym-1700748"></a>

## boost::multiprecision::backends::debug_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 85 · function

```
boost::multiprecision::backends::debug_adaptor::operator =(const T & i)
```

AST · строки 85–90

```
87 Записывает в m_value значение i
88 Вызывает update_view()
89 Возвращает *this
```

<a id="sym-1700749"></a>

## boost::multiprecision::backends::debug_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 91 · function

```
debug_adaptor & boost::multiprecision::backends::debug_adaptor::operator =(const char * s)
```

Границы Ctags · строки 91–96

```
93 Записывает в m_value значение s
94 Вызывает update_view()
95 Возвращает *this
```

<a id="sym-1700750"></a>

## boost::multiprecision::backends::debug_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 97 · function

```
void boost::multiprecision::backends::debug_adaptor::swap(debug_adaptor & o)
```

AST · строки 97–101

```
99 Вызывает std::swap(m_value, o.value())
100 Вызывает std::swap(debug_value, o.debug_value)
```

<a id="sym-1700751"></a>

## boost::multiprecision::backends::debug_adaptor::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 102 · function

```
std::string boost::multiprecision::backends::debug_adaptor::str(std::streamsize digits,std::ios_base::fmtflags f) const
```

Возвращает результат m_value.str с аргументами digits, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает m_value.str(digits, f)
```

<a id="sym-1700752"></a>

## boost::multiprecision::backends::debug_adaptor::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 106 · function

```
void boost::multiprecision::backends::debug_adaptor::negate()
```

AST · строки 106–110

```
108 Вызывает m_value.negate()
109 Вызывает update_view()
```

<a id="sym-1700753"></a>

## boost::multiprecision::backends::debug_adaptor::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 111 · function

```
int boost::multiprecision::backends::debug_adaptor::compare(const debug_adaptor & o) const
```

AST · строки 111–114

```
113 Возвращает m_value.compare(o.value())
```

<a id="sym-1700754"></a>

## boost::multiprecision::backends::debug_adaptor::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 116 · function

```
int boost::multiprecision::backends::debug_adaptor::compare(const T & i) const
```

Возвращает результат m_value.compare с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает m_value.compare(i)
```

<a id="sym-1700755"></a>

## boost::multiprecision::backends::debug_adaptor::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 120 · function

```
Backend & boost::multiprecision::backends::debug_adaptor::value()
```

Границы Ctags · строки 120–123

```
122 Возвращает m_value
```

<a id="sym-1700756"></a>

## boost::multiprecision::backends::debug_adaptor::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 124 · function

```
const Backend & boost::multiprecision::backends::debug_adaptor::value() const
```

Границы Ctags · строки 124–127

```
126 Возвращает m_value
```

<a id="sym-1700757"></a>

## boost::multiprecision::backends::debug_adaptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 131 · function

```
void boost::multiprecision::backends::debug_adaptor::serialize(Archive & ar,const unsigned int)
```

AST · строки 131–137

```
133 Операция — ar & boost::make_nvp("value", m_value)
134 Операция — using tag = typename Archive::is_loading;
135 Если (tag::value)
136   Вызывает update_view()
```

<a id="sym-1700758"></a>

## boost::multiprecision::backends::debug_adaptor::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 140 · function

```
unsigned boost::multiprecision::backends::debug_adaptor::default_precision()
```

Возвращает результат Backend::default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает Backend::default_precision()
```

<a id="sym-1700759"></a>

## boost::multiprecision::backends::debug_adaptor::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 144 · function

```
void boost::multiprecision::backends::debug_adaptor::default_precision(unsigned v)
```

Передаёт управление Backend::default_precision с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Backend::default_precision(v)
```

<a id="sym-1700760"></a>

## boost::multiprecision::backends::debug_adaptor::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 148 · function

```
unsigned boost::multiprecision::backends::debug_adaptor::thread_default_precision()
```

Возвращает результат Backend::thread_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает Backend::thread_default_precision()
```

<a id="sym-1700761"></a>

## boost::multiprecision::backends::debug_adaptor::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 152 · function

```
void boost::multiprecision::backends::debug_adaptor::thread_default_precision(unsigned v)
```

Передаёт управление Backend::thread_default_precision с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Backend::thread_default_precision(v)
```

<a id="sym-1700762"></a>

## boost::multiprecision::backends::debug_adaptor::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 156 · function

```
unsigned boost::multiprecision::backends::debug_adaptor::precision() const
```

AST · строки 156–159

```
158 Возвращает value().precision()
```

<a id="sym-1700763"></a>

## boost::multiprecision::backends::debug_adaptor::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 160 · function

```
void boost::multiprecision::backends::debug_adaptor::precision(unsigned digits10)
```

AST · строки 160–163

```
162 Вызывает value().precision(digits10)
```

<a id="sym-1700764"></a>

## boost::multiprecision::backends::debug_adaptor::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 167 · function

```
variable_precision_options boost::multiprecision::backends::debug_adaptor::default_variable_precision_options()
```

Возвращает результат Backend::default_variable_precision_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает Backend::default_variable_precision_options()
```

<a id="sym-1700765"></a>

## boost::multiprecision::backends::debug_adaptor::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 171 · function

```
variable_precision_options boost::multiprecision::backends::debug_adaptor::thread_default_variable_precision_options()
```

Возвращает результат Backend::thread_default_variable_precision_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает Backend::thread_default_variable_precision_options()
```

<a id="sym-1700766"></a>

## boost::multiprecision::backends::debug_adaptor::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 175 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::debug_adaptor::default_variable_precision_options(variable_precision_options opts)
```

Передаёт управление Backend::default_variable_precision_options с аргументами opts. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает Backend::default_variable_precision_options(opts)
```

<a id="sym-1700767"></a>

## boost::multiprecision::backends::debug_adaptor::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 179 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::debug_adaptor::thread_default_variable_precision_options(variable_precision_options opts)
```

Передаёт управление Backend::thread_default_variable_precision_options с аргументами opts. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает Backend::thread_default_variable_precision_options(opts)
```

<a id="sym-1700768"></a>

## boost::multiprecision::backends::unwrap_debug_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 186 · function

```
Backend const & boost::multiprecision::backends::unwrap_debug_type(debug_adaptor<Backend> const & val)
```

Возвращает результат val.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–189

```
188 Возвращает val.value()
```

<a id="sym-1700769"></a>

## boost::multiprecision::backends::unwrap_debug_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 191 · function

```
const T & boost::multiprecision::backends::unwrap_debug_type(const T & val)
```

Границы Ctags · строки 191–194

```
193 Возвращает val
```

<a id="sym-1700770"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 197 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::assign_components(debug_adaptor<Backend> & result,const V & v1,const U & v2)
```

AST · строки 197–202

```
199 Объявляет — using default_ops::assign_components;
200 Вызывает assign_components(result.value(), unwrap_debug_type(v1), unwrap_debug_type(v2))
201 Вызывает result.update_view()
```

<a id="sym-1700771"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 322 · function

```
boost::multiprecision::backends::eval_convert_to(R * result,const debug_adaptor<Backend> & val)
```

AST · строки 322–326

```
324 Объявляет — using default_ops::eval_convert_to;
325 Вызывает eval_convert_to(result, val.value())
```

<a id="sym-1700772"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 328 · function

```
void boost::multiprecision::backends::eval_convert_to(debug_adaptor<R> * result,const debug_adaptor<Backend> & val)
```

AST · строки 328–332

```
330 Объявляет — using default_ops::eval_convert_to;
331 Вызывает eval_convert_to(&result->value(), val.value())
```

<a id="sym-1700773"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 334 · function

```
void boost::multiprecision::backends::eval_convert_to(debug_adaptor<R> * result,const Backend & val)
```

AST · строки 334–338

```
336 Объявляет — using default_ops::eval_convert_to;
337 Вызывает eval_convert_to(&result->value(), val)
```

<a id="sym-1700774"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 341 · function

```
void boost::multiprecision::backends::eval_convert_to(std::complex<float> * result,const debug_adaptor<Backend> & val)
```

AST · строки 341–345

```
343 Объявляет — using default_ops::eval_convert_to;
344 Вызывает eval_convert_to(result, val.value())
```

<a id="sym-1700775"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 347 · function

```
void boost::multiprecision::backends::eval_convert_to(std::complex<double> * result,const debug_adaptor<Backend> & val)
```

AST · строки 347–351

```
349 Объявляет — using default_ops::eval_convert_to;
350 Вызывает eval_convert_to(result, val.value())
```

<a id="sym-1700776"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 353 · function

```
void boost::multiprecision::backends::eval_convert_to(std::complex<long double> * result,const debug_adaptor<Backend> & val)
```

AST · строки 353–357

```
355 Объявляет — using default_ops::eval_convert_to;
356 Вызывает eval_convert_to(result, val.value())
```

<a id="sym-1700777"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 362 · function

```
void boost::multiprecision::backends::eval_frexp(debug_adaptor<Backend> & result,const debug_adaptor<Backend> & arg,Exp * exp)
```

AST · строки 362–366

```
364 Вызывает eval_frexp(result.value(), arg.value(), exp)
365 Вызывает result.update_view()
```

<a id="sym-1700778"></a>

## boost::multiprecision::backends::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 369 · function

```
void boost::multiprecision::backends::eval_ldexp(debug_adaptor<Backend> & result,const debug_adaptor<Backend> & arg,Exp exp)
```

AST · строки 369–373

```
371 Вызывает eval_ldexp(result.value(), arg.value(), exp)
372 Вызывает result.update_view()
```

<a id="sym-1700779"></a>

## boost::multiprecision::backends::eval_scalbn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 376 · function

```
void boost::multiprecision::backends::eval_scalbn(debug_adaptor<Backend> & result,const debug_adaptor<Backend> & arg,Exp exp)
```

AST · строки 376–381

```
378 Объявляет — using default_ops::eval_scalbn;
379 Вызывает eval_scalbn(result.value(), arg.value(), exp)
380 Вызывает result.update_view()
```

<a id="sym-1700780"></a>

## boost::multiprecision::backends::eval_ilogb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 384 · function

```
Backend::exponent_type boost::multiprecision::backends::eval_ilogb(const debug_adaptor<Backend> & arg)
```

AST · строки 384–388

```
386 Объявляет — using default_ops::eval_ilogb;
387 Возвращает eval_ilogb(arg.value())
```

<a id="sym-1700781"></a>

## boost::multiprecision::backends::eval_fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 396 · function

```
boost::multiprecision::backends::eval_fpclassify(const debug_adaptor<Backend> & arg)
```

AST · строки 396–400

```
398 Объявляет — using default_ops::eval_fpclassify;
399 Возвращает eval_fpclassify(arg.value())
```

<a id="sym-1700782"></a>

## boost::multiprecision::backends::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 438 · function

```
boost::multiprecision::backends::eval_left_shift(debug_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 438–443

```
440 Объявляет — using default_ops::eval_left_shift;
441 Вызывает eval_left_shift(arg.value(), a)
442 Вызывает arg.update_view()
```

<a id="sym-1700783"></a>

## boost::multiprecision::backends::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 445 · function

```
void boost::multiprecision::backends::eval_left_shift(debug_adaptor<Backend> & arg,const debug_adaptor<Backend> & a,std::size_t b)
```

AST · строки 445–450

```
447 Объявляет — using default_ops::eval_left_shift;
448 Вызывает eval_left_shift(arg.value(), a.value(), b)
449 Вызывает arg.update_view()
```

<a id="sym-1700784"></a>

## boost::multiprecision::backends::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 452 · function

```
void boost::multiprecision::backends::eval_right_shift(debug_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 452–457

```
454 Объявляет — using default_ops::eval_right_shift;
455 Вызывает eval_right_shift(arg.value(), a)
456 Вызывает arg.update_view()
```

<a id="sym-1700785"></a>

## boost::multiprecision::backends::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 459 · function

```
void boost::multiprecision::backends::eval_right_shift(debug_adaptor<Backend> & arg,const debug_adaptor<Backend> & a,std::size_t b)
```

AST · строки 459–464

```
461 Объявляет — using default_ops::eval_right_shift;
462 Вызывает eval_right_shift(arg.value(), a.value(), b)
463 Вызывает arg.update_view()
```

<a id="sym-1700786"></a>

## boost::multiprecision::backends::eval_integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 467 · function

```
T boost::multiprecision::backends::eval_integer_modulus(const debug_adaptor<Backend> & arg,const T & a)
```

AST · строки 467–471

```
469 Объявляет — using default_ops::eval_integer_modulus;
470 Возвращает eval_integer_modulus(arg.value(), a)
```

<a id="sym-1700787"></a>

## boost::multiprecision::backends::eval_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 474 · function

```
std::size_t boost::multiprecision::backends::eval_lsb(const debug_adaptor<Backend> & arg)
```

AST · строки 474–478

```
476 Объявляет — using default_ops::eval_lsb;
477 Возвращает eval_lsb(arg.value())
```

<a id="sym-1700788"></a>

## boost::multiprecision::backends::eval_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 481 · function

```
std::size_t boost::multiprecision::backends::eval_msb(const debug_adaptor<Backend> & arg)
```

AST · строки 481–485

```
483 Объявляет — using default_ops::eval_msb;
484 Возвращает eval_msb(arg.value())
```

<a id="sym-1700789"></a>

## boost::multiprecision::backends::eval_bit_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 488 · function

```
bool boost::multiprecision::backends::eval_bit_test(const debug_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 488–492

```
490 Объявляет — using default_ops::eval_bit_test;
491 Возвращает eval_bit_test(arg.value(), a)
```

<a id="sym-1700790"></a>

## boost::multiprecision::backends::eval_bit_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 495 · function

```
void boost::multiprecision::backends::eval_bit_set(const debug_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 495–500

```
497 Объявляет — using default_ops::eval_bit_set;
498 Вызывает eval_bit_set(arg.value(), a)
499 Вызывает arg.update_view()
```

<a id="sym-1700791"></a>

## boost::multiprecision::backends::eval_bit_unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 502 · function

```
void boost::multiprecision::backends::eval_bit_unset(const debug_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 502–507

```
504 Объявляет — using default_ops::eval_bit_unset;
505 Вызывает eval_bit_unset(arg.value(), a)
506 Вызывает arg.update_view()
```

<a id="sym-1700792"></a>

## boost::multiprecision::backends::eval_bit_flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 509 · function

```
void boost::multiprecision::backends::eval_bit_flip(const debug_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 509–514

```
511 Объявляет — using default_ops::eval_bit_flip;
512 Вызывает eval_bit_flip(arg.value(), a)
513 Вызывает arg.update_view()
```

<a id="sym-1700793"></a>

## boost::multiprecision::backends::eval_signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 558 · function

```
boost::multiprecision::backends::eval_signbit(const debug_adaptor<Backend> & val)
```

AST · строки 558–562

```
560 Объявляет — using default_ops::eval_signbit;
561 Возвращает eval_signbit(val.value())
```

<a id="sym-1700794"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 565 · function

```
std::size_t boost::multiprecision::backends::hash_value(const debug_adaptor<Backend> & val)
```

AST · строки 565–568

```
567 Возвращает hash_value(val.value())
```

<a id="sym-1700795"></a>

## boost::multiprecision::backends::numerator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 572 · function

```
std::enable_if<number_category<Backend>::value==number_kind_rational,typename number<debug_adaptor<Backend>,ExpressionTemplates>::value_type>::type boost::multiprecision::backends::numerator(const number<debug_adaptor<Backend>,ExpressionTemplates> & arg)
```

AST · строки 572–576

```
574 Объявляет — number<Backend, ExpressionTemplates> t(arg.backend().value());
575 Возвращает numerator(t).backend()
```

<a id="sym-1700796"></a>

## boost::multiprecision::backends::denominator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 579 · function

```
std::enable_if<number_category<Backend>::value==number_kind_rational,typename number<debug_adaptor<Backend>,ExpressionTemplates>::value_type>::type boost::multiprecision::backends::denominator(const number<debug_adaptor<Backend>,ExpressionTemplates> & arg)
```

AST · строки 579–583

```
581 Объявляет — number<Backend, ExpressionTemplates> t(arg.backend().value());
582 Возвращает denominator(t).backend()
```

<a id="sym-1700797"></a>

## boost::multiprecision::backends::eval_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 586 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_real(To & to,const debug_adaptor<From> & from)
```

AST · строки 586–590

```
588 Объявляет — using default_ops::eval_real;
589 Вызывает eval_real(to, from.value())
```

<a id="sym-1700798"></a>

## boost::multiprecision::backends::eval_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 592 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_real(debug_adaptor<To> & to,const debug_adaptor<From> & from)
```

AST · строки 592–597

```
594 Объявляет — using default_ops::eval_real;
595 Вызывает eval_real(to.value(), from.value())
596 Вызывает to.update_view()
```

<a id="sym-1700799"></a>

## boost::multiprecision::backends::eval_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 599 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_real(debug_adaptor<To> & to,const From & from)
```

AST · строки 599–604

```
601 Объявляет — using default_ops::eval_real;
602 Вызывает eval_real(to.value(), from)
603 Вызывает to.update_view()
```

<a id="sym-1700800"></a>

## boost::multiprecision::backends::eval_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 607 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_imag(To & to,const debug_adaptor<From> & from)
```

AST · строки 607–611

```
609 Объявляет — using default_ops::eval_imag;
610 Вызывает eval_imag(to, from.value())
```

<a id="sym-1700801"></a>

## boost::multiprecision::backends::eval_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 613 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_imag(debug_adaptor<To> & to,const debug_adaptor<From> & from)
```

AST · строки 613–618

```
615 Объявляет — using default_ops::eval_imag;
616 Вызывает eval_imag(to.value(), from.value())
617 Вызывает to.update_view()
```

<a id="sym-1700802"></a>

## boost::multiprecision::backends::eval_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 620 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_imag(debug_adaptor<To> & to,const From & from)
```

AST · строки 620–625

```
622 Объявляет — using default_ops::eval_imag;
623 Вызывает eval_imag(to.value(), from)
624 Вызывает to.update_view()
```

<a id="sym-1700803"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 628 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_real(To & to,const debug_adaptor<From> & from)
```

AST · строки 628–632

```
630 Объявляет — using default_ops::eval_set_real;
631 Вызывает eval_set_real(to, from.value())
```

<a id="sym-1700804"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 634 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_real(debug_adaptor<To> & to,const debug_adaptor<From> & from)
```

AST · строки 634–639

```
636 Объявляет — using default_ops::eval_set_real;
637 Вызывает eval_set_real(to.value(), from.value())
638 Вызывает to.update_view()
```

<a id="sym-1700805"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 641 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_real(debug_adaptor<To> & to,const From & from)
```

AST · строки 641–646

```
643 Объявляет — using default_ops::eval_set_real;
644 Вызывает eval_set_real(to.value(), from)
645 Вызывает to.update_view()
```

<a id="sym-1700806"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 649 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_imag(To & to,const debug_adaptor<From> & from)
```

AST · строки 649–653

```
651 Объявляет — using default_ops::eval_set_imag;
652 Вызывает eval_set_imag(to, from.value())
```

<a id="sym-1700807"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 655 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_imag(debug_adaptor<To> & to,const debug_adaptor<From> & from)
```

AST · строки 655–660

```
657 Объявляет — using default_ops::eval_set_imag;
658 Вызывает eval_set_imag(to.value(), from.value())
659 Вызывает to.update_view()
```

<a id="sym-1700808"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 662 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_imag(debug_adaptor<To> & to,const From & from)
```

AST · строки 662–667

```
664 Объявляет — using default_ops::eval_set_imag;
665 Вызывает eval_set_imag(to.value(), from)
666 Вызывает to.update_view()
```

<a id="sym-1700809"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 721 · function

```
std::numeric_limits::number_type(min)
```

AST · строки 721–721

```
721 Возвращает (base_type::min)()
```

<a id="sym-1700810"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 722 · function

```
std::numeric_limits::number_type(max)
```

AST · строки 722–722

```
722 Возвращает (base_type::max)()
```

<a id="sym-1700811"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 723 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 723–723

```
723 Возвращает -(max)()
```

<a id="sym-1700812"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 724 · function

```
number_type std::numeric_limits::epsilon()
```

Возвращает результат base_type::epsilon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–724

```
724 Возвращает base_type::epsilon()
```

<a id="sym-1700813"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 725 · function

```
number_type std::numeric_limits::round_error()
```

AST · строки 725–725

```
725 Возвращает epsilon() / 2
```

<a id="sym-1700814"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 726 · function

```
number_type std::numeric_limits::infinity()
```

Возвращает результат base_type::infinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–726

```
726 Возвращает base_type::infinity()
```

<a id="sym-1700815"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 727 · function

```
number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат base_type::quiet_NaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает base_type::quiet_NaN()
```

<a id="sym-1700816"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 728 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат base_type::signaling_NaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–728

```
728 Возвращает base_type::signaling_NaN()
```

<a id="sym-1700817"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/debug_adaptor.hpp, строка 729 · function

```
number_type std::numeric_limits::denorm_min()
```

Возвращает результат base_type::denorm_min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–729

```
729 Возвращает base_type::denorm_min()
```

<a id="sym-1700818"></a>

## boost::multiprecision::detail::find_lsb_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 24 · function

```
BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_lsb_default(Unsigned mask)
```

Границы Ctags · строки 24–33

```
26 Объявляет — std::size_t result = 0;
27 Цикл с условием — while (!(mask & 1u))
29   Обновляет mask операцией >>= с 1
30   Операция — ++result
32 Возвращает result
```

<a id="sym-1700819"></a>

## boost::multiprecision::detail::find_msb_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 36 · function

```
BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_msb_default(Unsigned mask)
```

Границы Ctags · строки 36–45

```
38 Объявляет — std::size_t index = 0;
39 Цикл с условием — while (mask)
41   Операция — ++index
42   Обновляет mask операцией >>= с 1
44 Возвращает --index
```

<a id="sym-1700820"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 48 · function

```
BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_lsb(Unsigned mask,const std::integral_constant<int,0> &)
```

Возвращает результат find_lsb_default с аргументами mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–51

```
50 Возвращает find_lsb_default(mask)
```

<a id="sym-1700821"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 54 · function

```
BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_msb(Unsigned mask,const std::integral_constant<int,0> &)
```

Возвращает результат find_msb_default с аргументами mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–57

```
56 Возвращает find_msb_default(mask)
```

<a id="sym-1700822"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 63 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_lsb(unsigned long mask,const std::integral_constant<int,1> &)
```

Границы Ctags · строки 63–68

```
65 Объявляет — unsigned long result;
66 Вызывает _BitScanForward(&result, mask)
67 Возвращает result
```

<a id="sym-1700823"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 70 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_msb(unsigned long mask,const std::integral_constant<int,1> &)
```

Границы Ctags · строки 70–75

```
72 Объявляет — unsigned long result;
73 Вызывает _BitScanReverse(&result, mask)
74 Возвращает result
```

<a id="sym-1700824"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 80 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_lsb(unsigned __int64 mask,const std::integral_constant<int,2> &)
```

Границы Ctags · строки 80–85

```
82 Объявляет — unsigned long result;
83 Вызывает _BitScanForward64(&result, mask)
84 Возвращает result
```

<a id="sym-1700825"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 87 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_msb(Unsigned mask,const std::integral_constant<int,2> &)
```

Границы Ctags · строки 87–92

```
89 Объявляет — unsigned long result;
90 Вызывает _BitScanReverse64(&result, mask)
91 Возвращает result
```

<a id="sym-1700826"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 96 · function

```
BOOST_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_lsb(Unsigned mask)
```

Границы Ctags с фрагментами · строки 96–119

```
98 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<Unsigned>::type;
99 Операция — using tag_type = typename std::conditional< sizeof(Unsigned) <= sizeof(unsigned long), std::integral_constant<int, 1>, #ifdef _M_X64 typename std::conditional< sizeof(Unsigned) <= sizeof(__int64), std::integral_constant<int, 2>, std::integral_constant<int, 0> >::type #else std::integral_constant<int, 0> #endif >::type;
111 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
112   Если (BOOST_MP_IS_CONST_EVALUATED(mask))
114     Возвращает find_lsb_default(mask)
116   Фрагмент с неоднозначным синтаксисом — else
118 Возвращает find_lsb(static_cast<ui_type>(mask), tag_type())
```

<a id="sym-1700827"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 122 · function

```
BOOST_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_msb(Unsigned mask)
```

Границы Ctags с фрагментами · строки 122–145

```
124 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<Unsigned>::type;
125 Операция — using tag_type = typename std::conditional< sizeof(Unsigned) <= sizeof(unsigned long), std::integral_constant<int, 1>, #ifdef _M_X64 typename std::conditional< sizeof(Unsigned) <= sizeof(__int64), std::integral_constant<int, 2>, std::integral_constant<int, 0> >::type #else std::integral_constant<int, 0> #endif >::type;
137 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
138   Если (BOOST_MP_IS_CONST_EVALUATED(mask))
140     Возвращает find_msb_default(mask)
142   Фрагмент с неоднозначным синтаксисом — else
144 Возвращает find_msb(static_cast<ui_type>(mask), tag_type())
```

<a id="sym-1700828"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 149 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_lsb(std::size_t mask,std::integral_constant<int,1> const &)
```

Границы Ctags · строки 149–152

```
151 Возвращает static_cast<std::size_t>(__builtin_ctz(static_cast<unsigned int>(mask)))
```

<a id="sym-1700829"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 153 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_lsb(unsigned long mask,std::integral_constant<int,2> const &)
```

Границы Ctags · строки 153–156

```
155 Возвращает static_cast<std::size_t>(__builtin_ctzl(static_cast<unsigned long>(mask)))
```

<a id="sym-1700830"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 157 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_lsb(unsigned long long mask,std::integral_constant<int,3> const &)
```

Границы Ctags · строки 157–160

```
159 Возвращает static_cast<std::size_t>(__builtin_ctzll(static_cast<unsigned long long>(mask)))
```

<a id="sym-1700831"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 161 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_msb(std::size_t mask,std::integral_constant<int,1> const &)
```

Границы Ctags · строки 161–164

```
163 Возвращает static_cast<std::size_t>(static_cast<std::size_t>(sizeof(unsigned) * static_cast<std::size_t>(CHAR_BIT) - 1u) - static_cast<std::size_t>(__builtin_clz(static_cast<unsigned int>(mask))))
```

<a id="sym-1700832"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 165 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_msb(unsigned long mask,std::integral_constant<int,2> const &)
```

Границы Ctags · строки 165–168

```
167 Возвращает static_cast<std::size_t>(static_cast<std::size_t>(sizeof(unsigned long) * static_cast<std::size_t>(CHAR_BIT) - 1u) - static_cast<std::size_t>(__builtin_clzl(static_cast<unsigned long>(mask))))
```

<a id="sym-1700833"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 169 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_msb(unsigned long long mask,std::integral_constant<int,3> const &)
```

Границы Ctags · строки 169–172

```
171 Возвращает static_cast<std::size_t>(static_cast<std::size_t>(sizeof(unsigned long long) * static_cast<std::size_t>(CHAR_BIT) - 1u) - static_cast<std::size_t>(__builtin_clzll(static_cast<unsigned long long>(mask))))
```

<a id="sym-1700834"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 175 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_msb(uint128_type mask,std::integral_constant<int,0> const &)
```

Границы Ctags · строки 175–192

```
177 Объявляет — union { uint128_type v; std::uint64_t sv[2]; } val;
182 Записывает в val.v значение mask
183 Ветка препроцессора — #if BOOST_MP_ENDIAN_LITTLE_BYTE
184   Если (val.sv[1])
185     Возвращает find_msb(val.sv[1], std::integral_constant<int, 3>()) + 64
186   Возвращает find_msb(val.sv[0], std::integral_constant<int, 3>())
187   Ветка препроцессора — #else
188     Если (val.sv[0])
189       Возвращает find_msb(val.sv[0], std::integral_constant<int, 3>()) + 64
190     Возвращает find_msb(val.sv[1], std::integral_constant<int, 3>())
```

<a id="sym-1700835"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 193 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_lsb(uint128_type mask,std::integral_constant<int,0> const &)
```

Границы Ctags · строки 193–210

```
195 Объявляет — union { uint128_type v; std::uint64_t sv[2]; } val;
200 Записывает в val.v значение mask
201 Ветка препроцессора — #if BOOST_MP_ENDIAN_LITTLE_BYTE
202   Если (val.sv[0] == 0)
203     Возвращает find_lsb(val.sv[1], std::integral_constant<int, 3>()) + 64
204   Возвращает find_lsb(val.sv[0], std::integral_constant<int, 3>())
205   Ветка препроцессора — #else
206     Если (val.sv[1] == 0)
207       Возвращает find_lsb(val.sv[0], std::integral_constant<int, 3>()) + 64
208     Возвращает find_lsb(val.sv[1], std::integral_constant<int, 3>())
```

<a id="sym-1700836"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 214 · function

```
BOOST_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_lsb(Unsigned mask)
```

Границы Ctags с фрагментами · строки 214–235

```
216 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<Unsigned>::type;
217 Операция — using tag_type = typename std::conditional< sizeof(Unsigned) <= sizeof(unsigned), std::integral_constant<int, 1>, typename std::conditional< sizeof(Unsigned) <= sizeof(unsigned long), std::integral_constant<int, 2>, typename std::conditional< sizeof(Unsigned) <= sizeof(unsigned long long), std::integral_constant<int, 3>, std::integral_constant<int, 0> >::type>::type>::type;
227 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
228   Если (BOOST_MP_IS_CONST_EVALUATED(mask))
230     Возвращает find_lsb_default(mask)
232   Фрагмент с неоднозначным синтаксисом — else
234 Возвращает find_lsb(static_cast<ui_type>(mask), tag_type())
```

<a id="sym-1700837"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 237 · function

```
BOOST_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_msb(Unsigned mask)
```

Границы Ctags с фрагментами · строки 237–258

```
239 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<Unsigned>::type;
240 Операция — using tag_type = typename std::conditional< sizeof(Unsigned) <= sizeof(unsigned), std::integral_constant<int, 1>, typename std::conditional< sizeof(Unsigned) <= sizeof(unsigned long), std::integral_constant<int, 2>, typename std::conditional< sizeof(Unsigned) <= sizeof(unsigned long long), std::integral_constant<int, 3>, std::integral_constant<int, 0> >::type>::type>::type;
250 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
251   Если (BOOST_MP_IS_CONST_EVALUATED(mask))
253     Возвращает find_msb_default(mask)
255   Фрагмент с неоднозначным синтаксисом — else
257 Возвращает find_msb(static_cast<ui_type>(mask), tag_type())
```

<a id="sym-1700838"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 260 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_lsb(std::size_t mask,std::integral_constant<int,1> const &)
```

Возвращает результат _bit_scan_forward с аргументами mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 260–263

```
262 Возвращает _bit_scan_forward(mask)
```

<a id="sym-1700839"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 264 · function

```
BOOST_FORCEINLINE std::size_t boost::multiprecision::detail::find_msb(std::size_t mask,std::integral_constant<int,1> const &)
```

Возвращает результат _bit_scan_reverse с аргументами mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–267

```
266 Возвращает _bit_scan_reverse(mask)
```

<a id="sym-1700840"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 269 · function

```
BOOST_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_lsb(Unsigned mask)
```

Границы Ctags с фрагментами · строки 269–284

```
271 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<Unsigned>::type;
272 Операция — using tag_type = typename std::conditional< sizeof(Unsigned) <= sizeof(unsigned), std::integral_constant<int, 1>, std::integral_constant<int, 0> >::type;
276 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
277   Если (BOOST_MP_IS_CONST_EVALUATED(mask))
279     Возвращает find_lsb_default(mask)
281   Фрагмент с неоднозначным синтаксисом — else
283 Возвращает find_lsb(static_cast<ui_type>(mask), tag_type())
```

<a id="sym-1700841"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 286 · function

```
BOOST_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_msb(Unsigned mask)
```

Границы Ctags с фрагментами · строки 286–301

```
288 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<Unsigned>::type;
289 Операция — using tag_type = typename std::conditional< sizeof(Unsigned) <= sizeof(unsigned), std::integral_constant<int, 1>, std::integral_constant<int, 0> >::type;
293 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
294   Если (BOOST_MP_IS_CONST_EVALUATED(mask))
296     Возвращает find_msb_default(mask)
298   Фрагмент с неоднозначным синтаксисом — else
300 Возвращает find_msb(static_cast<ui_type>(mask), tag_type())
```

<a id="sym-1700842"></a>

## boost::multiprecision::detail::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 304 · function

```
BOOST_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_lsb(Unsigned mask)
```

Границы Ctags · строки 304–307

```
306 Возвращает find_lsb(mask, std::integral_constant<int, 0>())
```

<a id="sym-1700843"></a>

## boost::multiprecision::detail::find_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/bitscan.hpp, строка 309 · function

```
BOOST_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::detail::find_msb(Unsigned mask)
```

Границы Ctags · строки 309–312

```
311 Возвращает find_msb(mask, std::integral_constant<int, 0>())
```

<a id="sym-1700844"></a>

## boost::multiprecision::std_constexpr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/constexpr.hpp, строка 19 · function

```
BOOST_CXX14_CONSTEXPR void boost::multiprecision::std_constexpr::swap(T & a,T & b)
```

AST · строки 19–24

```
21 Объявляет — T t(a);
22 Записывает в a значение b
23 Записывает в b значение t
```

<a id="sym-1700845"></a>

## boost::multiprecision::std_constexpr::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/constexpr.hpp, строка 27 · function

```
BOOST_CXX14_CONSTEXPR OutputIterator boost::multiprecision::std_constexpr::copy(InputIterator first,InputIterator last,OutputIterator result)
```

AST с фрагментами · строки 27–67

```
32 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
33   Если (BOOST_MP_IS_CONST_EVALUATED(*first))
36     Цикл с условием — while (first != last)
38       Записывает в *result значение *first
39       Операция — ++first
40       Операция — ++result
42     Возвращает result
44   Фрагмент с неоднозначным синтаксисом — else
47 Ветка препроцессора — #ifndef BOOST_NO_CXX17_IF_CONSTEXPR
48   Если (std::is_pointer<InputIterator>::value && std::is_pointer<OutputIterator>::value && std::is_trivially_copyable<typename std::remove_reference<decltype(*first)>::type>::value)
51     Вызывает std::memcpy(result, first, static_cast<std::size_t>(static_cast<std::size_t>(last - first) * sizeof(*first)))
52     Возвращает result + (last - first)
54   Фрагмент с неоднозначным синтаксисом — else
58 Цикл с условием — while (first != last)
60   Записывает в *result значение *first
61   Операция — ++first
62   Операция — ++result
64 Возвращает result
```

<a id="sym-1700846"></a>

## boost::multiprecision::std_constexpr::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/constexpr.hpp, строка 70 · function

```
BOOST_CXX14_CONSTEXPR bool boost::multiprecision::std_constexpr::equal(const I * first,const I * last,const I * other)
```

AST · строки 70–80

```
72 Цикл с условием — while (first != last)
74   Если (*first != *other)
75     Возвращает false
76   Операция — ++first
77   Операция — ++other
79 Возвращает true
```

<a id="sym-1700847"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 44 · prototype

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_floating_point> &,const std::integral_constant<int,number_kind_integer> &)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701535)

<a id="sym-1700848"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 46 · prototype

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_integer> &,const std::integral_constant<int,number_kind_integer> &)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701536)

<a id="sym-1700849"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 48 · prototype

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_floating_point> &,const std::integral_constant<int,number_kind_floating_point> &)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701537)

<a id="sym-1700850"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 50 · prototype

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_rational> &,const std::integral_constant<int,number_kind_rational> &)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701538)

<a id="sym-1700851"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 52 · prototype

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_rational> &,const std::integral_constant<int,number_kind_integer> &)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701539)

<a id="sym-1700852"></a>

## boost::multiprecision::detail::karatsuba_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 55 · prototype

```
BOOST_MP_CXX14_CONSTEXPR Integer boost::multiprecision::detail::karatsuba_sqrt(const Integer & x,Integer & r,size_t bits)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702591)

<a id="sym-1700853"></a>

## boost::multiprecision::default_ops::eval_signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 62 · prototype

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_backend<T>::value,int>::type boost::multiprecision::default_ops::eval_signbit(const T & val)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701045)

<a id="sym-1700854"></a>

## boost::multiprecision::default_ops::eval_signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 65 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!boost::multiprecision::detail::is_backend<T>::value,int>::type boost::multiprecision::default_ops::eval_signbit(const T & val)
```

Результат определяет оператор < для левого операнда val и правого операнда 0.

Границы Ctags · строки 65–65

```
65 Возвращает val < 0
```

<a id="sym-1700855"></a>

## boost::multiprecision::default_ops::eval_signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 67 · function

```
int boost::multiprecision::default_ops::eval_signbit(float val)
```

AST · строки 67–67

```
67 Возвращает (std::signbit)(val)
```

<a id="sym-1700856"></a>

## boost::multiprecision::default_ops::eval_signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 68 · function

```
int boost::multiprecision::default_ops::eval_signbit(double val)
```

AST · строки 68–68

```
68 Возвращает (std::signbit)(val)
```

<a id="sym-1700857"></a>

## boost::multiprecision::default_ops::eval_signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 69 · function

```
int boost::multiprecision::default_ops::eval_signbit(long double val)
```

AST · строки 69–69

```
69 Возвращает (std::signbit)(val)
```

<a id="sym-1700858"></a>

## boost::multiprecision::default_ops::signbitq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 71 · prototype

```
int boost::multiprecision::default_ops::signbitq(float128_type)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1701.md#sym-1700859)

<a id="sym-1700859"></a>

## boost::multiprecision::default_ops::eval_signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 72 · function

```
int boost::multiprecision::default_ops::eval_signbit(float128_type val)
```

Возвращает результат signbitq с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает signbitq(val)
```

<a id="sym-1700860"></a>

## boost::multiprecision::default_ops::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 76 · prototype

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_is_zero(const T & val)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700955)

<a id="sym-1700861"></a>

## boost::multiprecision::default_ops::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 97 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!std::is_convertible<V,T>::value>::type boost::multiprecision::default_ops::eval_add(T & result,V const & v)
```

AST · строки 97–102

```
99 Объявляет — T t;
100 Записывает в t значение v
101 Вызывает eval_add(result, t)
```

<a id="sym-1700862"></a>

## boost::multiprecision::default_ops::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 105 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,T>::value>::type boost::multiprecision::default_ops::eval_add(T & result,V const & v)
```

AST · строки 105–109

```
107 Объявляет — T t(v);
108 Вызывает eval_add(result, t)
```

<a id="sym-1700863"></a>

## boost::multiprecision::default_ops::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 112 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!std::is_convertible<V,T>::value>::type boost::multiprecision::default_ops::eval_subtract(T & result,V const & v)
```

AST · строки 112–117

```
114 Объявляет — T t;
115 Записывает в t значение v
116 Вызывает eval_subtract(result, t)
```

<a id="sym-1700864"></a>

## boost::multiprecision::default_ops::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 120 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,T>::value>::type boost::multiprecision::default_ops::eval_subtract(T & result,V const & v)
```

AST · строки 120–124

```
122 Объявляет — T t(v);
123 Вызывает eval_subtract(result, t)
```

<a id="sym-1700865"></a>

## boost::multiprecision::default_ops::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 127 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!std::is_convertible<V,T>::value>::type boost::multiprecision::default_ops::eval_multiply(T & result,V const & v)
```

AST · строки 127–132

```
129 Объявляет — T t;
130 Записывает в t значение v
131 Вызывает eval_multiply(result, t)
```

<a id="sym-1700866"></a>

## boost::multiprecision::default_ops::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 135 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<V,T>::value>::type boost::multiprecision::default_ops::eval_multiply(T & result,V const & v)
```

AST · строки 135–139

```
137 Объявляет — T t(v);
138 Вызывает eval_multiply(result, t)
```

<a id="sym-1700867"></a>

## boost::multiprecision::default_ops::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 142 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_multiply(T & t,const U & u,const V & v)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700906)

<a id="sym-1700868"></a>

## boost::multiprecision::default_ops::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 145 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(!std::is_same<T,U>::value && std::is_same<T,V>::value)>::type boost::multiprecision::default_ops::eval_multiply_add(T & t,const U & u,const V & v)
```

Границы Ctags · строки 145–150

```
147 Объявляет — T z;
148 Вызывает eval_multiply(z, u, v)
149 Вызывает eval_add(t, z)
```

<a id="sym-1700869"></a>

## boost::multiprecision::default_ops::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 152 · function

```
boost::multiprecision::default_ops::eval_multiply_add(T & t,const U & u,const V & v)
```

Передаёт управление eval_multiply_add с аргументами t, v, u. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 152–155

```
154 Вызывает eval_multiply_add(t, v, u)
```

<a id="sym-1700870"></a>

## boost::multiprecision::default_ops::eval_multiply_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 157 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(!std::is_same<T,U>::value && std::is_same<T,V>::value)>::type boost::multiprecision::default_ops::eval_multiply_subtract(T & t,const U & u,const V & v)
```

Границы Ctags · строки 157–162

```
159 Объявляет — T z;
160 Вызывает eval_multiply(z, u, v)
161 Вызывает eval_subtract(t, z)
```

<a id="sym-1700871"></a>

## boost::multiprecision::default_ops::eval_multiply_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 164 · function

```
boost::multiprecision::default_ops::eval_multiply_subtract(T & t,const U & u,const V & v)
```

Передаёт управление eval_multiply_subtract с аргументами t, v, u. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 164–167

```
166 Вызывает eval_multiply_subtract(t, v, u)
```

<a id="sym-1700872"></a>

## boost::multiprecision::default_ops::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 170 · function

```
boost::multiprecision::default_ops::eval_divide(T & result,V const & v)
```

AST · строки 170–175

```
172 Объявляет — T t;
173 Записывает в t значение v
174 Вызывает eval_divide(result, t)
```

<a id="sym-1700873"></a>

## boost::multiprecision::default_ops::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 178 · function

```
boost::multiprecision::default_ops::eval_divide(T & result,V const & v)
```

AST · строки 178–182

```
180 Объявляет — T t(v);
181 Вызывает eval_divide(result, t)
```

<a id="sym-1700874"></a>

## boost::multiprecision::default_ops::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 185 · function

```
boost::multiprecision::default_ops::eval_modulus(T & result,V const & v)
```

AST · строки 185–190

```
187 Объявляет — T t;
188 Записывает в t значение v
189 Вызывает eval_modulus(result, t)
```

<a id="sym-1700875"></a>

## boost::multiprecision::default_ops::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 193 · function

```
boost::multiprecision::default_ops::eval_modulus(T & result,V const & v)
```

AST · строки 193–197

```
195 Объявляет — T t(v);
196 Вызывает eval_modulus(result, t)
```

<a id="sym-1700876"></a>

## boost::multiprecision::default_ops::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 200 · function

```
boost::multiprecision::default_ops::eval_bitwise_and(T & result,V const & v)
```

AST · строки 200–205

```
202 Объявляет — T t;
203 Записывает в t значение v
204 Вызывает eval_bitwise_and(result, t)
```

<a id="sym-1700877"></a>

## boost::multiprecision::default_ops::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 208 · function

```
boost::multiprecision::default_ops::eval_bitwise_and(T & result,V const & v)
```

AST · строки 208–212

```
210 Объявляет — T t(v);
211 Вызывает eval_bitwise_and(result, t)
```

<a id="sym-1700878"></a>

## boost::multiprecision::default_ops::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 215 · function

```
boost::multiprecision::default_ops::eval_bitwise_or(T & result,V const & v)
```

AST · строки 215–220

```
217 Объявляет — T t;
218 Записывает в t значение v
219 Вызывает eval_bitwise_or(result, t)
```

<a id="sym-1700879"></a>

## boost::multiprecision::default_ops::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 223 · function

```
boost::multiprecision::default_ops::eval_bitwise_or(T & result,V const & v)
```

AST · строки 223–227

```
225 Объявляет — T t(v);
226 Вызывает eval_bitwise_or(result, t)
```

<a id="sym-1700880"></a>

## boost::multiprecision::default_ops::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 230 · function

```
boost::multiprecision::default_ops::eval_bitwise_xor(T & result,V const & v)
```

AST · строки 230–235

```
232 Объявляет — T t;
233 Записывает в t значение v
234 Вызывает eval_bitwise_xor(result, t)
```

<a id="sym-1700881"></a>

## boost::multiprecision::default_ops::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 238 · function

```
boost::multiprecision::default_ops::eval_bitwise_xor(T & result,V const & v)
```

AST · строки 238–242

```
240 Объявляет — T t(v);
241 Вызывает eval_bitwise_xor(result, t)
```

<a id="sym-1700882"></a>

## boost::multiprecision::default_ops::eval_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 246 · function

```
boost::multiprecision::default_ops::eval_complement(T & result,V const & v)
```

AST · строки 246–251

```
248 Объявляет — T t;
249 Записывает в t значение v
250 Вызывает eval_complement(result, t)
```

<a id="sym-1700883"></a>

## boost::multiprecision::default_ops::eval_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 254 · function

```
boost::multiprecision::default_ops::eval_complement(T & result,V const & v)
```

AST · строки 254–258

```
256 Объявляет — T t(v);
257 Вызывает eval_complement(result, t)
```

<a id="sym-1700884"></a>

## boost::multiprecision::default_ops::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 264 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_add(T & t,const U & u,const V & v)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700890)

Комментарий исходника

```

Default versions of 3-arg arithmetic functions, these mostly just forward to the 2 arg versions:
```

<a id="sym-1700885"></a>

## boost::multiprecision::default_ops::eval_add_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 267 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_add_default(T & t,const T & u,const T & v)
```

AST · строки 267–282

```
269 Если (&t == &v)
271   Вызывает eval_add(t, u)
273 Иначе
273   Если (&t == &u)
275     Вызывает eval_add(t, v)
277   Иначе
279     Записывает в t значение u
280     Вызывает eval_add(t, v)
```

<a id="sym-1700886"></a>

## boost::multiprecision::default_ops::eval_add_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 284 · function

```
boost::multiprecision::default_ops::eval_add_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 284–289

```
286 Объявляет — T vv;
287 Записывает в vv значение v
288 Вызывает eval_add(t, u, vv)
```

<a id="sym-1700887"></a>

## boost::multiprecision::default_ops::eval_add_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 291 · function

```
boost::multiprecision::default_ops::eval_add_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 291–295

```
293 Объявляет — T vv(v);
294 Вызывает eval_add(t, u, vv)
```

<a id="sym-1700888"></a>

## boost::multiprecision::default_ops::eval_add_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 297 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<U,number<T,et_on>>::value>::type boost::multiprecision::default_ops::eval_add_default(T & t,const U & u,const T & v)
```

Передаёт управление eval_add с аргументами t, v, u. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 297–300

```
299 Вызывает eval_add(t, v, u)
```

<a id="sym-1700889"></a>

## boost::multiprecision::default_ops::eval_add_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 302 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_add_default(T & t,const U & u,const V & v)
```

AST с фрагментами · строки 302–321

```
304 Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<T, V>::value)
316 Операция — else { t = u
319 Вызывает eval_add(t, v)
```

<a id="sym-1700890"></a>

## boost::multiprecision::default_ops::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 323 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_add(T & t,const U & u,const V & v)
```

Передаёт управление eval_add_default с аргументами t, u, v. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает eval_add_default(t, u, v)
```

<a id="sym-1700891"></a>

## boost::multiprecision::default_ops::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 329 · prototype

```
void BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::default_ops::eval_subtract(T & t,const U & u,const V & v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 161](symbols-1701.md#sym-1700870) · [строка 336](symbols-1701.md#sym-1700892) · [строка 354](symbols-1701.md#sym-1700893) · [строка 360](symbols-1701.md#sym-1700894)

<a id="sym-1700892"></a>

## boost::multiprecision::default_ops::eval_subtract_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 332 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_subtract_default(T & t,const T & u,const T & v)
```

AST · строки 332–348

```
334 Если ((&t == &v) && is_signed_number<T>::value)
336   Вызывает eval_subtract(t, u)
337   Вызывает t.negate()
339 Иначе
339   Если (&t == &u)
341     Вызывает eval_subtract(t, v)
343   Иначе
345     Записывает в t значение u
346     Вызывает eval_subtract(t, v)
```

<a id="sym-1700893"></a>

## boost::multiprecision::default_ops::eval_subtract_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 350 · function

```
boost::multiprecision::default_ops::eval_subtract_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 350–355

```
352 Объявляет — T vv;
353 Записывает в vv значение v
354 Вызывает eval_subtract(t, u, vv)
```

<a id="sym-1700894"></a>

## boost::multiprecision::default_ops::eval_subtract_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 357 · function

```
boost::multiprecision::default_ops::eval_subtract_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 357–361

```
359 Объявляет — T vv(v);
360 Вызывает eval_subtract(t, u, vv)
```

<a id="sym-1700895"></a>

## boost::multiprecision::default_ops::eval_subtract_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 363 · function

```
boost::multiprecision::default_ops::eval_subtract_default(T & t,const U & u,const T & v)
```

Границы Ctags · строки 363–368

```
365 Вызывает eval_subtract(t, v, u)
366 Если (!eval_is_zero(t) || (eval_signbit(u) != eval_signbit(v)))
367   Вызывает t.negate()
```

<a id="sym-1700896"></a>

## boost::multiprecision::default_ops::eval_subtract_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 370 · function

```
boost::multiprecision::default_ops::eval_subtract_default(T & t,const U & u,const T & v)
```

Границы Ctags · строки 370–374

```
372 Вызывает eval_subtract(t, v, u)
373 Вызывает t.negate()
```

<a id="sym-1700897"></a>

## boost::multiprecision::default_ops::eval_subtract_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 376 · function

```
boost::multiprecision::default_ops::eval_subtract_default(T & t,const U & u,const T & v)
```

Границы Ctags · строки 376–381

```
378 Объявляет — T temp;
379 Записывает в temp значение u
380 Вызывает eval_subtract(t, temp, v)
```

<a id="sym-1700898"></a>

## boost::multiprecision::default_ops::eval_subtract_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 383 · function

```
boost::multiprecision::default_ops::eval_subtract_default(T & t,const U & u,const T & v)
```

Границы Ctags · строки 383–387

```
385 Объявляет — T temp(u);
386 Вызывает eval_subtract(t, temp, v)
```

<a id="sym-1700899"></a>

## boost::multiprecision::default_ops::eval_subtract_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 389 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_subtract_default(T & t,const U & u,const V & v)
```

AST с фрагментами · строки 389–409

```
391 Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<T, V>::value)
404 Операция — else { t = u
407 Вызывает eval_subtract(t, v)
```

<a id="sym-1700900"></a>

## boost::multiprecision::default_ops::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 411 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_subtract(T & t,const U & u,const V & v)
```

Передаёт управление eval_subtract_default с аргументами t, u, v. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает eval_subtract_default(t, u, v)
```

<a id="sym-1700901"></a>

## boost::multiprecision::default_ops::eval_multiply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 417 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_multiply_default(T & t,const T & u,const T & v)
```

AST · строки 417–432

```
419 Если (&t == &v)
421   Вызывает eval_multiply(t, u)
423 Иначе
423   Если (&t == &u)
425     Вызывает eval_multiply(t, v)
427   Иначе
429     Записывает в t значение u
430     Вызывает eval_multiply(t, v)
```

<a id="sym-1700902"></a>

## boost::multiprecision::default_ops::eval_multiply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 435 · function

```
boost::multiprecision::default_ops::eval_multiply_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 435–440

```
437 Объявляет — T vv;
438 Записывает в vv значение v
439 Вызывает eval_multiply(t, u, vv)
```

<a id="sym-1700903"></a>

## boost::multiprecision::default_ops::eval_multiply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 442 · function

```
boost::multiprecision::default_ops::eval_multiply_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 442–446

```
444 Объявляет — T vv(v);
445 Вызывает eval_multiply(t, u, vv)
```

<a id="sym-1700904"></a>

## boost::multiprecision::default_ops::eval_multiply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 448 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<U,number<T,et_on>>::value>::type boost::multiprecision::default_ops::eval_multiply_default(T & t,const U & u,const T & v)
```

Передаёт управление eval_multiply с аргументами t, v, u. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 448–451

```
450 Вызывает eval_multiply(t, v, u)
```

<a id="sym-1700905"></a>

## boost::multiprecision::default_ops::eval_multiply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 454 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_multiply_default(T & t,const U & u,const V & v)
```

AST с фрагментами · строки 454–473

```
456 Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<T, V>::value)
468 Операция — else { t = number<T>::canonical_value(u)
471 Вызывает eval_multiply(t, v)
```

<a id="sym-1700906"></a>

## boost::multiprecision::default_ops::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 475 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_multiply(T & t,const U & u,const V & v)
```

Передаёт управление eval_multiply_default с аргументами t, u, v. Сам вызов записан как отдельная инструкция.

AST · строки 475–478

```
477 Вызывает eval_multiply_default(t, u, v)
```

<a id="sym-1700907"></a>

## boost::multiprecision::default_ops::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 481 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_multiply_add(T & t,const T & u,const T & v,const T & x)
```

AST · строки 481–494

```
483 Если ((void*)&x == (void*)&t)
485   Объявляет — T z;
486   Записывает в z значение number<T>::canonical_value(x)
487   Вызывает eval_multiply_add(t, u, v, z)
489 Иначе
491   Вызывает eval_multiply(t, u, v)
492   Вызывает eval_add(t, x)
```

<a id="sym-1700908"></a>

## boost::multiprecision::default_ops::make_T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 497 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!std::is_same<T,U>::value,T>::type boost::multiprecision::default_ops::make_T(const U & u)
```

Границы Ctags · строки 497–502

```
499 Объявляет — T t;
500 Записывает в t значение number<T>::canonical_value(u)
501 Возвращает t
```

<a id="sym-1700909"></a>

## boost::multiprecision::default_ops::make_T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 504 · function

```
BOOST_MP_CXX14_CONSTEXPR const T & boost::multiprecision::default_ops::make_T(const T & t)
```

Границы Ctags · строки 504–507

```
506 Возвращает t
```

<a id="sym-1700910"></a>

## boost::multiprecision::default_ops::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 510 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(!std::is_same<T,U>::value && std::is_same<T,V>::value)>::type boost::multiprecision::default_ops::eval_multiply_add(T & t,const U & u,const V & v,const X & x)
```

Границы Ctags · строки 510–513

```
512 Вызывает eval_multiply_add(t, make_T<T>(u), make_T<T>(v), make_T<T>(x))
```

<a id="sym-1700911"></a>

## boost::multiprecision::default_ops::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 515 · function

```
boost::multiprecision::default_ops::eval_multiply_add(T & t,const U & u,const V & v,const X & x)
```

Передаёт управление eval_multiply_add с аргументами t, v, u, x. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 515–518

```
517 Вызывает eval_multiply_add(t, v, u, x)
```

<a id="sym-1700912"></a>

## boost::multiprecision::default_ops::eval_multiply_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 520 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!(!std::is_same<T,U>::value && std::is_same<T,V>::value)>::type boost::multiprecision::default_ops::eval_multiply_subtract(T & t,const U & u,const V & v,const X & x)
```

Границы Ctags · строки 520–533

```
522 Если ((void*)&x == (void*)&t)
524   Объявляет — T z;
525   Записывает в z значение x
526   Вызывает eval_multiply_subtract(t, u, v, z)
528 Иначе
530   Вызывает eval_multiply(t, u, v)
531   Вызывает eval_subtract(t, x)
```

<a id="sym-1700913"></a>

## boost::multiprecision::default_ops::eval_multiply_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 535 · function

```
boost::multiprecision::default_ops::eval_multiply_subtract(T & t,const U & u,const V & v,const X & x)
```

Передаёт управление eval_multiply_subtract с аргументами t, v, u, x. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 535–538

```
537 Вызывает eval_multiply_subtract(t, v, u, x)
```

<a id="sym-1700914"></a>

## boost::multiprecision::default_ops::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 541 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_divide(T & t,const U & u,const V & v)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700921)

<a id="sym-1700915"></a>

## boost::multiprecision::default_ops::eval_divide_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 544 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_divide_default(T & t,const T & u,const T & v)
```

AST · строки 544–559

```
546 Если (&t == &u)
547   Вызывает eval_divide(t, v)
548 Иначе
548   Если (&t == &v)
550     Объявляет — T temp;
551     Вызывает eval_divide(temp, u, v)
552     Вызывает temp.swap(t)
554   Иначе
556     Записывает в t значение u
557     Вызывает eval_divide(t, v)
```

<a id="sym-1700916"></a>

## boost::multiprecision::default_ops::eval_divide_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 562 · function

```
boost::multiprecision::default_ops::eval_divide_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 562–567

```
564 Объявляет — T vv;
565 Записывает в vv значение v
566 Вызывает eval_divide(t, u, vv)
```

<a id="sym-1700917"></a>

## boost::multiprecision::default_ops::eval_divide_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 569 · function

```
boost::multiprecision::default_ops::eval_divide_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 569–573

```
571 Объявляет — T vv(v);
572 Вызывает eval_divide(t, u, vv)
```

<a id="sym-1700918"></a>

## boost::multiprecision::default_ops::eval_divide_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 575 · function

```
boost::multiprecision::default_ops::eval_divide_default(T & t,const U & u,const T & v)
```

Границы Ctags · строки 575–580

```
577 Объявляет — T uu;
578 Записывает в uu значение u
579 Вызывает eval_divide(t, uu, v)
```

<a id="sym-1700919"></a>

## boost::multiprecision::default_ops::eval_divide_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 582 · function

```
boost::multiprecision::default_ops::eval_divide_default(T & t,const U & u,const T & v)
```

Границы Ctags · строки 582–586

```
584 Объявляет — T uu(u);
585 Вызывает eval_divide(t, uu, v)
```

<a id="sym-1700920"></a>

## boost::multiprecision::default_ops::eval_divide_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 589 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_divide_default(T & t,const U & u,const V & v)
```

AST с фрагментами · строки 589–611

```
591 Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<T, V>::value)
606 Операция — else { t = u
609 Вызывает eval_divide(t, v)
```

<a id="sym-1700921"></a>

## boost::multiprecision::default_ops::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 613 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_divide(T & t,const U & u,const V & v)
```

Передаёт управление eval_divide_default с аргументами t, u, v. Сам вызов записан как отдельная инструкция.

AST · строки 613–616

```
615 Вызывает eval_divide_default(t, u, v)
```

<a id="sym-1700922"></a>

## boost::multiprecision::default_ops::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 619 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_modulus(T & t,const U & u,const V & v)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700929)

<a id="sym-1700923"></a>

## boost::multiprecision::default_ops::eval_modulus_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 622 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_modulus_default(T & t,const T & u,const T & v)
```

AST · строки 622–637

```
624 Если (&t == &u)
625   Вызывает eval_modulus(t, v)
626 Иначе
626   Если (&t == &v)
628     Объявляет — T temp;
629     Вызывает eval_modulus(temp, u, v)
630     Вызывает temp.swap(t)
632   Иначе
634     Записывает в t значение u
635     Вызывает eval_modulus(t, v)
```

<a id="sym-1700924"></a>

## boost::multiprecision::default_ops::eval_modulus_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 639 · function

```
boost::multiprecision::default_ops::eval_modulus_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 639–644

```
641 Объявляет — T vv;
642 Записывает в vv значение v
643 Вызывает eval_modulus(t, u, vv)
```

<a id="sym-1700925"></a>

## boost::multiprecision::default_ops::eval_modulus_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 646 · function

```
boost::multiprecision::default_ops::eval_modulus_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 646–650

```
648 Объявляет — T vv(v);
649 Вызывает eval_modulus(t, u, vv)
```

<a id="sym-1700926"></a>

## boost::multiprecision::default_ops::eval_modulus_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 652 · function

```
boost::multiprecision::default_ops::eval_modulus_default(T & t,const U & u,const T & v)
```

Границы Ctags · строки 652–657

```
654 Объявляет — T uu;
655 Записывает в uu значение u
656 Вызывает eval_modulus(t, uu, v)
```

<a id="sym-1700927"></a>

## boost::multiprecision::default_ops::eval_modulus_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 659 · function

```
boost::multiprecision::default_ops::eval_modulus_default(T & t,const U & u,const T & v)
```

Границы Ctags · строки 659–663

```
661 Объявляет — T uu(u);
662 Вызывает eval_modulus(t, uu, v)
```

<a id="sym-1700928"></a>

## boost::multiprecision::default_ops::eval_modulus_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 665 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_modulus_default(T & t,const U & u,const V & v)
```

AST с фрагментами · строки 665–686

```
667 Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<T, V>::value)
681 Операция — else { t = u
684 Вызывает eval_modulus(t, v)
```

<a id="sym-1700929"></a>

## boost::multiprecision::default_ops::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 688 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_modulus(T & t,const U & u,const V & v)
```

Передаёт управление eval_modulus_default с аргументами t, u, v. Сам вызов записан как отдельная инструкция.

AST · строки 688–691

```
690 Вызывает eval_modulus_default(t, u, v)
```

<a id="sym-1700930"></a>

## boost::multiprecision::default_ops::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 694 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_and(T & t,const U & u,const V & v)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700936)

<a id="sym-1700931"></a>

## boost::multiprecision::default_ops::eval_bitwise_and_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 697 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_and_default(T & t,const T & u,const T & v)
```

AST · строки 697–712

```
699 Если (&t == &v)
701   Вызывает eval_bitwise_and(t, u)
703 Иначе
703   Если (&t == &u)
705     Вызывает eval_bitwise_and(t, v)
707   Иначе
709     Записывает в t значение u
710     Вызывает eval_bitwise_and(t, v)
```

<a id="sym-1700932"></a>

## boost::multiprecision::default_ops::eval_bitwise_and_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 714 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<!std::is_convertible<U,T>::value>::type boost::multiprecision::default_ops::eval_bitwise_and_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 714–719

```
716 Объявляет — T vv;
717 Записывает в vv значение v
718 Вызывает eval_bitwise_and(t, u, vv)
```

<a id="sym-1700933"></a>

## boost::multiprecision::default_ops::eval_bitwise_and_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 721 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<U,T>::value>::type boost::multiprecision::default_ops::eval_bitwise_and_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 721–725

```
723 Объявляет — T vv(v);
724 Вызывает eval_bitwise_and(t, u, vv)
```

<a id="sym-1700934"></a>

## boost::multiprecision::default_ops::eval_bitwise_and_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 727 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<U,number<T,et_on>>::value>::type boost::multiprecision::default_ops::eval_bitwise_and_default(T & t,const U & u,const T & v)
```

Передаёт управление eval_bitwise_and с аргументами t, v, u. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 727–730

```
729 Вызывает eval_bitwise_and(t, v, u)
```

<a id="sym-1700935"></a>

## boost::multiprecision::default_ops::eval_bitwise_and_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 732 · function

```
boost::multiprecision::default_ops::eval_bitwise_and_default(T & t,const U & u,const V & v)
```

Границы Ctags · строки 732–736

```
734 Записывает в t значение u
735 Вызывает eval_bitwise_and(t, v)
```

<a id="sym-1700936"></a>

## boost::multiprecision::default_ops::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 738 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_and(T & t,const U & u,const V & v)
```

Передаёт управление eval_bitwise_and_default с аргументами t, u, v. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает eval_bitwise_and_default(t, u, v)
```

<a id="sym-1700937"></a>

## boost::multiprecision::default_ops::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 744 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_or(T & t,const U & u,const V & v)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700943)

<a id="sym-1700938"></a>

## boost::multiprecision::default_ops::eval_bitwise_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 747 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_or_default(T & t,const T & u,const T & v)
```

AST · строки 747–762

```
749 Если (&t == &v)
751   Вызывает eval_bitwise_or(t, u)
753 Иначе
753   Если (&t == &u)
755     Вызывает eval_bitwise_or(t, v)
757   Иначе
759     Записывает в t значение u
760     Вызывает eval_bitwise_or(t, v)
```

<a id="sym-1700939"></a>

## boost::multiprecision::default_ops::eval_bitwise_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 764 · function

```
boost::multiprecision::default_ops::eval_bitwise_or_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 764–769

```
766 Объявляет — T vv;
767 Записывает в vv значение v
768 Вызывает eval_bitwise_or(t, u, vv)
```

<a id="sym-1700940"></a>

## boost::multiprecision::default_ops::eval_bitwise_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 771 · function

```
boost::multiprecision::default_ops::eval_bitwise_or_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 771–775

```
773 Объявляет — T vv(v);
774 Вызывает eval_bitwise_or(t, u, vv)
```

<a id="sym-1700941"></a>

## boost::multiprecision::default_ops::eval_bitwise_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 777 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<U,number<T,et_on>>::value>::type boost::multiprecision::default_ops::eval_bitwise_or_default(T & t,const U & u,const T & v)
```

Передаёт управление eval_bitwise_or с аргументами t, v, u. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 777–780

```
779 Вызывает eval_bitwise_or(t, v, u)
```

<a id="sym-1700942"></a>

## boost::multiprecision::default_ops::eval_bitwise_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 782 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_or_default(T & t,const U & u,const V & v)
```

AST с фрагментами · строки 782–801

```
784 Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<T, V>::value)
796 Операция — else { t = u
799 Вызывает eval_bitwise_or(t, v)
```

<a id="sym-1700943"></a>

## boost::multiprecision::default_ops::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 803 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_or(T & t,const U & u,const V & v)
```

Передаёт управление eval_bitwise_or_default с аргументами t, u, v. Сам вызов записан как отдельная инструкция.

AST · строки 803–806

```
805 Вызывает eval_bitwise_or_default(t, u, v)
```

<a id="sym-1700944"></a>

## boost::multiprecision::default_ops::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 809 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_xor(T & t,const U & u,const V & v)
```

[Разбор связанной реализации](symbols-1701.md#sym-1700950)

<a id="sym-1700945"></a>

## boost::multiprecision::default_ops::eval_bitwise_xor_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 812 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_xor_default(T & t,const T & u,const T & v)
```

AST · строки 812–827

```
814 Если (&t == &v)
816   Вызывает eval_bitwise_xor(t, u)
818 Иначе
818   Если (&t == &u)
820     Вызывает eval_bitwise_xor(t, v)
822   Иначе
824     Записывает в t значение u
825     Вызывает eval_bitwise_xor(t, v)
```

<a id="sym-1700946"></a>

## boost::multiprecision::default_ops::eval_bitwise_xor_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 829 · function

```
boost::multiprecision::default_ops::eval_bitwise_xor_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 829–834

```
831 Объявляет — T vv;
832 Записывает в vv значение v
833 Вызывает eval_bitwise_xor(t, u, vv)
```

<a id="sym-1700947"></a>

## boost::multiprecision::default_ops::eval_bitwise_xor_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 836 · function

```
boost::multiprecision::default_ops::eval_bitwise_xor_default(T & t,const T & u,const U & v)
```

Границы Ctags · строки 836–840

```
838 Объявляет — T vv(v);
839 Вызывает eval_bitwise_xor(t, u, vv)
```

<a id="sym-1700948"></a>

## boost::multiprecision::default_ops::eval_bitwise_xor_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 842 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_convertible<U,number<T,et_on>>::value>::type boost::multiprecision::default_ops::eval_bitwise_xor_default(T & t,const U & u,const T & v)
```

Передаёт управление eval_bitwise_xor с аргументами t, v, u. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 842–845

```
844 Вызывает eval_bitwise_xor(t, v, u)
```

<a id="sym-1700949"></a>

## boost::multiprecision::default_ops::eval_bitwise_xor_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 847 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_xor_default(T & t,const U & u,const V & v)
```

AST с фрагментами · строки 847–866

```
849 Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<T, V>::value)
861 Операция — else { t = u
864 Вызывает eval_bitwise_xor(t, v)
```

<a id="sym-1700950"></a>

## boost::multiprecision::default_ops::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 868 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bitwise_xor(T & t,const U & u,const V & v)
```

Передаёт управление eval_bitwise_xor_default с аргументами t, u, v. Сам вызов записан как отдельная инструкция.

AST · строки 868–871

```
870 Вызывает eval_bitwise_xor_default(t, u, v)
```

<a id="sym-1700951"></a>

## boost::multiprecision::default_ops::eval_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 874 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_increment(T & val)
```

AST · строки 874–878

```
876 Операция — using ui_type = typename std::tuple_element<0, typename T::unsigned_types>::type;
877 Вызывает eval_add(val, static_cast<ui_type>(1u))
```

<a id="sym-1700952"></a>

## boost::multiprecision::default_ops::eval_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 880 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_decrement(T & val)
```

AST · строки 880–884

```
882 Операция — using ui_type = typename std::tuple_element<0, typename T::unsigned_types>::type;
883 Вызывает eval_subtract(val, static_cast<ui_type>(1u))
```

<a id="sym-1700953"></a>

## boost::multiprecision::default_ops::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 887 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_left_shift(T & result,const U & arg,const V val)
```

AST · строки 887–891

```
889 Записывает в result значение arg
890 Вызывает eval_left_shift(result, val)
```

<a id="sym-1700954"></a>

## boost::multiprecision::default_ops::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 894 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_right_shift(T & result,const U & arg,const V val)
```

AST · строки 894–898

```
896 Записывает в result значение arg
897 Вызывает eval_right_shift(result, val)
```

<a id="sym-1700955"></a>

## boost::multiprecision::default_ops::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 901 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_is_zero(const T & val)
```

AST · строки 901–905

```
903 Операция — using ui_type = typename std::tuple_element<0, typename T::unsigned_types>::type;
904 Возвращает val.compare(static_cast<ui_type>(0)) == 0
```

<a id="sym-1700956"></a>

## boost::multiprecision::default_ops::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 907 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::default_ops::eval_get_sign(const T & val)
```

AST · строки 907–911

```
909 Операция — using ui_type = typename std::tuple_element<0, typename T::unsigned_types>::type;
910 Возвращает val.compare(static_cast<ui_type>(0))
```

<a id="sym-1700957"></a>

## boost::multiprecision::default_ops::assign_components_imp2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 914 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::assign_components_imp2(T & result,const V & v1,const U & v2,const std::false_type &,const std::false_type &)
```

AST · строки 914–923

```
916 Операция — using component_number_type = typename component_type<number<T> >::type;
918 Объявляет — boost::multiprecision::detail::scoped_precision_options<component_number_type> sp(result);
919 Операция — (void)sp
921 Объявляет — component_number_type x(v1), y(v2);
922 Вызывает assign_components(result, x.backend(), y.backend())
```

<a id="sym-1700958"></a>

## boost::multiprecision::default_ops::assign_components_imp2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 925 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::assign_components_imp2(T & result,const V & v1,const U & v2,const std::true_type &,const std::false_type &)
```

AST · строки 925–930

```
927 Объявляет — boost::multiprecision::detail::scoped_source_precision<number<V>> scope;
928 Операция — (void)scope
929 Вызывает assign_components_imp2(result, number<V>(v1), v2, std::false_type(), std::false_type())
```

<a id="sym-1700959"></a>

## boost::multiprecision::default_ops::assign_components_imp2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 932 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::assign_components_imp2(T & result,const V & v1,const U & v2,const std::true_type &,const std::true_type &)
```

AST · строки 932–939

```
934 Объявляет — boost::multiprecision::detail::scoped_source_precision<number<V>> scope1;
935 Объявляет — boost::multiprecision::detail::scoped_source_precision<number<U>> scope2;
936 Операция — (void)scope1
937 Операция — (void)scope2
938 Вызывает assign_components_imp2(result, number<V>(v1), number<U>(v2), std::false_type(), std::false_type())
```

<a id="sym-1700960"></a>

## boost::multiprecision::default_ops::assign_components_imp2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 941 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::assign_components_imp2(T & result,const V & v1,const U & v2,const std::false_type &,const std::true_type &)
```

AST · строки 941–946

```
943 Объявляет — boost::multiprecision::detail::scoped_source_precision<number<U>> scope;
944 Операция — (void)scope
945 Вызывает assign_components_imp2(result, v1, number<U>(v2), std::false_type(), std::false_type())
```

<a id="sym-1700961"></a>

## boost::multiprecision::default_ops::assign_components_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 950 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::assign_components_imp(T & result,const V & v1,const U & v2,const std::integral_constant<int,number_kind_rational> &)
```

AST · строки 950–956

```
952 Записывает в result значение v1
953 Объявляет — T t;
954 Записывает в t значение v2
955 Вызывает eval_divide(result, t)
```

<a id="sym-1700962"></a>

## boost::multiprecision::default_ops::assign_components_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 959 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::assign_components_imp(T & result,const V & v1,const U & v2,const std::integral_constant<int,N> &)
```

AST · строки 959–962

```
961 Вызывает assign_components_imp2(result, v1, v2, boost::multiprecision::detail::is_backend<V>(), boost::multiprecision::detail::is_backend<U>())
```

<a id="sym-1700963"></a>

## boost::multiprecision::default_ops::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 965 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::assign_components(T & result,const V & v1,const U & v2)
```

AST с фрагментами · строки 965–968

```
967 Возвращает assign_components_imp(result, v1, v2, typename number_category<T>::type())
```

<a id="sym-1700964"></a>

## boost::multiprecision::default_ops::assign_from_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 971 · function

```
void boost::multiprecision::default_ops::assign_from_string_view(Result & result,const std::basic_string_view<char,Traits> & view)
```

AST · строки 971–977

```
975 Объявляет — std::string s(view);
976 Записывает в result значение s.c_str()
```

<a id="sym-1700965"></a>

## boost::multiprecision::default_ops::assign_from_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 979 · function

```
void boost::multiprecision::default_ops::assign_from_string_view(Result & result,const std::basic_string_view<char,Traits> & view_x,const std::basic_string_view<char,Traits> & view_y)
```

AST · строки 979–985

```
983 Объявляет — std::string x(view_x), y(view_y);
984 Вызывает assign_components(result, x.c_str(), y.c_str())
```

<a id="sym-1700966"></a>

## boost::multiprecision::default_ops::terminal::terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 998 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::default_ops::terminal::terminal(const R & v)
```

Границы Ctags · строки 998–998

```
998 Пустое тело функции.
```

<a id="sym-1700967"></a>

## boost::multiprecision::default_ops::terminal::terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 999 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::default_ops::terminal::terminal()
```

AST · строки 999–999

```
999 Пустое тело функции.
```

<a id="sym-1700968"></a>

## boost::multiprecision::default_ops::terminal::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1000 · function

```
BOOST_MP_CXX14_CONSTEXPR terminal & boost::multiprecision::default_ops::terminal::operator =(R val)
```

Границы Ctags · строки 1000–1004

```
1002 Записывает в value значение val
1003 Возвращает *this
```

<a id="sym-1700969"></a>

## boost::multiprecision::default_ops::terminal::operator R

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1006 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::default_ops::terminal::operator R() const
```

Границы Ctags · строки 1006–1006

```
1006 Возвращает value
```

<a id="sym-1700970"></a>

## boost::multiprecision::default_ops::check_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1041 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<R>::value,bool>::type boost::multiprecision::default_ops::check_in_range(const T & t)
```

Границы Ctags · строки 1041–1048

```
1044 Если ((t > 0) && std::numeric_limits<R>::is_specialized && std::numeric_limits<R>::is_bounded && (t > (std::numeric_limits<R>::max)()))
1045   Возвращает true
1046 Иначе
1047   Возвращает false
```

<a id="sym-1700971"></a>

## boost::multiprecision::default_ops::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1051 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<R>::value>::type boost::multiprecision::default_ops::eval_convert_to(R * result,const B & backend)
```

Границы Ctags с фрагментами · строки 1051–1073

```
1053 Операция — using next_type = typename calculate_next_larger_type<R, B>::type;
1054 Объявляет — next_type n = next_type();
1055 Вызывает eval_convert_to(&n, backend)
1056 Вызывает BOOST_IF_CONSTEXPR(!boost::multiprecision::detail::is_unsigned<R>::value && std::numeric_limits<R>::is_specialized && std::numeric_limits<R>::is_bounded)
1058 Если (n > static_cast<next_type>((std::numeric_limits<R>::max)()))
1060   Записывает в *result значение (std::numeric_limits<R>::max)()
1061   Завершает вызов без значения
1064 Вложенное определение — BOOST_IF_CONSTEXPR(std::numeric_limits<R>::is_specialized&& std::numeric_limits<R>::is_bounded)
1072 Записывает в *result значение static_cast<R>(n)
```

<a id="sym-1700972"></a>

## boost::multiprecision::default_ops::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1076 · function

```
boost::multiprecision::default_ops::eval_convert_to(R * result,const B & backend)
```

Границы Ctags · строки 1076–1092

```
1078 Операция — using next_type = typename calculate_next_larger_type<R, B>::type;
1079 Объявляет — next_type n = next_type();
1080 Вызывает eval_convert_to(&n, backend)
1081 Вложенное определение — BOOST_IF_CONSTEXPR(std::numeric_limits<R>::is_specialized && std::numeric_limits<R>::is_bounded)
1090 Объявляет — else *result = static_cast<R>(n);
```

<a id="sym-1700973"></a>

## boost::multiprecision::default_ops::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1095 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_enum<R>::value>::type boost::multiprecision::default_ops::eval_convert_to(R * result,const B & backend)
```

Границы Ctags · строки 1095–1100

```
1097 Объявляет — typename std::underlying_type<R>::type t{};
1098 Вызывает eval_convert_to(&t, backend)
1099 Записывает в *result значение static_cast<R>(t)
```

<a id="sym-1700974"></a>

## boost::multiprecision::default_ops::last_chance_eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1104 · function

```
void boost::multiprecision::default_ops::last_chance_eval_convert_to(terminal<R> * result,const B & backend,const std::integral_constant<bool,false> &)
```

AST с фрагментами · строки 1104–1131

```
1110 Вызывает BOOST_IF_CONSTEXPR (std::numeric_limits<R>::is_integer && !std::numeric_limits<R>::is_signed)
1111 Если (eval_get_sign(backend) < 0)
1112   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Attempt to convert negative value to an unsigned integer results in undefined behaviour"))
1113 Операция — BOOST_MP_TRY { result->value = boost::lexical_cast<R>(backend.str(0, std::ios_base::fmtflags(0)))
```

<a id="sym-1700975"></a>

## boost::multiprecision::default_ops::last_chance_eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1134 · function

```
void boost::multiprecision::default_ops::last_chance_eval_convert_to(terminal<R> * result,const B & backend,const std::integral_constant<bool,true> &)
```

AST с фрагментами · строки 1134–1155

```
1141 Если (eval_get_sign(backend) < 0)
1142   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Attempt to convert negative value to an unsigned integer results in undefined behaviour"))
1143 Операция — BOOST_MP_TRY { B t(backend)
1145 Объявляет — R mask = ~static_cast<R>(0u);
1146 Вызывает eval_bitwise_and(t, mask)
1147 Записывает в result->value значение boost::lexical_cast<R>(t.str(0, std::ios_base::fmtflags(0)))
```

<a id="sym-1700976"></a>

## boost::multiprecision::default_ops::last_chance_eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1159 · function

```
void boost::multiprecision::default_ops::last_chance_eval_convert_to(terminal<R> *,const B &,const std::integral_constant<bool,false> &)
```

AST · строки 1159–1162

```
1161 Операция — static_assert(sizeof(R) == 1, "This type can not be used in standalone mode. Please de-activate and file a bug at https://github.com/boostorg/multiprecision/");
```

<a id="sym-1700977"></a>

## boost::multiprecision::default_ops::last_chance_eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1165 · function

```
void boost::multiprecision::default_ops::last_chance_eval_convert_to(terminal<R> * result,const B & backend,const std::integral_constant<bool,true> &)
```

AST · строки 1165–1171

```
1167 Вызывает static_cast<void>(result)
1168 Вызывает static_cast<void>(backend)
1170 Операция — static_assert(sizeof(R) == 1, "This type can not be used in standalone mode. Please de-activate and file a bug at https://github.com/boostorg/multiprecision/");
```

<a id="sym-1700978"></a>

## boost::multiprecision::default_ops::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1175 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_convert_to(terminal<R> * result,const B & backend)
```

AST · строки 1175–1179

```
1177 Операция — using tag_type = std::integral_constant<bool, boost::multiprecision::detail::is_unsigned<R>::value && number_category<B>::value == number_kind_integer>;
1178 Вызывает last_chance_eval_convert_to(result, backend, tag_type())
```

<a id="sym-1700979"></a>

## boost::multiprecision::default_ops::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1182 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_convert_to(terminal<number<B1,et>> * result,const B2 & backend)
```

AST · строки 1182–1189

```
1188 Вызывает boost::multiprecision::detail::generic_interconvert(result->value.backend(), backend, number_category<B1>(), number_category<B2>())
```

<a id="sym-1700980"></a>

## boost::multiprecision::default_ops::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1192 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_convert_to(std::string * result,const B & backend)
```

AST · строки 1192–1195

```
1194 Записывает в *result значение backend.str(0, std::ios_base::fmtflags(0))
```

<a id="sym-1700981"></a>

## boost::multiprecision::default_ops::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1198 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_convert_to(std::complex<float> * result,const B & backend)
```

AST · строки 1198–1206

```
1200 Операция — using scalar_type = typename scalar_result_from_possible_complex<multiprecision::number<B> >::type;
1201 Объявляет — scalar_type re, im;
1202 Вызывает eval_real(re.backend(), backend)
1203 Вызывает eval_imag(im.backend(), backend)
1205 Записывает в *result значение std::complex<float>(re.template convert_to<float>(), im.template convert_to<float>())
```

<a id="sym-1700982"></a>

## boost::multiprecision::default_ops::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1209 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_convert_to(std::complex<double> * result,const B & backend)
```

AST · строки 1209–1217

```
1211 Операция — using scalar_type = typename scalar_result_from_possible_complex<multiprecision::number<B> >::type;
1212 Объявляет — scalar_type re, im;
1213 Вызывает eval_real(re.backend(), backend)
1214 Вызывает eval_imag(im.backend(), backend)
1216 Записывает в *result значение std::complex<double>(re.template convert_to<double>(), im.template convert_to<double>())
```

<a id="sym-1700983"></a>

## boost::multiprecision::default_ops::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1220 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_convert_to(std::complex<long double> * result,const B & backend)
```

AST · строки 1220–1228

```
1222 Операция — using scalar_type = typename scalar_result_from_possible_complex<multiprecision::number<B> >::type;
1223 Объявляет — scalar_type re, im;
1224 Вызывает eval_real(re.backend(), backend)
1225 Вызывает eval_imag(im.backend(), backend)
1227 Записывает в *result значение std::complex<long double>(re.template convert_to<long double>(), im.template convert_to<long double>())
```

<a id="sym-1700984"></a>

## boost::multiprecision::default_ops::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1234 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_abs(T & result,const U & arg)
```

AST · строки 1234–1241

```
1236 Операция — using type_list = typename U::signed_types ;
1237 Операция — using front = typename std::tuple_element<0, type_list>::type;
1238 Записывает в result значение arg
1239 Если (arg.compare(front(0)) < 0)
1240   Вызывает result.negate()
```

<a id="sym-1700985"></a>

## boost::multiprecision::default_ops::eval_fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1243 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_fabs(T & result,const U & arg)
```

AST · строки 1243–1251

```
1245 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The fabs function is only valid for floating point types.");
1246 Операция — using type_list = typename U::signed_types ;
1247 Операция — using front = typename std::tuple_element<0, type_list>::type;
1248 Записывает в result значение arg
1249 Если (arg.compare(front(0)) < 0)
1250   Вызывает result.negate()
```

<a id="sym-1700986"></a>

## boost::multiprecision::default_ops::eval_fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1254 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::default_ops::eval_fpclassify(const Backend & arg)
```

AST · строки 1254–1258

```
1256 Операция — static_assert(number_category<Backend>::value == number_kind_floating_point, "The fpclassify function is only valid for floating point types.");
1257 Возвращает eval_is_zero(arg) ? FP_ZERO : FP_NORMAL
```

<a id="sym-1700987"></a>

## boost::multiprecision::default_ops::eval_fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1261 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_fmod(T & result,const T & a,const T & b)
```

AST · строки 1261–1326

```
1263 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The fmod function is only valid for floating point types.");
1264 Если ((&result == &a) || (&result == &b))
1266   Объявляет — T temp;
1267   Вызывает eval_fmod(temp, a, b)
1268   Записывает в result значение temp
1269   Завершает вызов без значения
1271 Выбор ветви — switch (eval_fpclassify(a))
1273   Ветка FP_ZERO
1274     Записывает в result значение a
1275     Завершает вызов без значения
1276   Ветка FP_INFINITE
1277   Ветка FP_NAN
1278     Записывает в result значение std::numeric_limits<number<T> >::quiet_NaN().backend()
1279     Записывает в errno значение EDOM
1280     Завершает вызов без значения
1281   Ветка default
1282     Выходит из ближайшего цикла или switch — break;
1284 Выбор ветви — switch (eval_fpclassify(b))
1286   Ветка FP_ZERO
1287   Ветка FP_NAN
1288     Записывает в result значение std::numeric_limits<number<T> >::quiet_NaN().backend()
1289     Записывает в errno значение EDOM
1290     Завершает вызов без значения
1291   Ветка default
1292     Выходит из ближайшего цикла или switch — break;
1294 Объявляет — T n;
1295 Вызывает eval_divide(result, a, b)
1296 Если (eval_get_sign(result) < 0)
1297   Вызывает eval_ceil(n, result)
1298 Иначе
1299   Вызывает eval_floor(n, result)
1300 Вызывает eval_multiply(n, b)
1301 Вызывает eval_subtract(result, a, n)
1302 Если (eval_get_sign(result) != 0)
1309   Если (eval_get_sign(result) == eval_get_sign(b))
1311     Если (result.compare(b) >= 0)
1313       Вызывает eval_subtract(result, b)
1316   Иначе
1318     Записывает в n значение b
1319     Вызывает n.negate()
1320     Если (result.compare(n) >= 0)
1322       Вызывает eval_subtract(result, n)
```

<a id="sym-1700988"></a>

## boost::multiprecision::default_ops::eval_fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1328 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_arithmetic<A>::value,void>::type boost::multiprecision::default_ops::eval_fmod(T & result,const T & x,const A & a)
```

Границы Ctags · строки 1328–1335

```
1330 Операция — using canonical_type = typename boost::multiprecision::detail::canonical<A, T>::type ;
1331 Операция — using cast_type = typename std::conditional<std::is_same<A, canonical_type>::value, T, canonical_type>::type;
1332 Объявляет — cast_type c;
1333 Записывает в c значение a
1334 Вызывает eval_fmod(result, x, c)
```

<a id="sym-1700989"></a>

## boost::multiprecision::default_ops::eval_fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1338 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_arithmetic<A>::value,void>::type boost::multiprecision::default_ops::eval_fmod(T & result,const A & x,const T & a)
```

Границы Ctags · строки 1338–1345

```
1340 Операция — using canonical_type = typename boost::multiprecision::detail::canonical<A, T>::type ;
1341 Операция — using cast_type = typename std::conditional<std::is_same<A, canonical_type>::value, T, canonical_type>::type;
1342 Объявляет — cast_type c;
1343 Записывает в c значение x
1344 Вызывает eval_fmod(result, c, a)
```

<a id="sym-1700990"></a>

## boost::multiprecision::default_ops::eval_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1348 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_round(T & result,const T & a)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701004)

<a id="sym-1700991"></a>

## boost::multiprecision::default_ops::eval_remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1351 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_remquo(T & result,const T & a,const T & b,int * pi)
```

AST · строки 1351–1372

```
1353 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The remquo function is only valid for floating point types.");
1354 Если ((&result == &a) || (&result == &b))
1356   Объявляет — T temp;
1357   Вызывает eval_remquo(temp, a, b, pi)
1358   Записывает в result значение temp
1359   Завершает вызов без значения
1361 Объявляет — T n;
1362 Вызывает eval_divide(result, a, b)
1363 Вызывает eval_round(n, result)
1364 Вызывает eval_convert_to(pi, n)
1365 Вызывает eval_multiply(n, b)
1366 Вызывает eval_subtract(result, a, n)
1367 Если (eval_is_zero(result))
1369   Если (eval_signbit(a))
1370     Вызывает result.negate()
```

<a id="sym-1700992"></a>

## boost::multiprecision::default_ops::eval_remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1374 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_arithmetic<A>::value,void>::type boost::multiprecision::default_ops::eval_remquo(T & result,const T & x,const A & a,int * pi)
```

Границы Ctags · строки 1374–1381

```
1376 Операция — using canonical_type = typename boost::multiprecision::detail::canonical<A, T>::type ;
1377 Операция — using cast_type = typename std::conditional<std::is_same<A, canonical_type>::value, T, canonical_type>::type;
1378 Объявляет — cast_type c = cast_type();
1379 Записывает в c значение a
1380 Вызывает eval_remquo(result, x, c, pi)
```

<a id="sym-1700993"></a>

## boost::multiprecision::default_ops::eval_remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1383 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_arithmetic<A>::value,void>::type boost::multiprecision::default_ops::eval_remquo(T & result,const A & x,const T & a,int * pi)
```

Границы Ctags · строки 1383–1390

```
1385 Операция — using canonical_type = typename boost::multiprecision::detail::canonical<A, T>::type ;
1386 Операция — using cast_type = typename std::conditional<std::is_same<A, canonical_type>::value, T, canonical_type>::type;
1387 Объявляет — cast_type c = cast_type();
1388 Записывает в c значение x
1389 Вызывает eval_remquo(result, c, a, pi)
```

<a id="sym-1700994"></a>

## boost::multiprecision::default_ops::eval_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1392 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_remainder(T & result,const U & a,const V & b)
```

AST · строки 1392–1396

```
1394 Объявляет — int i(0);
1395 Вызывает eval_remquo(result, a, b, &i)
```

<a id="sym-1700995"></a>

## boost::multiprecision::default_ops::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1399 · prototype

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_gt(const B & a,const B & b)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701832)

<a id="sym-1700996"></a>

## boost::multiprecision::default_ops::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1401 · prototype

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_gt(const T & a,const U & b)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701835)

<a id="sym-1700997"></a>

## boost::multiprecision::default_ops::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1403 · prototype

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_lt(const B & a,const B & b)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701828)

<a id="sym-1700998"></a>

## boost::multiprecision::default_ops::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1405 · prototype

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_lt(const T & a,const U & b)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701831)

<a id="sym-1700999"></a>

## boost::multiprecision::default_ops::eval_fdim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1408 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_fdim(T & result,const T & a,const T & b)
```

AST · строки 1408–1438

```
1410 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
1411 Объявляет — const ui_type zero = 0u;
1412 Выбор ветви — switch (eval_fpclassify(b))
1414   Ветка FP_NAN
1415   Ветка FP_INFINITE
1416     Записывает в result значение zero
1417     Завершает вызов без значения
1418   Ветка default
1419     Выходит из ближайшего цикла или switch — break;
1421 Выбор ветви — switch (eval_fpclassify(a))
1423   Ветка FP_NAN
1424     Записывает в result значение zero
1425     Завершает вызов без значения
1426   Ветка FP_INFINITE
1427     Записывает в result значение a
1428     Завершает вызов без значения
1429   Ветка default
1430     Выходит из ближайшего цикла или switch — break;
1432 Если (eval_gt(a, b))
1434   Вызывает eval_subtract(result, a, b)
1436 Иначе
1437   Записывает в result значение zero
```

<a id="sym-1701000"></a>

## boost::multiprecision::default_ops::eval_fdim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1441 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_arithmetic<A>::value>::type boost::multiprecision::default_ops::eval_fdim(T & result,const T & a,const A & b)
```

Границы Ctags · строки 1441–1473

```
1443 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
1444 Операция — using arithmetic_type = typename boost::multiprecision::detail::canonical<A, T>::type ;
1445 Объявляет — const ui_type zero = 0u;
1446 Объявляет — arithmetic_type canonical_b = b;
1447 Выбор ветви — switch (BOOST_MP_FPCLASSIFY(b))
1449   Ветка FP_NAN
1450   Ветка FP_INFINITE
1451     Записывает в result значение zero
1452     Завершает вызов без значения
1453   Ветка default
1454     Выходит из ближайшего цикла или switch — break;
1456 Выбор ветви — switch (eval_fpclassify(a))
1458   Ветка FP_NAN
1459     Записывает в result значение zero
1460     Завершает вызов без значения
1461   Ветка FP_INFINITE
1462     Записывает в result значение a
1463     Завершает вызов без значения
1464   Ветка default
1465     Выходит из ближайшего цикла или switch — break;
1467 Если (eval_gt(a, canonical_b))
1469   Вызывает eval_subtract(result, a, canonical_b)
1471 Иначе
1472   Записывает в result значение zero
```

