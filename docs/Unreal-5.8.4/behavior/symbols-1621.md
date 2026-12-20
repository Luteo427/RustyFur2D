# Записи 1620001–1621000

[По модулям](README.md) · [Предыдущий том](symbols-1620.md) · [Следующий том](symbols-1622.md)

<a id="sym-1620001"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 916 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 916–923

```
918 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
919 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
920 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
922 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1620002"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 925 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 925–928

```
927 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1620003"></a>

## boost::atomics::detail::base_atomic_ref::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 931 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_negate(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 931–934

```
933 Возвращает extra_fp_operations::fetch_negate(this->storage(), order)
```

<a id="sym-1620004"></a>

## boost::atomics::detail::base_atomic_ref::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 936 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::add(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 936–939

```
938 Возвращает extra_fp_operations::add(this->storage(), v, order)
```

<a id="sym-1620005"></a>

## boost::atomics::detail::base_atomic_ref::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 941 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::sub(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 941–944

```
943 Возвращает extra_fp_operations::sub(this->storage(), v, order)
```

<a id="sym-1620006"></a>

## boost::atomics::detail::base_atomic_ref::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 946 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::negate(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 946–949

```
948 Возвращает extra_fp_operations::negate(this->storage(), order)
```

<a id="sym-1620007"></a>

## boost::atomics::detail::base_atomic_ref::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 951 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_add(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 951–954

```
953 Вызывает extra_fp_operations::opaque_add(this->storage(), v, order)
```

<a id="sym-1620008"></a>

## boost::atomics::detail::base_atomic_ref::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 956 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_sub(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 956–959

```
958 Вызывает extra_fp_operations::opaque_sub(this->storage(), v, order)
```

<a id="sym-1620009"></a>

## boost::atomics::detail::base_atomic_ref::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 961 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_negate(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 961–964

```
963 Вызывает extra_fp_operations::opaque_negate(this->storage(), order)
```

<a id="sym-1620010"></a>

## boost::atomics::detail::base_atomic_ref::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 967 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator +=(difference_type v) const
```

Возвращает результат add с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 967–970

```
969 Возвращает add(v)
```

<a id="sym-1620011"></a>

## boost::atomics::detail::base_atomic_ref::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 972 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator -=(difference_type v) const
```

Возвращает результат sub с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 972–975

```
974 Возвращает sub(v)
```

<a id="sym-1620012"></a>

## boost::atomics::detail::base_atomic_ref::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 977 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::wait(value_arg_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 977–983

```
979 Вызывает BOOST_ASSERT(order != memory_order_release)
980 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
982 Возвращает atomics::detail::bitwise_fp_cast< value_type >(wait_operations::wait(this->storage(), atomics::detail::bitwise_fp_cast< storage_type >(old_val), order))
```

<a id="sym-1620013"></a>

## boost::atomics::detail::base_atomic_ref::clear_padding_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 989 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::clear_padding_bits(atomics::detail::false_type) const
```

Границы Ctags · строки 989–991

```
990 Пустое тело функции.
```

<a id="sym-1620014"></a>

## boost::atomics::detail::base_atomic_ref::clear_padding_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 993 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::clear_padding_bits(atomics::detail::true_type) const
```

Границы Ctags · строки 993–996

```
995 Вызывает atomics::detail::clear_tail_padding_bits< atomics::detail::value_size_of< value_type >::value >(this->storage())
```

<a id="sym-1620015"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 999 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 999–1002

```
1001 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_fp_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1620016"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1004 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 1004–1010

```
1006 Объявляет — storage_type old_value = atomics::detail::bitwise_fp_cast< storage_type >(expected);
1007 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, atomics::detail::bitwise_fp_cast< storage_type >(desired), success_order, failure_order);
1008 Записывает в expected значение atomics::detail::bitwise_fp_cast< value_type >(old_value)
1009 Возвращает res
```

<a id="sym-1620017"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1012 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 1012–1015

```
1014 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_fp_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1620018"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1017 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 1017–1023

```
1019 Объявляет — storage_type old_value = atomics::detail::bitwise_fp_cast< storage_type >(expected);
1020 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, atomics::detail::bitwise_fp_cast< storage_type >(desired), success_order, failure_order);
1021 Записывает в expected значение atomics::detail::bitwise_fp_cast< value_type >(old_value)
1022 Возвращает res
```

<a id="sym-1620019"></a>

## boost::atomics::detail::base_atomic_ref::base_atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1056 · function

```
boost::atomics::detail::base_atomic_ref::base_atomic_ref(base_atomic_ref const & that)
```

Границы Ctags · строки 1056–1059

```
1058 Пустое тело функции.
```

<a id="sym-1620020"></a>

## boost::atomics::detail::base_atomic_ref::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1062 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::store(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1062–1069

```
1064 Вызывает BOOST_ASSERT(order != memory_order_consume)
1065 Вызывает BOOST_ASSERT(order != memory_order_acquire)
1066 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
1068 Вызывает core_operations::store(this->storage(), atomics::detail::bitwise_cast< storage_type >(v), order)
```

<a id="sym-1620021"></a>

## boost::atomics::detail::base_atomic_ref::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1071 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1071–1077

```
1073 Вызывает BOOST_ASSERT(order != memory_order_release)
1074 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
1076 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::load(this->storage(), order))
```

<a id="sym-1620022"></a>

## boost::atomics::detail::base_atomic_ref::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1079 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_add(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1079–1082

```
1081 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::fetch_add(this->storage(), static_cast< storage_type >(v * sizeof(T)), order))
```

<a id="sym-1620023"></a>

## boost::atomics::detail::base_atomic_ref::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1084 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_sub(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1084–1087

```
1086 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::fetch_sub(this->storage(), static_cast< storage_type >(v * sizeof(T)), order))
```

<a id="sym-1620024"></a>

## boost::atomics::detail::base_atomic_ref::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1089 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::exchange(value_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1089–1092

```
1091 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::exchange(this->storage(), atomics::detail::bitwise_cast< storage_type >(v), order))
```

<a id="sym-1620025"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1094 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 1094–1101

```
1096 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
1097 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
1098 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
1100 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1620026"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1103 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1103–1106

```
1105 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1620027"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1108 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 1108–1115

```
1110 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
1111 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
1112 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
1114 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1620028"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1117 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1117–1120

```
1119 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1620029"></a>

## boost::atomics::detail::base_atomic_ref::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1123 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::add(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1123–1126

```
1125 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::add(this->storage(), static_cast< storage_type >(v * sizeof(T)), order))
```

<a id="sym-1620030"></a>

## boost::atomics::detail::base_atomic_ref::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1128 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::sub(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1128–1131

```
1130 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::sub(this->storage(), static_cast< storage_type >(v * sizeof(T)), order))
```

<a id="sym-1620031"></a>

## boost::atomics::detail::base_atomic_ref::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1133 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_add(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1133–1136

```
1135 Вызывает extra_operations::opaque_add(this->storage(), static_cast< storage_type >(v * sizeof(T)), order)
```

<a id="sym-1620032"></a>

## boost::atomics::detail::base_atomic_ref::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1138 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_sub(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1138–1141

```
1140 Вызывает extra_operations::opaque_sub(this->storage(), static_cast< storage_type >(v * sizeof(T)), order)
```

<a id="sym-1620033"></a>

## boost::atomics::detail::base_atomic_ref::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1143 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::add_and_test(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1143–1146

```
1145 Возвращает extra_operations::add_and_test(this->storage(), static_cast< storage_type >(v * sizeof(T)), order)
```

<a id="sym-1620034"></a>

## boost::atomics::detail::base_atomic_ref::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1148 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::sub_and_test(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1148–1151

```
1150 Возвращает extra_operations::sub_and_test(this->storage(), static_cast< storage_type >(v * sizeof(T)), order)
```

<a id="sym-1620035"></a>

## boost::atomics::detail::base_atomic_ref::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1154 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator ++(int) const
```

Возвращает результат fetch_add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1154–1157

```
1156 Возвращает fetch_add(1)
```

<a id="sym-1620036"></a>

## boost::atomics::detail::base_atomic_ref::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1159 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator ++() const
```

Возвращает результат add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1159–1162

```
1161 Возвращает add(1)
```

<a id="sym-1620037"></a>

## boost::atomics::detail::base_atomic_ref::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1164 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator --(int) const
```

Возвращает результат fetch_sub с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1164–1167

```
1166 Возвращает fetch_sub(1)
```

<a id="sym-1620038"></a>

## boost::atomics::detail::base_atomic_ref::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1169 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator --() const
```

Возвращает результат sub с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1169–1172

```
1171 Возвращает sub(1)
```

<a id="sym-1620039"></a>

## boost::atomics::detail::base_atomic_ref::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1174 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator +=(difference_type v) const
```

Возвращает результат add с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1174–1177

```
1176 Возвращает add(v)
```

<a id="sym-1620040"></a>

## boost::atomics::detail::base_atomic_ref::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1179 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator -=(difference_type v) const
```

Возвращает результат sub с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1179–1182

```
1181 Возвращает sub(v)
```

<a id="sym-1620041"></a>

## boost::atomics::detail::base_atomic_ref::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1184 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::wait(value_arg_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1184–1190

```
1186 Вызывает BOOST_ASSERT(order != memory_order_release)
1187 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
1189 Возвращает atomics::detail::bitwise_cast< value_type >(wait_operations::wait(this->storage(), atomics::detail::bitwise_cast< storage_type >(old_val), order))
```

<a id="sym-1620042"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1195 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 1195–1198

```
1197 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1620043"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1200 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 1200–1206

```
1202 Объявляет — storage_type old_value = atomics::detail::bitwise_cast< storage_type >(expected);
1203 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order);
1204 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
1205 Возвращает res
```

<a id="sym-1620044"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1208 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 1208–1211

```
1210 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1620045"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 1213 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 1213–1219

```
1215 Объявляет — storage_type old_value = atomics::detail::bitwise_cast< storage_type >(expected);
1216 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order);
1217 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
1218 Возвращает res
```

<a id="sym-1620046"></a>

## boost::atomics::detail::clear_tail_padding_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_cast.hpp, строка 67 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::clear_tail_padding_bits(To & to,atomics::detail::true_type)
```

Границы Ctags · строки 67–70

```
69 Вызывает BOOST_ATOMIC_DETAIL_MEMSET(reinterpret_cast< unsigned char* >(atomics::detail::addressof(to)) + ValueSize, 0, sizeof(To) - ValueSize)
```

<a id="sym-1620047"></a>

## boost::atomics::detail::clear_tail_padding_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_cast.hpp, строка 73 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::clear_tail_padding_bits(To &,atomics::detail::false_type)
```

Границы Ctags · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-1620048"></a>

## boost::atomics::detail::clear_tail_padding_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_cast.hpp, строка 78 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::clear_tail_padding_bits(To & to)
```

Границы Ctags · строки 78–81

```
80 Вызывает atomics::detail::clear_tail_padding_bits< ValueSize >(to, atomics::detail::integral_constant< bool, ValueSize < sizeof(To) >())
```

<a id="sym-1620049"></a>

## boost::atomics::detail::bitwise_cast_memcpy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_cast.hpp, строка 84 · function

```
BOOST_FORCEINLINE To boost::atomics::detail::bitwise_cast_memcpy(From const & from)
```

Границы Ctags · строки 84–107

```
86 Операция — typedef typename atomics::detail::remove_cv< To >::type unqualified_to_t;
87 Объявляет — unqualified_to_t to;
88 Ветка препроцессора — #if !defined(BOOST_ATOMIC_NO_CLEAR_PADDING)
89   Объявляет — From from2(from);
90   Вызывает BOOST_ATOMIC_DETAIL_CLEAR_PADDING(atomics::detail::addressof(from2))
91   Вызывает BOOST_ATOMIC_DETAIL_MEMCPY ( atomics::detail::addressof(to), atomics::detail::addressof(from2), (FromValueSize < sizeof(unqualified_to_t) ? FromValueSize : sizeof(unqualified_to_t)) )
97   Ветка препроцессора — #else
98     Вызывает BOOST_ATOMIC_DETAIL_MEMCPY ( atomics::detail::addressof(to), atomics::detail::addressof(from), (FromValueSize < sizeof(unqualified_to_t) ? FromValueSize : sizeof(unqualified_to_t)) )
105 Вызывает atomics::detail::clear_tail_padding_bits< FromValueSize >(to)
106 Возвращает to
```

<a id="sym-1620050"></a>

## boost::atomics::detail::bitwise_cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_cast.hpp, строка 112 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_BITWISE_CAST To boost::atomics::detail::bitwise_cast_impl(From const & from,atomics::detail::true_type)
```

Возвращает результат BOOST_ATOMIC_DETAIL_BIT_CAST с аргументами typename atomics::detail::remove_cv< To >::type, from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 112–116

```
115 Возвращает BOOST_ATOMIC_DETAIL_BIT_CAST(typename atomics::detail::remove_cv< To >::type, from)
```

<a id="sym-1620051"></a>

## boost::atomics::detail::bitwise_cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_cast.hpp, строка 119 · function

```
BOOST_FORCEINLINE To boost::atomics::detail::bitwise_cast_impl(From const & from,atomics::detail::false_type)
```

Границы Ctags · строки 119–122

```
121 Возвращает atomics::detail::bitwise_cast_memcpy< To, FromValueSize >(from)
```

<a id="sym-1620052"></a>

## boost::atomics::detail::bitwise_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_cast.hpp, строка 125 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_BITWISE_CAST To boost::atomics::detail::bitwise_cast(From const & from)
```

Границы Ctags · строки 125–129

```
127 Возвращает atomics::detail::bitwise_cast_impl< To, FromValueSize >(from, atomics::detail::integral_constant< bool, FromValueSize == sizeof(To) && atomics::detail::has_unique_object_representations< From >::value >())
```

<a id="sym-1620053"></a>

## boost::atomics::detail::bitwise_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_cast.hpp, строка 134 · function

```
BOOST_FORCEINLINE To boost::atomics::detail::bitwise_cast(From const & from)
```

Границы Ctags · строки 134–137

```
136 Возвращает atomics::detail::bitwise_cast_memcpy< To, FromValueSize >(from)
```

<a id="sym-1620054"></a>

## boost::atomics::detail::bitwise_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_cast.hpp, строка 143 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_BITWISE_CAST To boost::atomics::detail::bitwise_cast(From const & from)
```

Границы Ctags · строки 143–146

```
145 Возвращает atomics::detail::bitwise_cast< To, sizeof(From) >(from)
```

<a id="sym-1620055"></a>

## boost::atomics::detail::bitwise_fp_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_fp_cast.hpp, строка 92 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_BITWISE_CAST To boost::atomics::detail::bitwise_fp_cast(From const & from)
```

Границы Ctags · строки 92–99

```
97 Возвращает atomics::detail::bitwise_cast_impl< To, BOOST_ATOMIC_DETAIL_BITWISE_FP_CAST_VALUE_SIZE_OF(From) >(from, atomics::detail::integral_constant< bool, atomics::detail::value_size_of< From >::value == sizeof(From) && atomics::detail::value_size_of< From >::value == sizeof(To) >())
```

<a id="sym-1620056"></a>

## boost::atomics::detail::bitwise_fp_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/bitwise_fp_cast.hpp, строка 105 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_BITWISE_CAST To boost::atomics::detail::bitwise_fp_cast(From const & from)
```

Границы Ctags · строки 105–108

```
107 Возвращает atomics::detail::bitwise_cast< To, BOOST_ATOMIC_DETAIL_BITWISE_FP_CAST_VALUE_SIZE_OF(From) >(from)
```

<a id="sym-1620057"></a>

## boost::atomics::detail::cas_based_exchange::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/cas_based_exchange.hpp, строка 35 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::cas_based_exchange::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 35–41

```
37 Объявляет — storage_type old_val;
38 Вызывает atomics::detail::non_atomic_load(storage, old_val)
39 Цикл с условием — while (!Base::compare_exchange_weak(storage, old_val, v, order, memory_order_relaxed))
40 Возвращает old_val
```

<a id="sym-1620058"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 63 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 63–79

```
65 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
67   Операция — __asm__ __volatile__ ( "stlb %[value], %[storage]\n\t" : [storage] "=Q" (storage) : [value] "r" (v) : "memory" )
75 Иначе
77   Записывает в storage значение v
```

<a id="sym-1620059"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 81 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 81–100

```
83 Объявляет — storage_type v;
84 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
86   Операция — __asm__ __volatile__ ( "ldab %[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
94 Иначе
96   Записывает в v значение storage
99 Возвращает v
```

<a id="sym-1620060"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 102 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 102–123

```
104 Объявляет — storage_type original;
105 Объявляет — uint32_t tmp;
106 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[original], %[storage]\n\t"\ "st" st_mo "exb %[tmp], %[value], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [tmp] "=&r" (tmp), [original] "=&r" (original), [storage] "+Q" (storage)\ : [value] "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
119 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
120 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
122 Возвращает original
```

<a id="sym-1620061"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 125 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 125–151

```
128 Объявляет — storage_type original;
129 Объявляет — bool success;
130 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "uxtb %[expected], %[expected]\n\t"\ "mov %[success], #0\n\t"\ "ld" ld_mo "exb %[original], %[storage]\n\t"\ "cmp %[original], %[expected]\n\t"\ "bne 1f\n\t"\ "st" st_mo "exb %[success], %[desired], %[storage]\n\t"\ "eor %[success], %[success], #1\n\t"\ "1:\n\t"\ : [original] "=&r" (original), [success] "=&r" (success), [storage] "+Q" (storage)\ : [expected] "r" (expected), [desired] "r" (desired)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
146 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(success_order)
147 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
149 Записывает в expected значение original
150 Возвращает success
```

<a id="sym-1620062"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 153 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 153–181

```
156 Объявляет — storage_type original;
157 Объявляет — bool success;
158 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "uxtb %[expected], %[expected]\n\t"\ "mov %[success], #0\n\t"\ "1:\n\t"\ "ld" ld_mo "exb %[original], %[storage]\n\t"\ "cmp %[original], %[expected]\n\t"\ "bne 2f\n\t"\ "st" st_mo "exb %[success], %[desired], %[storage]\n\t"\ "eors %[success], %[success], #1\n\t"\ "beq 1b\n\t"\ "2:\n\t"\ : [original] "=&r" (original), [success] "=&r" (success), [storage] "+Q" (storage)\ : [expected] "r" (expected), [desired] "r" (desired)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
176 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(success_order)
177 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
179 Записывает в expected значение original
180 Возвращает success
```

<a id="sym-1620063"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 183 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 183–205

```
185 Объявляет — storage_type original, result;
186 Объявляет — uint32_t tmp;
187 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[original], %[storage]\n\t"\ "add %[result], %[original], %[value]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
201 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
202 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
204 Возвращает original
```

<a id="sym-1620064"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 207 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 207–229

```
209 Объявляет — storage_type original, result;
210 Объявляет — uint32_t tmp;
211 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[original], %[storage]\n\t"\ "sub %[result], %[original], %[value]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
225 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
226 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
228 Возвращает original
```

<a id="sym-1620065"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 231 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 231–253

```
233 Объявляет — storage_type original, result;
234 Объявляет — uint32_t tmp;
235 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[original], %[storage]\n\t"\ "and %[result], %[original], %[value]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
249 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
250 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
252 Возвращает original
```

<a id="sym-1620066"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 255 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 255–277

```
257 Объявляет — storage_type original, result;
258 Объявляет — uint32_t tmp;
259 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[original], %[storage]\n\t"\ "orr %[result], %[original], %[value]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
273 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
274 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
276 Возвращает original
```

<a id="sym-1620067"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 279 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 279–301

```
281 Объявляет — storage_type original, result;
282 Объявляет — uint32_t tmp;
283 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[original], %[storage]\n\t"\ "eor %[result], %[original], %[value]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
297 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
298 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
300 Возвращает original
```

<a id="sym-1620068"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 303 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 303–306

```
305 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620069"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 308 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 308–311

```
310 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620070"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 325 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 325–341

```
327 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
329   Операция — __asm__ __volatile__ ( "stlh %[value], %[storage]\n\t" : [storage] "=Q" (storage) : [value] "r" (v) : "memory" )
337 Иначе
339   Записывает в storage значение v
```

<a id="sym-1620071"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 343 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 343–362

```
345 Объявляет — storage_type v;
346 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
348   Операция — __asm__ __volatile__ ( "ldah %[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
356 Иначе
358   Записывает в v значение storage
361 Возвращает v
```

<a id="sym-1620072"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 364 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 364–385

```
366 Объявляет — storage_type original;
367 Объявляет — uint32_t tmp;
368 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[original], %[storage]\n\t"\ "st" st_mo "exh %[tmp], %[value], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [tmp] "=&r" (tmp), [original] "=&r" (original), [storage] "+Q" (storage)\ : [value] "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
381 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
382 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
384 Возвращает original
```

<a id="sym-1620073"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 387 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 387–413

```
390 Объявляет — storage_type original;
391 Объявляет — bool success;
392 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "uxth %[expected], %[expected]\n\t"\ "mov %[success], #0\n\t"\ "ld" ld_mo "exh %[original], %[storage]\n\t"\ "cmp %[original], %[expected]\n\t"\ "bne 1f\n\t"\ "st" st_mo "exh %[success], %[desired], %[storage]\n\t"\ "eor %[success], %[success], #1\n\t"\ "1:\n\t"\ : [original] "=&r" (original), [success] "=&r" (success), [storage] "+Q" (storage)\ : [expected] "r" (expected), [desired] "r" (desired)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
408 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(success_order)
409 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
411 Записывает в expected значение original
412 Возвращает success
```

<a id="sym-1620074"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 415 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 415–443

```
418 Объявляет — storage_type original;
419 Объявляет — bool success;
420 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "uxth %[expected], %[expected]\n\t"\ "mov %[success], #0\n\t"\ "1:\n\t"\ "ld" ld_mo "exh %[original], %[storage]\n\t"\ "cmp %[original], %[expected]\n\t"\ "bne 2f\n\t"\ "st" st_mo "exh %[success], %[desired], %[storage]\n\t"\ "eors %[success], %[success], #1\n\t"\ "beq 1b\n\t"\ "2:\n\t"\ : [original] "=&r" (original), [success] "=&r" (success), [storage] "+Q" (storage)\ : [expected] "r" (expected), [desired] "r" (desired)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
438 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(success_order)
439 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
441 Записывает в expected значение original
442 Возвращает success
```

<a id="sym-1620075"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 445 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 445–467

```
447 Объявляет — storage_type original, result;
448 Объявляет — uint32_t tmp;
449 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[original], %[storage]\n\t"\ "add %[result], %[original], %[value]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
463 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
464 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
466 Возвращает original
```

<a id="sym-1620076"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 469 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 469–491

```
471 Объявляет — storage_type original, result;
472 Объявляет — uint32_t tmp;
473 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[original], %[storage]\n\t"\ "sub %[result], %[original], %[value]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
487 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
488 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
490 Возвращает original
```

<a id="sym-1620077"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 493 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 493–515

```
495 Объявляет — storage_type original, result;
496 Объявляет — uint32_t tmp;
497 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[original], %[storage]\n\t"\ "and %[result], %[original], %[value]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
511 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
512 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
514 Возвращает original
```

<a id="sym-1620078"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 517 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 517–539

```
519 Объявляет — storage_type original, result;
520 Объявляет — uint32_t tmp;
521 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[original], %[storage]\n\t"\ "orr %[result], %[original], %[value]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
535 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
536 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
538 Возвращает original
```

<a id="sym-1620079"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 541 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 541–563

```
543 Объявляет — storage_type original, result;
544 Объявляет — uint32_t tmp;
545 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[original], %[storage]\n\t"\ "eor %[result], %[original], %[value]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
559 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
560 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
562 Возвращает original
```

<a id="sym-1620080"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 565 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 565–568

```
567 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620081"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 570 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 570–573

```
572 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620082"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 587 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 587–603

```
589 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
591   Операция — __asm__ __volatile__ ( "stl %[value], %[storage]\n\t" : [storage] "=Q" (storage) : [value] "r" (v) : "memory" )
599 Иначе
601   Записывает в storage значение v
```

<a id="sym-1620083"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 605 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 605–624

```
607 Объявляет — storage_type v;
608 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
610   Операция — __asm__ __volatile__ ( "lda %[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
618 Иначе
620   Записывает в v значение storage
623 Возвращает v
```

<a id="sym-1620084"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 626 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 626–647

```
628 Объявляет — storage_type original;
629 Объявляет — uint32_t tmp;
630 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[original], %[storage]\n\t"\ "st" st_mo "ex %[tmp], %[value], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [tmp] "=&r" (tmp), [original] "=&r" (original), [storage] "+Q" (storage)\ : [value] "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
643 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
644 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
646 Возвращает original
```

<a id="sym-1620085"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 649 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 649–674

```
652 Объявляет — storage_type original;
653 Объявляет — bool success;
654 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "mov %[success], #0\n\t"\ "ld" ld_mo "ex %[original], %[storage]\n\t"\ "cmp %[original], %[expected]\n\t"\ "bne 1f\n\t"\ "st" st_mo "ex %[success], %[desired], %[storage]\n\t"\ "eor %[success], %[success], #1\n\t"\ "1:\n\t"\ : [original] "=&r" (original), [success] "=&r" (success), [storage] "+Q" (storage)\ : [expected] "Ir" (expected), [desired] "r" (desired)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
669 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(success_order)
670 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
672 Записывает в expected значение original
673 Возвращает success
```

<a id="sym-1620086"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 676 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 676–703

```
679 Объявляет — storage_type original;
680 Объявляет — bool success;
681 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "mov %[success], #0\n\t"\ "1:\n\t"\ "ld" ld_mo "ex %[original], %[storage]\n\t"\ "cmp %[original], %[expected]\n\t"\ "bne 2f\n\t"\ "st" st_mo "ex %[success], %[desired], %[storage]\n\t"\ "eors %[success], %[success], #1\n\t"\ "beq 1b\n\t"\ "2:\n\t"\ : [original] "=&r" (original), [success] "=&r" (success), [storage] "+Q" (storage)\ : [expected] "Ir" (expected), [desired] "r" (desired)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
698 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(success_order)
699 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
701 Записывает в expected значение original
702 Возвращает success
```

<a id="sym-1620087"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 705 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 705–727

```
707 Объявляет — storage_type original, result;
708 Объявляет — uint32_t tmp;
709 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[original], %[storage]\n\t"\ "add %[result], %[original], %[value]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
723 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
724 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
726 Возвращает original
```

<a id="sym-1620088"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 729 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 729–751

```
731 Объявляет — storage_type original, result;
732 Объявляет — uint32_t tmp;
733 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[original], %[storage]\n\t"\ "sub %[result], %[original], %[value]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
747 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
748 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
750 Возвращает original
```

<a id="sym-1620089"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 753 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 753–775

```
755 Объявляет — storage_type original, result;
756 Объявляет — uint32_t tmp;
757 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[original], %[storage]\n\t"\ "and %[result], %[original], %[value]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
771 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
772 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
774 Возвращает original
```

<a id="sym-1620090"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 777 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 777–799

```
779 Объявляет — storage_type original, result;
780 Объявляет — uint32_t tmp;
781 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[original], %[storage]\n\t"\ "orr %[result], %[original], %[value]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
795 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
796 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
798 Возвращает original
```

<a id="sym-1620091"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 801 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 801–823

```
803 Объявляет — storage_type original, result;
804 Объявляет — uint32_t tmp;
805 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[original], %[storage]\n\t"\ "eor %[result], %[original], %[value]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
819 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
820 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
822 Возвращает original
```

<a id="sym-1620092"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 825 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 825–828

```
827 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620093"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 830 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 830–833

```
832 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620094"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 864 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление exchange с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 864–867

```
866 Вызывает exchange(storage, v, order)
```

<a id="sym-1620095"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 869 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 869–892

```
871 Объявляет — storage_type original;
872 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
874   Операция — __asm__ __volatile__ ( "ldaexd %0, %H0, %1\n\t" : "=&r" (original) // %0 : "Q" (storage) // %1 )
881 Иначе
883   Операция — __asm__ __volatile__ ( "ldrexd %0, %H0, %1\n\t" : "=&r" (original) // %0 : "Q" (storage) // %1 )
891 Возвращает original
```

<a id="sym-1620096"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 894 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 894–915

```
896 Объявляет — storage_type original;
897 Объявляет — uint32_t tmp;
898 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %1, %H1, %2\n\t"\ "st" st_mo "exd %0, %3, %H3, %2\n\t"\ "teq %0, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (tmp), "=&r" (original), "+Q" (storage)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
911 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
912 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
914 Возвращает original
```

<a id="sym-1620097"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 917 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 917–945

```
920 Объявляет — storage_type original;
921 Объявляет — bool success;
922 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "mov %1, #0\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "cmp %0, %3\n\t"\ "it eq\n\t"\ "cmpeq %H0, %H3\n\t"\ "bne 1f\n\t"\ "st" st_mo "exd %1, %4, %H4, %2\n\t"\ "eor %1, %1, #1\n\t"\ "1:\n\t"\ : "=&r" (original), "=&r" (success), "+Q" (storage)\ : "r" (expected), "r" (desired)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
939 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(success_order)
940 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
942 Записывает в expected значение original
944 Возвращает success
```

<a id="sym-1620098"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 947 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 947–977

```
950 Объявляет — storage_type original;
951 Объявляет — bool success;
952 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "mov %1, #0\n\t"\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "cmp %0, %3\n\t"\ "it eq\n\t"\ "cmpeq %H0, %H3\n\t"\ "bne 2f\n\t"\ "st" st_mo "exd %1, %4, %H4, %2\n\t"\ "eors %1, %1, #1\n\t"\ "beq 1b\n\t"\ "2:\n\t"\ : "=&r" (original), "=&r" (success), "+Q" (storage)\ : "r" (expected), "r" (desired)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
971 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(success_order)
972 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
974 Записывает в expected значение original
976 Возвращает success
```

<a id="sym-1620099"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 979 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 979–1002

```
981 Объявляет — storage_type original, result;
982 Объявляет — uint32_t tmp;
983 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "adds " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(3) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(0) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(4) "\n\t"\ "adc " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(3) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(0) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(4) "\n\t"\ "st" st_mo "exd %1, %3, %H3, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (original), "=&r" (tmp), "+Q" (storage), "=&r" (result)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
998 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
999 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
1001 Возвращает original
```

<a id="sym-1620100"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 1004 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1004–1027

```
1006 Объявляет — storage_type original, result;
1007 Объявляет — uint32_t tmp;
1008 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "subs " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(3) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(0) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(4) "\n\t"\ "sbc " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(3) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(0) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(4) "\n\t"\ "st" st_mo "exd %1, %3, %H3, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (original), "=&r" (tmp), "+Q" (storage), "=&r" (result)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1023 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
1024 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
1026 Возвращает original
```

<a id="sym-1620101"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 1029 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1029–1052

```
1031 Объявляет — storage_type original, result;
1032 Объявляет — uint32_t tmp;
1033 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "and %3, %0, %4\n\t"\ "and %H3, %H0, %H4\n\t"\ "st" st_mo "exd %1, %3, %H3, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (original), "=&r" (tmp), "+Q" (storage), "=&r" (result)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1048 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
1049 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
1051 Возвращает original
```

<a id="sym-1620102"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 1054 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1054–1077

```
1056 Объявляет — storage_type original, result;
1057 Объявляет — uint32_t tmp;
1058 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "orr %3, %0, %4\n\t"\ "orr %H3, %H0, %H4\n\t"\ "st" st_mo "exd %1, %3, %H3, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (original), "=&r" (tmp), "+Q" (storage), "=&r" (result)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1073 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
1074 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
1076 Возвращает original
```

<a id="sym-1620103"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 1079 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1079–1102

```
1081 Объявляет — storage_type original, result;
1082 Объявляет — uint32_t tmp;
1083 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "eor %3, %0, %4\n\t"\ "eor %H3, %H0, %H4\n\t"\ "st" st_mo "exd %1, %3, %H3, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (original), "=&r" (tmp), "+Q" (storage), "=&r" (result)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1098 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
1099 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
1101 Возвращает original
```

<a id="sym-1620104"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 1104 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1104–1107

```
1106 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620105"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch32.hpp, строка 1109 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1109–1112

```
1111 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620106"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 59 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 59–75

```
61 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
63   Операция — __asm__ __volatile__ ( "stlrb %w[value], %[storage]\n\t" : [storage] "=Q" (storage) : [value] "r" (v) : "memory" )
71 Иначе
73   Записывает в storage значение v
```

<a id="sym-1620107"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 77 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST с фрагментами · строки 77–111

```
79 Объявляет — storage_type v;
80 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
82   Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_RCPC)
83     Если (order == memory_order_consume || order == memory_order_acquire)
85       Операция — __asm__ __volatile__ ( "ldaprb %w[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
93     Фрагмент с неоднозначным синтаксисом — else
96   Операция — __asm__ __volatile__ ( "ldarb %w[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
105 Иначе
107   Записывает в v значение storage
110 Возвращает v
```

<a id="sym-1620108"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 113 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 113–145

```
115 Объявляет — storage_type original;
116 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
117   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "swp" ld_mo st_mo "b %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
125   Ветка препроцессора — #else
126     Объявляет — uint32_t tmp;
128     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[original], %[storage]\n\t"\ "st" st_mo "xrb %w[tmp], %w[value], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "r" (v)\ : "memory"\ );
141 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
142 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
144 Возвращает original
```

<a id="sym-1620109"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 147 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 147–190

```
150 Объявляет — storage_type original;
151 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
152   Записывает в original значение expected
154   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "cas" ld_mo st_mo "b %w[original], %w[desired], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "+r" (original)\ : [desired] "r" (desired)\ : "memory"\ );
163   Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
164   Объявляет — bool success = original == expected;
165   Ветка препроцессора — #else
166     Объявляет — bool success;
168     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "uxtb %w[expected], %w[expected]\n\t"\ "mov %w[success], #0\n\t"\ "ld" ld_mo "xrb %w[original], %[storage]\n\t"\ "cmp %w[original], %w[expected]\n\t"\ "b.ne 1f\n\t"\ "st" st_mo "xrb %w[success], %w[desired], %[storage]\n\t"\ "eor %w[success], %w[success], #1\n\t"\ "1:\n\t"\ : [success] "=&r" (success), [storage] "+Q" (storage), [original] "=&r" (original)\ : [desired] "r" (desired), [expected] "r" (expected)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
184     Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
186 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
188 Записывает в expected значение original
189 Возвращает success
```

<a id="sym-1620110"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 192 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 192–236

```
195 Объявляет — storage_type original;
196 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
197   Записывает в original значение expected
199   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "cas" ld_mo st_mo "b %w[original], %w[desired], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "+r" (original)\ : [desired] "r" (desired)\ : "memory"\ );
208   Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
209   Объявляет — bool success = original == expected;
210   Ветка препроцессора — #else
211     Объявляет — bool success;
213     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "uxtb %w[expected], %w[expected]\n\t"\ "1:\n\t"\ "ld" ld_mo "xrb %w[original], %[storage]\n\t"\ "cmp %w[original], %w[expected]\n\t"\ "b.ne 2f\n\t"\ "st" st_mo "xrb %w[success], %w[desired], %[storage]\n\t"\ "cbnz %w[success], 1b\n\t"\ "2:\n\t"\ "cset %w[success], eq\n\t"\ : [success] "=&r" (success), [storage] "+Q" (storage), [original] "=&r" (original)\ : [desired] "r" (desired), [expected] "r" (expected)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
230     Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
232 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
234 Записывает в expected значение original
235 Возвращает success
```

<a id="sym-1620111"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 238 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 238–272

```
240 Объявляет — storage_type original;
241 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
242   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldadd" ld_mo st_mo "b %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
250   Ветка препроцессора — #else
251     Объявляет — storage_type result;
252     Объявляет — uint32_t tmp;
254     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[original], %[storage]\n\t"\ "add %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Ir" (v)\ : "memory"\ );
268 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
269 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
271 Возвращает original
```

<a id="sym-1620112"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 274 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 274–311

```
276 Объявляет — storage_type original;
277 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
278   Записывает в v значение -v
280   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldadd" ld_mo st_mo "b %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
289   Ветка препроцессора — #else
290     Объявляет — storage_type result;
291     Объявляет — uint32_t tmp;
293     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[original], %[storage]\n\t"\ "sub %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Ir" (v)\ : "memory"\ );
307 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
308 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
310 Возвращает original
```

<a id="sym-1620113"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 313 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 313–349

```
315 Объявляет — storage_type original;
316 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
317   Записывает в v значение ~v
319   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldclr" ld_mo st_mo "b %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
327   Ветка препроцессора — #else
328     Объявляет — storage_type result;
329     Объявляет — uint32_t tmp;
331     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[original], %[storage]\n\t"\ "and %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Kr" (v)\ : "memory"\ );
345 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
346 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
348 Возвращает original
```

<a id="sym-1620114"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 351 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 351–385

```
353 Объявляет — storage_type original;
354 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
355   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldset" ld_mo st_mo "b %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
363   Ветка препроцессора — #else
364     Объявляет — storage_type result;
365     Объявляет — uint32_t tmp;
367     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[original], %[storage]\n\t"\ "orr %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Kr" (v)\ : "memory"\ );
381 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
382 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
384 Возвращает original
```

<a id="sym-1620115"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 387 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 387–421

```
389 Объявляет — storage_type original;
390 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
391   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldeor" ld_mo st_mo "b %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
399   Ветка препроцессора — #else
400     Объявляет — storage_type result;
401     Объявляет — uint32_t tmp;
403     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[original], %[storage]\n\t"\ "eor %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Kr" (v)\ : "memory"\ );
417 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
418 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
420 Возвращает original
```

<a id="sym-1620116"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 423 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 423–426

```
425 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620117"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 428 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 428–431

```
430 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620118"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 445 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 445–461

```
447 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
449   Операция — __asm__ __volatile__ ( "stlrh %w[value], %[storage]\n\t" : [storage] "=Q" (storage) : [value] "r" (v) : "memory" )
457 Иначе
459   Записывает в storage значение v
```

<a id="sym-1620119"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 463 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST с фрагментами · строки 463–497

```
465 Объявляет — storage_type v;
466 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
468   Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_RCPC)
469     Если (order == memory_order_consume || order == memory_order_acquire)
471       Операция — __asm__ __volatile__ ( "ldaprh %w[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
479     Фрагмент с неоднозначным синтаксисом — else
482   Операция — __asm__ __volatile__ ( "ldarh %w[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
491 Иначе
493   Записывает в v значение storage
496 Возвращает v
```

<a id="sym-1620120"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 499 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 499–531

```
501 Объявляет — storage_type original;
502 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
503   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "swp" ld_mo st_mo "h %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
511   Ветка препроцессора — #else
512     Объявляет — uint32_t tmp;
514     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[original], %[storage]\n\t"\ "st" st_mo "xrh %w[tmp], %w[value], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "r" (v)\ : "memory"\ );
527 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
528 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
530 Возвращает original
```

<a id="sym-1620121"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 533 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 533–576

```
536 Объявляет — storage_type original;
537 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
538   Записывает в original значение expected
540   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "cas" ld_mo st_mo "h %w[original], %w[desired], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "+r" (original)\ : [desired] "r" (desired)\ : "memory"\ );
549   Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
550   Объявляет — bool success = original == expected;
551   Ветка препроцессора — #else
552     Объявляет — bool success;
554     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "uxth %w[expected], %w[expected]\n\t"\ "mov %w[success], #0\n\t"\ "ld" ld_mo "xrh %w[original], %[storage]\n\t"\ "cmp %w[original], %w[expected]\n\t"\ "b.ne 1f\n\t"\ "st" st_mo "xrh %w[success], %w[desired], %[storage]\n\t"\ "eor %w[success], %w[success], #1\n\t"\ "1:\n\t"\ : [success] "=&r" (success), [storage] "+Q" (storage), [original] "=&r" (original)\ : [desired] "r" (desired), [expected] "r" (expected)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
570     Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
572 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
574 Записывает в expected значение original
575 Возвращает success
```

<a id="sym-1620122"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 578 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 578–622

```
581 Объявляет — storage_type original;
582 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
583   Записывает в original значение expected
585   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "cas" ld_mo st_mo "h %w[original], %w[desired], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "+r" (original)\ : [desired] "r" (desired)\ : "memory"\ );
594   Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
595   Объявляет — bool success = original == expected;
596   Ветка препроцессора — #else
597     Объявляет — bool success;
599     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "uxth %w[expected], %w[expected]\n\t"\ "1:\n\t"\ "ld" ld_mo "xrh %w[original], %[storage]\n\t"\ "cmp %w[original], %w[expected]\n\t"\ "b.ne 2f\n\t"\ "st" st_mo "xrh %w[success], %w[desired], %[storage]\n\t"\ "cbnz %w[success], 1b\n\t"\ "2:\n\t"\ "cset %w[success], eq\n\t"\ : [success] "=&r" (success), [storage] "+Q" (storage), [original] "=&r" (original)\ : [desired] "r" (desired), [expected] "r" (expected)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
616     Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
618 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
620 Записывает в expected значение original
621 Возвращает success
```

<a id="sym-1620123"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 624 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 624–658

```
626 Объявляет — storage_type original;
627 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
628   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldadd" ld_mo st_mo "h %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
636   Ветка препроцессора — #else
637     Объявляет — storage_type result;
638     Объявляет — uint32_t tmp;
640     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[original], %[storage]\n\t"\ "add %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Ir" (v)\ : "memory"\ );
654 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
655 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
657 Возвращает original
```

<a id="sym-1620124"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 660 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 660–697

```
662 Объявляет — storage_type original;
663 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
664   Записывает в v значение -v
666   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldadd" ld_mo st_mo "h %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
675   Ветка препроцессора — #else
676     Объявляет — storage_type result;
677     Объявляет — uint32_t tmp;
679     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[original], %[storage]\n\t"\ "sub %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Ir" (v)\ : "memory"\ );
693 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
694 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
696 Возвращает original
```

<a id="sym-1620125"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 699 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 699–735

```
701 Объявляет — storage_type original;
702 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
703   Записывает в v значение ~v
705   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldclr" ld_mo st_mo "h %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
713   Ветка препроцессора — #else
714     Объявляет — storage_type result;
715     Объявляет — uint32_t tmp;
717     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[original], %[storage]\n\t"\ "and %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Kr" (v)\ : "memory"\ );
731 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
732 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
734 Возвращает original
```

<a id="sym-1620126"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 737 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 737–771

```
739 Объявляет — storage_type original;
740 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
741   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldset" ld_mo st_mo "h %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
749   Ветка препроцессора — #else
750     Объявляет — storage_type result;
751     Объявляет — uint32_t tmp;
753     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[original], %[storage]\n\t"\ "orr %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Kr" (v)\ : "memory"\ );
767 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
768 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
770 Возвращает original
```

<a id="sym-1620127"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 773 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 773–807

```
775 Объявляет — storage_type original;
776 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
777   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldeor" ld_mo st_mo "h %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
785   Ветка препроцессора — #else
786     Объявляет — storage_type result;
787     Объявляет — uint32_t tmp;
789     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[original], %[storage]\n\t"\ "eor %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Kr" (v)\ : "memory"\ );
803 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
804 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
806 Возвращает original
```

<a id="sym-1620128"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 809 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 809–812

```
811 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620129"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 814 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 814–817

```
816 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620130"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 831 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 831–847

```
833 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
835   Операция — __asm__ __volatile__ ( "stlr %w[value], %[storage]\n\t" : [storage] "=Q" (storage) : [value] "r" (v) : "memory" )
843 Иначе
845   Записывает в storage значение v
```

<a id="sym-1620131"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 849 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST с фрагментами · строки 849–883

```
851 Объявляет — storage_type v;
852 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
854   Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_RCPC)
855     Если (order == memory_order_consume || order == memory_order_acquire)
857       Операция — __asm__ __volatile__ ( "ldapr %w[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
865     Фрагмент с неоднозначным синтаксисом — else
868   Операция — __asm__ __volatile__ ( "ldar %w[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
877 Иначе
879   Записывает в v значение storage
882 Возвращает v
```

<a id="sym-1620132"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 885 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 885–917

```
887 Объявляет — storage_type original;
888 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
889   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "swp" ld_mo st_mo " %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
897   Ветка препроцессора — #else
898     Объявляет — uint32_t tmp;
900     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[original], %[storage]\n\t"\ "st" st_mo "xr %w[tmp], %w[value], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "r" (v)\ : "memory"\ );
913 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
914 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
916 Возвращает original
```

<a id="sym-1620133"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 919 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 919–961

```
922 Объявляет — storage_type original;
923 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
924   Записывает в original значение expected
926   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "cas" ld_mo st_mo " %w[original], %w[desired], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "+r" (original)\ : [desired] "r" (desired)\ : "memory"\ );
935   Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
936   Объявляет — bool success = original == expected;
937   Ветка препроцессора — #else
938     Объявляет — bool success;
940     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "mov %w[success], #0\n\t"\ "ld" ld_mo "xr %w[original], %[storage]\n\t"\ "cmp %w[original], %w[expected]\n\t"\ "b.ne 1f\n\t"\ "st" st_mo "xr %w[success], %w[desired], %[storage]\n\t"\ "eor %w[success], %w[success], #1\n\t"\ "1:\n\t"\ : [success] "=&r" (success), [storage] "+Q" (storage), [original] "=&r" (original)\ : [desired] "r" (desired), [expected] "Ir" (expected)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
955     Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
957 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
959 Записывает в expected значение original
960 Возвращает success
```

<a id="sym-1620134"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 963 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 963–1006

```
966 Объявляет — storage_type original;
967 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
968   Записывает в original значение expected
970   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "cas" ld_mo st_mo " %w[original], %w[desired], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "+r" (original)\ : [desired] "r" (desired)\ : "memory"\ );
979   Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
980   Объявляет — bool success = original == expected;
981   Ветка препроцессора — #else
982     Объявляет — bool success;
984     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[original], %[storage]\n\t"\ "cmp %w[original], %w[expected]\n\t"\ "b.ne 2f\n\t"\ "st" st_mo "xr %w[success], %w[desired], %[storage]\n\t"\ "cbnz %w[success], 1b\n\t"\ "2:\n\t"\ "cset %w[success], eq\n\t"\ : [success] "=&r" (success), [storage] "+Q" (storage), [original] "=&r" (original)\ : [desired] "r" (desired), [expected] "Ir" (expected)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1000     Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
1002 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1004 Записывает в expected значение original
1005 Возвращает success
```

<a id="sym-1620135"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1008 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1008–1042

```
1010 Объявляет — storage_type original;
1011 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1012   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldadd" ld_mo st_mo " %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1020   Ветка препроцессора — #else
1021     Объявляет — storage_type result;
1022     Объявляет — uint32_t tmp;
1024     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[original], %[storage]\n\t"\ "add %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Ir" (v)\ : "memory"\ );
1038 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1039 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1041 Возвращает original
```

<a id="sym-1620136"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1044 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1044–1081

```
1046 Объявляет — storage_type original;
1047 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1048   Записывает в v значение -v
1050   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldadd" ld_mo st_mo " %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1059   Ветка препроцессора — #else
1060     Объявляет — storage_type result;
1061     Объявляет — uint32_t tmp;
1063     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[original], %[storage]\n\t"\ "sub %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Ir" (v)\ : "memory"\ );
1077 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1078 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1080 Возвращает original
```

<a id="sym-1620137"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1083 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1083–1119

```
1085 Объявляет — storage_type original;
1086 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1087   Записывает в v значение ~v
1089   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldclr" ld_mo st_mo " %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1097   Ветка препроцессора — #else
1098     Объявляет — storage_type result;
1099     Объявляет — uint32_t tmp;
1101     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[original], %[storage]\n\t"\ "and %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Kr" (v)\ : "memory"\ );
1115 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1116 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1118 Возвращает original
```

<a id="sym-1620138"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1121 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1121–1155

```
1123 Объявляет — storage_type original;
1124 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1125   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldset" ld_mo st_mo " %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1133   Ветка препроцессора — #else
1134     Объявляет — storage_type result;
1135     Объявляет — uint32_t tmp;
1137     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[original], %[storage]\n\t"\ "orr %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Kr" (v)\ : "memory"\ );
1151 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1152 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1154 Возвращает original
```

<a id="sym-1620139"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1157 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1157–1191

```
1159 Объявляет — storage_type original;
1160 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1161   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldeor" ld_mo st_mo " %w[value], %w[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1169   Ветка препроцессора — #else
1170     Объявляет — storage_type result;
1171     Объявляет — uint32_t tmp;
1173     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[original], %[storage]\n\t"\ "eor %w[result], %w[original], %w[value]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Kr" (v)\ : "memory"\ );
1187 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1188 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1190 Возвращает original
```

<a id="sym-1620140"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1193 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1193–1196

```
1195 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620141"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1198 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1198–1201

```
1200 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620142"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1215 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 1215–1231

```
1217 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
1219   Операция — __asm__ __volatile__ ( "stlr %x[value], %[storage]\n\t" : [storage] "=Q" (storage) : [value] "r" (v) : "memory" )
1227 Иначе
1229   Записывает в storage значение v
```

<a id="sym-1620143"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1233 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST с фрагментами · строки 1233–1267

```
1235 Объявляет — storage_type v;
1236 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
1238   Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_RCPC)
1239     Если (order == memory_order_consume || order == memory_order_acquire)
1241       Операция — __asm__ __volatile__ ( "ldapr %x[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
1249     Фрагмент с неоднозначным синтаксисом — else
1252   Операция — __asm__ __volatile__ ( "ldar %x[value], %[storage]\n\t" : [value] "=r" (v) : [storage] "Q" (storage) : "memory" )
1261 Иначе
1263   Записывает в v значение storage
1266 Возвращает v
```

<a id="sym-1620144"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1269 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1269–1301

```
1271 Объявляет — storage_type original;
1272 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1273   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "swp" ld_mo st_mo " %x[value], %x[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1281   Ветка препроцессора — #else
1282     Объявляет — uint32_t tmp;
1284     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[original], %[storage]\n\t"\ "st" st_mo "xr %w[tmp], %x[value], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "r" (v)\ : "memory"\ );
1297 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1298 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1300 Возвращает original
```

<a id="sym-1620145"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1303 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 1303–1345

```
1306 Объявляет — storage_type original;
1307 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1308   Записывает в original значение expected
1310   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "cas" ld_mo st_mo " %x[original], %x[desired], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "+r" (original)\ : [desired] "r" (desired)\ : "memory"\ );
1319   Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
1320   Объявляет — bool success = original == expected;
1321   Ветка препроцессора — #else
1322     Объявляет — bool success;
1324     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "mov %w[success], #0\n\t"\ "ld" ld_mo "xr %x[original], %[storage]\n\t"\ "cmp %x[original], %x[expected]\n\t"\ "b.ne 1f\n\t"\ "st" st_mo "xr %w[success], %x[desired], %[storage]\n\t"\ "eor %w[success], %w[success], #1\n\t"\ "1:\n\t"\ : [success] "=&r" (success), [storage] "+Q" (storage), [original] "=&r" (original)\ : [desired] "r" (desired), [expected] "Ir" (expected)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1339     Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
1341 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1343 Записывает в expected значение original
1344 Возвращает success
```

<a id="sym-1620146"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1347 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 1347–1390

```
1350 Объявляет — storage_type original;
1351 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1352   Записывает в original значение expected
1354   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "cas" ld_mo st_mo " %x[original], %x[desired], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "+r" (original)\ : [desired] "r" (desired)\ : "memory"\ );
1363   Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
1364   Объявляет — bool success = original == expected;
1365   Ветка препроцессора — #else
1366     Объявляет — bool success;
1368     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[original], %[storage]\n\t"\ "cmp %x[original], %x[expected]\n\t"\ "b.ne 2f\n\t"\ "st" st_mo "xr %w[success], %x[desired], %[storage]\n\t"\ "cbnz %w[success], 1b\n\t"\ "2:\n\t"\ "cset %w[success], eq\n\t"\ : [success] "=&r" (success), [storage] "+Q" (storage), [original] "=&r" (original)\ : [desired] "r" (desired), [expected] "Ir" (expected)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1384     Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
1386 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1388 Записывает в expected значение original
1389 Возвращает success
```

<a id="sym-1620147"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1392 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1392–1426

```
1394 Объявляет — storage_type original;
1395 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1396   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldadd" ld_mo st_mo " %x[value], %x[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1404   Ветка препроцессора — #else
1405     Объявляет — storage_type result;
1406     Объявляет — uint32_t tmp;
1408     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[original], %[storage]\n\t"\ "add %x[result], %x[original], %x[value]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Ir" (v)\ : "memory"\ );
1422 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1423 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1425 Возвращает original
```

<a id="sym-1620148"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1428 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1428–1465

```
1430 Объявляет — storage_type original;
1431 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1432   Записывает в v значение -v
1434   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldadd" ld_mo st_mo " %x[value], %x[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1443   Ветка препроцессора — #else
1444     Объявляет — storage_type result;
1445     Объявляет — uint32_t tmp;
1447     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[original], %[storage]\n\t"\ "sub %x[result], %x[original], %x[value]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Ir" (v)\ : "memory"\ );
1461 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1462 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1464 Возвращает original
```

<a id="sym-1620149"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1467 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1467–1503

```
1469 Объявляет — storage_type original;
1470 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1471   Записывает в v значение ~v
1473   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldclr" ld_mo st_mo " %x[value], %x[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1481   Ветка препроцессора — #else
1482     Объявляет — storage_type result;
1483     Объявляет — uint32_t tmp;
1485     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[original], %[storage]\n\t"\ "and %x[result], %x[original], %x[value]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Lr" (v)\ : "memory"\ );
1499 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1500 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1502 Возвращает original
```

<a id="sym-1620150"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1505 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1505–1539

```
1507 Объявляет — storage_type original;
1508 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1509   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldset" ld_mo st_mo " %x[value], %x[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1517   Ветка препроцессора — #else
1518     Объявляет — storage_type result;
1519     Объявляет — uint32_t tmp;
1521     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[original], %[storage]\n\t"\ "orr %x[result], %x[original], %x[value]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Lr" (v)\ : "memory"\ );
1535 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1536 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1538 Возвращает original
```

<a id="sym-1620151"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1541 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1541–1575

```
1543 Объявляет — storage_type original;
1544 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_LSE)
1545   Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "ldeor" ld_mo st_mo " %x[value], %x[original], %[storage]\n\t"\ : [storage] "+Q" (storage), [original] "=r" (original)\ : [value] "r" (v)\ : "memory"\ );
1553   Ветка препроцессора — #else
1554     Объявляет — storage_type result;
1555     Объявляет — uint32_t tmp;
1557     Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[original], %[storage]\n\t"\ "eor %x[result], %x[original], %x[value]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : [value] "Lr" (v)\ : "memory"\ );
1571 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1572 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1574 Возвращает original
```

<a id="sym-1620152"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1577 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1577–1580

```
1579 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620153"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1582 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1582–1585

```
1584 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620154"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1621 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление exchange с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1621–1624

```
1623 Вызывает exchange(storage, v, order)
```

<a id="sym-1620155"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1626 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 1626–1658

```
1628 Объявляет — storage_union v;
1629 Объявляет — uint32_t tmp;
1630 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
1632   Операция — __asm__ __volatile__ ( "1:\n\t" "ldaxp %x[value_0], %x[value_1], %[storage]\n\t" "stxp %w[tmp], %x[value_0], %x[value_1], %[storage]\n\t" "cbnz %w[tmp], 1b\n\t" : [tmp] "=&r" (tmp), [value_0] "=&r" (v.as_uint64[0u]), [value_1] "=&r" (v.as_uint64[1u]) : [storage] "Q" (storage) : "memory" )
1643 Иначе
1645   Операция — __asm__ __volatile__ ( "1:\n\t" "ldxp %x[value_0], %x[value_1], %[storage]\n\t" "stxp %w[tmp], %x[value_0], %x[value_1], %[storage]\n\t" "cbnz %w[tmp], 1b\n\t" : [tmp] "=&r" (tmp), [value_0] "=&r" (v.as_uint64[0u]), [value_1] "=&r" (v.as_uint64[1u]) : [storage] "Q" (storage) : "memory" )
1657 Возвращает v.as_storage
```

<a id="sym-1620156"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1660 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1660–1682

```
1662 Объявляет — storage_union original;
1663 Объявляет — storage_union value = { v };
1664 Объявляет — uint32_t tmp;
1666 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[original_0], %x[original_1], %[storage]\n\t"\ "st" st_mo "xp %w[tmp], %x[value_0], %x[value_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [original_0] "=&r" (original.as_uint64[0u]), [original_1] "=&r" (original.as_uint64[1u])\ : [value_0] "r" (value.as_uint64[0u]), [value_1] "r" (value.as_uint64[1u])\ : "memory"\ );
1678 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1679 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1681 Возвращает original.as_storage
```

<a id="sym-1620157"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1684 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 1684–1713

```
1687 Объявляет — storage_union original;
1688 Объявляет — storage_union e = { expected };
1689 Объявляет — storage_union d = { desired };
1690 Объявляет — bool success;
1692 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "mov %w[success], #0\n\t"\ "ld" ld_mo "xp %x[original_0], %x[original_1], %[storage]\n\t"\ "cmp %x[original_0], %x[expected_0]\n\t"\ "ccmp %x[original_1], %x[expected_1], #0, eq\n\t"\ "b.ne 1f\n\t"\ "st" st_mo "xp %w[success], %x[desired_0], %x[desired_1], %[storage]\n\t"\ "eor %w[success], %w[success], #1\n\t"\ "1:\n\t"\ : [success] "=&r" (success), [storage] "+Q" (storage), [original_0] "=&r" (original.as_uint64[0u]), [original_1] "=&r" (original.as_uint64[1u])\ : [desired_0] "r" (d.as_uint64[0u]), [desired_1] "r" (d.as_uint64[1u]), [expected_0] "r" (e.as_uint64[0u]), [expected_1] "r" (e.as_uint64[1u])\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1708 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
1709 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1711 Записывает в expected значение original.as_storage
1712 Возвращает success
```

<a id="sym-1620158"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1715 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 1715–1745

```
1718 Объявляет — storage_union original;
1719 Объявляет — storage_union e = { expected };
1720 Объявляет — storage_union d = { desired };
1721 Объявляет — bool success;
1723 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[original_0], %x[original_1], %[storage]\n\t"\ "cmp %x[original_0], %x[expected_0]\n\t"\ "ccmp %x[original_1], %x[expected_1], #0, eq\n\t"\ "b.ne 2f\n\t"\ "st" st_mo "xp %w[success], %x[desired_0], %x[desired_1], %[storage]\n\t"\ "cbnz %w[success], 1b\n\t"\ "2:\n\t"\ "cset %w[success], eq\n\t"\ : [success] "=&r" (success), [storage] "+Q" (storage), [original_0] "=&r" (original.as_uint64[0u]), [original_1] "=&r" (original.as_uint64[1u])\ : [desired_0] "r" (d.as_uint64[0u]), [desired_1] "r" (d.as_uint64[1u]), [expected_0] "r" (e.as_uint64[0u]), [expected_1] "r" (e.as_uint64[1u])\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1740 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(success_order)
1741 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1743 Записывает в expected значение original.as_storage
1744 Возвращает success
```

<a id="sym-1620159"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1747 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1747–1774

```
1749 Объявляет — storage_union original;
1750 Объявляет — storage_union value = { v };
1751 Объявляет — storage_union result;
1752 Объявляет — uint32_t tmp;
1754 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[original_0], %x[original_1], %[storage]\n\t"\ "adds %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], %x[original_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], %x[value_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "]\n\t"\ "adc %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], %x[original_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], %x[value_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [original_0] "=&r" (original.as_uint64[0u]), [original_1] "=&r" (original.as_uint64[1u]),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : [value_0] "r" (value.as_uint64[0u]), [value_1] "r" (value.as_uint64[1u])\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1770 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1771 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1773 Возвращает original.as_storage
```

<a id="sym-1620160"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1776 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1776–1803

```
1778 Объявляет — storage_union original;
1779 Объявляет — storage_union value = { v };
1780 Объявляет — storage_union result;
1781 Объявляет — uint32_t tmp;
1783 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[original_0], %x[original_1], %[storage]\n\t"\ "subs %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], %x[original_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], %x[value_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "]\n\t"\ "sbc %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], %x[original_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], %x[value_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [original_0] "=&r" (original.as_uint64[0u]), [original_1] "=&r" (original.as_uint64[1u]),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : [value_0] "r" (value.as_uint64[0u]), [value_1] "r" (value.as_uint64[1u])\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1799 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1800 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1802 Возвращает original.as_storage
```

<a id="sym-1620161"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1805 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1805–1832

```
1807 Объявляет — storage_union original;
1808 Объявляет — storage_union value = { v };
1809 Объявляет — storage_union result;
1810 Объявляет — uint32_t tmp;
1812 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[original_0], %x[original_1], %[storage]\n\t"\ "and %x[result_0], %x[original_0], %x[value_0]\n\t"\ "and %x[result_1], %x[original_1], %x[value_1]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [original_0] "=&r" (original.as_uint64[0u]), [original_1] "=&r" (original.as_uint64[1u]),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : [value_0] "Lr" (value.as_uint64[0u]), [value_1] "Lr" (value.as_uint64[1u])\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1828 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1829 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1831 Возвращает original.as_storage
```

<a id="sym-1620162"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1834 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1834–1861

```
1836 Объявляет — storage_union original;
1837 Объявляет — storage_union value = { v };
1838 Объявляет — storage_union result;
1839 Объявляет — uint32_t tmp;
1841 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[original_0], %x[original_1], %[storage]\n\t"\ "orr %x[result_0], %x[original_0], %x[value_0]\n\t"\ "orr %x[result_1], %x[original_1], %x[value_1]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [original_0] "=&r" (original.as_uint64[0u]), [original_1] "=&r" (original.as_uint64[1u]),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : [value_0] "Lr" (value.as_uint64[0u]), [value_1] "Lr" (value.as_uint64[1u])\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1857 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1858 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1860 Возвращает original.as_storage
```

<a id="sym-1620163"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1863 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1863–1890

```
1865 Объявляет — storage_union original;
1866 Объявляет — storage_union value = { v };
1867 Объявляет — storage_union result;
1868 Объявляет — uint32_t tmp;
1870 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[original_0], %x[original_1], %[storage]\n\t"\ "eor %x[result_0], %x[original_0], %x[value_0]\n\t"\ "eor %x[result_1], %x[original_1], %x[value_1]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [original_0] "=&r" (original.as_uint64[0u]), [original_1] "=&r" (original.as_uint64[1u]),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : [value_0] "Lr" (value.as_uint64[0u]), [value_1] "Lr" (value.as_uint64[1u])\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1886 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1887 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1889 Возвращает original.as_storage
```

<a id="sym-1620164"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1892 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1892–1895

```
1894 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620165"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_aarch64.hpp, строка 1897 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1897–1900

```
1899 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620166"></a>

## boost::atomics::detail::core_arch_operations_gcc_alpha_base::fence_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 70 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_alpha_base::fence_before(memory_order order)
```

Границы Ctags · строки 70–74

```
72 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
73   Операция — __asm__ __volatile__ ("mb" ::: "memory")
```

<a id="sym-1620167"></a>

## boost::atomics::detail::core_arch_operations_gcc_alpha_base::fence_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 76 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_alpha_base::fence_after(memory_order order)
```

Границы Ctags · строки 76–80

```
78 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
79   Операция — __asm__ __volatile__ ("mb" ::: "memory")
```

<a id="sym-1620168"></a>

## boost::atomics::detail::core_arch_operations_gcc_alpha_base::fence_after_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 82 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_alpha_base::fence_after_store(memory_order order)
```

Границы Ctags · строки 82–86

```
84 Если (order == memory_order_seq_cst)
85   Операция — __asm__ __volatile__ ("mb" ::: "memory")
```

<a id="sym-1620169"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 101 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 101–106

```
103 Вызывает fence_before(order)
104 Записывает в storage значение v
105 Вызывает fence_after_store(order)
```

<a id="sym-1620170"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 108 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 108–113

```
110 Объявляет — storage_type v = storage;
111 Вызывает fence_after(order)
112 Возвращает v
```

<a id="sym-1620171"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 115 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 115–139

```
117 Объявляет — storage_type original, tmp;
118 Вызывает fence_before(order)
119 Операция — __asm__ __volatile__ ( "1:\n\t" "mov %3, %1\n\t" "ldl_l %0, %2\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (tmp) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
137 Вызывает fence_after(order)
138 Возвращает original
```

<a id="sym-1620172"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 141 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 141–169

```
144 Вызывает fence_before(success_order)
145 Объявляет — int success;
146 Объявляет — storage_type current;
147 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %2, %4\n\t" // current = *(&storage) "cmpeq %2, %0, %3\n\t" // success = current == expected "mov %2, %0\n\t" // expected = current "beq %3, 2f\n\t" // if (success == 0) goto end "stl_c %1, %4\n\t" // storage = desired; desired = store succeeded "mov %1, %3\n\t" // success = desired "2:\n\t" : "+r" (expected), // %0 "+r" (desired), // %1 "=&r" (current), // %2 "=&r" (success) // %3 : "m" (storage) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
164 Если (success)
165   Вызывает fence_after(success_order)
166 Иначе
167   Вызывает fence_after(failure_order)
168 Возвращает !!success
```

<a id="sym-1620173"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 171 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 171–207

```
174 Объявляет — int success;
175 Объявляет — storage_type current, tmp;
176 Вызывает fence_before(success_order)
177 Операция — __asm__ __volatile__ ( "1:\n\t" "mov %5, %1\n\t" // tmp = desired "ldl_l %2, %4\n\t" // current = *(&storage) "cmpeq %2, %0, %3\n\t" // success = current == expected "mov %2, %0\n\t" // expected = current "beq %3, 2f\n\t" // if (success == 0) goto end "stl_c %1, %4\n\t" // storage = tmp; tmp = store succeeded "beq %1, 3f\n\t" // if (tmp == 0) goto retry "mov %1, %3\n\t" // success = tmp "2:\n\t" ".subsection 2\n\t" "3: br 1b\n\t" ".previous\n\t" : "+r" (expected), // %0 "=&r" (tmp), // %1 "=&r" (current), // %2 "=&r" (success) // %3 : "m" (storage), // %4 "r" (desired) // %5 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
202 Если (success)
203   Вызывает fence_after(success_order)
204 Иначе
205   Вызывает fence_after(failure_order)
206 Возвращает !!success
```

<a id="sym-1620174"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 209 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 209–233

```
211 Объявляет — storage_type original, modified;
212 Вызывает fence_before(order)
213 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "addl %0, %3, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
231 Вызывает fence_after(order)
232 Возвращает original
```

<a id="sym-1620175"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 235 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 235–259

```
237 Объявляет — storage_type original, modified;
238 Вызывает fence_before(order)
239 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "subl %0, %3, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
257 Вызывает fence_after(order)
258 Возвращает original
```

<a id="sym-1620176"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 261 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 261–285

```
263 Объявляет — storage_type original, modified;
264 Вызывает fence_before(order)
265 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "and %0, %3, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
283 Вызывает fence_after(order)
284 Возвращает original
```

<a id="sym-1620177"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 287 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 287–311

```
289 Объявляет — storage_type original, modified;
290 Вызывает fence_before(order)
291 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "bis %0, %3, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
309 Вызывает fence_after(order)
310 Возвращает original
```

<a id="sym-1620178"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 313 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 313–337

```
315 Объявляет — storage_type original, modified;
316 Вызывает fence_before(order)
317 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "xor %0, %3, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
335 Вызывает fence_after(order)
336 Возвращает original
```

<a id="sym-1620179"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 339 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 339–342

```
341 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620180"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 344 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Передаёт управление store с аргументами storage, 0, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 344–347

```
346 Вызывает store(storage, 0, order)
```

<a id="sym-1620181"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 358 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 358–383

```
360 Объявляет — storage_type original, modified;
361 Вызывает base_type::fence_before(order)
362 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "addl %0, %3, %1\n\t" "zapnot %1, 1, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
381 Вызывает base_type::fence_after(order)
382 Возвращает original
```

<a id="sym-1620182"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 385 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 385–410

```
387 Объявляет — storage_type original, modified;
388 Вызывает base_type::fence_before(order)
389 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "subl %0, %3, %1\n\t" "zapnot %1, 1, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
408 Вызывает base_type::fence_after(order)
409 Возвращает original
```

<a id="sym-1620183"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 420 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 420–445

```
422 Объявляет — storage_type original, modified;
423 Вызывает base_type::fence_before(order)
424 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "addl %0, %3, %1\n\t" "sextb %1, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
443 Вызывает base_type::fence_after(order)
444 Возвращает original
```

<a id="sym-1620184"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 447 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 447–472

```
449 Объявляет — storage_type original, modified;
450 Вызывает base_type::fence_before(order)
451 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "subl %0, %3, %1\n\t" "sextb %1, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
470 Вызывает base_type::fence_after(order)
471 Возвращает original
```

<a id="sym-1620185"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 483 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 483–508

```
485 Объявляет — storage_type original, modified;
486 Вызывает base_type::fence_before(order)
487 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "addl %0, %3, %1\n\t" "zapnot %1, 3, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
506 Вызывает base_type::fence_after(order)
507 Возвращает original
```

<a id="sym-1620186"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 510 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 510–535

```
512 Объявляет — storage_type original, modified;
513 Вызывает base_type::fence_before(order)
514 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "subl %0, %3, %1\n\t" "zapnot %1, 3, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
533 Вызывает base_type::fence_after(order)
534 Возвращает original
```

<a id="sym-1620187"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 545 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 545–570

```
547 Объявляет — storage_type original, modified;
548 Вызывает base_type::fence_before(order)
549 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "addl %0, %3, %1\n\t" "sextw %1, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
568 Вызывает base_type::fence_after(order)
569 Возвращает original
```

<a id="sym-1620188"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 572 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 572–597

```
574 Объявляет — storage_type original, modified;
575 Вызывает base_type::fence_before(order)
576 Операция — __asm__ __volatile__ ( "1:\n\t" "ldl_l %0, %2\n\t" "subl %0, %3, %1\n\t" "sextw %1, %1\n\t" "stl_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
595 Вызывает base_type::fence_after(order)
596 Возвращает original
```

<a id="sym-1620189"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 612 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 612–617

```
614 Вызывает fence_before(order)
615 Записывает в storage значение v
616 Вызывает fence_after_store(order)
```

<a id="sym-1620190"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 619 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 619–624

```
621 Объявляет — storage_type v = storage;
622 Вызывает fence_after(order)
623 Возвращает v
```

<a id="sym-1620191"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 626 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 626–650

```
628 Объявляет — storage_type original, tmp;
629 Вызывает fence_before(order)
630 Операция — __asm__ __volatile__ ( "1:\n\t" "mov %3, %1\n\t" "ldq_l %0, %2\n\t" "stq_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (tmp) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
648 Вызывает fence_after(order)
649 Возвращает original
```

<a id="sym-1620192"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 652 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 652–680

```
655 Вызывает fence_before(success_order)
656 Объявляет — int success;
657 Объявляет — storage_type current;
658 Операция — __asm__ __volatile__ ( "1:\n\t" "ldq_l %2, %4\n\t" // current = *(&storage) "cmpeq %2, %0, %3\n\t" // success = current == expected "mov %2, %0\n\t" // expected = current "beq %3, 2f\n\t" // if (success == 0) goto end "stq_c %1, %4\n\t" // storage = desired; desired = store succeeded "mov %1, %3\n\t" // success = desired "2:\n\t" : "+r" (expected), // %0 "+r" (desired), // %1 "=&r" (current), // %2 "=&r" (success) // %3 : "m" (storage) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
675 Если (success)
676   Вызывает fence_after(success_order)
677 Иначе
678   Вызывает fence_after(failure_order)
679 Возвращает !!success
```

<a id="sym-1620193"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 682 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 682–718

```
685 Объявляет — int success;
686 Объявляет — storage_type current, tmp;
687 Вызывает fence_before(success_order)
688 Операция — __asm__ __volatile__ ( "1:\n\t" "mov %5, %1\n\t" // tmp = desired "ldq_l %2, %4\n\t" // current = *(&storage) "cmpeq %2, %0, %3\n\t" // success = current == expected "mov %2, %0\n\t" // expected = current "beq %3, 2f\n\t" // if (success == 0) goto end "stq_c %1, %4\n\t" // storage = tmp; tmp = store succeeded "beq %1, 3f\n\t" // if (tmp == 0) goto retry "mov %1, %3\n\t" // success = tmp "2:\n\t" ".subsection 2\n\t" "3: br 1b\n\t" ".previous\n\t" : "+r" (expected), // %0 "=&r" (tmp), // %1 "=&r" (current), // %2 "=&r" (success) // %3 : "m" (storage), // %4 "r" (desired) // %5 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
713 Если (success)
714   Вызывает fence_after(success_order)
715 Иначе
716   Вызывает fence_after(failure_order)
717 Возвращает !!success
```

<a id="sym-1620194"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 720 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 720–744

```
722 Объявляет — storage_type original, modified;
723 Вызывает fence_before(order)
724 Операция — __asm__ __volatile__ ( "1:\n\t" "ldq_l %0, %2\n\t" "addq %0, %3, %1\n\t" "stq_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
742 Вызывает fence_after(order)
743 Возвращает original
```

<a id="sym-1620195"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 746 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 746–770

```
748 Объявляет — storage_type original, modified;
749 Вызывает fence_before(order)
750 Операция — __asm__ __volatile__ ( "1:\n\t" "ldq_l %0, %2\n\t" "subq %0, %3, %1\n\t" "stq_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
768 Вызывает fence_after(order)
769 Возвращает original
```

<a id="sym-1620196"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 772 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 772–796

```
774 Объявляет — storage_type original, modified;
775 Вызывает fence_before(order)
776 Операция — __asm__ __volatile__ ( "1:\n\t" "ldq_l %0, %2\n\t" "and %0, %3, %1\n\t" "stq_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
794 Вызывает fence_after(order)
795 Возвращает original
```

<a id="sym-1620197"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 798 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 798–822

```
800 Объявляет — storage_type original, modified;
801 Вызывает fence_before(order)
802 Операция — __asm__ __volatile__ ( "1:\n\t" "ldq_l %0, %2\n\t" "bis %0, %3, %1\n\t" "stq_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
820 Вызывает fence_after(order)
821 Возвращает original
```

<a id="sym-1620198"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 824 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 824–848

```
826 Объявляет — storage_type original, modified;
827 Вызывает fence_before(order)
828 Операция — __asm__ __volatile__ ( "1:\n\t" "ldq_l %0, %2\n\t" "xor %0, %3, %1\n\t" "stq_c %1, %2\n\t" "beq %1, 2f\n\t" ".subsection 2\n\t" "2: br 1b\n\t" ".previous\n\t" : "=&r" (original), // %0 "=&r" (modified) // %1 : "m" (storage), // %2 "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC )
846 Вызывает fence_after(order)
847 Возвращает original
```

<a id="sym-1620199"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 850 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 850–853

```
852 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620200"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_alpha.hpp, строка 855 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 855–858

```
857 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620201"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 70 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 70–75

```
72 Вызывает fence_before(order)
73 Записывает в storage значение v
74 Вызывает fence_after_store(order)
```

<a id="sym-1620202"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 77 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 77–82

```
79 Объявляет — storage_type v = storage;
80 Вызывает fence_after(order)
81 Возвращает v
```

<a id="sym-1620203"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 84 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 84–104

```
86 Вызывает fence_before(order)
87 Объявляет — storage_type original;
88 Объявляет — uint32_t tmp;
89 Обновляет __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex %[original], %[storage]\n\t" // load the original value "strex %[tmp], %[value], %[storage]\n\t" // store the replacement, tmp = store failed "teq   %[tmp], #0\n\t" // check if store succeeded "bne   1b\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [tmp] операцией "= с &l" (tmp), [original] "=&r" (original), [storage] "+Q" (storage)
            : [value] "r" (v)
102 Вызывает fence_after(order)
103 Возвращает original
```

<a id="sym-1620204"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 106 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 106–140

```
109 Вызывает fence_before(success_order)
110 Объявляет — bool success = false;
111 Ветка препроцессора — #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED)
112   Объявляет — uint32_t tmp;
114 Объявляет — storage_type original;
115 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "cmp     %[original], %[expected]\n\t" // flags = original==expected "itt     eq\n\t" // [hint that the following 2 instructions are conditional on flags.equal] "strexeq %[success], %[desired], %[storage]\n\t" // if (flags.equal) *(&storage) = desired, success = store failed "eoreq   %[success], %[success], #1\n\t" // if (flags.equal) success ^= 1 (i.e. make it 1 if store succeeded) BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
124 Операция — "=&r" (original), [success] "+r" (success), #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED) [tmp] "=&l" (tmp), #endif [storage] "+Q" (storage) : [expected] "Ir" (expected), [desired] "r" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
134 Если (success)
135   Вызывает fence_after(success_order)
136 Иначе
137   Вызывает fence_after(failure_order)
138 Записывает в expected значение original
139 Возвращает success
```

<a id="sym-1620205"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 142 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 142–179

```
145 Вызывает fence_before(success_order)
146 Объявляет — bool success = false;
147 Ветка препроцессора — #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED)
148   Объявляет — uint32_t tmp;
150 Объявляет — storage_type original;
151 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "cmp     %[original], %[expected]\n\t" // flags = original==expected "bne     2f\n\t" // if (!flags.equal) goto end "strex   %[success], %[desired], %[storage]\n\t" // *(&storage) = desired, success = store failed "eors    %[success], %[success], #1\n\t" // success ^= 1 (i.e. make it 1 if store succeeded); flags.equal = success == 0 "beq     1b\n\t" // if (flags.equal) goto retry "2:\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
163 Операция — "=&r" (original), [success] "+r" (success), #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED) [tmp] "=&l" (tmp), #endif [storage] "+Q" (storage) : [expected] "Ir" (expected), [desired] "r" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
173 Если (success)
174   Вызывает fence_after(success_order)
175 Иначе
176   Вызывает fence_after(failure_order)
177 Записывает в expected значение original
178 Возвращает success
```

<a id="sym-1620206"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 181 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 181–205

```
183 Вызывает fence_before(order)
184 Объявляет — uint32_t tmp;
185 Объявляет — storage_type original, result;
186 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "add     %[result], %[original], %[value]\n\t" // result = original + value "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
196 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
203 Вызывает fence_after(order)
204 Возвращает original
```

<a id="sym-1620207"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 207 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 207–231

```
209 Вызывает fence_before(order)
210 Объявляет — uint32_t tmp;
211 Объявляет — storage_type original, result;
212 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "sub     %[result], %[original], %[value]\n\t" // result = original - value "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
222 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
229 Вызывает fence_after(order)
230 Возвращает original
```

<a id="sym-1620208"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 233 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 233–257

```
235 Вызывает fence_before(order)
236 Объявляет — uint32_t tmp;
237 Объявляет — storage_type original, result;
238 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "and     %[result], %[original], %[value]\n\t" // result = original & value "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
248 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
255 Вызывает fence_after(order)
256 Возвращает original
```

<a id="sym-1620209"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 259 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 259–283

```
261 Вызывает fence_before(order)
262 Объявляет — uint32_t tmp;
263 Объявляет — storage_type original, result;
264 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "orr     %[result], %[original], %[value]\n\t" // result = original | value "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
274 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
281 Вызывает fence_after(order)
282 Возвращает original
```

<a id="sym-1620210"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 285 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 285–309

```
287 Вызывает fence_before(order)
288 Объявляет — uint32_t tmp;
289 Объявляет — storage_type original, result;
290 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "eor     %[result], %[original], %[value]\n\t" // result = original ^ value "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
300 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
307 Вызывает fence_after(order)
308 Возвращает original
```

<a id="sym-1620211"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 311 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 311–314

```
313 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620212"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 316 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 316–319

```
318 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620213"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 336 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 336–341

```
338 Вызывает fence_before(order)
339 Записывает в storage значение v
340 Вызывает fence_after_store(order)
```

<a id="sym-1620214"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 343 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 343–348

```
345 Объявляет — storage_type v = storage;
346 Вызывает fence_after(order)
347 Возвращает v
```

<a id="sym-1620215"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 350 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 350–370

```
352 Вызывает fence_before(order)
353 Объявляет — extended_storage_type original;
354 Объявляет — uint32_t tmp;
355 Обновляет __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb %[original], %[storage]\n\t" // load the original value and zero-extend to 32 bits "strexb %[tmp], %[value], %[storage]\n\t" // store the replacement, tmp = store failed "teq    %[tmp], #0\n\t" // check if store succeeded "bne    1b\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [tmp] операцией "= с &l" (tmp), [original] "=&r" (original), [storage] "+Q" (storage)
            : [value] "r" (v)
368 Вызывает fence_after(order)
369 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620216"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 372 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 372–406

```
375 Вызывает fence_before(success_order)
376 Объявляет — bool success = false;
377 Ветка препроцессора — #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED)
378   Объявляет — uint32_t tmp;
380 Объявляет — extended_storage_type original;
381 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "cmp      %[original], %[expected]\n\t" // flags = original==expected "itt      eq\n\t" // [hint that the following 2 instructions are conditional on flags.equal] "strexbeq %[success], %[desired], %[storage]\n\t" // if (flags.equal) *(&storage) = desired, success = store failed "eoreq    %[success], %[success], #1\n\t" // if (flags.equal) success ^= 1 (i.e. make it 1 if store succeeded) BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
390 Операция — "=&r" (original), [success] "+r" (success), #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED) [tmp] "=&l" (tmp), #endif [storage] "+Q" (storage) : [expected] "Ir" (atomics::detail::zero_extend< extended_storage_type >(expected)), [desired] "r" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
400 Если (success)
401   Вызывает fence_after(success_order)
402 Иначе
403   Вызывает fence_after(failure_order)
404 Записывает в expected значение static_cast< storage_type >(original)
405 Возвращает success
```

<a id="sym-1620217"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 408 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 408–445

```
411 Вызывает fence_before(success_order)
412 Объявляет — bool success = false;
413 Ветка препроцессора — #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED)
414   Объявляет — uint32_t tmp;
416 Объявляет — extended_storage_type original;
417 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "cmp      %[original], %[expected]\n\t" // flags = original==expected "bne      2f\n\t" // if (!flags.equal) goto end "strexb   %[success], %[desired], %[storage]\n\t" // *(&storage) = desired, success = store failed "eors     %[success], %[success], #1\n\t" // success ^= 1 (i.e. make it 1 if store succeeded); flags.equal = success == 0 "beq      1b\n\t" // if (flags.equal) goto retry "2:\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
429 Операция — "=&r" (original), [success] "+r" (success), #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED) [tmp] "=&l" (tmp), #endif [storage] "+Q" (storage) : [expected] "Ir" (atomics::detail::zero_extend< extended_storage_type >(expected)), [desired] "r" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
439 Если (success)
440   Вызывает fence_after(success_order)
441 Иначе
442   Вызывает fence_after(failure_order)
443 Записывает в expected значение static_cast< storage_type >(original)
444 Возвращает success
```

<a id="sym-1620218"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 447 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 447–471

```
449 Вызывает fence_before(order)
450 Объявляет — uint32_t tmp;
451 Объявляет — extended_storage_type original, result;
452 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "add      %[result], %[original], %[value]\n\t" // result = original + value "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
462 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
469 Вызывает fence_after(order)
470 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620219"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 473 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 473–497

```
475 Вызывает fence_before(order)
476 Объявляет — uint32_t tmp;
477 Объявляет — extended_storage_type original, result;
478 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "sub      %[result], %[original], %[value]\n\t" // result = original - value "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
488 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
495 Вызывает fence_after(order)
496 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620220"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 499 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 499–523

```
501 Вызывает fence_before(order)
502 Объявляет — uint32_t tmp;
503 Объявляет — extended_storage_type original, result;
504 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "and      %[result], %[original], %[value]\n\t" // result = original & value "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
514 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
521 Вызывает fence_after(order)
522 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620221"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 525 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 525–549

```
527 Вызывает fence_before(order)
528 Объявляет — uint32_t tmp;
529 Объявляет — extended_storage_type original, result;
530 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "orr      %[result], %[original], %[value]\n\t" // result = original | value "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
540 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
547 Вызывает fence_after(order)
548 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620222"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 551 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 551–575

```
553 Вызывает fence_before(order)
554 Объявляет — uint32_t tmp;
555 Объявляет — extended_storage_type original, result;
556 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "eor      %[result], %[original], %[value]\n\t" // result = original ^ value "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
566 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
573 Вызывает fence_after(order)
574 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620223"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 577 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 577–580

```
579 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620224"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 582 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 582–585

```
584 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620225"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 597 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 597–622

```
599 Вызывает base_type::fence_before(order)
600 Объявляет — uint32_t tmp;
601 Объявляет — storage_type original, result;
602 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "add     %[result], %[original], %[value]\n\t" // result = original + value "uxtb    %[result], %[result]\n\t" // zero extend result from 8 to 32 bits "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
613 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
620 Вызывает base_type::fence_after(order)
621 Возвращает original
```

<a id="sym-1620226"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 624 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 624–649

```
626 Вызывает base_type::fence_before(order)
627 Объявляет — uint32_t tmp;
628 Объявляет — storage_type original, result;
629 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "sub     %[result], %[original], %[value]\n\t" // result = original - value "uxtb    %[result], %[result]\n\t" // zero extend result from 8 to 32 bits "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
640 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
647 Вызывает base_type::fence_after(order)
648 Возвращает original
```

<a id="sym-1620227"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 659 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 659–684

```
661 Вызывает base_type::fence_before(order)
662 Объявляет — uint32_t tmp;
663 Объявляет — storage_type original, result;
664 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "add     %[result], %[original], %[value]\n\t" // result = original + value "sxtb    %[result], %[result]\n\t" // sign extend result from 8 to 32 bits "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
675 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
682 Вызывает base_type::fence_after(order)
683 Возвращает original
```

<a id="sym-1620228"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 686 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 686–711

```
688 Вызывает base_type::fence_before(order)
689 Объявляет — uint32_t tmp;
690 Объявляет — storage_type original, result;
691 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "sub     %[result], %[original], %[value]\n\t" // result = original - value "sxtb    %[result], %[result]\n\t" // sign extend result from 8 to 32 bits "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
702 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
709 Вызывает base_type::fence_after(order)
710 Возвращает original
```

<a id="sym-1620229"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 730 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 730–735

```
732 Вызывает fence_before(order)
733 Записывает в storage значение v
734 Вызывает fence_after_store(order)
```

<a id="sym-1620230"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 737 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 737–742

```
739 Объявляет — storage_type v = storage;
740 Вызывает fence_after(order)
741 Возвращает v
```

<a id="sym-1620231"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 744 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 744–764

```
746 Вызывает fence_before(order)
747 Объявляет — extended_storage_type original;
748 Объявляет — uint32_t tmp;
749 Обновляет __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh %[original], %[storage]\n\t" // load the original value and zero-extend to 32 bits "strexh %[tmp], %[value], %[storage]\n\t" // store the replacement, tmp = store failed "teq    %[tmp], #0\n\t" // check if store succeeded "bne    1b\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [tmp] операцией "= с &l" (tmp), [original] "=&r" (original), [storage] "+Q" (storage)
            : [value] "r" (v)
762 Вызывает fence_after(order)
763 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620232"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 766 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 766–800

```
769 Вызывает fence_before(success_order)
770 Объявляет — bool success = false;
771 Ветка препроцессора — #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED)
772   Объявляет — uint32_t tmp;
774 Объявляет — extended_storage_type original;
775 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "cmp      %[original], %[expected]\n\t" // flags = original==expected "itt      eq\n\t" // [hint that the following 2 instructions are conditional on flags.equal] "strexheq %[success], %[desired], %[storage]\n\t" // if (flags.equal) *(&storage) = desired, success = store failed "eoreq    %[success], %[success], #1\n\t" // if (flags.equal) success ^= 1 (i.e. make it 1 if store succeeded) BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
784 Операция — "=&r" (original), [success] "+r" (success), #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED) [tmp] "=&l" (tmp), #endif [storage] "+Q" (storage) : [expected] "Ir" (atomics::detail::zero_extend< extended_storage_type >(expected)), [desired] "r" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
794 Если (success)
795   Вызывает fence_after(success_order)
796 Иначе
797   Вызывает fence_after(failure_order)
798 Записывает в expected значение static_cast< storage_type >(original)
799 Возвращает success
```

<a id="sym-1620233"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 802 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 802–839

```
805 Вызывает fence_before(success_order)
806 Объявляет — bool success = false;
807 Ветка препроцессора — #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED)
808   Объявляет — uint32_t tmp;
810 Объявляет — extended_storage_type original;
811 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "cmp      %[original], %[expected]\n\t" // flags = original==expected "bne      2f\n\t" // if (!flags.equal) goto end "strexh   %[success], %[desired], %[storage]\n\t" // *(&storage) = desired, success = store failed "eors     %[success], %[success], #1\n\t" // success ^= 1 (i.e. make it 1 if store succeeded); flags.equal = success == 0 "beq      1b\n\t" // if (flags.equal) goto retry "2:\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
823 Операция — "=&r" (original), [success] "+r" (success), #if !defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED) [tmp] "=&l" (tmp), #endif [storage] "+Q" (storage) : [expected] "Ir" (atomics::detail::zero_extend< extended_storage_type >(expected)), [desired] "r" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
833 Если (success)
834   Вызывает fence_after(success_order)
835 Иначе
836   Вызывает fence_after(failure_order)
837 Записывает в expected значение static_cast< storage_type >(original)
838 Возвращает success
```

<a id="sym-1620234"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 841 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 841–865

```
843 Вызывает fence_before(order)
844 Объявляет — uint32_t tmp;
845 Объявляет — extended_storage_type original, result;
846 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "add      %[result], %[original], %[value]\n\t" // result = original + value "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
856 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
863 Вызывает fence_after(order)
864 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620235"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 867 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 867–891

```
869 Вызывает fence_before(order)
870 Объявляет — uint32_t tmp;
871 Объявляет — extended_storage_type original, result;
872 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "sub      %[result], %[original], %[value]\n\t" // result = original - value "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
882 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
889 Вызывает fence_after(order)
890 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620236"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 893 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 893–917

```
895 Вызывает fence_before(order)
896 Объявляет — uint32_t tmp;
897 Объявляет — extended_storage_type original, result;
898 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "and      %[result], %[original], %[value]\n\t" // result = original & value "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
908 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
915 Вызывает fence_after(order)
916 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620237"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 919 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 919–943

```
921 Вызывает fence_before(order)
922 Объявляет — uint32_t tmp;
923 Объявляет — extended_storage_type original, result;
924 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "orr      %[result], %[original], %[value]\n\t" // result = original | value "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
934 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
941 Вызывает fence_after(order)
942 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620238"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 945 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 945–969

```
947 Вызывает fence_before(order)
948 Объявляет — uint32_t tmp;
949 Объявляет — extended_storage_type original, result;
950 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "eor      %[result], %[original], %[value]\n\t" // result = original ^ value "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
960 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
967 Вызывает fence_after(order)
968 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620239"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 971 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 971–974

```
973 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620240"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 976 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 976–979

```
978 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620241"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 991 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 991–1016

```
993 Вызывает base_type::fence_before(order)
994 Объявляет — uint32_t tmp;
995 Объявляет — storage_type original, result;
996 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "add     %[result], %[original], %[value]\n\t" // result = original + value "uxth    %[result], %[result]\n\t" // zero extend result from 16 to 32 bits "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
1007 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1014 Вызывает base_type::fence_after(order)
1015 Возвращает original
```

<a id="sym-1620242"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1018 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1018–1043

```
1020 Вызывает base_type::fence_before(order)
1021 Объявляет — uint32_t tmp;
1022 Объявляет — storage_type original, result;
1023 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "sub     %[result], %[original], %[value]\n\t" // result = original - value "uxth    %[result], %[result]\n\t" // zero extend result from 16 to 32 bits "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
1034 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1041 Вызывает base_type::fence_after(order)
1042 Возвращает original
```

<a id="sym-1620243"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1053 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1053–1078

```
1055 Вызывает base_type::fence_before(order)
1056 Объявляет — uint32_t tmp;
1057 Объявляет — storage_type original, result;
1058 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "add     %[result], %[original], %[value]\n\t" // result = original + value "sxth    %[result], %[result]\n\t" // sign extend result from 16 to 32 bits "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
1069 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1076 Вызывает base_type::fence_after(order)
1077 Возвращает original
```

<a id="sym-1620244"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1080 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1080–1105

```
1082 Вызывает base_type::fence_before(order)
1083 Объявляет — uint32_t tmp;
1084 Объявляет — storage_type original, result;
1085 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "sub     %[result], %[original], %[value]\n\t" // result = original - value "sxth    %[result], %[result]\n\t" // sign extend result from 16 to 32 bits "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
1096 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1103 Вызывает base_type::fence_after(order)
1104 Возвращает original
```

<a id="sym-1620245"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1134 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление exchange с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1134–1137

```
1136 Вызывает exchange(storage, v, order)
```

<a id="sym-1620246"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1139 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST с фрагментами · строки 1139–1165

```
1143 Объявляет — storage_type original;
1144 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_UNUSED)
1145   Операция — __asm__ __volatile__ ( "ldrexd %0, %H0, %1\n\t" : "=&r" (original) // %0 : "Q" (storage) // %1 )
1151   Ветка препроцессора — #else
1152     Объявляет — uint32_t tmp;
1153     Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "ldrexd %1, %H1, %2\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) :
1158     Операция — BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original) // %1 : "Q" (storage)
1163 Вызывает fence_after(order)
1164 Возвращает original
```

<a id="sym-1620247"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1167 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1167–1189

```
1169 Вызывает fence_before(order)
1170 Объявляет — storage_type original;
1171 Объявляет — uint32_t tmp;
1172 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd %1, %H1, %2\n\t" // load the original value "strexd %0, %3, %H3, %2\n\t" // store the replacement, tmp = store failed "teq    %0, #0\n\t" // check if store succeeded "bne    1b\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "+Q" (storage) // %2 : "r" (v) // %3 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1187 Вызывает fence_after(order)
1188 Возвращает original
```

<a id="sym-1620248"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1191 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 1191–1224

```
1194 Вызывает fence_before(success_order)
1195 Объявляет — storage_type original;
1196 Объявляет — bool success = false;
1197 Объявляет — uint32_t tmp;
1198 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "ldrexd   %1, %H1, %3\n\t" // original = *(&storage) "cmp      %1, %4\n\t" // flags = original.lo==expected.lo "it       eq\n\t" // [hint that the following 1 instruction is conditional on flags.equal] "cmpeq    %H1, %H4\n\t" // if (flags.equal) flags = original.hi==expected.hi "bne      1f\n\t" "strexd   %2, %5, %H5, %3\n\t" // *(&storage) = desired, success = store failed "eor      %2, %2, #1\n\t" // success ^= 1 (i.e. make it 1 if store succeeded) "1:\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "+r" (success), // %2 "+Q" (storage) // %3 : "r" (expected), // %4 "r" (desired)
1218 Если (success)
1219   Вызывает fence_after(success_order)
1220 Иначе
1221   Вызывает fence_after(failure_order)
1222 Записывает в expected значение original
1223 Возвращает success
```

<a id="sym-1620249"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1226 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 1226–1261

```
1229 Вызывает fence_before(success_order)
1230 Объявляет — storage_type original;
1231 Объявляет — bool success = false;
1232 Объявляет — uint32_t tmp;
1233 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd   %1, %H1, %3\n\t" // original = *(&storage) "cmp      %1, %4\n\t" // flags = original.lo==expected.lo "it       eq\n\t" // [hint that the following 1 instruction is conditional on flags.equal] "cmpeq    %H1, %H4\n\t" // if (flags.equal) flags = original.hi==expected.hi "bne      2f\n\t" "strexd   %2, %5, %H5, %3\n\t" // *(&storage) = desired, success = store failed "eors     %2, %2, #1\n\t" // success ^= 1 (i.e. make it 1 if store succeeded), flags.equal = success == 0 "beq      1b\n\t" // if (flags.equal) goto retry "2:\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "+r" (success), // %2 "+Q" (storage) // %3 : "r" (expected), // %4 "r" (desired)
1255 Если (success)
1256   Вызывает fence_after(success_order)
1257 Иначе
1258   Вызывает fence_after(failure_order)
1259 Записывает в expected значение original
1260 Возвращает success
```

<a id="sym-1620250"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1263 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1263–1288

```
1265 Вызывает fence_before(order)
1266 Объявляет — storage_type original, result;
1267 Объявляет — uint32_t tmp;
1268 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "adds   " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(1) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(4) "\n\t" // result = original + value "adc
1274 Операция — " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(1) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(4) "\n\t"
            "strexd %0, %2, %H2, %3\n\t"             // *(&storage) = result, tmp = store failed
            "teq %0, #0\n\t"                      // flags = tmp==0
            "bne 1b\n\t"                          // if (!flags.equal) goto retry
            BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0)
            : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0
              "=&r" (original),  // %1
              "=&r" (result),    // %2
              "+Q" (storage)     // %3
            : "r" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1286 Вызывает fence_after(order)
1287 Возвращает original
```

<a id="sym-1620251"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1290 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1290–1315

```
1292 Вызывает fence_before(order)
1293 Объявляет — storage_type original, result;
1294 Объявляет — uint32_t tmp;
1295 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "subs   " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(1) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(4) "\n\t" // result = original - value "sbc
1301 Операция — " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(1) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(4) "\n\t"
            "strexd %0, %2, %H2, %3\n\t"             // *(&storage) = result, tmp = store failed
            "teq %0, #0\n\t"                      // flags = tmp==0
            "bne 1b\n\t"                          // if (!flags.equal) goto retry
            BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0)
            : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0
              "=&r" (original),  // %1
              "=&r" (result),    // %2
              "+Q" (storage)     // %3
            : "r" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1313 Вызывает fence_after(order)
1314 Возвращает original
```

<a id="sym-1620252"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1317 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1317–1342

```
1319 Вызывает fence_before(order)
1320 Объявляет — storage_type original, result;
1321 Объявляет — uint32_t tmp;
1322 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "and     %2, %1, %4\n\t" // result = original & value "and     %H2, %H1, %H4\n\t" "strexd  %0, %2, %H2, %3\n\t" // *(&storage) = result, tmp = store failed "teq     %0, #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "=&r" (result), // %2 "+Q" (storage) // %3 : "r" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1340 Вызывает fence_after(order)
1341 Возвращает original
```

<a id="sym-1620253"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1344 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1344–1369

```
1346 Вызывает fence_before(order)
1347 Объявляет — storage_type original, result;
1348 Объявляет — uint32_t tmp;
1349 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "orr     %2, %1, %4\n\t" // result = original | value "orr     %H2, %H1, %H4\n\t" "strexd  %0, %2, %H2, %3\n\t" // *(&storage) = result, tmp = store failed "teq     %0, #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "=&r" (result), // %2 "+Q" (storage) // %3 : "r" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1367 Вызывает fence_after(order)
1368 Возвращает original
```

<a id="sym-1620254"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1371 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1371–1396

```
1373 Вызывает fence_before(order)
1374 Объявляет — storage_type original, result;
1375 Объявляет — uint32_t tmp;
1376 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "eor     %2, %1, %4\n\t" // result = original ^ value "eor     %H2, %H1, %H4\n\t" "strexd  %0, %2, %H2, %3\n\t" // *(&storage) = result, tmp = store failed "teq     %0, #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "=&r" (result), // %2 "+Q" (storage) // %3 : "r" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1394 Вызывает fence_after(order)
1395 Возвращает original
```

<a id="sym-1620255"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1398 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1398–1401

```
1400 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620256"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_arm.hpp, строка 1403 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1403–1406

```
1405 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620257"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 95 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 95–104

```
97 Вызывает fence_before(order)
98 Операция — __asm__ __volatile__ ( "stw %1, %0\n\t" : "+m" (storage) : "r" (v) )
```

<a id="sym-1620258"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 106 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST с фрагментами · строки 106–135

```
108 Объявляет — storage_type v;
109 Если (order == memory_order_seq_cst)
110   Операция — __asm__ __volatile__ ("sync" ::: "memory")
111 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
113   Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ ( "lwz %0, %1\n\t" "cmpw %0, %0\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+4") BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") "isync\n\t" : "=&r" (v) : "m" (storage) :
122   Операция — "cr0", "memory"
125 Иначе
127   Операция — __asm__ __volatile__ ( "lwz %0, %1\n\t" : "=&r" (v) : "m" (storage) )
134 Возвращает v
```

<a id="sym-1620259"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 137 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 137–153

```
139 Объявляет — storage_type original;
140 Вызывает fence_before(order)
141 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
144 Обновляет "lwarx %0,%y1\n\t" "stwcx. %2,%y1\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-8") операцией : "= с &b" (original), "+Z" (storage)
            : "b
148 Операция — " (v)
            : "cr0
151 Вызывает fence_after(order)
152 Возвращает original
```

<a id="sym-1620260"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 155 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 155–179

```
158 Объявляет — int success;
159 Вызывает fence_before(success_order)
160 Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ ( "li %1, 0\n\t" "lwarx %0,%y2\n\t" "cmpw %0, %3\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+16")
166 Операция — "stwcx. %4,%y2\n\t"
167 Вызывает BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+8")
168 Операция — "li %1, 1\n\t"
169 Операция — BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") : "=&b" (expected), "=&b" (success), "+Z" (storage) : "b" (expected), "b" (desired) : "cr0
174 Если (success)
175   Вызывает fence_after(success_order)
176 Иначе
177   Вызывает fence_after(failure_order)
178 Возвращает !!success
```

<a id="sym-1620261"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 181 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 181–206

```
184 Объявляет — int success;
185 Вызывает fence_before(success_order)
186 Операция — __asm__ __volatile__ ( "li %1, 0\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("0")
190 Вызывает "lwarx %0,%y2\n\t" "cmpw %0, %3\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+16")
193 Операция — "stwcx. %4,%y2\n\t"
194 Вызывает BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "0b", "-16")
195 Операция — "li %1, 1\n\t"
196 Операция — BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") : "=&b" (expected), "=&b" (success), "+Z" (storage) : "b" (expected), "b" (desired) : "cr0
201 Если (success)
202   Вызывает fence_after(success_order)
203 Иначе
204   Вызывает fence_after(failure_order)
205 Возвращает !!success
```

<a id="sym-1620262"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 208 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 208–225

```
210 Объявляет — storage_type original, result;
211 Вызывает fence_before(order)
212 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
215 Обновляет "lwarx %0,%y2\n\t" "add %1,%0,%3\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
223 Вызывает fence_after(order)
224 Возвращает original
```

<a id="sym-1620263"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 227 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 227–244

```
229 Объявляет — storage_type original, result;
230 Вызывает fence_before(order)
231 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
234 Обновляет "lwarx %0,%y2\n\t" "sub %1,%0,%3\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
242 Вызывает fence_after(order)
243 Возвращает original
```

<a id="sym-1620264"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 246 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 246–263

```
248 Объявляет — storage_type original, result;
249 Вызывает fence_before(order)
250 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
253 Обновляет "lwarx %0,%y2\n\t" "and %1,%0,%3\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
261 Вызывает fence_after(order)
262 Возвращает original
```

<a id="sym-1620265"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 265 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 265–282

```
267 Объявляет — storage_type original, result;
268 Вызывает fence_before(order)
269 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
272 Обновляет "lwarx %0,%y2\n\t" "or %1,%0,%3\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
280 Вызывает fence_after(order)
281 Возвращает original
```

<a id="sym-1620266"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 284 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 284–301

```
286 Объявляет — storage_type original, result;
287 Вызывает fence_before(order)
288 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
291 Обновляет "lwarx %0,%y2\n\t" "xor %1,%0,%3\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
299 Вызывает fence_after(order)
300 Возвращает original
```

<a id="sym-1620267"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 303 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 303–306

```
305 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620268"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 308 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 308–311

```
310 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620269"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 327 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 327–336

```
329 Вызывает fence_before(order)
330 Операция — __asm__ __volatile__ ( "stb %1, %0\n\t" : "+m" (storage) : "r" (v) )
```

<a id="sym-1620270"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 338 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST с фрагментами · строки 338–367

```
340 Объявляет — storage_type v;
341 Если (order == memory_order_seq_cst)
342   Операция — __asm__ __volatile__ ("sync" ::: "memory")
343 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
345   Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ ( "lbz %0, %1\n\t" "cmpw %0, %0\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+4") BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") "isync\n\t" : "=&r" (v) : "m" (storage) :
354   Операция — "cr0", "memory"
357 Иначе
359   Операция — __asm__ __volatile__ ( "lbz %0, %1\n\t" : "=&r" (v) : "m" (storage) )
366 Возвращает v
```

<a id="sym-1620271"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 369 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 369–385

```
371 Объявляет — storage_type original;
372 Вызывает fence_before(order)
373 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
376 Обновляет "lbarx %0,%y1\n\t" "stbcx. %2,%y1\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-8") операцией : "= с &b" (original), "+Z" (storage)
            : "b
380 Операция — " (v)
            : "cr0
383 Вызывает fence_after(order)
384 Возвращает original
```

<a id="sym-1620272"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 387 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 387–411

```
390 Объявляет — int success;
391 Вызывает fence_before(success_order)
392 Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ ( "li %1, 0\n\t" "lbarx %0,%y2\n\t" "cmpw %0, %3\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+16")
398 Операция — "stbcx. %4,%y2\n\t"
399 Вызывает BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+8")
400 Операция — "li %1, 1\n\t"
401 Операция — BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") : "=&b" (expected), "=&b" (success), "+Z" (storage) : "b" (expected), "b" (desired) : "cr0
406 Если (success)
407   Вызывает fence_after(success_order)
408 Иначе
409   Вызывает fence_after(failure_order)
410 Возвращает !!success
```

<a id="sym-1620273"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 413 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 413–438

```
416 Объявляет — int success;
417 Вызывает fence_before(success_order)
418 Операция — __asm__ __volatile__ ( "li %1, 0\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("0")
422 Вызывает "lbarx %0,%y2\n\t" "cmpw %0, %3\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+16")
425 Операция — "stbcx. %4,%y2\n\t"
426 Вызывает BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "0b", "-16")
427 Операция — "li %1, 1\n\t"
428 Операция — BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") : "=&b" (expected), "=&b" (success), "+Z" (storage) : "b" (expected), "b" (desired) : "cr0
433 Если (success)
434   Вызывает fence_after(success_order)
435 Иначе
436   Вызывает fence_after(failure_order)
437 Возвращает !!success
```

<a id="sym-1620274"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 440 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 440–457

```
442 Объявляет — storage_type original, result;
443 Вызывает fence_before(order)
444 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
447 Обновляет "lbarx %0,%y2\n\t" "add %1,%0,%3\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
455 Вызывает fence_after(order)
456 Возвращает original
```

<a id="sym-1620275"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 459 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 459–476

```
461 Объявляет — storage_type original, result;
462 Вызывает fence_before(order)
463 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
466 Обновляет "lbarx %0,%y2\n\t" "sub %1,%0,%3\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
474 Вызывает fence_after(order)
475 Возвращает original
```

<a id="sym-1620276"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 478 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 478–495

```
480 Объявляет — storage_type original, result;
481 Вызывает fence_before(order)
482 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
485 Обновляет "lbarx %0,%y2\n\t" "and %1,%0,%3\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
493 Вызывает fence_after(order)
494 Возвращает original
```

<a id="sym-1620277"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 497 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 497–514

```
499 Объявляет — storage_type original, result;
500 Вызывает fence_before(order)
501 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
504 Обновляет "lbarx %0,%y2\n\t" "or %1,%0,%3\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
512 Вызывает fence_after(order)
513 Возвращает original
```

<a id="sym-1620278"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 516 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 516–533

```
518 Объявляет — storage_type original, result;
519 Вызывает fence_before(order)
520 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
523 Обновляет "lbarx %0,%y2\n\t" "xor %1,%0,%3\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
531 Вызывает fence_after(order)
532 Возвращает original
```

<a id="sym-1620279"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 535 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 535–538

```
537 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620280"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 540 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 540–543

```
542 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620281"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 555 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 555–573

```
557 Объявляет — storage_type original, result;
558 Вызывает base_type::fence_before(order)
559 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
562 Обновляет "lwarx %0,%y2\n\t" "add %1,%0,%3\n\t" "rlwinm %1, %1, 0, 0xff\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-16") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
571 Вызывает base_type::fence_after(order)
572 Возвращает original
```

<a id="sym-1620282"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 575 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 575–593

```
577 Объявляет — storage_type original, result;
578 Вызывает base_type::fence_before(order)
579 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
582 Обновляет "lwarx %0,%y2\n\t" "sub %1,%0,%3\n\t" "rlwinm %1, %1, 0, 0xff\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-16") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
591 Вызывает base_type::fence_after(order)
592 Возвращает original
```

<a id="sym-1620283"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 603 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 603–621

```
605 Объявляет — storage_type original, result;
606 Вызывает base_type::fence_before(order)
607 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
610 Обновляет "lwarx %0,%y2\n\t" "add %1,%0,%3\n\t" "extsb %1, %1\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-16") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
619 Вызывает base_type::fence_after(order)
620 Возвращает original
```

<a id="sym-1620284"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 623 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 623–641

```
625 Объявляет — storage_type original, result;
626 Вызывает base_type::fence_before(order)
627 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
630 Обновляет "lwarx %0,%y2\n\t" "sub %1,%0,%3\n\t" "extsb %1, %1\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-16") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
639 Вызывает base_type::fence_after(order)
640 Возвращает original
```

<a id="sym-1620285"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 659 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 659–668

```
661 Вызывает fence_before(order)
662 Операция — __asm__ __volatile__ ( "sth %1, %0\n\t" : "+m" (storage) : "r" (v) )
```

<a id="sym-1620286"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 670 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST с фрагментами · строки 670–699

```
672 Объявляет — storage_type v;
673 Если (order == memory_order_seq_cst)
674   Операция — __asm__ __volatile__ ("sync" ::: "memory")
675 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
677   Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ ( "lhz %0, %1\n\t" "cmpw %0, %0\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+4") BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") "isync\n\t" : "=&r" (v) : "m" (storage) :
686   Операция — "cr0", "memory"
689 Иначе
691   Операция — __asm__ __volatile__ ( "lhz %0, %1\n\t" : "=&r" (v) : "m" (storage) )
698 Возвращает v
```

<a id="sym-1620287"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 701 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 701–717

```
703 Объявляет — storage_type original;
704 Вызывает fence_before(order)
705 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
708 Обновляет "lharx %0,%y1\n\t" "sthcx. %2,%y1\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-8") операцией : "= с &b" (original), "+Z" (storage)
            : "b
712 Операция — " (v)
            : "cr0
715 Вызывает fence_after(order)
716 Возвращает original
```

<a id="sym-1620288"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 719 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 719–743

```
722 Объявляет — int success;
723 Вызывает fence_before(success_order)
724 Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ ( "li %1, 0\n\t" "lharx %0,%y2\n\t" "cmpw %0, %3\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+16")
730 Операция — "sthcx. %4,%y2\n\t"
731 Вызывает BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+8")
732 Операция — "li %1, 1\n\t"
733 Операция — BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") : "=&b" (expected), "=&b" (success), "+Z" (storage) : "b" (expected), "b" (desired) : "cr0
738 Если (success)
739   Вызывает fence_after(success_order)
740 Иначе
741   Вызывает fence_after(failure_order)
742 Возвращает !!success
```

<a id="sym-1620289"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 745 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 745–770

```
748 Объявляет — int success;
749 Вызывает fence_before(success_order)
750 Операция — __asm__ __volatile__ ( "li %1, 0\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("0")
754 Вызывает "lharx %0,%y2\n\t" "cmpw %0, %3\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+16")
757 Операция — "sthcx. %4,%y2\n\t"
758 Вызывает BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "0b", "-16")
759 Операция — "li %1, 1\n\t"
760 Операция — BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") : "=&b" (expected), "=&b" (success), "+Z" (storage) : "b" (expected), "b" (desired) : "cr0
765 Если (success)
766   Вызывает fence_after(success_order)
767 Иначе
768   Вызывает fence_after(failure_order)
769 Возвращает !!success
```

<a id="sym-1620290"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 772 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 772–789

```
774 Объявляет — storage_type original, result;
775 Вызывает fence_before(order)
776 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
779 Обновляет "lharx %0,%y2\n\t" "add %1,%0,%3\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
787 Вызывает fence_after(order)
788 Возвращает original
```

<a id="sym-1620291"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 791 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 791–808

```
793 Объявляет — storage_type original, result;
794 Вызывает fence_before(order)
795 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
798 Обновляет "lharx %0,%y2\n\t" "sub %1,%0,%3\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
806 Вызывает fence_after(order)
807 Возвращает original
```

<a id="sym-1620292"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 810 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 810–827

```
812 Объявляет — storage_type original, result;
813 Вызывает fence_before(order)
814 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
817 Обновляет "lharx %0,%y2\n\t" "and %1,%0,%3\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
825 Вызывает fence_after(order)
826 Возвращает original
```

<a id="sym-1620293"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 829 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 829–846

```
831 Объявляет — storage_type original, result;
832 Вызывает fence_before(order)
833 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
836 Обновляет "lharx %0,%y2\n\t" "or %1,%0,%3\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
844 Вызывает fence_after(order)
845 Возвращает original
```

<a id="sym-1620294"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 848 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 848–865

```
850 Объявляет — storage_type original, result;
851 Вызывает fence_before(order)
852 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
855 Обновляет "lharx %0,%y2\n\t" "xor %1,%0,%3\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
863 Вызывает fence_after(order)
864 Возвращает original
```

<a id="sym-1620295"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 867 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 867–870

```
869 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620296"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 872 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 872–875

```
874 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620297"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 887 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 887–905

```
889 Объявляет — storage_type original, result;
890 Вызывает base_type::fence_before(order)
891 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
894 Обновляет "lwarx %0,%y2\n\t" "add %1,%0,%3\n\t" "rlwinm %1, %1, 0, 0xffff\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-16") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
903 Вызывает base_type::fence_after(order)
904 Возвращает original
```

<a id="sym-1620298"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 907 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 907–925

```
909 Объявляет — storage_type original, result;
910 Вызывает base_type::fence_before(order)
911 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
914 Обновляет "lwarx %0,%y2\n\t" "sub %1,%0,%3\n\t" "rlwinm %1, %1, 0, 0xffff\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-16") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
923 Вызывает base_type::fence_after(order)
924 Возвращает original
```

<a id="sym-1620299"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 935 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 935–953

```
937 Объявляет — storage_type original, result;
938 Вызывает base_type::fence_before(order)
939 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
942 Обновляет "lwarx %0,%y2\n\t" "add %1,%0,%3\n\t" "extsh %1, %1\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-16") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
951 Вызывает base_type::fence_after(order)
952 Возвращает original
```

<a id="sym-1620300"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 955 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 955–973

```
957 Объявляет — storage_type original, result;
958 Вызывает base_type::fence_before(order)
959 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
962 Обновляет "lwarx %0,%y2\n\t" "sub %1,%0,%3\n\t" "extsh %1, %1\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-16") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
971 Вызывает base_type::fence_after(order)
972 Возвращает original
```

<a id="sym-1620301"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 991 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 991–1000

```
993 Вызывает fence_before(order)
994 Операция — __asm__ __volatile__ ( "std %1, %0\n\t" : "+m" (storage) : "r" (v) )
```

<a id="sym-1620302"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1002 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST с фрагментами · строки 1002–1031

```
1004 Объявляет — storage_type v;
1005 Если (order == memory_order_seq_cst)
1006   Операция — __asm__ __volatile__ ("sync" ::: "memory")
1007 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
1009   Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ ( "ld %0, %1\n\t" "cmpd %0, %0\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+4") BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") "isync\n\t" : "=&b" (v) : "m" (storage) :
1018   Операция — "cr0", "memory"
1021 Иначе
1023   Операция — __asm__ __volatile__ ( "ld %0, %1\n\t" : "=&b" (v) : "m" (storage) )
1030 Возвращает v
```

<a id="sym-1620303"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1033 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1033–1049

```
1035 Объявляет — storage_type original;
1036 Вызывает fence_before(order)
1037 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
1040 Обновляет "ldarx %0,%y1\n\t" "stdcx. %2,%y1\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-8") операцией : "= с &b" (original), "+Z" (storage)
            : "b
1044 Операция — " (v)
            : "cr0
1047 Вызывает fence_after(order)
1048 Возвращает original
```

<a id="sym-1620304"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1051 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 1051–1075

```
1054 Объявляет — int success;
1055 Вызывает fence_before(success_order)
1056 Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ ( "li %1, 0\n\t" "ldarx %0,%y2\n\t" "cmpd %0, %3\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+16")
1062 Операция — "stdcx. %4,%y2\n\t"
1063 Вызывает BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+8")
1064 Операция — "li %1, 1\n\t"
1065 Операция — BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") : "=&b" (expected), "=&b" (success), "+Z" (storage) : "b" (expected), "b" (desired) : "cr0
1070 Если (success)
1071   Вызывает fence_after(success_order)
1072 Иначе
1073   Вызывает fence_after(failure_order)
1074 Возвращает !!success
```

<a id="sym-1620305"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1077 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags с фрагментами · строки 1077–1102

```
1080 Объявляет — int success;
1081 Вызывает fence_before(success_order)
1082 Операция — __asm__ __volatile__ ( "li %1, 0\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("0")
1086 Вызывает "ldarx %0,%y2\n\t" "cmpd %0, %3\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1f", "+16")
1089 Операция — "stdcx. %4,%y2\n\t"
1090 Вызывает BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "0b", "-16")
1091 Операция — "li %1, 1\n\t"
1092 Операция — BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1") : "=&b" (expected), "=&b" (success), "+Z" (storage) : "b" (expected), "b" (desired) : "cr0
1097 Если (success)
1098   Вызывает fence_after(success_order)
1099 Иначе
1100   Вызывает fence_after(failure_order)
1101 Возвращает !!success
```

<a id="sym-1620306"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1104 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1104–1121

```
1106 Объявляет — storage_type original, result;
1107 Вызывает fence_before(order)
1108 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
1111 Обновляет "ldarx %0,%y2\n\t" "add %1,%0,%3\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1119 Вызывает fence_after(order)
1120 Возвращает original
```

<a id="sym-1620307"></a>

## boost::atomics::detail::core_arch_operations::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1123 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1123–1140

```
1125 Объявляет — storage_type original, result;
1126 Вызывает fence_before(order)
1127 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
1130 Обновляет "ldarx %0,%y2\n\t" "sub %1,%0,%3\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1138 Вызывает fence_after(order)
1139 Возвращает original
```

<a id="sym-1620308"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1142 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1142–1159

```
1144 Объявляет — storage_type original, result;
1145 Вызывает fence_before(order)
1146 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
1149 Обновляет "ldarx %0,%y2\n\t" "and %1,%0,%3\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1157 Вызывает fence_after(order)
1158 Возвращает original
```

<a id="sym-1620309"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1161 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1161–1178

```
1163 Объявляет — storage_type original, result;
1164 Вызывает fence_before(order)
1165 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
1168 Обновляет "ldarx %0,%y2\n\t" "or %1,%0,%3\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1176 Вызывает fence_after(order)
1177 Возвращает original
```

<a id="sym-1620310"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1180 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1180–1197

```
1182 Объявляет — storage_type original, result;
1183 Вызывает fence_before(order)
1184 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
1187 Обновляет "ldarx %0,%y2\n\t" "xor %1,%0,%3\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1195 Вызывает fence_after(order)
1196 Возвращает original
```

<a id="sym-1620311"></a>

## boost::atomics::detail::core_arch_operations::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1199 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1199–1202

```
1201 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620312"></a>

## boost::atomics::detail::core_arch_operations::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_ppc.hpp, строка 1204 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1204–1207

```
1206 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620313"></a>

## boost::atomics::detail::gcc_sparc_cas_base::fence_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 42 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::gcc_sparc_cas_base::fence_before(memory_order order)
```

Границы Ctags · строки 42–48

```
44 Если (order == memory_order_seq_cst)
45   Операция — __asm__ __volatile__ ("membar #Sync" ::: "memory")
46 Иначе
46   Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
47     Операция — __asm__ __volatile__ ("membar #StoreStore | #LoadStore" ::: "memory")
```

<a id="sym-1620314"></a>

## boost::atomics::detail::gcc_sparc_cas_base::fence_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 50 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::gcc_sparc_cas_base::fence_after(memory_order order)
```

Границы Ctags · строки 50–56

```
52 Если (order == memory_order_seq_cst)
53   Операция — __asm__ __volatile__ ("membar #Sync" ::: "memory")
54 Иначе
54   Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
55     Операция — __asm__ __volatile__ ("membar #StoreStore | #LoadStore" ::: "memory")
```

<a id="sym-1620315"></a>

## boost::atomics::detail::gcc_sparc_cas_base::fence_after_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 58 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::gcc_sparc_cas_base::fence_after_store(memory_order order)
```

Границы Ctags · строки 58–62

```
60 Если (order == memory_order_seq_cst)
61   Операция — __asm__ __volatile__ ("membar #Sync" ::: "memory")
```

<a id="sym-1620316"></a>

## boost::atomics::detail::gcc_sparc_cas32::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 76 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::gcc_sparc_cas32::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 76–81

```
78 Вызывает fence_before(order)
79 Записывает в storage значение v
80 Вызывает fence_after_store(order)
```

<a id="sym-1620317"></a>

## boost::atomics::detail::gcc_sparc_cas32::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 83 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::gcc_sparc_cas32::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 83–88

```
85 Объявляет — storage_type v = storage;
86 Вызывает fence_after(order)
87 Возвращает v
```

<a id="sym-1620318"></a>

## boost::atomics::detail::gcc_sparc_cas32::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 90 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::gcc_sparc_cas32::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 90–109

```
93 Вызывает fence_before(success_order)
94 Объявляет — storage_type previous = expected;
95 Операция — __asm__ __volatile__ ( "cas [%1], %2, %0" : "+r" (desired) : "r" (&storage), "r" (previous) : "memory" )
102 Объявляет — const bool success = (desired == previous);
103 Если (success)
104   Вызывает fence_after(success_order)
105 Иначе
106   Вызывает fence_after(failure_order)
107 Записывает в expected значение desired
108 Возвращает success
```

<a id="sym-1620319"></a>

## boost::atomics::detail::gcc_sparc_cas32::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 111 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::gcc_sparc_cas32::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–115

```
114 Возвращает compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620320"></a>

## boost::atomics::detail::gcc_sparc_cas32::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 117 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::gcc_sparc_cas32::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 117–129

```
119 Вызывает fence_before(order)
120 Операция — __asm__ __volatile__ ( "swap [%1], %0" : "+r" (v) : "r" (&storage) : "memory" )
127 Вызывает fence_after(order)
128 Возвращает v
```

<a id="sym-1620321"></a>

## boost::atomics::detail::gcc_sparc_cas64::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 161 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::gcc_sparc_cas64::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 161–166

```
163 Вызывает fence_before(order)
164 Записывает в storage значение v
165 Вызывает fence_after_store(order)
```

<a id="sym-1620322"></a>

## boost::atomics::detail::gcc_sparc_cas64::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 168 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::gcc_sparc_cas64::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 168–173

```
170 Объявляет — storage_type v = storage;
171 Вызывает fence_after(order)
172 Возвращает v
```

<a id="sym-1620323"></a>

## boost::atomics::detail::gcc_sparc_cas64::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 175 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::gcc_sparc_cas64::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 175–194

```
178 Вызывает fence_before(success_order)
179 Объявляет — storage_type previous = expected;
180 Операция — __asm__ __volatile__ ( "casx [%1], %2, %0" : "+r" (desired) : "r" (&storage), "r" (previous) : "memory" )
187 Объявляет — const bool success = (desired == previous);
188 Если (success)
189   Вызывает fence_after(success_order)
190 Иначе
191   Вызывает fence_after(failure_order)
192 Записывает в expected значение desired
193 Возвращает success
```

<a id="sym-1620324"></a>

## boost::atomics::detail::gcc_sparc_cas64::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_sparc.hpp, строка 196 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::gcc_sparc_cas64::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 196–200

```
199 Возвращает compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620325"></a>

## boost::atomics::detail::core_arch_operations_gcc_x86_base::fence_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 46 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_x86_base::fence_before(memory_order order)
```

Границы Ctags · строки 46–50

```
48 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
49   Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1620326"></a>

## boost::atomics::detail::core_arch_operations_gcc_x86_base::fence_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 52 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_x86_base::fence_after(memory_order order)
```

Границы Ctags · строки 52–56

```
54 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
55   Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1620327"></a>

## boost::atomics::detail::core_arch_operations_gcc_x86::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 70 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_x86::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 70–82

```
72 Если (order != memory_order_seq_cst)
74   Вызывает fence_before(order)
75   Записывает в storage значение v
76   Вызывает fence_after(order)
78 Иначе
80   Вызывает Derived::exchange(storage, v, order)
```

<a id="sym-1620328"></a>

## boost::atomics::detail::core_arch_operations_gcc_x86::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 84 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations_gcc_x86::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 84–89

```
86 Объявляет — storage_type v = storage;
87 Вызывает fence_after(order)
88 Возвращает v
```

<a id="sym-1620329"></a>

## boost::atomics::detail::core_arch_operations_gcc_x86::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 91 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations_gcc_x86::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

Возвращает результат Derived::fetch_add с аргументами storage, -v, order. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает Derived::fetch_add(storage, -v, order)
```

<a id="sym-1620330"></a>

## boost::atomics::detail::core_arch_operations_gcc_x86::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 96 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations_gcc_x86::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат Derived::compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–100

```
99 Возвращает Derived::compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620331"></a>

## boost::atomics::detail::core_arch_operations_gcc_x86::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 102 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations_gcc_x86::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 102–105

```
104 Возвращает !!Derived::exchange(storage, (storage_type)1, order)
```

<a id="sym-1620332"></a>

## boost::atomics::detail::core_arch_operations_gcc_x86::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 107 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_x86::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 107–110

```
109 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620333"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 121 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 121–131

```
123 Операция — __asm__ __volatile__ ( "lock; xaddb %0, %1" : "+q" (v), "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
130 Возвращает v
```

<a id="sym-1620334"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 133 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 133–143

```
135 Операция — __asm__ __volatile__ ( "xchgb %0, %1" : "+q" (v), "+m" (storage) : : "memory" )
142 Возвращает v
```

<a id="sym-1620335"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 145 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 145–170

```
148 Объявляет — storage_type previous = expected;
149 Объявляет — bool success;
150 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
151   Операция — __asm__ __volatile__ ( "lock; cmpxchgb %3, %1" : "+a" (previous), "+m" (storage), "=@ccz" (success) : "q" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
158   Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
159     Операция — __asm__ __volatile__ ( "lock; cmpxchgb %3, %1\n\t" "sete %2" : "+a" (previous), "+m" (storage), "=q" (success) : "q" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
168 Записывает в expected значение previous
169 Возвращает success
```

<a id="sym-1620336"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 186 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 186–191

```
188 Объявляет — storage_type res = storage;
189 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("andb", v, res)
190 Возвращает res
```

<a id="sym-1620337"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 193 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 193–198

```
195 Объявляет — storage_type res = storage;
196 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("orb", v, res)
197 Возвращает res
```

<a id="sym-1620338"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 200 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 200–205

```
202 Объявляет — storage_type res = storage;
203 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("xorb", v, res)
204 Возвращает res
```

<a id="sym-1620339"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 218 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 218–228

```
220 Операция — __asm__ __volatile__ ( "lock; xaddw %0, %1" : "+q" (v), "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
227 Возвращает v
```

<a id="sym-1620340"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 230 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 230–240

```
232 Операция — __asm__ __volatile__ ( "xchgw %0, %1" : "+q" (v), "+m" (storage) : : "memory" )
239 Возвращает v
```

<a id="sym-1620341"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 242 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 242–267

```
245 Объявляет — storage_type previous = expected;
246 Объявляет — bool success;
247 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
248   Операция — __asm__ __volatile__ ( "lock; cmpxchgw %3, %1" : "+a" (previous), "+m" (storage), "=@ccz" (success) : "q" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
255   Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
256     Операция — __asm__ __volatile__ ( "lock; cmpxchgw %3, %1\n\t" "sete %2" : "+a" (previous), "+m" (storage), "=q" (success) : "q" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
265 Записывает в expected значение previous
266 Возвращает success
```

<a id="sym-1620342"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 283 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 283–288

```
285 Объявляет — storage_type res = storage;
286 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("andw", v, res)
287 Возвращает res
```

<a id="sym-1620343"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 290 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 290–295

```
292 Объявляет — storage_type res = storage;
293 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("orw", v, res)
294 Возвращает res
```

<a id="sym-1620344"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 297 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 297–302

```
299 Объявляет — storage_type res = storage;
300 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("xorw", v, res)
301 Возвращает res
```

<a id="sym-1620345"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 314 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 314–324

```
316 Операция — __asm__ __volatile__ ( "lock; xaddl %0, %1" : "+r" (v), "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
323 Возвращает v
```

<a id="sym-1620346"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 326 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 326–336

```
328 Операция — __asm__ __volatile__ ( "xchgl %0, %1" : "+r" (v), "+m" (storage) : : "memory" )
335 Возвращает v
```

<a id="sym-1620347"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 338 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 338–363

```
341 Объявляет — storage_type previous = expected;
342 Объявляет — bool success;
343 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
344   Операция — __asm__ __volatile__ ( "lock; cmpxchgl %3, %1" : "+a" (previous), "+m" (storage), "=@ccz" (success) : "r" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
351   Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
352     Операция — __asm__ __volatile__ ( "lock; cmpxchgl %3, %1\n\t" "sete %2" : "+a" (previous), "+m" (storage), "=q" (success) : "r" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
361 Записывает в expected значение previous
362 Возвращает success
```

<a id="sym-1620348"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 379 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 379–384

```
381 Объявляет — storage_type res = storage;
382 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("andl", v, res)
383 Возвращает res
```

<a id="sym-1620349"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 386 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 386–391

```
388 Объявляет — storage_type res = storage;
389 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("orl", v, res)
390 Возвращает res
```

<a id="sym-1620350"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 393 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 393–398

```
395 Объявляет — storage_type res = storage;
396 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("xorl", v, res)
397 Возвращает res
```

<a id="sym-1620351"></a>

## boost::atomics::detail::gcc_dcas_x86::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 431 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::gcc_dcas_x86::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 431–498

```
433 Если (BOOST_LIKELY(order != memory_order_seq_cst && (((uintptr_t)&storage) & 7u) == 0u))
435   Ветка препроцессора — #if defined(__SSE__)
436     Ветка препроцессора — #if defined(__SSE2__)
437       Объявляет — xmm_t value = { static_cast< uint32_t >(v), static_cast< uint32_t >(v >> 32u), 0u, 0u };
438       Ветка препроцессора — #else
439         Объявляет — xmm_t value;
440         Вызывает BOOST_ATOMIC_DETAIL_MEMSET(&value, 0, sizeof(value))
441         Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&value, &v, sizeof(v))
443     Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ (
445     Ветка препроцессора — #if defined(__AVX__)
446       Операция — "vmovq %[value], %[storage]\n\t"
447       Ветка препроцессора — #elif defined(__SSE2__)
448         Обновляет "movq %[value], %[storage]\n\t" #else "movlps %[value], %[storage]\n\t" #endif : [storage] операцией "= с m" (storage) : [value]
453         Фрагмент с неоднозначным синтаксисом — "x" (value) : "
454         Операция — memory
456         Ветка препроцессора — #else // defined(__SSE__)
457           Операция — __asm__ __volatile__ ( "fildll %[value]\n\t" "fistpll %[storage]\n\t" : [storage] "=m" (storage) : [value] "m" (v) : "memory" )
467 Иначе
469   Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_X86_ASM_PRESERVE_EBX)
470     Операция — __asm__ __volatile__ ( "xchgl %%ebx, %%esi\n\t" "movl %%eax, %%ebx\n\t" "movl (%[dest]), %%eax\n\t" "movl 4(%[dest]), %%edx\n\t" ".align 16\n\t" "1: lock; cmpxchg8b (%[dest])\n\t" "jne 1b\n\t" "xchgl %%ebx, %%esi\n\t" : : "a" ((uint32_t)v), "c" ((uint32_t)(v >> 32u)), [dest] "D" (&storage) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "edx", "memory" )
484     Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_X86_ASM_PRESERVE_EBX)
485       Операция — __asm__ __volatile__ ( "movl %[dest_lo], %%eax\n\t" "movl %[dest_hi], %%edx\n\t" ".align 16\n\t" "1: lock; cmpxchg8b %[dest_lo]\n\t" "jne 1b\n\t" : [dest_lo] "=m" (storage), [dest_hi] "=m" (reinterpret_cast< volatile aliasing_uint32_t* >(&storage)[1]) : [value_lo] "b" ((uint32_t)v), "c" ((uint32_t)(v >> 32u)) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "eax", "edx", "memory" )
```

<a id="sym-1620352"></a>

## boost::atomics::detail::gcc_dcas_x86::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 500 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::gcc_dcas_x86::load(storage_type const volatile & storage,memory_order)
```

AST с фрагментами · строки 500–579

```
502 Объявляет — storage_type value;
504 Если (BOOST_LIKELY((((uintptr_t)&storage) & 7u) == 0u))
506   Ветка препроцессора — #if defined(__SSE__)
507     Объявляет — xmm_t v;
508     Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ (
510     Ветка препроцессора — #if defined(__AVX__)
511       Операция — "vmovq %[storage], %[value]\n\t"
512       Ветка препроцессора — #elif defined(__SSE2__)
513         Обновляет "movq %[storage], %[value]\n\t" #else "xorps %[value], %[value]\n\t" "movlps %[storage], %[value]\n\t" #endif : [value] операцией "= с x" (v) : [storage]
519         Фрагмент с неоднозначным синтаксисом — "m" (storage) : "
520         Операция — memory
522         Ветка препроцессора — #if defined(__SSE2__) && (!defined(BOOST_GCC) || BOOST_GCC >= 40800)
524           Записывает в value значение static_cast< storage_type >(v[0]) | (static_cast< storage_type >(v[1]) << 32u)
525           Ветка препроцессора — #else
526             Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&value, &v, sizeof(value))
528         Ветка препроцессора — #else // defined(__SSE__)
529           Операция — __asm__ __volatile__ ( "fildll %[storage]\n\t" "fistpll %[value]\n\t" : [value] "=m" (value) : [storage] "m" (storage) : "memory" )
539 Иначе
544   Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
546     Объявляет — uint32_t value_bits[2];
550     Операция — __asm__ __volatile__ ( "movl %%ebx, %%eax\n\t" "movl %%ecx, %%edx\n\t" "lock; cmpxchg8b %[storage]\n\t" : "=&a" (value_bits[0]), "=&d" (value_bits[1]) : [storage] "m" (storage) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
559     Записывает в value значение static_cast< storage_type >(value_bits[0]) | (static_cast< storage_type >(value_bits[1]) << 32u)
561     Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
565       Операция — __asm__ __volatile__ ( "movl %%ebx, %%eax\n\t" "movl %%ecx, %%edx\n\t" "lock; cmpxchg8b %[storage]\n\t" : "=&A" (value) : [storage] "m" (storage) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
578 Возвращает value
```

<a id="sym-1620353"></a>

## boost::atomics::detail::gcc_dcas_x86::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 581 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::gcc_dcas_x86::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 581–646

```
584 Ветка препроцессора — #if defined(__clang__)
587   Объявляет — storage_type old_expected = expected;
588   Записывает в expected значение __sync_val_compare_and_swap(&storage, old_expected, desired)
589   Возвращает expected == old_expected
591   Ветка препроцессора — #elif defined(BOOST_ATOMIC_DETAIL_X86_ASM_PRESERVE_EBX)
593     Объявляет — bool success;
595     Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
596       Операция — __asm__ __volatile__ ( "xchgl %%ebx, %%esi\n\t" "lock; cmpxchg8b (%[dest])\n\t" "xchgl %%ebx, %%esi\n\t" : "+A" (expected), [success] "=@ccz" (success) : "S" ((uint32_t)desired), "c" ((uint32_t)(desired >> 32u)), [dest] "D" (&storage) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
605       Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
606         Операция — __asm__ __volatile__ ( "xchgl %%ebx, %%esi\n\t" "lock; cmpxchg8b (%[dest])\n\t" "xchgl %%ebx, %%esi\n\t" "sete %[success]\n\t" : "+A" (expected), [success] "=qm" (success) : "S" ((uint32_t)desired), "c" ((uint32_t)(desired >> 32u)), [dest] "D" (&storage) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
618     Возвращает success
620     Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_X86_ASM_PRESERVE_EBX)
622       Объявляет — bool success;
624       Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
625         Операция — __asm__ __volatile__ ( "lock; cmpxchg8b %[dest]\n\t" : "+A" (expected), [dest] "+m" (storage), [success] "=@ccz" (success) : "b" ((uint32_t)desired), "c" ((uint32_t)(desired >> 32u)) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
632         Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
633           Операция — __asm__ __volatile__ ( "lock; cmpxchg8b %[dest]\n\t" "sete %[success]\n\t" : "+A" (expected), [dest] "+m" (storage), [success] "=qm" (success) : "b" ((uint32_t)desired), "c" ((uint32_t)(desired >> 32u)) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
643       Возвращает success
```

<a id="sym-1620354"></a>

## boost::atomics::detail::gcc_dcas_x86::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 648 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::gcc_dcas_x86::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 648–652

```
651 Возвращает compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620355"></a>

## boost::atomics::detail::gcc_dcas_x86::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 654 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::gcc_dcas_x86::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 654–755

```
656 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_X86_ASM_PRESERVE_EBX)
657   Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
659     Объявляет — uint32_t old_bits[2];
660     Операция — __asm__ __volatile__ ( "xchgl %%ebx, %%esi\n\t" "movl (%[dest]), %%eax\n\t" "movl 4(%[dest]), %%edx\n\t" ".align 16\n\t" "1: lock; cmpxchg8b (%[dest])\n\t" "jne 1b\n\t" "xchgl %%ebx, %%esi\n\t" : "=a" (old_bits[0]), "=d" (old_bits[1]) : "S" ((uint32_t)v), "c" ((uint32_t)(v >> 32u)), [dest] "D" (&storage) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
674     Объявляет — storage_type old_value;
675     Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&old_value, old_bits, sizeof(old_value))
676     Возвращает old_value
678     Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
680       Объявляет — storage_type old_value;
681       Операция — __asm__ __volatile__ ( "xchgl %%ebx, %%esi\n\t" "movl (%[dest]), %%eax\n\t" "movl 4(%[dest]), %%edx\n\t" ".align 16\n\t" "1: lock; cmpxchg8b (%[dest])\n\t" "jne 1b\n\t" "xchgl %%ebx, %%esi\n\t" : "=A" (old_value) : "S" ((uint32_t)v), "c" ((uint32_t)(v >> 32u)), [dest] "D" (&storage) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
694       Возвращает old_value
697   Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_X86_ASM_PRESERVE_EBX)
698     Ветка препроцессора — #if defined(__MINGW32__) && ((__GNUC__+0) * 100 + (__GNUC_MINOR__+0)) < 407
701       Объявляет — uint32_t old_bits[2];
702       Операция — __asm__ __volatile__ ( "movl (%[dest]), %%eax\n\t" "movl 4(%[dest]), %%edx\n\t" ".align 16\n\t" "1: lock; cmpxchg8b (%[dest])\n\t" "jne 1b\n\t" : "=&a" (old_bits[0]), "=&d" (old_bits[1]) : "b" ((uint32_t)v), "c" ((uint32_t)(v >> 32u)), [dest] "DS" (&storage) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
714       Объявляет — storage_type old_value;
715       Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&old_value, old_bits, sizeof(old_value))
716       Возвращает old_value
718       Ветка препроцессора — #elif defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
720         Объявляет — uint32_t old_bits[2];
721         Операция — __asm__ __volatile__ ( "movl %[dest_lo], %%eax\n\t" "movl %[dest_hi], %%edx\n\t" ".align 16\n\t" "1: lock; cmpxchg8b %[dest_lo]\n\t" "jne 1b\n\t" : "=&a" (old_bits[0]), "=&d" (old_bits[1]), [dest_lo] "+m" (storage), [dest_hi] "+m" (reinterpret_cast< volatile aliasing_uint32_t* >(&storage)[1]) : "b" ((uint32_t)v), "c" ((uint32_t)(v >> 32u)) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
733         Объявляет — storage_type old_value;
734         Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&old_value, old_bits, sizeof(old_value))
735         Возвращает old_value
737         Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
739           Объявляет — storage_type old_value;
740           Операция — __asm__ __volatile__ ( "movl %[dest_lo], %%eax\n\t" "movl %[dest_hi], %%edx\n\t" ".align 16\n\t" "1: lock; cmpxchg8b %[dest_lo]\n\t" "jne 1b\n\t" : "=&A" (old_value), [dest_lo] "+m" (storage), [dest_hi] "+m" (reinterpret_cast< volatile aliasing_uint32_t* >(&storage)[1]) : "b" ((uint32_t)v), "c" ((uint32_t)(v >> 32u)) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
751           Возвращает old_value
```

<a id="sym-1620356"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 773 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 773–783

```
775 Операция — __asm__ __volatile__ ( "lock; xaddq %0, %1" : "+r" (v), "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
782 Возвращает v
```

<a id="sym-1620357"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 785 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 785–795

```
787 Операция — __asm__ __volatile__ ( "xchgq %0, %1" : "+r" (v), "+m" (storage) : : "memory" )
794 Возвращает v
```

<a id="sym-1620358"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 797 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 797–822

```
800 Объявляет — storage_type previous = expected;
801 Объявляет — bool success;
802 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
803   Операция — __asm__ __volatile__ ( "lock; cmpxchgq %3, %1" : "+a" (previous), "+m" (storage), "=@ccz" (success) : "r" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
810   Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
811     Операция — __asm__ __volatile__ ( "lock; cmpxchgq %3, %1\n\t" "sete %2" : "+a" (previous), "+m" (storage), "=q" (success) : "r" (desired) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
820 Записывает в expected значение previous
821 Возвращает success
```

<a id="sym-1620359"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 838 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 838–843

```
840 Объявляет — storage_type res = storage;
841 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("andq", v, res)
842 Возвращает res
```

<a id="sym-1620360"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 845 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 845–850

```
847 Объявляет — storage_type res = storage;
848 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("orq", v, res)
849 Возвращает res
```

<a id="sym-1620361"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 852 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 852–857

```
854 Объявляет — storage_type res = storage;
855 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("xorq", v, res)
856 Возвращает res
```

<a id="sym-1620362"></a>

## boost::atomics::detail::gcc_dcas_x86_64::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 882 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::gcc_dcas_x86_64::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 882–918

```
884 Ветка препроцессора — #if defined(__AVX__)
885   Если (BOOST_LIKELY(order != memory_order_seq_cst && (((uintptr_t)&storage) & 15u) == 0u))
889     Ветка препроцессора — #if defined(BOOST_HAS_INT128)
890       Объявляет — xmm_t value = { static_cast< uint64_t >(v), static_cast< uint64_t >(v >> 64u) };
891       Ветка препроцессора — #else
892         Объявляет — xmm_t value;
893         Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&value, &v, sizeof(v))
895     Операция — __asm__ __volatile__ ( "vmovdqa %[value], %[storage]\n\t" : [storage] "=m" (storage) : [value] "x" (value) : "memory" )
903     Завершает вызов без значения
907 Операция — __asm__ __volatile__ ( "movq %[dest_lo], %%rax\n\t" "movq %[dest_hi], %%rdx\n\t" ".align 16\n\t" "1: lock; cmpxchg16b %[dest_lo]\n\t" "jne 1b\n\t" : [dest_lo] "=m" (storage), [dest_hi] "=m" (reinterpret_cast< volatile aliasing_uint64_t* >(&storage)[1]) : "b" (reinterpret_cast< const aliasing_uint64_t* >(&v)[0]), "c" (reinterpret_cast< const aliasing_uint64_t* >(&v)[1]) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "rax", "rdx", "memory" )
```

<a id="sym-1620363"></a>

## boost::atomics::detail::gcc_dcas_x86_64::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 920 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::gcc_dcas_x86_64::load(storage_type const volatile & storage,memory_order)
```

AST · строки 920–993

```
922 Ветка препроцессора — #if defined(__AVX__)
923   Если (BOOST_LIKELY((((uintptr_t)&storage) & 15u) == 0u))
927     Объявляет — xmm_t v;
928     Операция — __asm__ __volatile__ ( "vmovdqa %[storage], %[value]\n\t" : [value] "=x" (v) : [storage] "m" (storage) : "memory" )
936     Ветка препроцессора — #if defined(BOOST_HAS_INT128) && (!defined(BOOST_GCC) || BOOST_GCC >= 40800)
938       Объявляет — storage_type value = static_cast< storage_type >(v[0]) | (static_cast< storage_type >(v[1]) << 64u);
939       Ветка препроцессора — #else
940         Объявляет — storage_type value;
941         Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&value, &v, sizeof(v))
943     Возвращает value
950 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
952   Объявляет — uint64_t value_bits[2];
956   Операция — __asm__ __volatile__ ( "movq %%rbx, %%rax\n\t" "movq %%rcx, %%rdx\n\t" "lock; cmpxchg16b %[storage]\n\t" : "=&a" (value_bits[0]), "=&d" (value_bits[1]) : [storage] "m" (storage) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
966   Ветка препроцессора — #if defined(BOOST_HAS_INT128)
967     Объявляет — storage_type value = static_cast< storage_type >(value_bits[0]) | (static_cast< storage_type >(value_bits[1]) << 64u);
968     Ветка препроцессора — #else
969       Объявляет — storage_type value;
970       Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&value, value_bits, sizeof(value))
972   Возвращает value
974   Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
976     Объявляет — storage_type value;
980     Операция — __asm__ __volatile__ ( "movq %%rbx, %%rax\n\t" "movq %%rcx, %%rdx\n\t" "lock; cmpxchg16b %[storage]\n\t" : "=&A" (value) : [storage] "m" (storage) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
990     Возвращает value
```

<a id="sym-1620364"></a>

## boost::atomics::detail::gcc_dcas_x86_64::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 995 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::gcc_dcas_x86_64::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 995–1046

```
998 Ветка препроцессора — #if defined(__clang__)
1001   Объявляет — storage_type old_expected = expected;
1002   Записывает в expected значение __sync_val_compare_and_swap(&storage, old_expected, desired)
1003   Возвращает expected == old_expected
1005   Ветка препроцессора — #elif defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
1008     Объявляет — bool success;
1009     Операция — __asm__ __volatile__ ( "lock; cmpxchg16b %[dest]\n\t" "sete %[success]\n\t" : [dest] "+m" (storage), "+a" (reinterpret_cast< aliasing_uint64_t* >(&expected)[0]), "+d" (reinterpret_cast< aliasing_uint64_t* >(&expected)[1]), [success] "=q" (success) : "b" (reinterpret_cast< const aliasing_uint64_t* >(&desired)[0]), "c" (reinterpret_cast< const aliasing_uint64_t* >(&desired)[1]) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1018     Возвращает success
1020     Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
1022       Объявляет — bool success;
1024       Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1025         Операция — __asm__ __volatile__ ( "lock; cmpxchg16b %[dest]\n\t" : "+A" (expected), [dest] "+m" (storage), "=@ccz" (success) : "b" (reinterpret_cast< const aliasing_uint64_t* >(&desired)[0]), "c" (reinterpret_cast< const aliasing_uint64_t* >(&desired)[1]) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1032         Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1033           Операция — __asm__ __volatile__ ( "lock; cmpxchg16b %[dest]\n\t" "sete %[success]\n\t" : "+A" (expected), [dest] "+m" (storage), [success] "=qm" (success) : "b" (reinterpret_cast< const aliasing_uint64_t* >(&desired)[0]), "c" (reinterpret_cast< const aliasing_uint64_t* >(&desired)[1]) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1043       Возвращает success
```

<a id="sym-1620365"></a>

## boost::atomics::detail::gcc_dcas_x86_64::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 1048 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::gcc_dcas_x86_64::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1048–1052

```
1051 Возвращает compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620366"></a>

## boost::atomics::detail::gcc_dcas_x86_64::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_gcc_x86.hpp, строка 1054 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::gcc_dcas_x86_64::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 1054–1093

```
1056 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
1057   Объявляет — uint64_t old_bits[2];
1058   Операция — __asm__ __volatile__ ( "movq %[dest_lo], %%rax\n\t" "movq %[dest_hi], %%rdx\n\t" ".align 16\n\t" "1: lock; cmpxchg16b %[dest_lo]\n\t" "jne 1b\n\t" : [dest_lo] "+m" (storage), [dest_hi] "+m" (reinterpret_cast< volatile aliasing_uint64_t* >(&storage)[1]), "=&a" (old_bits[0]), "=&d" (old_bits[1]) : "b" (reinterpret_cast< const aliasing_uint64_t* >(&v)[0]), "c" (reinterpret_cast< const aliasing_uint64_t* >(&v)[1]) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1070   Ветка препроцессора — #if defined(BOOST_HAS_INT128)
1071     Объявляет — storage_type old_value = static_cast< storage_type >(old_bits[0]) | (static_cast< storage_type >(old_bits[1]) << 64u);
1072     Ветка препроцессора — #else
1073       Объявляет — storage_type old_value;
1074       Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&old_value, old_bits, sizeof(old_value))
1076   Возвращает old_value
1077   Ветка препроцессора — #else // defined(BOOST_ATOMIC_DETAIL_X86_NO_ASM_AX_DX_PAIRS)
1078     Объявляет — storage_type old_value;
1079     Операция — __asm__ __volatile__ ( "movq %[dest_lo], %%rax\n\t" "movq %[dest_hi], %%rdx\n\t" ".align 16\n\t" "1: lock; cmpxchg16b %[dest_lo]\n\t" "jne 1b\n\t" : "=&A" (old_value), [dest_lo] "+m" (storage), [dest_hi] "+m" (reinterpret_cast< volatile aliasing_uint64_t* >(&storage)[1]) : "b" (reinterpret_cast< const aliasing_uint64_t* >(&v)[0]), "c" (reinterpret_cast< const aliasing_uint64_t* >(&v)[1]) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1091     Возвращает old_value
```

<a id="sym-1620367"></a>

## __iso_volatile_load8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 35 · prototype

```
__int8 __iso_volatile_load8(const volatile __int8 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1620368"></a>

## __iso_volatile_load16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 36 · prototype

```
__int16 __iso_volatile_load16(const volatile __int16 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1620369"></a>

## __iso_volatile_load32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 37 · prototype

```
__int32 __iso_volatile_load32(const volatile __int32 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1620370"></a>

## __iso_volatile_load64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 38 · prototype

```
__int64 __iso_volatile_load64(const volatile __int64 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1620371"></a>

## __iso_volatile_store8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 39 · prototype

```
void __iso_volatile_store8(volatile __int8 *,__int8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1620372"></a>

## __iso_volatile_store16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 40 · prototype

```
void __iso_volatile_store16(volatile __int16 *,__int16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1620373"></a>

## __iso_volatile_store32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 41 · prototype

```
void __iso_volatile_store32(volatile __int32 *,__int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1620374"></a>

## __iso_volatile_store64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 42 · prototype

```
void __iso_volatile_store64(volatile __int64 *,__int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1620375"></a>

## boost::atomics::detail::core_arch_operations_msvc_arm_base::fence_before_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 81 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_msvc_arm_base::fence_before_store(memory_order order)
```

Границы Ctags · строки 81–89

```
83 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
85 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
86   Вызывает fence_arch_operations::hardware_full_fence()
88 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1620376"></a>

## boost::atomics::detail::core_arch_operations_msvc_arm_base::fence_after_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 91 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_msvc_arm_base::fence_after_store(memory_order order)
```

Границы Ctags · строки 91–99

```
93 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
95 Если (order == memory_order_seq_cst)
96   Вызывает fence_arch_operations::hardware_full_fence()
98 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1620377"></a>

## boost::atomics::detail::core_arch_operations_msvc_arm_base::fence_after_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 101 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_msvc_arm_base::fence_after_load(memory_order order)
```

Границы Ctags · строки 101–109

```
103 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
105 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
106   Вызывает fence_arch_operations::hardware_full_fence()
108 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1620378"></a>

## boost::atomics::detail::core_arch_operations_msvc_arm_base::cas_common_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 111 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR memory_order boost::atomics::detail::core_arch_operations_msvc_arm_base::cas_common_order(memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 111–116

```
114 Возвращает static_cast< memory_order >(((static_cast< unsigned int >(failure_order) | static_cast< unsigned int >(success_order)) & ~static_cast< unsigned int >(memory_order_consume)) | (((static_cast< unsigned int >(failure_order) | static_cast< unsigned int >(success_order)) & static_cast< unsigned int >(memory_order_consume)) << 1u))
```

<a id="sym-1620379"></a>

## boost::atomics::detail::core_arch_operations_msvc_arm::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 130 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations_msvc_arm::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 130–134

```
132 Операция — typedef typename boost::atomics::detail::make_signed< storage_type >::type signed_storage_type;
133 Возвращает Derived::fetch_add(storage, static_cast< storage_type >(-static_cast< signed_storage_type >(v)), order)
```

<a id="sym-1620380"></a>

## boost::atomics::detail::core_arch_operations_msvc_arm::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 136 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations_msvc_arm::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат Derived::compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–140

```
139 Возвращает Derived::compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620381"></a>

## boost::atomics::detail::core_arch_operations_msvc_arm::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 142 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations_msvc_arm::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 142–145

```
144 Возвращает !!Derived::exchange(storage, (storage_type)1, order)
```

<a id="sym-1620382"></a>

## boost::atomics::detail::core_arch_operations_msvc_arm::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 147 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_msvc_arm::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 147–150

```
149 Вызывает Derived::store(storage, (storage_type)0, order)
```

<a id="sym-1620383"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 160 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 160–165

```
162 Вызывает base_type::fence_before_store(order)
163 Вызывает BOOST_ATOMIC_DETAIL_ARM_STORE8(&storage, v)
164 Вызывает base_type::fence_after_store(order)
```

<a id="sym-1620384"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 167 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 167–172

```
169 Объявляет — storage_type v = BOOST_ATOMIC_DETAIL_ARM_LOAD8(&storage);
170 Вызывает base_type::fence_after_load(order)
171 Возвращает v
```

<a id="sym-1620385"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 174 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 174–195

```
176 Выбор ветви — switch (order)
178   Ветка memory_order_relaxed
179     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD8_RELAXED(&storage, v))
180     Выходит из ближайшего цикла или switch — break;
181   Ветка memory_order_consume
182   Ветка memory_order_acquire
183     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD8_ACQUIRE(&storage, v))
184     Выходит из ближайшего цикла или switch — break;
185   Ветка memory_order_release
186     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD8_RELEASE(&storage, v))
187     Выходит из ближайшего цикла или switch — break;
188   Ветка memory_order_acq_rel
189   Ветка memory_order_seq_cst
190   Ветка default
191     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD8(&storage, v))
192     Выходит из ближайшего цикла или switch — break;
194 Возвращает v
```

<a id="sym-1620386"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 197 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 197–218

```
199 Выбор ветви — switch (order)
201   Ветка memory_order_relaxed
202     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE8_RELAXED(&storage, v))
203     Выходит из ближайшего цикла или switch — break;
204   Ветка memory_order_consume
205   Ветка memory_order_acquire
206     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE8_ACQUIRE(&storage, v))
207     Выходит из ближайшего цикла или switch — break;
208   Ветка memory_order_release
209     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE8_RELEASE(&storage, v))
210     Выходит из ближайшего цикла или switch — break;
211   Ветка memory_order_acq_rel
212   Ветка memory_order_seq_cst
213   Ветка default
214     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE8(&storage, v))
215     Выходит из ближайшего цикла или switch — break;
217 Возвращает v
```

<a id="sym-1620387"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 220 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 220–246

```
223 Объявляет — storage_type previous = expected, old_val;
225 Выбор ветви — switch (base_type::cas_common_order(success_order, failure_order))
227   Ветка memory_order_relaxed
228     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE8_RELAXED(&storage, desired, previous))
229     Выходит из ближайшего цикла или switch — break;
230   Ветка memory_order_consume
231   Ветка memory_order_acquire
232     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE8_ACQUIRE(&storage, desired, previous))
233     Выходит из ближайшего цикла или switch — break;
234   Ветка memory_order_release
235     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE8_RELEASE(&storage, desired, previous))
236     Выходит из ближайшего цикла или switch — break;
237   Ветка memory_order_acq_rel
238   Ветка memory_order_seq_cst
239   Ветка default
240     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE8(&storage, desired, previous))
241     Выходит из ближайшего цикла или switch — break;
243 Записывает в expected значение old_val
245 Возвращает (previous == old_val)
```

<a id="sym-1620388"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 248 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 248–269

```
250 Выбор ветви — switch (order)
252   Ветка memory_order_relaxed
253     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND8_RELAXED(&storage, v))
254     Выходит из ближайшего цикла или switch — break;
255   Ветка memory_order_consume
256   Ветка memory_order_acquire
257     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND8_ACQUIRE(&storage, v))
258     Выходит из ближайшего цикла или switch — break;
259   Ветка memory_order_release
260     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND8_RELEASE(&storage, v))
261     Выходит из ближайшего цикла или switch — break;
262   Ветка memory_order_acq_rel
263   Ветка memory_order_seq_cst
264   Ветка default
265     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND8(&storage, v))
266     Выходит из ближайшего цикла или switch — break;
268 Возвращает v
```

<a id="sym-1620389"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 271 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 271–292

```
273 Выбор ветви — switch (order)
275   Ветка memory_order_relaxed
276     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR8_RELAXED(&storage, v))
277     Выходит из ближайшего цикла или switch — break;
278   Ветка memory_order_consume
279   Ветка memory_order_acquire
280     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR8_ACQUIRE(&storage, v))
281     Выходит из ближайшего цикла или switch — break;
282   Ветка memory_order_release
283     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR8_RELEASE(&storage, v))
284     Выходит из ближайшего цикла или switch — break;
285   Ветка memory_order_acq_rel
286   Ветка memory_order_seq_cst
287   Ветка default
288     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR8(&storage, v))
289     Выходит из ближайшего цикла или switch — break;
291 Возвращает v
```

<a id="sym-1620390"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 294 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 294–315

```
296 Выбор ветви — switch (order)
298   Ветка memory_order_relaxed
299     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR8_RELAXED(&storage, v))
300     Выходит из ближайшего цикла или switch — break;
301   Ветка memory_order_consume
302   Ветка memory_order_acquire
303     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR8_ACQUIRE(&storage, v))
304     Выходит из ближайшего цикла или switch — break;
305   Ветка memory_order_release
306     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR8_RELEASE(&storage, v))
307     Выходит из ближайшего цикла или switch — break;
308   Ветка memory_order_acq_rel
309   Ветка memory_order_seq_cst
310   Ветка default
311     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR8(&storage, v))
312     Выходит из ближайшего цикла или switch — break;
314 Возвращает v
```

<a id="sym-1620391"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 325 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 325–330

```
327 Вызывает base_type::fence_before_store(order)
328 Вызывает BOOST_ATOMIC_DETAIL_ARM_STORE16(&storage, v)
329 Вызывает base_type::fence_after_store(order)
```

<a id="sym-1620392"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 332 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 332–337

```
334 Объявляет — storage_type v = BOOST_ATOMIC_DETAIL_ARM_LOAD16(&storage);
335 Вызывает base_type::fence_after_load(order)
336 Возвращает v
```

<a id="sym-1620393"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 339 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 339–360

```
341 Выбор ветви — switch (order)
343   Ветка memory_order_relaxed
344     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD16_RELAXED(&storage, v))
345     Выходит из ближайшего цикла или switch — break;
346   Ветка memory_order_consume
347   Ветка memory_order_acquire
348     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD16_ACQUIRE(&storage, v))
349     Выходит из ближайшего цикла или switch — break;
350   Ветка memory_order_release
351     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD16_RELEASE(&storage, v))
352     Выходит из ближайшего цикла или switch — break;
353   Ветка memory_order_acq_rel
354   Ветка memory_order_seq_cst
355   Ветка default
356     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD16(&storage, v))
357     Выходит из ближайшего цикла или switch — break;
359 Возвращает v
```

<a id="sym-1620394"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 362 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 362–383

```
364 Выбор ветви — switch (order)
366   Ветка memory_order_relaxed
367     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE16_RELAXED(&storage, v))
368     Выходит из ближайшего цикла или switch — break;
369   Ветка memory_order_consume
370   Ветка memory_order_acquire
371     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE16_ACQUIRE(&storage, v))
372     Выходит из ближайшего цикла или switch — break;
373   Ветка memory_order_release
374     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE16_RELEASE(&storage, v))
375     Выходит из ближайшего цикла или switch — break;
376   Ветка memory_order_acq_rel
377   Ветка memory_order_seq_cst
378   Ветка default
379     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE16(&storage, v))
380     Выходит из ближайшего цикла или switch — break;
382 Возвращает v
```

<a id="sym-1620395"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 385 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 385–411

```
388 Объявляет — storage_type previous = expected, old_val;
390 Выбор ветви — switch (base_type::cas_common_order(success_order, failure_order))
392   Ветка memory_order_relaxed
393     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE16_RELAXED(&storage, desired, previous))
394     Выходит из ближайшего цикла или switch — break;
395   Ветка memory_order_consume
396   Ветка memory_order_acquire
397     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE16_ACQUIRE(&storage, desired, previous))
398     Выходит из ближайшего цикла или switch — break;
399   Ветка memory_order_release
400     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE16_RELEASE(&storage, desired, previous))
401     Выходит из ближайшего цикла или switch — break;
402   Ветка memory_order_acq_rel
403   Ветка memory_order_seq_cst
404   Ветка default
405     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE16(&storage, desired, previous))
406     Выходит из ближайшего цикла или switch — break;
408 Записывает в expected значение old_val
410 Возвращает (previous == old_val)
```

<a id="sym-1620396"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 413 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 413–434

```
415 Выбор ветви — switch (order)
417   Ветка memory_order_relaxed
418     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND16_RELAXED(&storage, v))
419     Выходит из ближайшего цикла или switch — break;
420   Ветка memory_order_consume
421   Ветка memory_order_acquire
422     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND16_ACQUIRE(&storage, v))
423     Выходит из ближайшего цикла или switch — break;
424   Ветка memory_order_release
425     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND16_RELEASE(&storage, v))
426     Выходит из ближайшего цикла или switch — break;
427   Ветка memory_order_acq_rel
428   Ветка memory_order_seq_cst
429   Ветка default
430     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND16(&storage, v))
431     Выходит из ближайшего цикла или switch — break;
433 Возвращает v
```

<a id="sym-1620397"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 436 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 436–457

```
438 Выбор ветви — switch (order)
440   Ветка memory_order_relaxed
441     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR16_RELAXED(&storage, v))
442     Выходит из ближайшего цикла или switch — break;
443   Ветка memory_order_consume
444   Ветка memory_order_acquire
445     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR16_ACQUIRE(&storage, v))
446     Выходит из ближайшего цикла или switch — break;
447   Ветка memory_order_release
448     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR16_RELEASE(&storage, v))
449     Выходит из ближайшего цикла или switch — break;
450   Ветка memory_order_acq_rel
451   Ветка memory_order_seq_cst
452   Ветка default
453     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR16(&storage, v))
454     Выходит из ближайшего цикла или switch — break;
456 Возвращает v
```

<a id="sym-1620398"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 459 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 459–480

```
461 Выбор ветви — switch (order)
463   Ветка memory_order_relaxed
464     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR16_RELAXED(&storage, v))
465     Выходит из ближайшего цикла или switch — break;
466   Ветка memory_order_consume
467   Ветка memory_order_acquire
468     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR16_ACQUIRE(&storage, v))
469     Выходит из ближайшего цикла или switch — break;
470   Ветка memory_order_release
471     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR16_RELEASE(&storage, v))
472     Выходит из ближайшего цикла или switch — break;
473   Ветка memory_order_acq_rel
474   Ветка memory_order_seq_cst
475   Ветка default
476     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR16(&storage, v))
477     Выходит из ближайшего цикла или switch — break;
479 Возвращает v
```

<a id="sym-1620399"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 490 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 490–495

```
492 Вызывает base_type::fence_before_store(order)
493 Вызывает BOOST_ATOMIC_DETAIL_ARM_STORE32(&storage, v)
494 Вызывает base_type::fence_after_store(order)
```

<a id="sym-1620400"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 497 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 497–502

```
499 Объявляет — storage_type v = BOOST_ATOMIC_DETAIL_ARM_LOAD32(&storage);
500 Вызывает base_type::fence_after_load(order)
501 Возвращает v
```

<a id="sym-1620401"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 504 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 504–525

```
506 Выбор ветви — switch (order)
508   Ветка memory_order_relaxed
509     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD_RELAXED(&storage, v))
510     Выходит из ближайшего цикла или switch — break;
511   Ветка memory_order_consume
512   Ветка memory_order_acquire
513     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD_ACQUIRE(&storage, v))
514     Выходит из ближайшего цикла или switch — break;
515   Ветка memory_order_release
516     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD_RELEASE(&storage, v))
517     Выходит из ближайшего цикла или switch — break;
518   Ветка memory_order_acq_rel
519   Ветка memory_order_seq_cst
520   Ветка default
521     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD(&storage, v))
522     Выходит из ближайшего цикла или switch — break;
524 Возвращает v
```

<a id="sym-1620402"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 527 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 527–548

```
529 Выбор ветви — switch (order)
531   Ветка memory_order_relaxed
532     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_RELAXED(&storage, v))
533     Выходит из ближайшего цикла или switch — break;
534   Ветка memory_order_consume
535   Ветка memory_order_acquire
536     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ACQUIRE(&storage, v))
537     Выходит из ближайшего цикла или switch — break;
538   Ветка memory_order_release
539     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_RELEASE(&storage, v))
540     Выходит из ближайшего цикла или switch — break;
541   Ветка memory_order_acq_rel
542   Ветка memory_order_seq_cst
543   Ветка default
544     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE(&storage, v))
545     Выходит из ближайшего цикла или switch — break;
547 Возвращает v
```

<a id="sym-1620403"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 550 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 550–576

```
553 Объявляет — storage_type previous = expected, old_val;
555 Выбор ветви — switch (base_type::cas_common_order(success_order, failure_order))
557   Ветка memory_order_relaxed
558     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE_RELAXED(&storage, desired, previous))
559     Выходит из ближайшего цикла или switch — break;
560   Ветка memory_order_consume
561   Ветка memory_order_acquire
562     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE_ACQUIRE(&storage, desired, previous))
563     Выходит из ближайшего цикла или switch — break;
564   Ветка memory_order_release
565     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE_RELEASE(&storage, desired, previous))
566     Выходит из ближайшего цикла или switch — break;
567   Ветка memory_order_acq_rel
568   Ветка memory_order_seq_cst
569   Ветка default
570     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE(&storage, desired, previous))
571     Выходит из ближайшего цикла или switch — break;
573 Записывает в expected значение old_val
575 Возвращает (previous == old_val)
```

<a id="sym-1620404"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 578 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 578–599

```
580 Выбор ветви — switch (order)
582   Ветка memory_order_relaxed
583     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND_RELAXED(&storage, v))
584     Выходит из ближайшего цикла или switch — break;
585   Ветка memory_order_consume
586   Ветка memory_order_acquire
587     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND_ACQUIRE(&storage, v))
588     Выходит из ближайшего цикла или switch — break;
589   Ветка memory_order_release
590     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND_RELEASE(&storage, v))
591     Выходит из ближайшего цикла или switch — break;
592   Ветка memory_order_acq_rel
593   Ветка memory_order_seq_cst
594   Ветка default
595     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND(&storage, v))
596     Выходит из ближайшего цикла или switch — break;
598 Возвращает v
```

<a id="sym-1620405"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 601 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 601–622

```
603 Выбор ветви — switch (order)
605   Ветка memory_order_relaxed
606     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR_RELAXED(&storage, v))
607     Выходит из ближайшего цикла или switch — break;
608   Ветка memory_order_consume
609   Ветка memory_order_acquire
610     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR_ACQUIRE(&storage, v))
611     Выходит из ближайшего цикла или switch — break;
612   Ветка memory_order_release
613     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR_RELEASE(&storage, v))
614     Выходит из ближайшего цикла или switch — break;
615   Ветка memory_order_acq_rel
616   Ветка memory_order_seq_cst
617   Ветка default
618     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR(&storage, v))
619     Выходит из ближайшего цикла или switch — break;
621 Возвращает v
```

<a id="sym-1620406"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 624 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 624–645

```
626 Выбор ветви — switch (order)
628   Ветка memory_order_relaxed
629     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR_RELAXED(&storage, v))
630     Выходит из ближайшего цикла или switch — break;
631   Ветка memory_order_consume
632   Ветка memory_order_acquire
633     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR_ACQUIRE(&storage, v))
634     Выходит из ближайшего цикла или switch — break;
635   Ветка memory_order_release
636     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR_RELEASE(&storage, v))
637     Выходит из ближайшего цикла или switch — break;
638   Ветка memory_order_acq_rel
639   Ветка memory_order_seq_cst
640   Ветка default
641     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR(&storage, v))
642     Выходит из ближайшего цикла или switch — break;
644 Возвращает v
```

<a id="sym-1620407"></a>

## boost::atomics::detail::core_arch_operations::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 655 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 655–660

```
657 Вызывает base_type::fence_before_store(order)
658 Вызывает BOOST_ATOMIC_DETAIL_ARM_STORE64(&storage, v)
659 Вызывает base_type::fence_after_store(order)
```

<a id="sym-1620408"></a>

## boost::atomics::detail::core_arch_operations::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 662 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 662–667

```
664 Объявляет — storage_type v = BOOST_ATOMIC_DETAIL_ARM_LOAD64(&storage);
665 Вызывает base_type::fence_after_load(order)
666 Возвращает v
```

<a id="sym-1620409"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 669 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 669–690

```
671 Выбор ветви — switch (order)
673   Ветка memory_order_relaxed
674     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD64_RELAXED(&storage, v))
675     Выходит из ближайшего цикла или switch — break;
676   Ветка memory_order_consume
677   Ветка memory_order_acquire
678     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD64_ACQUIRE(&storage, v))
679     Выходит из ближайшего цикла или switch — break;
680   Ветка memory_order_release
681     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD64_RELEASE(&storage, v))
682     Выходит из ближайшего цикла или switch — break;
683   Ветка memory_order_acq_rel
684   Ветка memory_order_seq_cst
685   Ветка default
686     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD64(&storage, v))
687     Выходит из ближайшего цикла или switch — break;
689 Возвращает v
```

<a id="sym-1620410"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 692 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 692–713

```
694 Выбор ветви — switch (order)
696   Ветка memory_order_relaxed
697     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE64_RELAXED(&storage, v))
698     Выходит из ближайшего цикла или switch — break;
699   Ветка memory_order_consume
700   Ветка memory_order_acquire
701     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE64_ACQUIRE(&storage, v))
702     Выходит из ближайшего цикла или switch — break;
703   Ветка memory_order_release
704     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE64_RELEASE(&storage, v))
705     Выходит из ближайшего цикла или switch — break;
706   Ветка memory_order_acq_rel
707   Ветка memory_order_seq_cst
708   Ветка default
709     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE64(&storage, v))
710     Выходит из ближайшего цикла или switch — break;
712 Возвращает v
```

<a id="sym-1620411"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 715 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 715–741

```
718 Объявляет — storage_type previous = expected, old_val;
720 Выбор ветви — switch (base_type::cas_common_order(success_order, failure_order))
722   Ветка memory_order_relaxed
723     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE64_RELAXED(&storage, desired, previous))
724     Выходит из ближайшего цикла или switch — break;
725   Ветка memory_order_consume
726   Ветка memory_order_acquire
727     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE64_ACQUIRE(&storage, desired, previous))
728     Выходит из ближайшего цикла или switch — break;
729   Ветка memory_order_release
730     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE64_RELEASE(&storage, desired, previous))
731     Выходит из ближайшего цикла или switch — break;
732   Ветка memory_order_acq_rel
733   Ветка memory_order_seq_cst
734   Ветка default
735     Записывает в old_val значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE64(&storage, desired, previous))
736     Выходит из ближайшего цикла или switch — break;
738 Записывает в expected значение old_val
740 Возвращает (previous == old_val)
```

<a id="sym-1620412"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 743 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 743–764

```
745 Выбор ветви — switch (order)
747   Ветка memory_order_relaxed
748     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND64_RELAXED(&storage, v))
749     Выходит из ближайшего цикла или switch — break;
750   Ветка memory_order_consume
751   Ветка memory_order_acquire
752     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND64_ACQUIRE(&storage, v))
753     Выходит из ближайшего цикла или switch — break;
754   Ветка memory_order_release
755     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND64_RELEASE(&storage, v))
756     Выходит из ближайшего цикла или switch — break;
757   Ветка memory_order_acq_rel
758   Ветка memory_order_seq_cst
759   Ветка default
760     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND64(&storage, v))
761     Выходит из ближайшего цикла или switch — break;
763 Возвращает v
```

<a id="sym-1620413"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 766 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 766–787

```
768 Выбор ветви — switch (order)
770   Ветка memory_order_relaxed
771     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR64_RELAXED(&storage, v))
772     Выходит из ближайшего цикла или switch — break;
773   Ветка memory_order_consume
774   Ветка memory_order_acquire
775     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR64_ACQUIRE(&storage, v))
776     Выходит из ближайшего цикла или switch — break;
777   Ветка memory_order_release
778     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR64_RELEASE(&storage, v))
779     Выходит из ближайшего цикла или switch — break;
780   Ветка memory_order_acq_rel
781   Ветка memory_order_seq_cst
782   Ветка default
783     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR64(&storage, v))
784     Выходит из ближайшего цикла или switch — break;
786 Возвращает v
```

<a id="sym-1620414"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_arm.hpp, строка 789 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 789–810

```
791 Выбор ветви — switch (order)
793   Ветка memory_order_relaxed
794     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR64_RELAXED(&storage, v))
795     Выходит из ближайшего цикла или switch — break;
796   Ветка memory_order_consume
797   Ветка memory_order_acquire
798     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR64_ACQUIRE(&storage, v))
799     Выходит из ближайшего цикла или switch — break;
800   Ветка memory_order_release
801     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR64_RELEASE(&storage, v))
802     Выходит из ближайшего цикла или switch — break;
803   Ветка memory_order_acq_rel
804   Ветка memory_order_seq_cst
805   Ветка default
806     Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR64(&storage, v))
807     Выходит из ближайшего цикла или switch — break;
809 Возвращает v
```

<a id="sym-1620415"></a>

## boost::atomics::detail::core_arch_operations_msvc_x86_base::fence_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 74 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_msvc_x86_base::fence_before(memory_order)
```

Передаёт управление BOOST_ATOMIC_DETAIL_COMPILER_BARRIER без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 74–77

```
76 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1620416"></a>

## boost::atomics::detail::core_arch_operations_msvc_x86_base::fence_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 79 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_msvc_x86_base::fence_after(memory_order)
```

Передаёт управление BOOST_ATOMIC_DETAIL_COMPILER_BARRIER без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 79–82

```
81 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1620417"></a>

## boost::atomics::detail::core_arch_operations_msvc_x86_base::fence_after_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 84 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_msvc_x86_base::fence_after_load(memory_order)
```

Передаёт управление BOOST_ATOMIC_DETAIL_COMPILER_BARRIER без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 84–93

```
86 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1620418"></a>

## boost::atomics::detail::core_arch_operations_msvc_x86::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 107 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_msvc_x86::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 107–119

```
109 Если (order != memory_order_seq_cst)
111   Вызывает fence_before(order)
112   Записывает в storage значение v
113   Вызывает fence_after(order)
115 Иначе
117   Вызывает Derived::exchange(storage, v, order)
```

<a id="sym-1620419"></a>

## boost::atomics::detail::core_arch_operations_msvc_x86::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 121 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations_msvc_x86::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 121–126

```
123 Объявляет — storage_type v = storage;
124 Вызывает fence_after_load(order)
125 Возвращает v
```

<a id="sym-1620420"></a>

## boost::atomics::detail::core_arch_operations_msvc_x86::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 128 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations_msvc_x86::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 128–132

```
130 Операция — typedef typename boost::atomics::detail::make_signed< storage_type >::type signed_storage_type;
131 Возвращает Derived::fetch_add(storage, static_cast< storage_type >(-static_cast< signed_storage_type >(v)), order)
```

<a id="sym-1620421"></a>

## boost::atomics::detail::core_arch_operations_msvc_x86::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 134 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations_msvc_x86::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат Derived::compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–138

```
137 Возвращает Derived::compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620422"></a>

## boost::atomics::detail::core_arch_operations_msvc_x86::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 140 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations_msvc_x86::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 140–143

```
142 Возвращает !!Derived::exchange(storage, (storage_type)1, order)
```

<a id="sym-1620423"></a>

## boost::atomics::detail::core_arch_operations_msvc_x86::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 145 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_msvc_x86::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 145–148

```
147 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620424"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 158 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 158–161

```
160 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD(&storage, v))
```

<a id="sym-1620425"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 163 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 163–166

```
165 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE(&storage, v))
```

<a id="sym-1620426"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 168 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 168–175

```
171 Объявляет — storage_type previous = expected;
172 Объявляет — storage_type old_val = static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE(&storage, desired, previous));
173 Записывает в expected значение old_val
174 Возвращает (previous == old_val)
```

<a id="sym-1620427"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 178 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 178–181

```
180 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND(&storage, v))
```

<a id="sym-1620428"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 183 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 183–188

```
185 Объявляет — storage_type res = storage;
186 Цикл с условием — while (!compare_exchange_strong(storage, res, res & v, order, memory_order_relaxed))
187 Возвращает res
```

<a id="sym-1620429"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 192 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 192–195

```
194 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR(&storage, v))
```

<a id="sym-1620430"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 197 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 197–202

```
199 Объявляет — storage_type res = storage;
200 Цикл с условием — while (!compare_exchange_strong(storage, res, res | v, order, memory_order_relaxed))
201 Возвращает res
```

<a id="sym-1620431"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 206 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 206–209

```
208 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR(&storage, v))
```

<a id="sym-1620432"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 211 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 211–216

```
213 Объявляет — storage_type res = storage;
214 Цикл с условием — while (!compare_exchange_strong(storage, res, res ^ v, order, memory_order_relaxed))
215 Возвращает res
```

<a id="sym-1620433"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 229 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 229–232

```
231 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD8(&storage, v))
```

<a id="sym-1620434"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 234 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 234–237

```
236 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE8(&storage, v))
```

<a id="sym-1620435"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 239 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 239–246

```
242 Объявляет — storage_type previous = expected;
243 Объявляет — storage_type old_val = static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE8(&storage, desired, previous));
244 Записывает в expected значение old_val
245 Возвращает (previous == old_val)
```

<a id="sym-1620436"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 248 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 248–251

```
250 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND8(&storage, v))
```

<a id="sym-1620437"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 253 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 253–256

```
255 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR8(&storage, v))
```

<a id="sym-1620438"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 258 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 258–261

```
260 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR8(&storage, v))
```

<a id="sym-1620439"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 273 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 273–285

```
275 Вызывает base_type::fence_before(order)
276 Фрагмент с неоднозначным синтаксисом — __asm
278 Объявляет — mov edx, storage movzx eax, v lock xadd byte ptr [edx], al mov v, al
282 Операция — ;
283 Вызывает base_type::fence_after(order)
284 Возвращает v
```

<a id="sym-1620440"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 287 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 287–299

```
289 Вызывает base_type::fence_before(order)
290 Фрагмент с неоднозначным синтаксисом — __asm
292 Объявляет — mov edx, storage movzx eax, v xchg byte ptr [edx], al mov v, al
296 Операция — ;
297 Вызывает base_type::fence_after(order)
298 Возвращает v
```

<a id="sym-1620441"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 301 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order)
```

Границы Ctags с фрагментами · строки 301–319

```
304 Вызывает base_type::fence_before(success_order)
305 Объявляет — bool success;
306 Фрагмент с неоднозначным синтаксисом — __asm
308 Объявляет — mov esi, expected mov edi, storage movzx eax, byte ptr [esi]
311 Объявляет — movzx edx, desired lock cmpxchg byte ptr [edi], dl mov byte ptr [esi], al sete success };
317 Вызывает base_type::fence_after(success_order)
318 Возвращает success
```

<a id="sym-1620442"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 321 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 321–340

```
323 Вызывает base_type::fence_before(order)
324 Фрагмент с неоднозначным синтаксисом — __asm
326 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, byte ptr [edi] align 16 again: mov dl, al and dl, cl lock cmpxchg byte ptr [edi], dl jne again mov v, al
337 Операция — ;
338 Вызывает base_type::fence_after(order)
339 Возвращает v
```

<a id="sym-1620443"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 342 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 342–361

```
344 Вызывает base_type::fence_before(order)
345 Фрагмент с неоднозначным синтаксисом — __asm
347 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, byte ptr [edi] align 16 again: mov dl, al or dl, cl lock cmpxchg byte ptr [edi], dl jne again mov v, al
358 Операция — ;
359 Вызывает base_type::fence_after(order)
360 Возвращает v
```

<a id="sym-1620444"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 363 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 363–382

```
365 Вызывает base_type::fence_before(order)
366 Фрагмент с неоднозначным синтаксисом — __asm
368 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, byte ptr [edi] align 16 again: mov dl, al xor dl, cl lock cmpxchg byte ptr [edi], dl jne again mov v, al
379 Операция — ;
380 Вызывает base_type::fence_after(order)
381 Возвращает v
```

<a id="sym-1620445"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 404 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 404–407

```
406 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD16(&storage, v))
```

<a id="sym-1620446"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 409 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 409–412

```
411 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE16(&storage, v))
```

<a id="sym-1620447"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 414 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 414–421

```
417 Объявляет — storage_type previous = expected;
418 Объявляет — storage_type old_val = static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE16(&storage, desired, previous));
419 Записывает в expected значение old_val
420 Возвращает (previous == old_val)
```

<a id="sym-1620448"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 423 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 423–426

```
425 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND16(&storage, v))
```

<a id="sym-1620449"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 428 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 428–431

```
430 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR16(&storage, v))
```

<a id="sym-1620450"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 433 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 433–436

```
435 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR16(&storage, v))
```

<a id="sym-1620451"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 448 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 448–460

```
450 Вызывает base_type::fence_before(order)
451 Фрагмент с неоднозначным синтаксисом — __asm
453 Объявляет — mov edx, storage movzx eax, v lock xadd word ptr [edx], ax mov v, ax
457 Операция — ;
458 Вызывает base_type::fence_after(order)
459 Возвращает v
```

<a id="sym-1620452"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 462 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 462–474

```
464 Вызывает base_type::fence_before(order)
465 Фрагмент с неоднозначным синтаксисом — __asm
467 Объявляет — mov edx, storage movzx eax, v xchg word ptr [edx], ax mov v, ax
471 Операция — ;
472 Вызывает base_type::fence_after(order)
473 Возвращает v
```

<a id="sym-1620453"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 476 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order)
```

Границы Ctags с фрагментами · строки 476–494

```
479 Вызывает base_type::fence_before(success_order)
480 Объявляет — bool success;
481 Фрагмент с неоднозначным синтаксисом — __asm
483 Объявляет — mov esi, expected mov edi, storage movzx eax, word ptr [esi]
486 Объявляет — movzx edx, desired lock cmpxchg word ptr [edi], dx mov word ptr [esi], ax sete success };
492 Вызывает base_type::fence_after(success_order)
493 Возвращает success
```

<a id="sym-1620454"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 496 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 496–515

```
498 Вызывает base_type::fence_before(order)
499 Фрагмент с неоднозначным синтаксисом — __asm
501 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, word ptr [edi] align 16 again: mov dx, ax and dx, cx lock cmpxchg word ptr [edi], dx jne again mov v, ax
512 Операция — ;
513 Вызывает base_type::fence_after(order)
514 Возвращает v
```

<a id="sym-1620455"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 517 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 517–536

```
519 Вызывает base_type::fence_before(order)
520 Фрагмент с неоднозначным синтаксисом — __asm
522 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, word ptr [edi] align 16 again: mov dx, ax or dx, cx lock cmpxchg word ptr [edi], dx jne again mov v, ax
533 Операция — ;
534 Вызывает base_type::fence_after(order)
535 Возвращает v
```

<a id="sym-1620456"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 538 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 538–557

```
540 Вызывает base_type::fence_before(order)
541 Фрагмент с неоднозначным синтаксисом — __asm
543 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, word ptr [edi] align 16 again: mov dx, ax xor dx, cx lock cmpxchg word ptr [edi], dx jne again mov v, ax
554 Операция — ;
555 Вызывает base_type::fence_after(order)
556 Возвращает v
```

<a id="sym-1620457"></a>

## boost::atomics::detail::msvc_dcas_x86::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 594 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::msvc_dcas_x86::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Текст тела в диапазоне Ctags · строки 594–646

```
596 Строка реализации — BOOST_ATOMIC_DETAIL_COMPILER_BARRIER();
598 Строка реализации — storage_type volatile* p = &storage;
599 Условие в исходнике — if (BOOST_LIKELY(order != memory_order_seq_cst && ((uintptr_t)p & 7u) == 0u))
601 Директива препроцессора — #if defined(_M_IX86_FP) && _M_IX86_FP >= 2
602 Директива препроцессора — #if defined(__AVX__)
603 Строка реализации — __asm
605 Строка реализации — mov edx, p
606 Строка реализации — vmovq xmm4, v
607 Строка реализации — vmovq qword ptr [edx], xmm4
609 Директива препроцессора — #else
610 Строка реализации — __asm
612 Строка реализации — mov edx, p
613 Строка реализации — movq xmm4, v
614 Строка реализации — movq qword ptr [edx], xmm4
616 Директива препроцессора — #endif
617 Директива препроцессора — #else
618 Строка реализации — __asm
620 Строка реализации — mov edx, p
621 Строка реализации — fild v
622 Строка реализации — fistp qword ptr [edx]
624 Директива препроцессора — #endif
626 Альтернативная ветвь — else
628 Строка реализации — uint32_t backup;
629 Строка реализации — __asm
631 Строка реализации — mov backup, ebx
632 Строка реализации — mov edi, p
633 Строка реализации — mov ebx, dword ptr [v]
634 Строка реализации — mov ecx, dword ptr [v + 4]
635 Строка реализации — mov eax, dword ptr [edi]
636 Строка реализации — mov edx, dword ptr [edi + 4]
637 Строка реализации — align 16
638 Строка реализации — again:
639 Строка реализации — lock cmpxchg8b qword ptr [edi]
640 Строка реализации — jne again
641 Строка реализации — mov ebx, backup
645 Строка реализации — BOOST_ATOMIC_DETAIL_COMPILER_BARRIER();
```

<a id="sym-1620458"></a>

## boost::atomics::detail::msvc_dcas_x86::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 648 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::msvc_dcas_x86::load(storage_type const volatile & storage,memory_order)
```

Текст тела в диапазоне Ctags · строки 648–700

```
650 Строка реализации — BOOST_ATOMIC_DETAIL_COMPILER_BARRIER();
652 Строка реализации — storage_type const volatile* p = &storage;
653 Строка реализации — storage_type value;
655 Условие в исходнике — if (BOOST_LIKELY(((uintptr_t)p & 7u) == 0u))
657 Директива препроцессора — #if defined(_M_IX86_FP) && _M_IX86_FP >= 2
658 Директива препроцессора — #if defined(__AVX__)
659 Строка реализации — __asm
661 Строка реализации — mov edx, p
662 Строка реализации — vmovq xmm4, qword ptr [edx]
663 Строка реализации — vmovq value, xmm4
665 Директива препроцессора — #else
666 Строка реализации — __asm
668 Строка реализации — mov edx, p
669 Строка реализации — movq xmm4, qword ptr [edx]
670 Строка реализации — movq value, xmm4
672 Директива препроцессора — #endif
673 Директива препроцессора — #else
674 Строка реализации — __asm
676 Строка реализации — mov edx, p
677 Строка реализации — fild qword ptr [edx]
678 Строка реализации — fistp value
680 Директива препроцессора — #endif
682 Альтернативная ветвь — else
686 Строка реализации — __asm
688 Строка реализации — mov edi, p
689 Строка реализации — mov eax, ebx
690 Строка реализации — mov edx, ecx
691 Строка реализации — lock cmpxchg8b qword ptr [edi]
692 Строка реализации — mov dword ptr [value], eax
693 Строка реализации — mov dword ptr [value + 4], edx
697 Строка реализации — BOOST_ATOMIC_DETAIL_COMPILER_BARRIER();
699 Возвращает — return value;
```

<a id="sym-1620459"></a>

## boost::atomics::detail::msvc_dcas_x86::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 702 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::msvc_dcas_x86::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Текст тела в диапазоне Ctags · строки 702–736

```
707 Строка реализации — BOOST_ATOMIC_DETAIL_COMPILER_BARRIER();
709 Строка реализации — storage_type volatile* p = &storage;
710 Директива препроцессора — #if defined(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE64)
711 Строка реализации — const storage_type old_val = (storage_type)BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE64(p, desired, expected);
712 Строка реализации — const bool result = (old_val == expected);
713 Строка реализации — expected = old_val;
714 Директива препроцессора — #else
715 Строка реализации — bool result;
716 Строка реализации — uint32_t backup;
717 Строка реализации — __asm
719 Строка реализации — mov backup, ebx
720 Строка реализации — mov edi, p
721 Строка реализации — mov esi, expected
722 Строка реализации — mov ebx, dword ptr [desired]
723 Строка реализации — mov ecx, dword ptr [desired + 4]
724 Строка реализации — mov eax, dword ptr [esi]
725 Строка реализации — mov edx, dword ptr [esi + 4]
726 Строка реализации — lock cmpxchg8b qword ptr [edi]
727 Строка реализации — mov dword ptr [esi], eax
728 Строка реализации — mov dword ptr [esi + 4], edx
729 Строка реализации — mov ebx, backup
730 Строка реализации — sete result
732 Директива препроцессора — #endif
733 Строка реализации — BOOST_ATOMIC_DETAIL_COMPILER_BARRIER();
735 Возвращает — return result;
```

<a id="sym-1620460"></a>

## boost::atomics::detail::msvc_dcas_x86::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 738 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::msvc_dcas_x86::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 738–742

```
741 Возвращает compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620461"></a>

## boost::atomics::detail::msvc_dcas_x86::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 744 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::msvc_dcas_x86::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST с фрагментами · строки 744–770

```
746 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
748 Объявляет — storage_type volatile* p = &storage;
749 Объявляет — uint32_t backup;
750 Фрагмент с неоднозначным синтаксисом — __asm
752 Объявляет — mov backup, ebx mov edi, p mov ebx, dword ptr [v]
755 Объявляет — mov ecx, dword ptr [v + 4]
756 Объявляет — mov eax, dword ptr [edi]
757 Объявляет — mov edx, dword ptr [edi + 4] align 16 again: lock cmpxchg8b qword ptr [edi] jne again mov ebx, backup mov dword ptr [v], eax mov dword ptr [v + 4], edx
765 Операция — ;
767 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
769 Возвращает v
```

<a id="sym-1620462"></a>

## boost::atomics::detail::core_arch_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 788 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 788–791

```
790 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD64(&storage, v))
```

<a id="sym-1620463"></a>

## boost::atomics::detail::core_arch_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 793 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 793–796

```
795 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE64(&storage, v))
```

<a id="sym-1620464"></a>

## boost::atomics::detail::core_arch_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 798 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_arch_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 798–805

```
801 Объявляет — storage_type previous = expected;
802 Объявляет — storage_type old_val = static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE64(&storage, desired, previous));
803 Записывает в expected значение old_val
804 Возвращает (previous == old_val)
```

<a id="sym-1620465"></a>

## boost::atomics::detail::core_arch_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 807 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 807–810

```
809 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND64(&storage, v))
```

<a id="sym-1620466"></a>

## boost::atomics::detail::core_arch_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 812 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 812–815

```
814 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR64(&storage, v))
```

<a id="sym-1620467"></a>

## boost::atomics::detail::core_arch_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 817 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_arch_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 817–820

```
819 Возвращает static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR64(&storage, v))
```

<a id="sym-1620468"></a>

## boost::atomics::detail::msvc_dcas_x86_64::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 840 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::msvc_dcas_x86_64::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 840–856

```
842 Ветка препроцессора — #if defined(__AVX__)
843   Если (BOOST_LIKELY(order != memory_order_seq_cst && (((uintptr_t)&storage) & 15u) == 0u))
845     Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
846     Объявляет — __m128i value;
847     Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&value, &v, sizeof(value))
848     Вызывает _mm_store_si128(const_cast< __m128i* >(reinterpret_cast< volatile __m128i* >(&storage)), value)
849     Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
850     Завершает вызов без значения
854 Объявляет — storage_type value = const_cast< storage_type& >(storage);
855 Цикл с условием — while (!BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE128(&storage, v, &value))
```

<a id="sym-1620469"></a>

## boost::atomics::detail::msvc_dcas_x86_64::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 858 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::msvc_dcas_x86_64::load(storage_type const volatile & storage,memory_order)
```

AST · строки 858–874

```
860 Объявляет — storage_type value;
861 Ветка препроцессора — #if defined(__AVX__)
862   Если (BOOST_LIKELY((((uintptr_t)&storage) & 15u) == 0u))
864     Объявляет — __m128i v = _mm_load_si128(const_cast< const __m128i* >(reinterpret_cast< const volatile __m128i* >(&storage)));
865     Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(&value, &v, sizeof(value))
866     Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
867     Возвращает value
871 Записывает в value значение storage_type()
872 Вызывает BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE128(&storage, value, &value)
873 Возвращает value
```

<a id="sym-1620470"></a>

## boost::atomics::detail::msvc_dcas_x86_64::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 876 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::msvc_dcas_x86_64::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 876–880

```
879 Возвращает !!BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE128(&storage, desired, &expected)
```

<a id="sym-1620471"></a>

## boost::atomics::detail::msvc_dcas_x86_64::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_arch_ops_msvc_x86.hpp, строка 882 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::msvc_dcas_x86_64::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 882–886

```
885 Возвращает compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620472"></a>

## boost::atomics::detail::core_operations_emulated::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 69 · function

```
void boost::atomics::detail::core_operations_emulated::store(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 69–74

```
71 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
72 Объявляет — scoped_lock lock(&storage);
73 Записывает в const_cast< storage_type& >(storage) значение v
```

<a id="sym-1620473"></a>

## boost::atomics::detail::core_operations_emulated::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 76 · function

```
storage_type boost::atomics::detail::core_operations_emulated::load(storage_type const volatile & storage,memory_order)
```

AST · строки 76–81

```
78 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
79 Объявляет — scoped_lock lock(&storage);
80 Возвращает const_cast< storage_type const& >(storage)
```

<a id="sym-1620474"></a>

## boost::atomics::detail::core_operations_emulated::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 83 · function

```
storage_type boost::atomics::detail::core_operations_emulated::fetch_add(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 83–91

```
85 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
86 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
87 Объявляет — scoped_lock lock(&storage);
88 Объявляет — storage_type old_val = s;
89 Обновляет s операцией += с v
90 Возвращает old_val
```

<a id="sym-1620475"></a>

## boost::atomics::detail::core_operations_emulated::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 93 · function

```
storage_type boost::atomics::detail::core_operations_emulated::fetch_sub(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 93–101

```
95 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
96 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
97 Объявляет — scoped_lock lock(&storage);
98 Объявляет — storage_type old_val = s;
99 Обновляет s операцией -= с v
100 Возвращает old_val
```

<a id="sym-1620476"></a>

## boost::atomics::detail::core_operations_emulated::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 103 · function

```
storage_type boost::atomics::detail::core_operations_emulated::exchange(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 103–111

```
105 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
106 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
107 Объявляет — scoped_lock lock(&storage);
108 Объявляет — storage_type old_val = s;
109 Записывает в s значение v
110 Возвращает old_val
```

<a id="sym-1620477"></a>

## boost::atomics::detail::core_operations_emulated::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 113 · function

```
bool boost::atomics::detail::core_operations_emulated::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

AST · строки 113–126

```
116 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
117 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
118 Объявляет — scoped_lock lock(&storage);
119 Объявляет — storage_type old_val = s;
120 Объявляет — const bool res = old_val == expected;
121 Если (res)
122   Записывает в s значение desired
123 Записывает в expected значение old_val
125 Возвращает res
```

<a id="sym-1620478"></a>

## boost::atomics::detail::core_operations_emulated::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 128 · function

```
bool boost::atomics::detail::core_operations_emulated::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

AST · строки 128–143

```
133 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
134 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
135 Объявляет — scoped_lock lock(&storage);
136 Объявляет — storage_type old_val = s;
137 Объявляет — const bool res = old_val == expected;
138 Если (res)
139   Записывает в s значение desired
140 Записывает в expected значение old_val
142 Возвращает res
```

<a id="sym-1620479"></a>

## boost::atomics::detail::core_operations_emulated::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 145 · function

```
storage_type boost::atomics::detail::core_operations_emulated::fetch_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 145–153

```
147 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
148 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
149 Объявляет — scoped_lock lock(&storage);
150 Объявляет — storage_type old_val = s;
151 Обновляет s операцией &= с v
152 Возвращает old_val
```

<a id="sym-1620480"></a>

## boost::atomics::detail::core_operations_emulated::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 155 · function

```
storage_type boost::atomics::detail::core_operations_emulated::fetch_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 155–163

```
157 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
158 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
159 Объявляет — scoped_lock lock(&storage);
160 Объявляет — storage_type old_val = s;
161 Обновляет s операцией |= с v
162 Возвращает old_val
```

<a id="sym-1620481"></a>

## boost::atomics::detail::core_operations_emulated::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 165 · function

```
storage_type boost::atomics::detail::core_operations_emulated::fetch_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 165–173

```
167 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
168 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
169 Объявляет — scoped_lock lock(&storage);
170 Объявляет — storage_type old_val = s;
171 Обновляет s операцией ^= с v
172 Возвращает old_val
```

<a id="sym-1620482"></a>

## boost::atomics::detail::core_operations_emulated::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 175 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations_emulated::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 175–179

```
177 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
178 Возвращает !!exchange(storage, (storage_type)1, order)
```

<a id="sym-1620483"></a>

## boost::atomics::detail::core_operations_emulated::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_operations_emulated.hpp, строка 181 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_emulated::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 181–185

```
183 Операция — static_assert(!is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
184 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620484"></a>

## boost::atomics::detail::core_operations_cas_based::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_cas_based.hpp, строка 37 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_cas_based::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 37–43

```
39 Объявляет — storage_type old_val;
40 Вызывает atomics::detail::non_atomic_load(storage, old_val)
41 Цикл с условием — while (!Base::compare_exchange_weak(storage, old_val, old_val + v, order, memory_order_relaxed))
42 Возвращает old_val
```

<a id="sym-1620485"></a>

## boost::atomics::detail::core_operations_cas_based::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_cas_based.hpp, строка 45 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_cas_based::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 45–51

```
47 Объявляет — storage_type old_val;
48 Вызывает atomics::detail::non_atomic_load(storage, old_val)
49 Цикл с условием — while (!Base::compare_exchange_weak(storage, old_val, old_val - v, order, memory_order_relaxed))
50 Возвращает old_val
```

<a id="sym-1620486"></a>

## boost::atomics::detail::core_operations_cas_based::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_cas_based.hpp, строка 53 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_cas_based::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 53–59

```
55 Объявляет — storage_type old_val;
56 Вызывает atomics::detail::non_atomic_load(storage, old_val)
57 Цикл с условием — while (!Base::compare_exchange_weak(storage, old_val, old_val & v, order, memory_order_relaxed))
58 Возвращает old_val
```

<a id="sym-1620487"></a>

## boost::atomics::detail::core_operations_cas_based::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_cas_based.hpp, строка 61 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_cas_based::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 61–67

```
63 Объявляет — storage_type old_val;
64 Вызывает atomics::detail::non_atomic_load(storage, old_val)
65 Цикл с условием — while (!Base::compare_exchange_weak(storage, old_val, old_val | v, order, memory_order_relaxed))
66 Возвращает old_val
```

<a id="sym-1620488"></a>

## boost::atomics::detail::core_operations_cas_based::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_cas_based.hpp, строка 69 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_cas_based::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 69–75

```
71 Объявляет — storage_type old_val;
72 Вызывает atomics::detail::non_atomic_load(storage, old_val)
73 Цикл с условием — while (!Base::compare_exchange_weak(storage, old_val, old_val ^ v, order, memory_order_relaxed))
74 Возвращает old_val
```

<a id="sym-1620489"></a>

## boost::atomics::detail::core_operations_cas_based::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_cas_based.hpp, строка 77 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations_cas_based::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 77–80

```
79 Возвращает !!Base::exchange(storage, (storage_type)1, order)
```

<a id="sym-1620490"></a>

## boost::atomics::detail::core_operations_cas_based::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_cas_based.hpp, строка 82 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_cas_based::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 82–85

```
84 Вызывает Base::store(storage, (storage_type)0, order)
```

<a id="sym-1620491"></a>

## boost::atomics::detail::core_operations_gcc_atomic::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 67 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_gcc_atomic::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 67–78

```
69 Ветка препроцессора — #if defined(BOOST_GCC) && BOOST_GCC < 100100 && (defined(__x86_64__) || defined(__i386__))
71   Если (order != memory_order_seq_cst)
72     Вызывает __atomic_store_n(&storage, v, atomics::detail::convert_memory_order_to_gcc(order))
73   Иначе
74     Вызывает __atomic_exchange_n(&storage, v, __ATOMIC_SEQ_CST)
75   Ветка препроцессора — #else
76     Вызывает __atomic_store_n(&storage, v, atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1620492"></a>

## boost::atomics::detail::core_operations_gcc_atomic::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 80 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_atomic::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 80–91

```
82 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_AARCH64_HAS_RCPC) && !((defined(BOOST_GCC) && BOOST_GCC >= 130100) || (defined(BOOST_CLANG) && BOOST_CLANG_VERSION >= 160000))
86   Операция — typedef atomics::detail::core_arch_operations< storage_size, is_signed, is_interprocess > core_arch_operations;
87   Возвращает core_arch_operations::load(storage, order)
88   Ветка препроцессора — #else
89     Возвращает __atomic_load_n(&storage, atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1620493"></a>

## boost::atomics::detail::core_operations_gcc_atomic::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 93 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_atomic::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 93–96

```
95 Возвращает __atomic_fetch_add(&storage, v, atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1620494"></a>

## boost::atomics::detail::core_operations_gcc_atomic::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 98 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_atomic::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 98–101

```
100 Возвращает __atomic_fetch_sub(&storage, v, atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1620495"></a>

## boost::atomics::detail::core_operations_gcc_atomic::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 103 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_atomic::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 103–106

```
105 Возвращает __atomic_exchange_n(&storage, v, atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1620496"></a>

## boost::atomics::detail::core_operations_gcc_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 108 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations_gcc_atomic::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 108–117

```
111 Возвращает __atomic_compare_exchange_n ( &storage, &expected, desired, false, atomics::detail::convert_memory_order_to_gcc(success_order), atomics::detail::convert_memory_order_to_gcc(failure_order) )
```

<a id="sym-1620497"></a>

## boost::atomics::detail::core_operations_gcc_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 119 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations_gcc_atomic::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 119–128

```
122 Возвращает __atomic_compare_exchange_n ( &storage, &expected, desired, true, atomics::detail::convert_memory_order_to_gcc(success_order), atomics::detail::convert_memory_order_to_gcc(failure_order) )
```

<a id="sym-1620498"></a>

## boost::atomics::detail::core_operations_gcc_atomic::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 130 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_atomic::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 130–133

```
132 Возвращает __atomic_fetch_and(&storage, v, atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1620499"></a>

## boost::atomics::detail::core_operations_gcc_atomic::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 135 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_atomic::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 135–138

```
137 Возвращает __atomic_fetch_or(&storage, v, atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1620500"></a>

## boost::atomics::detail::core_operations_gcc_atomic::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 140 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_atomic::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 140–143

```
142 Возвращает __atomic_fetch_xor(&storage, v, atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1620501"></a>

## boost::atomics::detail::core_operations_gcc_atomic::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 145 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations_gcc_atomic::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 145–148

```
147 Возвращает __atomic_test_and_set(&storage, atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1620502"></a>

## boost::atomics::detail::core_operations_gcc_atomic::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_atomic.hpp, строка 150 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_gcc_atomic::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 150–153

```
152 Вызывает __atomic_clear(const_cast< storage_type* >(&storage), atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1620503"></a>

## boost::atomics::detail::core_operations_gcc_sync_base::fence_before_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 42 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_gcc_sync_base::fence_before_store(memory_order order)
```

Границы Ctags · строки 42–46

```
44 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
45   Вызывает __sync_synchronize()
```

<a id="sym-1620504"></a>

## boost::atomics::detail::core_operations_gcc_sync_base::fence_after_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 48 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_gcc_sync_base::fence_after_store(memory_order order)
```

Границы Ctags · строки 48–52

```
50 Если (order == memory_order_seq_cst)
51   Вызывает __sync_synchronize()
```

<a id="sym-1620505"></a>

## boost::atomics::detail::core_operations_gcc_sync_base::fence_after_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 54 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_gcc_sync_base::fence_after_load(memory_order order)
```

Границы Ctags · строки 54–58

```
56 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_acquire) | static_cast< unsigned int >(memory_order_consume))) != 0u)
57   Вызывает __sync_synchronize()
```

<a id="sym-1620506"></a>

## boost::atomics::detail::core_operations_gcc_sync::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 78 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_gcc_sync::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 78–81

```
80 Вызывает store(storage, v, order, plain_stores_loads_are_atomic())
```

<a id="sym-1620507"></a>

## boost::atomics::detail::core_operations_gcc_sync::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 83 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_gcc_sync::store(storage_type volatile & storage,storage_type v,memory_order order,atomics::detail::true_type)
```

Границы Ctags · строки 83–88

```
85 Вызывает fence_before_store(order)
86 Записывает в storage значение v
87 Вызывает fence_after_store(order)
```

<a id="sym-1620508"></a>

## boost::atomics::detail::core_operations_gcc_sync::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 90 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_gcc_sync::store(storage_type volatile & storage,storage_type v,memory_order order,atomics::detail::false_type)
```

Передаёт управление exchange с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 90–93

```
92 Вызывает exchange(storage, v, order)
```

<a id="sym-1620509"></a>

## boost::atomics::detail::core_operations_gcc_sync::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 95 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_sync::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 95–98

```
97 Возвращает load(storage, order, plain_stores_loads_are_atomic())
```

<a id="sym-1620510"></a>

## boost::atomics::detail::core_operations_gcc_sync::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 100 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_sync::load(storage_type const volatile & storage,memory_order order,atomics::detail::true_type)
```

AST · строки 100–105

```
102 Объявляет — storage_type v = storage;
103 Вызывает fence_after_load(order)
104 Возвращает v
```

<a id="sym-1620511"></a>

## boost::atomics::detail::core_operations_gcc_sync::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 107 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_sync::load(storage_type const volatile & storage,memory_order,atomics::detail::false_type)
```

AST · строки 107–114

```
110 Объявляет — storage_type expected = storage_type();
111 Объявляет — storage_type desired = expected;
113 Возвращает __sync_val_compare_and_swap(const_cast< storage_type volatile* >(&storage), expected, desired)
```

<a id="sym-1620512"></a>

## boost::atomics::detail::core_operations_gcc_sync::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 116 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_sync::fetch_add(storage_type volatile & storage,storage_type v,memory_order)
```

Возвращает результат __sync_fetch_and_add с аргументами &storage, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает __sync_fetch_and_add(&storage, v)
```

<a id="sym-1620513"></a>

## boost::atomics::detail::core_operations_gcc_sync::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 121 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_sync::fetch_sub(storage_type volatile & storage,storage_type v,memory_order)
```

Возвращает результат __sync_fetch_and_sub с аргументами &storage, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает __sync_fetch_and_sub(&storage, v)
```

<a id="sym-1620514"></a>

## boost::atomics::detail::core_operations_gcc_sync::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 126 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_sync::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 126–134

```
131 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
132   Вызывает __sync_synchronize()
133 Возвращает __sync_lock_test_and_set(&storage, v)
```

<a id="sym-1620515"></a>

## boost::atomics::detail::core_operations_gcc_sync::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 136 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations_gcc_sync::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 136–151

```
139 Объявляет — storage_type expected2 = expected;
140 Объявляет — storage_type old_val = __sync_val_compare_and_swap(&storage, expected2, desired);
142 Если (old_val == expected2)
144   Возвращает true
146 Иначе
148   Записывает в expected значение old_val
149   Возвращает false
```

<a id="sym-1620516"></a>

## boost::atomics::detail::core_operations_gcc_sync::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 153 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations_gcc_sync::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 153–157

```
156 Возвращает compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620517"></a>

## boost::atomics::detail::core_operations_gcc_sync::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 159 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_sync::fetch_and(storage_type volatile & storage,storage_type v,memory_order)
```

Возвращает результат __sync_fetch_and_and с аргументами &storage, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает __sync_fetch_and_and(&storage, v)
```

<a id="sym-1620518"></a>

## boost::atomics::detail::core_operations_gcc_sync::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 164 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_sync::fetch_or(storage_type volatile & storage,storage_type v,memory_order)
```

Возвращает результат __sync_fetch_and_or с аргументами &storage, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает __sync_fetch_and_or(&storage, v)
```

<a id="sym-1620519"></a>

## boost::atomics::detail::core_operations_gcc_sync::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 169 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_gcc_sync::fetch_xor(storage_type volatile & storage,storage_type v,memory_order)
```

Возвращает результат __sync_fetch_and_xor с аргументами &storage, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает __sync_fetch_and_xor(&storage, v)
```

<a id="sym-1620520"></a>

## boost::atomics::detail::core_operations_gcc_sync::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 174 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations_gcc_sync::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 174–179

```
176 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
177   Вызывает __sync_synchronize()
178 Возвращает !!__sync_lock_test_and_set(&storage, 1)
```

<a id="sym-1620521"></a>

## boost::atomics::detail::core_operations_gcc_sync::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_gcc_sync.hpp, строка 181 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_gcc_sync::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 181–186

```
183 Вызывает __sync_lock_release(&storage)
184 Если (order == memory_order_seq_cst)
185   Вызывает __sync_synchronize()
```

<a id="sym-1620522"></a>

## boost::atomics::detail::linux_arm_cas_base::fence_before_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_linux_arm.hpp, строка 68 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::linux_arm_cas_base::fence_before_store(memory_order order)
```

Границы Ctags · строки 68–72

```
70 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
71   Вызывает fence_operations::hardware_full_fence()
```

<a id="sym-1620523"></a>

## boost::atomics::detail::linux_arm_cas_base::fence_after_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_linux_arm.hpp, строка 74 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::linux_arm_cas_base::fence_after_store(memory_order order)
```

Границы Ctags · строки 74–78

```
76 Если (order == memory_order_seq_cst)
77   Вызывает fence_operations::hardware_full_fence()
```

<a id="sym-1620524"></a>

## boost::atomics::detail::linux_arm_cas_base::fence_after_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_linux_arm.hpp, строка 80 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::linux_arm_cas_base::fence_after_load(memory_order order)
```

Границы Ctags · строки 80–84

```
82 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
83   Вызывает fence_operations::hardware_full_fence()
```

<a id="sym-1620525"></a>

## boost::atomics::detail::linux_arm_cas::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_linux_arm.hpp, строка 98 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::linux_arm_cas::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 98–103

```
100 Вызывает fence_before_store(order)
101 Записывает в storage значение v
102 Вызывает fence_after_store(order)
```

<a id="sym-1620526"></a>

## boost::atomics::detail::linux_arm_cas::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_linux_arm.hpp, строка 105 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::linux_arm_cas::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 105–110

```
107 Объявляет — storage_type v = storage;
108 Вызывает fence_after_load(order)
109 Возвращает v
```

<a id="sym-1620527"></a>

## boost::atomics::detail::linux_arm_cas::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_linux_arm.hpp, строка 112 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::linux_arm_cas::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 112–126

```
115 Цикл с условием — while (true)
117   Объявляет — storage_type tmp = expected;
118   Если (compare_exchange_weak(storage, tmp, desired, success_order, failure_order))
119     Возвращает true
120   Если (tmp != expected)
122     Записывает в expected значение tmp
123     Возвращает false
```

<a id="sym-1620528"></a>

## boost::atomics::detail::linux_arm_cas::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_linux_arm.hpp, строка 128 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::linux_arm_cas::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order,memory_order)
```

Границы Ctags · строки 128–142

```
131 Операция — typedef storage_type (*kernel_cmpxchg32_t)(storage_type oldval, storage_type newval, volatile storage_type* ptr);
133 Если (((kernel_cmpxchg32_t)0xffff0fc0)(expected, desired, &storage) == 0)
135   Возвращает true
137 Иначе
139   Записывает в expected значение storage
140   Возвращает false
```

<a id="sym-1620529"></a>

## boost::atomics::detail::core_operations_windows_base::fence_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 50 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_windows_base::fence_before(memory_order)
```

Передаёт управление BOOST_ATOMIC_DETAIL_COMPILER_BARRIER без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 50–53

```
52 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1620530"></a>

## boost::atomics::detail::core_operations_windows_base::fence_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 55 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_windows_base::fence_after(memory_order)
```

Передаёт управление BOOST_ATOMIC_DETAIL_COMPILER_BARRIER без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 55–58

```
57 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1620531"></a>

## boost::atomics::detail::core_operations_windows::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 72 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_windows::store(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление Derived::exchange с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 72–75

```
74 Вызывает Derived::exchange(storage, v, order)
```

<a id="sym-1620532"></a>

## boost::atomics::detail::core_operations_windows::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 77 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_windows::load(storage_type const volatile & storage,memory_order order)
```

AST · строки 77–80

```
79 Возвращает Derived::fetch_add(const_cast< storage_type volatile& >(storage), (storage_type)0, order)
```

<a id="sym-1620533"></a>

## boost::atomics::detail::core_operations_windows::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 82 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations_windows::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 82–86

```
84 Операция — typedef typename boost::atomics::detail::make_signed< storage_type >::type signed_storage_type;
85 Возвращает Derived::fetch_add(storage, static_cast< storage_type >(-static_cast< signed_storage_type >(v)), order)
```

<a id="sym-1620534"></a>

## boost::atomics::detail::core_operations_windows::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 88 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations_windows::compare_exchange_weak(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Возвращает результат Derived::compare_exchange_strong с аргументами storage, expected, desired, success_order, failure_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88–92

```
91 Возвращает Derived::compare_exchange_strong(storage, expected, desired, success_order, failure_order)
```

<a id="sym-1620535"></a>

## boost::atomics::detail::core_operations_windows::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 94 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations_windows::test_and_set(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 94–97

```
96 Возвращает !!Derived::exchange(storage, (storage_type)1, order)
```

<a id="sym-1620536"></a>

## boost::atomics::detail::core_operations_windows::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 99 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_operations_windows::clear(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 99–102

```
101 Вызывает store(storage, (storage_type)0, order)
```

<a id="sym-1620537"></a>

## boost::atomics::detail::core_operations::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 112 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 112–118

```
114 Вызывает base_type::fence_before(order)
115 Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE_ADD(&storage, v))
116 Вызывает base_type::fence_after(order)
117 Возвращает v
```

<a id="sym-1620538"></a>

## boost::atomics::detail::core_operations::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 120 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations::exchange(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 120–126

```
122 Вызывает base_type::fence_before(order)
123 Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_EXCHANGE(&storage, v))
124 Вызывает base_type::fence_after(order)
125 Возвращает v
```

<a id="sym-1620539"></a>

## boost::atomics::detail::core_operations::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 128 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::core_operations::compare_exchange_strong(storage_type volatile & storage,storage_type & expected,storage_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 128–138

```
131 Объявляет — storage_type previous = expected;
132 Вызывает base_type::fence_before(success_order)
133 Объявляет — storage_type old_val = static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_COMPARE_EXCHANGE(&storage, desired, previous));
134 Записывает в expected значение old_val
136 Вызывает base_type::fence_after(success_order)
137 Возвращает (previous == old_val)
```

<a id="sym-1620540"></a>

## boost::atomics::detail::core_operations::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 140 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations::fetch_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 140–152

```
142 Ветка препроцессора — #if defined(BOOST_ATOMIC_INTERLOCKED_AND)
143   Вызывает base_type::fence_before(order)
144   Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_AND(&storage, v))
145   Вызывает base_type::fence_after(order)
146   Возвращает v
147   Ветка препроцессора — #else
148     Объявляет — storage_type res = storage;
149     Цикл с условием — while (!compare_exchange_strong(storage, res, res & v, order, memory_order_relaxed))
150     Возвращает res
```

<a id="sym-1620541"></a>

## boost::atomics::detail::core_operations::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 154 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations::fetch_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 154–166

```
156 Ветка препроцессора — #if defined(BOOST_ATOMIC_INTERLOCKED_OR)
157   Вызывает base_type::fence_before(order)
158   Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_OR(&storage, v))
159   Вызывает base_type::fence_after(order)
160   Возвращает v
161   Ветка препроцессора — #else
162     Объявляет — storage_type res = storage;
163     Цикл с условием — while (!compare_exchange_strong(storage, res, res | v, order, memory_order_relaxed))
164     Возвращает res
```

<a id="sym-1620542"></a>

## boost::atomics::detail::core_operations::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/core_ops_windows.hpp, строка 168 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::core_operations::fetch_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 168–180

```
170 Ветка препроцессора — #if defined(BOOST_ATOMIC_INTERLOCKED_XOR)
171   Вызывает base_type::fence_before(order)
172   Записывает в v значение static_cast< storage_type >(BOOST_ATOMIC_INTERLOCKED_XOR(&storage, v))
173   Вызывает base_type::fence_after(order)
174   Возвращает v
175   Ветка препроцессора — #else
176     Объявляет — storage_type res = storage;
177     Цикл с условием — while (!compare_exchange_strong(storage, res, res ^ v, order, memory_order_relaxed))
178     Возвращает res
```

<a id="sym-1620543"></a>

## boost::atomics::detail::extending_cas_based_arithmetic::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extending_cas_based_arithmetic.hpp, строка 39 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extending_cas_based_arithmetic::fetch_add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 39–50

```
41 Объявляет — storage_type old_val;
42 Вызывает atomics::detail::non_atomic_load(storage, old_val)
43 Объявляет — storage_type new_val;
44 Тело цикла — do
46   Записывает в new_val значение atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(old_val + v))
44 Условие продолжения — (!Base::compare_exchange_weak(storage, old_val, new_val, order, memory_order_relaxed))
49 Возвращает old_val
```

<a id="sym-1620544"></a>

## boost::atomics::detail::extending_cas_based_arithmetic::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extending_cas_based_arithmetic.hpp, строка 52 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extending_cas_based_arithmetic::fetch_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 52–63

```
54 Объявляет — storage_type old_val;
55 Вызывает atomics::detail::non_atomic_load(storage, old_val)
56 Объявляет — storage_type new_val;
57 Тело цикла — do
59   Записывает в new_val значение atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(old_val - v))
57 Условие продолжения — (!Base::compare_exchange_weak(storage, old_val, new_val, order, memory_order_relaxed))
62 Возвращает old_val
```

<a id="sym-1620545"></a>

## boost::atomics::detail::extra_fp_operations_emulated::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_emulated.hpp, строка 42 · function

```
value_type boost::atomics::detail::extra_fp_operations_emulated::fetch_negate(storage_type volatile & storage,memory_order)
```

AST · строки 42–51

```
44 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
45 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
46 Объявляет — scoped_lock lock(&storage);
47 Объявляет — value_type old_val = atomics::detail::bitwise_fp_cast< value_type >(s);
48 Объявляет — value_type new_val = -old_val;
49 Записывает в s значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
50 Возвращает old_val
```

<a id="sym-1620546"></a>

## boost::atomics::detail::extra_fp_operations_emulated::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_emulated.hpp, строка 53 · function

```
value_type boost::atomics::detail::extra_fp_operations_emulated::negate(storage_type volatile & storage,memory_order)
```

AST · строки 53–62

```
55 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
56 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
57 Объявляет — scoped_lock lock(&storage);
58 Объявляет — value_type old_val = atomics::detail::bitwise_fp_cast< value_type >(s);
59 Объявляет — value_type new_val = -old_val;
60 Записывает в s значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
61 Возвращает new_val
```

<a id="sym-1620547"></a>

## boost::atomics::detail::extra_fp_operations_emulated::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_emulated.hpp, строка 64 · function

```
value_type boost::atomics::detail::extra_fp_operations_emulated::add(storage_type volatile & storage,value_type v,memory_order)
```

AST · строки 64–73

```
66 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
67 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
68 Объявляет — scoped_lock lock(&storage);
69 Объявляет — value_type old_val = atomics::detail::bitwise_fp_cast< value_type >(s);
70 Объявляет — value_type new_val = old_val + v;
71 Записывает в s значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
72 Возвращает new_val
```

<a id="sym-1620548"></a>

## boost::atomics::detail::extra_fp_operations_emulated::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_emulated.hpp, строка 75 · function

```
value_type boost::atomics::detail::extra_fp_operations_emulated::sub(storage_type volatile & storage,value_type v,memory_order)
```

AST · строки 75–84

```
77 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
78 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
79 Объявляет — scoped_lock lock(&storage);
80 Объявляет — value_type old_val = atomics::detail::bitwise_fp_cast< value_type >(s);
81 Объявляет — value_type new_val = old_val - v;
82 Записывает в s значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
83 Возвращает new_val
```

<a id="sym-1620549"></a>

## boost::atomics::detail::extra_fp_operations_emulated::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_emulated.hpp, строка 86 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_fp_operations_emulated::opaque_negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 86–90

```
88 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
89 Вызывает fetch_negate(storage, order)
```

<a id="sym-1620550"></a>

## boost::atomics::detail::extra_fp_operations_emulated::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_emulated.hpp, строка 92 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_fp_operations_emulated::opaque_add(storage_type volatile & storage,value_type v,memory_order order)
```

Границы Ctags · строки 92–96

```
94 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
95 Вызывает base_type::fetch_add(storage, v, order)
```

<a id="sym-1620551"></a>

## boost::atomics::detail::extra_fp_operations_emulated::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_emulated.hpp, строка 98 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_fp_operations_emulated::opaque_sub(storage_type volatile & storage,value_type v,memory_order order)
```

Границы Ctags · строки 98–102

```
100 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
101 Вызывает base_type::fetch_sub(storage, v, order)
```

<a id="sym-1620552"></a>

## boost::atomics::detail::extra_fp_negate_generic::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_generic.hpp, строка 57 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::extra_fp_negate_generic::fetch_negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 57–70

```
59 Объявляет — storage_type old_storage, new_storage;
60 Объявляет — value_type old_val, new_val;
61 Вызывает atomics::detail::non_atomic_load(storage, old_storage)
62 Тело цикла — do
64   Записывает в old_val значение atomics::detail::bitwise_fp_cast< value_type >(old_storage)
65   Записывает в new_val значение -old_val
66   Записывает в new_storage значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
62 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_storage, new_storage, order, memory_order_relaxed))
69 Возвращает old_val
```

<a id="sym-1620553"></a>

## boost::atomics::detail::extra_fp_negate_generic::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_generic.hpp, строка 72 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::extra_fp_negate_generic::negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 72–85

```
74 Объявляет — storage_type old_storage, new_storage;
75 Объявляет — value_type old_val, new_val;
76 Вызывает atomics::detail::non_atomic_load(storage, old_storage)
77 Тело цикла — do
79   Записывает в old_val значение atomics::detail::bitwise_fp_cast< value_type >(old_storage)
80   Записывает в new_val значение -old_val
81   Записывает в new_storage значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
77 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_storage, new_storage, order, memory_order_relaxed))
84 Возвращает new_val
```

<a id="sym-1620554"></a>

## boost::atomics::detail::extra_fp_negate_generic::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_generic.hpp, строка 87 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_fp_negate_generic::opaque_negate(storage_type volatile & storage,memory_order order)
```

Передаёт управление fetch_negate с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 87–90

```
89 Вызывает fetch_negate(storage, order)
```

<a id="sym-1620555"></a>

## boost::atomics::detail::extra_fp_negate_generic::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_generic.hpp, строка 107 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::extra_fp_negate_generic::fetch_negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 107–110

```
109 Возвращает atomics::detail::bitwise_fp_cast< value_type >(base_type::fetch_xor(storage, sign_mask, order))
```

<a id="sym-1620556"></a>

## boost::atomics::detail::extra_fp_negate_generic::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_generic.hpp, строка 112 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::extra_fp_negate_generic::negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 112–115

```
114 Возвращает atomics::detail::bitwise_fp_cast< value_type >(base_type::bitwise_xor(storage, sign_mask, order))
```

<a id="sym-1620557"></a>

## boost::atomics::detail::extra_fp_negate_generic::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_generic.hpp, строка 117 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_fp_negate_generic::opaque_negate(storage_type volatile & storage,memory_order order)
```

Передаёт управление base_type::opaque_xor с аргументами storage, sign_mask, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 117–120

```
119 Вызывает base_type::opaque_xor(storage, sign_mask, order)
```

<a id="sym-1620558"></a>

## boost::atomics::detail::extra_fp_operations_generic::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_generic.hpp, строка 134 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::extra_fp_operations_generic::add(storage_type volatile & storage,value_type v,memory_order order)
```

Границы Ctags · строки 134–147

```
136 Объявляет — storage_type old_storage, new_storage;
137 Объявляет — value_type old_val, new_val;
138 Вызывает atomics::detail::non_atomic_load(storage, old_storage)
139 Тело цикла — do
141   Записывает в old_val значение atomics::detail::bitwise_fp_cast< value_type >(old_storage)
142   Записывает в new_val значение old_val + v
143   Записывает в new_storage значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
139 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_storage, new_storage, order, memory_order_relaxed))
146 Возвращает new_val
```

<a id="sym-1620559"></a>

## boost::atomics::detail::extra_fp_operations_generic::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_generic.hpp, строка 149 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::extra_fp_operations_generic::sub(storage_type volatile & storage,value_type v,memory_order order)
```

Границы Ctags · строки 149–162

```
151 Объявляет — storage_type old_storage, new_storage;
152 Объявляет — value_type old_val, new_val;
153 Вызывает atomics::detail::non_atomic_load(storage, old_storage)
154 Тело цикла — do
156   Записывает в old_val значение atomics::detail::bitwise_fp_cast< value_type >(old_storage)
157   Записывает в new_val значение old_val - v
158   Записывает в new_storage значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
154 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_storage, new_storage, order, memory_order_relaxed))
161 Возвращает new_val
```

<a id="sym-1620560"></a>

## boost::atomics::detail::extra_fp_operations_generic::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_generic.hpp, строка 164 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_fp_operations_generic::opaque_add(storage_type volatile & storage,value_type v,memory_order order)
```

Передаёт управление base_type::fetch_add с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 164–167

```
166 Вызывает base_type::fetch_add(storage, v, order)
```

<a id="sym-1620561"></a>

## boost::atomics::detail::extra_fp_operations_generic::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_fp_ops_generic.hpp, строка 169 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_fp_operations_generic::opaque_sub(storage_type volatile & storage,value_type v,memory_order order)
```

Передаёт управление base_type::fetch_sub с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 169–172

```
171 Вызывает base_type::fetch_sub(storage, v, order)
```

<a id="sym-1620562"></a>

## boost::atomics::detail::extra_operations_emulated::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 41 · function

```
storage_type boost::atomics::detail::extra_operations_emulated::fetch_negate(storage_type volatile & storage,memory_order)
```

AST · строки 41–49

```
43 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
44 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
45 Объявляет — scoped_lock lock(&storage);
46 Объявляет — storage_type old_val = s;
47 Записывает в s значение static_cast< storage_type >(-old_val)
48 Возвращает old_val
```

<a id="sym-1620563"></a>

## boost::atomics::detail::extra_operations_emulated::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 51 · function

```
storage_type boost::atomics::detail::extra_operations_emulated::negate(storage_type volatile & storage,memory_order)
```

AST · строки 51–59

```
53 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
54 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
55 Объявляет — scoped_lock lock(&storage);
56 Объявляет — storage_type new_val = static_cast< storage_type >(-s);
57 Записывает в s значение new_val
58 Возвращает new_val
```

<a id="sym-1620564"></a>

## boost::atomics::detail::extra_operations_emulated::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 61 · function

```
storage_type boost::atomics::detail::extra_operations_emulated::add(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 61–70

```
63 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
64 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
65 Объявляет — scoped_lock lock(&storage);
66 Объявляет — storage_type new_val = s;
67 Обновляет new_val операцией += с v
68 Записывает в s значение new_val
69 Возвращает new_val
```

<a id="sym-1620565"></a>

## boost::atomics::detail::extra_operations_emulated::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 72 · function

```
storage_type boost::atomics::detail::extra_operations_emulated::sub(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 72–81

```
74 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
75 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
76 Объявляет — scoped_lock lock(&storage);
77 Объявляет — storage_type new_val = s;
78 Обновляет new_val операцией -= с v
79 Записывает в s значение new_val
80 Возвращает new_val
```

<a id="sym-1620566"></a>

## boost::atomics::detail::extra_operations_emulated::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 83 · function

```
storage_type boost::atomics::detail::extra_operations_emulated::bitwise_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 83–92

```
85 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
86 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
87 Объявляет — scoped_lock lock(&storage);
88 Объявляет — storage_type new_val = s;
89 Обновляет new_val операцией &= с v
90 Записывает в s значение new_val
91 Возвращает new_val
```

<a id="sym-1620567"></a>

## boost::atomics::detail::extra_operations_emulated::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 94 · function

```
storage_type boost::atomics::detail::extra_operations_emulated::bitwise_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 94–103

```
96 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
97 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
98 Объявляет — scoped_lock lock(&storage);
99 Объявляет — storage_type new_val = s;
100 Обновляет new_val операцией |= с v
101 Записывает в s значение new_val
102 Возвращает new_val
```

<a id="sym-1620568"></a>

## boost::atomics::detail::extra_operations_emulated::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 105 · function

```
storage_type boost::atomics::detail::extra_operations_emulated::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 105–114

```
107 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
108 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
109 Объявляет — scoped_lock lock(&storage);
110 Объявляет — storage_type new_val = s;
111 Обновляет new_val операцией ^= с v
112 Записывает в s значение new_val
113 Возвращает new_val
```

<a id="sym-1620569"></a>

## boost::atomics::detail::extra_operations_emulated::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 116 · function

```
storage_type boost::atomics::detail::extra_operations_emulated::fetch_complement(storage_type volatile & storage,memory_order)
```

AST · строки 116–124

```
118 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
119 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
120 Объявляет — scoped_lock lock(&storage);
121 Объявляет — storage_type old_val = s;
122 Записывает в s значение static_cast< storage_type >(~old_val)
123 Возвращает old_val
```

<a id="sym-1620570"></a>

## boost::atomics::detail::extra_operations_emulated::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 126 · function

```
storage_type boost::atomics::detail::extra_operations_emulated::bitwise_complement(storage_type volatile & storage,memory_order)
```

AST · строки 126–134

```
128 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
129 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
130 Объявляет — scoped_lock lock(&storage);
131 Объявляет — storage_type new_val = static_cast< storage_type >(~s);
132 Записывает в s значение new_val
133 Возвращает new_val
```

<a id="sym-1620571"></a>

## boost::atomics::detail::extra_operations_emulated::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 136 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_emulated::opaque_add(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 136–140

```
138 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
139 Вызывает base_type::fetch_add(storage, v, order)
```

<a id="sym-1620572"></a>

## boost::atomics::detail::extra_operations_emulated::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 142 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_emulated::opaque_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 142–146

```
144 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
145 Вызывает base_type::fetch_sub(storage, v, order)
```

<a id="sym-1620573"></a>

## boost::atomics::detail::extra_operations_emulated::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 148 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_emulated::opaque_negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 148–152

```
150 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
151 Вызывает fetch_negate(storage, order)
```

<a id="sym-1620574"></a>

## boost::atomics::detail::extra_operations_emulated::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 154 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_emulated::opaque_and(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 154–158

```
156 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
157 Вызывает base_type::fetch_and(storage, v, order)
```

<a id="sym-1620575"></a>

## boost::atomics::detail::extra_operations_emulated::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 160 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_emulated::opaque_or(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 160–164

```
162 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
163 Вызывает base_type::fetch_or(storage, v, order)
```

<a id="sym-1620576"></a>

## boost::atomics::detail::extra_operations_emulated::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 166 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_emulated::opaque_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 166–170

```
168 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
169 Вызывает base_type::fetch_xor(storage, v, order)
```

<a id="sym-1620577"></a>

## boost::atomics::detail::extra_operations_emulated::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 172 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_emulated::opaque_complement(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 172–176

```
174 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
175 Вызывает fetch_complement(storage, order)
```

<a id="sym-1620578"></a>

## boost::atomics::detail::extra_operations_emulated::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 178 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_emulated::add_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 178–182

```
180 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
181 Возвращает !!add(storage, v, order)
```

<a id="sym-1620579"></a>

## boost::atomics::detail::extra_operations_emulated::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 184 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_emulated::sub_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 184–188

```
186 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
187 Возвращает !!sub(storage, v, order)
```

<a id="sym-1620580"></a>

## boost::atomics::detail::extra_operations_emulated::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 190 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_emulated::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 190–194

```
192 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
193 Возвращает !!negate(storage, order)
```

<a id="sym-1620581"></a>

## boost::atomics::detail::extra_operations_emulated::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 196 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_emulated::and_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 196–200

```
198 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
199 Возвращает !!bitwise_and(storage, v, order)
```

<a id="sym-1620582"></a>

## boost::atomics::detail::extra_operations_emulated::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 202 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_emulated::or_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 202–206

```
204 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
205 Возвращает !!bitwise_or(storage, v, order)
```

<a id="sym-1620583"></a>

## boost::atomics::detail::extra_operations_emulated::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 208 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_emulated::xor_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 208–212

```
210 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
211 Возвращает !!bitwise_xor(storage, v, order)
```

<a id="sym-1620584"></a>

## boost::atomics::detail::extra_operations_emulated::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 214 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_emulated::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 214–218

```
216 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
217 Возвращает !!bitwise_complement(storage, order)
```

<a id="sym-1620585"></a>

## boost::atomics::detail::extra_operations_emulated::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 220 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_emulated::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 220–226

```
222 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
223 Объявляет — storage_type mask = static_cast< storage_type >(static_cast< storage_type >(1u) << bit_number);
224 Объявляет — storage_type old_val = base_type::fetch_or(storage, mask, order);
225 Возвращает !!(old_val & mask)
```

<a id="sym-1620586"></a>

## boost::atomics::detail::extra_operations_emulated::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 228 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_emulated::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 228–234

```
230 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
231 Объявляет — storage_type mask = static_cast< storage_type >(static_cast< storage_type >(1u) << bit_number);
232 Объявляет — storage_type old_val = base_type::fetch_and(storage, ~mask, order);
233 Возвращает !!(old_val & mask)
```

<a id="sym-1620587"></a>

## boost::atomics::detail::extra_operations_emulated::bit_test_and_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_emulated.hpp, строка 236 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_emulated::bit_test_and_complement(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 236–242

```
238 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
239 Объявляет — storage_type mask = static_cast< storage_type >(static_cast< storage_type >(1u) << bit_number);
240 Объявляет — storage_type old_val = base_type::fetch_xor(storage, mask, order);
241 Возвращает !!(old_val & mask)
```

<a id="sym-1620588"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 46 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_negate(storage_type volatile & storage,memory_order order)
```

Передаёт управление base_type::negate с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 46–49

```
48 Вызывает base_type::negate(storage, order)
```

<a id="sym-1620589"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 51 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_complement(storage_type volatile & storage,memory_order order)
```

Передаёт управление base_type::bitwise_complement с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 51–54

```
53 Вызывает base_type::bitwise_complement(storage, order)
```

<a id="sym-1620590"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 56 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_add(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::add с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 56–59

```
58 Вызывает base_type::add(storage, v, order)
```

<a id="sym-1620591"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 61 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::sub с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 61–64

```
63 Вызывает base_type::sub(storage, v, order)
```

<a id="sym-1620592"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 66 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_and(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::bitwise_and с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 66–69

```
68 Вызывает base_type::bitwise_and(storage, v, order)
```

<a id="sym-1620593"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 71 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_or(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::bitwise_or с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 71–74

```
73 Вызывает base_type::bitwise_or(storage, v, order)
```

<a id="sym-1620594"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 76 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch32_common::opaque_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::bitwise_xor с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 76–79

```
78 Вызывает base_type::bitwise_xor(storage, v, order)
```

<a id="sym-1620595"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 81 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch32_common::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 81–84

```
83 Возвращает !!base_type::negate(storage, order)
```

<a id="sym-1620596"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 86 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch32_common::add_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 86–89

```
88 Возвращает !!base_type::add(storage, v, order)
```

<a id="sym-1620597"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 91 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch32_common::sub_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 91–94

```
93 Возвращает !!base_type::sub(storage, v, order)
```

<a id="sym-1620598"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 96 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch32_common::and_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 96–99

```
98 Возвращает !!base_type::bitwise_and(storage, v, order)
```

<a id="sym-1620599"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 101 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch32_common::or_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 101–104

```
103 Возвращает !!base_type::bitwise_or(storage, v, order)
```

<a id="sym-1620600"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 106 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch32_common::xor_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 106–109

```
108 Возвращает !!base_type::bitwise_xor(storage, v, order)
```

<a id="sym-1620601"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32_common::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 111 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch32_common::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 111–114

```
113 Возвращает !!base_type::bitwise_complement(storage, order)
```

<a id="sym-1620602"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 127 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 127–149

```
129 Объявляет — storage_type original, result;
130 Объявляет — uint32_t tmp;
131 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[original], %[storage]\n\t"\ "rsb %[result], %[original], #0\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
145 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
146 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
148 Возвращает original
```

<a id="sym-1620603"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 151 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 151–173

```
153 Объявляет — storage_type result;
154 Объявляет — uint32_t tmp;
155 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[result], %[storage]\n\t"\ "rsb %[result], #0\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
169 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
170 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
172 Возвращает result
```

<a id="sym-1620604"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 175 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 175–197

```
177 Объявляет — storage_type result;
178 Объявляет — uint32_t tmp;
179 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[result], %[storage]\n\t"\ "add %[result], %[value]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
193 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
194 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
196 Возвращает result
```

<a id="sym-1620605"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 199 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 199–221

```
201 Объявляет — storage_type result;
202 Объявляет — uint32_t tmp;
203 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[result], %[storage]\n\t"\ "sub %[result], %[value]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
217 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
218 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
220 Возвращает result
```

<a id="sym-1620606"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 223 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 223–245

```
225 Объявляет — storage_type result;
226 Объявляет — uint32_t tmp;
227 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[result], %[storage]\n\t"\ "and %[result], %[value]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
241 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
242 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
244 Возвращает result
```

<a id="sym-1620607"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 247 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 247–269

```
249 Объявляет — storage_type result;
250 Объявляет — uint32_t tmp;
251 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[result], %[storage]\n\t"\ "orr %[result], %[value]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
265 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
266 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
268 Возвращает result
```

<a id="sym-1620608"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 271 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 271–293

```
273 Объявляет — storage_type result;
274 Объявляет — uint32_t tmp;
275 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[result], %[storage]\n\t"\ "eor %[result], %[value]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
289 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
290 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
292 Возвращает result
```

<a id="sym-1620609"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 295 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 295–317

```
297 Объявляет — storage_type original, result;
298 Объявляет — uint32_t tmp;
299 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[original], %[storage]\n\t"\ "mvn %[result], %[original]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
313 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
314 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
316 Возвращает original
```

<a id="sym-1620610"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 319 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 319–341

```
321 Объявляет — storage_type result;
322 Объявляет — uint32_t tmp;
323 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exb %[result], %[storage]\n\t"\ "mvn %[result], %[result]\n\t"\ "st" st_mo "exb %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
337 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
338 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
340 Возвращает result
```

<a id="sym-1620611"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 358 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 358–380

```
360 Объявляет — storage_type original, result;
361 Объявляет — uint32_t tmp;
362 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[original], %[storage]\n\t"\ "rsb %[result], %[original], #0\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
376 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
377 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
379 Возвращает original
```

<a id="sym-1620612"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 382 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 382–404

```
384 Объявляет — storage_type result;
385 Объявляет — uint32_t tmp;
386 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[result], %[storage]\n\t"\ "rsb %[result], #0\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
400 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
401 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
403 Возвращает result
```

<a id="sym-1620613"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 406 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 406–428

```
408 Объявляет — storage_type result;
409 Объявляет — uint32_t tmp;
410 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[result], %[storage]\n\t"\ "add %[result], %[value]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
424 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
425 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
427 Возвращает result
```

<a id="sym-1620614"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 430 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 430–452

```
432 Объявляет — storage_type result;
433 Объявляет — uint32_t tmp;
434 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[result], %[storage]\n\t"\ "sub %[result], %[value]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
448 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
449 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
451 Возвращает result
```

<a id="sym-1620615"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 454 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 454–476

```
456 Объявляет — storage_type result;
457 Объявляет — uint32_t tmp;
458 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[result], %[storage]\n\t"\ "and %[result], %[value]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
472 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
473 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
475 Возвращает result
```

<a id="sym-1620616"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 478 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 478–500

```
480 Объявляет — storage_type result;
481 Объявляет — uint32_t tmp;
482 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[result], %[storage]\n\t"\ "orr %[result], %[value]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
496 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
497 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
499 Возвращает result
```

<a id="sym-1620617"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 502 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 502–524

```
504 Объявляет — storage_type result;
505 Объявляет — uint32_t tmp;
506 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[result], %[storage]\n\t"\ "eor %[result], %[value]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
520 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
521 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
523 Возвращает result
```

<a id="sym-1620618"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 526 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 526–548

```
528 Объявляет — storage_type original, result;
529 Объявляет — uint32_t tmp;
530 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[original], %[storage]\n\t"\ "mvn %[result], %[original]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
544 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
545 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
547 Возвращает original
```

<a id="sym-1620619"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 550 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 550–572

```
552 Объявляет — storage_type result;
553 Объявляет — uint32_t tmp;
554 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exh %[result], %[storage]\n\t"\ "mvn %[result], %[result]\n\t"\ "st" st_mo "exh %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
568 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
569 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
571 Возвращает result
```

<a id="sym-1620620"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 588 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 588–610

```
590 Объявляет — storage_type original, result;
591 Объявляет — uint32_t tmp;
592 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[original], %[storage]\n\t"\ "rsb %[result], %[original], #0\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
606 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
607 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
609 Возвращает original
```

<a id="sym-1620621"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 612 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 612–634

```
614 Объявляет — storage_type result;
615 Объявляет — uint32_t tmp;
616 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[result], %[storage]\n\t"\ "rsb %[result], #0\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
630 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
631 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
633 Возвращает result
```

<a id="sym-1620622"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 636 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 636–658

```
638 Объявляет — storage_type result;
639 Объявляет — uint32_t tmp;
640 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[result], %[storage]\n\t"\ "add %[result], %[value]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
654 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
655 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
657 Возвращает result
```

<a id="sym-1620623"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 660 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 660–682

```
662 Объявляет — storage_type result;
663 Объявляет — uint32_t tmp;
664 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[result], %[storage]\n\t"\ "sub %[result], %[value]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
678 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
679 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
681 Возвращает result
```

<a id="sym-1620624"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 684 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 684–706

```
686 Объявляет — storage_type result;
687 Объявляет — uint32_t tmp;
688 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[result], %[storage]\n\t"\ "and %[result], %[value]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
702 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
703 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
705 Возвращает result
```

<a id="sym-1620625"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 708 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 708–730

```
710 Объявляет — storage_type result;
711 Объявляет — uint32_t tmp;
712 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[result], %[storage]\n\t"\ "orr %[result], %[value]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
726 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
727 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
729 Возвращает result
```

<a id="sym-1620626"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 732 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 732–754

```
734 Объявляет — storage_type result;
735 Объявляет — uint32_t tmp;
736 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[result], %[storage]\n\t"\ "eor %[result], %[value]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : [value] "Ir" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
750 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
751 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
753 Возвращает result
```

<a id="sym-1620627"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 756 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 756–778

```
758 Объявляет — storage_type original, result;
759 Объявляет — uint32_t tmp;
760 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[original], %[storage]\n\t"\ "mvn %[result], %[original]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [original] "=&r" (original), [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
774 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
775 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
777 Возвращает original
```

<a id="sym-1620628"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 780 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 780–802

```
782 Объявляет — storage_type result;
783 Объявляет — uint32_t tmp;
784 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "ex %[result], %[storage]\n\t"\ "mvn %[result], %[result]\n\t"\ "st" st_mo "ex %[tmp], %[result], %[storage]\n\t"\ "teq %[tmp], #0\n\t"\ "bne 1b\n\t"\ : [result] "=&r" (result), [tmp] "=&r" (tmp), [storage] "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
798 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
799 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
801 Возвращает result
```

<a id="sym-1620629"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 818 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 818–843

```
820 Объявляет — storage_type original, result;
821 Объявляет — uint32_t tmp;
822 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "mvn %3, %0\n\t"\ "mvn %H3, %H0\n\t"\ "adds " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(3) ", #1\n\t"\ "adc " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(3) ", #0\n\t"\ "st" st_mo "exd %1, %3, %H3, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (original), "=&r" (tmp), "+Q" (storage), "=&r" (result)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
839 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
840 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
842 Возвращает original
```

<a id="sym-1620630"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 845 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 845–870

```
847 Объявляет — storage_type result;
848 Объявляет — uint32_t tmp;
849 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "mvn %0, %0\n\t"\ "mvn %H0, %H0\n\t"\ "adds " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(0) ", #1\n\t"\ "adc " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(0) ", #0\n\t"\ "st" st_mo "exd %1, %0, %H0, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (result), "=&r" (tmp), "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
866 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
867 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
869 Возвращает result
```

<a id="sym-1620631"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 872 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 872–895

```
874 Объявляет — storage_type result;
875 Объявляет — uint32_t tmp;
876 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "adds " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(0) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(3) "\n\t"\ "adc " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(0) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(3) "\n\t"\ "st" st_mo "exd %1, %0, %H0, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (result), "=&r" (tmp), "+Q" (storage)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
891 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
892 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
894 Возвращает result
```

<a id="sym-1620632"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 897 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 897–920

```
899 Объявляет — storage_type result;
900 Объявляет — uint32_t tmp;
901 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "subs " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(0) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_LO(3) "\n\t"\ "sbc " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(0) ", " BOOST_ATOMIC_DETAIL_AARCH32_ASM_ARG_HI(3) "\n\t"\ "st" st_mo "exd %1, %0, %H0, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (result), "=&r" (tmp), "+Q" (storage)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
916 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
917 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
919 Возвращает result
```

<a id="sym-1620633"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 922 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 922–945

```
924 Объявляет — storage_type result;
925 Объявляет — uint32_t tmp;
926 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "and %0, %3\n\t"\ "and %H0, %H3\n\t"\ "st" st_mo "exd %1, %0, %H0, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (result), "=&r" (tmp), "+Q" (storage)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
941 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
942 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
944 Возвращает result
```

<a id="sym-1620634"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 947 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 947–970

```
949 Объявляет — storage_type result;
950 Объявляет — uint32_t tmp;
951 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "orr %0, %3\n\t"\ "orr %H0, %H3\n\t"\ "st" st_mo "exd %1, %0, %H0, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (result), "=&r" (tmp), "+Q" (storage)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
966 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
967 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
969 Возвращает result
```

<a id="sym-1620635"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 972 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 972–995

```
974 Объявляет — storage_type result;
975 Объявляет — uint32_t tmp;
976 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "eor %0, %3\n\t"\ "eor %H0, %H3\n\t"\ "st" st_mo "exd %1, %0, %H0, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (result), "=&r" (tmp), "+Q" (storage)\ : "r" (v)\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
991 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
992 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
994 Возвращает result
```

<a id="sym-1620636"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 997 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 997–1020

```
999 Объявляет — storage_type original, result;
1000 Объявляет — uint32_t tmp;
1001 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "mvn %3, %0\n\t"\ "mvn %H3, %H0\n\t"\ "st" st_mo "exd %1, %3, %H3, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (original), "=&r" (tmp), "+Q" (storage), "=&r" (result)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1016 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
1017 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
1019 Возвращает original
```

<a id="sym-1620637"></a>

## boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch32.hpp, строка 1022 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch32::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1022–1045

```
1024 Объявляет — storage_type result;
1025 Объявляет — uint32_t tmp;
1026 Операция — #define BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "exd %0, %H0, %2\n\t"\ "mvn %0, %0\n\t"\ "mvn %H0, %H0\n\t"\ "st" st_mo "exd %1, %0, %H0, %2\n\t"\ "teq %1, #0\n\t"\ "bne 1b\n\t"\ : "=&r" (result), "=&r" (tmp), "+Q" (storage)\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1041 Вызывает BOOST_ATOMIC_DETAIL_AARCH32_MO_SWITCH(order)
1042 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH32_MO_INSN
1044 Возвращает result
```

<a id="sym-1620638"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 48 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_negate(storage_type volatile & storage,memory_order order)
```

Передаёт управление base_type::negate с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 48–51

```
50 Вызывает base_type::negate(storage, order)
```

<a id="sym-1620639"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 53 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_complement(storage_type volatile & storage,memory_order order)
```

Передаёт управление base_type::bitwise_complement с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 53–56

```
55 Вызывает base_type::bitwise_complement(storage, order)
```

<a id="sym-1620640"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 58 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_add(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::add с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 58–61

```
60 Вызывает base_type::add(storage, v, order)
```

<a id="sym-1620641"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 63 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::sub с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 63–66

```
65 Вызывает base_type::sub(storage, v, order)
```

<a id="sym-1620642"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 68 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_and(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::bitwise_and с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 68–71

```
70 Вызывает base_type::bitwise_and(storage, v, order)
```

<a id="sym-1620643"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 73 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_or(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::bitwise_or с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 73–76

```
75 Вызывает base_type::bitwise_or(storage, v, order)
```

<a id="sym-1620644"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 78 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_aarch64_common::opaque_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::bitwise_xor с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 78–81

```
80 Вызывает base_type::bitwise_xor(storage, v, order)
```

<a id="sym-1620645"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 83 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch64_common::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 83–86

```
85 Возвращает !!base_type::negate(storage, order)
```

<a id="sym-1620646"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 88 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch64_common::add_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 88–91

```
90 Возвращает !!base_type::add(storage, v, order)
```

<a id="sym-1620647"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 93 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch64_common::sub_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 93–96

```
95 Возвращает !!base_type::sub(storage, v, order)
```

<a id="sym-1620648"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 98 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch64_common::and_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 98–101

```
100 Возвращает !!base_type::bitwise_and(storage, v, order)
```

<a id="sym-1620649"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 103 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch64_common::or_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 103–106

```
105 Возвращает !!base_type::bitwise_or(storage, v, order)
```

<a id="sym-1620650"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 108 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch64_common::xor_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 108–111

```
110 Возвращает !!base_type::bitwise_xor(storage, v, order)
```

<a id="sym-1620651"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64_common::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 113 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_aarch64_common::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 113–116

```
115 Возвращает !!base_type::bitwise_complement(storage, order)
```

<a id="sym-1620652"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 129 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 129–151

```
131 Объявляет — storage_type original, result;
132 Объявляет — uint32_t tmp;
134 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[original], %[storage]\n\t"\ "neg %w[result], %w[original]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : \ : "memory"\ );
147 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
148 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
150 Возвращает original
```

<a id="sym-1620653"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 153 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 153–175

```
155 Объявляет — storage_type result;
156 Объявляет — uint32_t tmp;
158 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[result], %[storage]\n\t"\ "neg %w[result], %w[result]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : \ : "memory"\ );
171 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
172 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
174 Возвращает result
```

<a id="sym-1620654"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 179 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 179–201

```
181 Объявляет — storage_type result;
182 Объявляет — uint32_t tmp;
184 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[result], %[storage]\n\t"\ "add %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Ir" (v)\ : "memory"\ );
197 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
198 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
200 Возвращает result
```

<a id="sym-1620655"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 203 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 203–225

```
205 Объявляет — storage_type result;
206 Объявляет — uint32_t tmp;
208 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[result], %[storage]\n\t"\ "sub %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Ir" (v)\ : "memory"\ );
221 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
222 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
224 Возвращает result
```

<a id="sym-1620656"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 227 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 227–249

```
229 Объявляет — storage_type result;
230 Объявляет — uint32_t tmp;
232 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[result], %[storage]\n\t"\ "and %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Kr" (v)\ : "memory"\ );
245 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
246 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
248 Возвращает result
```

<a id="sym-1620657"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 251 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 251–273

```
253 Объявляет — storage_type result;
254 Объявляет — uint32_t tmp;
256 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[result], %[storage]\n\t"\ "orr %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Kr" (v)\ : "memory"\ );
269 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
270 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
272 Возвращает result
```

<a id="sym-1620658"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 275 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 275–297

```
277 Объявляет — storage_type result;
278 Объявляет — uint32_t tmp;
280 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[result], %[storage]\n\t"\ "eor %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Kr" (v)\ : "memory"\ );
293 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
294 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
296 Возвращает result
```

<a id="sym-1620659"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 299 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 299–321

```
301 Объявляет — storage_type original, result;
302 Объявляет — uint32_t tmp;
304 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[original], %[storage]\n\t"\ "mvn %w[result], %w[original]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : \ : "memory"\ );
317 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
318 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
320 Возвращает original
```

<a id="sym-1620660"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 323 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 323–345

```
325 Объявляет — storage_type result;
326 Объявляет — uint32_t tmp;
328 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrb %w[result], %[storage]\n\t"\ "mvn %w[result], %w[result]\n\t"\ "st" st_mo "xrb %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : \ : "memory"\ );
341 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
342 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
344 Возвращает result
```

<a id="sym-1620661"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 364 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 364–386

```
366 Объявляет — storage_type original, result;
367 Объявляет — uint32_t tmp;
369 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[original], %[storage]\n\t"\ "neg %w[result], %w[original]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : \ : "memory"\ );
382 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
383 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
385 Возвращает original
```

<a id="sym-1620662"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 388 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 388–410

```
390 Объявляет — storage_type result;
391 Объявляет — uint32_t tmp;
393 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[result], %[storage]\n\t"\ "neg %w[result], %w[result]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : \ : "memory"\ );
406 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
407 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
409 Возвращает result
```

<a id="sym-1620663"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 414 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 414–436

```
416 Объявляет — storage_type result;
417 Объявляет — uint32_t tmp;
419 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[result], %[storage]\n\t"\ "add %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Ir" (v)\ : "memory"\ );
432 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
433 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
435 Возвращает result
```

<a id="sym-1620664"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 438 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 438–460

```
440 Объявляет — storage_type result;
441 Объявляет — uint32_t tmp;
443 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[result], %[storage]\n\t"\ "sub %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Ir" (v)\ : "memory"\ );
456 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
457 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
459 Возвращает result
```

<a id="sym-1620665"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 462 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 462–484

```
464 Объявляет — storage_type result;
465 Объявляет — uint32_t tmp;
467 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[result], %[storage]\n\t"\ "and %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Kr" (v)\ : "memory"\ );
480 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
481 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
483 Возвращает result
```

<a id="sym-1620666"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 486 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 486–508

```
488 Объявляет — storage_type result;
489 Объявляет — uint32_t tmp;
491 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[result], %[storage]\n\t"\ "orr %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Kr" (v)\ : "memory"\ );
504 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
505 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
507 Возвращает result
```

<a id="sym-1620667"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 510 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 510–532

```
512 Объявляет — storage_type result;
513 Объявляет — uint32_t tmp;
515 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[result], %[storage]\n\t"\ "eor %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Kr" (v)\ : "memory"\ );
528 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
529 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
531 Возвращает result
```

<a id="sym-1620668"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 534 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 534–556

```
536 Объявляет — storage_type original, result;
537 Объявляет — uint32_t tmp;
539 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[original], %[storage]\n\t"\ "mvn %w[result], %w[original]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : \ : "memory"\ );
552 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
553 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
555 Возвращает original
```

<a id="sym-1620669"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 558 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 558–580

```
560 Объявляет — storage_type result;
561 Объявляет — uint32_t tmp;
563 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xrh %w[result], %[storage]\n\t"\ "mvn %w[result], %w[result]\n\t"\ "st" st_mo "xrh %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : \ : "memory"\ );
576 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
577 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
579 Возвращает result
```

<a id="sym-1620670"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 599 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 599–621

```
601 Объявляет — storage_type original, result;
602 Объявляет — uint32_t tmp;
604 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[original], %[storage]\n\t"\ "neg %w[result], %w[original]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : \ : "memory"\ );
617 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
618 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
620 Возвращает original
```

<a id="sym-1620671"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 623 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 623–645

```
625 Объявляет — storage_type result;
626 Объявляет — uint32_t tmp;
628 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[result], %[storage]\n\t"\ "neg %w[result], %w[result]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : \ : "memory"\ );
641 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
642 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
644 Возвращает result
```

<a id="sym-1620672"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 649 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 649–671

```
651 Объявляет — storage_type result;
652 Объявляет — uint32_t tmp;
654 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[result], %[storage]\n\t"\ "add %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Ir" (v)\ : "memory"\ );
667 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
668 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
670 Возвращает result
```

<a id="sym-1620673"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 673 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 673–695

```
675 Объявляет — storage_type result;
676 Объявляет — uint32_t tmp;
678 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[result], %[storage]\n\t"\ "sub %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Ir" (v)\ : "memory"\ );
691 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
692 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
694 Возвращает result
```

<a id="sym-1620674"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 697 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 697–719

```
699 Объявляет — storage_type result;
700 Объявляет — uint32_t tmp;
702 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[result], %[storage]\n\t"\ "and %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Kr" (v)\ : "memory"\ );
715 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
716 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
718 Возвращает result
```

<a id="sym-1620675"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 721 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 721–743

```
723 Объявляет — storage_type result;
724 Объявляет — uint32_t tmp;
726 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[result], %[storage]\n\t"\ "orr %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Kr" (v)\ : "memory"\ );
739 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
740 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
742 Возвращает result
```

<a id="sym-1620676"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 745 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 745–767

```
747 Объявляет — storage_type result;
748 Объявляет — uint32_t tmp;
750 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[result], %[storage]\n\t"\ "eor %w[result], %w[result], %w[value]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Kr" (v)\ : "memory"\ );
763 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
764 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
766 Возвращает result
```

<a id="sym-1620677"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 769 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 769–791

```
771 Объявляет — storage_type original, result;
772 Объявляет — uint32_t tmp;
774 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[original], %[storage]\n\t"\ "mvn %w[result], %w[original]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : \ : "memory"\ );
787 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
788 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
790 Возвращает original
```

<a id="sym-1620678"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 793 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 793–815

```
795 Объявляет — storage_type result;
796 Объявляет — uint32_t tmp;
798 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %w[result], %[storage]\n\t"\ "mvn %w[result], %w[result]\n\t"\ "st" st_mo "xr %w[tmp], %w[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : \ : "memory"\ );
811 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
812 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
814 Возвращает result
```

<a id="sym-1620679"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 834 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 834–856

```
836 Объявляет — storage_type original, result;
837 Объявляет — uint32_t tmp;
839 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[original], %[storage]\n\t"\ "neg %x[result], %x[original]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : \ : "memory"\ );
852 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
853 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
855 Возвращает original
```

<a id="sym-1620680"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 858 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 858–880

```
860 Объявляет — storage_type result;
861 Объявляет — uint32_t tmp;
863 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[result], %[storage]\n\t"\ "neg %x[result], %x[result]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : \ : "memory"\ );
876 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
877 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
879 Возвращает result
```

<a id="sym-1620681"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 884 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 884–906

```
886 Объявляет — storage_type result;
887 Объявляет — uint32_t tmp;
889 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[result], %[storage]\n\t"\ "add %x[result], %x[result], %x[value]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Ir" (v)\ : "memory"\ );
902 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
903 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
905 Возвращает result
```

<a id="sym-1620682"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 908 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 908–930

```
910 Объявляет — storage_type result;
911 Объявляет — uint32_t tmp;
913 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[result], %[storage]\n\t"\ "sub %x[result], %x[result], %x[value]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Ir" (v)\ : "memory"\ );
926 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
927 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
929 Возвращает result
```

<a id="sym-1620683"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 932 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 932–954

```
934 Объявляет — storage_type result;
935 Объявляет — uint32_t tmp;
937 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[result], %[storage]\n\t"\ "and %x[result], %x[result], %x[value]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Lr" (v)\ : "memory"\ );
950 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
951 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
953 Возвращает result
```

<a id="sym-1620684"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 956 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 956–978

```
958 Объявляет — storage_type result;
959 Объявляет — uint32_t tmp;
961 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[result], %[storage]\n\t"\ "orr %x[result], %x[result], %x[value]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Lr" (v)\ : "memory"\ );
974 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
975 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
977 Возвращает result
```

<a id="sym-1620685"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 980 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 980–1002

```
982 Объявляет — storage_type result;
983 Объявляет — uint32_t tmp;
985 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[result], %[storage]\n\t"\ "eor %x[result], %x[result], %x[value]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : [value] "Lr" (v)\ : "memory"\ );
998 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
999 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1001 Возвращает result
```

<a id="sym-1620686"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1004 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1004–1026

```
1006 Объявляет — storage_type original, result;
1007 Объявляет — uint32_t tmp;
1009 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[original], %[storage]\n\t"\ "mvn %x[result], %x[original]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [result] "=&r" (result), [storage] "+Q" (storage), [original] "=&r" (original)\ : \ : "memory"\ );
1022 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1023 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1025 Возвращает original
```

<a id="sym-1620687"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1028 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1028–1050

```
1030 Объявляет — storage_type result;
1031 Объявляет — uint32_t tmp;
1033 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xr %x[result], %[storage]\n\t"\ "mvn %x[result], %x[result]\n\t"\ "st" st_mo "xr %w[tmp], %x[result], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage), [result] "=&r" (result)\ : \ : "memory"\ );
1046 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1047 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1049 Возвращает result
```

<a id="sym-1620688"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1070 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1070–1098

```
1072 Объявляет — storage_union original;
1073 Объявляет — storage_union result;
1074 Объявляет — uint32_t tmp;
1076 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[original_0], %x[original_1], %[storage]\n\t"\ "mvn %x[result_0], %x[original_0]\n\t"\ "mvn %x[result_1], %x[original_1]\n\t"\ "adds %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], #1\n\t"\ "adc %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], xzr\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [original_0] "=&r" (original.as_uint64[0u]), [original_1] "=&r" (original.as_uint64[1u]),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1094 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1095 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1097 Возвращает original.as_storage
```

<a id="sym-1620689"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1100 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1100–1126

```
1102 Объявляет — storage_union result;
1103 Объявляет — uint32_t tmp;
1105 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[result_0], %x[result_1], %[storage]\n\t"\ "mvn %x[result_0], %x[result_0]\n\t"\ "mvn %x[result_1], %x[result_1]\n\t"\ "adds %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], #1\n\t"\ "adc %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], xzr\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : \ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1122 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1123 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1125 Возвращает result.as_storage
```

<a id="sym-1620690"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1128 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1128–1153

```
1130 Объявляет — storage_union result;
1131 Объявляет — storage_union value = { v };
1132 Объявляет — uint32_t tmp;
1134 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[result_0], %x[result_1], %[storage]\n\t"\ "adds %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], %x[value_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "]\n\t"\ "adc %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], %x[value_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : [value_0] "r" (value.as_uint64[0u]), [value_1] "r" (value.as_uint64[1u])\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1149 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1150 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1152 Возвращает result.as_storage
```

<a id="sym-1620691"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1155 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1155–1180

```
1157 Объявляет — storage_union result;
1158 Объявляет — storage_union value = { v };
1159 Объявляет — uint32_t tmp;
1161 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[result_0], %x[result_1], %[storage]\n\t"\ "subs %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "], %x[value_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_LO "]\n\t"\ "sbc %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], %x[result_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "], %x[value_" BOOST_ATOMIC_DETAIL_AARCH64_ASM_ARG_HI "]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : [value_0] "r" (value.as_uint64[0u]), [value_1] "r" (value.as_uint64[1u])\ : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory"\ );
1176 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1177 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1179 Возвращает result.as_storage
```

<a id="sym-1620692"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1182 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1182–1207

```
1184 Объявляет — storage_union result;
1185 Объявляет — storage_union value = { v };
1186 Объявляет — uint32_t tmp;
1188 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[result_0], %x[result_1], %[storage]\n\t"\ "and %x[result_0], %x[result_0], %x[value_0]\n\t"\ "and %x[result_1], %x[result_1], %x[value_1]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : [value_0] "Lr" (value.as_uint64[0u]), [value_1] "Lr" (value.as_uint64[1u])\ : "memory"\ );
1203 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1204 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1206 Возвращает result.as_storage
```

<a id="sym-1620693"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1209 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1209–1234

```
1211 Объявляет — storage_union result;
1212 Объявляет — storage_union value = { v };
1213 Объявляет — uint32_t tmp;
1215 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[result_0], %x[result_1], %[storage]\n\t"\ "orr %x[result_0], %x[result_0], %x[value_0]\n\t"\ "orr %x[result_1], %x[result_1], %x[value_1]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : [value_0] "Lr" (value.as_uint64[0u]), [value_1] "Lr" (value.as_uint64[1u])\ : "memory"\ );
1230 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1231 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1233 Возвращает result.as_storage
```

<a id="sym-1620694"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1236 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1236–1261

```
1238 Объявляет — storage_union result;
1239 Объявляет — storage_union value = { v };
1240 Объявляет — uint32_t tmp;
1242 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[result_0], %x[result_1], %[storage]\n\t"\ "eor %x[result_0], %x[result_0], %x[value_0]\n\t"\ "eor %x[result_1], %x[result_1], %x[value_1]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : [value_0] "Lr" (value.as_uint64[0u]), [value_1] "Lr" (value.as_uint64[1u])\ : "memory"\ );
1257 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1258 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1260 Возвращает result.as_storage
```

<a id="sym-1620695"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1263 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1263–1289

```
1265 Объявляет — storage_union original;
1266 Объявляет — storage_union result;
1267 Объявляет — uint32_t tmp;
1269 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[original_0], %x[original_1], %[storage]\n\t"\ "mvn %x[result_0], %x[original_0]\n\t"\ "mvn %x[result_1], %x[original_1]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [original_0] "=&r" (original.as_uint64[0u]), [original_1] "=&r" (original.as_uint64[1u]),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : \ : "memory"\ );
1285 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1286 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1288 Возвращает original.as_storage
```

<a id="sym-1620696"></a>

## boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_aarch64.hpp, строка 1291 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_aarch64::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1291–1315

```
1293 Объявляет — storage_union result;
1294 Объявляет — uint32_t tmp;
1296 Операция — #define BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN(ld_mo, st_mo)\ __asm__ __volatile__\ (\ "1:\n\t"\ "ld" ld_mo "xp %x[result_0], %x[result_1], %[storage]\n\t"\ "mvn %x[result_0], %x[result_0]\n\t"\ "mvn %x[result_1], %x[result_1]\n\t"\ "st" st_mo "xp %w[tmp], %x[result_0], %x[result_1], %[storage]\n\t"\ "cbnz %w[tmp], 1b\n\t"\ : [tmp] "=&r" (tmp), [storage] "+Q" (storage),\ [result_0] "=&r" (result.as_uint64[0u]), [result_1] "=&r" (result.as_uint64[1u])\ : \ : "memory"\ );
1311 Вызывает BOOST_ATOMIC_DETAIL_AARCH64_MO_SWITCH(order)
1312 Операция — #undef BOOST_ATOMIC_DETAIL_AARCH64_MO_INSN
1314 Возвращает result.as_storage
```

<a id="sym-1620697"></a>

## boost::atomics::detail::extra_operations_gcc_arm_common::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 45 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_arm_common::opaque_negate(storage_type volatile & storage,memory_order order)
```

Передаёт управление base_type::fetch_negate с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 45–48

```
47 Вызывает base_type::fetch_negate(storage, order)
```

<a id="sym-1620698"></a>

## boost::atomics::detail::extra_operations_gcc_arm_common::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 50 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_arm_common::opaque_complement(storage_type volatile & storage,memory_order order)
```

Передаёт управление base_type::fetch_complement с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 50–53

```
52 Вызывает base_type::fetch_complement(storage, order)
```

<a id="sym-1620699"></a>

## boost::atomics::detail::extra_operations_gcc_arm_common::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 55 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_arm_common::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 55–58

```
57 Возвращает !!base_type::negate(storage, order)
```

<a id="sym-1620700"></a>

## boost::atomics::detail::extra_operations_gcc_arm_common::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 60 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_arm_common::add_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 60–63

```
62 Возвращает !!base_type::add(storage, v, order)
```

<a id="sym-1620701"></a>

## boost::atomics::detail::extra_operations_gcc_arm_common::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 65 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_arm_common::sub_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 65–68

```
67 Возвращает !!base_type::sub(storage, v, order)
```

<a id="sym-1620702"></a>

## boost::atomics::detail::extra_operations_gcc_arm_common::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 70 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_arm_common::and_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 70–73

```
72 Возвращает !!base_type::bitwise_and(storage, v, order)
```

<a id="sym-1620703"></a>

## boost::atomics::detail::extra_operations_gcc_arm_common::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 75 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_arm_common::or_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 75–78

```
77 Возвращает !!base_type::bitwise_or(storage, v, order)
```

<a id="sym-1620704"></a>

## boost::atomics::detail::extra_operations_gcc_arm_common::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 80 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_arm_common::xor_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 80–83

```
82 Возвращает !!base_type::bitwise_xor(storage, v, order)
```

<a id="sym-1620705"></a>

## boost::atomics::detail::extra_operations_gcc_arm_common::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 85 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_arm_common::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 85–88

```
87 Возвращает !!base_type::bitwise_complement(storage, order)
```

<a id="sym-1620706"></a>

## boost::atomics::detail::extra_operations_gcc_arm::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 104 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 104–128

```
106 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
107 Объявляет — uint32_t tmp;
108 Объявляет — extended_storage_type original, result;
109 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "rsb      %[result], %[original], #0\n\t" // result = 0 - original "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
119 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
126 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
127 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620707"></a>

## boost::atomics::detail::extra_operations_gcc_arm::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 130 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 130–154

```
132 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
133 Объявляет — uint32_t tmp;
134 Объявляет — extended_storage_type original, result;
135 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "rsb      %[result], %[original], #0\n\t" // result = 0 - original "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
145 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
152 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
153 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620708"></a>

## boost::atomics::detail::extra_operations_gcc_arm::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 156 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 156–180

```
158 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
159 Объявляет — uint32_t tmp;
160 Объявляет — extended_storage_type original, result;
161 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "add      %[result], %[original], %[value]\n\t" // result = original + value "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
171 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
178 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
179 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620709"></a>

## boost::atomics::detail::extra_operations_gcc_arm::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 182 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 182–206

```
184 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
185 Объявляет — uint32_t tmp;
186 Объявляет — extended_storage_type original, result;
187 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "sub      %[result], %[original], %[value]\n\t" // result = original - value "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
197 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
204 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
205 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620710"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 208 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 208–232

```
210 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
211 Объявляет — uint32_t tmp;
212 Объявляет — extended_storage_type original, result;
213 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "and      %[result], %[original], %[value]\n\t" // result = original & value "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
223 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
230 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
231 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620711"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 234 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 234–258

```
236 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
237 Объявляет — uint32_t tmp;
238 Объявляет — extended_storage_type original, result;
239 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "orr      %[result], %[original], %[value]\n\t" // result = original | value "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
249 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
256 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
257 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620712"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 260 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 260–284

```
262 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
263 Объявляет — uint32_t tmp;
264 Объявляет — extended_storage_type original, result;
265 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "eor      %[result], %[original], %[value]\n\t" // result = original ^ value "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
275 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
282 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
283 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620713"></a>

## boost::atomics::detail::extra_operations_gcc_arm::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 286 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 286–310

```
288 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
289 Объявляет — uint32_t tmp;
290 Объявляет — extended_storage_type original, result;
291 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "mvn      %[result], %[original]\n\t" // result = NOT original "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
301 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
308 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
309 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620714"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 312 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 312–336

```
314 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
315 Объявляет — uint32_t tmp;
316 Объявляет — extended_storage_type original, result;
317 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexb   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "mvn      %[result], %[original]\n\t" // result = NOT original "strexb   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
327 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
334 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
335 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620715"></a>

## boost::atomics::detail::extra_operations_gcc_arm::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 357 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 357–381

```
359 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
360 Объявляет — uint32_t tmp;
361 Объявляет — extended_storage_type original, result;
362 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "rsb      %[result], %[original], #0\n\t" // result = 0 - original "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
372 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
379 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
380 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620716"></a>

## boost::atomics::detail::extra_operations_gcc_arm::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 383 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 383–407

```
385 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
386 Объявляет — uint32_t tmp;
387 Объявляет — extended_storage_type original, result;
388 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "rsb      %[result], %[original], #0\n\t" // result = 0 - original "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
398 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
405 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
406 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620717"></a>

## boost::atomics::detail::extra_operations_gcc_arm::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 409 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 409–433

```
411 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
412 Объявляет — uint32_t tmp;
413 Объявляет — extended_storage_type original, result;
414 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "add      %[result], %[original], %[value]\n\t" // result = original + value "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
424 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
431 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
432 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620718"></a>

## boost::atomics::detail::extra_operations_gcc_arm::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 435 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 435–459

```
437 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
438 Объявляет — uint32_t tmp;
439 Объявляет — extended_storage_type original, result;
440 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "sub      %[result], %[original], %[value]\n\t" // result = original - value "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
450 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
457 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
458 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620719"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 461 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 461–485

```
463 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
464 Объявляет — uint32_t tmp;
465 Объявляет — extended_storage_type original, result;
466 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "and      %[result], %[original], %[value]\n\t" // result = original & value "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
476 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
483 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
484 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620720"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 487 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 487–511

```
489 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
490 Объявляет — uint32_t tmp;
491 Объявляет — extended_storage_type original, result;
492 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "orr      %[result], %[original], %[value]\n\t" // result = original | value "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
502 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
509 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
510 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620721"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 513 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 513–537

```
515 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
516 Объявляет — uint32_t tmp;
517 Объявляет — extended_storage_type original, result;
518 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "eor      %[result], %[original], %[value]\n\t" // result = original ^ value "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
528 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
535 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
536 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620722"></a>

## boost::atomics::detail::extra_operations_gcc_arm::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 539 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 539–563

```
541 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
542 Объявляет — uint32_t tmp;
543 Объявляет — extended_storage_type original, result;
544 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "mvn      %[result], %[original]\n\t" // result = NOT original "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
554 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
561 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
562 Возвращает static_cast< storage_type >(original)
```

<a id="sym-1620723"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 565 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 565–589

```
567 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
568 Объявляет — uint32_t tmp;
569 Объявляет — extended_storage_type original, result;
570 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrexh   %[original], %[storage]\n\t" // original = zero_extend(*(&storage)) "mvn      %[result], %[original]\n\t" // result = NOT original "strexh   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
580 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
587 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
588 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620724"></a>

## boost::atomics::detail::extra_operations_gcc_arm::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 607 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 607–631

```
609 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
610 Объявляет — uint32_t tmp;
611 Объявляет — storage_type original, result;
612 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex    %[original], %[storage]\n\t" // original = *(&storage) "rsb      %[result], %[original], #0\n\t" // result = 0 - original "strex    %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
622 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
629 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
630 Возвращает original
```

<a id="sym-1620725"></a>

## boost::atomics::detail::extra_operations_gcc_arm::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 633 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 633–657

```
635 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
636 Объявляет — uint32_t tmp;
637 Объявляет — storage_type original, result;
638 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex    %[original], %[storage]\n\t" // original = *(&storage) "rsb      %[result], %[original], #0\n\t" // result = 0 - original "strex    %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
648 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
655 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
656 Возвращает result
```

<a id="sym-1620726"></a>

## boost::atomics::detail::extra_operations_gcc_arm::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 659 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 659–683

```
661 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
662 Объявляет — uint32_t tmp;
663 Объявляет — storage_type original, result;
664 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "add     %[result], %[original], %[value]\n\t" // result = original + value "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
674 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
681 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
682 Возвращает result
```

<a id="sym-1620727"></a>

## boost::atomics::detail::extra_operations_gcc_arm::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 685 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 685–709

```
687 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
688 Объявляет — uint32_t tmp;
689 Объявляет — storage_type original, result;
690 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "sub     %[result], %[original], %[value]\n\t" // result = original - value "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
700 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
707 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
708 Возвращает result
```

<a id="sym-1620728"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 711 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 711–735

```
713 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
714 Объявляет — uint32_t tmp;
715 Объявляет — storage_type original, result;
716 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "and     %[result], %[original], %[value]\n\t" // result = original & value "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
726 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
733 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
734 Возвращает result
```

<a id="sym-1620729"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 737 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 737–761

```
739 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
740 Объявляет — uint32_t tmp;
741 Объявляет — storage_type original, result;
742 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "orr     %[result], %[original], %[value]\n\t" // result = original | value "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
752 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
759 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
760 Возвращает result
```

<a id="sym-1620730"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 763 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 763–787

```
765 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
766 Объявляет — uint32_t tmp;
767 Объявляет — storage_type original, result;
768 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex   %[original], %[storage]\n\t" // original = *(&storage) "eor     %[result], %[original], %[value]\n\t" // result = original ^ value "strex   %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq     %[tmp], #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
778 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : [value] "Ir" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
785 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
786 Возвращает result
```

<a id="sym-1620731"></a>

## boost::atomics::detail::extra_operations_gcc_arm::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 789 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 789–813

```
791 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
792 Объявляет — uint32_t tmp;
793 Объявляет — storage_type original, result;
794 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex    %[original], %[storage]\n\t" // original = *(&storage) "mvn      %[result], %[original]\n\t" // result = NOT original "strex    %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
804 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
811 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
812 Возвращает original
```

<a id="sym-1620732"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 815 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 815–839

```
817 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
818 Объявляет — uint32_t tmp;
819 Объявляет — storage_type original, result;
820 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%[tmp]) "1:\n\t" "ldrex    %[original], %[storage]\n\t" // original = *(&storage) "mvn      %[result], %[original]\n\t" // result = NOT original "strex    %[tmp], %[result], %[storage]\n\t" // *(&storage) = result, tmp = store failed "teq      %[tmp], #0\n\t" // flags = tmp==0 "bne      1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%[tmp]) : [original]
830 Операция — "=&r" (original), // %0 [result] "=&r" (result), // %1 [tmp] "=&l" (tmp), // %2 [storage] "+Q" (storage) // %3 : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
837 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
838 Возвращает result
```

<a id="sym-1620733"></a>

## boost::atomics::detail::extra_operations_gcc_arm::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 857 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 857–884

```
859 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
860 Объявляет — storage_type original, result;
861 Объявляет — uint32_t tmp;
862 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "mvn     %2, %1\n\t" // result = NOT original "mvn     %H2, %H1\n\t" "adds   " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(2) ", #1\n\t" // result = result + 1 "adc    " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(2) ", #0\n\t" "strexd  %0, %2, %H2, %3\n\t" // *(&storage) = result, tmp = store failed "teq     %0, #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "=&r" (result), // %2 "+Q" (storage)
882 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
883 Возвращает original
```

<a id="sym-1620734"></a>

## boost::atomics::detail::extra_operations_gcc_arm::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 886 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 886–913

```
888 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
889 Объявляет — storage_type original, result;
890 Объявляет — uint32_t tmp;
891 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "mvn     %2, %1\n\t" // result = NOT original "mvn     %H2, %H1\n\t" "adds   " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(2) ", #1\n\t" // result = result + 1 "adc    " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(2) ", #0\n\t" "strexd  %0, %2, %H2, %3\n\t" // *(&storage) = result, tmp = store failed "teq     %0, #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "=&r" (result), // %2 "+Q" (storage)
911 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
912 Возвращает result
```

<a id="sym-1620735"></a>

## boost::atomics::detail::extra_operations_gcc_arm::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 915 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 915–940

```
917 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
918 Объявляет — storage_type original, result;
919 Объявляет — uint32_t tmp;
920 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "adds   " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(1) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(4) "\n\t" // result = original + value "adc
926 Операция — " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(1) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(4) "\n\t"
            "strexd %0, %2, %H2, %3\n\t"             // *(&storage) = result, tmp = store failed
            "teq %0, #0\n\t"                      // flags = tmp==0
            "bne 1b\n\t"                          // if (!flags.equal) goto retry
            BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0)
            : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0
              "=&r" (original),  // %1
              "=&r" (result),    // %2
              "+Q" (storage)     // %3
            : "r" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
938 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
939 Возвращает result
```

<a id="sym-1620736"></a>

## boost::atomics::detail::extra_operations_gcc_arm::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 942 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 942–967

```
944 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
945 Объявляет — storage_type original, result;
946 Объявляет — uint32_t tmp;
947 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "subs   " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(1) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_LO(4) "\n\t" // result = original - value "sbc
953 Операция — " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(2) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(1) ", " BOOST_ATOMIC_DETAIL_ARM_ASM_ARG_HI(4) "\n\t"
            "strexd %0, %2, %H2, %3\n\t"             // *(&storage) = result, tmp = store failed
            "teq %0, #0\n\t"                      // flags = tmp==0
            "bne 1b\n\t"                          // if (!flags.equal) goto retry
            BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0)
            : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0
              "=&r" (original),  // %1
              "=&r" (result),    // %2
              "+Q" (storage)     // %3
            : "r" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
965 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
966 Возвращает result
```

<a id="sym-1620737"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 969 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 969–994

```
971 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
972 Объявляет — storage_type original, result;
973 Объявляет — uint32_t tmp;
974 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "and     %2, %1, %4\n\t" // result = original & value "and     %H2, %H1, %H4\n\t" "strexd  %0, %2, %H2, %3\n\t" // *(&storage) = result, tmp = store failed "teq     %0, #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "=&r" (result), // %2 "+Q" (storage) // %3 : "r" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
992 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
993 Возвращает result
```

<a id="sym-1620738"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 996 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 996–1021

```
998 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
999 Объявляет — storage_type original, result;
1000 Объявляет — uint32_t tmp;
1001 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "orr     %2, %1, %4\n\t" // result = original | value "orr     %H2, %H1, %H4\n\t" "strexd  %0, %2, %H2, %3\n\t" // *(&storage) = result, tmp = store failed "teq     %0, #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "=&r" (result), // %2 "+Q" (storage) // %3 : "r" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1019 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
1020 Возвращает result
```

<a id="sym-1620739"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 1023 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 1023–1048

```
1025 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
1026 Объявляет — storage_type original, result;
1027 Объявляет — uint32_t tmp;
1028 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "eor     %2, %1, %4\n\t" // result = original ^ value "eor     %H2, %H1, %H4\n\t" "strexd  %0, %2, %H2, %3\n\t" // *(&storage) = result, tmp = store failed "teq     %0, #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "=&r" (result), // %2 "+Q" (storage) // %3 : "r" (v) // %4 : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
1046 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
1047 Возвращает result
```

<a id="sym-1620740"></a>

## boost::atomics::detail::extra_operations_gcc_arm::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 1050 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1050–1075

```
1052 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
1053 Объявляет — storage_type original, result;
1054 Объявляет — uint32_t tmp;
1055 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "mvn     %2, %1\n\t" // result = NOT original "mvn     %H2, %H1\n\t" "strexd  %0, %2, %H2, %3\n\t" // *(&storage) = result, tmp = store failed "teq     %0, #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "=&r" (result), // %2 "+Q" (storage)
1073 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
1074 Возвращает original
```

<a id="sym-1620741"></a>

## boost::atomics::detail::extra_operations_gcc_arm::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_arm.hpp, строка 1077 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_arm::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1077–1102

```
1079 Вызывает core_arch_operations_gcc_arm_base::fence_before(order)
1080 Объявляет — storage_type original, result;
1081 Объявляет — uint32_t tmp;
1082 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "1:\n\t" "ldrexd  %1, %H1, %3\n\t" // original = *(&storage) "mvn     %2, %1\n\t" // result = NOT original "mvn     %H2, %H1\n\t" "strexd  %0, %2, %H2, %3\n\t" // *(&storage) = result, tmp = store failed "teq     %0, #0\n\t" // flags = tmp==0 "bne     1b\n\t" // if (!flags.equal) goto retry BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : BOOST_ATOMIC_DETAIL_ARM_ASM_TMPREG_CONSTRAINT(tmp), // %0 "=&r" (original), // %1 "=&r" (result), // %2 "+Q" (storage)
1100 Вызывает core_arch_operations_gcc_arm_base::fence_after(order)
1101 Возвращает result
```

<a id="sym-1620742"></a>

## boost::atomics::detail::extra_operations_gcc_ppc_common::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 43 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_ppc_common::opaque_negate(storage_type volatile & storage,memory_order order)
```

Передаёт управление base_type::fetch_negate с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 43–46

```
45 Вызывает base_type::fetch_negate(storage, order)
```

<a id="sym-1620743"></a>

## boost::atomics::detail::extra_operations_gcc_ppc_common::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 48 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_gcc_ppc_common::opaque_complement(storage_type volatile & storage,memory_order order)
```

Передаёт управление base_type::fetch_complement с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 48–51

```
50 Вызывает base_type::fetch_complement(storage, order)
```

<a id="sym-1620744"></a>

## boost::atomics::detail::extra_operations_gcc_ppc_common::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 53 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_ppc_common::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 53–56

```
55 Возвращает !!base_type::negate(storage, order)
```

<a id="sym-1620745"></a>

## boost::atomics::detail::extra_operations_gcc_ppc_common::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 58 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_ppc_common::add_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 58–61

```
60 Возвращает !!base_type::add(storage, v, order)
```

<a id="sym-1620746"></a>

## boost::atomics::detail::extra_operations_gcc_ppc_common::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 63 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_ppc_common::sub_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 63–66

```
65 Возвращает !!base_type::sub(storage, v, order)
```

<a id="sym-1620747"></a>

## boost::atomics::detail::extra_operations_gcc_ppc_common::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 68 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_ppc_common::and_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 68–71

```
70 Возвращает !!base_type::bitwise_and(storage, v, order)
```

<a id="sym-1620748"></a>

## boost::atomics::detail::extra_operations_gcc_ppc_common::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 73 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_ppc_common::or_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 73–76

```
75 Возвращает !!base_type::bitwise_or(storage, v, order)
```

<a id="sym-1620749"></a>

## boost::atomics::detail::extra_operations_gcc_ppc_common::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 78 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_ppc_common::xor_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 78–81

```
80 Возвращает !!base_type::bitwise_xor(storage, v, order)
```

<a id="sym-1620750"></a>

## boost::atomics::detail::extra_operations_gcc_ppc_common::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 83 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_gcc_ppc_common::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 83–86

```
85 Возвращает !!base_type::bitwise_complement(storage, order)
```

<a id="sym-1620751"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 101 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 101–118

```
103 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
104 Объявляет — storage_type original, result;
105 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
108 Обновляет "lbarx %0,%y2\n\t" "neg %1,%0\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
116 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
117 Возвращает original
```

<a id="sym-1620752"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 120 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 120–137

```
122 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
123 Объявляет — storage_type original, result;
124 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
127 Обновляет "lbarx %0,%y2\n\t" "neg %1,%0\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
135 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
136 Возвращает result
```

<a id="sym-1620753"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 139 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 139–156

```
141 Объявляет — storage_type original, result;
142 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
143 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
146 Обновляет "lbarx %0,%y2\n\t" "add %1,%0,%3\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
154 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
155 Возвращает result
```

<a id="sym-1620754"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 158 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 158–175

```
160 Объявляет — storage_type original, result;
161 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
162 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
165 Обновляет "lbarx %0,%y2\n\t" "sub %1,%0,%3\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
173 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
174 Возвращает result
```

<a id="sym-1620755"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 177 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 177–194

```
179 Объявляет — storage_type original, result;
180 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
181 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
184 Обновляет "lbarx %0,%y2\n\t" "and %1,%0,%3\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
192 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
193 Возвращает result
```

<a id="sym-1620756"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 196 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 196–213

```
198 Объявляет — storage_type original, result;
199 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
200 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
203 Обновляет "lbarx %0,%y2\n\t" "or %1,%0,%3\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
211 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
212 Возвращает result
```

<a id="sym-1620757"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 215 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 215–232

```
217 Объявляет — storage_type original, result;
218 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
219 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
222 Обновляет "lbarx %0,%y2\n\t" "xor %1,%0,%3\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
230 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
231 Возвращает result
```

<a id="sym-1620758"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 234 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 234–251

```
236 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
237 Объявляет — storage_type original, result;
238 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
241 Обновляет "lbarx %0,%y2\n\t" "nor %1,%0,%0\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
249 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
250 Возвращает original
```

<a id="sym-1620759"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 253 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 253–270

```
255 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
256 Объявляет — storage_type original, result;
257 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
260 Обновляет "lbarx %0,%y2\n\t" "nor %1,%0,%0\n\t" "stbcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
268 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
269 Возвращает result
```

<a id="sym-1620760"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 290 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 290–307

```
292 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
293 Объявляет — storage_type original, result;
294 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
297 Обновляет "lharx %0,%y2\n\t" "neg %1,%0\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
305 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
306 Возвращает original
```

<a id="sym-1620761"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 309 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 309–326

```
311 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
312 Объявляет — storage_type original, result;
313 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
316 Обновляет "lharx %0,%y2\n\t" "neg %1,%0\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
324 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
325 Возвращает result
```

<a id="sym-1620762"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 328 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 328–345

```
330 Объявляет — storage_type original, result;
331 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
332 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
335 Обновляет "lharx %0,%y2\n\t" "add %1,%0,%3\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
343 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
344 Возвращает result
```

<a id="sym-1620763"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 347 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 347–364

```
349 Объявляет — storage_type original, result;
350 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
351 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
354 Обновляет "lharx %0,%y2\n\t" "sub %1,%0,%3\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
362 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
363 Возвращает result
```

<a id="sym-1620764"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 366 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 366–383

```
368 Объявляет — storage_type original, result;
369 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
370 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
373 Обновляет "lharx %0,%y2\n\t" "and %1,%0,%3\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
381 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
382 Возвращает result
```

<a id="sym-1620765"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 385 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 385–402

```
387 Объявляет — storage_type original, result;
388 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
389 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
392 Обновляет "lharx %0,%y2\n\t" "or %1,%0,%3\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
400 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
401 Возвращает result
```

<a id="sym-1620766"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 404 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 404–421

```
406 Объявляет — storage_type original, result;
407 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
408 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
411 Обновляет "lharx %0,%y2\n\t" "xor %1,%0,%3\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
419 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
420 Возвращает result
```

<a id="sym-1620767"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 423 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 423–440

```
425 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
426 Объявляет — storage_type original, result;
427 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
430 Обновляет "lharx %0,%y2\n\t" "nor %1,%0,%0\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
438 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
439 Возвращает original
```

<a id="sym-1620768"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 442 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 442–459

```
444 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
445 Объявляет — storage_type original, result;
446 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
449 Обновляет "lharx %0,%y2\n\t" "nor %1,%0,%0\n\t" "sthcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
457 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
458 Возвращает result
```

<a id="sym-1620769"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 471 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 471–488

```
473 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
474 Объявляет — storage_type original, result;
475 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
478 Обновляет "lwarx %0,%y2\n\t" "neg %1,%0\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
486 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
487 Возвращает original
```

<a id="sym-1620770"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 490 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 490–507

```
492 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
493 Объявляет — storage_type original, result;
494 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
497 Обновляет "lwarx %0,%y2\n\t" "neg %1,%0\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
505 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
506 Возвращает result
```

<a id="sym-1620771"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 509 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 509–526

```
511 Объявляет — storage_type original, result;
512 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
513 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
516 Обновляет "lwarx %0,%y2\n\t" "add %1,%0,%3\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
524 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
525 Возвращает result
```

<a id="sym-1620772"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 528 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 528–545

```
530 Объявляет — storage_type original, result;
531 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
532 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
535 Обновляет "lwarx %0,%y2\n\t" "sub %1,%0,%3\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
543 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
544 Возвращает result
```

<a id="sym-1620773"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 547 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 547–564

```
549 Объявляет — storage_type original, result;
550 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
551 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
554 Обновляет "lwarx %0,%y2\n\t" "and %1,%0,%3\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
562 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
563 Возвращает result
```

<a id="sym-1620774"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 566 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 566–583

```
568 Объявляет — storage_type original, result;
569 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
570 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
573 Обновляет "lwarx %0,%y2\n\t" "or %1,%0,%3\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
581 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
582 Возвращает result
```

<a id="sym-1620775"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 585 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 585–602

```
587 Объявляет — storage_type original, result;
588 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
589 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
592 Обновляет "lwarx %0,%y2\n\t" "xor %1,%0,%3\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
600 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
601 Возвращает result
```

<a id="sym-1620776"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 604 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 604–621

```
606 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
607 Объявляет — storage_type original, result;
608 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
611 Обновляет "lwarx %0,%y2\n\t" "nor %1,%0,%0\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
619 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
620 Возвращает original
```

<a id="sym-1620777"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 623 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 623–640

```
625 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
626 Объявляет — storage_type original, result;
627 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
630 Обновляет "lwarx %0,%y2\n\t" "nor %1,%0,%0\n\t" "stwcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
638 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
639 Возвращает result
```

<a id="sym-1620778"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 658 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 658–675

```
660 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
661 Объявляет — storage_type original, result;
662 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
665 Обновляет "ldarx %0,%y2\n\t" "neg %1,%0\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
673 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
674 Возвращает original
```

<a id="sym-1620779"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 677 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 677–694

```
679 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
680 Объявляет — storage_type original, result;
681 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
684 Обновляет "ldarx %0,%y2\n\t" "neg %1,%0\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
692 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
693 Возвращает result
```

<a id="sym-1620780"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 696 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 696–713

```
698 Объявляет — storage_type original, result;
699 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
700 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
703 Обновляет "ldarx %0,%y2\n\t" "add %1,%0,%3\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
711 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
712 Возвращает result
```

<a id="sym-1620781"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 715 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 715–732

```
717 Объявляет — storage_type original, result;
718 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
719 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
722 Обновляет "ldarx %0,%y2\n\t" "sub %1,%0,%3\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
730 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
731 Возвращает result
```

<a id="sym-1620782"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 734 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 734–751

```
736 Объявляет — storage_type original, result;
737 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
738 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
741 Обновляет "ldarx %0,%y2\n\t" "and %1,%0,%3\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
749 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
750 Возвращает result
```

<a id="sym-1620783"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 753 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 753–770

```
755 Объявляет — storage_type original, result;
756 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
757 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
760 Обновляет "ldarx %0,%y2\n\t" "or %1,%0,%3\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
768 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
769 Возвращает result
```

<a id="sym-1620784"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 772 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 772–789

```
774 Объявляет — storage_type original, result;
775 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
776 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
779 Обновляет "ldarx %0,%y2\n\t" "xor %1,%0,%3\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z" (storage)
            : "b" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC
787 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
788 Возвращает result
```

<a id="sym-1620785"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 791 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 791–808

```
793 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
794 Объявляет — storage_type original, result;
795 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
798 Обновляет "ldarx %0,%y2\n\t" "nor %1,%0,%0\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
806 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
807 Возвращает original
```

<a id="sym-1620786"></a>

## boost::atomics::detail::extra_operations_gcc_ppc::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_ppc.hpp, строка 810 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_gcc_ppc::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 810–827

```
812 Вызывает core_arch_operations_gcc_ppc_base::fence_before(order)
813 Объявляет — storage_type original, result;
814 Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_PPC_ASM_LABEL("1")
817 Обновляет "ldarx %0,%y2\n\t" "nor %1,%0,%0\n\t" "stdcx. %1,%y2\n\t" BOOST_ATOMIC_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") операцией : "= с &b" (original), "=&b" (result), "+Z
825 Вызывает core_arch_operations_gcc_ppc_base::fence_after(order)
826 Возвращает result
```

<a id="sym-1620787"></a>

## boost::atomics::detail::extra_operations::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 55 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_negate(storage_type volatile & storage,memory_order)
```

AST · строки 55–61

```
57 Объявляет — storage_type original = storage;
58 Объявляет — temp_storage_type result;
59 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("negb", original, result)
60 Возвращает original
```

<a id="sym-1620788"></a>

## boost::atomics::detail::extra_operations::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 63 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_complement(storage_type volatile & storage,memory_order)
```

AST · строки 63–69

```
65 Объявляет — storage_type original = storage;
66 Объявляет — temp_storage_type result;
67 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("notb", original, result)
68 Возвращает original
```

<a id="sym-1620789"></a>

## boost::atomics::detail::extra_operations::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 71 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::negate(storage_type volatile & storage,memory_order)
```

AST · строки 71–77

```
73 Объявляет — storage_type original = storage;
74 Объявляет — temp_storage_type result;
75 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("negb", original, result)
76 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620790"></a>

## boost::atomics::detail::extra_operations::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 79 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_complement(storage_type volatile & storage,memory_order)
```

AST · строки 79–85

```
81 Объявляет — storage_type original = storage;
82 Объявляет — temp_storage_type result;
83 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("notb", original, result)
84 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620791"></a>

## boost::atomics::detail::extra_operations::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 102 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 102–108

```
104 Объявляет — storage_type original = storage;
105 Объявляет — temp_storage_type result;
106 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("andb", v, original, result)
107 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620792"></a>

## boost::atomics::detail::extra_operations::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 110 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 110–116

```
112 Объявляет — storage_type original = storage;
113 Объявляет — temp_storage_type result;
114 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("orb", v, original, result)
115 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620793"></a>

## boost::atomics::detail::extra_operations::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 118 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 118–124

```
120 Объявляет — storage_type original = storage;
121 Объявляет — temp_storage_type result;
122 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("xorb", v, original, result)
123 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620794"></a>

## boost::atomics::detail::extra_operations::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 128 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 128–131

```
130 Возвращает !!negate(storage, order)
```

<a id="sym-1620795"></a>

## boost::atomics::detail::extra_operations::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 133 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 133–136

```
135 Возвращает !!bitwise_complement(storage, order)
```

<a id="sym-1620796"></a>

## boost::atomics::detail::extra_operations::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 138 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_add(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 138–160

```
140 Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
142   Операция — __asm__ __volatile__ ( "lock; incb %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
150 Иначе
152   Операция — __asm__ __volatile__ ( "lock; addb %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620797"></a>

## boost::atomics::detail::extra_operations::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 162 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_sub(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 162–184

```
164 Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
166   Операция — __asm__ __volatile__ ( "lock; decb %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
174 Иначе
176   Операция — __asm__ __volatile__ ( "lock; subb %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620798"></a>

## boost::atomics::detail::extra_operations::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 186 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_negate(storage_type volatile & storage,memory_order)
```

Границы Ctags · строки 186–195

```
188 Операция — __asm__ __volatile__ ( "lock; negb %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620799"></a>

## boost::atomics::detail::extra_operations::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 197 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_and(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 197–206

```
199 Операция — __asm__ __volatile__ ( "lock; andb %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620800"></a>

## boost::atomics::detail::extra_operations::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 208 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_or(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 208–217

```
210 Операция — __asm__ __volatile__ ( "lock; orb %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620801"></a>

## boost::atomics::detail::extra_operations::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 219 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_xor(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 219–228

```
221 Операция — __asm__ __volatile__ ( "lock; xorb %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620802"></a>

## boost::atomics::detail::extra_operations::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 230 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_complement(storage_type volatile & storage,memory_order)
```

Границы Ctags · строки 230–239

```
232 Операция — __asm__ __volatile__ ( "lock; notb %[storage]\n\t" : [storage] "+m" (storage) : : "memory" )
```

<a id="sym-1620803"></a>

## boost::atomics::detail::extra_operations::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 241 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::add_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 241–290

```
243 Объявляет — bool res;
244 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
245   Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
247     Операция — __asm__ __volatile__ ( "lock; incb %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : : "memory" )
255   Иначе
257     Операция — __asm__ __volatile__ ( "lock; addb %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "iq" (v) : "memory" )
265   Ветка препроцессора — #else
266     Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
268       Операция — __asm__ __volatile__ ( "lock; incb %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
277     Иначе
279       Операция — __asm__ __volatile__ ( "lock; addb %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
289 Возвращает res
```

<a id="sym-1620804"></a>

## boost::atomics::detail::extra_operations::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 292 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::sub_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 292–341

```
294 Объявляет — bool res;
295 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
296   Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
298     Операция — __asm__ __volatile__ ( "lock; decb %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : : "memory" )
306   Иначе
308     Операция — __asm__ __volatile__ ( "lock; subb %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "iq" (v) : "memory" )
316   Ветка препроцессора — #else
317     Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
319       Операция — __asm__ __volatile__ ( "lock; decb %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
328     Иначе
330       Операция — __asm__ __volatile__ ( "lock; subb %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
340 Возвращает res
```

<a id="sym-1620805"></a>

## boost::atomics::detail::extra_operations::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 343 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::and_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 343–365

```
345 Объявляет — bool res;
346 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
347   Операция — __asm__ __volatile__ ( "lock; andb %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "iq" (v) : "memory" )
354   Ветка препроцессора — #else
355     Операция — __asm__ __volatile__ ( "lock; andb %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
364 Возвращает res
```

<a id="sym-1620806"></a>

## boost::atomics::detail::extra_operations::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 367 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::or_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 367–389

```
369 Объявляет — bool res;
370 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
371   Операция — __asm__ __volatile__ ( "lock; orb %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "iq" (v) : "memory" )
378   Ветка препроцессора — #else
379     Операция — __asm__ __volatile__ ( "lock; orb %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
388 Возвращает res
```

<a id="sym-1620807"></a>

## boost::atomics::detail::extra_operations::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 391 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::xor_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 391–413

```
393 Объявляет — bool res;
394 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
395   Операция — __asm__ __volatile__ ( "lock; xorb %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "iq" (v) : "memory" )
402   Ветка препроцессора — #else
403     Операция — __asm__ __volatile__ ( "lock; xorb %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
412 Возвращает res
```

<a id="sym-1620808"></a>

## boost::atomics::detail::extra_operations::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 437 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_negate(storage_type volatile & storage,memory_order)
```

AST · строки 437–443

```
439 Объявляет — storage_type original = storage;
440 Объявляет — temp_storage_type result;
441 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("negw", original, result)
442 Возвращает original
```

<a id="sym-1620809"></a>

## boost::atomics::detail::extra_operations::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 445 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_complement(storage_type volatile & storage,memory_order)
```

AST · строки 445–451

```
447 Объявляет — storage_type original = storage;
448 Объявляет — temp_storage_type result;
449 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("notw", original, result)
450 Возвращает original
```

<a id="sym-1620810"></a>

## boost::atomics::detail::extra_operations::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 453 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::negate(storage_type volatile & storage,memory_order)
```

AST · строки 453–459

```
455 Объявляет — storage_type original = storage;
456 Объявляет — temp_storage_type result;
457 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("negw", original, result)
458 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620811"></a>

## boost::atomics::detail::extra_operations::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 461 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_complement(storage_type volatile & storage,memory_order)
```

AST · строки 461–467

```
463 Объявляет — storage_type original = storage;
464 Объявляет — temp_storage_type result;
465 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("notw", original, result)
466 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620812"></a>

## boost::atomics::detail::extra_operations::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 484 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 484–490

```
486 Объявляет — storage_type original = storage;
487 Объявляет — temp_storage_type result;
488 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("andw", v, original, result)
489 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620813"></a>

## boost::atomics::detail::extra_operations::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 492 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 492–498

```
494 Объявляет — storage_type original = storage;
495 Объявляет — temp_storage_type result;
496 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("orw", v, original, result)
497 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620814"></a>

## boost::atomics::detail::extra_operations::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 500 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 500–506

```
502 Объявляет — storage_type original = storage;
503 Объявляет — temp_storage_type result;
504 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("xorw", v, original, result)
505 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620815"></a>

## boost::atomics::detail::extra_operations::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 510 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 510–513

```
512 Возвращает !!negate(storage, order)
```

<a id="sym-1620816"></a>

## boost::atomics::detail::extra_operations::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 515 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 515–518

```
517 Возвращает !!bitwise_complement(storage, order)
```

<a id="sym-1620817"></a>

## boost::atomics::detail::extra_operations::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 520 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_add(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 520–542

```
522 Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
524   Операция — __asm__ __volatile__ ( "lock; incw %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
532 Иначе
534   Операция — __asm__ __volatile__ ( "lock; addw %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620818"></a>

## boost::atomics::detail::extra_operations::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 544 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_sub(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 544–566

```
546 Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
548   Операция — __asm__ __volatile__ ( "lock; decw %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
556 Иначе
558   Операция — __asm__ __volatile__ ( "lock; subw %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620819"></a>

## boost::atomics::detail::extra_operations::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 568 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_negate(storage_type volatile & storage,memory_order)
```

Границы Ctags · строки 568–577

```
570 Операция — __asm__ __volatile__ ( "lock; negw %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620820"></a>

## boost::atomics::detail::extra_operations::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 579 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_and(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 579–588

```
581 Операция — __asm__ __volatile__ ( "lock; andw %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620821"></a>

## boost::atomics::detail::extra_operations::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 590 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_or(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 590–599

```
592 Операция — __asm__ __volatile__ ( "lock; orw %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620822"></a>

## boost::atomics::detail::extra_operations::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 601 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_xor(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 601–610

```
603 Операция — __asm__ __volatile__ ( "lock; xorw %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620823"></a>

## boost::atomics::detail::extra_operations::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 612 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_complement(storage_type volatile & storage,memory_order)
```

Границы Ctags · строки 612–621

```
614 Операция — __asm__ __volatile__ ( "lock; notw %[storage]\n\t" : [storage] "+m" (storage) : : "memory" )
```

<a id="sym-1620824"></a>

## boost::atomics::detail::extra_operations::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 623 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::add_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 623–672

```
625 Объявляет — bool res;
626 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
627   Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
629     Операция — __asm__ __volatile__ ( "lock; incw %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : : "memory" )
637   Иначе
639     Операция — __asm__ __volatile__ ( "lock; addw %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "iq" (v) : "memory" )
647   Ветка препроцессора — #else
648     Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
650       Операция — __asm__ __volatile__ ( "lock; incw %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
659     Иначе
661       Операция — __asm__ __volatile__ ( "lock; addw %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
671 Возвращает res
```

<a id="sym-1620825"></a>

## boost::atomics::detail::extra_operations::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 674 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::sub_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 674–723

```
676 Объявляет — bool res;
677 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
678   Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
680     Операция — __asm__ __volatile__ ( "lock; decw %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : : "memory" )
688   Иначе
690     Операция — __asm__ __volatile__ ( "lock; subw %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "iq" (v) : "memory" )
698   Ветка препроцессора — #else
699     Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
701       Операция — __asm__ __volatile__ ( "lock; decw %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
710     Иначе
712       Операция — __asm__ __volatile__ ( "lock; subw %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
722 Возвращает res
```

<a id="sym-1620826"></a>

## boost::atomics::detail::extra_operations::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 725 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::and_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 725–747

```
727 Объявляет — bool res;
728 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
729   Операция — __asm__ __volatile__ ( "lock; andw %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "iq" (v) : "memory" )
736   Ветка препроцессора — #else
737     Операция — __asm__ __volatile__ ( "lock; andw %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
746 Возвращает res
```

<a id="sym-1620827"></a>

## boost::atomics::detail::extra_operations::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 749 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::or_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 749–771

```
751 Объявляет — bool res;
752 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
753   Операция — __asm__ __volatile__ ( "lock; orw %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "iq" (v) : "memory" )
760   Ветка препроцессора — #else
761     Операция — __asm__ __volatile__ ( "lock; orw %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
770 Возвращает res
```

<a id="sym-1620828"></a>

## boost::atomics::detail::extra_operations::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 773 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::xor_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 773–795

```
775 Объявляет — bool res;
776 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
777   Операция — __asm__ __volatile__ ( "lock; xorw %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "iq" (v) : "memory" )
784   Ветка препроцессора — #else
785     Операция — __asm__ __volatile__ ( "lock; xorw %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "iq" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
794 Возвращает res
```

<a id="sym-1620829"></a>

## boost::atomics::detail::extra_operations::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 797 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 797–819

```
799 Объявляет — bool res;
800 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
801   Операция — __asm__ __volatile__ ( "lock; btsw %[bit_number], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccc" (res) : [bit_number] "Kq" ((uint16_t)bit_number) : "memory" )
808   Ветка препроцессора — #else
809     Операция — __asm__ __volatile__ ( "lock; btsw %[bit_number], %[storage]\n\t" "setc %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [bit_number] "Kq" ((uint16_t)bit_number) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
818 Возвращает res
```

<a id="sym-1620830"></a>

## boost::atomics::detail::extra_operations::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 821 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 821–843

```
823 Объявляет — bool res;
824 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
825   Операция — __asm__ __volatile__ ( "lock; btrw %[bit_number], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccc" (res) : [bit_number] "Kq" ((uint16_t)bit_number) : "memory" )
832   Ветка препроцессора — #else
833     Операция — __asm__ __volatile__ ( "lock; btrw %[bit_number], %[storage]\n\t" "setc %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [bit_number] "Kq" ((uint16_t)bit_number) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
842 Возвращает res
```

<a id="sym-1620831"></a>

## boost::atomics::detail::extra_operations::bit_test_and_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 845 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_complement(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 845–867

```
847 Объявляет — bool res;
848 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
849   Операция — __asm__ __volatile__ ( "lock; btcw %[bit_number], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccc" (res) : [bit_number] "Kq" ((uint16_t)bit_number) : "memory" )
856   Ветка препроцессора — #else
857     Операция — __asm__ __volatile__ ( "lock; btcw %[bit_number], %[storage]\n\t" "setc %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [bit_number] "Kq" ((uint16_t)bit_number) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
866 Возвращает res
```

<a id="sym-1620832"></a>

## boost::atomics::detail::extra_operations::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 890 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_negate(storage_type volatile & storage,memory_order)
```

AST · строки 890–896

```
892 Объявляет — storage_type original = storage;
893 Объявляет — storage_type result;
894 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("negl", original, result)
895 Возвращает original
```

<a id="sym-1620833"></a>

## boost::atomics::detail::extra_operations::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 898 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_complement(storage_type volatile & storage,memory_order)
```

AST · строки 898–904

```
900 Объявляет — storage_type original = storage;
901 Объявляет — storage_type result;
902 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("notl", original, result)
903 Возвращает original
```

<a id="sym-1620834"></a>

## boost::atomics::detail::extra_operations::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 906 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::negate(storage_type volatile & storage,memory_order)
```

AST · строки 906–912

```
908 Объявляет — storage_type original = storage;
909 Объявляет — storage_type result;
910 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("negl", original, result)
911 Возвращает result
```

<a id="sym-1620835"></a>

## boost::atomics::detail::extra_operations::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 914 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_complement(storage_type volatile & storage,memory_order)
```

AST · строки 914–920

```
916 Объявляет — storage_type original = storage;
917 Объявляет — storage_type result;
918 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("notl", original, result)
919 Возвращает result
```

<a id="sym-1620836"></a>

## boost::atomics::detail::extra_operations::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 937 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 937–943

```
939 Объявляет — storage_type original = storage;
940 Объявляет — storage_type result;
941 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("andl", v, original, result)
942 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620837"></a>

## boost::atomics::detail::extra_operations::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 945 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 945–951

```
947 Объявляет — storage_type original = storage;
948 Объявляет — storage_type result;
949 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("orl", v, original, result)
950 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620838"></a>

## boost::atomics::detail::extra_operations::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 953 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 953–959

```
955 Объявляет — storage_type original = storage;
956 Объявляет — storage_type result;
957 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("xorl", v, original, result)
958 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620839"></a>

## boost::atomics::detail::extra_operations::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 963 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 963–966

```
965 Возвращает !!negate(storage, order)
```

<a id="sym-1620840"></a>

## boost::atomics::detail::extra_operations::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 968 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 968–971

```
970 Возвращает !!bitwise_complement(storage, order)
```

<a id="sym-1620841"></a>

## boost::atomics::detail::extra_operations::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 973 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_add(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 973–995

```
975 Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
977   Операция — __asm__ __volatile__ ( "lock; incl %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
985 Иначе
987   Операция — __asm__ __volatile__ ( "lock; addl %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "ir" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620842"></a>

## boost::atomics::detail::extra_operations::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 997 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_sub(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 997–1019

```
999 Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1001   Операция — __asm__ __volatile__ ( "lock; decl %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1009 Иначе
1011   Операция — __asm__ __volatile__ ( "lock; subl %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "ir" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620843"></a>

## boost::atomics::detail::extra_operations::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1021 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_negate(storage_type volatile & storage,memory_order)
```

Границы Ctags · строки 1021–1030

```
1023 Операция — __asm__ __volatile__ ( "lock; negl %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620844"></a>

## boost::atomics::detail::extra_operations::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1032 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_and(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1032–1041

```
1034 Операция — __asm__ __volatile__ ( "lock; andl %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "ir" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620845"></a>

## boost::atomics::detail::extra_operations::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1043 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_or(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1043–1052

```
1045 Операция — __asm__ __volatile__ ( "lock; orl %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "ir" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620846"></a>

## boost::atomics::detail::extra_operations::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1054 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_xor(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1054–1063

```
1056 Операция — __asm__ __volatile__ ( "lock; xorl %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "ir" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620847"></a>

## boost::atomics::detail::extra_operations::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1065 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_complement(storage_type volatile & storage,memory_order)
```

Границы Ctags · строки 1065–1074

```
1067 Операция — __asm__ __volatile__ ( "lock; notl %[storage]\n\t" : [storage] "+m" (storage) : : "memory" )
```

<a id="sym-1620848"></a>

## boost::atomics::detail::extra_operations::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1076 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::add_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1076–1125

```
1078 Объявляет — bool res;
1079 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1080   Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1082     Операция — __asm__ __volatile__ ( "lock; incl %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : : "memory" )
1090   Иначе
1092     Операция — __asm__ __volatile__ ( "lock; addl %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "ir" (v) : "memory" )
1100   Ветка препроцессора — #else
1101     Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1103       Операция — __asm__ __volatile__ ( "lock; incl %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1112     Иначе
1114       Операция — __asm__ __volatile__ ( "lock; addl %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "ir" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1124 Возвращает res
```

<a id="sym-1620849"></a>

## boost::atomics::detail::extra_operations::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1127 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::sub_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1127–1176

```
1129 Объявляет — bool res;
1130 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1131   Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1133     Операция — __asm__ __volatile__ ( "lock; decl %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : : "memory" )
1141   Иначе
1143     Операция — __asm__ __volatile__ ( "lock; subl %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "ir" (v) : "memory" )
1151   Ветка препроцессора — #else
1152     Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1154       Операция — __asm__ __volatile__ ( "lock; decl %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1163     Иначе
1165       Операция — __asm__ __volatile__ ( "lock; subl %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "ir" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1175 Возвращает res
```

<a id="sym-1620850"></a>

## boost::atomics::detail::extra_operations::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1178 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::and_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1178–1200

```
1180 Объявляет — bool res;
1181 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1182   Операция — __asm__ __volatile__ ( "lock; andl %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "ir" (v) : "memory" )
1189   Ветка препроцессора — #else
1190     Операция — __asm__ __volatile__ ( "lock; andl %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "ir" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1199 Возвращает res
```

<a id="sym-1620851"></a>

## boost::atomics::detail::extra_operations::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1202 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::or_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1202–1224

```
1204 Объявляет — bool res;
1205 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1206   Операция — __asm__ __volatile__ ( "lock; orl %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "ir" (v) : "memory" )
1213   Ветка препроцессора — #else
1214     Операция — __asm__ __volatile__ ( "lock; orl %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "ir" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1223 Возвращает res
```

<a id="sym-1620852"></a>

## boost::atomics::detail::extra_operations::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1226 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::xor_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1226–1248

```
1228 Объявляет — bool res;
1229 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1230   Операция — __asm__ __volatile__ ( "lock; xorl %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "ir" (v) : "memory" )
1237   Ветка препроцессора — #else
1238     Операция — __asm__ __volatile__ ( "lock; xorl %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "ir" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1247 Возвращает res
```

<a id="sym-1620853"></a>

## boost::atomics::detail::extra_operations::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1250 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 1250–1272

```
1252 Объявляет — bool res;
1253 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1254   Операция — __asm__ __volatile__ ( "lock; btsl %[bit_number], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccc" (res) : [bit_number] "Kr" ((uint32_t)bit_number) : "memory" )
1261   Ветка препроцессора — #else
1262     Операция — __asm__ __volatile__ ( "lock; btsl %[bit_number], %[storage]\n\t" "setc %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [bit_number] "Kr" ((uint32_t)bit_number) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1271 Возвращает res
```

<a id="sym-1620854"></a>

## boost::atomics::detail::extra_operations::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1274 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 1274–1296

```
1276 Объявляет — bool res;
1277 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1278   Операция — __asm__ __volatile__ ( "lock; btrl %[bit_number], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccc" (res) : [bit_number] "Kr" ((uint32_t)bit_number) : "memory" )
1285   Ветка препроцессора — #else
1286     Операция — __asm__ __volatile__ ( "lock; btrl %[bit_number], %[storage]\n\t" "setc %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [bit_number] "Kr" ((uint32_t)bit_number) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1295 Возвращает res
```

<a id="sym-1620855"></a>

## boost::atomics::detail::extra_operations::bit_test_and_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1298 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_complement(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 1298–1320

```
1300 Объявляет — bool res;
1301 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1302   Операция — __asm__ __volatile__ ( "lock; btcl %[bit_number], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccc" (res) : [bit_number] "Kr" ((uint32_t)bit_number) : "memory" )
1309   Ветка препроцессора — #else
1310     Операция — __asm__ __volatile__ ( "lock; btcl %[bit_number], %[storage]\n\t" "setc %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [bit_number] "Kr" ((uint32_t)bit_number) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1319 Возвращает res
```

<a id="sym-1620856"></a>

## boost::atomics::detail::extra_operations::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1345 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_negate(storage_type volatile & storage,memory_order)
```

AST · строки 1345–1351

```
1347 Объявляет — storage_type original = storage;
1348 Объявляет — storage_type result;
1349 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("negq", original, result)
1350 Возвращает original
```

<a id="sym-1620857"></a>

## boost::atomics::detail::extra_operations::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1353 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_complement(storage_type volatile & storage,memory_order)
```

AST · строки 1353–1359

```
1355 Объявляет — storage_type original = storage;
1356 Объявляет — storage_type result;
1357 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("notq", original, result)
1358 Возвращает original
```

<a id="sym-1620858"></a>

## boost::atomics::detail::extra_operations::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1361 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::negate(storage_type volatile & storage,memory_order)
```

AST · строки 1361–1367

```
1363 Объявляет — storage_type original = storage;
1364 Объявляет — storage_type result;
1365 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("negq", original, result)
1366 Возвращает result
```

<a id="sym-1620859"></a>

## boost::atomics::detail::extra_operations::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1369 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_complement(storage_type volatile & storage,memory_order)
```

AST · строки 1369–1375

```
1371 Объявляет — storage_type original = storage;
1372 Объявляет — storage_type result;
1373 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("notq", original, result)
1374 Возвращает result
```

<a id="sym-1620860"></a>

## boost::atomics::detail::extra_operations::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1392 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_and(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 1392–1398

```
1394 Объявляет — storage_type original = storage;
1395 Объявляет — storage_type result;
1396 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("andq", v, original, result)
1397 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620861"></a>

## boost::atomics::detail::extra_operations::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1400 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_or(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 1400–1406

```
1402 Объявляет — storage_type original = storage;
1403 Объявляет — storage_type result;
1404 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("orq", v, original, result)
1405 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620862"></a>

## boost::atomics::detail::extra_operations::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1408 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order)
```

AST · строки 1408–1414

```
1410 Объявляет — storage_type original = storage;
1411 Объявляет — storage_type result;
1412 Вызывает BOOST_ATOMIC_DETAIL_CAS_LOOP("xorq", v, original, result)
1413 Возвращает static_cast< storage_type >(result)
```

<a id="sym-1620863"></a>

## boost::atomics::detail::extra_operations::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1418 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1418–1421

```
1420 Возвращает !!negate(storage, order)
```

<a id="sym-1620864"></a>

## boost::atomics::detail::extra_operations::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1423 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 1423–1426

```
1425 Возвращает !!bitwise_complement(storage, order)
```

<a id="sym-1620865"></a>

## boost::atomics::detail::extra_operations::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1428 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_add(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1428–1450

```
1430 Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1432   Операция — __asm__ __volatile__ ( "lock; incq %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1440 Иначе
1442   Операция — __asm__ __volatile__ ( "lock; addq %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "er" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620866"></a>

## boost::atomics::detail::extra_operations::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1452 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_sub(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1452–1474

```
1454 Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1456   Операция — __asm__ __volatile__ ( "lock; decq %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1464 Иначе
1466   Операция — __asm__ __volatile__ ( "lock; subq %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "er" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620867"></a>

## boost::atomics::detail::extra_operations::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1476 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_negate(storage_type volatile & storage,memory_order)
```

Границы Ctags · строки 1476–1485

```
1478 Операция — __asm__ __volatile__ ( "lock; negq %[storage]\n\t" : [storage] "+m" (storage) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620868"></a>

## boost::atomics::detail::extra_operations::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1487 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_and(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1487–1496

```
1489 Операция — __asm__ __volatile__ ( "lock; andq %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "er" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620869"></a>

## boost::atomics::detail::extra_operations::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1498 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_or(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1498–1507

```
1500 Операция — __asm__ __volatile__ ( "lock; orq %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "er" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620870"></a>

## boost::atomics::detail::extra_operations::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1509 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_xor(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1509–1518

```
1511 Операция — __asm__ __volatile__ ( "lock; xorq %[argument], %[storage]\n\t" : [storage] "+m" (storage) : [argument] "er" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
```

<a id="sym-1620871"></a>

## boost::atomics::detail::extra_operations::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1520 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_complement(storage_type volatile & storage,memory_order)
```

Границы Ctags · строки 1520–1529

```
1522 Операция — __asm__ __volatile__ ( "lock; notq %[storage]\n\t" : [storage] "+m" (storage) : : "memory" )
```

<a id="sym-1620872"></a>

## boost::atomics::detail::extra_operations::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1531 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::add_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1531–1580

```
1533 Объявляет — bool res;
1534 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1535   Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1537     Операция — __asm__ __volatile__ ( "lock; incq %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : : "memory" )
1545   Иначе
1547     Операция — __asm__ __volatile__ ( "lock; addq %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "er" (v) : "memory" )
1555   Ветка препроцессора — #else
1556     Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1558       Операция — __asm__ __volatile__ ( "lock; incq %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1567     Иначе
1569       Операция — __asm__ __volatile__ ( "lock; addq %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "er" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1579 Возвращает res
```

<a id="sym-1620873"></a>

## boost::atomics::detail::extra_operations::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1582 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::sub_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1582–1631

```
1584 Объявляет — bool res;
1585 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1586   Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1588     Операция — __asm__ __volatile__ ( "lock; decq %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : : "memory" )
1596   Иначе
1598     Операция — __asm__ __volatile__ ( "lock; subq %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "er" (v) : "memory" )
1606   Ветка препроцессора — #else
1607     Если (BOOST_ATOMIC_DETAIL_IS_CONSTANT(v) && v == 1)
1609       Операция — __asm__ __volatile__ ( "lock; decq %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1618     Иначе
1620       Операция — __asm__ __volatile__ ( "lock; subq %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "er" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1630 Возвращает res
```

<a id="sym-1620874"></a>

## boost::atomics::detail::extra_operations::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1633 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::and_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1633–1655

```
1635 Объявляет — bool res;
1636 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1637   Операция — __asm__ __volatile__ ( "lock; andq %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "er" (v) : "memory" )
1644   Ветка препроцессора — #else
1645     Операция — __asm__ __volatile__ ( "lock; andq %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "er" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1654 Возвращает res
```

<a id="sym-1620875"></a>

## boost::atomics::detail::extra_operations::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1657 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::or_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1657–1679

```
1659 Объявляет — bool res;
1660 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1661   Операция — __asm__ __volatile__ ( "lock; orq %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "er" (v) : "memory" )
1668   Ветка препроцессора — #else
1669     Операция — __asm__ __volatile__ ( "lock; orq %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "er" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1678 Возвращает res
```

<a id="sym-1620876"></a>

## boost::atomics::detail::extra_operations::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1681 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::xor_and_test(storage_type volatile & storage,storage_type v,memory_order)
```

Границы Ctags · строки 1681–1703

```
1683 Объявляет — bool res;
1684 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1685   Операция — __asm__ __volatile__ ( "lock; xorq %[argument], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccnz" (res) : [argument] "er" (v) : "memory" )
1692   Ветка препроцессора — #else
1693     Операция — __asm__ __volatile__ ( "lock; xorq %[argument], %[storage]\n\t" "setnz %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [argument] "er" (v) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1702 Возвращает res
```

<a id="sym-1620877"></a>

## boost::atomics::detail::extra_operations::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1705 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 1705–1727

```
1707 Объявляет — bool res;
1708 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1709   Операция — __asm__ __volatile__ ( "lock; btsq %[bit_number], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccc" (res) : [bit_number] "Kr" ((uint64_t)bit_number) : "memory" )
1716   Ветка препроцессора — #else
1717     Операция — __asm__ __volatile__ ( "lock; btsq %[bit_number], %[storage]\n\t" "setc %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [bit_number] "Kr" ((uint64_t)bit_number) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1726 Возвращает res
```

<a id="sym-1620878"></a>

## boost::atomics::detail::extra_operations::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1729 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 1729–1751

```
1731 Объявляет — bool res;
1732 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1733   Операция — __asm__ __volatile__ ( "lock; btrq %[bit_number], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccc" (res) : [bit_number] "Kr" ((uint64_t)bit_number) : "memory" )
1740   Ветка препроцессора — #else
1741     Операция — __asm__ __volatile__ ( "lock; btrq %[bit_number], %[storage]\n\t" "setc %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [bit_number] "Kr" ((uint64_t)bit_number) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1750 Возвращает res
```

<a id="sym-1620879"></a>

## boost::atomics::detail::extra_operations::bit_test_and_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_gcc_x86.hpp, строка 1753 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_complement(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 1753–1775

```
1755 Объявляет — bool res;
1756 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ASM_HAS_FLAG_OUTPUTS)
1757   Операция — __asm__ __volatile__ ( "lock; btcq %[bit_number], %[storage]\n\t" : [storage] "+m" (storage), [result] "=@ccc" (res) : [bit_number] "Kr" ((uint64_t)bit_number) : "memory" )
1764   Ветка препроцессора — #else
1765     Операция — __asm__ __volatile__ ( "lock; btcq %[bit_number], %[storage]\n\t" "setc %[result]\n\t" : [storage] "+m" (storage), [result] "=q" (res) : [bit_number] "Kr" ((uint64_t)bit_number) : BOOST_ATOMIC_DETAIL_ASM_CLOBBER_CC_COMMA "memory" )
1774 Возвращает res
```

<a id="sym-1620880"></a>

## boost::atomics::detail::extra_operations_generic::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 42 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST · строки 42–48

```
44 Объявляет — storage_type old_val;
45 Вызывает atomics::detail::non_atomic_load(storage, old_val)
46 Цикл с условием — while (!base_type::compare_exchange_weak(storage, old_val, atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(-old_val)), order, memory_order_relaxed))
47 Возвращает old_val
```

<a id="sym-1620881"></a>

## boost::atomics::detail::extra_operations_generic::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 50 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::negate(storage_type volatile & storage,memory_order order)
```

AST · строки 50–60

```
52 Объявляет — storage_type old_val, new_val;
53 Вызывает atomics::detail::non_atomic_load(storage, old_val)
54 Тело цикла — do
56   Записывает в new_val значение atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(-old_val))
54 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_val, new_val, order, memory_order_relaxed))
59 Возвращает new_val
```

<a id="sym-1620882"></a>

## boost::atomics::detail::extra_operations_generic::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 62 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 62–65

```
64 Возвращает base_type::fetch_add(storage, v, order) + v
```

<a id="sym-1620883"></a>

## boost::atomics::detail::extra_operations_generic::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 67 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 67–70

```
69 Возвращает base_type::fetch_sub(storage, v, order) - v
```

<a id="sym-1620884"></a>

## boost::atomics::detail::extra_operations_generic::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 72 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 72–75

```
74 Возвращает base_type::fetch_and(storage, v, order) & v
```

<a id="sym-1620885"></a>

## boost::atomics::detail::extra_operations_generic::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 77 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 77–80

```
79 Возвращает base_type::fetch_or(storage, v, order) | v
```

<a id="sym-1620886"></a>

## boost::atomics::detail::extra_operations_generic::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 82 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 82–85

```
84 Возвращает base_type::fetch_xor(storage, v, order) ^ v
```

<a id="sym-1620887"></a>

## boost::atomics::detail::extra_operations_generic::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 87 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST · строки 87–90

```
89 Возвращает base_type::fetch_xor(storage, atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(~static_cast< emulated_storage_type >(0u))), order)
```

<a id="sym-1620888"></a>

## boost::atomics::detail::extra_operations_generic::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 92 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST · строки 92–96

```
94 Объявляет — const storage_type mask = atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(~static_cast< emulated_storage_type >(0u)));
95 Возвращает base_type::fetch_xor(storage, mask, order) ^ mask
```

<a id="sym-1620889"></a>

## boost::atomics::detail::extra_operations_generic::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 98 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_add(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::fetch_add с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 98–101

```
100 Вызывает base_type::fetch_add(storage, v, order)
```

<a id="sym-1620890"></a>

## boost::atomics::detail::extra_operations_generic::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 103 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::fetch_sub с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 103–106

```
105 Вызывает base_type::fetch_sub(storage, v, order)
```

<a id="sym-1620891"></a>

## boost::atomics::detail::extra_operations_generic::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 108 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_negate(storage_type volatile & storage,memory_order order)
```

Передаёт управление fetch_negate с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 108–111

```
110 Вызывает fetch_negate(storage, order)
```

<a id="sym-1620892"></a>

## boost::atomics::detail::extra_operations_generic::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 113 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_and(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::fetch_and с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 113–116

```
115 Вызывает base_type::fetch_and(storage, v, order)
```

<a id="sym-1620893"></a>

## boost::atomics::detail::extra_operations_generic::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 118 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_or(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::fetch_or с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 118–121

```
120 Вызывает base_type::fetch_or(storage, v, order)
```

<a id="sym-1620894"></a>

## boost::atomics::detail::extra_operations_generic::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 123 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::fetch_xor с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 123–126

```
125 Вызывает base_type::fetch_xor(storage, v, order)
```

<a id="sym-1620895"></a>

## boost::atomics::detail::extra_operations_generic::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 128 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_complement(storage_type volatile & storage,memory_order order)
```

Передаёт управление fetch_complement с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 128–131

```
130 Вызывает fetch_complement(storage, order)
```

<a id="sym-1620896"></a>

## boost::atomics::detail::extra_operations_generic::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 133 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::add_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 133–136

```
135 Возвращает !!static_cast< emulated_storage_type >(add(storage, v, order))
```

<a id="sym-1620897"></a>

## boost::atomics::detail::extra_operations_generic::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 138 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::sub_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 138–141

```
140 Возвращает !!static_cast< emulated_storage_type >(sub(storage, v, order))
```

<a id="sym-1620898"></a>

## boost::atomics::detail::extra_operations_generic::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 143 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 143–146

```
145 Возвращает !!negate(storage, order)
```

<a id="sym-1620899"></a>

## boost::atomics::detail::extra_operations_generic::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 148 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::and_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 148–151

```
150 Возвращает !!bitwise_and(storage, v, order)
```

<a id="sym-1620900"></a>

## boost::atomics::detail::extra_operations_generic::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 153 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::or_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 153–156

```
155 Возвращает !!bitwise_or(storage, v, order)
```

<a id="sym-1620901"></a>

## boost::atomics::detail::extra_operations_generic::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 158 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::xor_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 158–161

```
160 Возвращает !!bitwise_xor(storage, v, order)
```

<a id="sym-1620902"></a>

## boost::atomics::detail::extra_operations_generic::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 163 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 163–166

```
165 Возвращает !!static_cast< emulated_storage_type >(bitwise_complement(storage, order))
```

<a id="sym-1620903"></a>

## boost::atomics::detail::extra_operations_generic::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 168 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 168–173

```
170 Объявляет — const storage_type mask = atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(static_cast< emulated_storage_type >(1u) << bit_number));
171 Объявляет — storage_type old_val = base_type::fetch_or(storage, mask, order);
172 Возвращает !!(old_val & mask)
```

<a id="sym-1620904"></a>

## boost::atomics::detail::extra_operations_generic::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 175 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 175–180

```
177 Объявляет — const storage_type mask = atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(static_cast< emulated_storage_type >(1u) << bit_number));
178 Объявляет — storage_type old_val = base_type::fetch_and(storage, ~mask, order);
179 Возвращает !!(old_val & mask)
```

<a id="sym-1620905"></a>

## boost::atomics::detail::extra_operations_generic::bit_test_and_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 182 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::bit_test_and_complement(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 182–187

```
184 Объявляет — const storage_type mask = atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(static_cast< emulated_storage_type >(1u) << bit_number));
185 Объявляет — storage_type old_val = base_type::fetch_xor(storage, mask, order);
186 Возвращает !!(old_val & mask)
```

<a id="sym-1620906"></a>

## boost::atomics::detail::extra_operations_generic::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 199 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST · строки 199–205

```
201 Объявляет — storage_type old_val;
202 Вызывает atomics::detail::non_atomic_load(storage, old_val)
203 Цикл с условием — while (!base_type::compare_exchange_weak(storage, old_val, atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(-old_val)), order, memory_order_relaxed))
204 Возвращает old_val
```

<a id="sym-1620907"></a>

## boost::atomics::detail::extra_operations_generic::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 207 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::negate(storage_type volatile & storage,memory_order order)
```

AST · строки 207–217

```
209 Объявляет — storage_type old_val, new_val;
210 Вызывает atomics::detail::non_atomic_load(storage, old_val)
211 Тело цикла — do
213   Записывает в new_val значение atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(-old_val))
211 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_val, new_val, order, memory_order_relaxed))
216 Возвращает new_val
```

<a id="sym-1620908"></a>

## boost::atomics::detail::extra_operations_generic::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 219 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::add(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 219–229

```
221 Объявляет — storage_type old_val, new_val;
222 Вызывает atomics::detail::non_atomic_load(storage, old_val)
223 Тело цикла — do
225   Записывает в new_val значение atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(old_val + v))
223 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_val, new_val, order, memory_order_relaxed))
228 Возвращает new_val
```

<a id="sym-1620909"></a>

## boost::atomics::detail::extra_operations_generic::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 231 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::sub(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 231–241

```
233 Объявляет — storage_type old_val, new_val;
234 Вызывает atomics::detail::non_atomic_load(storage, old_val)
235 Тело цикла — do
237   Записывает в new_val значение atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(old_val - v))
235 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_val, new_val, order, memory_order_relaxed))
240 Возвращает new_val
```

<a id="sym-1620910"></a>

## boost::atomics::detail::extra_operations_generic::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 243 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 243–253

```
245 Объявляет — storage_type old_val, new_val;
246 Вызывает atomics::detail::non_atomic_load(storage, old_val)
247 Тело цикла — do
249   Записывает в new_val значение atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(old_val & v))
247 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_val, new_val, order, memory_order_relaxed))
252 Возвращает new_val
```

<a id="sym-1620911"></a>

## boost::atomics::detail::extra_operations_generic::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 255 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 255–265

```
257 Объявляет — storage_type old_val, new_val;
258 Вызывает atomics::detail::non_atomic_load(storage, old_val)
259 Тело цикла — do
261   Записывает в new_val значение atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(old_val | v))
259 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_val, new_val, order, memory_order_relaxed))
264 Возвращает new_val
```

<a id="sym-1620912"></a>

## boost::atomics::detail::extra_operations_generic::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 267 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST · строки 267–277

```
269 Объявляет — storage_type old_val, new_val;
270 Вызывает atomics::detail::non_atomic_load(storage, old_val)
271 Тело цикла — do
273   Записывает в new_val значение atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(old_val ^ v))
271 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_val, new_val, order, memory_order_relaxed))
276 Возвращает new_val
```

<a id="sym-1620913"></a>

## boost::atomics::detail::extra_operations_generic::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 279 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST · строки 279–282

```
281 Возвращает base_type::fetch_xor(storage, atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(~static_cast< emulated_storage_type >(0u))), order)
```

<a id="sym-1620914"></a>

## boost::atomics::detail::extra_operations_generic::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 284 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations_generic::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST · строки 284–287

```
286 Возвращает bitwise_xor(storage, atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(~static_cast< emulated_storage_type >(0u))), order)
```

<a id="sym-1620915"></a>

## boost::atomics::detail::extra_operations_generic::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 289 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_add(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::fetch_add с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 289–292

```
291 Вызывает base_type::fetch_add(storage, v, order)
```

<a id="sym-1620916"></a>

## boost::atomics::detail::extra_operations_generic::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 294 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::fetch_sub с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 294–297

```
296 Вызывает base_type::fetch_sub(storage, v, order)
```

<a id="sym-1620917"></a>

## boost::atomics::detail::extra_operations_generic::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 299 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_negate(storage_type volatile & storage,memory_order order)
```

Передаёт управление fetch_negate с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 299–302

```
301 Вызывает fetch_negate(storage, order)
```

<a id="sym-1620918"></a>

## boost::atomics::detail::extra_operations_generic::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 304 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_and(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::fetch_and с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 304–307

```
306 Вызывает base_type::fetch_and(storage, v, order)
```

<a id="sym-1620919"></a>

## boost::atomics::detail::extra_operations_generic::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 309 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_or(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::fetch_or с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 309–312

```
311 Вызывает base_type::fetch_or(storage, v, order)
```

<a id="sym-1620920"></a>

## boost::atomics::detail::extra_operations_generic::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 314 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

Передаёт управление base_type::fetch_xor с аргументами storage, v, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 314–317

```
316 Вызывает base_type::fetch_xor(storage, v, order)
```

<a id="sym-1620921"></a>

## boost::atomics::detail::extra_operations_generic::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 319 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations_generic::opaque_complement(storage_type volatile & storage,memory_order order)
```

Передаёт управление fetch_complement с аргументами storage, order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 319–322

```
321 Вызывает fetch_complement(storage, order)
```

<a id="sym-1620922"></a>

## boost::atomics::detail::extra_operations_generic::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 324 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::add_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 324–327

```
326 Возвращает !!static_cast< emulated_storage_type >(add(storage, v, order))
```

<a id="sym-1620923"></a>

## boost::atomics::detail::extra_operations_generic::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 329 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::sub_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 329–332

```
331 Возвращает !!static_cast< emulated_storage_type >(sub(storage, v, order))
```

<a id="sym-1620924"></a>

## boost::atomics::detail::extra_operations_generic::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 334 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 334–337

```
336 Возвращает !!negate(storage, order)
```

<a id="sym-1620925"></a>

## boost::atomics::detail::extra_operations_generic::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 339 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::and_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 339–342

```
341 Возвращает !!bitwise_and(storage, v, order)
```

<a id="sym-1620926"></a>

## boost::atomics::detail::extra_operations_generic::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 344 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::or_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 344–347

```
346 Возвращает !!bitwise_or(storage, v, order)
```

<a id="sym-1620927"></a>

## boost::atomics::detail::extra_operations_generic::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 349 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::xor_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags · строки 349–352

```
351 Возвращает !!bitwise_xor(storage, v, order)
```

<a id="sym-1620928"></a>

## boost::atomics::detail::extra_operations_generic::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 354 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags · строки 354–357

```
356 Возвращает !!static_cast< emulated_storage_type >(bitwise_complement(storage, order))
```

<a id="sym-1620929"></a>

## boost::atomics::detail::extra_operations_generic::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 359 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 359–364

```
361 Объявляет — const storage_type mask = atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(static_cast< emulated_storage_type >(1u) << bit_number));
362 Объявляет — storage_type old_val = base_type::fetch_or(storage, mask, order);
363 Возвращает !!(old_val & mask)
```

<a id="sym-1620930"></a>

## boost::atomics::detail::extra_operations_generic::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 366 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 366–371

```
368 Объявляет — const storage_type mask = atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(static_cast< emulated_storage_type >(1u) << bit_number));
369 Объявляет — storage_type old_val = base_type::fetch_and(storage, ~mask, order);
370 Возвращает !!(old_val & mask)
```

<a id="sym-1620931"></a>

## boost::atomics::detail::extra_operations_generic::bit_test_and_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_generic.hpp, строка 373 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations_generic::bit_test_and_complement(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 373–378

```
375 Объявляет — const storage_type mask = atomics::detail::integral_extend< Signed, storage_type >(static_cast< emulated_storage_type >(static_cast< emulated_storage_type >(1u) << bit_number));
376 Объявляет — storage_type old_val = base_type::fetch_xor(storage, mask, order);
377 Возвращает !!(old_val & mask)
```

<a id="sym-1620932"></a>

## boost::atomics::detail::extra_operations::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_arm.hpp, строка 43 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 43–69

```
45 Ветка препроцессора — #if defined(BOOST_ATOMIC_INTERLOCKED_BTS_RELAXED) && defined(BOOST_ATOMIC_INTERLOCKED_BTS_ACQUIRE) && defined(BOOST_ATOMIC_INTERLOCKED_BTS_RELEASE)
46   Объявляет — bool result;
47   Выбор ветви — switch (order)
49     Ветка memory_order_relaxed
50       Записывает в result значение !!BOOST_ATOMIC_INTERLOCKED_BTS_RELAXED(&storage, bit_number)
51       Выходит из ближайшего цикла или switch — break;
52     Ветка memory_order_consume
53     Ветка memory_order_acquire
54       Записывает в result значение !!BOOST_ATOMIC_INTERLOCKED_BTS_ACQUIRE(&storage, bit_number)
55       Выходит из ближайшего цикла или switch — break;
56     Ветка memory_order_release
57       Записывает в result значение !!BOOST_ATOMIC_INTERLOCKED_BTS_RELEASE(&storage, bit_number)
58       Выходит из ближайшего цикла или switch — break;
59     Ветка memory_order_acq_rel
60     Ветка memory_order_seq_cst
61     Ветка default
62       Записывает в result значение !!BOOST_ATOMIC_INTERLOCKED_BTS(&storage, bit_number)
63       Выходит из ближайшего цикла или switch — break;
65   Возвращает result
66   Ветка препроцессора — #else
67     Возвращает !!BOOST_ATOMIC_INTERLOCKED_BTS(&storage, bit_number)
```

<a id="sym-1620933"></a>

## boost::atomics::detail::extra_operations::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_arm.hpp, строка 71 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 71–97

```
73 Ветка препроцессора — #if defined(BOOST_ATOMIC_INTERLOCKED_BTR_RELAXED) && defined(BOOST_ATOMIC_INTERLOCKED_BTR_ACQUIRE) && defined(BOOST_ATOMIC_INTERLOCKED_BTR_RELEASE)
74   Объявляет — bool result;
75   Выбор ветви — switch (order)
77     Ветка memory_order_relaxed
78       Записывает в result значение !!BOOST_ATOMIC_INTERLOCKED_BTR_RELAXED(&storage, bit_number)
79       Выходит из ближайшего цикла или switch — break;
80     Ветка memory_order_consume
81     Ветка memory_order_acquire
82       Записывает в result значение !!BOOST_ATOMIC_INTERLOCKED_BTR_ACQUIRE(&storage, bit_number)
83       Выходит из ближайшего цикла или switch — break;
84     Ветка memory_order_release
85       Записывает в result значение !!BOOST_ATOMIC_INTERLOCKED_BTR_RELEASE(&storage, bit_number)
86       Выходит из ближайшего цикла или switch — break;
87     Ветка memory_order_acq_rel
88     Ветка memory_order_seq_cst
89     Ветка default
90       Записывает в result значение !!BOOST_ATOMIC_INTERLOCKED_BTR(&storage, bit_number)
91       Выходит из ближайшего цикла или switch — break;
93   Возвращает result
94   Ветка препроцессора — #else
95     Возвращает !!BOOST_ATOMIC_INTERLOCKED_BTR(&storage, bit_number)
```

<a id="sym-1620934"></a>

## boost::atomics::detail::extra_operations::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 43 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 43–61

```
45 Вызывает base_type::fence_before(order)
46 Объявляет — storage_type old_val;
47 Фрагмент с неоднозначным синтаксисом — __asm
49 Объявляет — mov ecx, storage movzx eax, byte ptr [ecx] align 16 again: mov edx, eax neg dl lock cmpxchg byte ptr [ecx], dl jne again mov old_val, al
58 Операция — ;
59 Вызывает base_type::fence_after(order)
60 Возвращает old_val
```

<a id="sym-1620935"></a>

## boost::atomics::detail::extra_operations::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 63 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 63–81

```
65 Вызывает base_type::fence_before(order)
66 Объявляет — storage_type new_val;
67 Фрагмент с неоднозначным синтаксисом — __asm
69 Объявляет — mov ecx, storage movzx eax, byte ptr [ecx] align 16 again: mov edx, eax neg dl lock cmpxchg byte ptr [ecx], dl jne again mov new_val, dl
78 Операция — ;
79 Вызывает base_type::fence_after(order)
80 Возвращает new_val
```

<a id="sym-1620936"></a>

## boost::atomics::detail::extra_operations::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 83 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 83–102

```
85 Вызывает base_type::fence_before(order)
86 Объявляет — bool result;
87 Фрагмент с неоднозначным синтаксисом — __asm
89 Объявляет — mov ecx, storage movzx eax, byte ptr [ecx] align 16 again: mov edx, eax neg dl lock cmpxchg byte ptr [ecx], dl jne again test dl, dl setnz result };
100 Вызывает base_type::fence_after(order)
101 Возвращает result
```

<a id="sym-1620937"></a>

## boost::atomics::detail::extra_operations::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 104 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 104–119

```
106 Вызывает base_type::fence_before(order)
107 Фрагмент с неоднозначным синтаксисом — __asm
109 Объявляет — mov ecx, storage movzx eax, byte ptr [ecx] align 16 again: mov edx, eax neg dl lock cmpxchg byte ptr [ecx], dl jne again };
118 Вызывает base_type::fence_after(order)
```

<a id="sym-1620938"></a>

## boost::atomics::detail::extra_operations::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 121 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 121–140

```
123 Вызывает base_type::fence_before(order)
124 Фрагмент с неоднозначным синтаксисом — __asm
126 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, byte ptr [edi] align 16 again: mov dl, al and dl, cl lock cmpxchg byte ptr [edi], dl jne again mov v, dl
137 Операция — ;
138 Вызывает base_type::fence_after(order)
139 Возвращает v
```

<a id="sym-1620939"></a>

## boost::atomics::detail::extra_operations::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 142 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 142–161

```
144 Вызывает base_type::fence_before(order)
145 Фрагмент с неоднозначным синтаксисом — __asm
147 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, byte ptr [edi] align 16 again: mov dl, al or dl, cl lock cmpxchg byte ptr [edi], dl jne again mov v, dl
158 Операция — ;
159 Вызывает base_type::fence_after(order)
160 Возвращает v
```

<a id="sym-1620940"></a>

## boost::atomics::detail::extra_operations::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 163 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 163–182

```
165 Вызывает base_type::fence_before(order)
166 Фрагмент с неоднозначным синтаксисом — __asm
168 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, byte ptr [edi] align 16 again: mov dl, al xor dl, cl lock cmpxchg byte ptr [edi], dl jne again mov v, dl
179 Операция — ;
180 Вызывает base_type::fence_after(order)
181 Возвращает v
```

<a id="sym-1620941"></a>

## boost::atomics::detail::extra_operations::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 184 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 184–202

```
186 Вызывает base_type::fence_before(order)
187 Объявляет — storage_type old_val;
188 Фрагмент с неоднозначным синтаксисом — __asm
190 Объявляет — mov ecx, storage movzx eax, byte ptr [ecx] align 16 again: mov edx, eax not dl lock cmpxchg byte ptr [ecx], dl jne again mov old_val, al
199 Операция — ;
200 Вызывает base_type::fence_after(order)
201 Возвращает old_val
```

<a id="sym-1620942"></a>

## boost::atomics::detail::extra_operations::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 204 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 204–222

```
206 Вызывает base_type::fence_before(order)
207 Объявляет — storage_type new_val;
208 Фрагмент с неоднозначным синтаксисом — __asm
210 Объявляет — mov ecx, storage movzx eax, byte ptr [ecx] align 16 again: mov edx, eax not dl lock cmpxchg byte ptr [ecx], dl jne again mov new_val, dl
219 Операция — ;
220 Вызывает base_type::fence_after(order)
221 Возвращает new_val
```

<a id="sym-1620943"></a>

## boost::atomics::detail::extra_operations::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 224 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 224–243

```
226 Вызывает base_type::fence_before(order)
227 Объявляет — bool result;
228 Фрагмент с неоднозначным синтаксисом — __asm
230 Объявляет — mov ecx, storage movzx eax, byte ptr [ecx] align 16 again: mov edx, eax not dl lock cmpxchg byte ptr [ecx], dl jne again test dl, dl setnz result };
241 Вызывает base_type::fence_after(order)
242 Возвращает result
```

<a id="sym-1620944"></a>

## boost::atomics::detail::extra_operations::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 245 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_complement(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 245–260

```
247 Вызывает base_type::fence_before(order)
248 Фрагмент с неоднозначным синтаксисом — __asm
250 Объявляет — mov ecx, storage movzx eax, byte ptr [ecx] align 16 again: mov edx, eax not dl lock cmpxchg byte ptr [ecx], dl jne again };
259 Вызывает base_type::fence_after(order)
```

<a id="sym-1620945"></a>

## boost::atomics::detail::extra_operations::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 262 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_add(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 262–272

```
264 Вызывает base_type::fence_before(order)
265 Фрагмент с неоднозначным синтаксисом — __asm
267 Объявляет — mov edx, storage movzx eax, v lock add byte ptr [edx], al
270 Операция — ;
271 Вызывает base_type::fence_after(order)
```

<a id="sym-1620946"></a>

## boost::atomics::detail::extra_operations::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 274 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 274–284

```
276 Вызывает base_type::fence_before(order)
277 Фрагмент с неоднозначным синтаксисом — __asm
279 Объявляет — mov edx, storage movzx eax, v lock sub byte ptr [edx], al
282 Операция — ;
283 Вызывает base_type::fence_after(order)
```

<a id="sym-1620947"></a>

## boost::atomics::detail::extra_operations::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 286 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 286–295

```
288 Вызывает base_type::fence_before(order)
289 Фрагмент с неоднозначным синтаксисом — __asm
291 Объявляет — mov edx, storage lock neg byte ptr [edx]
293 Операция — ;
294 Вызывает base_type::fence_after(order)
```

<a id="sym-1620948"></a>

## boost::atomics::detail::extra_operations::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 297 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_and(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 297–307

```
299 Вызывает base_type::fence_before(order)
300 Фрагмент с неоднозначным синтаксисом — __asm
302 Объявляет — mov edx, storage movzx eax, v lock and byte ptr [edx], al
305 Операция — ;
306 Вызывает base_type::fence_after(order)
```

<a id="sym-1620949"></a>

## boost::atomics::detail::extra_operations::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 309 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_or(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 309–319

```
311 Вызывает base_type::fence_before(order)
312 Фрагмент с неоднозначным синтаксисом — __asm
314 Объявляет — mov edx, storage movzx eax, v lock or byte ptr [edx], al
317 Операция — ;
318 Вызывает base_type::fence_after(order)
```

<a id="sym-1620950"></a>

## boost::atomics::detail::extra_operations::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 321 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 321–331

```
323 Вызывает base_type::fence_before(order)
324 Фрагмент с неоднозначным синтаксисом — __asm
326 Объявляет — mov edx, storage movzx eax, v lock xor byte ptr [edx], al
329 Операция — ;
330 Вызывает base_type::fence_after(order)
```

<a id="sym-1620951"></a>

## boost::atomics::detail::extra_operations::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 333 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_complement(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 333–342

```
335 Вызывает base_type::fence_before(order)
336 Фрагмент с неоднозначным синтаксисом — __asm
338 Объявляет — mov edx, storage lock not byte ptr [edx]
340 Операция — ;
341 Вызывает base_type::fence_after(order)
```

<a id="sym-1620952"></a>

## boost::atomics::detail::extra_operations::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 344 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::add_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 344–357

```
346 Вызывает base_type::fence_before(order)
347 Объявляет — bool result;
348 Фрагмент с неоднозначным синтаксисом — __asm
350 Объявляет — mov edx, storage movzx eax, v lock add byte ptr [edx], al setnz result };
355 Вызывает base_type::fence_after(order)
356 Возвращает result
```

<a id="sym-1620953"></a>

## boost::atomics::detail::extra_operations::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 359 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::sub_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 359–372

```
361 Вызывает base_type::fence_before(order)
362 Объявляет — bool result;
363 Фрагмент с неоднозначным синтаксисом — __asm
365 Объявляет — mov edx, storage movzx eax, v lock sub byte ptr [edx], al setnz result };
370 Вызывает base_type::fence_after(order)
371 Возвращает result
```

<a id="sym-1620954"></a>

## boost::atomics::detail::extra_operations::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 374 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::and_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 374–387

```
376 Вызывает base_type::fence_before(order)
377 Объявляет — bool result;
378 Фрагмент с неоднозначным синтаксисом — __asm
380 Объявляет — mov edx, storage movzx eax, v lock and byte ptr [edx], al setnz result };
385 Вызывает base_type::fence_after(order)
386 Возвращает result
```

<a id="sym-1620955"></a>

## boost::atomics::detail::extra_operations::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 389 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::or_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 389–402

```
391 Вызывает base_type::fence_before(order)
392 Объявляет — bool result;
393 Фрагмент с неоднозначным синтаксисом — __asm
395 Объявляет — mov edx, storage movzx eax, v lock or byte ptr [edx], al setnz result };
400 Вызывает base_type::fence_after(order)
401 Возвращает result
```

<a id="sym-1620956"></a>

## boost::atomics::detail::extra_operations::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 404 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::xor_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 404–417

```
406 Вызывает base_type::fence_before(order)
407 Объявляет — bool result;
408 Фрагмент с неоднозначным синтаксисом — __asm
410 Объявляет — mov edx, storage movzx eax, v lock xor byte ptr [edx], al setnz result };
415 Вызывает base_type::fence_after(order)
416 Возвращает result
```

<a id="sym-1620957"></a>

## boost::atomics::detail::extra_operations::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 427 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 427–445

```
429 Вызывает base_type::fence_before(order)
430 Объявляет — storage_type old_val;
431 Фрагмент с неоднозначным синтаксисом — __asm
433 Объявляет — mov ecx, storage movzx eax, word ptr [ecx] align 16 again: mov edx, eax neg dx lock cmpxchg word ptr [ecx], dx jne again mov old_val, ax
442 Операция — ;
443 Вызывает base_type::fence_after(order)
444 Возвращает old_val
```

<a id="sym-1620958"></a>

## boost::atomics::detail::extra_operations::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 447 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 447–465

```
449 Вызывает base_type::fence_before(order)
450 Объявляет — storage_type new_val;
451 Фрагмент с неоднозначным синтаксисом — __asm
453 Объявляет — mov ecx, storage movzx eax, word ptr [ecx] align 16 again: mov edx, eax neg dx lock cmpxchg word ptr [ecx], dx jne again mov new_val, dx
462 Операция — ;
463 Вызывает base_type::fence_after(order)
464 Возвращает new_val
```

<a id="sym-1620959"></a>

## boost::atomics::detail::extra_operations::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 467 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 467–486

```
469 Вызывает base_type::fence_before(order)
470 Объявляет — bool result;
471 Фрагмент с неоднозначным синтаксисом — __asm
473 Объявляет — mov ecx, storage movzx eax, word ptr [ecx] align 16 again: mov edx, eax neg dx lock cmpxchg word ptr [ecx], dx jne again test dx, dx setnz result };
484 Вызывает base_type::fence_after(order)
485 Возвращает result
```

<a id="sym-1620960"></a>

## boost::atomics::detail::extra_operations::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 488 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 488–503

```
490 Вызывает base_type::fence_before(order)
491 Фрагмент с неоднозначным синтаксисом — __asm
493 Объявляет — mov ecx, storage movzx eax, word ptr [ecx] align 16 again: mov edx, eax neg dx lock cmpxchg word ptr [ecx], dx jne again };
502 Вызывает base_type::fence_after(order)
```

<a id="sym-1620961"></a>

## boost::atomics::detail::extra_operations::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 505 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 505–524

```
507 Вызывает base_type::fence_before(order)
508 Фрагмент с неоднозначным синтаксисом — __asm
510 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, word ptr [edi] align 16 again: mov dx, ax and dx, cx lock cmpxchg word ptr [edi], dx jne again mov v, dx
521 Операция — ;
522 Вызывает base_type::fence_after(order)
523 Возвращает v
```

<a id="sym-1620962"></a>

## boost::atomics::detail::extra_operations::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 526 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 526–545

```
528 Вызывает base_type::fence_before(order)
529 Фрагмент с неоднозначным синтаксисом — __asm
531 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, word ptr [edi] align 16 again: mov dx, ax or dx, cx lock cmpxchg word ptr [edi], dx jne again mov v, dx
542 Операция — ;
543 Вызывает base_type::fence_after(order)
544 Возвращает v
```

<a id="sym-1620963"></a>

## boost::atomics::detail::extra_operations::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 547 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 547–566

```
549 Вызывает base_type::fence_before(order)
550 Фрагмент с неоднозначным синтаксисом — __asm
552 Объявляет — mov edi, storage movzx ecx, v xor edx, edx movzx eax, word ptr [edi] align 16 again: mov dx, ax xor dx, cx lock cmpxchg word ptr [edi], dx jne again mov v, dx
563 Операция — ;
564 Вызывает base_type::fence_after(order)
565 Возвращает v
```

<a id="sym-1620964"></a>

## boost::atomics::detail::extra_operations::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 568 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 568–586

```
570 Вызывает base_type::fence_before(order)
571 Объявляет — storage_type old_val;
572 Фрагмент с неоднозначным синтаксисом — __asm
574 Объявляет — mov ecx, storage movzx eax, word ptr [ecx] align 16 again: mov edx, eax not dx lock cmpxchg word ptr [ecx], dx jne again mov old_val, ax
583 Операция — ;
584 Вызывает base_type::fence_after(order)
585 Возвращает old_val
```

<a id="sym-1620965"></a>

## boost::atomics::detail::extra_operations::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 588 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 588–606

```
590 Вызывает base_type::fence_before(order)
591 Объявляет — storage_type new_val;
592 Фрагмент с неоднозначным синтаксисом — __asm
594 Объявляет — mov ecx, storage movzx eax, word ptr [ecx] align 16 again: mov edx, eax not dx lock cmpxchg word ptr [ecx], dx jne again mov new_val, dx
603 Операция — ;
604 Вызывает base_type::fence_after(order)
605 Возвращает new_val
```

<a id="sym-1620966"></a>

## boost::atomics::detail::extra_operations::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 608 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 608–627

```
610 Вызывает base_type::fence_before(order)
611 Объявляет — bool result;
612 Фрагмент с неоднозначным синтаксисом — __asm
614 Объявляет — mov ecx, storage movzx eax, word ptr [ecx] align 16 again: mov edx, eax not dx lock cmpxchg word ptr [ecx], dx jne again test dx, dx setnz result };
625 Вызывает base_type::fence_after(order)
626 Возвращает result
```

<a id="sym-1620967"></a>

## boost::atomics::detail::extra_operations::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 629 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_complement(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 629–644

```
631 Вызывает base_type::fence_before(order)
632 Фрагмент с неоднозначным синтаксисом — __asm
634 Объявляет — mov ecx, storage movzx eax, word ptr [ecx] align 16 again: mov edx, eax not dx lock cmpxchg word ptr [ecx], dx jne again };
643 Вызывает base_type::fence_after(order)
```

<a id="sym-1620968"></a>

## boost::atomics::detail::extra_operations::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 646 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_add(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 646–656

```
648 Вызывает base_type::fence_before(order)
649 Фрагмент с неоднозначным синтаксисом — __asm
651 Объявляет — mov edx, storage movzx eax, v lock add word ptr [edx], ax
654 Операция — ;
655 Вызывает base_type::fence_after(order)
```

<a id="sym-1620969"></a>

## boost::atomics::detail::extra_operations::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 658 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 658–668

```
660 Вызывает base_type::fence_before(order)
661 Фрагмент с неоднозначным синтаксисом — __asm
663 Объявляет — mov edx, storage movzx eax, v lock sub word ptr [edx], ax
666 Операция — ;
667 Вызывает base_type::fence_after(order)
```

<a id="sym-1620970"></a>

## boost::atomics::detail::extra_operations::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 670 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 670–679

```
672 Вызывает base_type::fence_before(order)
673 Фрагмент с неоднозначным синтаксисом — __asm
675 Объявляет — mov edx, storage lock neg word ptr [edx]
677 Операция — ;
678 Вызывает base_type::fence_after(order)
```

<a id="sym-1620971"></a>

## boost::atomics::detail::extra_operations::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 681 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_and(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 681–691

```
683 Вызывает base_type::fence_before(order)
684 Фрагмент с неоднозначным синтаксисом — __asm
686 Объявляет — mov edx, storage movzx eax, v lock and word ptr [edx], ax
689 Операция — ;
690 Вызывает base_type::fence_after(order)
```

<a id="sym-1620972"></a>

## boost::atomics::detail::extra_operations::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 693 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_or(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 693–703

```
695 Вызывает base_type::fence_before(order)
696 Фрагмент с неоднозначным синтаксисом — __asm
698 Объявляет — mov edx, storage movzx eax, v lock or word ptr [edx], ax
701 Операция — ;
702 Вызывает base_type::fence_after(order)
```

<a id="sym-1620973"></a>

## boost::atomics::detail::extra_operations::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 705 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 705–715

```
707 Вызывает base_type::fence_before(order)
708 Фрагмент с неоднозначным синтаксисом — __asm
710 Объявляет — mov edx, storage movzx eax, v lock xor word ptr [edx], ax
713 Операция — ;
714 Вызывает base_type::fence_after(order)
```

<a id="sym-1620974"></a>

## boost::atomics::detail::extra_operations::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 717 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_complement(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 717–726

```
719 Вызывает base_type::fence_before(order)
720 Фрагмент с неоднозначным синтаксисом — __asm
722 Объявляет — mov edx, storage lock not word ptr [edx]
724 Операция — ;
725 Вызывает base_type::fence_after(order)
```

<a id="sym-1620975"></a>

## boost::atomics::detail::extra_operations::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 728 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::add_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 728–741

```
730 Вызывает base_type::fence_before(order)
731 Объявляет — bool result;
732 Фрагмент с неоднозначным синтаксисом — __asm
734 Объявляет — mov edx, storage movzx eax, v lock add word ptr [edx], ax setnz result };
739 Вызывает base_type::fence_after(order)
740 Возвращает result
```

<a id="sym-1620976"></a>

## boost::atomics::detail::extra_operations::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 743 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::sub_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 743–756

```
745 Вызывает base_type::fence_before(order)
746 Объявляет — bool result;
747 Фрагмент с неоднозначным синтаксисом — __asm
749 Объявляет — mov edx, storage movzx eax, v lock sub word ptr [edx], ax setnz result };
754 Вызывает base_type::fence_after(order)
755 Возвращает result
```

<a id="sym-1620977"></a>

## boost::atomics::detail::extra_operations::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 758 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::and_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 758–771

```
760 Вызывает base_type::fence_before(order)
761 Объявляет — bool result;
762 Фрагмент с неоднозначным синтаксисом — __asm
764 Объявляет — mov edx, storage movzx eax, v lock and word ptr [edx], ax setnz result };
769 Вызывает base_type::fence_after(order)
770 Возвращает result
```

<a id="sym-1620978"></a>

## boost::atomics::detail::extra_operations::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 773 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::or_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 773–786

```
775 Вызывает base_type::fence_before(order)
776 Объявляет — bool result;
777 Фрагмент с неоднозначным синтаксисом — __asm
779 Объявляет — mov edx, storage movzx eax, v lock or word ptr [edx], ax setnz result };
784 Вызывает base_type::fence_after(order)
785 Возвращает result
```

<a id="sym-1620979"></a>

## boost::atomics::detail::extra_operations::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 788 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::xor_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 788–801

```
790 Вызывает base_type::fence_before(order)
791 Объявляет — bool result;
792 Фрагмент с неоднозначным синтаксисом — __asm
794 Объявляет — mov edx, storage movzx eax, v lock xor word ptr [edx], ax setnz result };
799 Вызывает base_type::fence_after(order)
800 Возвращает result
```

<a id="sym-1620980"></a>

## boost::atomics::detail::extra_operations::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 803 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags с фрагментами · строки 803–816

```
805 Вызывает base_type::fence_before(order)
806 Объявляет — bool result;
807 Фрагмент с неоднозначным синтаксисом — __asm
809 Объявляет — mov edx, storage mov eax, bit_number lock bts word ptr [edx], ax setc result };
814 Вызывает base_type::fence_after(order)
815 Возвращает result
```

<a id="sym-1620981"></a>

## boost::atomics::detail::extra_operations::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 818 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags с фрагментами · строки 818–831

```
820 Вызывает base_type::fence_before(order)
821 Объявляет — bool result;
822 Фрагмент с неоднозначным синтаксисом — __asm
824 Объявляет — mov edx, storage mov eax, bit_number lock btr word ptr [edx], ax setc result };
829 Вызывает base_type::fence_after(order)
830 Возвращает result
```

<a id="sym-1620982"></a>

## boost::atomics::detail::extra_operations::bit_test_and_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 833 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_complement(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags с фрагментами · строки 833–846

```
835 Вызывает base_type::fence_before(order)
836 Объявляет — bool result;
837 Фрагмент с неоднозначным синтаксисом — __asm
839 Объявляет — mov edx, storage mov eax, bit_number lock btc word ptr [edx], ax setc result };
844 Вызывает base_type::fence_after(order)
845 Возвращает result
```

<a id="sym-1620983"></a>

## boost::atomics::detail::extra_operations::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 861 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 861–879

```
863 Вызывает base_type::fence_before(order)
864 Объявляет — storage_type old_val;
865 Фрагмент с неоднозначным синтаксисом — __asm
867 Объявляет — mov ecx, storage mov eax, dword ptr [ecx] align 16 again: mov edx, eax neg edx lock cmpxchg dword ptr [ecx], edx jne again mov old_val, eax
876 Операция — ;
877 Вызывает base_type::fence_after(order)
878 Возвращает old_val
```

<a id="sym-1620984"></a>

## boost::atomics::detail::extra_operations::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 881 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::negate(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 881–899

```
883 Вызывает base_type::fence_before(order)
884 Объявляет — storage_type new_val;
885 Фрагмент с неоднозначным синтаксисом — __asm
887 Объявляет — mov ecx, storage mov eax, dword ptr [ecx] align 16 again: mov edx, eax neg edx lock cmpxchg dword ptr [ecx], edx jne again mov new_val, edx
896 Операция — ;
897 Вызывает base_type::fence_after(order)
898 Возвращает new_val
```

<a id="sym-1620985"></a>

## boost::atomics::detail::extra_operations::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 901 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::negate_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 901–920

```
903 Вызывает base_type::fence_before(order)
904 Объявляет — bool result;
905 Фрагмент с неоднозначным синтаксисом — __asm
907 Объявляет — mov ecx, storage mov eax, dword ptr [ecx] align 16 again: mov edx, eax neg edx lock cmpxchg dword ptr [ecx], edx jne again test edx, edx setnz result };
918 Вызывает base_type::fence_after(order)
919 Возвращает result
```

<a id="sym-1620986"></a>

## boost::atomics::detail::extra_operations::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 922 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 922–937

```
924 Вызывает base_type::fence_before(order)
925 Фрагмент с неоднозначным синтаксисом — __asm
927 Объявляет — mov ecx, storage mov eax, dword ptr [ecx] align 16 again: mov edx, eax neg edx lock cmpxchg dword ptr [ecx], edx jne again };
936 Вызывает base_type::fence_after(order)
```

<a id="sym-1620987"></a>

## boost::atomics::detail::extra_operations::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 939 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_and(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 939–958

```
941 Вызывает base_type::fence_before(order)
942 Фрагмент с неоднозначным синтаксисом — __asm
944 Объявляет — mov edi, storage mov ecx, v xor edx, edx mov eax, dword ptr [edi] align 16 again: mov edx, eax and edx, ecx lock cmpxchg dword ptr [edi], edx jne again mov v, edx
955 Операция — ;
956 Вызывает base_type::fence_after(order)
957 Возвращает v
```

<a id="sym-1620988"></a>

## boost::atomics::detail::extra_operations::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 960 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_or(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 960–979

```
962 Вызывает base_type::fence_before(order)
963 Фрагмент с неоднозначным синтаксисом — __asm
965 Объявляет — mov edi, storage mov ecx, v xor edx, edx mov eax, dword ptr [edi] align 16 again: mov edx, eax or edx, ecx lock cmpxchg dword ptr [edi], edx jne again mov v, edx
976 Операция — ;
977 Вызывает base_type::fence_after(order)
978 Возвращает v
```

<a id="sym-1620989"></a>

## boost::atomics::detail::extra_operations::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 981 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

AST с фрагментами · строки 981–1000

```
983 Вызывает base_type::fence_before(order)
984 Фрагмент с неоднозначным синтаксисом — __asm
986 Объявляет — mov edi, storage mov ecx, v xor edx, edx mov eax, dword ptr [edi] align 16 again: mov edx, eax xor edx, ecx lock cmpxchg dword ptr [edi], edx jne again mov v, edx
997 Операция — ;
998 Вызывает base_type::fence_after(order)
999 Возвращает v
```

<a id="sym-1620990"></a>

## boost::atomics::detail::extra_operations::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1002 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::fetch_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1002–1020

```
1004 Вызывает base_type::fence_before(order)
1005 Объявляет — storage_type old_val;
1006 Фрагмент с неоднозначным синтаксисом — __asm
1008 Объявляет — mov ecx, storage mov eax, dword ptr [ecx] align 16 again: mov edx, eax not edx lock cmpxchg dword ptr [ecx], edx jne again mov old_val, eax
1017 Операция — ;
1018 Вызывает base_type::fence_after(order)
1019 Возвращает old_val
```

<a id="sym-1620991"></a>

## boost::atomics::detail::extra_operations::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1022 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::extra_operations::bitwise_complement(storage_type volatile & storage,memory_order order)
```

AST с фрагментами · строки 1022–1040

```
1024 Вызывает base_type::fence_before(order)
1025 Объявляет — storage_type new_val;
1026 Фрагмент с неоднозначным синтаксисом — __asm
1028 Объявляет — mov ecx, storage mov eax, dword ptr [ecx] align 16 again: mov edx, eax not edx lock cmpxchg dword ptr [ecx], edx jne again mov new_val, edx
1037 Операция — ;
1038 Вызывает base_type::fence_after(order)
1039 Возвращает new_val
```

<a id="sym-1620992"></a>

## boost::atomics::detail::extra_operations::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1042 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::complement_and_test(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 1042–1061

```
1044 Вызывает base_type::fence_before(order)
1045 Объявляет — bool result;
1046 Фрагмент с неоднозначным синтаксисом — __asm
1048 Объявляет — mov ecx, storage mov eax, dword ptr [ecx] align 16 again: mov edx, eax not edx lock cmpxchg dword ptr [ecx], edx jne again test edx, edx setnz result };
1059 Вызывает base_type::fence_after(order)
1060 Возвращает result
```

<a id="sym-1620993"></a>

## boost::atomics::detail::extra_operations::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1063 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_complement(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 1063–1078

```
1065 Вызывает base_type::fence_before(order)
1066 Фрагмент с неоднозначным синтаксисом — __asm
1068 Объявляет — mov ecx, storage mov eax, dword ptr [ecx] align 16 again: mov edx, eax not edx lock cmpxchg dword ptr [ecx], edx jne again };
1077 Вызывает base_type::fence_after(order)
```

<a id="sym-1620994"></a>

## boost::atomics::detail::extra_operations::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1080 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_add(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 1080–1090

```
1082 Вызывает base_type::fence_before(order)
1083 Фрагмент с неоднозначным синтаксисом — __asm
1085 Объявляет — mov edx, storage mov eax, v lock add dword ptr [edx], eax
1088 Операция — ;
1089 Вызывает base_type::fence_after(order)
```

<a id="sym-1620995"></a>

## boost::atomics::detail::extra_operations::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1092 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_sub(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 1092–1102

```
1094 Вызывает base_type::fence_before(order)
1095 Фрагмент с неоднозначным синтаксисом — __asm
1097 Объявляет — mov edx, storage mov eax, v lock sub dword ptr [edx], eax
1100 Операция — ;
1101 Вызывает base_type::fence_after(order)
```

<a id="sym-1620996"></a>

## boost::atomics::detail::extra_operations::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1104 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_negate(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 1104–1113

```
1106 Вызывает base_type::fence_before(order)
1107 Фрагмент с неоднозначным синтаксисом — __asm
1109 Объявляет — mov edx, storage lock neg dword ptr [edx]
1111 Операция — ;
1112 Вызывает base_type::fence_after(order)
```

<a id="sym-1620997"></a>

## boost::atomics::detail::extra_operations::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1115 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_and(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 1115–1125

```
1117 Вызывает base_type::fence_before(order)
1118 Фрагмент с неоднозначным синтаксисом — __asm
1120 Объявляет — mov edx, storage mov eax, v lock and dword ptr [edx], eax
1123 Операция — ;
1124 Вызывает base_type::fence_after(order)
```

<a id="sym-1620998"></a>

## boost::atomics::detail::extra_operations::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1127 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_or(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 1127–1137

```
1129 Вызывает base_type::fence_before(order)
1130 Фрагмент с неоднозначным синтаксисом — __asm
1132 Объявляет — mov edx, storage mov eax, v lock or dword ptr [edx], eax
1135 Операция — ;
1136 Вызывает base_type::fence_after(order)
```

<a id="sym-1620999"></a>

## boost::atomics::detail::extra_operations::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1139 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_xor(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 1139–1149

```
1141 Вызывает base_type::fence_before(order)
1142 Фрагмент с неоднозначным синтаксисом — __asm
1144 Объявляет — mov edx, storage mov eax, v lock xor dword ptr [edx], eax
1147 Операция — ;
1148 Вызывает base_type::fence_after(order)
```

<a id="sym-1621000"></a>

## boost::atomics::detail::extra_operations::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1151 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::extra_operations::opaque_complement(storage_type volatile & storage,memory_order order)
```

Границы Ctags с фрагментами · строки 1151–1160

```
1153 Вызывает base_type::fence_before(order)
1154 Фрагмент с неоднозначным синтаксисом — __asm
1156 Объявляет — mov edx, storage lock not dword ptr [edx]
1158 Операция — ;
1159 Вызывает base_type::fence_after(order)
```

