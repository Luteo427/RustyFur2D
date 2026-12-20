# Записи 1621001–1622000

[По модулям](README.md) · [Предыдущий том](symbols-1621.md) · [Следующий том](symbols-1623.md)

<a id="sym-1621001"></a>

## boost::atomics::detail::extra_operations::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1162 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::add_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 1162–1175

```
1164 Вызывает base_type::fence_before(order)
1165 Объявляет — bool result;
1166 Фрагмент с неоднозначным синтаксисом — __asm
1168 Объявляет — mov edx, storage mov eax, v lock add dword ptr [edx], eax setnz result };
1173 Вызывает base_type::fence_after(order)
1174 Возвращает result
```

<a id="sym-1621002"></a>

## boost::atomics::detail::extra_operations::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1177 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::sub_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 1177–1190

```
1179 Вызывает base_type::fence_before(order)
1180 Объявляет — bool result;
1181 Фрагмент с неоднозначным синтаксисом — __asm
1183 Объявляет — mov edx, storage mov eax, v lock sub dword ptr [edx], eax setnz result };
1188 Вызывает base_type::fence_after(order)
1189 Возвращает result
```

<a id="sym-1621003"></a>

## boost::atomics::detail::extra_operations::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1192 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::and_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 1192–1205

```
1194 Вызывает base_type::fence_before(order)
1195 Объявляет — bool result;
1196 Фрагмент с неоднозначным синтаксисом — __asm
1198 Объявляет — mov edx, storage mov eax, v lock and dword ptr [edx], eax setnz result };
1203 Вызывает base_type::fence_after(order)
1204 Возвращает result
```

<a id="sym-1621004"></a>

## boost::atomics::detail::extra_operations::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1207 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::or_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 1207–1220

```
1209 Вызывает base_type::fence_before(order)
1210 Объявляет — bool result;
1211 Фрагмент с неоднозначным синтаксисом — __asm
1213 Объявляет — mov edx, storage mov eax, v lock or dword ptr [edx], eax setnz result };
1218 Вызывает base_type::fence_after(order)
1219 Возвращает result
```

<a id="sym-1621005"></a>

## boost::atomics::detail::extra_operations::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1222 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::xor_and_test(storage_type volatile & storage,storage_type v,memory_order order)
```

Границы Ctags с фрагментами · строки 1222–1235

```
1224 Вызывает base_type::fence_before(order)
1225 Объявляет — bool result;
1226 Фрагмент с неоднозначным синтаксисом — __asm
1228 Объявляет — mov edx, storage mov eax, v lock xor dword ptr [edx], eax setnz result };
1233 Вызывает base_type::fence_after(order)
1234 Возвращает result
```

<a id="sym-1621006"></a>

## boost::atomics::detail::extra_operations::bit_test_and_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1237 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_complement(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags с фрагментами · строки 1237–1250

```
1239 Вызывает base_type::fence_before(order)
1240 Объявляет — bool result;
1241 Фрагмент с неоднозначным синтаксисом — __asm
1243 Объявляет — mov edx, storage mov eax, bit_number lock btc dword ptr [edx], eax setc result };
1248 Вызывает base_type::fence_after(order)
1249 Возвращает result
```

<a id="sym-1621007"></a>

## boost::atomics::detail::extra_operations::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1254 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 1254–1257

```
1256 Возвращает !!BOOST_ATOMIC_INTERLOCKED_BTS(&storage, bit_number)
```

<a id="sym-1621008"></a>

## boost::atomics::detail::extra_operations::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1259 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags с фрагментами · строки 1259–1272

```
1261 Вызывает base_type::fence_before(order)
1262 Объявляет — bool result;
1263 Фрагмент с неоднозначным синтаксисом — __asm
1265 Объявляет — mov edx, storage mov eax, bit_number lock bts dword ptr [edx], eax setc result };
1270 Вызывает base_type::fence_after(order)
1271 Возвращает result
```

<a id="sym-1621009"></a>

## boost::atomics::detail::extra_operations::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1276 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order)
```

Границы Ctags · строки 1276–1279

```
1278 Возвращает !!BOOST_ATOMIC_INTERLOCKED_BTR(&storage, bit_number)
```

<a id="sym-1621010"></a>

## boost::atomics::detail::extra_operations::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1281 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags с фрагментами · строки 1281–1294

```
1283 Вызывает base_type::fence_before(order)
1284 Объявляет — bool result;
1285 Фрагмент с неоднозначным синтаксисом — __asm
1287 Объявляет — mov edx, storage mov eax, bit_number lock btr dword ptr [edx], eax setc result };
1292 Вызывает base_type::fence_after(order)
1293 Возвращает result
```

<a id="sym-1621011"></a>

## boost::atomics::detail::extra_operations::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1309 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_set(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 1309–1312

```
1311 Возвращает !!BOOST_ATOMIC_INTERLOCKED_BTS64(&storage, bit_number)
```

<a id="sym-1621012"></a>

## boost::atomics::detail::extra_operations::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/extra_ops_msvc_x86.hpp, строка 1314 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::extra_operations::bit_test_and_reset(storage_type volatile & storage,unsigned int bit_number,memory_order order)
```

Границы Ctags · строки 1314–1317

```
1316 Возвращает !!BOOST_ATOMIC_INTERLOCKED_BTR64(&storage, bit_number)
```

<a id="sym-1621013"></a>

## boost::atomics::detail::fence_arch_operations_gcc_aarch32::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_aarch32.hpp, строка 34 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_aarch32::thread_fence(memory_order order)
```

Границы Ctags · строки 34–43

```
36 Если (order != memory_order_relaxed)
38   Если (order == memory_order_consume || order == memory_order_acquire)
39     Операция — __asm__ __volatile__ ("dmb ishld\n\t" ::: "memory")
40   Иначе
41     Операция — __asm__ __volatile__ ("dmb ish\n\t" ::: "memory")
```

<a id="sym-1621014"></a>

## boost::atomics::detail::fence_arch_operations_gcc_aarch32::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_aarch32.hpp, строка 45 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_aarch32::signal_fence(memory_order order)
```

Границы Ctags · строки 45–49

```
47 Если (order != memory_order_relaxed)
48   Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1621015"></a>

## boost::atomics::detail::fence_arch_operations_gcc_aarch64::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_aarch64.hpp, строка 32 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_aarch64::thread_fence(memory_order order)
```

Границы Ctags · строки 32–41

```
34 Если (order != memory_order_relaxed)
36   Если (order == memory_order_consume || order == memory_order_acquire)
37     Операция — __asm__ __volatile__ ("dmb ishld\n\t" ::: "memory")
38   Иначе
39     Операция — __asm__ __volatile__ ("dmb ish\n\t" ::: "memory")
```

<a id="sym-1621016"></a>

## boost::atomics::detail::fence_arch_operations_gcc_aarch64::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_aarch64.hpp, строка 43 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_aarch64::signal_fence(memory_order order)
```

Границы Ctags · строки 43–47

```
45 Если (order != memory_order_relaxed)
46   Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1621017"></a>

## boost::atomics::detail::fence_arch_operations_gcc_alpha::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_alpha.hpp, строка 32 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_alpha::thread_fence(memory_order order)
```

Границы Ctags · строки 32–36

```
34 Если (order != memory_order_relaxed)
35   Операция — __asm__ __volatile__ ("mb" ::: "memory")
```

<a id="sym-1621018"></a>

## boost::atomics::detail::fence_arch_operations_gcc_alpha::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_alpha.hpp, строка 38 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_alpha::signal_fence(memory_order order)
```

Границы Ctags · строки 38–42

```
40 Если (order != memory_order_relaxed)
41   Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1621019"></a>

## boost::atomics::detail::fence_arch_operations_gcc_arm::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_arm.hpp, строка 35 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_arm::thread_fence(memory_order order)
```

Границы Ctags · строки 35–39

```
37 Если (order != memory_order_relaxed)
38   Вызывает hardware_full_fence()
```

<a id="sym-1621020"></a>

## boost::atomics::detail::fence_arch_operations_gcc_arm::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_arm.hpp, строка 41 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_arm::signal_fence(memory_order order)
```

Границы Ctags · строки 41–45

```
43 Если (order != memory_order_relaxed)
44   Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1621021"></a>

## boost::atomics::detail::fence_arch_operations_gcc_arm::hardware_full_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_arm.hpp, строка 47 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_arm::hardware_full_fence()
```

Границы Ctags с фрагментами · строки 47–79

```
52 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_ARM_HAS_DMB)
56   Фрагмент с неоднозначным синтаксисом — __asm__ __volatile__ (
58   Ветка препроцессора — #if defined(__thumb2__)
59     Фрагмент с неоднозначным синтаксисом — ".short 0xF3BF, 0x8F5B\n\t" // dmb ish #else ".word 0xF57FF05B\n\t" // dmb ish #endif : : :
65     Операция — "memory"
67     Ветка препроцессора — #else
68       Объявляет — uint32_t tmp;
69       Операция — __asm__ __volatile__ ( BOOST_ATOMIC_DETAIL_ARM_ASM_START(%0) "mcr p15, 0, r0, c7, c10, 5\n\t" BOOST_ATOMIC_DETAIL_ARM_ASM_END(%0) : "=&l" (tmp) : : "memory
```

<a id="sym-1621022"></a>

## boost::atomics::detail::fence_arch_operations_gcc_ppc::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_ppc.hpp, строка 32 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_ppc::thread_fence(memory_order order)
```

Границы Ctags · строки 32–45

```
34 Если (order != memory_order_relaxed)
36   Ветка препроцессора — #if defined(__powerpc64__) || defined(__PPC64__)
37     Если (order != memory_order_seq_cst)
38       Операция — __asm__ __volatile__ ("lwsync" ::: "memory")
39     Иначе
40       Операция — __asm__ __volatile__ ("sync" ::: "memory")
41     Ветка препроцессора — #else
42       Операция — __asm__ __volatile__ ("sync" ::: "memory")
```

<a id="sym-1621023"></a>

## boost::atomics::detail::fence_arch_operations_gcc_ppc::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_ppc.hpp, строка 47 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_ppc::signal_fence(memory_order order)
```

Границы Ctags · строки 47–57

```
49 Если (order != memory_order_relaxed)
51   Ветка препроцессора — #if defined(__ibmxl__) || defined(__IBMCPP__)
52     Вызывает __fence()
53     Ветка препроцессора — #else
54       Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1621024"></a>

## boost::atomics::detail::fence_arch_operations_gcc_sparc::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_sparc.hpp, строка 32 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_sparc::thread_fence(memory_order order)
```

Границы Ctags · строки 32–53

```
34 Выбор ветви — switch (order)
36   Ветка memory_order_release
37     Операция — __asm__ __volatile__ ("membar #StoreStore | #LoadStore" ::: "memory")
38     Выходит из ближайшего цикла или switch — break;
39   Ветка memory_order_consume
40   Ветка memory_order_acquire
41     Операция — __asm__ __volatile__ ("membar #LoadLoad | #LoadStore" ::: "memory")
42     Выходит из ближайшего цикла или switch — break;
43   Ветка memory_order_acq_rel
44     Операция — __asm__ __volatile__ ("membar #LoadLoad | #LoadStore | #StoreStore" ::: "memory")
45     Выходит из ближайшего цикла или switch — break;
46   Ветка memory_order_seq_cst
47     Операция — __asm__ __volatile__ ("membar #Sync" ::: "memory")
48     Выходит из ближайшего цикла или switch — break;
49   Ветка memory_order_relaxed
50   Ветка default
51     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1621025"></a>

## boost::atomics::detail::fence_arch_operations_gcc_sparc::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_sparc.hpp, строка 55 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_sparc::signal_fence(memory_order order)
```

Границы Ctags · строки 55–59

```
57 Если (order != memory_order_relaxed)
58   Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1621026"></a>

## boost::atomics::detail::fence_arch_operations_gcc_x86::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_x86.hpp, строка 32 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_x86::thread_fence(memory_order order)
```

Границы Ctags · строки 32–52

```
34 Если (order == memory_order_seq_cst)
45   Объявляет — unsigned char dummy = 0u;
46   Операция — __asm__ __volatile__ ("lock; notb %0" : "+m" (dummy) : : "memory")
48 Иначе
48   Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_acquire) | static_cast< unsigned int >(memory_order_release))) != 0u)
50     Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1621027"></a>

## boost::atomics::detail::fence_arch_operations_gcc_x86::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_gcc_x86.hpp, строка 54 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_gcc_x86::signal_fence(memory_order order)
```

Границы Ctags · строки 54–58

```
56 Если (order != memory_order_relaxed)
57   Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1621028"></a>

## __dmb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_msvc_arm.hpp, строка 26 · prototype

```
void __dmb(unsigned int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621029"></a>

## boost::atomics::detail::fence_arch_operations_msvc_arm::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_msvc_arm.hpp, строка 38 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_msvc_arm::thread_fence(memory_order order)
```

Границы Ctags · строки 38–44

```
40 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
41 Если (order != memory_order_relaxed)
42   Вызывает hardware_full_fence()
43 Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1621030"></a>

## boost::atomics::detail::fence_arch_operations_msvc_arm::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_msvc_arm.hpp, строка 46 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_msvc_arm::signal_fence(memory_order order)
```

Границы Ctags · строки 46–50

```
48 Если (order != memory_order_relaxed)
49   Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1621031"></a>

## boost::atomics::detail::fence_arch_operations_msvc_arm::hardware_full_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_msvc_arm.hpp, строка 52 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_msvc_arm::hardware_full_fence()
```

Передаёт управление __dmb с аргументами 0xB. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 52–55

```
54 Вызывает __dmb(0xB)
```

<a id="sym-1621032"></a>

## boost::atomics::detail::fence_arch_operations_msvc_x86::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_msvc_x86.hpp, строка 35 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_msvc_x86::thread_fence(memory_order order)
```

Границы Ctags · строки 35–49

```
37 Если (order == memory_order_seq_cst)
42   Объявляет — boost::uint32_t dummy;
43   Вызывает BOOST_ATOMIC_INTERLOCKED_INCREMENT(&dummy)
45 Иначе
45   Если (order != memory_order_relaxed)
47     Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1621033"></a>

## boost::atomics::detail::fence_arch_operations_msvc_x86::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_arch_ops_msvc_x86.hpp, строка 51 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_arch_operations_msvc_x86::signal_fence(memory_order order)
```

Границы Ctags · строки 51–55

```
53 Если (order != memory_order_relaxed)
54   Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1621034"></a>

## boost::atomics::detail::fence_operations_emulated::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_operations_emulated.hpp, строка 33 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_emulated::thread_fence(memory_order)
```

Передаёт управление atomics::detail::lock_pool::thread_fence без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 33–36

```
35 Вызывает atomics::detail::lock_pool::thread_fence()
```

<a id="sym-1621035"></a>

## boost::atomics::detail::fence_operations_emulated::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_operations_emulated.hpp, строка 38 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_emulated::signal_fence(memory_order)
```

Передаёт управление atomics::detail::lock_pool::signal_fence без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 38–41

```
40 Вызывает atomics::detail::lock_pool::signal_fence()
```

<a id="sym-1621036"></a>

## boost::atomics::detail::fence_operations_gcc_atomic::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_ops_gcc_atomic.hpp, строка 43 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_gcc_atomic::thread_fence(memory_order order)
```

Границы Ctags · строки 43–59

```
45 Ветка препроцессора — #if defined(__x86_64__) || defined(__i386__)
46   Если (order != memory_order_seq_cst)
48     Вызывает __atomic_thread_fence(atomics::detail::convert_memory_order_to_gcc(order))
50   Иначе
54     Вызывает fence_arch_operations::thread_fence(order)
56   Ветка препроцессора — #else
57     Вызывает __atomic_thread_fence(atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1621037"></a>

## boost::atomics::detail::fence_operations_gcc_atomic::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_ops_gcc_atomic.hpp, строка 61 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_gcc_atomic::signal_fence(memory_order order)
```

Границы Ctags · строки 61–64

```
63 Вызывает __atomic_signal_fence(atomics::detail::convert_memory_order_to_gcc(order))
```

<a id="sym-1621038"></a>

## boost::atomics::detail::fence_operations_gcc_sync::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_ops_gcc_sync.hpp, строка 32 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_gcc_sync::thread_fence(memory_order order)
```

Границы Ctags · строки 32–36

```
34 Если (order != memory_order_relaxed)
35   Вызывает __sync_synchronize()
```

<a id="sym-1621039"></a>

## boost::atomics::detail::fence_operations_gcc_sync::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_ops_gcc_sync.hpp, строка 38 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_gcc_sync::signal_fence(memory_order order)
```

Границы Ctags · строки 38–42

```
40 Если (order != memory_order_relaxed)
41   Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1621040"></a>

## boost::atomics::detail::fence_operations_linux_arm::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_ops_linux_arm.hpp, строка 36 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_linux_arm::thread_fence(memory_order order)
```

Границы Ctags · строки 36–40

```
38 Если (order != memory_order_relaxed)
39   Вызывает hardware_full_fence()
```

<a id="sym-1621041"></a>

## boost::atomics::detail::fence_operations_linux_arm::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_ops_linux_arm.hpp, строка 42 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_linux_arm::signal_fence(memory_order order)
```

Границы Ctags · строки 42–46

```
44 Если (order != memory_order_relaxed)
45   Операция — __asm__ __volatile__ ("" ::: "memory")
```

<a id="sym-1621042"></a>

## boost::atomics::detail::fence_operations_linux_arm::hardware_full_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_ops_linux_arm.hpp, строка 48 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_linux_arm::hardware_full_fence()
```

Границы Ctags · строки 48–53

```
51 Операция — typedef void (*kernel_dmb_t)(void);
52 Вызывает ((kernel_dmb_t)0xffff0fa0)()
```

<a id="sym-1621043"></a>

## boost::atomics::detail::fence_operations_windows::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_ops_windows.hpp, строка 35 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_windows::thread_fence(memory_order order)
```

Границы Ctags · строки 35–44

```
37 Если (order != memory_order_relaxed)
39   Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
40   Если (order == memory_order_seq_cst)
41     Вызывает hardware_full_fence()
42   Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1621044"></a>

## boost::atomics::detail::fence_operations_windows::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_ops_windows.hpp, строка 46 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_windows::signal_fence(memory_order order)
```

Границы Ctags · строки 46–50

```
48 Если (order != memory_order_relaxed)
49   Вызывает BOOST_ATOMIC_DETAIL_COMPILER_BARRIER()
```

<a id="sym-1621045"></a>

## boost::atomics::detail::fence_operations_windows::hardware_full_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fence_ops_windows.hpp, строка 52 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::fence_operations_windows::hardware_full_fence()
```

Границы Ctags · строки 52–56

```
54 Объявляет — boost::uint32_t tmp;
55 Вызывает BOOST_ATOMIC_INTERLOCKED_INCREMENT(&tmp)
```

<a id="sym-1621046"></a>

## boost::atomics::detail::fp_operations_emulated::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fp_ops_emulated.hpp, строка 42 · function

```
value_type boost::atomics::detail::fp_operations_emulated::fetch_add(storage_type volatile & storage,value_type v,memory_order)
```

AST · строки 42–51

```
44 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
45 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
46 Объявляет — scoped_lock lock(&storage);
47 Объявляет — value_type old_val = atomics::detail::bitwise_fp_cast< value_type >(s);
48 Объявляет — value_type new_val = old_val + v;
49 Записывает в s значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
50 Возвращает old_val
```

<a id="sym-1621047"></a>

## boost::atomics::detail::fp_operations_emulated::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fp_ops_emulated.hpp, строка 53 · function

```
value_type boost::atomics::detail::fp_operations_emulated::fetch_sub(storage_type volatile & storage,value_type v,memory_order)
```

AST · строки 53–62

```
55 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
56 Объявляет — storage_type& s = const_cast< storage_type& >(storage);
57 Объявляет — scoped_lock lock(&storage);
58 Объявляет — value_type old_val = atomics::detail::bitwise_fp_cast< value_type >(s);
59 Объявляет — value_type new_val = old_val - v;
60 Записывает в s значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
61 Возвращает old_val
```

<a id="sym-1621048"></a>

## boost::atomics::detail::fp_operations_generic::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fp_ops_generic.hpp, строка 42 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::fp_operations_generic::fetch_add(storage_type volatile & storage,value_type v,memory_order order)
```

Границы Ctags · строки 42–55

```
44 Объявляет — storage_type old_storage, new_storage;
45 Объявляет — value_type old_val, new_val;
46 Вызывает atomics::detail::non_atomic_load(storage, old_storage)
47 Тело цикла — do
49   Записывает в old_val значение atomics::detail::bitwise_fp_cast< value_type >(old_storage)
50   Записывает в new_val значение old_val + v
51   Записывает в new_storage значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
47 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_storage, new_storage, order, memory_order_relaxed))
54 Возвращает old_val
```

<a id="sym-1621049"></a>

## boost::atomics::detail::fp_operations_generic::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/fp_ops_generic.hpp, строка 57 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::fp_operations_generic::fetch_sub(storage_type volatile & storage,value_type v,memory_order order)
```

Границы Ctags · строки 57–70

```
59 Объявляет — storage_type old_storage, new_storage;
60 Объявляет — value_type old_val, new_val;
61 Вызывает atomics::detail::non_atomic_load(storage, old_storage)
62 Тело цикла — do
64   Записывает в old_val значение atomics::detail::bitwise_fp_cast< value_type >(old_storage)
65   Записывает в new_val значение old_val - v
66   Записывает в new_storage значение atomics::detail::bitwise_fp_cast< storage_type >(new_val)
62 Условие продолжения — (!base_type::compare_exchange_weak(storage, old_storage, new_storage, order, memory_order_relaxed))
69 Возвращает old_val
```

<a id="sym-1621050"></a>

## boost::atomics::detail::futex_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/futex.hpp, строка 90 · function

```
BOOST_FORCEINLINE int boost::atomics::detail::futex_invoke(void * addr1,int op,unsigned int val1,const void * timeout=NULL,void * addr2=NULL,unsigned int val3=0)
```

Границы Ctags · строки 90–107

```
92 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_OPENBSD_FUTEX)
93   Возвращает ::futex ( static_cast< volatile uint32_t* >(addr1), op, static_cast< int >(val1), static_cast< const struct timespec* >(timeout), static_cast< volatile uint32_t* >(addr2) )
101   Ветка препроцессора — #elif defined(BOOST_ATOMIC_DETAIL_NETBSD_FUTEX)
103     Возвращает ::syscall(BOOST_ATOMIC_DETAIL_SYS_FUTEX, addr1, op, val1, timeout, addr2, 0u, val3)
104     Ветка препроцессора — #else
105       Возвращает ::syscall(BOOST_ATOMIC_DETAIL_SYS_FUTEX, addr1, op, val1, timeout, addr2, val3)
```

<a id="sym-1621051"></a>

## boost::atomics::detail::futex_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/futex.hpp, строка 110 · function

```
BOOST_FORCEINLINE int boost::atomics::detail::futex_invoke(void * addr1,int op,unsigned int val1,unsigned int val2,void * addr2=NULL,unsigned int val3=0)
```

Границы Ctags · строки 110–127

```
112 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_OPENBSD_FUTEX)
113   Возвращает ::futex ( static_cast< volatile uint32_t* >(addr1), op, static_cast< int >(val1), reinterpret_cast< const struct timespec* >(static_cast< atomics::detail::uintptr_t >(val2)), static_cast< volatile uint32_t* >(addr2) )
121   Ветка препроцессора — #elif defined(BOOST_ATOMIC_DETAIL_NETBSD_FUTEX)
123     Возвращает ::syscall(BOOST_ATOMIC_DETAIL_SYS_FUTEX, addr1, op, val1, static_cast< void* >(NULL), addr2, val2, val3)
124     Ветка препроцессора — #else
125       Возвращает ::syscall(BOOST_ATOMIC_DETAIL_SYS_FUTEX, addr1, op, val1, static_cast< atomics::detail::uintptr_t >(val2), addr2, val3)
```

<a id="sym-1621052"></a>

## boost::atomics::detail::futex_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/futex.hpp, строка 130 · function

```
BOOST_FORCEINLINE int boost::atomics::detail::futex_wait(void * pval,unsigned int expected)
```

Возвращает результат futex_invoke с аргументами pval, FUTEX_WAIT, expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 130–133

```
132 Возвращает futex_invoke(pval, FUTEX_WAIT, expected)
```

<a id="sym-1621053"></a>

## boost::atomics::detail::futex_wait_private

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/futex.hpp, строка 136 · function

```
BOOST_FORCEINLINE int boost::atomics::detail::futex_wait_private(void * pval,unsigned int expected)
```

Возвращает результат futex_invoke с аргументами pval, FUTEX_WAIT | BOOST_ATOMIC_DETAIL_FUTEX_PRIVATE_FLAG, expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–139

```
138 Возвращает futex_invoke(pval, FUTEX_WAIT | BOOST_ATOMIC_DETAIL_FUTEX_PRIVATE_FLAG, expected)
```

<a id="sym-1621054"></a>

## boost::atomics::detail::futex_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/futex.hpp, строка 142 · function

```
BOOST_FORCEINLINE int boost::atomics::detail::futex_signal(void * pval,unsigned int count=1u)
```

Возвращает результат futex_invoke с аргументами pval, FUTEX_WAKE, count. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142–145

```
144 Возвращает futex_invoke(pval, FUTEX_WAKE, count)
```

<a id="sym-1621055"></a>

## boost::atomics::detail::futex_signal_private

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/futex.hpp, строка 148 · function

```
BOOST_FORCEINLINE int boost::atomics::detail::futex_signal_private(void * pval,unsigned int count=1u)
```

Возвращает результат futex_invoke с аргументами pval, FUTEX_WAKE | BOOST_ATOMIC_DETAIL_FUTEX_PRIVATE_FLAG, count. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–151

```
150 Возвращает futex_invoke(pval, FUTEX_WAKE | BOOST_ATOMIC_DETAIL_FUTEX_PRIVATE_FLAG, count)
```

<a id="sym-1621056"></a>

## boost::atomics::detail::futex_broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/futex.hpp, строка 154 · function

```
BOOST_FORCEINLINE int boost::atomics::detail::futex_broadcast(void * pval)
```

Границы Ctags · строки 154–157

```
156 Возвращает futex_signal(pval, (~static_cast< unsigned int >(0u)) >> 1)
```

<a id="sym-1621057"></a>

## boost::atomics::detail::futex_broadcast_private

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/futex.hpp, строка 160 · function

```
BOOST_FORCEINLINE int boost::atomics::detail::futex_broadcast_private(void * pval)
```

Границы Ctags · строки 160–163

```
162 Возвращает futex_signal_private(pval, (~static_cast< unsigned int >(0u)) >> 1)
```

<a id="sym-1621058"></a>

## boost::atomics::detail::futex_requeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/futex.hpp, строка 166 · function

```
BOOST_FORCEINLINE int boost::atomics::detail::futex_requeue(void * pval1,void * pval2,unsigned int wake_count=1u,unsigned int requeue_count=(~static_cast<unsigned int> (0u))>>1)
```

Возвращает результат futex_invoke с аргументами pval1, FUTEX_REQUEUE, wake_count, requeue_count, pval2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 166–169

```
168 Возвращает futex_invoke(pval1, FUTEX_REQUEUE, wake_count, requeue_count, pval2)
```

<a id="sym-1621059"></a>

## boost::atomics::detail::futex_requeue_private

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/futex.hpp, строка 172 · function

```
BOOST_FORCEINLINE int boost::atomics::detail::futex_requeue_private(void * pval1,void * pval2,unsigned int wake_count=1u,unsigned int requeue_count=(~static_cast<unsigned int> (0u))>>1)
```

Возвращает результат futex_invoke с аргументами pval1, FUTEX_REQUEUE | BOOST_ATOMIC_DETAIL_FUTEX_PRIVATE_FLAG, wake_count, requeue_count, pval2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 172–175

```
174 Возвращает futex_invoke(pval1, FUTEX_REQUEUE | BOOST_ATOMIC_DETAIL_FUTEX_PRIVATE_FLAG, wake_count, requeue_count, pval2)
```

<a id="sym-1621060"></a>

## boost::atomics::detail::convert_memory_order_to_gcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/gcc_atomic_memory_order_utils.hpp, строка 53 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR int boost::atomics::detail::convert_memory_order_to_gcc(memory_order order)
```

Границы Ctags · строки 53–58

```
55 Возвращает (order == memory_order_relaxed ? __ATOMIC_RELAXED : (order == memory_order_consume ? __ATOMIC_CONSUME : (order == memory_order_acquire ? __ATOMIC_ACQUIRE : (order == memory_order_release ? __ATOMIC_RELEASE : (order == memory_order_acq_rel ? __ATOMIC_ACQ_REL : __ATOMIC_SEQ_CST)))))
```

<a id="sym-1621061"></a>

## boost::atomics::detail::zero_extend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/integral_conversions.hpp, строка 34 · function

```
BOOST_FORCEINLINE Output boost::atomics::detail::zero_extend_impl(Input input,atomics::detail::true_type)
```

Границы Ctags · строки 34–39

```
37 Возвращает atomics::detail::bitwise_cast< Output >(static_cast< typename atomics::detail::make_unsigned< Output >::type >( static_cast< typename atomics::detail::make_unsigned< Input >::type >(input)))
```

<a id="sym-1621062"></a>

## boost::atomics::detail::zero_extend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/integral_conversions.hpp, строка 42 · function

```
BOOST_FORCEINLINE Output boost::atomics::detail::zero_extend_impl(Input input,atomics::detail::false_type)
```

Границы Ctags · строки 42–45

```
44 Возвращает static_cast< Output >(static_cast< typename atomics::detail::make_unsigned< Input >::type >(input))
```

<a id="sym-1621063"></a>

## boost::atomics::detail::zero_extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/integral_conversions.hpp, строка 49 · function

```
BOOST_FORCEINLINE Output boost::atomics::detail::zero_extend(Input input)
```

Границы Ctags · строки 49–52

```
51 Возвращает atomics::detail::zero_extend_impl< Output >(input, atomics::detail::integral_constant< bool, atomics::detail::is_signed< Output >::value >())
```

<a id="sym-1621064"></a>

## boost::atomics::detail::integral_truncate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/integral_conversions.hpp, строка 56 · function

```
BOOST_FORCEINLINE Output boost::atomics::detail::integral_truncate(Input input)
```

Границы Ctags · строки 56–60

```
59 Возвращает atomics::detail::zero_extend< Output >(input)
```

<a id="sym-1621065"></a>

## boost::atomics::detail::sign_extend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/integral_conversions.hpp, строка 63 · function

```
BOOST_FORCEINLINE Output boost::atomics::detail::sign_extend_impl(Input input,atomics::detail::true_type)
```

Границы Ctags · строки 63–66

```
65 Возвращает atomics::detail::integral_truncate< Output >(input)
```

<a id="sym-1621066"></a>

## boost::atomics::detail::sign_extend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/integral_conversions.hpp, строка 69 · function

```
BOOST_FORCEINLINE Output boost::atomics::detail::sign_extend_impl(Input input,atomics::detail::false_type)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast< Output >(atomics::detail::bitwise_cast< typename atomics::detail::make_signed< Input >::type >(input))
```

<a id="sym-1621067"></a>

## boost::atomics::detail::sign_extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/integral_conversions.hpp, строка 76 · function

```
BOOST_FORCEINLINE Output boost::atomics::detail::sign_extend(Input input)
```

Границы Ctags · строки 76–79

```
78 Возвращает atomics::detail::sign_extend_impl< Output >(input, atomics::detail::integral_constant< bool, sizeof(Output) <= sizeof(Input) >())
```

<a id="sym-1621068"></a>

## boost::atomics::detail::integral_extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/integral_conversions.hpp, строка 83 · function

```
BOOST_FORCEINLINE Output boost::atomics::detail::integral_extend(Input input,atomics::detail::true_type)
```

Границы Ctags · строки 83–86

```
85 Возвращает atomics::detail::sign_extend< Output >(input)
```

<a id="sym-1621069"></a>

## boost::atomics::detail::integral_extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/integral_conversions.hpp, строка 90 · function

```
BOOST_FORCEINLINE Output boost::atomics::detail::integral_extend(Input input,atomics::detail::false_type)
```

Границы Ctags · строки 90–93

```
92 Возвращает atomics::detail::zero_extend< Output >(input)
```

<a id="sym-1621070"></a>

## boost::atomics::detail::integral_extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/integral_conversions.hpp, строка 97 · function

```
BOOST_FORCEINLINE Output boost::atomics::detail::integral_extend(Input input)
```

Границы Ctags · строки 97–100

```
99 Возвращает atomics::detail::integral_extend< Output >(input, atomics::detail::integral_constant< bool, Signed >())
```

<a id="sym-1621071"></a>

## _InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 21 · prototype

```
long __cdecl _InterlockedCompareExchange(long volatile *,long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621072"></a>

## _InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 22 · prototype

```
long __cdecl _InterlockedExchangeAdd(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621073"></a>

## _InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 23 · prototype

```
long __cdecl _InterlockedExchange(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621074"></a>

## _InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 24 · prototype

```
long __cdecl _InterlockedIncrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621075"></a>

## _InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 25 · prototype

```
long __cdecl _InterlockedDecrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621076"></a>

## InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 35 · prototype

```
long __cdecl InterlockedCompareExchange(long *,long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621077"></a>

## InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 36 · prototype

```
long __cdecl InterlockedExchangeAdd(long *,long)
```

[Одноимённые определения макроса](macros.md#macro-709)

<a id="sym-1621078"></a>

## InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 37 · prototype

```
long __cdecl InterlockedExchange(long *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621079"></a>

## InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 38 · prototype

```
long __cdecl InterlockedIncrement(long *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621080"></a>

## InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 39 · prototype

```
long __cdecl InterlockedDecrement(long *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621081"></a>

## _InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 56 · prototype

```
long __cdecl _InterlockedCompareExchange(long volatile *,long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621082"></a>

## _InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 57 · prototype

```
long __cdecl _InterlockedExchangeAdd(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621083"></a>

## _InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 58 · prototype

```
long __cdecl _InterlockedExchange(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621084"></a>

## _InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 59 · prototype

```
long __cdecl _InterlockedIncrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621085"></a>

## _InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 60 · prototype

```
long __cdecl _InterlockedDecrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621086"></a>

## boost::atomics::detail::InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 497 · prototype

```
BOOST_ATOMIC_INTERLOCKED_IMPORT long __stdcall boost::atomics::detail::InterlockedCompareExchange(long volatile *,long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621087"></a>

## boost::atomics::detail::InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 498 · prototype

```
BOOST_ATOMIC_INTERLOCKED_IMPORT long __stdcall boost::atomics::detail::InterlockedExchange(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621088"></a>

## boost::atomics::detail::InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 499 · prototype

```
BOOST_ATOMIC_INTERLOCKED_IMPORT long __stdcall boost::atomics::detail::InterlockedExchangeAdd(long volatile *,long)
```

[Одноимённые определения макроса](macros.md#macro-709)

<a id="sym-1621089"></a>

## boost::atomics::detail::InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 500 · prototype

```
BOOST_ATOMIC_INTERLOCKED_IMPORT long __stdcall boost::atomics::detail::InterlockedIncrement(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621090"></a>

## boost::atomics::detail::InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 501 · prototype

```
BOOST_ATOMIC_INTERLOCKED_IMPORT long __stdcall boost::atomics::detail::InterlockedDecrement(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621091"></a>

## boost::atomics::detail::InterlockedCompareExchange64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 511 · prototype

```
BOOST_ATOMIC_INTERLOCKED_IMPORT __int64 __stdcall boost::atomics::detail::InterlockedCompareExchange64(__int64 volatile *,__int64,__int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621092"></a>

## boost::atomics::detail::InterlockedExchange64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 512 · prototype

```
BOOST_ATOMIC_INTERLOCKED_IMPORT __int64 __stdcall boost::atomics::detail::InterlockedExchange64(__int64 volatile *,__int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621093"></a>

## boost::atomics::detail::InterlockedExchangeAdd64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 513 · prototype

```
BOOST_ATOMIC_INTERLOCKED_IMPORT __int64 __stdcall boost::atomics::detail::InterlockedExchangeAdd64(__int64 volatile *,__int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621094"></a>

## boost::atomics::detail::InterlockedCompareExchangePointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 515 · prototype

```
BOOST_ATOMIC_INTERLOCKED_IMPORT void * __stdcall boost::atomics::detail::InterlockedCompareExchangePointer(void * volatile *,void *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621095"></a>

## boost::atomics::detail::InterlockedExchangePointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/interlocked.hpp, строка 516 · prototype

```
BOOST_ATOMIC_INTERLOCKED_IMPORT void * __stdcall boost::atomics::detail::InterlockedExchangePointer(void * volatile *,void *)
```

[Одноимённые определения макроса](macros.md#macro-710)

<a id="sym-1621096"></a>

## boost::atomics::detail::wait_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 39 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_some()
```

Границы Ctags · строки 39–54

```
41 Ветка препроцессора — #if defined(BOOST_WINDOWS)
42   Вызывает boost::winapi::SwitchToThread()
43   Ветка препроцессора — #elif defined(BOOST_HAS_NANOSLEEP)
47     Объявляет — struct ::timespec ts = {};
48     Записывает в ts.tv_sec значение 0
49     Записывает в ts.tv_nsec значение 1000
50     Вызывает ::nanosleep(&ts, NULL)
51     Ветка препроцессора — #else
52       Вызывает ::usleep(1)
```

<a id="sym-1621097"></a>

## boost::atomics::detail::lock_pool::short_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 58 · prototype

```
BOOST_ATOMIC_DECL void * boost::atomics::detail::lock_pool::short_lock(atomics::detail::uintptr_t h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621098"></a>

## boost::atomics::detail::lock_pool::long_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 59 · prototype

```
BOOST_ATOMIC_DECL void * boost::atomics::detail::lock_pool::long_lock(atomics::detail::uintptr_t h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621099"></a>

## boost::atomics::detail::lock_pool::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 60 · prototype

```
BOOST_ATOMIC_DECL void boost::atomics::detail::lock_pool::unlock(void * ls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621100"></a>

## boost::atomics::detail::lock_pool::allocate_wait_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 62 · prototype

```
BOOST_ATOMIC_DECL void * boost::atomics::detail::lock_pool::allocate_wait_state(void * ls,const volatile void * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621101"></a>

## boost::atomics::detail::lock_pool::free_wait_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 63 · prototype

```
BOOST_ATOMIC_DECL void boost::atomics::detail::lock_pool::free_wait_state(void * ls,void * ws)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621102"></a>

## boost::atomics::detail::lock_pool::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 64 · prototype

```
BOOST_ATOMIC_DECL void boost::atomics::detail::lock_pool::wait(void * ls,void * ws)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621103"></a>

## boost::atomics::detail::lock_pool::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 65 · prototype

```
BOOST_ATOMIC_DECL void boost::atomics::detail::lock_pool::notify_one(void * ls,const volatile void * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621104"></a>

## boost::atomics::detail::lock_pool::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 66 · prototype

```
BOOST_ATOMIC_DECL void boost::atomics::detail::lock_pool::notify_all(void * ls,const volatile void * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621105"></a>

## boost::atomics::detail::lock_pool::thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 68 · prototype

```
BOOST_ATOMIC_DECL void boost::atomics::detail::lock_pool::thread_fence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621106"></a>

## boost::atomics::detail::lock_pool::signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 69 · prototype

```
BOOST_ATOMIC_DECL void boost::atomics::detail::lock_pool::signal_fence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621107"></a>

## boost::atomics::detail::lock_pool::hash_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 72 · function

```
BOOST_FORCEINLINE atomics::detail::uintptr_t boost::atomics::detail::lock_pool::hash_ptr(const volatile void * addr)
```

Границы Ctags с фрагментами · строки 72–86

```
74 Объявляет — atomics::detail::uintptr_t ptr = (atomics::detail::uintptr_t)addr;
75 Объявляет — atomics::detail::uintptr_t h = ptr / Alignment;
81 Объявляет — BOOST_CONSTEXPR_OR_CONST std::size_t malloc_alignment = sizeof(void*) >= 8u ? 16u : 8u;
82 Обновляет BOOST_IF_CONSTEXPR (Alignment != malloc_alignment) операцией h ^= с ptr / malloc_alignment
85 Возвращает h
```

<a id="sym-1621108"></a>

## boost::atomics::detail::lock_pool::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 95 · function

```
boost::atomics::detail::lock_pool::scoped_lock::scoped_lock(const volatile void * addr)
```

AST с фрагментами · строки 95–102

```
97 Объявляет — atomics::detail::uintptr_t h = lock_pool::hash_ptr< Alignment >(addr);
98 Обновляет BOOST_IF_CONSTEXPR (!LongLock) операцией m_lock = с lock_pool::short_lock(h)
100 Объявляет — else m_lock = lock_pool::long_lock(h);
```

<a id="sym-1621109"></a>

## boost::atomics::detail::lock_pool::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 103 · function

```
boost::atomics::detail::lock_pool::scoped_lock::~scoped_lock()
```

Передаёт управление lock_pool::unlock с аргументами m_lock. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает lock_pool::unlock(m_lock)
```

<a id="sym-1621110"></a>

## boost::atomics::detail::lock_pool::scoped_lock::get_lock_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 108 · function

```
void * boost::atomics::detail::lock_pool::scoped_lock::get_lock_state() const
```

AST · строки 108–111

```
110 Возвращает m_lock
```

<a id="sym-1621111"></a>

## boost::atomics::detail::lock_pool::scoped_wait_state::scoped_wait_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 125 · function

```
boost::atomics::detail::lock_pool::scoped_wait_state::scoped_wait_state(const volatile void * addr)
```

AST · строки 125–129

```
125 Инициализирует — : scoped_lock< Alignment, true >(addr)
128 Записывает в m_wait_state значение lock_pool::allocate_wait_state(this->get_lock_state(), addr)
```

<a id="sym-1621112"></a>

## boost::atomics::detail::lock_pool::scoped_wait_state::~scoped_wait_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 130 · function

```
boost::atomics::detail::lock_pool::scoped_wait_state::~scoped_wait_state()
```

AST · строки 130–133

```
132 Вызывает lock_pool::free_wait_state(this->get_lock_state(), m_wait_state)
```

<a id="sym-1621113"></a>

## boost::atomics::detail::lock_pool::scoped_wait_state::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/lock_pool.hpp, строка 135 · function

```
void boost::atomics::detail::lock_pool::scoped_wait_state::wait()
```

Границы Ctags · строки 135–138

```
137 Вызывает lock_pool::wait(this->get_lock_state(), m_wait_state)
```

<a id="sym-1621114"></a>

## boost::atomics::detail::deduce_failure_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/memory_order_utils.hpp, строка 29 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR memory_order boost::atomics::detail::deduce_failure_order(memory_order order)
```

Границы Ctags · строки 29–32

```
31 Возвращает order == memory_order_acq_rel ? memory_order_acquire : (order == memory_order_release ? memory_order_relaxed : order)
```

<a id="sym-1621115"></a>

## boost::atomics::detail::cas_failure_order_must_not_be_stronger_than_success_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/memory_order_utils.hpp, строка 34 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR bool boost::atomics::detail::cas_failure_order_must_not_be_stronger_than_success_order(memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 34–39

```
38 Возвращает (static_cast< unsigned int >(failure_order) & 15u) <= (static_cast< unsigned int >(success_order) & 15u)
```

<a id="sym-1621116"></a>

## boost::atomics::detail::once_flag::BOOST_ATOMIC_DETAIL_ALIGNED_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/once_flag.hpp, строка 34 · prototype

```
boost::atomics::detail::once_flag::BOOST_ATOMIC_DETAIL_ALIGNED_VAR(once_flag_operations::storage_alignment,once_flag_operations::storage_type,m_flag)
```

[Одноимённые определения макроса](macros.md#macro-53)

<a id="sym-1621117"></a>

## boost::atomics::detail::core_arch_operations_gcc_arm_base::fence_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/ops_gcc_arm_common.hpp, строка 38 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_arm_base::fence_before(memory_order order)
```

Границы Ctags · строки 38–42

```
40 Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
41   Вызывает fence_arch_operations::hardware_full_fence()
```

<a id="sym-1621118"></a>

## boost::atomics::detail::core_arch_operations_gcc_arm_base::fence_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/ops_gcc_arm_common.hpp, строка 44 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_arm_base::fence_after(memory_order order)
```

Границы Ctags · строки 44–48

```
46 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
47   Вызывает fence_arch_operations::hardware_full_fence()
```

<a id="sym-1621119"></a>

## boost::atomics::detail::core_arch_operations_gcc_arm_base::fence_after_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/ops_gcc_arm_common.hpp, строка 50 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_arm_base::fence_after_store(memory_order order)
```

Границы Ctags · строки 50–54

```
52 Если (order == memory_order_seq_cst)
53   Вызывает fence_arch_operations::hardware_full_fence()
```

<a id="sym-1621120"></a>

## boost::atomics::detail::core_arch_operations_gcc_ppc_base::fence_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/ops_gcc_ppc_common.hpp, строка 47 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_ppc_base::fence_before(memory_order order)
```

Границы Ctags · строки 47–58

```
49 Ветка препроцессора — #if defined(__powerpc64__) || defined(__PPC64__)
50   Если (order == memory_order_seq_cst)
51     Операция — __asm__ __volatile__ ("sync" ::: "memory")
52   Иначе
52     Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
53       Операция — __asm__ __volatile__ ("lwsync" ::: "memory")
54   Ветка препроцессора — #else
55     Если ((static_cast< unsigned int >(order) & static_cast< unsigned int >(memory_order_release)) != 0u)
56       Операция — __asm__ __volatile__ ("sync" ::: "memory")
```

<a id="sym-1621121"></a>

## boost::atomics::detail::core_arch_operations_gcc_ppc_base::fence_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/ops_gcc_ppc_common.hpp, строка 60 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::core_arch_operations_gcc_ppc_base::fence_after(memory_order order)
```

Границы Ctags · строки 60–64

```
62 Если ((static_cast< unsigned int >(order) & (static_cast< unsigned int >(memory_order_consume) | static_cast< unsigned int >(memory_order_acquire))) != 0u)
63   Операция — __asm__ __volatile__ ("isync" ::: "memory")
```

<a id="sym-1621122"></a>

## _ReadWriteBarrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/ops_msvc_common.hpp, строка 32 · prototype

```
void _ReadWriteBarrier(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621123"></a>

## _mm_pause

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/pause.hpp, строка 22 · prototype

```
void _mm_pause(void)
```

[Одноимённые определения макроса](macros.md#macro-2261)

<a id="sym-1621124"></a>

## __yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/pause.hpp, строка 27 · prototype

```
void __yield(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621125"></a>

## boost::atomics::detail::pause

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/pause.hpp, строка 38 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::pause()
```

Границы Ctags · строки 38–60

```
40 Ветка препроцессора — #if defined(_MSC_VER)
41   Ветка препроцессора — #if defined(_M_AMD64) || defined(_M_IX86)
42     Вызывает _mm_pause()
43     Ветка препроцессора — #elif defined(_M_ARM64) || defined(_M_ARM)
44       Вызывает __yield()
46   Ветка препроцессора — #elif defined(__GNUC__)
47     Ветка препроцессора — #if defined(__i386__) || defined(__x86_64__)
48       Операция — __asm__ __volatile__("pause;" : : : "memory")
49       Ветка препроцессора — #elif (defined(__ARM_ARCH) && __ARM_ARCH >= 8) || defined(__ARM_ARCH_8A__) || defined(__aarch64__)
50         Операция — __asm__ __volatile__("yield;" : : : "memory")
51         Ветка препроцессора — #elif defined(__riscv) && __riscv_xlen == 64
52           Ветка препроцессора — #if defined(__riscv_zihintpause)
53             Операция — __asm__ __volatile__("pause" : : : "memory")
54             Ветка препроцессора — #else
56               Операция — __asm__ __volatile__ (".4byte 0x100000F")
```

<a id="sym-1621126"></a>

## boost::atomics::detail::non_atomic_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/storage_traits.hpp, строка 36 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::non_atomic_load(T const volatile & from,T & to)
```

Выполняет присваивание to из from. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 36–39

```
38 Записывает в to значение from
```

<a id="sym-1621127"></a>

## boost::atomics::detail::buffer_storage::BOOST_ATOMIC_DETAIL_ALIGNED_VAR_TPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/storage_traits.hpp, строка 45 · prototype

```
boost::atomics::detail::buffer_storage::BOOST_ATOMIC_DETAIL_ALIGNED_VAR_TPL(Alignment,data_type,data)
```

[Одноимённые определения макроса](macros.md#macro-54)

<a id="sym-1621128"></a>

## boost::atomics::detail::buffer_storage::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/storage_traits.hpp, строка 47 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::buffer_storage::operator !() const
```

Границы Ctags · строки 47–50

```
49 Возвращает (data[0] == 0u && BOOST_ATOMIC_DETAIL_MEMCMP(data, data + 1, Size - 1u) == 0)
```

<a id="sym-1621129"></a>

## boost::atomics::detail::buffer_storage::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/storage_traits.hpp, строка 52 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::buffer_storage::operator ==(buffer_storage const & that) const
```

Границы Ctags · строки 52–55

```
54 Возвращает BOOST_ATOMIC_DETAIL_MEMCMP(data, that.data, Size) == 0
```

<a id="sym-1621130"></a>

## boost::atomics::detail::buffer_storage::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/storage_traits.hpp, строка 57 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::buffer_storage::operator !=(buffer_storage const & that) const
```

Границы Ctags · строки 57–60

```
59 Возвращает BOOST_ATOMIC_DETAIL_MEMCMP(data, that.data, Size) != 0
```

<a id="sym-1621131"></a>

## boost::atomics::detail::non_atomic_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/storage_traits.hpp, строка 64 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::non_atomic_load(buffer_storage<Size,Alignment> const volatile & from,buffer_storage<Size,Alignment> & to)
```

Границы Ctags · строки 64–67

```
66 Вызывает BOOST_ATOMIC_DETAIL_MEMCPY(to.data, const_cast< unsigned char const* >(from.data), Size)
```

<a id="sym-1621132"></a>

## boost::atomics::detail::initialize_wait_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_on_address.hpp, строка 47 · prototype

```
BOOST_ATOMIC_DECL void boost::atomics::detail::initialize_wait_functions()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 55](symbols-1622.md#sym-1621133)

<a id="sym-1621133"></a>

## boost::atomics::detail::ensure_wait_functions_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_on_address.hpp, строка 49 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::ensure_wait_functions_initialized()
```

Границы Ctags · строки 49–56

```
51 Операция — static_assert(once_flag_operations::is_always_lock_free, "Boost.Atomic unsupported target platform: native atomic operations not implemented for bytes");
52 Если (BOOST_LIKELY(once_flag_operations::load(wait_functions_once_flag.m_flag, boost::memory_order_acquire) == 0u))
53   Завершает вызов без значения
55 Вызывает initialize_wait_functions()
```

<a id="sym-1621134"></a>

## boost::atomics::detail::__ulock_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_darwin_ulock.hpp, строка 38 · prototype

```
int boost::atomics::detail::__ulock_wait(uint32_t operation,void * addr,uint64_t value,uint32_t timeout)
```

Комментарий исходника

```
Timeout is in microseconds with zero meaning no timeout
```

<a id="sym-1621135"></a>

## boost::atomics::detail::__ulock_wait2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_darwin_ulock.hpp, строка 41 · prototype

```
int boost::atomics::detail::__ulock_wait2(uint32_t operation,void * addr,uint64_t value,uint64_t timeout,uint64_t value2)
```

Комментарий исходника

```
Timeout is in nanoseconds with zero meaning no timeout
```

<a id="sym-1621136"></a>

## boost::atomics::detail::__ulock_wake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_darwin_ulock.hpp, строка 43 · prototype

```
int boost::atomics::detail::__ulock_wake(uint32_t operation,void * addr,uint64_t wake_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621137"></a>

## boost::atomics::detail::wait_operations_darwin_ulock_common::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_darwin_ulock.hpp, строка 75 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::wait_operations_darwin_ulock_common::has_native_wait_notify(storage_type const volatile &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 75–78

```
77 Возвращает true
```

<a id="sym-1621138"></a>

## boost::atomics::detail::wait_operations_darwin_ulock_common::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_darwin_ulock.hpp, строка 80 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::wait_operations_darwin_ulock_common::wait(storage_type const volatile & storage,storage_type old_val,memory_order order)
```

AST · строки 80–94

```
82 Объявляет — storage_type new_val = base_type::load(storage, order);
83 Цикл с условием — while (new_val == old_val)
85   Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_HAS_DARWIN_ULOCK_WAIT2)
86     Вызывает __ulock_wait2(Opcode | ulock_flag_no_errno, const_cast< storage_type* >(&storage), old_val, 0u, 0u)
87     Ветка препроцессора — #else
88       Вызывает __ulock_wait(Opcode | ulock_flag_no_errno, const_cast< storage_type* >(&storage), old_val, 0u)
90   Записывает в new_val значение base_type::load(storage, order)
93 Возвращает new_val
```

<a id="sym-1621139"></a>

## boost::atomics::detail::wait_operations_darwin_ulock_common::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_darwin_ulock.hpp, строка 96 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations_darwin_ulock_common::notify_one(storage_type volatile & storage)
```

Границы Ctags · строки 96–104

```
98 Цикл с условием — while (true)
100   Объявляет — const int res = __ulock_wake(Opcode | ulock_flag_no_errno, const_cast< storage_type* >(&storage), 0u);
101   Если (BOOST_LIKELY(res != -EINTR))
102     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1621140"></a>

## boost::atomics::detail::wait_operations_darwin_ulock_common::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_darwin_ulock.hpp, строка 106 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations_darwin_ulock_common::notify_all(storage_type volatile & storage)
```

Границы Ctags · строки 106–114

```
108 Цикл с условием — while (true)
110   Объявляет — const int res = __ulock_wake(Opcode | ulock_flag_wake_all | ulock_flag_no_errno, const_cast< storage_type* >(&storage), 0u);
111   Если (BOOST_LIKELY(res != -EINTR))
112     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1621141"></a>

## boost::atomics::detail::wait_operations::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_dragonfly_umtx.hpp, строка 41 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::wait_operations::has_native_wait_notify(storage_type const volatile &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 41–44

```
43 Возвращает true
```

<a id="sym-1621142"></a>

## boost::atomics::detail::wait_operations::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_dragonfly_umtx.hpp, строка 46 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::wait_operations::wait(storage_type const volatile & storage,storage_type old_val,memory_order order)
```

AST · строки 46–56

```
48 Объявляет — storage_type new_val = base_type::load(storage, order);
49 Цикл с условием — while (new_val == old_val)
51   Вызывает ::umtx_sleep(reinterpret_cast< int* >(const_cast< storage_type* >(&storage)), static_cast< int >(old_val), 0)
52   Записывает в new_val значение base_type::load(storage, order)
55 Возвращает new_val
```

<a id="sym-1621143"></a>

## boost::atomics::detail::wait_operations::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_dragonfly_umtx.hpp, строка 58 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations::notify_one(storage_type volatile & storage)
```

Границы Ctags · строки 58–61

```
60 Вызывает ::umtx_wakeup(reinterpret_cast< int* >(const_cast< storage_type* >(&storage)), 1)
```

<a id="sym-1621144"></a>

## boost::atomics::detail::wait_operations::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_dragonfly_umtx.hpp, строка 63 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations::notify_all(storage_type volatile & storage)
```

Границы Ctags · строки 63–66

```
65 Вызывает ::umtx_wakeup(reinterpret_cast< int* >(const_cast< storage_type* >(&storage)), 0)
```

<a id="sym-1621145"></a>

## boost::atomics::detail::wait_operations_emulated::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_emulated.hpp, строка 44 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::wait_operations_emulated::has_native_wait_notify(storage_type const volatile &)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 44–47

```
46 Возвращает false
```

<a id="sym-1621146"></a>

## boost::atomics::detail::wait_operations_emulated::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_emulated.hpp, строка 54 · function

```
BOOST_NOINLINE storage_type boost::atomics::detail::wait_operations_emulated::wait(storage_type const volatile & storage,storage_type old_val,memory_order)
```

AST · строки 54–67

```
56 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
57 Объявляет — storage_type const& s = const_cast< storage_type const& >(storage);
58 Объявляет — scoped_wait_state wait_state(&storage);
59 Объявляет — storage_type new_val = s;
60 Цикл с условием — while (new_val == old_val)
62   Вызывает wait_state.wait()
63   Записывает в new_val значение s
66 Возвращает new_val
```

<a id="sym-1621147"></a>

## boost::atomics::detail::wait_operations_emulated::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_emulated.hpp, строка 69 · function

```
void boost::atomics::detail::wait_operations_emulated::notify_one(storage_type volatile & storage)
```

AST · строки 69–74

```
71 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
72 Объявляет — scoped_lock lock(&storage);
73 Вызывает lock_pool::notify_one(lock.get_lock_state(), &storage)
```

<a id="sym-1621148"></a>

## boost::atomics::detail::wait_operations_emulated::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_emulated.hpp, строка 76 · function

```
void boost::atomics::detail::wait_operations_emulated::notify_all(storage_type volatile & storage)
```

AST · строки 76–81

```
78 Операция — static_assert(!base_type::is_interprocess, "Boost.Atomic: operation invoked on a non-lock-free inter-process atomic object");
79 Объявляет — scoped_lock lock(&storage);
80 Вызывает lock_pool::notify_all(lock.get_lock_state(), &storage)
```

<a id="sym-1621149"></a>

## boost::atomics::detail::wait_operations_freebsd_umtx_common::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_freebsd_umtx.hpp, строка 46 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::wait_operations_freebsd_umtx_common::has_native_wait_notify(storage_type const volatile &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 46–49

```
48 Возвращает true
```

<a id="sym-1621150"></a>

## boost::atomics::detail::wait_operations_freebsd_umtx_common::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_freebsd_umtx.hpp, строка 51 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations_freebsd_umtx_common::notify_one(storage_type volatile & storage)
```

Границы Ctags · строки 51–54

```
53 Вызывает ::_umtx_op(const_cast< storage_type* >(&storage), UMTX_OP_WAKE, 1u, NULL, NULL)
```

<a id="sym-1621151"></a>

## boost::atomics::detail::wait_operations_freebsd_umtx_common::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_freebsd_umtx.hpp, строка 56 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations_freebsd_umtx_common::notify_all(storage_type volatile & storage)
```

Границы Ctags · строки 56–59

```
58 Вызывает ::_umtx_op(const_cast< storage_type* >(&storage), UMTX_OP_WAKE, (~static_cast< unsigned int >(0u)) >> 1, NULL, NULL)
```

<a id="sym-1621152"></a>

## boost::atomics::detail::wait_operations::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_freebsd_umtx.hpp, строка 74 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::wait_operations::wait(storage_type const volatile & storage,storage_type old_val,memory_order order)
```

AST · строки 74–84

```
76 Объявляет — storage_type new_val = base_type::load(storage, order);
77 Цикл с условием — while (new_val == old_val)
79   Вызывает ::_umtx_op(const_cast< storage_type* >(&storage), UMTX_OP_WAIT_UINT, old_val, NULL, NULL)
80   Записывает в new_val значение base_type::load(storage, order)
83 Возвращает new_val
```

<a id="sym-1621153"></a>

## boost::atomics::detail::wait_operations::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_freebsd_umtx.hpp, строка 98 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::wait_operations::wait(storage_type const volatile & storage,storage_type old_val,memory_order order)
```

AST · строки 98–108

```
100 Объявляет — storage_type new_val = base_type::load(storage, order);
101 Цикл с условием — while (new_val == old_val)
103   Вызывает ::_umtx_op(const_cast< storage_type* >(&storage), UMTX_OP_WAIT, old_val, NULL, NULL)
104   Записывает в new_val значение base_type::load(storage, order)
107 Возвращает new_val
```

<a id="sym-1621154"></a>

## boost::atomics::detail::wait_operations::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_futex.hpp, строка 40 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::wait_operations::has_native_wait_notify(storage_type const volatile &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 40–43

```
42 Возвращает true
```

<a id="sym-1621155"></a>

## boost::atomics::detail::wait_operations::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_futex.hpp, строка 45 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::wait_operations::wait(storage_type const volatile & storage,storage_type old_val,memory_order order)
```

AST · строки 45–55

```
47 Объявляет — storage_type new_val = base_type::load(storage, order);
48 Цикл с условием — while (new_val == old_val)
50   Вызывает atomics::detail::futex_wait_private(const_cast< storage_type* >(&storage), old_val)
51   Записывает в new_val значение base_type::load(storage, order)
54 Возвращает new_val
```

<a id="sym-1621156"></a>

## boost::atomics::detail::wait_operations::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_futex.hpp, строка 57 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations::notify_one(storage_type volatile & storage)
```

Границы Ctags · строки 57–60

```
59 Вызывает atomics::detail::futex_signal_private(const_cast< storage_type* >(&storage))
```

<a id="sym-1621157"></a>

## boost::atomics::detail::wait_operations::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_futex.hpp, строка 62 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations::notify_all(storage_type volatile & storage)
```

Границы Ctags · строки 62–65

```
64 Вызывает atomics::detail::futex_broadcast_private(const_cast< storage_type* >(&storage))
```

<a id="sym-1621158"></a>

## boost::atomics::detail::wait_operations::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_futex.hpp, строка 77 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::wait_operations::has_native_wait_notify(storage_type const volatile &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 77–80

```
79 Возвращает true
```

<a id="sym-1621159"></a>

## boost::atomics::detail::wait_operations::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_futex.hpp, строка 82 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::wait_operations::wait(storage_type const volatile & storage,storage_type old_val,memory_order order)
```

AST · строки 82–92

```
84 Объявляет — storage_type new_val = base_type::load(storage, order);
85 Цикл с условием — while (new_val == old_val)
87   Вызывает atomics::detail::futex_wait(const_cast< storage_type* >(&storage), old_val)
88   Записывает в new_val значение base_type::load(storage, order)
91 Возвращает new_val
```

<a id="sym-1621160"></a>

## boost::atomics::detail::wait_operations::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_futex.hpp, строка 94 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations::notify_one(storage_type volatile & storage)
```

Границы Ctags · строки 94–97

```
96 Вызывает atomics::detail::futex_signal(const_cast< storage_type* >(&storage))
```

<a id="sym-1621161"></a>

## boost::atomics::detail::wait_operations::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_futex.hpp, строка 99 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations::notify_all(storage_type volatile & storage)
```

Границы Ctags · строки 99–102

```
101 Вызывает atomics::detail::futex_broadcast(const_cast< storage_type* >(&storage))
```

<a id="sym-1621162"></a>

## boost::atomics::detail::wait_operations_generic::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_generic.hpp, строка 48 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::wait_operations_generic::has_native_wait_notify(storage_type const volatile &)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 48–51

```
50 Возвращает false
```

<a id="sym-1621163"></a>

## boost::atomics::detail::wait_operations_generic::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_generic.hpp, строка 53 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::wait_operations_generic::wait(storage_type const volatile & storage,storage_type old_val,memory_order order)
```

AST · строки 53–68

```
55 Объявляет — storage_type new_val = base_type::load(storage, order);
56 Если (new_val == old_val)
58   Объявляет — scoped_wait_state wait_state(&storage);
59   Записывает в new_val значение base_type::load(storage, order)
60   Цикл с условием — while (new_val == old_val)
62     Вызывает wait_state.wait()
63     Записывает в new_val значение base_type::load(storage, order)
67 Возвращает new_val
```

<a id="sym-1621164"></a>

## boost::atomics::detail::wait_operations_generic::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_generic.hpp, строка 70 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations_generic::notify_one(storage_type volatile & storage)
```

Границы Ctags · строки 70–74

```
72 Объявляет — scoped_lock lock(&storage);
73 Вызывает lock_pool::notify_one(lock.get_lock_state(), &storage)
```

<a id="sym-1621165"></a>

## boost::atomics::detail::wait_operations_generic::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_generic.hpp, строка 76 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations_generic::notify_all(storage_type volatile & storage)
```

Границы Ctags · строки 76–80

```
78 Объявляет — scoped_lock lock(&storage);
79 Вызывает lock_pool::notify_all(lock.get_lock_state(), &storage)
```

<a id="sym-1621166"></a>

## boost::atomics::detail::wait_operations_generic::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_generic.hpp, строка 92 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::wait_operations_generic::has_native_wait_notify(storage_type const volatile &)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 92–95

```
94 Возвращает false
```

<a id="sym-1621167"></a>

## boost::atomics::detail::wait_operations_generic::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_generic.hpp, строка 97 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::wait_operations_generic::wait(storage_type const volatile & storage,storage_type old_val,memory_order order)
```

AST · строки 97–120

```
99 Объявляет — storage_type new_val = base_type::load(storage, order);
100 Если (new_val == old_val)
102   Цикл — for (unsigned int i = 0u; i < 16u; ++i)
104     Вызывает atomics::detail::pause()
105     Записывает в new_val значение base_type::load(storage, order)
106     Если (new_val != old_val)
107       Переходит к метке — goto finish;
110   Тело цикла — do
112     Вызывает atomics::detail::wait_some()
113     Записывает в new_val значение base_type::load(storage, order)
110   Условие продолжения — (new_val == old_val)
118 Операция — finish: return new_val;
```

<a id="sym-1621168"></a>

## boost::atomics::detail::wait_operations_generic::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_generic.hpp, строка 122 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations_generic::notify_one(storage_type volatile &)
```

Границы Ctags · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-1621169"></a>

## boost::atomics::detail::wait_operations_generic::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_generic.hpp, строка 126 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations_generic::notify_all(storage_type volatile &)
```

Границы Ctags · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-1621170"></a>

## boost::atomics::detail::wait_operations_windows::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_windows.hpp, строка 60 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::wait_operations_windows::has_native_wait_notify(storage_type const volatile &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 60–63

```
62 Возвращает true
```

<a id="sym-1621171"></a>

## boost::atomics::detail::wait_operations_windows::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_windows.hpp, строка 65 · function

```
BOOST_FORCEINLINE storage_type boost::atomics::detail::wait_operations_windows::wait(storage_type const volatile & storage,storage_type old_val,memory_order order)
```

AST · строки 65–75

```
67 Объявляет — storage_type new_val = base_type::load(storage, order);
68 Цикл с условием — while (new_val == old_val)
70   Вызывает boost::winapi::WaitOnAddress(const_cast< storage_type* >(&storage), &old_val, Size, boost::winapi::infinite)
71   Записывает в new_val значение base_type::load(storage, order)
74 Возвращает new_val
```

<a id="sym-1621172"></a>

## boost::atomics::detail::wait_operations_windows::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_windows.hpp, строка 77 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations_windows::notify_one(storage_type volatile & storage)
```

Границы Ctags · строки 77–80

```
79 Вызывает boost::winapi::WakeByAddressSingle(const_cast< storage_type* >(&storage))
```

<a id="sym-1621173"></a>

## boost::atomics::detail::wait_operations_windows::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/wait_ops_windows.hpp, строка 82 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::wait_operations_windows::notify_all(storage_type volatile & storage)
```

Границы Ctags · строки 82–85

```
84 Вызывает boost::winapi::WakeByAddressAll(const_cast< storage_type* >(&storage))
```

<a id="sym-1621174"></a>

## boost::atomics::atomic_thread_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/fences.hpp, строка 37 · function

```
BOOST_FORCEINLINE void boost::atomics::atomic_thread_fence(memory_order order)
```

Передаёт управление atomics::detail::fence_operations::thread_fence с аргументами order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 37–40

```
39 Вызывает atomics::detail::fence_operations::thread_fence(order)
```

<a id="sym-1621175"></a>

## boost::atomics::atomic_signal_fence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/fences.hpp, строка 42 · function

```
BOOST_FORCEINLINE void boost::atomics::atomic_signal_fence(memory_order order)
```

Передаёт управление atomics::detail::fence_operations::signal_fence с аргументами order. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 42–45

```
44 Вызывает atomics::detail::fence_operations::signal_fence(order)
```

<a id="sym-1621176"></a>

## boost::atomics::ipc_atomic::ipc_atomic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/ipc_atomic.hpp, строка 52 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_UNION_INIT boost::atomics::ipc_atomic::ipc_atomic()
```

Границы Ctags · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1621177"></a>

## boost::atomics::ipc_atomic::ipc_atomic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/ipc_atomic.hpp, строка 56 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_UNION_INIT boost::atomics::ipc_atomic::ipc_atomic(value_arg_type v)
```

Границы Ctags · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1621178"></a>

## boost::atomics::ipc_atomic::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/ipc_atomic.hpp, строка 60 · function

```
BOOST_FORCEINLINE value_type boost::atomics::ipc_atomic::operator =(value_arg_type v)
```

Границы Ctags · строки 60–64

```
62 Вызывает this->store(v)
63 Возвращает v
```

<a id="sym-1621179"></a>

## boost::atomics::ipc_atomic::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/ipc_atomic.hpp, строка 66 · function

```
BOOST_FORCEINLINE value_type boost::atomics::ipc_atomic::operator =(value_arg_type v)
```

Границы Ctags · строки 66–70

```
68 Вызывает this->store(v)
69 Возвращает v
```

<a id="sym-1621180"></a>

## boost::atomics::ipc_atomic::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/ipc_atomic.hpp, строка 72 · function

```
BOOST_FORCEINLINE boost::atomics::ipc_atomic::operator value_type() const
```

Возвращает результат this->load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–75

```
74 Возвращает this->load()
```

<a id="sym-1621181"></a>

## boost::atomics::ipc_atomic_ref::ipc_atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/ipc_atomic_ref.hpp, строка 55 · function

```
boost::atomics::ipc_atomic_ref::ipc_atomic_ref(ipc_atomic_ref const & that)
```

Границы Ctags · строки 55–60

```
59 Вызывает BOOST_ASSERT((((atomics::detail::uintptr_t)this->m_value) & (base_type::required_alignment - 1u)) == 0u)
```

<a id="sym-1621182"></a>

## boost::atomics::ipc_atomic_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/ipc_atomic_ref.hpp, строка 62 · function

```
BOOST_FORCEINLINE value_type boost::atomics::ipc_atomic_ref::operator =(value_arg_type v) const
```

Границы Ctags · строки 62–66

```
64 Вызывает this->store(v)
65 Возвращает v
```

<a id="sym-1621183"></a>

## boost::atomics::ipc_atomic_ref::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/ipc_atomic_ref.hpp, строка 68 · function

```
BOOST_FORCEINLINE boost::atomics::ipc_atomic_ref::operator value_type() const
```

Возвращает результат this->load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–71

```
70 Возвращает this->load()
```

<a id="sym-1621184"></a>

## boost::atomics::ipc_atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/ipc_atomic_ref.hpp, строка 78 · prototype

```
boost::atomics::ipc_atomic_ref(T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621185"></a>

## boost::atomics::make_ipc_atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/ipc_atomic_ref.hpp, строка 83 · function

```
BOOST_FORCEINLINE ipc_atomic_ref<T> boost::atomics::make_ipc_atomic_ref(T & value)
```

AST · строки 83–86

```
85 Возвращает ipc_atomic_ref< T >(value)
```

<a id="sym-1621186"></a>

## boost::beast::http::icy_stream::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 73 · function

```
net::const_buffer boost::beast::http::icy_stream::version()
```

AST · строки 73–76

```
75 Возвращает {"HTTP/1.1", 8}
```

<a id="sym-1621187"></a>

## boost::beast::http::icy_stream::icy_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 86 · prototype

```
boost::beast::http::icy_stream::icy_stream(icy_stream &&)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621188"></a>

## boost::beast::http::icy_stream::icy_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 87 · prototype

```
boost::beast::http::icy_stream::icy_stream(icy_stream const &)
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621189"></a>

## boost::beast::http::icy_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 88 · prototype

```
icy_stream & boost::beast::http::icy_stream::operator =(icy_stream &&)
```

Явное объявление · строки 88–88

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1621190"></a>

## boost::beast::http::icy_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 89 · prototype

```
icy_stream & boost::beast::http::icy_stream::operator =(icy_stream const &)
```

Явное объявление · строки 89–89

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1621191"></a>

## boost::beast::http::icy_stream::~icy_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 96 · prototype

```
boost::beast::http::icy_stream::~icy_stream()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621192"></a>

## boost::beast::http::icy_stream::icy_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 104 · prototype

```
boost::beast::http::icy_stream::icy_stream(Args &&...args)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621207)

<a id="sym-1621193"></a>

## boost::beast::http::icy_stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 116 · function

```
executor_type boost::beast::http::icy_stream::get_executor()
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает stream_.get_executor()
```

<a id="sym-1621194"></a>

## boost::beast::http::icy_stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 130 · function

```
next_layer_type & boost::beast::http::icy_stream::next_layer()
```

AST · строки 130–133

```
132 Возвращает stream_
```

<a id="sym-1621195"></a>

## boost::beast::http::icy_stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 144 · function

```
next_layer_type const & boost::beast::http::icy_stream::next_layer() const
```

AST · строки 144–147

```
146 Возвращает stream_
```

<a id="sym-1621196"></a>

## boost::beast::http::icy_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 170 · prototype

```
std::size_t boost::beast::http::icy_stream::read_some(MutableBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621208)

<a id="sym-1621197"></a>

## boost::beast::http::icy_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 191 · prototype

```
std::size_t boost::beast::http::icy_stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621209)

<a id="sym-1621198"></a>

## boost::beast::http::icy_stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 233 · prototype

```
ReadHandler boost::beast::http::icy_stream::async_read_some(MutableBufferSequence const & buffers,ReadHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1621199"></a>

## boost::beast::http::icy_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 256 · prototype

```
std::size_t boost::beast::http::icy_stream::write_some(ConstBufferSequence const & buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621200"></a>

## boost::beast::http::icy_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 276 · prototype

```
std::size_t boost::beast::http::icy_stream::write_some(ConstBufferSequence const & buffers,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621201"></a>

## boost::beast::http::icy_stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/icy_stream.hpp, строка 317 · prototype

```
WriteHandler boost::beast::http::icy_stream::async_write_some(ConstBufferSequence const & buffers,WriteHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1621202"></a>

## boost::beast::http::detail::is_icy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 33 · function

```
boost::tribool boost::beast::http::detail::is_icy(ConstBufferSequence const & buffers)
```

AST · строки 33–48

```
35 Объявляет — char buf[3];
36 Объявляет — auto const n = net::buffer_copy( net::mutable_buffer(buf, 3), buffers);
39 Если (n >= 1 && buf[0] != 'I')
40   Возвращает false
41 Если (n >= 2 && buf[1] != 'C')
42   Возвращает false
43 Если (n >= 3 && buf[2] != 'Y')
44   Возвращает false
45 Если (n < 3)
46   Возвращает boost::indeterminate
47 Возвращает true
```

<a id="sym-1621203"></a>

## boost::beast::http::icy_stream::ops::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 70 · function

```
boost::beast::http::icy_stream::ops::read_op::read_op(Handler_ && h,icy_stream & s,Buffers const & b)
```

AST · строки 70–81

```
74 Инициализирует — : async_base<Handler, beast::executor_type<icy_stream>>( std::forward<Handler_>(h), s.get_executor()) , s_(s) , b_(b)
80 Вызывает (*this)({}, 0, false)
```

<a id="sym-1621204"></a>

## boost::beast::http::icy_stream::ops::read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 84 · function

```
void boost::beast::http::icy_stream::ops::read_op::operator ()(error_code ec,std::size_t bytes_transferred,bool cont=true)
```

AST с фрагментами · строки 84–165

```
89 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
123 Если (s_.n_ > 0)
125   Записывает в bytes_transferred значение net::buffer_copy( b_, net::const_buffer(s_.buf_, s_.n_))
127   Обновляет s_.n_ операцией -= с static_cast<char>(bytes_transferred)
128   Вызывает std::memmove( s_.buf_, s_.buf_ + bytes_transferred, sizeof(s_.buf_) - bytes_transferred)
133 Иначе
135   Операция — BOOST_ASIO_CORO_YIELD { BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "http::icy_stream::async_read_some"))
141   Вызывает s_.next_layer().async_read_some( b_, std::move(*this))
```

<a id="sym-1621205"></a>

## boost::beast::http::icy_stream::ops::run_read_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 175 · function

```
executor_type boost::beast::http::icy_stream::ops::run_read_op::get_executor() const
```

Возвращает результат self->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает self->get_executor()
```

<a id="sym-1621206"></a>

## boost::beast::http::icy_stream::ops::run_read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 182 · function

```
void boost::beast::http::icy_stream::ops::run_read_op::operator ()(ReadHandler && h,Buffers const & b)
```

AST · строки 182–199

```
190 Операция — static_assert( beast::detail::is_invocable<ReadHandler, void(error_code, std::size_t)>::value, "ReadHandler type requirements not met");
195 Вызывает read_op< Buffers, typename std::decay<ReadHandler>::type>( std::forward<ReadHandler>(h), *self, b)
```

<a id="sym-1621207"></a>

## boost::beast::http::icy_stream::icy_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 209 · function

```
boost::beast::http::icy_stream::icy_stream(Args &&...args)
```

AST · строки 209–213

```
210 Инициализирует — : stream_(std::forward<Args>(args)...)
212 Вызывает std::memset(buf_, 0, sizeof(buf_))
```

<a id="sym-1621208"></a>

## boost::beast::http::icy_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 219 · function

```
std::size_t boost::beast::http::icy_stream::read_some(MutableBufferSequence const & buffers)
```

AST · строки 219–231

```
221 Операция — static_assert(is_sync_read_stream<next_layer_type>::value, "SyncReadStream type requirements not met");
223 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
226 Объявляет — error_code ec;
227 Объявляет — auto n = read_some(buffers, ec);
228 Если (ec)
229   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
230 Возвращает n
```

<a id="sym-1621209"></a>

## boost::beast::http::icy_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 237 · function

```
std::size_t boost::beast::http::icy_stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

AST · строки 237–284

```
239 Операция — static_assert(is_sync_read_stream<next_layer_type>::value, "SyncReadStream type requirements not met");
241 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
244 Объявляет — std::size_t bytes_transferred;
245 Если (detect_)
247   Вызывает BOOST_ASSERT(n_ == 0)
248   Цикл — for(;;)
251     Записывает в bytes_transferred значение next_layer().read_some( net::mutable_buffer(buf_ + n_, 3 - n_), ec)
253     Обновляет n_ операцией += с static_cast<char>(bytes_transferred)
254     Если (ec)
255       Возвращает 0
256     Объявляет — auto result = detail::is_icy( net::const_buffer(buf_, n_));
258     Если (boost::indeterminate(result))
259       Переходит к следующей итерации — continue;
260     Если (result)
261       Записывает в n_ значение static_cast<char>(net::buffer_copy( net::buffer(buf_, sizeof(buf_)), icy_stream::version()))
264     Выходит из ближайшего цикла или switch — break;
266   Записывает в detect_ значение false
268 Если (n_ > 0)
270   Записывает в bytes_transferred значение net::buffer_copy( buffers, net::const_buffer(buf_, n_))
272   Обновляет n_ операцией -= с static_cast<char>(bytes_transferred)
273   Вызывает std::memmove( buf_, buf_ + bytes_transferred, sizeof(buf_) - bytes_transferred)
278 Иначе
280   Записывает в bytes_transferred значение next_layer().read_some(buffers, ec)
283 Возвращает bytes_transferred
```

<a id="sym-1621210"></a>

## boost::beast::http::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 290 · function

```
boost::beast::http::BOOST_BEAST_ASYNC_RESULT2(ReadHandler)
```

Текст тела в диапазоне Ctags · строки 290–307

```
296 Строка реализации — static_assert(is_async_read_stream<next_layer_type>::value,
297 Строка реализации — "AsyncReadStream type requirements not met");
298 Строка реализации — static_assert(net::is_mutable_buffer_sequence<
299 Строка реализации — MutableBufferSequence >::value,
300 Строка реализации — "MutableBufferSequence type requirements not met");
301 Возвращает — return net::async_initiate<
302 Строка реализации — ReadHandler,
303 Строка реализации — void(error_code, std::size_t)>(
304 Строка реализации — typename ops::run_read_op{this},
305 Строка реализации — handler,
306 Строка реализации — buffers);
```

<a id="sym-1621211"></a>

## boost::beast::http::icy_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 313 · function

```
std::size_t boost::beast::http::icy_stream::write_some(MutableBufferSequence const & buffers)
```

AST · строки 313–321

```
315 Операция — static_assert(is_sync_write_stream<next_layer_type>::value, "SyncWriteStream type requirements not met");
317 Операция — static_assert(net::is_const_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
320 Возвращает stream_.write_some(buffers)
```

<a id="sym-1621212"></a>

## boost::beast::http::icy_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 327 · function

```
std::size_t boost::beast::http::icy_stream::write_some(MutableBufferSequence const & buffers,error_code & ec)
```

AST · строки 327–335

```
329 Операция — static_assert(is_sync_write_stream<next_layer_type>::value, "SyncWriteStream type requirements not met");
331 Операция — static_assert(net::is_const_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
334 Возвращает stream_.write_some(buffers, ec)
```

<a id="sym-1621213"></a>

## boost::beast::http::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/http/impl/icy_stream.hpp, строка 341 · function

```
boost::beast::http::BOOST_BEAST_ASYNC_RESULT2(WriteHandler)
```

Границы Ctags · строки 341–354

```
347 Операция — static_assert(is_async_write_stream<next_layer_type>::value, "AsyncWriteStream type requirements not met");
349 Операция — static_assert(net::is_const_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
352 Возвращает stream_.async_write_some( buffers, std::forward<WriteHandler>(handler))
```

<a id="sym-1621214"></a>

## boost::beast::test::detail::stream_service_impl::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 40 · prototype

```
BOOST_BEAST_DECL void boost::beast::test::detail::stream_service_impl::remove(stream_state & impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621215"></a>

## boost::beast::test::detail::stream_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 52 · prototype

```
BOOST_BEAST_DECL void boost::beast::test::detail::stream_service::shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621216"></a>

## boost::beast::test::detail::stream_service::stream_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 57 · prototype

```
BOOST_BEAST_DECL boost::beast::test::detail::stream_service::stream_service(net::execution_context & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621217"></a>

## boost::beast::test::detail::stream_service::make_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 62 · prototype

```
boost::shared_ptr<detail::stream_state> boost::beast::test::detail::stream_service::make_impl(net::any_io_executor exec,test::fail_count * fc)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621227)

<a id="sym-1621218"></a>

## boost::beast::test::detail::stream_read_op_base::~stream_read_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 72 · prototype

```
boost::beast::test::detail::stream_read_op_base::~stream_read_op_base()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621219"></a>

## boost::beast::test::detail::stream_read_op_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 73 · prototype

```
void boost::beast::test::detail::stream_read_op_base::operator ()(error_code ec)
```

Явное объявление · строки 73–73

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1621220"></a>

## boost::beast::test::detail::stream_state::stream_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 106 · prototype

```
BOOST_BEAST_DECL boost::beast::test::detail::stream_state::stream_state(net::any_io_executor exec_,boost::weak_ptr<stream_service_impl> wp_,fail_count * fc_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621221"></a>

## boost::beast::test::detail::stream_state::~stream_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 112 · prototype

```
BOOST_BEAST_DECL boost::beast::test::detail::stream_state::~stream_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621222"></a>

## boost::beast::test::detail::stream_state::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 116 · prototype

```
BOOST_BEAST_DECL void boost::beast::test::detail::stream_state::remove()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621223"></a>

## boost::beast::test::detail::stream_state::notify_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 120 · prototype

```
BOOST_BEAST_DECL void boost::beast::test::detail::stream_state::notify_read()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621224"></a>

## boost::beast::test::detail::stream_state::cancel_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.hpp, строка 124 · prototype

```
BOOST_BEAST_DECL void boost::beast::test::detail::stream_state::cancel_read()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621225"></a>

## boost::beast::test::detail::stream_service::stream_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.ipp, строка 27 · function

```
boost::beast::test::detail::stream_service::stream_service(net::execution_context & ctx)
```

AST · строки 27–31

```
28 Инициализирует — : beast::detail::service_base<stream_service>(ctx) , sp_(boost::make_shared<stream_service_impl>())
30 Пустое тело функции.
```

<a id="sym-1621226"></a>

## boost::beast::test::detail::stream_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.ipp, строка 35 · function

```
void boost::beast::test::detail::stream_service::shutdown()
```

AST · строки 35–46

```
37 Объявляет — std::vector<std::unique_ptr<detail::stream_read_op_base>> v;
38 Объявляет — std::lock_guard<std::mutex> g1(sp_->m_);
39 Вызывает v.reserve(sp_->v_.size())
40 Перебор — for(auto p : sp_->v_)
42   Объявляет — std::lock_guard<std::mutex> g2(p->m);
43   Вызывает v.emplace_back(std::move(p->op))
44   Записывает в p->code значение detail::stream_status::eof
```

<a id="sym-1621227"></a>

## boost::beast::test::detail::stream_service::make_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.ipp, строка 50 · function

```
boost::shared_ptr<detail::stream_state> boost::beast::test::detail::stream_service::make_impl(net::any_io_executor exec,test::fail_count * fc)
```

AST · строки 50–67

```
55 Ветка препроцессора — #if defined(BOOST_ASIO_USE_TS_EXECUTOR_AS_DEFAULT)
56   Объявляет — auto& ctx = exec.context();
57   Ветка препроцессора — #else
58     Объявляет — auto& ctx = net::query( exec, net::execution::context);
62 Объявляет — auto& svc = net::use_service<stream_service>(ctx);
63 Объявляет — auto sp = boost::make_shared<detail::stream_state>(exec, svc.sp_, fc);
64 Объявляет — std::lock_guard<std::mutex> g(svc.sp_->m_);
65 Вызывает svc.sp_->v_.push_back(sp.get())
66 Возвращает sp
```

<a id="sym-1621228"></a>

## boost::beast::test::detail::stream_service_impl::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.ipp, строка 73 · function

```
void boost::beast::test::detail::stream_service_impl::remove(stream_state & impl)
```

AST · строки 73–80

```
75 Объявляет — std::lock_guard<std::mutex> g(m_);
76 Записывает в *std::find( v_.begin(), v_.end(), &impl) значение std::move(v_.back())
79 Вызывает v_.pop_back()
```

<a id="sym-1621229"></a>

## boost::beast::test::detail::stream_state::stream_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.ipp, строка 85 · function

```
boost::beast::test::detail::stream_state::stream_state(net::any_io_executor exec_,boost::weak_ptr<stream_service_impl> wp_,fail_count * fc_)
```

AST · строки 85–93

```
89 Инициализирует — : exec(std::move(exec_)) , wp(std::move(wp_)) , fc(fc_)
92 Пустое тело функции.
```

<a id="sym-1621230"></a>

## boost::beast::test::detail::stream_state::~stream_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.ipp, строка 96 · function

```
boost::beast::test::detail::stream_state::~stream_state()
```

AST · строки 96–101

```
99 Если (op != nullptr)
100   Вызывает (*op)(net::error::operation_aborted)
```

<a id="sym-1621231"></a>

## boost::beast::test::detail::stream_state::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.ipp, строка 105 · function

```
void boost::beast::test::detail::stream_state::remove()
```

AST · строки 105–114

```
107 Объявляет — auto sp = wp.lock();
111 Вызывает BOOST_ASSERT(sp)
113 Вызывает sp->remove(*this)
```

<a id="sym-1621232"></a>

## boost::beast::test::detail::stream_state::notify_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.ipp, строка 118 · function

```
void boost::beast::test::detail::stream_state::notify_read()
```

AST с фрагментами · строки 118–129

```
120 Если (op)
122   Объявляет — auto op_ = std::move(op);
123   Вызывает op_->operator()(error_code{})
125 Иначе
127   Вызывает cv.notify_all()
```

<a id="sym-1621233"></a>

## boost::beast::test::detail::stream_state::cancel_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/detail/stream_state.ipp, строка 133 · function

```
void boost::beast::test::detail::stream_state::cancel_read()
```

AST · строки 133–143

```
135 Объявляет — std::unique_ptr<stream_read_op_base> p;
137 Объявляет — std::lock_guard<std::mutex> lock(m);
138 Записывает в code значение stream_status::eof
139 Записывает в p значение std::move(op)
141 Если (p != nullptr)
142   Вызывает (*p)(net::error::operation_aborted)
```

<a id="sym-1621234"></a>

## boost::beast::test::fail_count::fail_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/fail_count.hpp, строка 38 · prototype

```
boost::beast::test::fail_count::fail_count(fail_count &&)
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621235"></a>

## boost::beast::test::fail_count::fail_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/fail_count.hpp, строка 47 · prototype

```
BOOST_BEAST_DECL boost::beast::test::fail_count::fail_count(std::size_t n,error_code ev=error::test_failure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621236"></a>

## boost::beast::test::fail_count::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/fail_count.hpp, строка 54 · prototype

```
BOOST_BEAST_DECL void boost::beast::test::fail_count::fail()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621237"></a>

## boost::beast::test::fail_count::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/fail_count.hpp, строка 59 · prototype

```
BOOST_BEAST_DECL bool boost::beast::test::fail_count::fail(error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621238"></a>

## boost::beast::test::handler::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 40 · function

```
boost::beast::test::handler::handler(boost::source_location loc=BOOST_CURRENT_LOCATION)
```

AST · строки 40–40

```
40 Инициализирует — : loc_(loc)
40 Пустое тело функции.
```

<a id="sym-1621239"></a>

## boost::beast::test::handler::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 43 · function

```
boost::beast::test::handler::handler(error_code ec,boost::source_location loc=BOOST_CURRENT_LOCATION)
```

AST · строки 43–46

```
44 Инициализирует — : ec_(ec), loc_(loc)
45 Пустое тело функции.
```

<a id="sym-1621240"></a>

## boost::beast::test::handler::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 49 · function

```
boost::beast::test::handler::handler(boost::none_t,boost::source_location loc=BOOST_CURRENT_LOCATION)
```

AST · строки 49–51

```
49 Инициализирует — : loc_(loc)
50 Пустое тело функции.
```

<a id="sym-1621241"></a>

## boost::beast::test::handler::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 53 · function

```
boost::beast::test::handler::handler(handler && other)
```

AST · строки 53–59

```
54 Инициализирует — : ec_(other.ec_) , pass_(boost::exchange(other.pass_, true)) , loc_(other.loc_)
58 Пустое тело функции.
```

<a id="sym-1621242"></a>

## boost::beast::test::handler::~handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 61 · function

```
boost::beast::test::handler::~handler()
```

AST · строки 61–64

```
63 Вызывает ::boost::beast::unit_test::suite::this_suite()->expect(pass_, loc_.file_name(), loc_.line())
```

<a id="sym-1621243"></a>

## boost::beast::test::handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 68 · function

```
void boost::beast::test::handler::operator ()(error_code ec,Args &&...)
```

AST · строки 68–76

```
70 Вызывает ::boost::beast::unit_test::suite::this_suite()->expect(!pass_, loc_.file_name(), loc_.line())
71 Если (ec_ && ec != *ec_)
72   Вызывает ::boost::beast::unit_test::suite::this_suite()->fail(ec.message(), loc_.file_name(), loc_.line())
73 Иначе
74   Вызывает ::boost::beast::unit_test::suite::this_suite()->pass()
75 Записывает в pass_ значение true
```

<a id="sym-1621244"></a>

## boost::beast::test::handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 79 · function

```
void boost::beast::test::handler::operator ()()
```

AST · строки 79–88

```
81 Вызывает ::boost::beast::unit_test::suite::this_suite()->expect(!pass_, loc_.file_name(), loc_.line())
82 Если (ec_ && ec_->failed())
83   Вызывает ::boost::beast::unit_test::suite::this_suite()->fail(ec_->message(), loc_.file_name(), loc_.line())
84 Иначе
85   Вызывает ::boost::beast::unit_test::suite::this_suite()->pass()
87 Записывает в pass_ значение true
```

<a id="sym-1621245"></a>

## boost::beast::test::handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 94 · function

```
void boost::beast::test::handler::operator ()(Arg0 &&,Args &&...)
```

AST · строки 94–102

```
96 Вызывает ::boost::beast::unit_test::suite::this_suite()->expect(!pass_, loc_.file_name(), loc_.line())
97 Если (ec_ && ec_->failed())
98   Вызывает ::boost::beast::unit_test::suite::this_suite()->fail(ec_->message(), loc_.file_name(), loc_.line())
99 Иначе
100   Вызывает ::boost::beast::unit_test::suite::this_suite()->pass()
101 Записывает в pass_ значение true
```

<a id="sym-1621246"></a>

## boost::beast::test::success_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 117 · function

```
handler boost::beast::test::success_handler(boost::source_location loc=BOOST_CURRENT_LOCATION)
```

Возвращает результат handler с аргументами error_code{}, loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает handler(error_code{}, loc)
```

<a id="sym-1621247"></a>

## boost::beast::test::any_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 131 · function

```
handler boost::beast::test::any_handler(boost::source_location loc=BOOST_CURRENT_LOCATION)
```

Возвращает результат handler с аргументами boost::none, loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает handler(boost::none, loc)
```

<a id="sym-1621248"></a>

## boost::beast::test::fail_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 150 · function

```
handler boost::beast::test::fail_handler(error_code ec,boost::source_location loc=BOOST_CURRENT_LOCATION)
```

Возвращает результат handler с аргументами ec, loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает handler(ec, loc)
```

<a id="sym-1621249"></a>

## boost::beast::test::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 166 · function

```
void boost::beast::test::run(net::io_context & ioc)
```

AST · строки 166–170

```
168 Вызывает ioc.run()
169 Вызывает ioc.restart()
```

<a id="sym-1621250"></a>

## boost::beast::test::run_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/handler.hpp, строка 187 · function

```
void boost::beast::test::run_for(net::io_context & ioc,std::chrono::duration<Rep,Period> elapsed)
```

AST · строки 187–193

```
191 Вызывает ioc.run_for(elapsed)
192 Вызывает ioc.restart()
```

<a id="sym-1621251"></a>

## boost::beast::test::immediate_executor::immediate_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/immediate_executor.hpp, строка 29 · function

```
boost::beast::test::immediate_executor::immediate_executor(std::size_t & count)
```

AST · строки 29–29

```
29 Инициализирует — : count_(count)
29 Пустое тело функции.
```

<a id="sym-1621252"></a>

## boost::beast::test::immediate_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/immediate_executor.hpp, строка 31 · function

```
asio::execution_context & boost::beast::test::immediate_executor::query(asio::execution::context_t) const
```

Границы Ctags · строки 31–35

```
33 Вызывает BOOST_ASSERT(false)
34 Возвращает *context_
```

<a id="sym-1621253"></a>

## boost::beast::test::immediate_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/immediate_executor.hpp, строка 38 · function

```
asio::execution::blocking_t boost::beast::test::immediate_executor::query(asio::execution::blocking_t)
```

AST · строки 38–41

```
40 Возвращает asio::execution::blocking_t::never_t{}
```

<a id="sym-1621254"></a>

## boost::beast::test::immediate_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/immediate_executor.hpp, строка 44 · function

```
asio::execution::relationship_t boost::beast::test::immediate_executor::query(asio::execution::relationship_t)
```

AST · строки 44–47

```
46 Возвращает asio::execution::relationship_t::fork_t{}
```

<a id="sym-1621255"></a>

## boost::beast::test::immediate_executor::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/immediate_executor.hpp, строка 51 · function

```
void boost::beast::test::immediate_executor::execute(F f) const
```

AST · строки 51–55

```
53 Операция — count_++
54 Вызывает std::forward<F>(f)()
```

<a id="sym-1621256"></a>

## boost::beast::test::immediate_executor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/immediate_executor.hpp, строка 58 · function

```
bool boost::beast::test::immediate_executor::operator ==(immediate_executor const &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–61

```
60 Возвращает true
```

<a id="sym-1621257"></a>

## boost::beast::test::immediate_executor::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/immediate_executor.hpp, строка 64 · function

```
bool boost::beast::test::immediate_executor::operator !=(immediate_executor const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–67

```
66 Возвращает false
```

<a id="sym-1621258"></a>

## boost::asio::traits::query_static_constexpr_member::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/immediate_executor.hpp, строка 110 · function

```
result_type boost::asio::traits::query_static_constexpr_member::value()
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает result_type()
```

<a id="sym-1621259"></a>

## boost::beast::test::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/error.hpp, строка 34 · prototype

```
BOOST_BEAST_DECL error_code boost::beast::test::make_error_code(error e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621260"></a>

## boost::beast::test::detail::error_codes::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/error.ipp, строка 26 · function

```
BOOST_BEAST_DECL const char * boost::beast::test::detail::error_codes::name() const
```

AST · строки 26–29

```
28 Возвращает "boost.beast.test"
```

<a id="sym-1621261"></a>

## boost::beast::test::detail::error_codes::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/error.ipp, строка 33 · function

```
BOOST_BEAST_DECL char const * boost::beast::test::detail::error_codes::message(int ev,char *,std::size_t) const
```

AST · строки 33–41

```
35 Выбор ветви — switch(static_cast<error>(ev))
37   Ветка default
38   Ветка error::test_failure
38     Возвращает "An automatic unit test failure occurred"
```

<a id="sym-1621262"></a>

## boost::beast::test::detail::error_codes::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/error.ipp, строка 45 · function

```
BOOST_BEAST_DECL std::string boost::beast::test::detail::error_codes::message(int ev) const
```

Возвращает результат message с аргументами ev, nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает message(ev, nullptr, 0)
```

<a id="sym-1621263"></a>

## boost::beast::test::detail::error_codes::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/error.ipp, строка 52 · function

```
BOOST_BEAST_DECL error_condition boost::beast::test::detail::error_codes::default_error_condition(int ev) const
```

AST · строки 52–55

```
54 Возвращает error_condition{ev, *this}
```

<a id="sym-1621264"></a>

## boost::beast::test::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/error.ipp, строка 61 · function

```
error_code boost::beast::test::make_error_code(error e)
```

AST · строки 61–66

```
63 Объявляет — static detail::error_codes const cat{};
64 Возвращает error_code{static_cast< std::underlying_type<error>::type>(e), cat}
```

<a id="sym-1621265"></a>

## boost::beast::test::fail_count::fail_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/fail_count.ipp, строка 21 · function

```
boost::beast::test::fail_count::fail_count(std::size_t n,error_code ev)
```

AST · строки 21–27

```
24 Инициализирует — : n_(n) , ec_(ev)
26 Пустое тело функции.
```

<a id="sym-1621266"></a>

## boost::beast::test::fail_count::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/fail_count.ipp, строка 31 · function

```
void boost::beast::test::fail_count::fail()
```

AST · строки 31–37

```
33 Если (i_ < n_)
34   Операция — ++i_
35 Если (i_ == n_)
36   Вызывает BOOST_THROW_EXCEPTION(system_error{ec_})
```

<a id="sym-1621267"></a>

## boost::beast::test::fail_count::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/fail_count.ipp, строка 41 · function

```
bool boost::beast::test::fail_count::fail(error_code & ec)
```

AST · строки 41–52

```
43 Если (i_ < n_)
44   Операция — ++i_
45 Если (i_ == n_)
47   Записывает в ec значение ec_
48   Возвращает true
50 Записывает в ec значение {}
51 Возвращает false
```

<a id="sym-1621268"></a>

## boost::beast::test::detail::extract_executor_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 34 · function

```
To boost::beast::test::detail::extract_executor_op::operator ()(net::any_io_executor & ex) const
```

AST · строки 34–38

```
36 Вызывает assert(ex.template target<To>())
37 Возвращает *ex.template target<To>()
```

<a id="sym-1621269"></a>

## boost::beast::test::detail::extract_executor_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 44 · function

```
net::any_io_executor boost::beast::test::detail::extract_executor_op::operator ()(net::any_io_executor & ex) const
```

AST · строки 44–47

```
46 Возвращает ex
```

<a id="sym-1621270"></a>

## boost::beast::test::basic_stream::read_op::lambda::lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 67 · prototype

```
boost::beast::test::basic_stream::read_op::lambda::lambda(lambda &&)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621271"></a>

## boost::beast::test::basic_stream::read_op::lambda::lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 68 · prototype

```
boost::beast::test::basic_stream::read_op::lambda::lambda(lambda const &)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621272"></a>

## boost::beast::test::basic_stream::read_op::lambda::lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 71 · function

```
boost::beast::test::basic_stream::read_op::lambda::lambda(Handler_ && h,boost::shared_ptr<detail::stream_state> const & s,Buffers const & b)
```

AST · строки 71–88

```
75 Инициализирует — : h_(std::forward<Handler_>(h)) , wp_(s) , b_(b) #if defined(BOOST_ASIO_NO_TS_EXECUTORS) , wg2_(net::prefer( net::get_associated_executor( h_, s->exec), net::execution::outstanding_work.tracked)) #else // defined(BOOST_ASIO_NO_TS_EXECUTORS) , wg2_(net::get_associated_executor( h_, s->exec))
87 Пустое тело функции.
```

<a id="sym-1621273"></a>

## boost::beast::test::basic_stream::read_op::lambda::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 92 · function

```
allocator_type boost::beast::test::basic_stream::read_op::lambda::get_allocator() const
```

Возвращает результат net::get_associated_allocator с аргументами h_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает net::get_associated_allocator(h_)
```

<a id="sym-1621274"></a>

## boost::beast::test::basic_stream::read_op::lambda::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 101 · function

```
cancellation_slot_type boost::beast::test::basic_stream::read_op::lambda::get_cancellation_slot() const
```

AST · строки 101–105

```
103 Возвращает net::get_associated_cancellation_slot(h_, net::cancellation_slot())
```

<a id="sym-1621275"></a>

## boost::beast::test::basic_stream::read_op::lambda::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 108 · function

```
void boost::beast::test::basic_stream::read_op::lambda::operator ()(error_code ec)
```

AST · строки 108–143

```
110 Объявляет — std::size_t bytes_transferred = 0;
111 Объявляет — auto sp = wp_.lock();
112 Если (! sp)
114   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::operation_aborted)
116 Если (! ec)
118   Объявляет — std::lock_guard<std::mutex> lock(sp->m);
119   Вызывает BOOST_ASSERT(! sp->op)
120   Если (sp->b.size() > 0)
122     Записывает в bytes_transferred значение net::buffer_copy( b_, sp->b.data(), sp->read_max)
125     Вызывает sp->b.consume(bytes_transferred)
126     Обновляет sp->nread_bytes операцией += с bytes_transferred
128   Иначе
128     Если (buffer_bytes(b_) > 0)
130       Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::eof)
134 Ветка препроцессора — #if defined(BOOST_ASIO_NO_TS_EXECUTORS)
135   Вызывает net::dispatch(wg2_, net::append(std::move(h_), ec, bytes_transferred))
137   Записывает в wg2_ значение net::any_io_executor()
138   Ветка препроцессора — #else // defined(BOOST_ASIO_NO_TS_EXECUTORS)
139     Вызывает net::dispatch(wg2_.get_executor(), net::append(std::move(h_), ec, bytes_transferred))
141     Вызывает wg2_.reset()
```

<a id="sym-1621276"></a>

## boost::beast::test::basic_stream::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 155 · function

```
boost::beast::test::basic_stream::read_op::read_op(Handler_ && h,boost::shared_ptr<detail::stream_state> const & s,Buffers const & b)
```

Границы Ctags · строки 155–167

```
166 Пустое тело функции.
```

<a id="sym-1621277"></a>

## boost::beast::test::basic_stream::read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 170 · function

```
void boost::beast::test::basic_stream::read_op::operator ()(error_code ec)
```

AST · строки 170–179

```
172 Ветка препроцессора — #if defined(BOOST_ASIO_USE_TS_EXECUTOR_AS_DEFAULT)
173   Вызывает net::post(wg1_.get_executor(), net::append(std::move(fn_), ec))
174   Вызывает wg1_.reset()
175   Ветка препроцессора — #else
176     Вызывает net::post(wg1_, net::append(std::move(fn_), ec))
177     Записывает в wg1_ значение net::any_io_executor()
```

<a id="sym-1621278"></a>

## boost::beast::test::basic_stream::run_read_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 190 · function

```
executor_type boost::beast::test::basic_stream::run_read_op::get_executor() const
```

AST · строки 190–193

```
192 Возвращает detail::extract_executor_op<Executor>()(in->exec)
```

<a id="sym-1621279"></a>

## boost::beast::test::basic_stream::run_read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 199 · function

```
void boost::beast::test::basic_stream::run_read_op::operator ()(ReadHandler && h,MutableBufferSequence const & buffers)
```

AST · строки 199–222

```
207 Операция — static_assert( beast::detail::is_invocable<ReadHandler, void(error_code, std::size_t)>::value, "ReadHandler type requirements not met");
212 Вызывает initiate_read( in, std::unique_ptr<detail::stream_read_op_base>{ new read_op< typename std::decay<ReadHandler>::type, MutableBufferSequence>( std::move(h), in, buffers)}, buffer_bytes(buffers))
```

<a id="sym-1621280"></a>

## boost::beast::test::basic_stream::run_write_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 233 · function

```
executor_type boost::beast::test::basic_stream::run_write_op::get_executor() const
```

AST · строки 233–236

```
235 Возвращает detail::extract_executor_op<Executor>()(in_->exec)
```

<a id="sym-1621281"></a>

## boost::beast::test::basic_stream::run_write_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 242 · function

```
void boost::beast::test::basic_stream::run_write_op::operator ()(WriteHandler && h,boost::weak_ptr<detail::stream_state> out_,ConstBufferSequence const & buffers)
```

AST · строки 242–289

```
251 Операция — static_assert( beast::detail::is_invocable<WriteHandler, void(error_code, std::size_t)>::value, "WriteHandler type requirements not met");
256 Операция — ++in_->nwrite
257 Объявляет — auto const upcall = [&](error_code ec, std::size_t n) { net::post(in_->exec, net::append(std::move(h), ec, n)); };
263 Объявляет — error_code ec;
264 Объявляет — std::size_t n = 0;
265 Если (in_->fc && in_->fc->fail(ec))
266   Возвращает upcall(ec, n)
269 Если (buffer_bytes(buffers) == 0)
270   Возвращает upcall(ec, n)
273 Объявляет — auto out = out_.lock();
274 Если (! out)
275   Возвращает upcall(net::error::connection_reset, n)
278 Записывает в n значение std::min<std::size_t>( buffer_bytes(buffers), in_->write_max)
281 Объявляет — std::lock_guard<std::mutex> lock(out->m);
282 Записывает в n значение net::buffer_copy(out->b.prepare(n), buffers)
283 Вызывает out->b.commit(n)
284 Обновляет out->nwrite_bytes операцией += с n
285 Вызывает out->notify_read()
287 Вызывает BOOST_ASSERT(! ec)
288 Вызывает upcall(ec, n)
```

<a id="sym-1621282"></a>

## boost::beast::test::basic_stream::run_write_op::operator ()::__anon8e50f9f60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 258 · function

```
boost::beast::test::basic_stream::run_write_op::operator ()::__anon8e50f9f60102(error_code ec, std::size_t n)
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [&]
259 Вызывает net::post(in_->exec, net::append(std::move(h), ec, n))
```

<a id="sym-1621283"></a>

## boost::beast::test::basic_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 298 · function

```
std::size_t boost::beast::test::basic_stream::read_some(MutableBufferSequence const & buffers)
```

AST · строки 298–308

```
300 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
303 Объявляет — error_code ec;
304 Объявляет — auto const n = read_some(buffers, ec);
305 Если (ec)
306   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
307 Возвращает n
```

<a id="sym-1621284"></a>

## boost::beast::test::basic_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 314 · function

```
std::size_t boost::beast::test::basic_stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

AST · строки 314–358

```
317 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
321 Операция — ++in_->nread
324 Если (in_->fc && in_->fc->fail(ec))
325   Возвращает 0
328 Если (buffer_bytes(buffers) == 0)
330   Записывает в ec значение {}
331   Возвращает 0
334 Объявляет — std::unique_lock<std::mutex> lock{in_->m};
335 Вызывает BOOST_ASSERT(! in_->op)
336 Вызывает in_->cv.wait(lock, [&]() { return in_->b.size() > 0 || in_->code != detail::stream_status::ok; })
345 Если (in_->b.size() > 0)
347   Объявляет — auto const n = net::buffer_copy( buffers, in_->b.data(), in_->read_max);
349   Вызывает in_->b.consume(n)
350   Обновляет in_->nread_bytes операцией += с n
351   Возвращает n
355 Вызывает BOOST_ASSERT(in_->code != detail::stream_status::ok)
356 Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::eof)
357 Возвращает 0
```

<a id="sym-1621285"></a>

## boost::beast::test::basic_stream::read_some::__anon8e50f9f60202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 338 · function

```
boost::beast::test::basic_stream::read_some::__anon8e50f9f60202()
```

Лямбда AST · строки 338–342

```
337 Захват лямбды — [&]
339 Возвращает in_->b.size() > 0 || in_->code != detail::stream_status::ok
```

<a id="sym-1621286"></a>

## boost::beast::test::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 363 · function

```
boost::beast::test::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(ReadHandler,void (error_code,std::size_t))
```

Границы Ctags · строки 363–379

```
369 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
373 Возвращает net::async_initiate< ReadHandler, void(error_code, std::size_t)>( run_read_op{in_}, handler, buffers)
```

<a id="sym-1621287"></a>

## boost::beast::test::basic_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 385 · function

```
std::size_t boost::beast::test::basic_stream::write_some(ConstBufferSequence const & buffers)
```

AST · строки 385–396

```
387 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
390 Объявляет — error_code ec;
391 Объявляет — auto const bytes_transferred = write_some(buffers, ec);
393 Если (ec)
394   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
395 Возвращает bytes_transferred
```

<a id="sym-1621288"></a>

## boost::beast::test::basic_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 402 · function

```
std::size_t boost::beast::test::basic_stream::write_some(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 402–441

```
405 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
409 Операция — ++in_->nwrite
412 Если (in_->fc && in_->fc->fail(ec))
413   Возвращает 0
416 Если (buffer_bytes(buffers) == 0)
418   Записывает в ec значение {}
419   Возвращает 0
423 Объявляет — auto out = out_.lock();
424 Если (! out)
426   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::connection_reset)
427   Возвращает 0
431 Объявляет — auto n = std::min<std::size_t>( buffer_bytes(buffers), in_->write_max);
434 Объявляет — std::lock_guard<std::mutex> lock(out->m);
435 Записывает в n значение net::buffer_copy(out->b.prepare(n), buffers)
436 Вызывает out->b.commit(n)
437 Обновляет out->nwrite_bytes операцией += с n
438 Вызывает out->notify_read()
440 Возвращает n
```

<a id="sym-1621289"></a>

## boost::beast::test::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 446 · function

```
boost::beast::test::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(WriteHandler,void (error_code,std::size_t))
```

Границы Ctags · строки 446–463

```
452 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
456 Возвращает net::async_initiate< WriteHandler, void(error_code, std::size_t)>( run_write_op{in_}, handler, out_, buffers)
```

<a id="sym-1621290"></a>

## boost::beast::test::async_teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 469 · function

```
void boost::beast::test::async_teardown(role_type,basic_stream<Executor> & s,TeardownHandler && handler)
```

AST · строки 469–490

```
474 Объявляет — error_code ec;
475 Если ( s.in_->fc && s.in_->fc->fail(ec))
477   Возвращает net::post( s.get_executor(), net::append(std::move(handler), ec))
480 Вызывает s.close()
481 Если ( s.in_->fc && s.in_->fc->fail(ec))
484   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::eof)
486 Иначе
487   Записывает в ec значение {}
489 Вызывает net::post(s.get_executor(), net::append(std::move(handler), ec))
```

<a id="sym-1621291"></a>

## boost::beast::test::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 496 · function

```
basic_stream<Executor> boost::beast::test::connect(stream & to,Arg1 && arg1,ArgN &&...argn)
```

AST · строки 496–503

```
498 Объявляет — stream from{ std::forward<Arg1>(arg1), std::forward<ArgN>(argn)...};
501 Вызывает from.connect(to)
502 Возвращает from
```

<a id="sym-1621292"></a>

## boost::beast::test::basic_stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.hpp, строка 506 · function

```
auto boost::beast::test::basic_stream::get_executor()
```

AST · строки 506–509

```
508 Возвращает detail::extract_executor_op<Executor>()(in_->exec)
```

<a id="sym-1621293"></a>

## boost::beast::test::basic_stream::initiate_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 26 · function

```
void boost::beast::test::basic_stream::initiate_read(boost::shared_ptr<detail::stream_state> const & in_,std::unique_ptr<detail::stream_read_op_base> && op,std::size_t buf_size)
```

AST · строки 26–65

```
31 Объявляет — std::unique_lock<std::mutex> lock(in_->m);
33 Операция — ++in_->nread
34 Если (in_->op != nullptr)
35   Вызывает BOOST_THROW_EXCEPTION( std::logic_error{"in_->op != nullptr"})
39 Объявляет — error_code ec;
40 Если (in_->fc && in_->fc->fail(ec))
42   Вызывает lock.unlock()
43   Вызывает (*op)(ec)
44   Завершает вызов без значения
48 Если (buf_size == 0 || buffer_bytes(in_->b.data()) > 0)
50   Вызывает lock.unlock()
51   Вызывает (*op)(ec)
52   Завершает вызов без значения
56 Если (in_->code != detail::stream_status::ok)
58   Вызывает lock.unlock()
59   Вызывает (*op)(net::error::eof)
60   Завершает вызов без значения
64 Записывает в in_->op значение std::move(op)
```

<a id="sym-1621294"></a>

## boost::beast::test::basic_stream::~basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 71 · function

```
boost::beast::test::basic_stream::~basic_stream()
```

AST · строки 71–75

```
73 Вызывает close()
74 Вызывает in_->remove()
```

<a id="sym-1621295"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 79 · function

```
boost::beast::test::basic_stream::basic_stream(basic_stream && other)
```

AST · строки 79–86

```
81 Объявляет — auto in = detail::stream_service::make_impl( other.in_->exec, other.in_->fc);
83 Записывает в in_ значение std::move(other.in_)
84 Записывает в out_ значение std::move(other.out_)
85 Записывает в other.in_ значение in
```

<a id="sym-1621296"></a>

## boost::beast::test::basic_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 92 · function

```
basic_stream<Executor> & boost::beast::test::basic_stream::operator =(basic_stream && other)
```

AST · строки 92–102

```
94 Вызывает close()
95 Объявляет — auto in = detail::stream_service::make_impl( other.in_->exec, other.in_->fc);
97 Вызывает in_->remove()
98 Записывает в in_ значение std::move(other.in_)
99 Записывает в out_ значение std::move(other.out_)
100 Записывает в other.in_ значение in
101 Возвращает *this
```

<a id="sym-1621297"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 108 · function

```
boost::beast::test::basic_stream::basic_stream(executor_type exec)
```

AST · строки 108–111

```
109 Инициализирует — : in_(detail::stream_service::make_impl(std::move(exec), nullptr))
110 Пустое тело функции.
```

<a id="sym-1621298"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 115 · function

```
boost::beast::test::basic_stream::basic_stream(net::io_context & ioc,fail_count & fc)
```

AST · строки 115–120

```
118 Инициализирует — : in_(detail::stream_service::make_impl(ioc.get_executor(), &fc))
119 Пустое тело функции.
```

<a id="sym-1621299"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 124 · function

```
boost::beast::test::basic_stream::basic_stream(net::io_context & ioc,string_view s)
```

AST · строки 124–132

```
127 Инициализирует — : in_(detail::stream_service::make_impl(ioc.get_executor(), nullptr))
129 Вызывает in_->b.commit(net::buffer_copy( in_->b.prepare(s.size()), net::buffer(s.data(), s.size())))
```

<a id="sym-1621300"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 136 · function

```
boost::beast::test::basic_stream::basic_stream(net::io_context & ioc,fail_count & fc,string_view s)
```

AST · строки 136–145

```
140 Инициализирует — : in_(detail::stream_service::make_impl(ioc.get_executor(), &fc))
142 Вызывает in_->b.commit(net::buffer_copy( in_->b.prepare(s.size()), net::buffer(s.data(), s.size())))
```

<a id="sym-1621301"></a>

## boost::beast::test::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 150 · function

```
void boost::beast::test::basic_stream::connect(basic_stream & remote)
```

AST · строки 150–161

```
152 Вызывает BOOST_ASSERT(! out_.lock())
153 Вызывает BOOST_ASSERT(! remote.out_.lock())
154 Вызывает std::lock(in_->m, remote.in_->m)
155 Объявляет — std::lock_guard<std::mutex> guard1{in_->m, std::adopt_lock};
156 Объявляет — std::lock_guard<std::mutex> guard2{remote.in_->m, std::adopt_lock};
157 Записывает в out_ значение remote.in_
158 Записывает в remote.out_ значение in_
159 Записывает в in_->code значение detail::stream_status::ok
160 Записывает в remote.in_->code значение detail::stream_status::ok
```

<a id="sym-1621302"></a>

## boost::beast::test::basic_stream::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 166 · function

```
string_view boost::beast::test::basic_stream::str() const
```

AST · строки 166–173

```
168 Объявляет — auto const bs = in_->b.data();
169 Если (buffer_bytes(bs) == 0)
170   Возвращает {}
171 Объявляет — net::const_buffer const b = *net::buffer_sequence_begin(bs);
172 Возвращает {static_cast<char const*>(b.data()), b.size()}
```

<a id="sym-1621303"></a>

## boost::beast::test::basic_stream::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 178 · function

```
void boost::beast::test::basic_stream::append(string_view s)
```

AST · строки 178–184

```
180 Объявляет — std::lock_guard<std::mutex> lock{in_->m};
181 Вызывает in_->b.commit(net::buffer_copy( in_->b.prepare(s.size()), net::buffer(s.data(), s.size())))
```

<a id="sym-1621304"></a>

## boost::beast::test::basic_stream::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 189 · function

```
void boost::beast::test::basic_stream::clear()
```

AST · строки 189–193

```
191 Объявляет — std::lock_guard<std::mutex> lock{in_->m};
192 Вызывает in_->b.consume(in_->b.size())
```

<a id="sym-1621305"></a>

## boost::beast::test::basic_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 198 · function

```
void boost::beast::test::basic_stream::close()
```

AST · строки 198–218

```
200 Вызывает in_->cancel_read()
204 Объявляет — auto out = out_.lock();
205 Вызывает out_.reset()
208 Если (out)
210   Объявляет — std::lock_guard<std::mutex> lock(out->m);
211   Если (out->code == detail::stream_status::ok)
213     Записывает в out->code значение detail::stream_status::eof
214     Вызывает out->notify_read()
```

<a id="sym-1621306"></a>

## boost::beast::test::basic_stream::close_remote

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 223 · function

```
void boost::beast::test::basic_stream::close_remote()
```

AST · строки 223–231

```
225 Объявляет — std::lock_guard<std::mutex> lock{in_->m};
226 Если (in_->code == detail::stream_status::ok)
228   Записывает в in_->code значение detail::stream_status::eof
229   Вызывает in_->notify_read()
```

<a id="sym-1621307"></a>

## boost::beast::test::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 235 · function

```
void boost::beast::test::teardown(role_type,basic_stream<Executor> & s,boost::system::error_code & ec)
```

AST · строки 235–253

```
240 Если ( s.in_->fc && s.in_->fc->fail(ec))
242   Завершает вызов без значения
244 Вызывает s.close()
246 Если ( s.in_->fc && s.in_->fc->fail(ec))
249   Вызывает BOOST_BEAST_ASSIGN_EC(ec, net::error::eof)
251 Иначе
252   Записывает в ec значение {}
```

<a id="sym-1621308"></a>

## boost::beast::test::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 259 · function

```
basic_stream<Executor> boost::beast::test::connect(basic_stream<Executor> & to)
```

AST · строки 259–264

```
261 Объявляет — basic_stream<Executor> from(to.get_executor());
262 Вызывает from.connect(to)
263 Возвращает from
```

<a id="sym-1621309"></a>

## boost::beast::test::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/impl/stream.ipp, строка 268 · function

```
void boost::beast::test::connect(basic_stream<Executor> & s1,basic_stream<Executor> & s2)
```

Передаёт управление s1.connect с аргументами s2. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает s1.connect(s2)
```

<a id="sym-1621310"></a>

## boost::beast::test::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 114 · prototype

```
void boost::beast::test::teardown(role_type,basic_stream<Executor> & s,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621307)

<a id="sym-1621311"></a>

## boost::beast::test::async_teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 121 · prototype

```
void boost::beast::test::async_teardown(role_type role,basic_stream<Executor> & s,TeardownHandler && handler)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621290)

<a id="sym-1621312"></a>

## boost::beast::test::basic_stream::initiate_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 157 · prototype

```
void boost::beast::test::basic_stream::initiate_read(boost::shared_ptr<detail::stream_state> const & in,std::unique_ptr<detail::stream_read_op_base> && op,std::size_t buf_size)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621293)

<a id="sym-1621313"></a>

## boost::beast::test::basic_stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 171 · function

```
lowest_layer_type & boost::beast::test::basic_stream::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 171–174

```
173 Возвращает *this
```

<a id="sym-1621314"></a>

## boost::beast::test::basic_stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 177 · function

```
lowest_layer_type const & boost::beast::test::basic_stream::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 177–180

```
179 Возвращает *this
```

<a id="sym-1621315"></a>

## boost::beast::test::basic_stream::~basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 196 · prototype

```
boost::beast::test::basic_stream::~basic_stream()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621294)

Комментарий исходника

```
Destructor

If an asynchronous read operation is pending, it will
simply be discarded with no notification to the completion
handler.

If a connection is established while the stream is destroyed,
the peer will see the error `net::error::connection_reset`
when performing any reads or writes.
```

<a id="sym-1621316"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 203 · prototype

```
boost::beast::test::basic_stream::basic_stream(basic_stream && other)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621295)

Комментарий исходника

```
Move Constructor

Moving the stream while asynchronous operations are pending
results in undefined behavior.
```

<a id="sym-1621317"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 211 · function

```
boost::beast::test::basic_stream::basic_stream(basic_stream<Executor2> && other)
```

AST · строки 211–217

```
212 Инициализирует — : in_(std::move(other.in_)) , out_(std::move(other.out_))
215 Вызывает BOOST_ASSERT(in_->exec.template target<Executor2>() != nullptr)
216 Записывает в in_->exec значение executor_type(*in_->exec.template target<Executor2>())
```

<a id="sym-1621318"></a>

## boost::beast::test::basic_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 225 · prototype

```
basic_stream & boost::beast::test::basic_stream::operator =(basic_stream && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621319"></a>

## boost::beast::test::basic_stream::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 229 · prototype

```
basic_stream & boost::beast::test::basic_stream::operator ==(basic_stream<Executor2> && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621320"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 242 · function

```
boost::beast::test::basic_stream::basic_stream(ExecutionContext & context)
```

AST · строки 242–245

```
243 Инициализирует — : basic_stream(context.get_executor())
244 Пустое тело функции.
```

<a id="sym-1621321"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 255 · prototype

```
boost::beast::test::basic_stream::basic_stream(executor_type exec)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621297)

<a id="sym-1621322"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 269 · prototype

```
boost::beast::test::basic_stream::basic_stream(net::io_context & ioc,fail_count & fc)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621298)

Комментарий исходника

```
Construct a stream

The stream will be created in a disconnected state.

@param ioc The `io_context` object that the stream will use to
dispatch handlers for any asynchronous operations.

@param fc The @ref fail_count to associate with the stream.
Each I/O operation performed on the stream will increment the
fail count.  When the fail count reaches its internal limit,
a simulated failure error will be raised.
```

<a id="sym-1621323"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 283 · prototype

```
boost::beast::test::basic_stream::basic_stream(net::io_context & ioc,string_view s)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621299)

Комментарий исходника

```
Construct a stream

The stream will be created in a disconnected state.

@param ioc The `io_context` object that the stream will use to
dispatch handlers for any asynchronous operations.

@param s A string which will be appended to the input area, not
including the null terminator.
```

<a id="sym-1621324"></a>

## boost::beast::test::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 302 · prototype

```
boost::beast::test::basic_stream::basic_stream(net::io_context & ioc,fail_count & fc,string_view s)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621300)

Комментарий исходника

```
Construct a stream

The stream will be created in a disconnected state.

@param ioc The `io_context` object that the stream will use to
dispatch handlers for any asynchronous operations.

@param fc The @ref fail_count to associate with the stream.
Each I/O operation performed on the stream will increment the
fail count.  When the fail count reaches its internal limit,
a simulated failure error will be raised.

@param s A string which will be appended to the input area, not
including the null terminator.
```

<a id="sym-1621325"></a>

## boost::beast::test::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 309 · prototype

```
void boost::beast::test::basic_stream::connect(basic_stream & remote)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621301)

<a id="sym-1621326"></a>

## boost::beast::test::basic_stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 313 · prototype

```
executor_type boost::beast::test::basic_stream::get_executor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621327"></a>

## boost::beast::test::basic_stream::read_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 317 · function

```
void boost::beast::test::basic_stream::read_size(std::size_t n)
```

Выполняет присваивание in_->read_max из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 317–320

```
319 Записывает в in_->read_max значение n
```

<a id="sym-1621328"></a>

## boost::beast::test::basic_stream::write_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 324 · function

```
void boost::beast::test::basic_stream::write_size(std::size_t n)
```

Выполняет присваивание in_->write_max из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–327

```
326 Записывает в in_->write_max значение n
```

<a id="sym-1621329"></a>

## boost::beast::test::basic_stream::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 331 · function

```
buffer_type & boost::beast::test::basic_stream::buffer()
```

AST · строки 331–334

```
333 Возвращает in_->b
```

<a id="sym-1621330"></a>

## boost::beast::test::basic_stream::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 338 · prototype

```
string_view boost::beast::test::basic_stream::str() const
```

[Разбор связанной реализации](symbols-1622.md#sym-1621302)

<a id="sym-1621331"></a>

## boost::beast::test::basic_stream::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 342 · prototype

```
void boost::beast::test::basic_stream::append(string_view s)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621303)

<a id="sym-1621332"></a>

## boost::beast::test::basic_stream::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 346 · prototype

```
void boost::beast::test::basic_stream::clear()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621304)

<a id="sym-1621333"></a>

## boost::beast::test::basic_stream::nread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 350 · function

```
std::size_t boost::beast::test::basic_stream::nread() const
```

AST · строки 350–353

```
352 Возвращает in_->nread
```

<a id="sym-1621334"></a>

## boost::beast::test::basic_stream::nread_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 357 · function

```
std::size_t boost::beast::test::basic_stream::nread_bytes() const
```

AST · строки 357–360

```
359 Возвращает in_->nread_bytes
```

<a id="sym-1621335"></a>

## boost::beast::test::basic_stream::nwrite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 364 · function

```
std::size_t boost::beast::test::basic_stream::nwrite() const
```

AST · строки 364–367

```
366 Возвращает in_->nwrite
```

<a id="sym-1621336"></a>

## boost::beast::test::basic_stream::nwrite_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 371 · function

```
std::size_t boost::beast::test::basic_stream::nwrite_bytes() const
```

AST · строки 371–374

```
373 Возвращает in_->nwrite_bytes
```

<a id="sym-1621337"></a>

## boost::beast::test::basic_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 382 · prototype

```
void boost::beast::test::basic_stream::close()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621305)

<a id="sym-1621338"></a>

## boost::beast::test::basic_stream::close_remote

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 390 · prototype

```
void boost::beast::test::basic_stream::close_remote()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621306)

<a id="sym-1621339"></a>

## boost::beast::test::basic_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 411 · prototype

```
std::size_t boost::beast::test::basic_stream::read_some(MutableBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621283)

<a id="sym-1621340"></a>

## boost::beast::test::basic_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 432 · prototype

```
std::size_t boost::beast::test::basic_stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621284)

<a id="sym-1621341"></a>

## boost::beast::test::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 471 · prototype

```
boost::beast::test::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(ReadHandler,void (error_code,std::size_t))
```

[Одноимённые определения макроса](macros.md#macro-50)

<a id="sym-1621342"></a>

## boost::beast::test::basic_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 494 · prototype

```
std::size_t boost::beast::test::basic_stream::write_some(ConstBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621287)

<a id="sym-1621343"></a>

## boost::beast::test::basic_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 514 · prototype

```
std::size_t boost::beast::test::basic_stream::write_some(ConstBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621288)

<a id="sym-1621344"></a>

## boost::beast::test::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 552 · prototype

```
boost::beast::test::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(WriteHandler,void (error_code,std::size_t))
```

[Одноимённые определения макроса](macros.md#macro-50)

<a id="sym-1621345"></a>

## boost::beast::test::beast_close_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 579 · function

```
void boost::beast::test::beast_close_socket(basic_stream<Executor> & s)
```

Передаёт управление s.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 579–582

```
581 Вызывает s.close()
```

<a id="sym-1621346"></a>

## boost::beast::test::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 597 · prototype

```
basic_stream boost::beast::test::connect(basic_stream & to,Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621347"></a>

## boost::beast::test::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 602 · prototype

```
basic_stream<Executor> boost::beast::test::connect(basic_stream<Executor> & to)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621308)

<a id="sym-1621348"></a>

## boost::beast::test::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 606 · prototype

```
void boost::beast::test::connect(basic_stream<Executor> & s1,basic_stream<Executor> & s2)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621309)

<a id="sym-1621349"></a>

## boost::beast::test::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/stream.hpp, строка 610 · prototype

```
basic_stream<Executor> boost::beast::test::connect(basic_stream<Executor> & to,Arg1 && arg1,ArgN &&...argn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621350"></a>

## boost::beast::test::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/test/tcp.hpp, строка 28 · function

```
bool boost::beast::test::connect(net::basic_stream_socket<net::ip::tcp,Executor> & s1,net::basic_stream_socket<net::ip::tcp,Executor> & s2)
```

AST · строки 28–71

```
33 Объявляет — auto ioc1 = beast::detail::get_io_context(s1);
34 Объявляет — auto ioc2 = beast::detail::get_io_context(s2);
35 Если (! BEAST_EXPECT(ioc1 != nullptr))
36   Возвращает false
37 Если (! BEAST_EXPECT(ioc2 != nullptr))
38   Возвращает false
39 Если (! BEAST_EXPECT(ioc1 == ioc2))
40   Возвращает false
41 Объявляет — auto& ioc = *ioc1;
42 Защищённый блок — try
44   Объявляет — net::basic_socket_acceptor< net::ip::tcp, Executor> a(s1.get_executor());
46   Объявляет — auto ep = net::ip::tcp::endpoint( net::ip::make_address_v4("127.0.0.1"), 0);
48   Вызывает a.open(ep.protocol())
49   Вызывает a.set_option( net::socket_base::reuse_address(true))
51   Вызывает a.bind(ep)
52   Вызывает a.listen(0)
53   Записывает в ep значение a.local_endpoint()
54   Вызывает a.async_accept(s2, test::success_handler())
55   Вызывает s1.async_connect(ep, test::success_handler())
56   Вызывает run(ioc)
57   Если (! BEAST_EXPECT( s1.remote_endpoint() == s2.local_endpoint()))
59     Возвращает false
60   Если (! BEAST_EXPECT( s2.remote_endpoint() == s1.local_endpoint()))
62     Возвращает false
64   Обработчик исключения — catch(std::exception const& e)
66     Вызывает beast::unit_test::suite::this_suite()->fail( e.what(), __FILE__, __LINE__)
68     Возвращает false
70 Возвращает true
```

<a id="sym-1621351"></a>

## boost::beast::unit_test::amount::amount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/amount.hpp, строка 29 · prototype

```
boost::beast::unit_test::amount::amount(amount const &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621352"></a>

## boost::beast::unit_test::amount::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/amount.hpp, строка 30 · prototype

```
amount & boost::beast::unit_test::amount::operator =(amount const &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1621353"></a>

## boost::beast::unit_test::amount::amount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/amount.hpp, строка 33 · prototype

```
boost::beast::unit_test::amount::amount(std::size_t n,std::string const & what)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621354)

<a id="sym-1621354"></a>

## boost::beast::unit_test::amount::amount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/amount.hpp, строка 41 · function

```
boost::beast::unit_test::amount::amount(std::size_t n,std::string const & what)
```

AST · строки 41–45

```
42 Инициализирует — : n_(n) , what_(what)
44 Пустое тело функции.
```

<a id="sym-1621355"></a>

## boost::beast::unit_test::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/amount.hpp, строка 49 · function

```
std::ostream & boost::beast::unit_test::operator <<(std::ostream & s,amount const & t)
```

AST · строки 49–53

```
51 Операция — s << t.n_ << " " << t.what_ <<((t.n_ != 1) ? "s" : "")
52 Возвращает s
```

<a id="sym-1621356"></a>

## boost::beast::unit_test::detail::const_container::cont

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/detail/const_container.hpp, строка 31 · function

```
cont_type & boost::beast::unit_test::detail::const_container::cont()
```

Границы Ctags · строки 31–34

```
33 Возвращает m_cont
```

<a id="sym-1621357"></a>

## boost::beast::unit_test::detail::const_container::cont

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/detail/const_container.hpp, строка 36 · function

```
cont_type const & boost::beast::unit_test::detail::const_container::cont() const
```

Границы Ctags · строки 36–39

```
38 Возвращает m_cont
```

<a id="sym-1621358"></a>

## boost::beast::unit_test::detail::const_container::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/detail/const_container.hpp, строка 50 · function

```
bool boost::beast::unit_test::detail::const_container::empty() const
```

Возвращает результат m_cont.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает m_cont.empty()
```

<a id="sym-1621359"></a>

## boost::beast::unit_test::detail::const_container::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/detail/const_container.hpp, строка 57 · function

```
size_type boost::beast::unit_test::detail::const_container::size() const
```

Возвращает результат m_cont.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает m_cont.size()
```

<a id="sym-1621360"></a>

## boost::beast::unit_test::detail::const_container::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/detail/const_container.hpp, строка 65 · function

```
const_iterator boost::beast::unit_test::detail::const_container::begin() const
```

Возвращает результат m_cont.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает m_cont.cbegin()
```

<a id="sym-1621361"></a>

## boost::beast::unit_test::detail::const_container::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/detail/const_container.hpp, строка 71 · function

```
const_iterator boost::beast::unit_test::detail::const_container::cbegin() const
```

Возвращает результат m_cont.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает m_cont.cbegin()
```

<a id="sym-1621362"></a>

## boost::beast::unit_test::detail::const_container::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/detail/const_container.hpp, строка 77 · function

```
const_iterator boost::beast::unit_test::detail::const_container::end() const
```

Возвращает результат m_cont.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает m_cont.cend()
```

<a id="sym-1621363"></a>

## boost::beast::unit_test::detail::const_container::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/detail/const_container.hpp, строка 83 · function

```
const_iterator boost::beast::unit_test::detail::const_container::cend() const
```

Возвращает результат m_cont.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает m_cont.cend()
```

<a id="sym-1621364"></a>

## boost::beast::unit_test::detail::dstream_buf::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/dstream.hpp, строка 44 · prototype

```
void boost::beast::unit_test::detail::dstream_buf::write(T const *)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621365"></a>

## boost::beast::unit_test::detail::dstream_buf::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/dstream.hpp, строка 46 · function

```
void boost::beast::unit_test::detail::dstream_buf::write(char const * s)
```

AST · строки 46–51

```
48 Если (dbg_)
49   Вызывает boost::winapi::OutputDebugStringA(s)
50 Операция — os_ << s
```

<a id="sym-1621366"></a>

## boost::beast::unit_test::detail::dstream_buf::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/dstream.hpp, строка 53 · function

```
void boost::beast::unit_test::detail::dstream_buf::write(wchar_t const * s)
```

AST · строки 53–58

```
55 Если (dbg_)
56   Вызывает boost::winapi::OutputDebugStringW(s)
57 Операция — os_ << s
```

<a id="sym-1621367"></a>

## boost::beast::unit_test::detail::dstream_buf::dstream_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/dstream.hpp, строка 62 · function

```
boost::beast::unit_test::detail::dstream_buf::dstream_buf(ostream & os)
```

AST · строки 62–66

```
63 Инициализирует — : os_(os) , dbg_(boost::winapi::IsDebuggerPresent() != 0)
65 Пустое тело функции.
```

<a id="sym-1621368"></a>

## boost::beast::unit_test::detail::dstream_buf::~dstream_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/dstream.hpp, строка 68 · function

```
boost::beast::unit_test::detail::dstream_buf::~dstream_buf()
```

Передаёт управление sync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает sync()
```

<a id="sym-1621369"></a>

## boost::beast::unit_test::detail::dstream_buf::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/dstream.hpp, строка 74 · function

```
int boost::beast::unit_test::detail::dstream_buf::sync()
```

AST · строки 74–79

```
76 Вызывает write(this->str().c_str())
77 Вызывает this->str("")
78 Возвращает 0
```

<a id="sym-1621370"></a>

## boost::beast::unit_test::basic_dstream::basic_dstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/dstream.hpp, строка 108 · function

```
boost::beast::unit_test::basic_dstream::basic_dstream(std::ostream & os)
```

AST · строки 108–114

```
109 Инициализирует — : std::basic_ostream<CharT, Traits>(&buf_) , buf_(os)
112 Если (os.flags() & std::ios::unitbuf)
113   Вызывает std::unitbuf(*this)
```

<a id="sym-1621371"></a>

## boost::beast::unit_test::detail::global_suites

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/global_suites.hpp, строка 24 · function

```
suite_list & boost::beast::unit_test::detail::global_suites()
```

AST · строки 24–28

```
26 Объявляет — static suite_list s;
27 Возвращает s
```

<a id="sym-1621372"></a>

## boost::beast::unit_test::detail::insert_suite::insert_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/global_suites.hpp, строка 33 · function

```
boost::beast::unit_test::detail::insert_suite::insert_suite(char const * name,char const * module,char const * library,bool manual)
```

AST · строки 33–38

```
36 Вызывает global_suites().insert<Suite>( name, module, library, manual)
```

<a id="sym-1621373"></a>

## boost::beast::unit_test::global_suites

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/global_suites.hpp, строка 46 · function

```
suite_list const & boost::beast::unit_test::global_suites()
```

Возвращает результат detail::global_suites без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает detail::global_suites()
```

<a id="sym-1621374"></a>

## main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/main.ipp, строка 33 · function

```
int main(int ac,char const * av[])
```

AST · строки 33–87

```
35 Объявляет — using namespace std;
36 Объявляет — using namespace boost::beast::unit_test;
38 Объявляет — dstream log(std::cerr);
39 Вызывает std::unitbuf(log)
41 Ветка препроцессора — #ifdef BOOST_MSVC
43   Объявляет — int flags = _CrtSetDbgFlag(_CRTDBG_REPORT_FLAG);
44   Обновляет flags операцией |= с _CRTDBG_LEAK_CHECK_DF
45   Вызывает _CrtSetDbgFlag(flags)
49 Если (ac == 2)
51   Объявляет — std::string const s{av[1]};
52   Если (s == "-h" || s == "--help")
54     Операция — log << "Usage:\n" "  " << av[0] << ": { <suite-name>... }" << std::endl
58     Возвращает EXIT_SUCCESS
62 Объявляет — reporter r(log);
63 Объявляет — bool failed;
64 Если (ac > 1)
66   Объявляет — std::vector<selector> v;
67   Вызывает v.reserve(ac - 1)
68   Цикл — for(int i = 1; i < ac; ++i)
69     Вызывает v.emplace_back(selector::automatch, av[i])
70   Объявляет — auto pred = [&v](suite_info const& si) mutable { for(auto& p : v) if(p(si)) return true; return false; };
78   Записывает в failed значение r.run_each_if(global_suites(), pred)
80 Иначе
82   Записывает в failed значение r.run_each(global_suites())
84 Если (failed)
85   Возвращает EXIT_FAILURE
86 Возвращает EXIT_SUCCESS
```

<a id="sym-1621375"></a>

## main::__anond4d5aaee0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/main.ipp, строка 72 · function

```
main::__anond4d5aaee0102(suite_info const& si)
```

Лямбда AST · строки 72–77

```
71 Захват лямбды — [&v]
73 Перебор — for(auto& p : v)
74   Если (p(si))
75     Возвращает true
76 Возвращает false
```

<a id="sym-1621376"></a>

## boost::beast::unit_test::selector::selector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/match.hpp, строка 53 · prototype

```
boost::beast::unit_test::selector::selector(mode_t mode,std::string const & pattern="")
```

[Разбор связанной реализации](symbols-1622.md#sym-1621378)

<a id="sym-1621377"></a>

## boost::beast::unit_test::selector::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/match.hpp, строка 57 · prototype

```
bool boost::beast::unit_test::selector::operator ()(suite_info const & s)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621379)

<a id="sym-1621378"></a>

## boost::beast::unit_test::selector::selector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/match.hpp, строка 63 · function

```
boost::beast::unit_test::selector::selector(mode_t mode,std::string const & pattern)
```

AST · строки 63–69

```
64 Инициализирует — : mode_(mode) , pat_(pattern)
67 Если (mode_ == automatch && pattern.empty())
68   Записывает в mode_ значение all
```

<a id="sym-1621379"></a>

## boost::beast::unit_test::selector::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/match.hpp, строка 73 · function

```
bool boost::beast::unit_test::selector::operator ()(suite_info const & s)
```

AST · строки 73–120

```
75 Выбор ветви — switch(mode_)
77   Ветка automatch
79     Если (s.name() == pat_ || s.full_name() == pat_)
81       Записывает в mode_ значение none
82       Возвращает true
86     Если (pat_ == s.module())
88       Записывает в mode_ значение module
89       Записывает в library_ значение s.library()
90       Возвращает ! s.manual()
94     Если (pat_ == s.library())
96       Записывает в mode_ значение library
97       Возвращает ! s.manual()
100     Возвращает false
102   Ветка suite
103     Возвращает pat_ == s.name()
105   Ветка module
106     Возвращает pat_ == s.module() && ! s.manual()
108   Ветка library
109     Возвращает pat_ == s.library() && ! s.manual()
111   Ветка none
112     Возвращает false
114   Ветка all
115   Ветка default
116     Выходит из ближайшего цикла или switch — break;
117 Операция — ;
119 Возвращает ! s.manual()
```

<a id="sym-1621380"></a>

## boost::beast::unit_test::match_auto

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/match.hpp, строка 143 · function

```
selector boost::beast::unit_test::match_auto(std::string const & name)
```

Возвращает результат selector с аргументами selector::automatch, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает selector(selector::automatch, name)
```

<a id="sym-1621381"></a>

## boost::beast::unit_test::match_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/match.hpp, строка 151 · function

```
selector boost::beast::unit_test::match_all()
```

Возвращает результат selector с аргументами selector::all. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает selector(selector::all)
```

<a id="sym-1621382"></a>

## boost::beast::unit_test::match_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/match.hpp, строка 159 · function

```
selector boost::beast::unit_test::match_suite(std::string const & name)
```

Возвращает результат selector с аргументами selector::suite, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает selector(selector::suite, name)
```

<a id="sym-1621383"></a>

## boost::beast::unit_test::match_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/match.hpp, строка 167 · function

```
selector boost::beast::unit_test::match_library(std::string const & name)
```

Возвращает результат selector с аргументами selector::library, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает selector(selector::library, name)
```

<a id="sym-1621384"></a>

## boost::beast::unit_test::recorder::recorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/recorder.hpp, строка 28 · prototype

```
boost::beast::unit_test::recorder::recorder()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621385"></a>

## boost::beast::unit_test::recorder::report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/recorder.hpp, строка 32 · function

```
results const & boost::beast::unit_test::recorder::report() const
```

AST · строки 32–35

```
34 Возвращает m_results
```

<a id="sym-1621386"></a>

## boost::beast::unit_test::recorder::on_suite_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/recorder.hpp, строка 40 · function

```
void boost::beast::unit_test::recorder::on_suite_begin(suite_info const & info)
```

AST · строки 40–43

```
42 Записывает в m_suite значение suite_results(info.full_name())
```

<a id="sym-1621387"></a>

## boost::beast::unit_test::recorder::on_suite_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/recorder.hpp, строка 47 · function

```
void boost::beast::unit_test::recorder::on_suite_end()
```

AST · строки 47–50

```
49 Вызывает m_results.insert(std::move(m_suite))
```

<a id="sym-1621388"></a>

## boost::beast::unit_test::recorder::on_case_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/recorder.hpp, строка 54 · function

```
void boost::beast::unit_test::recorder::on_case_begin(std::string const & name)
```

AST · строки 54–57

```
56 Записывает в m_case значение case_results(name)
```

<a id="sym-1621389"></a>

## boost::beast::unit_test::recorder::on_case_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/recorder.hpp, строка 61 · function

```
void boost::beast::unit_test::recorder::on_case_end()
```

AST · строки 61–65

```
63 Если (m_case.tests.size() > 0)
64   Вызывает m_suite.insert(std::move(m_case))
```

<a id="sym-1621390"></a>

## boost::beast::unit_test::recorder::on_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/recorder.hpp, строка 69 · function

```
void boost::beast::unit_test::recorder::on_pass()
```

Передаёт управление m_case.tests.pass без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает m_case.tests.pass()
```

<a id="sym-1621391"></a>

## boost::beast::unit_test::recorder::on_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/recorder.hpp, строка 76 · function

```
void boost::beast::unit_test::recorder::on_fail(std::string const & reason)
```

Передаёт управление m_case.tests.fail с аргументами reason. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает m_case.tests.fail(reason)
```

<a id="sym-1621392"></a>

## boost::beast::unit_test::recorder::on_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/recorder.hpp, строка 83 · function

```
void boost::beast::unit_test::recorder::on_log(std::string const & s)
```

Передаёт управление m_case.log.insert с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает m_case.log.insert(s)
```

<a id="sym-1621393"></a>

## boost::beast::unit_test::detail::reporter::case_results::case_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 46 · function

```
boost::beast::unit_test::detail::reporter::case_results::case_results(std::string name_="")
```

AST · строки 46–49

```
47 Инициализирует — : name(std::move(name_))
48 Пустое тело функции.
```

<a id="sym-1621394"></a>

## boost::beast::unit_test::detail::reporter::suite_results::suite_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 61 · function

```
boost::beast::unit_test::detail::reporter::suite_results::suite_results(std::string name_="")
```

AST · строки 61–64

```
62 Инициализирует — : name(std::move(name_))
63 Пустое тело функции.
```

<a id="sym-1621395"></a>

## boost::beast::unit_test::detail::reporter::suite_results::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 67 · prototype

```
void boost::beast::unit_test::detail::reporter::suite_results::add(case_results const & r)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621409)

<a id="sym-1621396"></a>

## boost::beast::unit_test::detail::reporter::results::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 88 · prototype

```
void boost::beast::unit_test::detail::reporter::results::add(suite_results const & r)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621410)

<a id="sym-1621397"></a>

## boost::beast::unit_test::detail::reporter::reporter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 97 · prototype

```
boost::beast::unit_test::detail::reporter::reporter(reporter const &)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621398"></a>

## boost::beast::unit_test::detail::reporter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 98 · prototype

```
reporter & boost::beast::unit_test::detail::reporter::operator =(reporter const &)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1621399"></a>

## boost::beast::unit_test::detail::reporter::~reporter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 100 · prototype

```
boost::beast::unit_test::detail::reporter::~reporter()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621413)

<a id="sym-1621400"></a>

## boost::beast::unit_test::detail::reporter::reporter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 103 · prototype

```
boost::beast::unit_test::detail::reporter::reporter(std::ostream & os=std::cout)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621412)

<a id="sym-1621401"></a>

## boost::beast::unit_test::detail::reporter::fmtdur

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 108 · prototype

```
std::string boost::beast::unit_test::detail::reporter::fmtdur(typename clock_type::duration const & d)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621414)

<a id="sym-1621402"></a>

## boost::beast::unit_test::detail::reporter::on_suite_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 112 · prototype

```
void boost::beast::unit_test::detail::reporter::on_suite_begin(suite_info const & info)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621415)

<a id="sym-1621403"></a>

## boost::beast::unit_test::detail::reporter::on_suite_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 116 · prototype

```
void boost::beast::unit_test::detail::reporter::on_suite_end()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621416)

<a id="sym-1621404"></a>

## boost::beast::unit_test::detail::reporter::on_case_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 120 · prototype

```
void boost::beast::unit_test::detail::reporter::on_case_begin(std::string const & name)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621417)

<a id="sym-1621405"></a>

## boost::beast::unit_test::detail::reporter::on_case_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 124 · prototype

```
void boost::beast::unit_test::detail::reporter::on_case_end()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621418)

<a id="sym-1621406"></a>

## boost::beast::unit_test::detail::reporter::on_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 128 · prototype

```
void boost::beast::unit_test::detail::reporter::on_pass()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621419)

<a id="sym-1621407"></a>

## boost::beast::unit_test::detail::reporter::on_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 132 · prototype

```
void boost::beast::unit_test::detail::reporter::on_fail(std::string const & reason)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621420)

<a id="sym-1621408"></a>

## boost::beast::unit_test::detail::reporter::on_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 136 · prototype

```
void boost::beast::unit_test::detail::reporter::on_log(std::string const & s)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621421)

<a id="sym-1621409"></a>

## boost::beast::unit_test::detail::reporter::suite_results::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 144 · function

```
void boost::beast::unit_test::detail::reporter::suite_results::add(case_results const & r)
```

AST · строки 144–149

```
146 Операция — ++cases
147 Обновляет total операцией += с r.total
148 Обновляет failed операцией += с r.failed
```

<a id="sym-1621410"></a>

## boost::beast::unit_test::detail::reporter::results::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 154 · function

```
void boost::beast::unit_test::detail::reporter::results::add(suite_results const & r)
```

AST · строки 154–177

```
156 Операция — ++suites
157 Обновляет total операцией += с r.total
158 Обновляет cases операцией += с r.cases
159 Обновляет failed операцией += с r.failed
160 Объявляет — auto const elapsed = clock_type::now() - r.start;
161 Если (elapsed >= std::chrono::seconds{1})
163   Объявляет — auto const iter = std::lower_bound(top.begin(), top.end(), elapsed, [](run_time const& t1, typename clock_type::duration const& t2) { return t1.second > t2; });
170   Если (iter != top.end())
172     Вызывает top.emplace(iter, r.name, elapsed)
173     Если (top.size() > max_top)
174       Вызывает top.resize(max_top)
```

<a id="sym-1621411"></a>

## boost::beast::unit_test::detail::reporter::results::add::__anonde3b1f9b0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 167 · function

```
boost::beast::unit_test::detail::reporter::results::add::__anonde3b1f9b0202(run_time const& t1, typename clock_type::duration const& t2)
```

Лямбда AST · строки 167–169

```
165 Захват лямбды — []
168 Возвращает t1.second > t2
```

<a id="sym-1621412"></a>

## boost::beast::unit_test::detail::reporter::reporter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 183 · function

```
boost::beast::unit_test::detail::reporter::reporter(std::ostream & os)
```

AST · строки 183–186

```
184 Инициализирует — : os_(os)
185 Пустое тело функции.
```

<a id="sym-1621413"></a>

## boost::beast::unit_test::detail::reporter::~reporter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 189 · function

```
boost::beast::unit_test::detail::reporter::~reporter()
```

AST · строки 189–206

```
191 Если (results_.top.size() > 0)
193   Операция — os_ << "Longest suite times:\n"
194   Перебор — for(auto const& i : results_.top)
195     Операция — os_ << std::setw(8) << fmtdur(i.second) << " " << i.first << '\n'
198 Объявляет — auto const elapsed = clock_type::now() - results_.start;
199 Операция — os_ << fmtdur(elapsed) << ", " << amount{results_.suites, "suite"} << ", " << amount{results_.cases, "case"} << ", " << amount{results_.total, "test"} << " total, " << amount{results_.failed, "failure"} << std::endl
```

<a id="sym-1621414"></a>

## boost::beast::unit_test::detail::reporter::fmtdur

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 210 · function

```
std::string boost::beast::unit_test::detail::reporter::fmtdur(typename clock_type::duration const & d)
```

AST · строки 210–220

```
212 Объявляет — using namespace std::chrono;
213 Объявляет — auto const ms = duration_cast<milliseconds>(d);
214 Если (ms < seconds{1})
215   Возвращает std::to_string(ms.count()) + "ms"
216 Объявляет — std::stringstream ss;
217 Операция — ss << std::fixed << std::setprecision(1) << (ms.count()/1000.) << "s"
219 Возвращает ss.str()
```

<a id="sym-1621415"></a>

## boost::beast::unit_test::detail::reporter::on_suite_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 225 · function

```
void boost::beast::unit_test::detail::reporter::on_suite_begin(suite_info const & info)
```

AST · строки 225–228

```
227 Записывает в suite_results_ значение suite_results{info.full_name()}
```

<a id="sym-1621416"></a>

## boost::beast::unit_test::detail::reporter::on_suite_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 232 · function

```
void boost::beast::unit_test::detail::reporter::on_suite_end()
```

Передаёт управление results_.add с аргументами suite_results_. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает results_.add(suite_results_)
```

<a id="sym-1621417"></a>

## boost::beast::unit_test::detail::reporter::on_case_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 240 · function

```
void boost::beast::unit_test::detail::reporter::on_case_begin(std::string const & name)
```

AST · строки 240–246

```
242 Записывает в case_results_ значение case_results(name)
243 Операция — os_ << suite_results_.name << (case_results_.name.empty() ? "" : (" " + case_results_.name)) << std::endl
```

<a id="sym-1621418"></a>

## boost::beast::unit_test::detail::reporter::on_case_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 251 · function

```
void boost::beast::unit_test::detail::reporter::on_case_end()
```

Передаёт управление suite_results_.add с аргументами case_results_. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает suite_results_.add(case_results_)
```

<a id="sym-1621419"></a>

## boost::beast::unit_test::detail::reporter::on_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 259 · function

```
void boost::beast::unit_test::detail::reporter::on_pass()
```

AST · строки 259–262

```
261 Операция — ++case_results_.total
```

<a id="sym-1621420"></a>

## boost::beast::unit_test::detail::reporter::on_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 267 · function

```
void boost::beast::unit_test::detail::reporter::on_fail(std::string const & reason)
```

AST · строки 267–274

```
269 Операция — ++case_results_.failed
270 Операция — ++case_results_.total
271 Операция — os_ << "#" << case_results_.total << " failed" << (reason.empty() ? "" : ": ") << reason << std::endl
```

<a id="sym-1621421"></a>

## boost::beast::unit_test::detail::reporter::on_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/reporter.hpp, строка 279 · function

```
void boost::beast::unit_test::detail::reporter::on_log(std::string const & s)
```

AST · строки 279–282

```
281 Операция — os_ << s
```

<a id="sym-1621422"></a>

## boost::beast::unit_test::case_results::test::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 29 · function

```
boost::beast::unit_test::case_results::test::test(bool pass_)
```

AST · строки 29–32

```
30 Инициализирует — : pass(pass_)
31 Пустое тело функции.
```

<a id="sym-1621423"></a>

## boost::beast::unit_test::case_results::test::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 34 · function

```
boost::beast::unit_test::case_results::test::test(bool pass_,std::string const & reason_)
```

AST · строки 34–38

```
35 Инициализирует — : pass(pass_) , reason(reason_)
37 Пустое тело функции.
```

<a id="sym-1621424"></a>

## boost::beast::unit_test::case_results::tests_t::tests_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 52 · function

```
boost::beast::unit_test::case_results::tests_t::tests_t()
```

AST · строки 52–55

```
53 Инициализирует — : failed_(0)
54 Пустое тело функции.
```

<a id="sym-1621425"></a>

## boost::beast::unit_test::case_results::tests_t::total

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 59 · function

```
std::size_t boost::beast::unit_test::case_results::tests_t::total() const
```

AST · строки 59–62

```
61 Возвращает cont().size()
```

<a id="sym-1621426"></a>

## boost::beast::unit_test::case_results::tests_t::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 66 · function

```
std::size_t boost::beast::unit_test::case_results::tests_t::failed() const
```

AST · строки 66–69

```
68 Возвращает failed_
```

<a id="sym-1621427"></a>

## boost::beast::unit_test::case_results::tests_t::pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 73 · function

```
void boost::beast::unit_test::case_results::tests_t::pass()
```

AST · строки 73–76

```
75 Вызывает cont().emplace_back(true)
```

<a id="sym-1621428"></a>

## boost::beast::unit_test::case_results::tests_t::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 80 · function

```
void boost::beast::unit_test::case_results::tests_t::fail(std::string const & reason="")
```

AST · строки 80–84

```
82 Операция — ++failed_
83 Вызывает cont().emplace_back(false, reason)
```

<a id="sym-1621429"></a>

## boost::beast::unit_test::case_results::log_t::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 93 · function

```
void boost::beast::unit_test::case_results::log_t::insert(std::string const & s)
```

AST · строки 93–96

```
95 Вызывает cont().push_back(s)
```

<a id="sym-1621430"></a>

## boost::beast::unit_test::case_results::case_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 102 · function

```
boost::beast::unit_test::case_results::case_results(std::string const & name="")
```

AST · строки 102–105

```
103 Инициализирует — : name_(name)
104 Пустое тело функции.
```

<a id="sym-1621431"></a>

## boost::beast::unit_test::case_results::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 109 · function

```
std::string const & boost::beast::unit_test::case_results::name() const
```

AST · строки 109–112

```
111 Возвращает name_
```

<a id="sym-1621432"></a>

## boost::beast::unit_test::suite_results::suite_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 133 · function

```
boost::beast::unit_test::suite_results::suite_results(std::string const & name="")
```

AST · строки 133–136

```
134 Инициализирует — : name_(name)
135 Пустое тело функции.
```

<a id="sym-1621433"></a>

## boost::beast::unit_test::suite_results::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 140 · function

```
std::string const & boost::beast::unit_test::suite_results::name() const
```

AST · строки 140–143

```
142 Возвращает name_
```

<a id="sym-1621434"></a>

## boost::beast::unit_test::suite_results::total

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 147 · function

```
std::size_t boost::beast::unit_test::suite_results::total() const
```

AST · строки 147–150

```
149 Возвращает total_
```

<a id="sym-1621435"></a>

## boost::beast::unit_test::suite_results::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 154 · function

```
std::size_t boost::beast::unit_test::suite_results::failed() const
```

AST · строки 154–157

```
156 Возвращает failed_
```

<a id="sym-1621436"></a>

## boost::beast::unit_test::suite_results::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 162 · function

```
void boost::beast::unit_test::suite_results::insert(case_results && r)
```

AST · строки 162–167

```
164 Вызывает cont().emplace_back(std::move(r))
165 Обновляет total_ операцией += с r.tests.total()
166 Обновляет failed_ операцией += с r.tests.failed()
```

<a id="sym-1621437"></a>

## boost::beast::unit_test::suite_results::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 170 · function

```
void boost::beast::unit_test::suite_results::insert(case_results const & r)
```

AST · строки 170–175

```
172 Вызывает cont().push_back(r)
173 Обновляет total_ операцией += с r.tests.total()
174 Обновляет failed_ операцией += с r.tests.failed()
```

<a id="sym-1621438"></a>

## boost::beast::unit_test::results::results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 192 · function

```
boost::beast::unit_test::results::results()
```

AST · строки 192–197

```
193 Инициализирует — : m_cases(0) , total_(0) , failed_(0)
196 Пустое тело функции.
```

<a id="sym-1621439"></a>

## boost::beast::unit_test::results::cases

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 201 · function

```
std::size_t boost::beast::unit_test::results::cases() const
```

AST · строки 201–204

```
203 Возвращает m_cases
```

<a id="sym-1621440"></a>

## boost::beast::unit_test::results::total

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 208 · function

```
std::size_t boost::beast::unit_test::results::total() const
```

AST · строки 208–211

```
210 Возвращает total_
```

<a id="sym-1621441"></a>

## boost::beast::unit_test::results::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 215 · function

```
std::size_t boost::beast::unit_test::results::failed() const
```

AST · строки 215–218

```
217 Возвращает failed_
```

<a id="sym-1621442"></a>

## boost::beast::unit_test::results::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 223 · function

```
void boost::beast::unit_test::results::insert(suite_results && r)
```

AST · строки 223–229

```
225 Обновляет m_cases операцией += с r.size()
226 Обновляет total_ операцией += с r.total()
227 Обновляет failed_ операцией += с r.failed()
228 Вызывает cont().emplace_back(std::move(r))
```

<a id="sym-1621443"></a>

## boost::beast::unit_test::results::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/results.hpp, строка 232 · function

```
void boost::beast::unit_test::results::insert(suite_results const & r)
```

AST · строки 232–238

```
234 Обновляет m_cases операцией += с r.size()
235 Обновляет total_ операцией += с r.total()
236 Обновляет failed_ операцией += с r.failed()
237 Вызывает cont().push_back(r)
```

<a id="sym-1621444"></a>

## boost::beast::unit_test::runner::runner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 37 · prototype

```
boost::beast::unit_test::runner::runner()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621445"></a>

## boost::beast::unit_test::runner::~runner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 38 · prototype

```
boost::beast::unit_test::runner::~runner()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621446"></a>

## boost::beast::unit_test::runner::runner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 39 · prototype

```
boost::beast::unit_test::runner::runner(runner const &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621447"></a>

## boost::beast::unit_test::runner::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 40 · prototype

```
runner & boost::beast::unit_test::runner::operator =(runner const &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1621448"></a>

## boost::beast::unit_test::runner::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 50 · function

```
void boost::beast::unit_test::runner::arg(std::string const & s)
```

Выполняет присваивание arg_ из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в arg_ значение s
```

<a id="sym-1621449"></a>

## boost::beast::unit_test::runner::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 57 · function

```
std::string const & boost::beast::unit_test::runner::arg() const
```

AST · строки 57–60

```
59 Возвращает arg_
```

<a id="sym-1621450"></a>

## boost::beast::unit_test::runner::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 67 · prototype

```
bool boost::beast::unit_test::runner::run(suite_info const & s)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621466)

<a id="sym-1621451"></a>

## boost::beast::unit_test::runner::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 77 · prototype

```
bool boost::beast::unit_test::runner::run(FwdIter first,FwdIter last)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621467)

<a id="sym-1621452"></a>

## boost::beast::unit_test::runner::run_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 88 · prototype

```
bool boost::beast::unit_test::runner::run_if(FwdIter first,FwdIter last,Pred pred=Pred{})
```

[Разбор связанной реализации](symbols-1622.md#sym-1621468)

<a id="sym-1621453"></a>

## boost::beast::unit_test::runner::run_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 95 · prototype

```
bool boost::beast::unit_test::runner::run_each(SequenceContainer const & c)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621469)

<a id="sym-1621454"></a>

## boost::beast::unit_test::runner::run_each_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 106 · prototype

```
bool boost::beast::unit_test::runner::run_each_if(SequenceContainer const & c,Pred pred=Pred{})
```

[Разбор связанной реализации](symbols-1622.md#sym-1621470)

<a id="sym-1621455"></a>

## boost::beast::unit_test::runner::on_suite_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 112 · function

```
void boost::beast::unit_test::runner::on_suite_begin(suite_info const &)
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-1621456"></a>

## boost::beast::unit_test::runner::on_suite_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 119 · function

```
void boost::beast::unit_test::runner::on_suite_end()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-1621457"></a>

## boost::beast::unit_test::runner::on_case_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 126 · function

```
void boost::beast::unit_test::runner::on_case_begin(std::string const &)
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-1621458"></a>

## boost::beast::unit_test::runner::on_case_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 133 · function

```
void boost::beast::unit_test::runner::on_case_end()
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-1621459"></a>

## boost::beast::unit_test::runner::on_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 140 · function

```
void boost::beast::unit_test::runner::on_pass()
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-1621460"></a>

## boost::beast::unit_test::runner::on_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 147 · function

```
void boost::beast::unit_test::runner::on_fail(std::string const &)
```

AST · строки 147–149

```
148 Пустое тело функции.
```

<a id="sym-1621461"></a>

## boost::beast::unit_test::runner::on_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 154 · function

```
void boost::beast::unit_test::runner::on_log(std::string const &)
```

AST · строки 154–156

```
155 Пустое тело функции.
```

<a id="sym-1621462"></a>

## boost::beast::unit_test::runner::testcase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 164 · prototype

```
void boost::beast::unit_test::runner::testcase(std::string const & name)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621471)

<a id="sym-1621463"></a>

## boost::beast::unit_test::runner::pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 168 · prototype

```
void boost::beast::unit_test::runner::pass()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621472)

<a id="sym-1621464"></a>

## boost::beast::unit_test::runner::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 172 · prototype

```
void boost::beast::unit_test::runner::fail(std::string const & reason)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621473)

<a id="sym-1621465"></a>

## boost::beast::unit_test::runner::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 176 · prototype

```
void boost::beast::unit_test::runner::log(std::string const & s)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621474)

<a id="sym-1621466"></a>

## boost::beast::unit_test::runner::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 183 · function

```
bool boost::beast::unit_test::runner::run(suite_info const & s)
```

AST · строки 183–195

```
186 Записывает в default_ значение true
187 Записывает в failed_ значение false
188 Вызывает on_suite_begin(s)
189 Вызывает s.run(*this)
191 Вызывает BOOST_ASSERT(cond_)
192 Вызывает on_case_end()
193 Вызывает on_suite_end()
194 Возвращает failed_
```

<a id="sym-1621467"></a>

## boost::beast::unit_test::runner::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 199 · function

```
bool boost::beast::unit_test::runner::run(FwdIter first,FwdIter last)
```

AST · строки 199–205

```
201 Объявляет — bool failed(false);
202 Цикл — for(;first != last; ++first)
203   Записывает в failed значение run(*first) || failed
204 Возвращает failed
```

<a id="sym-1621468"></a>

## boost::beast::unit_test::runner::run_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 209 · function

```
bool boost::beast::unit_test::runner::run_if(FwdIter first,FwdIter last,Pred pred)
```

AST · строки 209–216

```
211 Объявляет — bool failed(false);
212 Цикл — for(;first != last; ++first)
213   Если (pred(*first))
214     Записывает в failed значение run(*first) || failed
215 Возвращает failed
```

<a id="sym-1621469"></a>

## boost::beast::unit_test::runner::run_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 220 · function

```
bool boost::beast::unit_test::runner::run_each(SequenceContainer const & c)
```

AST · строки 220–226

```
222 Объявляет — bool failed(false);
223 Перебор — for(auto const& s : c)
224   Записывает в failed значение run(s) || failed
225 Возвращает failed
```

<a id="sym-1621470"></a>

## boost::beast::unit_test::runner::run_each_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 230 · function

```
bool boost::beast::unit_test::runner::run_each_if(SequenceContainer const & c,Pred pred)
```

AST · строки 230–237

```
232 Объявляет — bool failed(false);
233 Перебор — for(auto const& s : c)
234   Если (pred(s))
235     Записывает в failed значение run(s) || failed
236 Возвращает failed
```

<a id="sym-1621471"></a>

## boost::beast::unit_test::runner::testcase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 241 · function

```
void boost::beast::unit_test::runner::testcase(std::string const & name)
```

AST · строки 241–253

```
243 Объявляет — std::lock_guard<std::recursive_mutex> lock(mutex_);
245 Вызывает BOOST_ASSERT(default_ || ! name.empty())
247 Вызывает BOOST_ASSERT(default_ || cond_)
248 Если (! default_)
249   Вызывает on_case_end()
250 Записывает в default_ значение false
251 Записывает в cond_ значение false
252 Вызывает on_case_begin(name)
```

<a id="sym-1621472"></a>

## boost::beast::unit_test::runner::pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 257 · function

```
void boost::beast::unit_test::runner::pass()
```

AST · строки 257–264

```
259 Объявляет — std::lock_guard<std::recursive_mutex> lock(mutex_);
260 Если (default_)
261   Вызывает testcase("")
262 Вызывает on_pass()
263 Записывает в cond_ значение true
```

<a id="sym-1621473"></a>

## boost::beast::unit_test::runner::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 268 · function

```
void boost::beast::unit_test::runner::fail(std::string const & reason)
```

AST · строки 268–276

```
270 Объявляет — std::lock_guard<std::recursive_mutex> lock(mutex_);
271 Если (default_)
272   Вызывает testcase("")
273 Вызывает on_fail(reason)
274 Записывает в failed_ значение true
275 Записывает в cond_ значение true
```

<a id="sym-1621474"></a>

## boost::beast::unit_test::runner::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/runner.hpp, строка 280 · function

```
void boost::beast::unit_test::runner::log(std::string const & s)
```

AST · строки 280–286

```
282 Объявляет — std::lock_guard<std::recursive_mutex> lock(mutex_);
283 Если (default_)
284   Вызывает testcase("")
285 Вызывает on_log(s)
```

<a id="sym-1621475"></a>

## boost::beast::unit_test::detail::make_reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 32 · function

```
std::string boost::beast::unit_test::detail::make_reason(String const & reason,char const * file,int line)
```

AST с фрагментами · строки 32–54

```
35 Объявляет — std::string s(reason);
36 Если (! s.empty())
37   Вызывает s.append(": ")
38 Объявляет — char const* path = file + strlen(file);
39 Цикл с условием — while(path != file)
41   Ветка препроцессора — #ifdef _MSC_VER
42     Если (path[-1] == '\\')
44       Если (path[-1] == '/')
44         Операция — 
46   Выходит из ближайшего цикла или switch — break;
47   Операция — --path
49 Вызывает s.append(path)
50 Вызывает s.append("(")
51 Вызывает s.append(std::to_string(line))
52 Вызывает s.append(")")
53 Возвращает s
```

<a id="sym-1621476"></a>

## boost::beast::unit_test::suite::abort_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 85 · function

```
char const * boost::beast::unit_test::suite::abort_exception::what() const
```

AST · строки 85–88

```
87 Возвращает "test suite aborted"
```

<a id="sym-1621477"></a>

## boost::beast::unit_test::suite::log_buf::log_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 99 · function

```
boost::beast::unit_test::suite::log_buf::log_buf(suite & self)
```

AST · строки 99–102

```
100 Инициализирует — : suite_(self)
101 Пустое тело функции.
```

<a id="sym-1621478"></a>

## boost::beast::unit_test::suite::log_buf::~log_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 104 · function

```
boost::beast::unit_test::suite::log_buf::~log_buf()
```

Передаёт управление sync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает sync()
```

<a id="sym-1621479"></a>

## boost::beast::unit_test::suite::log_buf::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 110 · function

```
int boost::beast::unit_test::suite::log_buf::sync()
```

AST · строки 110–117

```
112 Объявляет — auto const& s = this->str();
113 Если (s.size() > 0)
114   Вызывает suite_.runner_->log(s)
115 Вызывает this->str("")
116 Возвращает 0
```

<a id="sym-1621480"></a>

## boost::beast::unit_test::suite::log_os::log_os

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 131 · function

```
boost::beast::unit_test::suite::log_os::log_os(suite & self)
```

AST · строки 131–135

```
132 Инициализирует — : std::basic_ostream<CharT, Traits>(&buf_) , buf_(self)
134 Пустое тело функции.
```

<a id="sym-1621481"></a>

## boost::beast::unit_test::suite::testcase_t::testcase_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 147 · function

```
boost::beast::unit_test::suite::testcase_t::testcase_t(suite & self)
```

AST · строки 147–150

```
148 Инициализирует — : suite_(self)
149 Пустое тело функции.
```

<a id="sym-1621482"></a>

## boost::beast::unit_test::suite::testcase_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 163 · prototype

```
void boost::beast::unit_test::suite::testcase_t::operator ()(std::string const & name,abort_t abort=no_abort_on_fail)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621516)

<a id="sym-1621483"></a>

## boost::beast::unit_test::suite::testcase_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 167 · prototype

```
scoped_testcase boost::beast::unit_test::suite::testcase_t::operator ()(abort_t abort)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621517)

<a id="sym-1621484"></a>

## boost::beast::unit_test::suite::testcase_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 171 · prototype

```
scoped_testcase boost::beast::unit_test::suite::testcase_t::operator <<(T const & t)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621518)

<a id="sym-1621485"></a>

## boost::beast::unit_test::suite::this_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 190 · function

```
suite * boost::beast::unit_test::suite::this_suite()
```

AST · строки 190–193

```
192 Возвращает *p_this_suite()
```

<a id="sym-1621486"></a>

## boost::beast::unit_test::suite::suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 195 · function

```
boost::beast::unit_test::suite::suite()
```

AST · строки 195–199

```
196 Инициализирует — : log(*this) , testcase(*this)
198 Пустое тело функции.
```

<a id="sym-1621487"></a>

## boost::beast::unit_test::suite::~suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 201 · prototype

```
boost::beast::unit_test::suite::~suite()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621488"></a>

## boost::beast::unit_test::suite::suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 202 · prototype

```
boost::beast::unit_test::suite::suite(suite const &)
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621489"></a>

## boost::beast::unit_test::suite::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 203 · prototype

```
suite & boost::beast::unit_test::suite::operator =(suite const &)
```

Явное объявление · строки 203–203

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1621490"></a>

## boost::beast::unit_test::suite::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 214 · prototype

```
void boost::beast::unit_test::suite::operator ()(runner & r)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621519)

<a id="sym-1621491"></a>

## boost::beast::unit_test::suite::pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 219 · prototype

```
void boost::beast::unit_test::suite::pass()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621526)

<a id="sym-1621492"></a>

## boost::beast::unit_test::suite::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 232 · prototype

```
void boost::beast::unit_test::suite::fail(String const & reason,char const * file,int line)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621528)

<a id="sym-1621493"></a>

## boost::beast::unit_test::suite::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 236 · prototype

```
void boost::beast::unit_test::suite::fail(std::string const & reason="")
```

[Разбор связанной реализации](symbols-1622.md#sym-1621527)

<a id="sym-1621494"></a>

## boost::beast::unit_test::suite::expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 259 · function

```
bool boost::beast::unit_test::suite::expect(Condition const & shouldBeTrue)
```

Возвращает результат expect с аргументами shouldBeTrue, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает expect(shouldBeTrue, "")
```

<a id="sym-1621495"></a>

## boost::beast::unit_test::suite::expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 266 · prototype

```
bool boost::beast::unit_test::suite::expect(Condition const & shouldBeTrue,String const & reason)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621520)

<a id="sym-1621496"></a>

## boost::beast::unit_test::suite::expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 270 · function

```
bool boost::beast::unit_test::suite::expect(Condition const & shouldBeTrue,char const * file,int line)
```

Возвращает результат expect с аргументами shouldBeTrue, "", file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–274

```
273 Возвращает expect(shouldBeTrue, "", file, line)
```

<a id="sym-1621497"></a>

## boost::beast::unit_test::suite::expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 278 · prototype

```
bool boost::beast::unit_test::suite::expect(Condition const & shouldBeTrue,String const & reason,char const * file,int line)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621521)

<a id="sym-1621498"></a>

## boost::beast::unit_test::suite::except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 288 · prototype

```
bool boost::beast::unit_test::suite::except(F && f,String const & reason)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1622.md#sym-1621522) · [вариант 2](symbols-1622.md#sym-1621523)

<a id="sym-1621499"></a>

## boost::beast::unit_test::suite::except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 291 · function

```
bool boost::beast::unit_test::suite::except(F && f)
```

Возвращает результат except с аргументами f, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает except(f, "")
```

<a id="sym-1621500"></a>

## boost::beast::unit_test::suite::except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 297 · prototype

```
bool boost::beast::unit_test::suite::except(F && f,String const & reason)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1622.md#sym-1621522) · [вариант 2](symbols-1622.md#sym-1621523)

<a id="sym-1621501"></a>

## boost::beast::unit_test::suite::except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 300 · function

```
bool boost::beast::unit_test::suite::except(F && f)
```

AST · строки 300–303

```
302 Возвращает except<E>(f, "")
```

<a id="sym-1621502"></a>

## boost::beast::unit_test::suite::unexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 306 · prototype

```
bool boost::beast::unit_test::suite::unexcept(F && f,String const & reason)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621524)

<a id="sym-1621503"></a>

## boost::beast::unit_test::suite::unexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 309 · function

```
bool boost::beast::unit_test::suite::unexcept(F && f)
```

Возвращает результат unexcept с аргументами f, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает unexcept(f, "")
```

<a id="sym-1621504"></a>

## boost::beast::unit_test::suite::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 316 · function

```
std::string const & boost::beast::unit_test::suite::arg() const
```

Возвращает результат runner_->arg без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает runner_->arg()
```

<a id="sym-1621505"></a>

## boost::beast::unit_test::suite::unexpected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 325 · prototype

```
bool boost::beast::unit_test::suite::unexpected(Condition shouldBeFalse,String const & reason)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621525)

<a id="sym-1621506"></a>

## boost::beast::unit_test::suite::unexpected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 330 · function

```
bool boost::beast::unit_test::suite::unexpected(Condition shouldBeFalse)
```

Возвращает результат unexpected с аргументами shouldBeFalse, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает unexpected(shouldBeFalse, "")
```

<a id="sym-1621507"></a>

## boost::beast::unit_test::suite::p_this_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 340 · function

```
suite ** boost::beast::unit_test::suite::p_this_suite()
```

AST · строки 340–344

```
342 Объявляет — static suite* pts = nullptr;
343 Возвращает &pts
```

<a id="sym-1621508"></a>

## boost::beast::unit_test::suite::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 349 · prototype

```
void boost::beast::unit_test::suite::run()
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1621509"></a>

## boost::beast::unit_test::suite::propagate_abort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 352 · prototype

```
void boost::beast::unit_test::suite::propagate_abort()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621529)

<a id="sym-1621510"></a>

## boost::beast::unit_test::suite::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 356 · prototype

```
void boost::beast::unit_test::suite::run(runner & r)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621530)

<a id="sym-1621511"></a>

## boost::beast::unit_test::suite::scoped_testcase::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 369 · prototype

```
scoped_testcase & boost::beast::unit_test::suite::scoped_testcase::operator =(scoped_testcase const &)
```

Явное объявление · строки 369–369

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1621512"></a>

## boost::beast::unit_test::suite::scoped_testcase::~scoped_testcase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 371 · function

```
boost::beast::unit_test::suite::scoped_testcase::~scoped_testcase()
```

AST · строки 371–376

```
373 Объявляет — auto const& name = ss_.str();
374 Если (! name.empty())
375   Вызывает suite_.runner_->testcase(name)
```

<a id="sym-1621513"></a>

## boost::beast::unit_test::suite::scoped_testcase::scoped_testcase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 378 · function

```
boost::beast::unit_test::suite::scoped_testcase::scoped_testcase(suite & self,std::stringstream & ss)
```

AST · строки 378–384

```
379 Инициализирует — : suite_(self) , ss_(ss)
382 Вызывает ss_.clear()
383 Вызывает ss_.str({})
```

<a id="sym-1621514"></a>

## boost::beast::unit_test::suite::scoped_testcase::scoped_testcase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 387 · function

```
boost::beast::unit_test::suite::scoped_testcase::scoped_testcase(suite & self,std::stringstream & ss,T const & t)
```

AST · строки 387–395

```
389 Инициализирует — : suite_(self) , ss_(ss)
392 Вызывает ss_.clear()
393 Вызывает ss_.str({})
394 Операция — ss_ << t
```

<a id="sym-1621515"></a>

## boost::beast::unit_test::suite::scoped_testcase::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 399 · function

```
scoped_testcase & boost::beast::unit_test::suite::scoped_testcase::operator <<(T const & t)
```

AST · строки 399–403

```
401 Операция — ss_ << t
402 Возвращает *this
```

<a id="sym-1621516"></a>

## boost::beast::unit_test::suite::testcase_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 410 · function

```
void boost::beast::unit_test::suite::testcase_t::operator ()(std::string const & name,abort_t abort)
```

Границы Ctags · строки 410–415

```
413 Записывает в suite_.abort_ значение abort == abort_on_fail
414 Вызывает suite_.runner_->testcase(name)
```

<a id="sym-1621517"></a>

## boost::beast::unit_test::suite::testcase_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 419 · function

```
suite::scoped_testcase boost::beast::unit_test::suite::testcase_t::operator ()(abort_t abort)
```

Границы Ctags · строки 419–423

```
421 Записывает в suite_.abort_ значение abort == abort_on_fail
422 Возвращает { suite_, ss_ }
```

<a id="sym-1621518"></a>

## boost::beast::unit_test::suite::testcase_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 428 · function

```
suite::scoped_testcase boost::beast::unit_test::suite::testcase_t::operator <<(T const & t)
```

Границы Ctags · строки 428–431

```
430 Возвращает { suite_, ss_, t }
```

<a id="sym-1621519"></a>

## boost::beast::unit_test::suite::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 438 · function

```
void boost::beast::unit_test::suite::operator ()(runner & r)
```

AST · строки 438–451

```
440 Записывает в *p_this_suite() значение this
441 Защищённый блок — try
443   Вызывает run(r)
444   Записывает в *p_this_suite() значение nullptr
446   Обработчик исключения — catch(...)
448     Записывает в *p_this_suite() значение nullptr
449     Выбрасывает исключение — throw;
```

<a id="sym-1621520"></a>

## boost::beast::unit_test::suite::expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 456 · function

```
bool boost::beast::unit_test::suite::expect(Condition const & shouldBeTrue,String const & reason)
```

AST · строки 456–466

```
459 Если (shouldBeTrue)
461   Вызывает pass()
462   Возвращает true
464 Вызывает fail(reason)
465 Возвращает false
```

<a id="sym-1621521"></a>

## boost::beast::unit_test::suite::expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 471 · function

```
bool boost::beast::unit_test::suite::expect(Condition const & shouldBeTrue,String const & reason,char const * file,int line)
```

AST · строки 471–481

```
474 Если (shouldBeTrue)
476   Вызывает pass()
477   Возвращает true
479 Вызывает fail(detail::make_reason(reason, file, line))
480 Возвращает false
```

<a id="sym-1621522"></a>

## boost::beast::unit_test::suite::except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 488 · function

```
bool boost::beast::unit_test::suite::except(F && f,String const & reason)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_UNIT_TEST_SUITE_HPP
```

AST · строки 488–501

```
490 Защищённый блок — try
492   Вызывает f()
493   Вызывает fail(reason)
494   Возвращает false
496   Обработчик исключения — catch(...)
498     Вызывает pass()
500 Возвращает true
```

<a id="sym-1621523"></a>

## boost::beast::unit_test::suite::except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 506 · function

```
bool boost::beast::unit_test::suite::except(F && f,String const & reason)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_UNIT_TEST_SUITE_HPP
```

AST · строки 506–519

```
508 Защищённый блок — try
510   Вызывает f()
511   Вызывает fail(reason)
512   Возвращает false
514   Обработчик исключения — catch(E const&)
516     Вызывает pass()
518 Возвращает true
```

<a id="sym-1621524"></a>

## boost::beast::unit_test::suite::unexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 524 · function

```
bool boost::beast::unit_test::suite::unexcept(F && f,String const & reason)
```

AST · строки 524–537

```
526 Защищённый блок — try
528   Вызывает f()
529   Вызывает pass()
530   Возвращает true
532   Обработчик исключения — catch(...)
534     Вызывает fail(reason)
536 Возвращает false
```

<a id="sym-1621525"></a>

## boost::beast::unit_test::suite::unexpected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 542 · function

```
bool boost::beast::unit_test::suite::unexpected(Condition shouldBeFalse,String const & reason)
```

AST · строки 542–552

```
545 Объявляет — bool const b = static_cast<bool>(shouldBeFalse);
547 Если (! b)
548   Вызывает pass()
549 Иначе
550   Вызывает fail(reason)
551 Возвращает ! b
```

<a id="sym-1621526"></a>

## boost::beast::unit_test::suite::pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 557 · function

```
void boost::beast::unit_test::suite::pass()
```

AST · строки 557–561

```
559 Вызывает propagate_abort()
560 Вызывает runner_->pass()
```

<a id="sym-1621527"></a>

## boost::beast::unit_test::suite::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 567 · function

```
void boost::beast::unit_test::suite::fail(std::string const & reason)
```

AST · строки 567–576

```
569 Вызывает propagate_abort()
570 Вызывает runner_->fail(reason)
571 Если (abort_)
573   Записывает в aborted_ значение true
574   Вызывает BOOST_THROW_EXCEPTION(abort_exception())
```

<a id="sym-1621528"></a>

## boost::beast::unit_test::suite::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 581 · function

```
void boost::beast::unit_test::suite::fail(String const & reason,char const * file,int line)
```

AST · строки 581–584

```
583 Вызывает fail(detail::make_reason(reason, file, line))
```

<a id="sym-1621529"></a>

## boost::beast::unit_test::suite::propagate_abort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 589 · function

```
void boost::beast::unit_test::suite::propagate_abort()
```

AST · строки 589–593

```
591 Если (abort_ && aborted_)
592   Вызывает BOOST_THROW_EXCEPTION(abort_exception())
```

<a id="sym-1621530"></a>

## boost::beast::unit_test::suite::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite.hpp, строка 598 · function

```
void boost::beast::unit_test::suite::run(runner & r)
```

AST · строки 598–619

```
600 Записывает в runner_ значение &r
602 Защищённый блок — try
604   Вызывает run()
606   Обработчик исключения — catch(abort_exception const&)
610   Обработчик исключения — catch(std::exception const& e)
612     Вызывает runner_->fail("unhandled exception: " + std::string(e.what()))
615   Обработчик исключения — catch(...)
617     Вызывает runner_->fail("unhandled exception")
```

<a id="sym-1621531"></a>

## boost::beast::unit_test::suite_info::suite_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_info.hpp, строка 36 · function

```
boost::beast::unit_test::suite_info::suite_info(std::string name,std::string module,std::string library,bool manual,run_type run)
```

AST · строки 36–48

```
42 Инициализирует — : name_(std::move(name)) , module_(std::move(module)) , library_(std::move(library)) , manual_(manual) , run_(std::move(run))
47 Пустое тело функции.
```

<a id="sym-1621532"></a>

## boost::beast::unit_test::suite_info::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_info.hpp, строка 51 · function

```
std::string const & boost::beast::unit_test::suite_info::name() const
```

AST · строки 51–54

```
53 Возвращает name_
```

<a id="sym-1621533"></a>

## boost::beast::unit_test::suite_info::module

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_info.hpp, строка 57 · function

```
std::string const & boost::beast::unit_test::suite_info::module() const
```

AST · строки 57–60

```
59 Возвращает module_
```

<a id="sym-1621534"></a>

## boost::beast::unit_test::suite_info::library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_info.hpp, строка 63 · function

```
std::string const & boost::beast::unit_test::suite_info::library() const
```

AST · строки 63–66

```
65 Возвращает library_
```

<a id="sym-1621535"></a>

## boost::beast::unit_test::suite_info::manual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_info.hpp, строка 70 · function

```
bool boost::beast::unit_test::suite_info::manual() const
```

AST · строки 70–73

```
72 Возвращает manual_
```

<a id="sym-1621536"></a>

## boost::beast::unit_test::suite_info::full_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_info.hpp, строка 77 · function

```
std::string boost::beast::unit_test::suite_info::full_name() const
```

AST · строки 77–80

```
79 Возвращает library_ + "." + module_ + "." + name_
```

<a id="sym-1621537"></a>

## boost::beast::unit_test::suite_info::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_info.hpp, строка 84 · function

```
void boost::beast::unit_test::suite_info::run(runner & r) const
```

Передаёт управление run_ с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает run_(r)
```

<a id="sym-1621538"></a>

## boost::beast::unit_test::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_info.hpp, строка 91 · function

```
bool boost::beast::unit_test::operator <(suite_info const & lhs,suite_info const & rhs)
```

AST · строки 91–96

```
93 Возвращает std::tie(lhs.library_, lhs.module_, lhs.name_) < std::tie(rhs.library_, rhs.module_, rhs.name_)
```

<a id="sym-1621539"></a>

## boost::beast::unit_test::make_suite_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_info.hpp, строка 104 · function

```
suite_info boost::beast::unit_test::make_suite_info(std::string name,std::string module,std::string library,bool manual)
```

AST · строки 104–120

```
110 Возвращает suite_info( std::move(name), std::move(module), std::move(library), manual, [](runner& r) { Suite{}(r); } )
```

<a id="sym-1621540"></a>

## boost::beast::unit_test::make_suite_info::__anon0c3547fd0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_info.hpp, строка 116 · function

```
boost::beast::unit_test::make_suite_info::__anon0c3547fd0102(runner& r)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — []
117 Вызывает Suite{}(r)
```

<a id="sym-1621541"></a>

## boost::beast::unit_test::suite_list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_list.hpp, строка 45 · prototype

```
void boost::beast::unit_test::suite_list::insert(char const * name,char const * module,char const * library,bool manual)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621542)

<a id="sym-1621542"></a>

## boost::beast::unit_test::suite_list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/_experimental/unit_test/suite_list.hpp, строка 56 · function

```
void boost::beast::unit_test::suite_list::insert(char const * name,char const * module,char const * library,bool manual)
```

AST · строки 56–78

```
62 Ветка препроцессора — #ifndef NDEBUG
64   Объявляет — std::string s;
65   Записывает в s значение std::string(library) + "." + module + "." + name
66   Объявляет — auto const result(names_.insert(s));
67   Вызывает BOOST_ASSERT(result.second)
71   Объявляет — auto const result(classes_.insert( boost::typeindex::type_id<Suite>()));
73   Вызывает BOOST_ASSERT(result.second)
76 Вызывает cont().emplace(make_suite_info<Suite>( name, module, library, manual))
```

<a id="sym-1621543"></a>

## boost::beast::async_base::before_invoke_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 230 · function

```
void boost::beast::async_base::before_invoke_hook()
```

AST · строки 230–232

```
231 Пустое тело функции.
```

<a id="sym-1621544"></a>

## boost::beast::async_base::async_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 252 · prototype

```
boost::beast::async_base::async_base(Handler && handler,Executor1 const & ex1,Allocator const & alloc=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1621545"></a>

## boost::beast::async_base::async_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 287 · prototype

```
boost::beast::async_base::async_base(async_base && other)
```

Явное объявление · строки 287–287

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621546"></a>

## boost::beast::async_base::~async_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 289 · prototype

```
boost::beast::async_base::~async_base()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621547"></a>

## boost::beast::async_base::async_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 290 · prototype

```
boost::beast::async_base::async_base(async_base const &)
```

Явное объявление · строки 290–290

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621548"></a>

## boost::beast::async_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 291 · prototype

```
async_base & boost::beast::async_base::operator =(async_base const &)
```

Явное объявление · строки 291–291

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1621549"></a>

## boost::beast::async_base::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 309 · function

```
allocator_type boost::beast::async_base::get_allocator() const
```

AST · строки 309–313

```
311 Возвращает net::get_associated_allocator(h_, boost::empty_value<Allocator>::get())
```

<a id="sym-1621550"></a>

## boost::beast::async_base::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 322 · function

```
executor_type boost::beast::async_base::get_executor() const
```

AST · строки 322–326

```
324 Возвращает net::get_associated_executor( h_, wg1_.get_executor())
```

<a id="sym-1621551"></a>

## boost::beast::async_base::get_immediate_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 337 · function

```
immediate_executor_type boost::beast::async_base::get_immediate_executor() const
```

AST · строки 337–341

```
339 Возвращает net::get_associated_immediate_executor( h_, wg1_.get_executor())
```

<a id="sym-1621552"></a>

## boost::beast::async_base::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 363 · function

```
cancellation_slot_type boost::beast::async_base::get_cancellation_slot() const
```

AST · строки 363–367

```
365 Возвращает cancellation_slot_type(act_, net::get_associated_cancellation_slot(h_, net::cancellation_slot()))
```

<a id="sym-1621553"></a>

## boost::beast::async_base::set_allowed_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 370 · function

```
void boost::beast::async_base::set_allowed_cancellation(net::cancellation_type allowed_cancellation_types=net::cancellation_type::terminal)
```

Выполняет присваивание act_ из allowed_cancellation_types. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–374

```
373 Записывает в act_ значение allowed_cancellation_types
```

<a id="sym-1621554"></a>

## boost::beast::async_base::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 378 · function

```
Handler const & boost::beast::async_base::handler() const
```

AST · строки 378–381

```
380 Возвращает h_
```

<a id="sym-1621555"></a>

## boost::beast::async_base::release_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 391 · function

```
Handler boost::beast::async_base::release_handler()
```

Возвращает результат std::move с аргументами h_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает std::move(h_)
```

<a id="sym-1621556"></a>

## boost::beast::async_base::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 420 · function

```
void boost::beast::async_base::complete(bool is_continuation,Args &&...args)
```

AST · строки 420–436

```
422 Вызывает this->before_invoke_hook()
423 Если (! is_continuation)
425   Объявляет — auto const ex = this->get_immediate_executor();
426   Вызывает net::dispatch( ex, net::append(std::move(h_), std::forward<Args>(args)...))
429   Вызывает wg1_.reset()
431 Иначе
433   Вызывает wg1_.reset()
434   Вызывает h_(std::forward<Args>(args)...)
```

<a id="sym-1621557"></a>

## boost::beast::async_base::complete_now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 454 · function

```
void boost::beast::async_base::complete_now(Args &&...args)
```

AST · строки 454–459

```
456 Вызывает this->before_invoke_hook()
457 Вызывает wg1_.reset()
458 Вызывает h_(std::forward<Args>(args)...)
```

<a id="sym-1621558"></a>

## boost::beast::async_base::get_legacy_handler_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 463 · function

```
Handler * boost::beast::async_base::get_legacy_handler_pointer()
```

Возвращает результат std::addressof с аргументами h_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает std::addressof(h_)
```

<a id="sym-1621559"></a>

## boost::beast::stable_async_base::before_invoke_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 659 · function

```
void boost::beast::stable_async_base::before_invoke_hook()
```

Передаёт управление detail::stable_base::destroy_list с аргументами list_. Сам вызов записан как отдельная инструкция.

AST · строки 659–662

```
661 Вызывает detail::stable_base::destroy_list(list_)
```

<a id="sym-1621560"></a>

## boost::beast::stable_async_base::stable_async_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 682 · prototype

```
boost::beast::stable_async_base::stable_async_base(Handler && handler,Executor1 const & ex1,Allocator const & alloc=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1621561"></a>

## boost::beast::stable_async_base::stable_async_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 717 · function

```
boost::beast::stable_async_base::stable_async_base(stable_async_base && other)
```

AST · строки 717–722

```
718 Инициализирует — : async_base<Handler, Executor1, Allocator>( std::move(other)) , list_(boost::exchange(other.list_, nullptr))
721 Пустое тело функции.
```

<a id="sym-1621562"></a>

## boost::beast::stable_async_base::~stable_async_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 730 · function

```
boost::beast::stable_async_base::~stable_async_base()
```

Передаёт управление detail::stable_base::destroy_list с аргументами list_. Сам вызов записан как отдельная инструкция.

AST · строки 730–733

```
732 Вызывает detail::stable_base::destroy_list(list_)
```

<a id="sym-1621563"></a>

## boost::beast::allocate_stable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/async_base.hpp, строка 775 · prototype

```
State & boost::beast::allocate_stable(stable_async_base<Handler,Executor1,Allocator> & base,Args &&...args)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622104)

<a id="sym-1621564"></a>

## boost::beast::basic_stream::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 259 · prototype

```
boost::beast::basic_stream::impl_type::impl_type(impl_type &&)
```

Явное объявление · строки 259–259

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621565"></a>

## boost::beast::basic_stream::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 263 · prototype

```
boost::beast::basic_stream::impl_type::impl_type(std::false_type,Args &&...)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622106)

<a id="sym-1621566"></a>

## boost::beast::basic_stream::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 267 · prototype

```
boost::beast::basic_stream::impl_type::impl_type(std::true_type,RatePolicy_ && policy,Args &&...)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622107)

<a id="sym-1621567"></a>

## boost::beast::basic_stream::impl_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 270 · prototype

```
impl_type & boost::beast::basic_stream::impl_type::operator =(impl_type &&)
```

Явное объявление · строки 270–270

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1621568"></a>

## boost::beast::basic_stream::impl_type::ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 273 · function

```
beast::executor_type<socket_type> boost::beast::basic_stream::impl_type::ex()
```

Возвращает результат this->socket.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает this->socket.get_executor()
```

<a id="sym-1621569"></a>

## boost::beast::basic_stream::impl_type::policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 279 · function

```
RatePolicy & boost::beast::basic_stream::impl_type::policy()
```

AST · строки 279–282

```
281 Возвращает this->boost::empty_value<RatePolicy>::get()
```

<a id="sym-1621570"></a>

## boost::beast::basic_stream::impl_type::policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 285 · function

```
RatePolicy const & boost::beast::basic_stream::impl_type::policy() const
```

AST · строки 285–288

```
287 Возвращает this->boost::empty_value<RatePolicy>::get()
```

<a id="sym-1621571"></a>

## boost::beast::basic_stream::impl_type::on_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 291 · prototype

```
void boost::beast::basic_stream::impl_type::on_timer(Executor2 const & ex2)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622108)

<a id="sym-1621572"></a>

## boost::beast::basic_stream::impl_type::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 293 · prototype

```
void boost::beast::basic_stream::impl_type::reset()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622112)

<a id="sym-1621573"></a>

## boost::beast::basic_stream::impl_type::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 294 · prototype

```
void boost::beast::basic_stream::impl_type::close()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622113)

<a id="sym-1621574"></a>

## boost::beast::basic_stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 317 · function

```
lowest_layer_type & boost::beast::basic_stream::lowest_layer()
```

AST · строки 317–320

```
319 Возвращает impl_->socket
```

<a id="sym-1621575"></a>

## boost::beast::basic_stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 323 · function

```
lowest_layer_type const & boost::beast::basic_stream::lowest_layer() const
```

AST · строки 323–326

```
325 Возвращает impl_->socket
```

<a id="sym-1621576"></a>

## boost::beast::basic_stream::~basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 336 · prototype

```
boost::beast::basic_stream::~basic_stream()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622138)

Комментарий исходника

```
Destructor

This function destroys the stream, cancelling any outstanding
asynchronous operations associated with the socket as if by
calling cancel.
```

<a id="sym-1621577"></a>

## boost::beast::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 350 · prototype

```
boost::beast::basic_stream::basic_stream(Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621578"></a>

## boost::beast::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 356 · prototype

```
boost::beast::basic_stream::basic_stream(Arg0 && argo,Args &&...args)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622139)

<a id="sym-1621579"></a>

## boost::beast::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 368 · prototype

```
boost::beast::basic_stream::basic_stream(basic_stream<Protocol,Executor_,RatePolicy> && other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622142)

<a id="sym-1621580"></a>

## boost::beast::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 391 · prototype

```
boost::beast::basic_stream::basic_stream(RatePolicy_ && policy,Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621581"></a>

## boost::beast::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 397 · prototype

```
boost::beast::basic_stream::basic_stream(RatePolicy_ && policy,Arg0 && arg,Args &&...args)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622140)

<a id="sym-1621582"></a>

## boost::beast::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 408 · prototype

```
boost::beast::basic_stream::basic_stream(basic_stream && other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622141)

Комментарий исходника

```
Move constructor

@param other The other object from which the move will occur.

@note Following the move, the moved-from object is in the
same state as if newly constructed.
```

<a id="sym-1621583"></a>

## boost::beast::basic_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 411 · prototype

```
basic_stream & boost::beast::basic_stream::operator =(basic_stream &&)
```

Явное объявление · строки 411–411

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1621584"></a>

## boost::beast::basic_stream::socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 415 · function

```
socket_type & boost::beast::basic_stream::socket()
```

AST · строки 415–418

```
417 Возвращает impl_->socket
```

<a id="sym-1621585"></a>

## boost::beast::basic_stream::socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 422 · function

```
socket_type const & boost::beast::basic_stream::socket() const
```

AST · строки 422–425

```
424 Возвращает impl_->socket
```

<a id="sym-1621586"></a>

## boost::beast::basic_stream::release_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 435 · prototype

```
socket_type boost::beast::basic_stream::release_socket()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622143)

<a id="sym-1621587"></a>

## boost::beast::basic_stream::rate_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 441 · function

```
RatePolicy & boost::beast::basic_stream::rate_policy()
```

Возвращает результат impl_->policy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает impl_->policy()
```

<a id="sym-1621588"></a>

## boost::beast::basic_stream::rate_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 448 · function

```
RatePolicy const & boost::beast::basic_stream::rate_policy() const
```

Возвращает результат impl_->policy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает impl_->policy()
```

<a id="sym-1621589"></a>

## boost::beast::basic_stream::expires_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 473 · prototype

```
void boost::beast::basic_stream::expires_after(net::steady_timer::duration expiry_time)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622144)

<a id="sym-1621590"></a>

## boost::beast::basic_stream::expires_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 496 · prototype

```
void boost::beast::basic_stream::expires_at(net::steady_timer::time_point expiry_time)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622145)

<a id="sym-1621591"></a>

## boost::beast::basic_stream::expires_never

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 500 · prototype

```
void boost::beast::basic_stream::expires_never()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622146)

<a id="sym-1621592"></a>

## boost::beast::basic_stream::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 513 · prototype

```
void boost::beast::basic_stream::cancel()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622147)

<a id="sym-1621593"></a>

## boost::beast::basic_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 521 · prototype

```
void boost::beast::basic_stream::close()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622148)

<a id="sym-1621594"></a>

## boost::beast::basic_stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 534 · function

```
executor_type boost::beast::basic_stream::get_executor()
```

Возвращает результат impl_->ex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает impl_->ex()
```

<a id="sym-1621595"></a>

## boost::beast::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 555 · function

```
void boost::beast::basic_stream::connect(endpoint_type const & ep)
```

AST · строки 555–558

```
557 Вызывает socket().connect(ep)
```

<a id="sym-1621596"></a>

## boost::beast::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 576 · function

```
void boost::beast::basic_stream::connect(endpoint_type const & ep,error_code & ec)
```

AST · строки 576–579

```
578 Вызывает socket().connect(ep, ec)
```

<a id="sym-1621597"></a>

## boost::beast::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 609 · function

```
Protocol::endpoint boost::beast::basic_stream::connect(EndpointSequence const & endpoints)
```

AST · строки 609–612

```
611 Возвращает net::connect(socket(), endpoints)
```

<a id="sym-1621598"></a>

## boost::beast::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 643 · function

```
Protocol::endpoint boost::beast::basic_stream::connect(EndpointSequence const & endpoints,error_code & ec)
```

AST · строки 643–649

```
648 Возвращает net::connect(socket(), endpoints, ec)
```

<a id="sym-1621599"></a>

## boost::beast::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 675 · function

```
Iterator boost::beast::basic_stream::connect(Iterator begin,Iterator end)
```

AST · строки 675–679

```
678 Возвращает net::connect(socket(), begin, end)
```

<a id="sym-1621600"></a>

## boost::beast::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 706 · function

```
Iterator boost::beast::basic_stream::connect(Iterator begin,Iterator end,error_code & ec)
```

AST · строки 706–711

```
710 Возвращает net::connect(socket(), begin, end, ec)
```

<a id="sym-1621601"></a>

## boost::beast::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 755 · function

```
Protocol::endpoint boost::beast::basic_stream::connect(EndpointSequence const & endpoints,ConnectCondition connect_condition)
```

AST · строки 755–761

```
760 Возвращает net::connect(socket(), endpoints, connect_condition)
```

<a id="sym-1621602"></a>

## boost::beast::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 806 · function

```
Protocol::endpoint boost::beast::basic_stream::connect(EndpointSequence const & endpoints,ConnectCondition connect_condition,error_code & ec)
```

AST · строки 806–812

```
811 Возвращает net::connect(socket(), endpoints, connect_condition, ec)
```

<a id="sym-1621603"></a>

## boost::beast::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 852 · function

```
Iterator boost::beast::basic_stream::connect(Iterator begin,Iterator end,ConnectCondition connect_condition)
```

AST · строки 852–857

```
856 Возвращает net::connect(socket(), begin, end, connect_condition)
```

<a id="sym-1621604"></a>

## boost::beast::basic_stream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 898 · function

```
Iterator boost::beast::basic_stream::connect(Iterator begin,Iterator end,ConnectCondition connect_condition,error_code & ec)
```

AST · строки 898–904

```
903 Возвращает net::connect(socket(), begin, end, connect_condition, ec)
```

<a id="sym-1621605"></a>

## boost::beast::basic_stream::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 957 · prototype

```
ConnectHandler boost::beast::basic_stream::async_connect(endpoint_type const & ep,ConnectHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1621606"></a>

## boost::beast::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 1035 · prototype

```
boost::beast::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(RangeConnectHandler,void (error_code,typename Protocol::endpoint))
```

[Одноимённые определения макроса](macros.md#macro-50)

<a id="sym-1621607"></a>

## boost::beast::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 1145 · prototype

```
boost::beast::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(RangeConnectHandler,void (error_code,typename Protocol::endpoint))
```

[Одноимённые определения макроса](macros.md#macro-50)

<a id="sym-1621608"></a>

## boost::beast::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 1222 · prototype

```
boost::beast::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(IteratorConnectHandler,void (error_code,Iterator))
```

[Одноимённые определения макроса](macros.md#macro-50)

<a id="sym-1621609"></a>

## boost::beast::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 1302 · prototype

```
boost::beast::basic_stream::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(IteratorConnectHandler,void (error_code,Iterator))
```

[Одноимённые определения макроса](macros.md#macro-50)

<a id="sym-1621610"></a>

## boost::beast::basic_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 1338 · function

```
std::size_t boost::beast::basic_stream::read_some(MutableBufferSequence const & buffers)
```

Возвращает результат impl_->socket.read_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1338–1341

```
1340 Возвращает impl_->socket.read_some(buffers)
```

<a id="sym-1621611"></a>

## boost::beast::basic_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 1368 · function

```
std::size_t boost::beast::basic_stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

Возвращает результат impl_->socket.read_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1368–1373

```
1372 Возвращает impl_->socket.read_some(buffers, ec)
```

<a id="sym-1621612"></a>

## boost::beast::basic_stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 1441 · prototype

```
ReadHandler boost::beast::basic_stream::async_read_some(MutableBufferSequence const & buffers,ReadHandler && handler=net::default_completion_token_t<executor_type>{} )
```

Реализация для этой записи пока не установлена.

<a id="sym-1621613"></a>

## boost::beast::basic_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 1472 · function

```
std::size_t boost::beast::basic_stream::write_some(ConstBufferSequence const & buffers)
```

Возвращает результат impl_->socket.write_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1472–1475

```
1474 Возвращает impl_->socket.write_some(buffers)
```

<a id="sym-1621614"></a>

## boost::beast::basic_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 1504 · function

```
std::size_t boost::beast::basic_stream::write_some(ConstBufferSequence const & buffers,error_code & ec)
```

Возвращает результат impl_->socket.write_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1504–1509

```
1508 Возвращает impl_->socket.write_some(buffers, ec)
```

<a id="sym-1621615"></a>

## boost::beast::basic_stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/basic_stream.hpp, строка 1577 · prototype

```
WriteHandler boost::beast::basic_stream::async_write_some(ConstBufferSequence const & buffers,WriteHandler && handler=net::default_completion_token_t<Executor>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1621616"></a>

## boost::beast::bind_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/bind_handler.hpp, строка 66 · function

```
__implementation_defined__ boost::beast::bind_handler(Handler && handler,Args &&...args)
```

AST · строки 66–73

```
68 Возвращает detail::bind_wrapper< typename std::decay<Handler>::type, typename std::decay<Args>::type...>( std::forward<Handler>(handler), std::forward<Args>(args)...)
```

<a id="sym-1621617"></a>

## boost::beast::bind_front_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/bind_handler.hpp, строка 115 · function

```
__implementation_defined__ boost::beast::bind_front_handler(Handler && handler,Args &&...args)
```

AST · строки 115–127

```
122 Возвращает detail::bind_front_wrapper< typename std::decay<Handler>::type, typename std::decay<Args>::type...>( std::forward<Handler>(handler), std::forward<Args>(args)...)
```

<a id="sym-1621618"></a>

## boost::beast::buffer_ref::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 45 · function

```
std::size_t boost::beast::buffer_ref::size() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает buffer_.size()
```

<a id="sym-1621619"></a>

## boost::beast::buffer_ref::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 52 · function

```
std::size_t boost::beast::buffer_ref::max_size() const
```

Возвращает результат buffer_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает buffer_.max_size()
```

<a id="sym-1621620"></a>

## boost::beast::buffer_ref::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 59 · function

```
std::size_t boost::beast::buffer_ref::capacity() const
```

Возвращает результат buffer_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает buffer_.capacity()
```

<a id="sym-1621621"></a>

## boost::beast::buffer_ref::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 66 · function

```
const_buffers_type boost::beast::buffer_ref::data() const
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает buffer_.data()
```

<a id="sym-1621622"></a>

## boost::beast::buffer_ref::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 87 · function

```
mutable_buffers_type boost::beast::buffer_ref::prepare(std::size_t n)
```

Возвращает результат buffer_.prepare с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает buffer_.prepare(n)
```

<a id="sym-1621623"></a>

## boost::beast::buffer_ref::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 105 · function

```
void boost::beast::buffer_ref::commit(std::size_t n)
```

Возвращает результат buffer_.commit с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает buffer_.commit(n)
```

<a id="sym-1621624"></a>

## boost::beast::buffer_ref::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 116 · function

```
void boost::beast::buffer_ref::consume(std::size_t n)
```

Возвращает результат buffer_.consume с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает buffer_.consume(n)
```

<a id="sym-1621625"></a>

## boost::beast::buffer_ref::buffer_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 125 · function

```
boost::beast::buffer_ref::buffer_ref(Buffer & buffer)
```

AST · строки 125–125

```
125 Инициализирует — : buffer_(buffer)
125 Пустое тело функции.
```

<a id="sym-1621626"></a>

## boost::beast::buffer_ref::buffer_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 128 · prototype

```
boost::beast::buffer_ref::buffer_ref(const buffer_ref & buffer)
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621627"></a>

## boost::beast::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 146 · function

```
buffer_ref<basic_flat_buffer<Allocator>> boost::beast::ref(basic_flat_buffer<Allocator> & buf)
```

AST · строки 146–149

```
148 Возвращает buffer_ref<basic_flat_buffer<Allocator>>(buf)
```

<a id="sym-1621628"></a>

## boost::beast::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 153 · function

```
buffer_ref<flat_static_buffer<N>> boost::beast::ref(flat_static_buffer<N> & buf)
```

AST · строки 153–156

```
155 Возвращает buffer_ref<flat_static_buffer<N>>(buf)
```

<a id="sym-1621629"></a>

## boost::beast::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 160 · function

```
buffer_ref<basic_multi_buffer<Allocator>> boost::beast::ref(basic_multi_buffer<Allocator> & buf)
```

AST · строки 160–163

```
162 Возвращает buffer_ref<basic_multi_buffer<Allocator>>(buf)
```

<a id="sym-1621630"></a>

## boost::beast::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_ref.hpp, строка 167 · function

```
buffer_ref<static_buffer<N>> boost::beast::ref(static_buffer<N> & buf)
```

AST · строки 167–170

```
169 Возвращает buffer_ref<static_buffer<N>>(buf)
```

<a id="sym-1621631"></a>

## boost::beast::buffer_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffer_traits.hpp, строка 156 · prototype

```
std::size_t boost::beast::buffer_bytes(BufferSequence const & buffers)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 220](symbols-1623.md#sym-1622191) · [строка 237](symbols-1623.md#sym-1622193)

<a id="sym-1621632"></a>

## boost::beast::buffered_read_stream::buffered_read_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 117 · prototype

```
boost::beast::buffered_read_stream::buffered_read_stream(buffered_read_stream &&)
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621633"></a>

## boost::beast::buffered_read_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 124 · prototype

```
buffered_read_stream & boost::beast::buffered_read_stream::operator =(buffered_read_stream &&)
```

Явное объявление · строки 124–124

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1621634"></a>

## boost::beast::buffered_read_stream::buffered_read_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 132 · prototype

```
boost::beast::buffered_read_stream::buffered_read_stream(Args &&...args)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622165)

<a id="sym-1621635"></a>

## boost::beast::buffered_read_stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 136 · function

```
next_layer_type & boost::beast::buffered_read_stream::next_layer()
```

AST · строки 136–139

```
138 Возвращает next_layer_
```

<a id="sym-1621636"></a>

## boost::beast::buffered_read_stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 143 · function

```
next_layer_type const & boost::beast::buffered_read_stream::next_layer() const
```

AST · строки 143–146

```
145 Возвращает next_layer_
```

<a id="sym-1621637"></a>

## boost::beast::buffered_read_stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 159 · function

```
executor_type boost::beast::buffered_read_stream::get_executor()
```

Возвращает результат next_layer_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает next_layer_.get_executor()
```

<a id="sym-1621638"></a>

## boost::beast::buffered_read_stream::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 172 · function

```
DynamicBuffer & boost::beast::buffered_read_stream::buffer()
```

AST · строки 172–175

```
174 Возвращает buffer_
```

<a id="sym-1621639"></a>

## boost::beast::buffered_read_stream::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 179 · function

```
DynamicBuffer const & boost::beast::buffered_read_stream::buffer() const
```

AST · строки 179–182

```
181 Возвращает buffer_
```

<a id="sym-1621640"></a>

## boost::beast::buffered_read_stream::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 200 · function

```
void boost::beast::buffered_read_stream::capacity(std::size_t size)
```

Выполняет присваивание capacity_ из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в capacity_ значение size
```

<a id="sym-1621641"></a>

## boost::beast::buffered_read_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 219 · prototype

```
std::size_t boost::beast::buffered_read_stream::read_some(MutableBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622167)

<a id="sym-1621642"></a>

## boost::beast::buffered_read_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 235 · prototype

```
std::size_t boost::beast::buffered_read_stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622168)

<a id="sym-1621643"></a>

## boost::beast::buffered_read_stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 271 · prototype

```
ReadHandler boost::beast::buffered_read_stream::async_read_some(MutableBufferSequence const & buffers,ReadHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1621644"></a>

## boost::beast::buffered_read_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 290 · function

```
std::size_t boost::beast::buffered_read_stream::write_some(ConstBufferSequence const & buffers)
```

AST · строки 290–295

```
292 Операция — static_assert(is_sync_write_stream<next_layer_type>::value, "SyncWriteStream type requirements not met");
294 Возвращает next_layer_.write_some(buffers)
```

<a id="sym-1621645"></a>

## boost::beast::buffered_read_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 311 · function

```
std::size_t boost::beast::buffered_read_stream::write_some(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 311–317

```
314 Операция — static_assert(is_sync_write_stream<next_layer_type>::value, "SyncWriteStream type requirements not met");
316 Возвращает next_layer_.write_some(buffers, ec)
```

<a id="sym-1621646"></a>

## boost::beast::buffered_read_stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffered_read_stream.hpp, строка 352 · prototype

```
WriteHandler boost::beast::buffered_read_stream::async_write_some(ConstBufferSequence const & buffers,WriteHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1621647"></a>

## boost::beast::buffers_adaptor::end_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 58 · prototype

```
iter_type boost::beast::buffers_adaptor::end_impl() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622189)

<a id="sym-1621648"></a>

## boost::beast::buffers_adaptor::buffers_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 60 · prototype

```
boost::beast::buffers_adaptor::buffers_adaptor(buffers_adaptor const & other,std::size_t nbegin,std::size_t nout,std::size_t nend)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622190)

<a id="sym-1621649"></a>

## boost::beast::buffers_adaptor::buffers_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 77 · prototype

```
boost::beast::buffers_adaptor::buffers_adaptor(MutableBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622192)

<a id="sym-1621650"></a>

## boost::beast::buffers_adaptor::buffers_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 88 · prototype

```
boost::beast::buffers_adaptor::buffers_adaptor(boost::in_place_init_t,Args &&...args)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622194)

<a id="sym-1621651"></a>

## boost::beast::buffers_adaptor::buffers_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 91 · prototype

```
boost::beast::buffers_adaptor::buffers_adaptor(buffers_adaptor const & other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622195)

Комментарий исходника

```
Copy Constructor
```

<a id="sym-1621652"></a>

## boost::beast::buffers_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 94 · prototype

```
buffers_adaptor & boost::beast::buffers_adaptor::operator =(buffers_adaptor const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622196)

Комментарий исходника

```
Copy Assignment
```

<a id="sym-1621653"></a>

## boost::beast::buffers_adaptor::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 98 · function

```
value_type const & boost::beast::buffers_adaptor::value() const
```

AST · строки 98–101

```
100 Возвращает bs_
```

<a id="sym-1621654"></a>

## boost::beast::buffers_adaptor::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 120 · function

```
std::size_t boost::beast::buffers_adaptor::size() const
```

AST · строки 120–123

```
122 Возвращает in_size_
```

<a id="sym-1621655"></a>

## boost::beast::buffers_adaptor::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 127 · function

```
std::size_t boost::beast::buffers_adaptor::max_size() const
```

AST · строки 127–130

```
129 Возвращает max_size_
```

<a id="sym-1621656"></a>

## boost::beast::buffers_adaptor::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 134 · function

```
std::size_t boost::beast::buffers_adaptor::capacity() const
```

AST · строки 134–137

```
136 Возвращает max_size_
```

<a id="sym-1621657"></a>

## boost::beast::buffers_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 141 · prototype

```
const_buffers_type boost::beast::buffers_adaptor::data() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 147](symbols-1622.md#sym-1621658)

<a id="sym-1621658"></a>

## boost::beast::buffers_adaptor::cdata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 145 · function

```
const_buffers_type boost::beast::buffers_adaptor::cdata() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает data()
```

<a id="sym-1621659"></a>

## boost::beast::buffers_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 152 · prototype

```
mutable_buffers_type boost::beast::buffers_adaptor::data()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 147](symbols-1622.md#sym-1621658)

<a id="sym-1621660"></a>

## boost::beast::buffers_adaptor::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 175 · prototype

```
mutable_buffers_type boost::beast::buffers_adaptor::prepare(std::size_t n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622199)

<a id="sym-1621661"></a>

## boost::beast::buffers_adaptor::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 197 · prototype

```
void boost::beast::buffers_adaptor::commit(std::size_t n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622200)

<a id="sym-1621662"></a>

## boost::beast::buffers_adaptor::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 215 · prototype

```
void boost::beast::buffers_adaptor::consume(std::size_t n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622201)

<a id="sym-1621663"></a>

## boost::beast::buffers_adaptor::make_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 220 · prototype

```
subrange<true> boost::beast::buffers_adaptor::make_subrange(std::size_t pos,std::size_t n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622202)

<a id="sym-1621664"></a>

## boost::beast::buffers_adaptor::make_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_adaptor.hpp, строка 223 · prototype

```
subrange<false> boost::beast::buffers_adaptor::make_subrange(std::size_t pos,std::size_t n) const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622203)

<a id="sym-1621665"></a>

## boost::beast::buffers_cat_view::buffers_cat_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_cat.hpp, строка 45 · prototype

```
boost::beast::buffers_cat_view::buffers_cat_view(buffers_cat_view const &)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621666"></a>

## boost::beast::buffers_cat_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_cat.hpp, строка 48 · prototype

```
buffers_cat_view & boost::beast::buffers_cat_view::operator =(buffers_cat_view const &)
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1621667"></a>

## boost::beast::buffers_cat_view::buffers_cat_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_cat.hpp, строка 57 · prototype

```
boost::beast::buffers_cat_view::buffers_cat_view(Buffers const &...buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621668"></a>

## boost::beast::buffers_cat_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_cat.hpp, строка 61 · prototype

```
const_iterator boost::beast::buffers_cat_view::begin() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622219) · [вариант 2](symbols-1623.md#sym-1622257)

<a id="sym-1621669"></a>

## boost::beast::buffers_cat_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_cat.hpp, строка 65 · prototype

```
const_iterator boost::beast::buffers_cat_view::end() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622220) · [вариант 2](symbols-1623.md#sym-1622258)

<a id="sym-1621670"></a>

## boost::beast::buffers_cat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_cat.hpp, строка 87 · function

```
buffers_cat_view<BufferSequence...> boost::beast::buffers_cat(BufferSequence const &...buffers)
```

AST · строки 87–98

```
94 Операция — static_assert( is_const_buffer_sequence<B1, Bn...>::value, "BufferSequence type requirements not met");
97 Возвращает buffers_cat_view<B1, Bn...>{b1, bn...}
```

<a id="sym-1621671"></a>

## boost::beast::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_generator.hpp, строка 93 · prototype

```
std::size_t boost::beast::write(SyncWriteStream & stream,BuffersGenerator && generator,beast::error_code & ec)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622261)

<a id="sym-1621672"></a>

## boost::beast::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_generator.hpp, строка 132 · prototype

```
std::size_t boost::beast::write(SyncWriteStream & stream,BuffersGenerator && generator)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622262)

<a id="sym-1621673"></a>

## boost::beast::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_generator.hpp, строка 189 · prototype

```
CompletionToken boost::beast::async_write(AsyncWriteStream & stream,BuffersGenerator generator,CompletionToken && token=net::default_completion_token_t<executor_type<AsyncWriteStream>>{})
```

[Разбор связанной реализации](symbols-1623.md#sym-1622263)

<a id="sym-1621674"></a>

## boost::beast::buffers_prefix_view::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 47 · prototype

```
void boost::beast::buffers_prefix_view::setup(std::size_t size)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622278)

<a id="sym-1621675"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 49 · prototype

```
boost::beast::buffers_prefix_view::buffers_prefix_view(buffers_prefix_view const & other,std::size_t dist)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622279)

<a id="sym-1621676"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 86 · prototype

```
boost::beast::buffers_prefix_view::buffers_prefix_view(buffers_prefix_view const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622280)

Комментарий исходника

```
Copy Constructor
```

<a id="sym-1621677"></a>

## boost::beast::buffers_prefix_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 89 · prototype

```
buffers_prefix_view & boost::beast::buffers_prefix_view::operator =(buffers_prefix_view const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622281)

Комментарий исходника

```
Copy Assignment
```

<a id="sym-1621678"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 103 · prototype

```
boost::beast::buffers_prefix_view::buffers_prefix_view(std::size_t size,BufferSequence const & buffers)
```

Комментарий исходника

```
Construct a buffer sequence prefix.

@param size The maximum number of bytes in the prefix.
If this is larger than the size of passed buffers,
the resulting sequence will represent the entire
input sequence.

@param buffers The buffer sequence to adapt. A copy of
the sequence will be made, but ownership of the underlying
memory is not transferred. The copy is maintained for
the lifetime of the view.
```

<a id="sym-1621679"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 117 · prototype

```
boost::beast::buffers_prefix_view::buffers_prefix_view(std::size_t size,boost::in_place_init_t,Args &&...args)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622283) · [вариант 2](symbols-1623.md#sym-1622289) · [вариант 3](symbols-1623.md#sym-1622293)

Комментарий исходника

```
Construct a buffer sequence prefix in-place.

@param size The maximum number of bytes in the prefix.
If this is larger than the size of passed buffers,
the resulting sequence will represent the entire
input sequence.

@param args Arguments forwarded to the contained buffer's constructor.
```

<a id="sym-1621680"></a>

## boost::beast::buffers_prefix_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 124 · prototype

```
const_iterator boost::beast::buffers_prefix_view::begin() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622284)

<a id="sym-1621681"></a>

## boost::beast::buffers_prefix_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 128 · prototype

```
const_iterator boost::beast::buffers_prefix_view::end() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622285)

<a id="sym-1621682"></a>

## boost::beast::buffers_prefix_view::buffer_bytes_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 132 · function

```
std::size_t boost::beast::buffers_prefix_view::buffer_bytes_impl() const
```

AST · строки 132–135

```
134 Возвращает size_
```

<a id="sym-1621683"></a>

## boost::beast::buffers_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 166 · function

```
buffers_prefix_view<BufferSequence> boost::beast::buffers_prefix(std::size_t size,BufferSequence const & buffers)
```

AST · строки 166–173

```
169 Операция — static_assert( net::is_const_buffer_sequence<BufferSequence>::value, "BufferSequence type requirements not met");
172 Возвращает buffers_prefix_view<BufferSequence>(size, buffers)
```

<a id="sym-1621684"></a>

## boost::beast::buffers_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_prefix.hpp, строка 187 · function

```
buffers_type<BufferSequence> boost::beast::buffers_front(BufferSequence const & buffers)
```

AST · строки 187–194

```
189 Объявляет — auto const first = net::buffer_sequence_begin(buffers);
191 Если (first == net::buffer_sequence_end(buffers))
192   Возвращает {}
193 Возвращает *first
```

<a id="sym-1621685"></a>

## boost::beast::buffers_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_range.hpp, строка 62 · function

```
__implementation_defined__ boost::beast::buffers_range(BufferSequence const & buffers)
```

AST · строки 62–69

```
64 Операция — static_assert( is_const_buffer_sequence<BufferSequence>::value, "BufferSequence type requirements not met");
67 Возвращает detail::buffers_range_adaptor< BufferSequence>(buffers)
```

<a id="sym-1621686"></a>

## boost::beast::buffers_range_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_range.hpp, строка 115 · function

```
__implementation_defined__ boost::beast::buffers_range_ref(BufferSequence const & buffers)
```

AST · строки 115–122

```
117 Операция — static_assert( is_const_buffer_sequence<BufferSequence>::value, "BufferSequence type requirements not met");
120 Возвращает detail::buffers_range_adaptor< BufferSequence const&>(buffers)
```

<a id="sym-1621687"></a>

## boost::beast::buffers_suffix::buffers_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_suffix.hpp, строка 63 · function

```
boost::beast::buffers_suffix::buffers_suffix(Deduced && other,std::size_t dist)
```

AST · строки 63–70

```
64 Инициализирует — : bs_(std::forward<Deduced>(other).bs_) , begin_(std::next( net::buffer_sequence_begin(bs_), dist)) , skip_(other.skip_)
69 Пустое тело функции.
```

<a id="sym-1621688"></a>

## boost::beast::buffers_suffix::buffers_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_suffix.hpp, строка 96 · prototype

```
boost::beast::buffers_suffix::buffers_suffix()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622306)

Комментарий исходника

```
Constructor
```

<a id="sym-1621689"></a>

## boost::beast::buffers_suffix::buffers_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_suffix.hpp, строка 99 · prototype

```
boost::beast::buffers_suffix::buffers_suffix(buffers_suffix const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622307)

Комментарий исходника

```
Copy Constructor
```

<a id="sym-1621690"></a>

## boost::beast::buffers_suffix::buffers_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_suffix.hpp, строка 107 · prototype

```
boost::beast::buffers_suffix::buffers_suffix(BufferSequence const & buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621691"></a>

## boost::beast::buffers_suffix::buffers_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_suffix.hpp, строка 118 · prototype

```
boost::beast::buffers_suffix::buffers_suffix(boost::in_place_init_t,Args &&...args)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622309)

<a id="sym-1621692"></a>

## boost::beast::buffers_suffix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_suffix.hpp, строка 121 · prototype

```
buffers_suffix & boost::beast::buffers_suffix::operator =(buffers_suffix const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622310)

Комментарий исходника

```
Copy Assignment
```

<a id="sym-1621693"></a>

## boost::beast::buffers_suffix::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_suffix.hpp, строка 125 · prototype

```
const_iterator boost::beast::buffers_suffix::begin() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622311)

<a id="sym-1621694"></a>

## boost::beast::buffers_suffix::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_suffix.hpp, строка 129 · prototype

```
const_iterator boost::beast::buffers_suffix::end() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622312)

<a id="sym-1621695"></a>

## boost::beast::buffers_suffix::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_suffix.hpp, строка 138 · prototype

```
void boost::beast::buffers_suffix::consume(std::size_t amount)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622313)

<a id="sym-1621696"></a>

## boost::beast::buffers_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/buffers_to_string.hpp, строка 46 · function

```
std::string boost::beast::buffers_to_string(ConstBufferSequence const & buffers)
```

AST · строки 46–57

```
48 Операция — static_assert( net::is_const_buffer_sequence<ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
51 Объявляет — std::string result;
52 Вызывает result.reserve(buffer_bytes(buffers))
53 Перебор — for(auto const buffer : buffers_range_ref(buffers))
54   Вызывает result.append(static_cast<char const*>( buffer.data()), buffer.size())
56 Возвращает result
```

<a id="sym-1621697"></a>

## boost::beast::detail::stable_base::destroy_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/async_base.hpp, строка 23 · function

```
void boost::beast::detail::stable_base::destroy_list(stable_base * & list)
```

AST · строки 23–31

```
25 Цикл с условием — while(list)
27   Объявляет — auto next = list->next_;
28   Вызывает list->destroy()
29   Записывает в list значение next
```

<a id="sym-1621698"></a>

## boost::beast::detail::stable_base::stable_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/async_base.hpp, строка 36 · prototype

```
boost::beast::detail::stable_base::stable_base()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621699"></a>

## boost::beast::detail::stable_base::~stable_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/async_base.hpp, строка 37 · prototype

```
boost::beast::detail::stable_base::~stable_base()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621700"></a>

## boost::beast::detail::stable_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/async_base.hpp, строка 39 · prototype

```
void boost::beast::detail::stable_base::destroy()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1621701"></a>

## boost::beast::detail::base64::get_alphabet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/base64.hpp, строка 25 · prototype

```
BOOST_BEAST_DECL char const * boost::beast::detail::base64::get_alphabet()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621702"></a>

## boost::beast::detail::base64::get_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/base64.hpp, строка 29 · prototype

```
BOOST_BEAST_DECL signed char const * boost::beast::detail::base64::get_inverse()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621703"></a>

## boost::beast::detail::base64::encoded_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/base64.hpp, строка 34 · function

```
BOOST_BEAST_DECL std::size_t  boost::beast::detail::base64::encoded_size(std::size_t n)
```

AST · строки 34–37

```
36 Возвращает 4 * ((n + 2) / 3)
```

<a id="sym-1621704"></a>

## boost::beast::detail::base64::decoded_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/base64.hpp, строка 42 · function

```
std::size_t  boost::beast::detail::base64::decoded_size(std::size_t n)
```

AST · строки 42–45

```
44 Возвращает n / 4 * 3
```

<a id="sym-1621705"></a>

## boost::beast::detail::base64::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/base64.hpp, строка 61 · prototype

```
BOOST_BEAST_DECL std::size_t boost::beast::detail::base64::encode(void * dest,void const * src,std::size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621706"></a>

## boost::beast::detail::base64::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/base64.hpp, строка 76 · prototype

```
BOOST_BEAST_DECL std::pair<std::size_t,std::size_t> boost::beast::detail::base64::decode(void * dest,char const * src,std::size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621707"></a>

## boost::beast::detail::base64::get_alphabet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/base64.ipp, строка 55 · function

```
char const * boost::beast::detail::base64::get_alphabet()
```

AST · строки 55–64

```
57 Объявляет — static char constexpr tab[] = { "ABCDEFGHIJKLMNOP" "QRSTUVWXYZabcdef" "ghijklmnopqrstuv" "wxyz0123456789+/" };
63 Возвращает &tab[0]
```

<a id="sym-1621708"></a>

## boost::beast::detail::base64::get_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/base64.ipp, строка 67 · function

```
signed char const * boost::beast::detail::base64::get_inverse()
```

AST · строки 67–88

```
69 Объявляет — static signed char constexpr tab[] = { -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 0-15 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 16-31 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 62, -1, -1, -1, 63, // 32-47 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, -1, -1, -1, -1, -1, -1, // 48-63 -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, // 64-79 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, -1, -1, -1, -1, -1, // 80-95 -1, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, // 96-111 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, -1, -1, -1, -1, -1, // 112-127 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 128-143 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 144-159 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 160-175 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 176-191 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 192-207 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 208-223 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 224-239 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1 // 240-255 };
87 Возвращает &tab[0]
```

<a id="sym-1621709"></a>

## boost::beast::detail::base64::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/base64.ipp, строка 103 · function

```
std::size_t boost::beast::detail::base64::encode(void * dest,void const * src,std::size_t len)
```

AST · строки 103–139

```
105 Объявляет — char* out = static_cast<char*>(dest);
106 Объявляет — char const* in = static_cast<char const*>(src);
107 Объявляет — auto const tab = base64::get_alphabet();
109 Цикл — for(auto n = len / 3; n--;)
111   Записывает в *out++ значение tab[ (in[0] & 0xfc) >> 2]
112   Записывает в *out++ значение tab[((in[0] & 0x03) << 4) + ((in[1] & 0xf0) >> 4)]
113   Записывает в *out++ значение tab[((in[2] & 0xc0) >> 6) + ((in[1] & 0x0f) << 2)]
114   Записывает в *out++ значение tab[ in[2] & 0x3f]
115   Обновляет in операцией += с 3
118 Выбор ветви — switch(len % 3)
120   Ветка 2
121     Записывает в *out++ значение tab[ (in[0] & 0xfc) >> 2]
122     Записывает в *out++ значение tab[((in[0] & 0x03) << 4) + ((in[1] & 0xf0) >> 4)]
123     Записывает в *out++ значение tab[ (in[1] & 0x0f) << 2]
124     Записывает в *out++ значение '='
125     Выходит из ближайшего цикла или switch — break;
127   Ветка 1
128     Записывает в *out++ значение tab[ (in[0] & 0xfc) >> 2]
129     Записывает в *out++ значение tab[((in[0] & 0x03) << 4)]
130     Записывает в *out++ значение '='
131     Записывает в *out++ значение '='
132     Выходит из ближайшего цикла или switch — break;
134   Ветка 0
135     Выходит из ближайшего цикла или switch — break;
138 Возвращает out - static_cast<char*>(dest)
```

<a id="sym-1621710"></a>

## boost::beast::detail::base64::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/base64.ipp, строка 153 · function

```
std::pair<std::size_t,std::size_t> boost::beast::detail::base64::decode(void * dest,char const * src,std::size_t len)
```

AST · строки 153–194

```
155 Объявляет — char* out = static_cast<char*>(dest);
156 Объявляет — auto in = reinterpret_cast<unsigned char const*>(src);
157 Объявляет — unsigned char c3[3], c4[4] = {0,0,0,0};
158 Объявляет — int i = 0;
159 Объявляет — int j = 0;
161 Объявляет — auto const inverse = base64::get_inverse();
163 Цикл с условием — while(len-- && *in != '=')
165   Объявляет — auto const v = inverse[*in];
166   Если (v == -1)
167     Выходит из ближайшего цикла или switch — break;
168   Операция — ++in
169   Записывает в c4[i] значение v
170   Если (++i == 4)
172     Записывает в c3[0] значение (c4[0] << 2) + ((c4[1] & 0x30) >> 4)
173     Записывает в c3[1] значение ((c4[1] & 0xf) << 4) + ((c4[2] & 0x3c) >> 2)
174     Записывает в c3[2] значение ((c4[2] & 0x3) << 6) + c4[3]
176     Цикл — for(i = 0; i < 3; i++)
177       Записывает в *out++ значение c3[i]
178     Записывает в i значение 0
182 Если (i)
184   Записывает в c3[0] значение ( c4[0] << 2) + ((c4[1] & 0x30) >> 4)
185   Записывает в c3[1] значение ((c4[1] & 0xf) << 4) + ((c4[2] & 0x3c) >> 2)
186   Записывает в c3[2] значение ((c4[2] & 0x3) << 6) + c4[3]
188   Цикл — for(j = 0; j < i - 1; j++)
189     Записывает в *out++ значение c3[j]
192 Возвращает {out - static_cast<char*>(dest), in - reinterpret_cast<unsigned char const*>(src)}
```

<a id="sym-1621711"></a>

## boost::beast::detail::bind_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_continuation.hpp, строка 100 · function

```
F && boost::beast::detail::bind_continuation(F && f)
```

AST · строки 100–103

```
102 Возвращает std::forward<F>(f)
```

<a id="sym-1621712"></a>

## boost::beast::detail::bind_wrapper::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 55 · function

```
boost::beast::detail::bind_wrapper::extract(Arg && arg,Vals && vals)
```

AST · строки 55–59

```
57 Вызывает boost::ignore_unused(vals)
58 Возвращает std::forward<Arg>(arg)
```

<a id="sym-1621713"></a>

## boost::beast::detail::bind_wrapper::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 69 · function

```
boost::beast::detail::bind_wrapper::extract(Arg &&,Vals && vals)
```

AST · строки 69–74

```
71 Возвращает detail::get<std::is_placeholder< typename std::decay<Arg>::type>::value - 1>( std::forward<Vals>(vals))
```

<a id="sym-1621714"></a>

## boost::beast::detail::bind_wrapper::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 86 · function

```
boost::beast::detail::bind_wrapper::extract(Arg &&,Vals && vals)
```

AST · строки 86–91

```
88 Возвращает detail::get<boost::is_placeholder< typename std::decay<Arg>::type>::value - 1>( std::forward<Vals>(vals))
```

<a id="sym-1621715"></a>

## boost::beast::detail::bind_wrapper::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 96 · function

```
void boost::beast::detail::bind_wrapper::invoke(Handler & h,ArgsTuple & args,tuple<> &&,mp11::index_sequence<S...>)
```

AST · строки 96–104

```
102 Вызывает boost::ignore_unused(args)
103 Вызывает h(detail::get<S>(std::move(args))...)
```

<a id="sym-1621716"></a>

## boost::beast::detail::bind_wrapper::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 112 · function

```
void boost::beast::detail::bind_wrapper::invoke(Handler & h,ArgsTuple & args,ValsTuple && vals,mp11::index_sequence<S...>)
```

AST · строки 112–122

```
118 Вызывает boost::ignore_unused(args)
119 Вызывает boost::ignore_unused(vals)
120 Вызывает h(extract(detail::get<S>(std::move(args)), std::forward<ValsTuple>(vals))...)
```

<a id="sym-1621717"></a>

## boost::beast::detail::bind_wrapper::bind_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 127 · prototype

```
boost::beast::detail::bind_wrapper::bind_wrapper(bind_wrapper &&)
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621718"></a>

## boost::beast::detail::bind_wrapper::bind_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 128 · prototype

```
boost::beast::detail::bind_wrapper::bind_wrapper(bind_wrapper const &)
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621719"></a>

## boost::beast::detail::bind_wrapper::bind_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 134 · function

```
boost::beast::detail::bind_wrapper::bind_wrapper(DeducedHandler && handler,Args_ &&...args)
```

AST · строки 134–140

```
137 Инициализирует — : h_(std::forward<DeducedHandler>(handler)) , args_(std::forward<Args_>(args)...)
139 Пустое тело функции.
```

<a id="sym-1621720"></a>

## boost::beast::detail::bind_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 144 · function

```
void boost::beast::detail::bind_wrapper::operator ()(Values &&...values)
```

AST · строки 144–150

```
146 Вызывает invoke(h_, args_, tuple<Values&&...>( std::forward<Values>(values)...), mp11::index_sequence_for<Args...>())
```

<a id="sym-1621721"></a>

## boost::beast::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 155 · function

```
bool boost::beast::detail::asio_handler_is_continuation(bind_wrapper * op)
```

AST · строки 155–161

```
158 Объявляет — using boost::asio::asio_handler_is_continuation;
159 Возвращает asio_handler_is_continuation( std::addressof(op->h_))
```

<a id="sym-1621722"></a>

## boost::beast::detail::bind_front_wrapper::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 188 · function

```
void boost::beast::detail::bind_front_wrapper::invoke(std::false_type,mp11::index_sequence<I...>,Ts &&...ts)
```

AST · строки 188–195

```
193 Вызывает h_( detail::get<I>(std::move(args_))..., std::forward<Ts>(ts)...)
```

<a id="sym-1621723"></a>

## boost::beast::detail::bind_front_wrapper::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 199 · function

```
void boost::beast::detail::bind_front_wrapper::invoke(std::true_type,mp11::index_sequence<I...>,Ts &&...ts)
```

AST · строки 199–207

```
204 Вызывает std::mem_fn(h_)( detail::get<I>(std::move(args_))..., std::forward<Ts>(ts)...)
```

<a id="sym-1621724"></a>

## boost::beast::detail::bind_front_wrapper::bind_front_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 212 · prototype

```
boost::beast::detail::bind_front_wrapper::bind_front_wrapper(bind_front_wrapper &&)
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621725"></a>

## boost::beast::detail::bind_front_wrapper::bind_front_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 213 · prototype

```
boost::beast::detail::bind_front_wrapper::bind_front_wrapper(bind_front_wrapper const &)
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621726"></a>

## boost::beast::detail::bind_front_wrapper::bind_front_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 216 · function

```
boost::beast::detail::bind_front_wrapper::bind_front_wrapper(Handler_ && handler,Args_ &&...args)
```

AST · строки 216–222

```
219 Инициализирует — : h_(std::forward<Handler_>(handler)) , args_(std::forward<Args_>(args)...)
221 Пустое тело функции.
```

<a id="sym-1621727"></a>

## boost::beast::detail::bind_front_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 225 · function

```
void boost::beast::detail::bind_front_wrapper::operator ()(Ts &&...ts)
```

AST · строки 225–231

```
227 Вызывает invoke( std::is_member_function_pointer<Handler>{}, mp11::index_sequence_for<Args...>{}, std::forward<Ts>(ts)...)
```

<a id="sym-1621728"></a>

## boost::beast::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 236 · function

```
bool boost::beast::detail::asio_handler_is_continuation(bind_front_wrapper * op)
```

AST · строки 236–242

```
239 Объявляет — using boost::asio::asio_handler_is_continuation;
240 Возвращает asio_handler_is_continuation( std::addressof(op->h_))
```

<a id="sym-1621729"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 260 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const beast::detail::bind_wrapper<Handler,Args...> & h)
```

AST · строки 260–264

```
263 Возвращает Associator<Handler, DefaultCandidate>::get(h.h_)
```

<a id="sym-1621730"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 266 · function

```
auto boost::asio::associator::get(const beast::detail::bind_wrapper<Handler,Args...> & h,const DefaultCandidate & c)
```

AST · строки 266–271

```
270 Возвращает Associator<Handler, DefaultCandidate>::get(h.h_, c)
```

<a id="sym-1621731"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 280 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const beast::detail::bind_front_wrapper<Handler,Args...> & h)
```

AST · строки 280–284

```
283 Возвращает Associator<Handler, DefaultCandidate>::get(h.h_)
```

<a id="sym-1621732"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 286 · function

```
auto boost::asio::associator::get(const beast::detail::bind_front_wrapper<Handler,Args...> & h,const DefaultCandidate & c)
```

AST · строки 286–291

```
290 Возвращает Associator<Handler, DefaultCandidate>::get(h.h_, c)
```

<a id="sym-1621733"></a>

## std::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 310 · prototype

```
void std::bind(boost::beast::detail::bind_wrapper<Handler,Args...>,...)
```

Явное объявление · строки 310–310

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621734"></a>

## std::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/bind_handler.hpp, строка 315 · prototype

```
void std::bind(boost::beast::detail::bind_front_wrapper<Handler,Args...>,...)
```

Явное объявление · строки 315–315

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621735"></a>

## boost::beast::detail::dynamic_buffer_prepare_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffer.hpp, строка 26 · function

```
boost::optional<typename DynamicBuffer::mutable_buffers_type> boost::beast::detail::dynamic_buffer_prepare_noexcept(DynamicBuffer & buffer,std::size_t size,error_code & ec,ErrorValue ev)
```

AST · строки 26–45

```
34 Если (buffer.max_size() - buffer.size() < size)
37   Вызывает BOOST_BEAST_ASSIGN_EC(ec, ev)
38   Возвращает boost::none
40 Объявляет — boost::optional<typename DynamicBuffer::mutable_buffers_type> result;
42 Вызывает result.emplace(buffer.prepare(size))
43 Записывает в ec значение {}
44 Возвращает result
```

<a id="sym-1621736"></a>

## boost::beast::detail::dynamic_buffer_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffer.hpp, строка 51 · function

```
boost::optional<typename DynamicBuffer::mutable_buffers_type> boost::beast::detail::dynamic_buffer_prepare(DynamicBuffer & buffer,std::size_t size,error_code & ec,ErrorValue ev)
```

AST · строки 51–78

```
59 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
60   Защищённый блок — try
62     Объявляет — boost::optional<typename DynamicBuffer::mutable_buffers_type> result;
64     Вызывает result.emplace(buffer.prepare(size))
65     Записывает в ec значение {}
66     Возвращает result
68     Обработчик исключения — catch(std::length_error const&)
70       Вызывает BOOST_BEAST_ASSIGN_EC(ec, ev)
72   Возвращает boost::none
74   Ветка препроцессора — #else
75     Возвращает dynamic_buffer_prepare_noexcept( buffer, size, ec, ev)
```

<a id="sym-1621737"></a>

## boost::beast::detail::buffer_bytes_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffer_traits.hpp, строка 52 · function

```
std::size_t boost::beast::detail::buffer_bytes_impl::operator ()(net::const_buffer b) const
```

AST · строки 52–55

```
54 Возвращает net::const_buffer(b).size()
```

<a id="sym-1621738"></a>

## boost::beast::detail::buffer_bytes_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffer_traits.hpp, строка 58 · function

```
std::size_t boost::beast::detail::buffer_bytes_impl::operator ()(net::mutable_buffer b) const
```

AST · строки 58–61

```
60 Возвращает net::mutable_buffer(b).size()
```

<a id="sym-1621739"></a>

## boost::beast::detail::buffer_bytes_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffer_traits.hpp, строка 68 · function

```
std::size_t boost::beast::detail::buffer_bytes_impl::operator ()(B const & b) const
```

AST · строки 68–72

```
70 Объявляет — using net::buffer_size;
71 Возвращает buffer_size(b)
```

<a id="sym-1621740"></a>

## boost::beast::detail::buffers_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffer_traits.hpp, строка 81 · function

```
bool boost::beast::detail::buffers_empty(ConstBufferSequence const & buffers)
```

AST · строки 81–92

```
83 Объявляет — auto it = net::buffer_sequence_begin(buffers);
84 Объявляет — auto end = net::buffer_sequence_end(buffers);
85 Цикл с условием — while(it != end)
87   Если (net::const_buffer(*it).size() > 0)
88     Возвращает false
89   Операция — ++it
91 Возвращает true
```

<a id="sym-1621741"></a>

## boost::beast::detail::buffers_pair::buffers_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_pair.hpp, строка 41 · prototype

```
boost::beast::detail::buffers_pair::buffers_pair()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621742"></a>

## boost::beast::detail::buffers_pair::buffers_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_pair.hpp, строка 44 · function

```
boost::beast::detail::buffers_pair::buffers_pair(buffers_pair const & other)
```

AST · строки 44–48

```
45 Инициализирует — : buffers_pair( *other.begin(), *(other.begin() + 1))
47 Пустое тело функции.
```

<a id="sym-1621743"></a>

## boost::beast::detail::buffers_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_pair.hpp, строка 51 · function

```
buffers_pair & boost::beast::detail::buffers_pair::operator =(buffers_pair const & other)
```

AST · строки 51–56

```
53 Записывает в b_[0] значение *other.begin()
54 Записывает в b_[1] значение *(other.begin() + 1)
55 Возвращает *this
```

<a id="sym-1621744"></a>

## boost::beast::detail::buffers_pair::buffers_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_pair.hpp, строка 58 · prototype

```
boost::beast::detail::buffers_pair::buffers_pair(buffers_pair const & other)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621742)

<a id="sym-1621745"></a>

## boost::beast::detail::buffers_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_pair.hpp, строка 59 · prototype

```
buffers_pair & boost::beast::detail::buffers_pair::operator =(buffers_pair const & other)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621743)

<a id="sym-1621746"></a>

## boost::beast::detail::buffers_pair::buffers_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_pair.hpp, строка 66 · function

```
boost::beast::detail::buffers_pair::buffers_pair(buffers_pair<true> const & other)
```

AST · строки 66–70

```
67 Инициализирует — : buffers_pair( *other.begin(), *(other.begin() + 1))
69 Пустое тело функции.
```

<a id="sym-1621747"></a>

## boost::beast::detail::buffers_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_pair.hpp, строка 77 · function

```
buffers_pair & boost::beast::detail::buffers_pair::operator =(buffers_pair<true> const & other)
```

AST · строки 77–82

```
79 Записывает в b_[0] значение *other.begin()
80 Записывает в b_[1] значение *(other.begin() + 1)
81 Возвращает *this
```

<a id="sym-1621748"></a>

## boost::beast::detail::buffers_pair::buffers_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_pair.hpp, строка 84 · function

```
boost::beast::detail::buffers_pair::buffers_pair(value_type b0,value_type b1)
```

AST · строки 84–87

```
85 Инициализирует — : b_{b0, b1}
86 Пустое тело функции.
```

<a id="sym-1621749"></a>

## boost::beast::detail::buffers_pair::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_pair.hpp, строка 90 · function

```
const_iterator boost::beast::detail::buffers_pair::begin() const
```

AST · строки 90–93

```
92 Возвращает &b_[0]
```

<a id="sym-1621750"></a>

## boost::beast::detail::buffers_pair::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_pair.hpp, строка 96 · function

```
const_iterator boost::beast::detail::buffers_pair::end() const
```

AST · строки 96–101

```
98 Если (b_[1].size() > 0)
99   Возвращает &b_[2]
100 Возвращает &b_[1]
```

<a id="sym-1621751"></a>

## boost::beast::detail::buffers_range_adaptor::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 42 · function

```
boost::beast::detail::buffers_range_adaptor::const_iterator::const_iterator(iter_type const & it)
```

AST · строки 42–45

```
43 Инициализирует — : it_(it)
44 Пустое тело функции.
```

<a id="sym-1621752"></a>

## boost::beast::detail::buffers_range_adaptor::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 56 · prototype

```
boost::beast::detail::buffers_range_adaptor::const_iterator::const_iterator()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621753"></a>

## boost::beast::detail::buffers_range_adaptor::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 59 · function

```
bool boost::beast::detail::buffers_range_adaptor::const_iterator::operator ==(const_iterator const & other) const
```

Результат определяет оператор == для левого операнда it_ и правого операнда other.it_.

AST · строки 59–62

```
61 Возвращает it_ == other.it_
```

<a id="sym-1621754"></a>

## boost::beast::detail::buffers_range_adaptor::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 65 · function

```
bool boost::beast::detail::buffers_range_adaptor::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 65–68

```
67 Возвращает !(*this == other)
```

<a id="sym-1621755"></a>

## boost::beast::detail::buffers_range_adaptor::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 71 · function

```
reference boost::beast::detail::buffers_range_adaptor::const_iterator::operator *() const
```

AST · строки 71–74

```
73 Возвращает *it_
```

<a id="sym-1621756"></a>

## boost::beast::detail::buffers_range_adaptor::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 77 · prototype

```
pointer boost::beast::detail::buffers_range_adaptor::const_iterator::operator ->() const
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1621757"></a>

## boost::beast::detail::buffers_range_adaptor::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 80 · function

```
const_iterator & boost::beast::detail::buffers_range_adaptor::const_iterator::operator ++()
```

AST · строки 80–84

```
82 Операция — ++it_
83 Возвращает *this
```

<a id="sym-1621758"></a>

## boost::beast::detail::buffers_range_adaptor::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 87 · function

```
const_iterator boost::beast::detail::buffers_range_adaptor::const_iterator::operator ++(int)
```

AST · строки 87–92

```
89 Объявляет — auto temp = *this;
90 Операция — ++(*this)
91 Возвращает temp
```

<a id="sym-1621759"></a>

## boost::beast::detail::buffers_range_adaptor::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 95 · function

```
const_iterator & boost::beast::detail::buffers_range_adaptor::const_iterator::operator --()
```

AST · строки 95–99

```
97 Операция — --it_
98 Возвращает *this
```

<a id="sym-1621760"></a>

## boost::beast::detail::buffers_range_adaptor::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 102 · function

```
const_iterator boost::beast::detail::buffers_range_adaptor::const_iterator::operator --(int)
```

AST · строки 102–107

```
104 Объявляет — auto temp = *this;
105 Операция — --(*this)
106 Возвращает temp
```

<a id="sym-1621761"></a>

## boost::beast::detail::buffers_range_adaptor::buffers_range_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 111 · function

```
boost::beast::detail::buffers_range_adaptor::buffers_range_adaptor(BufferSequence const & b)
```

AST · строки 111–114

```
112 Инициализирует — : b_(b)
113 Пустое тело функции.
```

<a id="sym-1621762"></a>

## boost::beast::detail::buffers_range_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 117 · function

```
const_iterator boost::beast::detail::buffers_range_adaptor::begin() const
```

AST · строки 117–120

```
119 Возвращает {net::buffer_sequence_begin(b_)}
```

<a id="sym-1621763"></a>

## boost::beast::detail::buffers_range_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_range_adaptor.hpp, строка 123 · function

```
const_iterator boost::beast::detail::buffers_range_adaptor::end() const
```

AST · строки 123–126

```
125 Возвращает {net::buffer_sequence_end(b_)}
```

<a id="sym-1621764"></a>

## boost::beast::detail::buffers_ref::buffers_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_ref.hpp, строка 34 · prototype

```
boost::beast::detail::buffers_ref::buffers_ref(buffers_ref const &)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621765"></a>

## boost::beast::detail::buffers_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_ref.hpp, строка 35 · prototype

```
buffers_ref & boost::beast::detail::buffers_ref::operator =(buffers_ref const &)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1621766"></a>

## boost::beast::detail::buffers_ref::buffers_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_ref.hpp, строка 38 · function

```
boost::beast::detail::buffers_ref::buffers_ref(BufferSequence const & buffers)
```

AST · строки 38–41

```
39 Инициализирует — : buffers_(std::addressof(buffers))
40 Пустое тело функции.
```

<a id="sym-1621767"></a>

## boost::beast::detail::buffers_ref::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_ref.hpp, строка 44 · function

```
const_iterator boost::beast::detail::buffers_ref::begin() const
```

Возвращает результат net::buffer_sequence_begin с аргументами *buffers_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает net::buffer_sequence_begin(*buffers_)
```

<a id="sym-1621768"></a>

## boost::beast::detail::buffers_ref::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_ref.hpp, строка 50 · function

```
const_iterator boost::beast::detail::buffers_ref::end() const
```

Возвращает результат net::buffer_sequence_end с аргументами *buffers_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает net::buffer_sequence_end(*buffers_)
```

<a id="sym-1621769"></a>

## boost::beast::detail::make_buffers_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/buffers_ref.hpp, строка 59 · function

```
buffers_ref<BufferSequence> boost::beast::detail::make_buffers_ref(BufferSequence const & buffers)
```

AST · строки 59–65

```
61 Операция — static_assert( is_const_buffer_sequence<BufferSequence>::value, "BufferSequence type requirements not met");
64 Возвращает buffers_ref<BufferSequence>(buffers)
```

<a id="sym-1621770"></a>

## boost::beast::detail::chacha::generate_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/chacha.hpp, строка 51 · function

```
void boost::beast::detail::chacha::generate_block()
```

AST · строки 51–68

```
53 Объявляет — std::uint32_t constexpr constants[4] = { 0x61707865, 0x3320646e, 0x79622d32, 0x6b206574 };
55 Объявляет — std::uint32_t input[16];
56 Цикл — for (int i = 0; i < 4; ++i)
57   Записывает в input[i] значение constants[i]
58 Цикл — for (int i = 0; i < 8; ++i)
59   Записывает в input[4 + i] значение keysetup_[i]
60 Записывает в input[12] значение (ctr_ / 16) & 0xffffffffu
61 Записывает в input[13] значение (ctr_ / 16) >> 32
62 Записывает в input[14] значение input[15] = 0xdeadbeef
63 Цикл — for (int i = 0; i < 16; ++i)
64   Записывает в block_[i] значение input[i]
65 Вызывает chacha_core()
66 Цикл — for (int i = 0; i < 16; ++i)
67   Обновляет block_[i] операцией += с input[i]
```

<a id="sym-1621771"></a>

## boost::beast::detail::chacha::chacha_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/chacha.hpp, строка 70 · function

```
void boost::beast::detail::chacha::chacha_core()
```

AST · строки 70–94

```
72 Операция — #define BOOST_BEAST_CHACHA_ROTL32(x, n) (((x) << (n)) | ((x) >> (32 - (n))))
74 Операция — #define BOOST_BEAST_CHACHA_QUARTERROUND(x, a, b, c, d) \ x[a] = x[a] + x[b]; x[d] ^= x[a]; x[d] = BOOST_BEAST_CHACHA_ROTL32(x[d], 16); \ x[c] = x[c] + x[d]; x[b] ^= x[c]; x[b] = BOOST_BEAST_CHACHA_ROTL32(x[b], 12); \ x[a] = x[a] + x[b]; x[d] ^= x[a]; x[d] = BOOST_BEAST_CHACHA_ROTL32(x[d], 8); \ x[c] = x[c] + x[d]; x[b] ^= x[c]; x[b] = BOOST_BEAST_CHACHA_ROTL32(x[b], 7)
80 Цикл — for (unsigned i = 0; i < R; i += 2)
82   Вызывает BOOST_BEAST_CHACHA_QUARTERROUND(block_, 0, 4, 8, 12)
83   Вызывает BOOST_BEAST_CHACHA_QUARTERROUND(block_, 1, 5, 9, 13)
84   Вызывает BOOST_BEAST_CHACHA_QUARTERROUND(block_, 2, 6, 10, 14)
85   Вызывает BOOST_BEAST_CHACHA_QUARTERROUND(block_, 3, 7, 11, 15)
86   Вызывает BOOST_BEAST_CHACHA_QUARTERROUND(block_, 0, 5, 10, 15)
87   Вызывает BOOST_BEAST_CHACHA_QUARTERROUND(block_, 1, 6, 11, 12)
88   Вызывает BOOST_BEAST_CHACHA_QUARTERROUND(block_, 2, 7, 8, 13)
89   Вызывает BOOST_BEAST_CHACHA_QUARTERROUND(block_, 3, 4, 9, 14)
92 Операция — #undef BOOST_BEAST_CHACHA_QUARTERROUND
93 Операция — #undef BOOST_BEAST_CHACHA_ROTL32
```

<a id="sym-1621772"></a>

## boost::beast::detail::chacha::chacha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/chacha.hpp, строка 101 · function

```
boost::beast::detail::chacha::chacha(std::uint32_t const * v,std::uint64_t stream)
```

AST · строки 101–107

```
103 Цикл — for (int i = 0; i < 6; ++i)
104   Записывает в keysetup_[i] значение v[i]
105 Записывает в keysetup_[6] значение v[6] + (stream & 0xffffffff)
106 Записывает в keysetup_[7] значение v[7] + ((stream >> 32) & 0xffffffff)
```

<a id="sym-1621773"></a>

## boost::beast::detail::chacha::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/chacha.hpp, строка 110 · function

```
std::uint32_t boost::beast::detail::chacha::operator ()()
```

AST · строки 110–119

```
112 Если (idx_ == 16)
114   Записывает в idx_ значение 0
115   Операция — ++ctr_
116   Вызывает generate_block()
118 Возвращает block_[idx_++]
```

<a id="sym-1621774"></a>

## boost::beast::detail::char_buffer::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/char_buffer.hpp, строка 26 · function

```
bool boost::beast::detail::char_buffer::try_push_back(char c)
```

AST · строки 26–32

```
28 Если (size_ == N)
29   Возвращает false
30 Записывает в buf_[size_++] значение c
31 Возвращает true
```

<a id="sym-1621775"></a>

## boost::beast::detail::char_buffer::try_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/char_buffer.hpp, строка 34 · function

```
bool boost::beast::detail::char_buffer::try_append(char const * first,char const * last)
```

AST · строки 34–42

```
36 Объявляет — std::size_t const n = last - first;
37 Если (n > N - size_)
38   Возвращает false
39 Вызывает std::memmove(&buf_[size_], first, n)
40 Обновляет size_ операцией += с n
41 Возвращает true
```

<a id="sym-1621776"></a>

## boost::beast::detail::char_buffer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/char_buffer.hpp, строка 44 · function

```
void boost::beast::detail::char_buffer::clear()
```

Выполняет присваивание size_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в size_ значение 0
```

<a id="sym-1621777"></a>

## boost::beast::detail::char_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/char_buffer.hpp, строка 49 · function

```
char * boost::beast::detail::char_buffer::data()
```

AST · строки 49–52

```
51 Возвращает buf_
```

<a id="sym-1621778"></a>

## boost::beast::detail::char_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/char_buffer.hpp, строка 54 · function

```
char const * boost::beast::detail::char_buffer::data() const
```

AST · строки 54–57

```
56 Возвращает buf_
```

<a id="sym-1621779"></a>

## boost::beast::detail::char_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/char_buffer.hpp, строка 59 · function

```
std::size_t boost::beast::detail::char_buffer::size() const
```

AST · строки 59–62

```
61 Возвращает size_
```

<a id="sym-1621780"></a>

## boost::beast::detail::char_buffer::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/char_buffer.hpp, строка 64 · function

```
bool boost::beast::detail::char_buffer::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 64–67

```
66 Возвращает size_ == 0
```

<a id="sym-1621781"></a>

## boost::beast::detail::clamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/clamp.hpp, строка 23 · function

```
std::size_t boost::beast::detail::clamp(UInt x)
```

AST · строки 23–28

```
25 Если (x >= (std::numeric_limits<std::size_t>::max)())
26   Возвращает (std::numeric_limits<std::size_t>::max)()
27 Возвращает static_cast<std::size_t>(x)
```

<a id="sym-1621782"></a>

## boost::beast::detail::clamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/clamp.hpp, строка 32 · function

```
std::size_t boost::beast::detail::clamp(UInt x,std::size_t limit)
```

AST · строки 32–37

```
34 Если (x >= limit)
35   Возвращает limit
36 Возвращает static_cast<std::size_t>(x)
```

<a id="sym-1621783"></a>

## boost::beast::detail::sum_exceeds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/clamp.hpp, строка 44 · function

```
bool boost::beast::detail::sum_exceeds(U1 x,U2 y,U3 z)
```

AST · строки 44–51

```
46 Операция — static_assert( std::is_unsigned<U1>::value && std::is_unsigned<U2>::value && std::is_unsigned<U3>::value, "");
50 Возвращает y > z || x > z - y
```

<a id="sym-1621784"></a>

## boost::beast::detail::cpuid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/cpu_info.hpp, строка 40 · function

```
void boost::beast::detail::cpuid(std::uint32_t id,std::uint32_t & eax,std::uint32_t & ebx,std::uint32_t & ecx,std::uint32_t & edx)
```

AST · строки 40–57

```
47 Ветка препроцессора — #ifdef BOOST_MSVC
48   Объявляет — int regs[4];
49   Вызывает __cpuid(regs, id)
50   Записывает в eax значение regs[0]
51   Записывает в ebx значение regs[1]
52   Записывает в ecx значение regs[2]
53   Записывает в edx значение regs[3]
54   Ветка препроцессора — #else
55     Вызывает __get_cpuid(id, &eax, &ebx, &ecx, &edx)
```

<a id="sym-1621785"></a>

## boost::beast::detail::cpu_info::cpu_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/cpu_info.hpp, строка 63 · prototype

```
boost::beast::detail::cpu_info::cpu_info()
```

[Разбор связанной реализации](symbols-1622.md#sym-1621786)

<a id="sym-1621786"></a>

## boost::beast::detail::cpu_info::cpu_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/cpu_info.hpp, строка 68 · function

```
boost::beast::detail::cpu_info::cpu_info()
```

AST · строки 68–83

```
70 Объявляет — constexpr std::uint32_t SSE42 = 1 << 20;
72 Объявляет — std::uint32_t eax = 0;
73 Объявляет — std::uint32_t ebx = 0;
74 Объявляет — std::uint32_t ecx = 0;
75 Объявляет — std::uint32_t edx = 0;
77 Вызывает cpuid(0, eax, ebx, ecx, edx)
78 Если (eax >= 1)
80   Вызывает cpuid(1, eax, ebx, ecx, edx)
81   Записывает в sse42 значение (ecx & SSE42) != 0
```

<a id="sym-1621787"></a>

## boost::beast::detail::get_cpu_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/cpu_info.hpp, строка 87 · function

```
cpu_info const & boost::beast::detail::get_cpu_info()
```

AST · строки 87–91

```
89 Объявляет — static cpu_info const ci;
90 Возвращает ci
```

<a id="sym-1621788"></a>

## boost::beast::detail::filtering_cancellation_slot::filtering_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/filtering_cancellation_slot.hpp, строка 22 · function

```
boost::beast::detail::filtering_cancellation_slot::filtering_cancellation_slot(net::cancellation_type type,Args &&...args)
```

AST · строки 22–23

```
23 Инициализирует — : CancellationSlot(std::forward<Args>(args)...), type(type)
23 Пустое тело функции.
```

<a id="sym-1621789"></a>

## boost::beast::detail::filtering_cancellation_slot::handler_wrapper::handler_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/filtering_cancellation_slot.hpp, строка 36 · function

```
boost::beast::detail::filtering_cancellation_slot::handler_wrapper::handler_wrapper(net::cancellation_type type,Args &&...args)
```

AST · строки 36–38

```
37 Инициализирует — : handler(std::forward<Args>(args)...), type(type)
38 Пустое тело функции.
```

<a id="sym-1621790"></a>

## boost::beast::detail::filtering_cancellation_slot::handler_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/filtering_cancellation_slot.hpp, строка 40 · function

```
void boost::beast::detail::filtering_cancellation_slot::handler_wrapper::operator ()(net::cancellation_type tp)
```

AST · строки 40–44

```
42 Если ((tp & type) != net::cancellation_type::none)
43   Вызывает handler(tp)
```

<a id="sym-1621791"></a>

## boost::beast::detail::filtering_cancellation_slot::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/filtering_cancellation_slot.hpp, строка 48 · function

```
CancellationHandler & boost::beast::detail::filtering_cancellation_slot::emplace(Args &&...args)
```

Границы Ctags · строки 48–52

```
50 Возвращает CancellationSlot::template emplace<handler_wrapper<CancellationHandler>>( type, std::forward<Args>(args)...).handler
```

<a id="sym-1621792"></a>

## boost::beast::detail::filtering_cancellation_slot::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/filtering_cancellation_slot.hpp, строка 55 · function

```
CancellationHandler & boost::beast::detail::filtering_cancellation_slot::assign(CancellationHandler && ch)
```

Границы Ctags · строки 55–59

```
57 Возвращает CancellationSlot::template emplace<handler_wrapper<CancellationHandler>>( type, std::forward<CancellationHandler>(ch)).handler
```

<a id="sym-1621793"></a>

## boost::beast::detail::flat_stream_base::flatten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/flat_stream.hpp, строка 41 · function

```
flatten_result boost::beast::detail::flat_stream_base::flatten(BufferSequence const & buffers,std::size_t limit)
```

AST · строки 41–66

```
44 Объявляет — flatten_result result{0, false};
45 Объявляет — auto first = net::buffer_sequence_begin(buffers);
46 Объявляет — auto last = net::buffer_sequence_end(buffers);
47 Если (first != last)
49   Записывает в result.size значение buffer_bytes(*first)
50   Если (result.size < limit)
52     Объявляет — auto it = first;
53     Объявляет — auto prev = first;
54     Цикл с условием — while(++it != last)
56       Объявляет — auto const n = buffer_bytes(*it);
57       Если (result.size + n > limit)
58         Выходит из ближайшего цикла или switch — break;
59       Обновляет result.size операцией += с n
60       Записывает в prev значение it
62     Записывает в result.flatten значение prev != first
65 Возвращает result
```

<a id="sym-1621794"></a>

## boost::beast::detail::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/get_io_context.hpp, строка 31 · function

```
net::io_context * boost::beast::detail::get_io_context(net::io_context & ioc)
```

Возвращает результат std::addressof с аргументами ioc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает std::addressof(ioc)
```

<a id="sym-1621795"></a>

## boost::beast::detail::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/get_io_context.hpp, строка 38 · function

```
net::io_context * boost::beast::detail::get_io_context(net::io_context::executor_type const & ex)
```

AST · строки 38–41

```
40 Возвращает std::addressof(net::query(ex, net::execution::context))
```

<a id="sym-1621796"></a>

## boost::beast::detail::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/get_io_context.hpp, строка 45 · function

```
net::io_context * boost::beast::detail::get_io_context(net::strand<net::io_context::executor_type> const & ex)
```

AST · строки 45–49

```
48 Возвращает get_io_context(ex.get_inner_executor())
```

<a id="sym-1621797"></a>

## boost::beast::detail::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/get_io_context.hpp, строка 53 · function

```
net::io_context * boost::beast::detail::get_io_context(net::strand<Executor> const & ex)
```

AST · строки 53–56

```
55 Возвращает get_io_context(ex.get_inner_executor())
```

<a id="sym-1621798"></a>

## boost::beast::detail::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/get_io_context.hpp, строка 63 · function

```
net::io_context * boost::beast::detail::get_io_context(T const & ex)
```

AST · строки 63–70

```
65 Объявляет — auto p = ex.template target<typename net::io_context::executor_type>();
67 Если (! p)
68   Возвращает nullptr
69 Возвращает get_io_context(*p)
```

<a id="sym-1621799"></a>

## boost::beast::detail::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/get_io_context.hpp, строка 74 · function

```
net::io_context * boost::beast::detail::get_io_context(...)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 74–77

```
76 Возвращает nullptr
```

<a id="sym-1621800"></a>

## boost::beast::detail::get_io_context_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/get_io_context.hpp, строка 83 · function

```
net::io_context * boost::beast::detail::get_io_context_impl(T & t,std::true_type)
```

AST · строки 83–87

```
85 Возвращает get_io_context( t.get_executor())
```

<a id="sym-1621801"></a>

## boost::beast::detail::get_io_context_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/get_io_context.hpp, строка 91 · function

```
net::io_context * boost::beast::detail::get_io_context_impl(T const &,std::false_type)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 91–94

```
93 Возвращает nullptr
```

<a id="sym-1621802"></a>

## boost::beast::detail::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/get_io_context.hpp, строка 99 · function

```
net::io_context * boost::beast::detail::get_io_context(T & t)
```

Возвращает результат get_io_context_impl с аргументами t, has_get_executor<T>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–103

```
101 Возвращает get_io_context_impl(t, has_get_executor<T>{})
```

<a id="sym-1621803"></a>

## boost::beast::detail::dynamic_read_ops::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/read.hpp, строка 51 · prototype

```
boost::beast::detail::dynamic_read_ops::read_op::read_op(read_op &&)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621804"></a>

## boost::beast::detail::dynamic_read_ops::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/read.hpp, строка 54 · function

```
boost::beast::detail::dynamic_read_ops::read_op::read_op(Handler_ && h,Stream & s,DynamicBuffer & b,Condition_ && cond)
```

AST · строки 54–68

```
59 Инициализирует — : async_base<Handler, beast::executor_type<Stream>>( std::forward<Handler_>(h), s.get_executor()) , s_(s) , b_(b) , cond_(std::forward<Condition_>(cond))
67 Вызывает (*this)({}, 0, false)
```

<a id="sym-1621805"></a>

## boost::beast::detail::dynamic_read_ops::read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/read.hpp, строка 71 · function

```
void boost::beast::detail::dynamic_read_ops::read_op::operator ()(error_code ec,std::size_t bytes_transferred,bool cont=true)
```

AST с фрагментами · строки 71–102

```
76 Объявляет — std::size_t max_prepare;
77 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
```

<a id="sym-1621806"></a>

## boost::beast::detail::dynamic_read_ops::run_read_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/read.hpp, строка 115 · function

```
executor_type boost::beast::detail::dynamic_read_ops::run_read_op::get_executor() const
```

Возвращает результат stream->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает stream->get_executor()
```

<a id="sym-1621807"></a>

## boost::beast::detail::dynamic_read_ops::run_read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/read.hpp, строка 125 · function

```
void boost::beast::detail::dynamic_read_ops::run_read_op::operator ()(ReadHandler && h,DynamicBuffer * b,Condition && c)
```

AST · строки 125–148

```
134 Операция — static_assert( beast::detail::is_invocable<ReadHandler, void(error_code, std::size_t)>::value, "ReadHandler type requirements not met");
139 Вызывает read_op< AsyncReadStream, DynamicBuffer, typename std::decay<Condition>::type, typename std::decay<ReadHandler>::type>( std::forward<ReadHandler>(h), *stream, *b, std::forward<Condition>(c))
```

<a id="sym-1621808"></a>

## boost::beast::detail::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/read.hpp, строка 162 · function

```
std::size_t boost::beast::detail::read(SyncReadStream & stream,DynamicBuffer & buffer,CompletionCondition cond)
```

AST · строки 162–182

```
167 Операция — static_assert(is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
169 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
172 Операция — static_assert( detail::is_invocable<CompletionCondition, void(error_code&, std::size_t, DynamicBuffer&)>::value, "CompletionCondition type requirements not met");
176 Объявляет — error_code ec;
177 Объявляет — auto const bytes_transferred = detail::read( stream, buffer, std::move(cond), ec);
179 Если (ec)
180   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
181 Возвращает bytes_transferred
```

<a id="sym-1621809"></a>

## boost::beast::detail::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/read.hpp, строка 190 · function

```
std::size_t boost::beast::detail::read(SyncReadStream & stream,DynamicBuffer & buffer,CompletionCondition cond,error_code & ec)
```

AST · строки 190–219

```
196 Операция — static_assert(is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
198 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
201 Операция — static_assert( detail::is_invocable<CompletionCondition, void(error_code&, std::size_t, DynamicBuffer&)>::value, "CompletionCondition type requirements not met");
205 Записывает в ec значение {}
206 Объявляет — std::size_t total = 0;
207 Объявляет — std::size_t max_prepare;
208 Цикл — for(;;)
210   Записывает в max_prepare значение beast::read_size(buffer, cond(ec, total, buffer))
211   Если (max_prepare == 0)
212     Выходит из ближайшего цикла или switch — break;
213   Объявляет — std::size_t const bytes_transferred = stream.read_some(buffer.prepare(max_prepare), ec);
215   Вызывает buffer.commit(bytes_transferred)
216   Обновляет total операцией += с bytes_transferred
218 Возвращает total
```

<a id="sym-1621810"></a>

## boost::beast::detail::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/read.hpp, строка 228 · function

```
ReadHandler boost::beast::detail::async_read(AsyncReadStream & stream,DynamicBuffer & buffer,CompletionCondition && cond,ReadHandler && handler)
```

AST файла с фрагментами · строки 228–252

```
234 Операция — static_assert(is_async_read_stream<AsyncReadStream>::value, "AsyncReadStream type requirements not met");
236 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
239 Операция — static_assert( detail::is_invocable<CompletionCondition, void(error_code&, std::size_t, DynamicBuffer&)>::value, "CompletionCondition type requirements not met");
243 Фрагмент с неоднозначным синтаксисом — return net::async_initiate< ReadHandler, void(error_code, std::size_t)>( typename dynamic_read_ops::run_read_op<AsyncReadStream>{&stream}, handler, &buffer, std::forward<CompletionCondition>(cond)); }
```

<a id="sym-1621811"></a>

## boost::beast::detail::temporary_buffer::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/temporary_buffer.ipp, строка 26 · function

```
void boost::beast::detail::temporary_buffer::append(string_view s)
```

AST · строки 26–30

```
28 Вызывает grow(s.size())
29 Вызывает unchecked_append(s)
```

<a id="sym-1621812"></a>

## boost::beast::detail::temporary_buffer::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/temporary_buffer.ipp, строка 34 · function

```
void boost::beast::detail::temporary_buffer::append(string_view s1,string_view s2)
```

AST · строки 34–39

```
36 Вызывает grow(s1.size() + s2.size())
37 Вызывает unchecked_append(s1)
38 Вызывает unchecked_append(s2)
```

<a id="sym-1621813"></a>

## boost::beast::detail::temporary_buffer::unchecked_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/temporary_buffer.ipp, строка 43 · function

```
void boost::beast::detail::temporary_buffer::unchecked_append(string_view s)
```

AST · строки 43–48

```
45 Объявляет — auto n = s.size();
46 Вызывает std::memcpy(&data_[size_], s.data(), n)
47 Обновляет size_ операцией += с n
```

<a id="sym-1621814"></a>

## boost::beast::detail::temporary_buffer::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/impl/temporary_buffer.ipp, строка 52 · function

```
void boost::beast::detail::temporary_buffer::grow(std::size_t n)
```

AST · строки 52–64

```
54 Если (capacity_ - size_ >= n)
55   Завершает вызов без значения
57 Объявляет — auto const capacity = (n + size_) * 2u;
58 Вызывает BOOST_ASSERT(! detail::sum_exceeds( n, size_, capacity))
60 Объявляет — char* const p = new char[capacity];
61 Вызывает std::memcpy(p, data_, size_)
62 Вызывает deallocate(boost::exchange(data_, p))
63 Записывает в capacity_ значение capacity
```

<a id="sym-1621815"></a>

## boost::beast::detail::is_invocable_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/is_invocable.hpp, строка 24 · prototype

```
decltype(std::is_convertible<decltype(c (std::forward<A> (a)...)) ,R>::value||std::is_same<R,void>::value,std::true_type ()) boost::beast::detail::is_invocable_test(C && c,int,A &&...a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621816"></a>

## boost::beast::detail::is_invocable_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/is_invocable.hpp, строка 32 · prototype

```
std::false_type boost::beast::detail::is_invocable_test(C && c,long,A &&...a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621817"></a>

## boost::beast::detail::any_initiation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/is_invocable.hpp, строка 64 · prototype

```
void boost::beast::detail::any_initiation::operator ()(AnyArgs &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621818"></a>

## boost::beast::detail::basic_streambuf_movable_helper::basic_streambuf_movable_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 30 · prototype

```
boost::beast::detail::basic_streambuf_movable_helper::basic_streambuf_movable_helper(basic_streambuf_movable_helper &&)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621819"></a>

## boost::beast::detail::ostream_buffer::ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 57 · prototype

```
boost::beast::detail::ostream_buffer::ostream_buffer(ostream_buffer &&)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621820"></a>

## boost::beast::detail::ostream_buffer::ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 58 · prototype

```
boost::beast::detail::ostream_buffer::ostream_buffer(ostream_buffer const &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621821"></a>

## boost::beast::detail::ostream_buffer::~ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 60 · function

```
boost::beast::detail::ostream_buffer::~ostream_buffer()
```

Передаёт управление sync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает sync()
```

<a id="sym-1621822"></a>

## boost::beast::detail::ostream_buffer::ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 66 · function

```
boost::beast::detail::ostream_buffer::ostream_buffer(DynamicBuffer & b)
```

AST · строки 66–70

```
67 Инициализирует — : b_(b)
69 Вызывает b_.prepare(0)
```

<a id="sym-1621823"></a>

## boost::beast::detail::ostream_buffer::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 73 · function

```
int_type boost::beast::detail::ostream_buffer::overflow(int_type ch)
```

AST · строки 73–95

```
75 Вызывает BOOST_ASSERT(! Traits::eq_int_type( ch, Traits::eof()))
77 Вызывает sync()
79 Объявляет — static std::size_t constexpr max_size = 65536;
80 Объявляет — auto const max_prepare = std::min<std::size_t>( std::max<std::size_t>( 512, b_.capacity() - b_.size()), std::min<std::size_t>( max_size, b_.max_size() - b_.size()));
85 Если (max_prepare == 0)
86   Возвращает Traits::eof()
87 Объявляет — auto const bs = b_.prepare(max_prepare);
88 Объявляет — auto const b = buffers_front(bs);
89 Объявляет — auto const p = static_cast<CharT*>(b.data());
90 Вызывает this->setp(p, p + b.size() / sizeof(CharT))
92 Вызывает BOOST_ASSERT(b_.capacity() > b_.size())
93 Возвращает this->sputc( Traits::to_char_type(ch))
```

<a id="sym-1621824"></a>

## boost::beast::detail::ostream_buffer::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 98 · function

```
int boost::beast::detail::ostream_buffer::sync()
```

AST · строки 98–105

```
100 Вызывает b_.commit( (this->pptr() - this->pbase()) * sizeof(CharT))
103 Вызывает this->setp(nullptr, nullptr)
104 Возвращает 0
```

<a id="sym-1621825"></a>

## boost::beast::detail::ostream_buffer::ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 128 · prototype

```
boost::beast::detail::ostream_buffer::ostream_buffer(ostream_buffer &&)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621826"></a>

## boost::beast::detail::ostream_buffer::ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 129 · prototype

```
boost::beast::detail::ostream_buffer::ostream_buffer(ostream_buffer const &)
```

Явное объявление · строки 129–129

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621827"></a>

## boost::beast::detail::ostream_buffer::~ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 131 · function

```
boost::beast::detail::ostream_buffer::~ostream_buffer()
```

Передаёт управление sync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает sync()
```

<a id="sym-1621828"></a>

## boost::beast::detail::ostream_buffer::ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 137 · function

```
boost::beast::detail::ostream_buffer::ostream_buffer(DynamicBuffer & b)
```

AST · строки 137–140

```
138 Инициализирует — : b_(b)
139 Пустое тело функции.
```

<a id="sym-1621829"></a>

## boost::beast::detail::ostream_buffer::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 143 · function

```
int_type boost::beast::detail::ostream_buffer::overflow(int_type ch)
```

AST · строки 143–165

```
145 Вызывает BOOST_ASSERT(! Traits::eq_int_type( ch, Traits::eof()))
147 Вызывает sync()
149 Объявляет — static std::size_t constexpr max_size = 65536;
150 Объявляет — auto const max_prepare = std::min<std::size_t>( std::max<std::size_t>( 512, b_.capacity() - b_.size()), std::min<std::size_t>( max_size, b_.max_size() - b_.size()));
155 Если (max_prepare == 0)
156   Возвращает Traits::eof()
157 Объявляет — auto const bs = b_.prepare(max_prepare);
158 Объявляет — auto const b = buffers_front(bs);
159 Объявляет — auto const p = static_cast<CharT*>(b.data());
160 Вызывает this->setp(p, p + b.size() / sizeof(CharT))
162 Вызывает BOOST_ASSERT(b_.capacity() > b_.size())
163 Возвращает this->sputc( Traits::to_char_type(ch))
```

<a id="sym-1621830"></a>

## boost::beast::detail::ostream_buffer::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 168 · function

```
int boost::beast::detail::ostream_buffer::sync()
```

AST · строки 168–175

```
170 Вызывает b_.commit( (this->pptr() - this->pbase()) * sizeof(CharT))
173 Вызывает this->setp(nullptr, nullptr)
174 Возвращает 0
```

<a id="sym-1621831"></a>

## boost::beast::detail::ostream_helper::ostream_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 194 · prototype

```
boost::beast::detail::ostream_helper::ostream_helper(DynamicBuffer & b)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1622.md#sym-1621833) · [вариант 2](symbols-1622.md#sym-1621837)

<a id="sym-1621832"></a>

## boost::beast::detail::ostream_helper::ostream_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 196 · prototype

```
boost::beast::detail::ostream_helper::ostream_helper(ostream_helper && other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1622.md#sym-1621834) · [вариант 2](symbols-1622.md#sym-1621838)

<a id="sym-1621833"></a>

## boost::beast::detail::ostream_helper::ostream_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 201 · function

```
boost::beast::detail::ostream_helper::ostream_helper(DynamicBuffer & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_DETAIL_OSTREAM_HPP
```

AST · строки 201–205

```
202 Инициализирует — : std::basic_ostream<CharT, Traits>(&this->osb_) , osb_(b)
204 Пустое тело функции.
```

<a id="sym-1621834"></a>

## boost::beast::detail::ostream_helper::ostream_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 209 · function

```
boost::beast::detail::ostream_helper::ostream_helper(ostream_helper && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_DETAIL_OSTREAM_HPP
```

AST · строки 209–213

```
210 Инициализирует — : std::basic_ostream<CharT, Traits>(&osb_) , osb_(std::move(other.osb_))
212 Пустое тело функции.
```

<a id="sym-1621835"></a>

## boost::beast::detail::ostream_helper_base::ostream_helper_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 224 · prototype

```
boost::beast::detail::ostream_helper_base::ostream_helper_base(ostream_helper_base &&)
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621836"></a>

## boost::beast::detail::ostream_helper_base::ostream_helper_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 228 · function

```
boost::beast::detail::ostream_helper_base::ostream_helper_base(T * t)
```

AST · строки 228–231

```
229 Инициализирует — : member(t)
230 Пустое тело функции.
```

<a id="sym-1621837"></a>

## boost::beast::detail::ostream_helper::ostream_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 243 · function

```
boost::beast::detail::ostream_helper::ostream_helper(DynamicBuffer & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_DETAIL_OSTREAM_HPP
```

AST · строки 243–251

```
244 Инициализирует — : ostream_helper_base<ostream_buffer< DynamicBuffer, CharT, Traits, false>>( new ostream_buffer<DynamicBuffer, CharT, Traits, false>(b)) , std::basic_ostream<CharT, Traits>( this->member.get())
250 Пустое тело функции.
```

<a id="sym-1621838"></a>

## boost::beast::detail::ostream_helper::ostream_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/ostream.hpp, строка 253 · function

```
boost::beast::detail::ostream_helper::ostream_helper(ostream_helper && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_DETAIL_OSTREAM_HPP
```

AST · строки 253–260

```
254 Инициализирует — : ostream_helper_base<ostream_buffer< DynamicBuffer, CharT, Traits, false>>( std::move(other)) , std::basic_ostream<CharT, Traits>( this->member.get())
259 Пустое тело функции.
```

<a id="sym-1621839"></a>

## boost::beast::detail::pcg::pcg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/pcg.hpp, строка 31 · function

```
boost::beast::detail::pcg::pcg(std::uint64_t seed,std::uint64_t stream)
```

AST · строки 31–40

```
36 Записывает в increment_ значение 2 * stream + 1
37 Вызывает boost::ignore_unused((*this)())
38 Обновляет state_ операцией += с seed
39 Вызывает boost::ignore_unused((*this)())
```

<a id="sym-1621840"></a>

## boost::beast::detail::pcg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/pcg.hpp, строка 43 · function

```
std::uint32_t boost::beast::detail::pcg::operator ()()
```

AST · строки 43–58

```
45 Объявляет — std::uint64_t const p = state_;
46 Записывает в state_ значение p * 6364136223846793005ULL + increment_
49 Объявляет — std::uint32_t const x = static_cast<std::uint32_t>( ((p >> 18) ^ p) >> 27);
52 Объявляет — std::uint32_t const r = p >> 59;
53 Ветка препроцессора — #ifdef BOOST_MSVC
54   Возвращает _rotr(x, r)
55   Ветка препроцессора — #else
56     Возвращает (x >> r) | (x << ((1 + ~r) & 31))
```

<a id="sym-1621841"></a>

## boost::beast::detail::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/read.hpp, строка 84 · prototype

```
std::size_t boost::beast::detail::read(SyncReadStream & stream,DynamicBuffer & buffer,CompletionCondition completion_condition)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621808)

<a id="sym-1621842"></a>

## boost::beast::detail::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/read.hpp, строка 145 · prototype

```
std::size_t boost::beast::detail::read(SyncReadStream & stream,DynamicBuffer & buffer,CompletionCondition completion_condition,error_code & ec)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621809)

<a id="sym-1621843"></a>

## boost::beast::detail::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/read.hpp, строка 234 · prototype

```
ReadHandler boost::beast::detail::async_read(AsyncReadStream & stream,DynamicBuffer & buffer,CompletionCondition && completion_condition,ReadHandler && handler)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621810)

<a id="sym-1621844"></a>

## boost::beast::detail::remap_post_to_defer::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 26 · prototype

```
boost::beast::detail::remap_post_to_defer::BOOST_STATIC_ASSERT(net::is_executor<Executor>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1621845"></a>

## boost::beast::detail::remap_post_to_defer::ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 30 · function

```
Executor const & boost::beast::detail::remap_post_to_defer::ex() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает this->get()
```

<a id="sym-1621846"></a>

## boost::beast::detail::remap_post_to_defer::remap_post_to_defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 36 · prototype

```
boost::beast::detail::remap_post_to_defer::remap_post_to_defer(remap_post_to_defer &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621847"></a>

## boost::beast::detail::remap_post_to_defer::remap_post_to_defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 39 · prototype

```
boost::beast::detail::remap_post_to_defer::remap_post_to_defer(remap_post_to_defer const &)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621848"></a>

## boost::beast::detail::remap_post_to_defer::remap_post_to_defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 43 · function

```
boost::beast::detail::remap_post_to_defer::remap_post_to_defer(Executor const & ex)
```

AST · строки 43–48

```
45 Инициализирует — : boost::empty_value<Executor>( boost::empty_init_t{}, ex)
47 Пустое тело функции.
```

<a id="sym-1621849"></a>

## boost::beast::detail::remap_post_to_defer::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 51 · function

```
bool boost::beast::detail::remap_post_to_defer::operator ==(remap_post_to_defer const & other) const
```

AST · строки 51–55

```
54 Возвращает ex() == other.ex()
```

<a id="sym-1621850"></a>

## boost::beast::detail::remap_post_to_defer::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 58 · function

```
bool boost::beast::detail::remap_post_to_defer::operator !=(remap_post_to_defer const & other) const
```

AST · строки 58–62

```
61 Возвращает ex() != other.ex()
```

<a id="sym-1621851"></a>

## boost::beast::detail::remap_post_to_defer::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 65 · function

```
decltype(std::declval<Executor const &> ().context ()) boost::beast::detail::remap_post_to_defer::context() const
```

AST · строки 65–68

```
67 Возвращает ex().context()
```

<a id="sym-1621852"></a>

## boost::beast::detail::remap_post_to_defer::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 71 · function

```
void boost::beast::detail::remap_post_to_defer::on_work_started() const
```

AST · строки 71–74

```
73 Вызывает ex().on_work_started()
```

<a id="sym-1621853"></a>

## boost::beast::detail::remap_post_to_defer::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 77 · function

```
void boost::beast::detail::remap_post_to_defer::on_work_finished() const
```

AST · строки 77–80

```
79 Вызывает ex().on_work_finished()
```

<a id="sym-1621854"></a>

## boost::beast::detail::remap_post_to_defer::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 84 · function

```
void boost::beast::detail::remap_post_to_defer::dispatch(F && f,A const & a) const
```

AST · строки 84–87

```
86 Вызывает ex().dispatch(std::forward<F>(f), a)
```

<a id="sym-1621855"></a>

## boost::beast::detail::remap_post_to_defer::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 91 · function

```
void boost::beast::detail::remap_post_to_defer::post(F && f,A const & a) const
```

AST · строки 91–94

```
93 Вызывает ex().defer(std::forward<F>(f), a)
```

<a id="sym-1621856"></a>

## boost::beast::detail::remap_post_to_defer::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/remap_post_to_defer.hpp, строка 98 · function

```
void boost::beast::detail::remap_post_to_defer::defer(F && f,A const & a) const
```

AST · строки 98–101

```
100 Вызывает ex().defer(std::forward<F>(f), a)
```

<a id="sym-1621857"></a>

## boost::beast::detail::service_base::service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/service_base.hpp, строка 25 · function

```
boost::beast::detail::service_base::service_base(net::execution_context & ctx)
```

AST · строки 25–28

```
26 Инициализирует — : net::execution_context::service(ctx)
27 Пустое тело функции.
```

<a id="sym-1621858"></a>

## boost::beast::detail::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.hpp, строка 52 · prototype

```
BOOST_BEAST_DECL void boost::beast::detail::init(sha1_context & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621859"></a>

## boost::beast::detail::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.hpp, строка 56 · prototype

```
BOOST_BEAST_DECL void boost::beast::detail::update(sha1_context & ctx,void const * message,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621860"></a>

## boost::beast::detail::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.hpp, строка 63 · prototype

```
BOOST_BEAST_DECL void boost::beast::detail::finish(sha1_context & ctx,void * digest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621861"></a>

## boost::beast::detail::sha1::rol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 37 · function

```
std::uint32_t boost::beast::detail::sha1::rol(std::uint32_t value,std::size_t bits)
```

AST · строки 37–40

```
39 Возвращает (value << bits) | (value >> (32 - bits))
```

<a id="sym-1621862"></a>

## boost::beast::detail::sha1::blk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 44 · function

```
std::uint32_t boost::beast::detail::sha1::blk(std::uint32_t block[BLOCK_INTS],std::size_t i)
```

AST · строки 44–49

```
46 Возвращает rol( block[(i+13)&15] ^ block[(i+8)&15] ^ block[(i+2)&15] ^ block[i], 1)
```

<a id="sym-1621863"></a>

## boost::beast::detail::sha1::R0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 53 · function

```
void boost::beast::detail::sha1::R0(std::uint32_t block[BLOCK_INTS],std::uint32_t v,std::uint32_t & w,std::uint32_t x,std::uint32_t y,std::uint32_t & z,std::size_t i)
```

AST · строки 53–59

```
57 Обновляет z операцией += с ((w&(x^y))^y) + block[i] + 0x5a827999 + rol(v, 5)
58 Записывает в w значение rol(w, 30)
```

<a id="sym-1621864"></a>

## boost::beast::detail::sha1::R1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 64 · function

```
void boost::beast::detail::sha1::R1(std::uint32_t block[BLOCK_INTS],std::uint32_t v,std::uint32_t & w,std::uint32_t x,std::uint32_t y,std::uint32_t & z,std::size_t i)
```

AST · строки 64–71

```
68 Записывает в block[i] значение blk(block, i)
69 Обновляет z операцией += с ((w&(x^y))^y) + block[i] + 0x5a827999 + rol(v, 5)
70 Записывает в w значение rol(w, 30)
```

<a id="sym-1621865"></a>

## boost::beast::detail::sha1::R2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 75 · function

```
void boost::beast::detail::sha1::R2(std::uint32_t block[BLOCK_INTS],std::uint32_t v,std::uint32_t & w,std::uint32_t x,std::uint32_t y,std::uint32_t & z,std::size_t i)
```

AST · строки 75–82

```
79 Записывает в block[i] значение blk(block, i)
80 Обновляет z операцией += с (w^x^y) + block[i] + 0x6ed9eba1 + rol(v, 5)
81 Записывает в w значение rol(w, 30)
```

<a id="sym-1621866"></a>

## boost::beast::detail::sha1::R3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 86 · function

```
void boost::beast::detail::sha1::R3(std::uint32_t block[BLOCK_INTS],std::uint32_t v,std::uint32_t & w,std::uint32_t x,std::uint32_t y,std::uint32_t & z,std::size_t i)
```

AST · строки 86–93

```
90 Записывает в block[i] значение blk(block, i)
91 Обновляет z операцией += с (((w|x)&y)|(w&x)) + block[i] + 0x8f1bbcdc + rol(v, 5)
92 Записывает в w значение rol(w, 30)
```

<a id="sym-1621867"></a>

## boost::beast::detail::sha1::R4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 97 · function

```
void boost::beast::detail::sha1::R4(std::uint32_t block[BLOCK_INTS],std::uint32_t v,std::uint32_t & w,std::uint32_t x,std::uint32_t y,std::uint32_t & z,std::size_t i)
```

AST · строки 97–104

```
101 Записывает в block[i] значение blk(block, i)
102 Обновляет z операцией += с (w^x^y) + block[i] + 0xca62c1d6 + rol(v, 5)
103 Записывает в w значение rol(w, 30)
```

<a id="sym-1621868"></a>

## boost::beast::detail::sha1::make_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 108 · function

```
void boost::beast::detail::sha1::make_block(std::uint8_t const * p,std::uint32_t block[BLOCK_INTS])
```

AST · строки 108–117

```
111 Цикл — for(std::size_t i = 0; i < BLOCK_INTS; i++)
112   Записывает в block[i] значение (static_cast<std::uint32_t>(p[4*i+3])) | (static_cast<std::uint32_t>(p[4*i+2]))<< 8 | (static_cast<std::uint32_t>(p[4*i+1]))<<16 | (static_cast<std::uint32_t>(p[4*i+0]))<<24
```

<a id="sym-1621869"></a>

## boost::beast::detail::sha1::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 121 · function

```
void boost::beast::detail::sha1::transform(std::uint32_t digest[],std::uint32_t block[BLOCK_INTS])
```

AST · строки 121–216

```
124 Объявляет — std::uint32_t a = digest[0];
125 Объявляет — std::uint32_t b = digest[1];
126 Объявляет — std::uint32_t c = digest[2];
127 Объявляет — std::uint32_t d = digest[3];
128 Объявляет — std::uint32_t e = digest[4];
130 Вызывает R0(block, a, b, c, d, e, 0)
131 Вызывает R0(block, e, a, b, c, d, 1)
132 Вызывает R0(block, d, e, a, b, c, 2)
133 Вызывает R0(block, c, d, e, a, b, 3)
134 Вызывает R0(block, b, c, d, e, a, 4)
135 Вызывает R0(block, a, b, c, d, e, 5)
136 Вызывает R0(block, e, a, b, c, d, 6)
137 Вызывает R0(block, d, e, a, b, c, 7)
138 Вызывает R0(block, c, d, e, a, b, 8)
139 Вызывает R0(block, b, c, d, e, a, 9)
140 Вызывает R0(block, a, b, c, d, e, 10)
141 Вызывает R0(block, e, a, b, c, d, 11)
142 Вызывает R0(block, d, e, a, b, c, 12)
143 Вызывает R0(block, c, d, e, a, b, 13)
144 Вызывает R0(block, b, c, d, e, a, 14)
145 Вызывает R0(block, a, b, c, d, e, 15)
146 Вызывает R1(block, e, a, b, c, d, 0)
147 Вызывает R1(block, d, e, a, b, c, 1)
148 Вызывает R1(block, c, d, e, a, b, 2)
149 Вызывает R1(block, b, c, d, e, a, 3)
150 Вызывает R2(block, a, b, c, d, e, 4)
151 Вызывает R2(block, e, a, b, c, d, 5)
152 Вызывает R2(block, d, e, a, b, c, 6)
153 Вызывает R2(block, c, d, e, a, b, 7)
154 Вызывает R2(block, b, c, d, e, a, 8)
155 Вызывает R2(block, a, b, c, d, e, 9)
156 Вызывает R2(block, e, a, b, c, d, 10)
157 Вызывает R2(block, d, e, a, b, c, 11)
158 Вызывает R2(block, c, d, e, a, b, 12)
159 Вызывает R2(block, b, c, d, e, a, 13)
160 Вызывает R2(block, a, b, c, d, e, 14)
161 Вызывает R2(block, e, a, b, c, d, 15)
162 Вызывает R2(block, d, e, a, b, c, 0)
163 Вызывает R2(block, c, d, e, a, b, 1)
164 Вызывает R2(block, b, c, d, e, a, 2)
165 Вызывает R2(block, a, b, c, d, e, 3)
166 Вызывает R2(block, e, a, b, c, d, 4)
167 Вызывает R2(block, d, e, a, b, c, 5)
168 Вызывает R2(block, c, d, e, a, b, 6)
169 Вызывает R2(block, b, c, d, e, a, 7)
170 Вызывает R3(block, a, b, c, d, e, 8)
171 Вызывает R3(block, e, a, b, c, d, 9)
172 Вызывает R3(block, d, e, a, b, c, 10)
173 Вызывает R3(block, c, d, e, a, b, 11)
174 Вызывает R3(block, b, c, d, e, a, 12)
175 Вызывает R3(block, a, b, c, d, e, 13)
176 Вызывает R3(block, e, a, b, c, d, 14)
177 Вызывает R3(block, d, e, a, b, c, 15)
178 Вызывает R3(block, c, d, e, a, b, 0)
179 Вызывает R3(block, b, c, d, e, a, 1)
180 Вызывает R3(block, a, b, c, d, e, 2)
181 Вызывает R3(block, e, a, b, c, d, 3)
182 Вызывает R3(block, d, e, a, b, c, 4)
183 Вызывает R3(block, c, d, e, a, b, 5)
184 Вызывает R3(block, b, c, d, e, a, 6)
185 Вызывает R3(block, a, b, c, d, e, 7)
186 Вызывает R3(block, e, a, b, c, d, 8)
187 Вызывает R3(block, d, e, a, b, c, 9)
188 Вызывает R3(block, c, d, e, a, b, 10)
189 Вызывает R3(block, b, c, d, e, a, 11)
190 Вызывает R4(block, a, b, c, d, e, 12)
191 Вызывает R4(block, e, a, b, c, d, 13)
192 Вызывает R4(block, d, e, a, b, c, 14)
193 Вызывает R4(block, c, d, e, a, b, 15)
194 Вызывает R4(block, b, c, d, e, a, 0)
195 Вызывает R4(block, a, b, c, d, e, 1)
196 Вызывает R4(block, e, a, b, c, d, 2)
197 Вызывает R4(block, d, e, a, b, c, 3)
198 Вызывает R4(block, c, d, e, a, b, 4)
199 Вызывает R4(block, b, c, d, e, a, 5)
200 Вызывает R4(block, a, b, c, d, e, 6)
201 Вызывает R4(block, e, a, b, c, d, 7)
202 Вызывает R4(block, d, e, a, b, c, 8)
203 Вызывает R4(block, c, d, e, a, b, 9)
204 Вызывает R4(block, b, c, d, e, a, 10)
205 Вызывает R4(block, a, b, c, d, e, 11)
206 Вызывает R4(block, e, a, b, c, d, 12)
207 Вызывает R4(block, d, e, a, b, c, 13)
208 Вызывает R4(block, c, d, e, a, b, 14)
209 Вызывает R4(block, b, c, d, e, a, 15)
211 Обновляет digest[0] операцией += с a
212 Обновляет digest[1] операцией += с b
213 Обновляет digest[2] операцией += с c
214 Обновляет digest[3] операцией += с d
215 Обновляет digest[4] операцией += с e
```

<a id="sym-1621870"></a>

## boost::beast::detail::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 221 · function

```
void boost::beast::detail::init(sha1_context & ctx)
```

AST · строки 221–230

```
223 Записывает в ctx.buflen значение 0
224 Записывает в ctx.blocks значение 0
225 Записывает в ctx.digest[0] значение 0x67452301
226 Записывает в ctx.digest[1] значение 0xefcdab89
227 Записывает в ctx.digest[2] значение 0x98badcfe
228 Записывает в ctx.digest[3] значение 0x10325476
229 Записывает в ctx.digest[4] значение 0xc3d2e1f0
```

<a id="sym-1621871"></a>

## boost::beast::detail::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 233 · function

```
void boost::beast::detail::update(sha1_context & ctx,void const * message,std::size_t size)
```

AST · строки 233–256

```
238 Объявляет — auto p = static_cast< std::uint8_t const*>(message);
240 Цикл — for(;;)
242   Объявляет — auto const n = (std::min)( size, sizeof(ctx.buf) - ctx.buflen);
244   Вызывает std::memcpy(ctx.buf + ctx.buflen, p, n)
245   Обновляет ctx.buflen операцией += с n
246   Если (ctx.buflen != 64)
247     Завершает вызов без значения
248   Обновляет p операцией += с n
249   Обновляет size операцией -= с n
250   Записывает в ctx.buflen значение 0
251   Объявляет — std::uint32_t block[sha1::BLOCK_INTS];
252   Вызывает sha1::make_block(ctx.buf, block)
253   Вызывает sha1::transform(ctx.digest, block)
254   Операция — ++ctx.blocks
```

<a id="sym-1621872"></a>

## boost::beast::detail::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/sha1.ipp, строка 259 · function

```
void boost::beast::detail::finish(sha1_context & ctx,void * digest)
```

AST · строки 259–295

```
263 Объявляет — using sha1::BLOCK_INTS;
264 Объявляет — using sha1::BLOCK_BYTES;
266 Объявляет — std::uint64_t total_bits = (ctx.blocks*64 + ctx.buflen) * 8;
269 Записывает в ctx.buf[ctx.buflen++] значение 0x80
270 Объявляет — auto const buflen = ctx.buflen;
271 Цикл с условием — while(ctx.buflen < 64)
272   Записывает в ctx.buf[ctx.buflen++] значение 0x00
273 Объявляет — std::uint32_t block[BLOCK_INTS];
274 Вызывает sha1::make_block(ctx.buf, block)
275 Если (buflen > BLOCK_BYTES - 8)
277   Вызывает sha1::transform(ctx.digest, block)
278   Цикл — for(size_t i = 0; i < BLOCK_INTS - 2; i++)
279     Записывает в block[i] значение 0
283 Записывает в block[BLOCK_INTS - 1] значение total_bits & 0xffffffff
284 Записывает в block[BLOCK_INTS - 2] значение (total_bits >> 32)
285 Вызывает sha1::transform(ctx.digest, block)
286 Цикл — for(std::size_t i = 0; i < sha1::DIGEST_BYTES/4; i++)
288   Объявляет — std::uint8_t* d = static_cast<std::uint8_t*>(digest) + 4 * i;
290   Записывает в d[3] значение ctx.digest[i] & 0xff
291   Записывает в d[2] значение (ctx.digest[i] >> 8) & 0xff
292   Записывает в d[1] значение (ctx.digest[i] >> 16) & 0xff
293   Записывает в d[0] значение (ctx.digest[i] >> 24) & 0xff
```

<a id="sym-1621873"></a>

## boost::beast::detail::static_ostream_buffer::static_ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 39 · prototype

```
boost::beast::detail::static_ostream_buffer::static_ostream_buffer(static_ostream_buffer &&)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621874"></a>

## boost::beast::detail::static_ostream_buffer::static_ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 40 · prototype

```
boost::beast::detail::static_ostream_buffer::static_ostream_buffer(static_ostream_buffer const &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621875"></a>

## boost::beast::detail::static_ostream_buffer::static_ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 42 · function

```
boost::beast::detail::static_ostream_buffer::static_ostream_buffer(char * data,std::size_t size)
```

AST · строки 42–47

```
43 Инициализирует — : data_(data) , size_(size)
46 Вызывает this->setp(data_, data_ + size - 1)
```

<a id="sym-1621876"></a>

## boost::beast::detail::static_ostream_buffer::~static_ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 49 · function

```
boost::beast::detail::static_ostream_buffer::~static_ostream_buffer()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1621877"></a>

## boost::beast::detail::static_ostream_buffer::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 54 · function

```
string_view boost::beast::detail::static_ostream_buffer::str() const
```

AST · строки 54–59

```
56 Если (! s_.empty())
57   Возвращает {s_.data(), len_}
58 Возвращает {data_, len_}
```

<a id="sym-1621878"></a>

## boost::beast::detail::static_ostream_buffer::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 62 · function

```
int_type boost::beast::detail::static_ostream_buffer::overflow(int_type ch)
```

AST · строки 62–74

```
64 Если (! Traits::eq_int_type(ch, Traits::eof()))
66   Вызывает Traits::assign(*this->pptr(), static_cast<CharT>(ch))
68   Вызывает flush(1)
69   Вызывает prepare()
70   Возвращает ch
72 Вызывает flush()
73 Возвращает traits_type::eof()
```

<a id="sym-1621879"></a>

## boost::beast::detail::static_ostream_buffer::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 77 · function

```
int boost::beast::detail::static_ostream_buffer::sync()
```

AST · строки 77–82

```
79 Вызывает flush()
80 Вызывает prepare()
81 Возвращает 0
```

<a id="sym-1621880"></a>

## boost::beast::detail::static_ostream_buffer::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 86 · function

```
void boost::beast::detail::static_ostream_buffer::prepare()
```

AST · строки 86–109

```
88 Объявляет — static auto const growth_factor = 1.5;
90 Если (len_ < size_ - 1)
92   Вызывает this->setp( data_ + len_, data_ + size_ - 2)
94   Завершает вызов без значения
96 Если (s_.empty())
98   Вызывает s_.resize(static_cast<std::size_t>( growth_factor * len_))
100   Вызывает Traits::copy(&s_[0], data_, len_)
102 Иначе
104   Вызывает s_.resize(static_cast<std::size_t>( growth_factor * len_))
107 Вызывает this->setp(&s_[len_], &s_[len_] + s_.size() - len_ - 1)
```

<a id="sym-1621881"></a>

## boost::beast::detail::static_ostream_buffer::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 112 · function

```
void boost::beast::detail::static_ostream_buffer::flush(int extra=0)
```

AST · строки 112–116

```
114 Обновляет len_ операцией += с static_cast<std::size_t>( this->pptr() - this->pbase() + extra)
```

<a id="sym-1621882"></a>

## boost::beast::detail::static_ostream::static_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 124 · function

```
boost::beast::detail::static_ostream::static_ostream(char * data,std::size_t size)
```

AST · строки 124–129

```
125 Инициализирует — : std::basic_ostream<char>(&this->osb_) , osb_(data, size)
128 Вызывает imbue(std::locale::classic())
```

<a id="sym-1621883"></a>

## boost::beast::detail::static_ostream::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_ostream.hpp, строка 132 · function

```
string_view boost::beast::detail::static_ostream::str() const
```

Возвращает результат osb_.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает osb_.str()
```

<a id="sym-1621884"></a>

## boost::beast::detail::max_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_string.hpp, строка 28 · function

```
std::size_t  boost::beast::detail::max_digits(std::size_t bytes)
```

AST · строки 28–32

```
30 Возвращает static_cast<std::size_t>( bytes * 2.41) + 1 + 1
```

<a id="sym-1621885"></a>

## boost::beast::detail::raw_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_string.hpp, строка 36 · function

```
CharT * boost::beast::detail::raw_to_string(CharT * buf,Integer x,std::true_type)
```

AST · строки 36–57

```
39 Если (x == 0)
41   Вызывает Traits::assign(*--buf, '0')
42   Возвращает buf
44 Если (x < 0)
46   Записывает в x значение -x
47   Цикл — for(;x > 0; x /= 10)
48     Вызывает Traits::assign(*--buf , "0123456789"[x % 10])
50   Вызывает Traits::assign(*--buf, '-')
51   Возвращает buf
53 Цикл — for(;x > 0; x /= 10)
54   Вызывает Traits::assign(*--buf , "0123456789"[x % 10])
56 Возвращает buf
```

<a id="sym-1621886"></a>

## boost::beast::detail::raw_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/static_string.hpp, строка 61 · function

```
CharT * boost::beast::detail::raw_to_string(CharT * buf,Integer x,std::false_type)
```

AST · строки 61–73

```
64 Если (x == 0)
66   Записывает в *--buf значение '0'
67   Возвращает buf
69 Цикл — for(;x > 0; x /= 10)
70   Вызывает Traits::assign(*--buf , "0123456789"[x % 10])
72 Возвращает buf
```

<a id="sym-1621887"></a>

## boost::beast::detail::any_endpoint::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_base.hpp, строка 28 · function

```
bool boost::beast::detail::any_endpoint::operator ()(Error const &,Endpoint const &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–32

```
31 Возвращает true
```

<a id="sym-1621888"></a>

## boost::beast::detail::stream_base::basic_op_state::basic_op_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_base.hpp, строка 56 · function

```
boost::beast::detail::stream_base::basic_op_state::basic_op_state(Args &&...args)
```

AST · строки 56–59

```
57 Инициализирует — : timer(std::forward<Args>(args)...)
58 Пустое тело функции.
```

<a id="sym-1621889"></a>

## boost::beast::detail::stream_base::pending_guard::~pending_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_base.hpp, строка 68 · function

```
boost::beast::detail::stream_base::pending_guard::~pending_guard()
```

AST · строки 68–72

```
70 Если (clear_ && b_)
71   Записывает в *b_ значение false
```

<a id="sym-1621890"></a>

## boost::beast::detail::stream_base::pending_guard::pending_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_base.hpp, строка 74 · function

```
boost::beast::detail::stream_base::pending_guard::pending_guard()
```

AST · строки 74–78

```
75 Инициализирует — : b_(nullptr) , clear_(true)
77 Пустое тело функции.
```

<a id="sym-1621891"></a>

## boost::beast::detail::stream_base::pending_guard::pending_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_base.hpp, строка 81 · function

```
boost::beast::detail::stream_base::pending_guard::pending_guard(bool & b)
```

AST · строки 81–93

```
82 Инициализирует — : b_(&b)
91 Вызывает BOOST_ASSERT(! *b_)
92 Записывает в *b_ значение true
```

<a id="sym-1621892"></a>

## boost::beast::detail::stream_base::pending_guard::pending_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_base.hpp, строка 95 · function

```
boost::beast::detail::stream_base::pending_guard::pending_guard(pending_guard && other)
```

AST · строки 95–101

```
97 Инициализирует — : b_(other.b_) , clear_(boost::exchange( other.clear_, false))
100 Пустое тело функции.
```

<a id="sym-1621893"></a>

## boost::beast::detail::stream_base::pending_guard::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_base.hpp, строка 103 · function

```
void boost::beast::detail::stream_base::pending_guard::assign(bool & b)
```

AST · строки 103–118

```
105 Вызывает BOOST_ASSERT(!b_)
106 Вызывает BOOST_ASSERT(clear_)
107 Записывает в b_ значение &b
116 Вызывает BOOST_ASSERT(! *b_)
117 Записывает в *b_ значение true
```

<a id="sym-1621894"></a>

## boost::beast::detail::stream_base::pending_guard::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_base.hpp, строка 121 · function

```
void boost::beast::detail::stream_base::pending_guard::reset()
```

AST · строки 121–127

```
123 Вызывает BOOST_ASSERT(clear_)
124 Если (b_)
125   Записывает в *b_ значение false
126 Записывает в clear_ значение false
```

<a id="sym-1621895"></a>

## boost::beast::detail::stream_base::never

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_base.hpp, строка 130 · function

```
time_point boost::beast::detail::stream_base::never()
```

AST · строки 130–133

```
132 Возвращает (time_point::max)()
```

<a id="sym-1621896"></a>

## boost::beast::detail::stream_base::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_base.hpp, строка 135 · function

```
time_point boost::beast::detail::stream_base::now()
```

Возвращает результат clock_type::now без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает clock_type::now()
```

<a id="sym-1621897"></a>

## boost::beast::detail::has_next_layer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_traits.hpp, строка 30 · prototype

```
std::false_type boost::beast::detail::has_next_layer_impl(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621898"></a>

## boost::beast::detail::has_next_layer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_traits.hpp, строка 33 · prototype

```
decltype(std::declval<T &> ().next_layer (),std::true_type{}) boost::beast::detail::has_next_layer_impl(decltype(nullptr) )
```

Реализация для этой записи пока не установлена.

<a id="sym-1621899"></a>

## boost::beast::detail::get_lowest_layer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_traits.hpp, строка 58 · function

```
T & boost::beast::detail::get_lowest_layer_impl(T & t,std::false_type)
```

AST · строки 58–62

```
61 Возвращает t
```

<a id="sym-1621900"></a>

## boost::beast::detail::get_lowest_layer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_traits.hpp, строка 66 · function

```
lowest_layer_type<T> & boost::beast::detail::get_lowest_layer_impl(T & t,std::true_type)
```

AST · строки 66–72

```
69 Возвращает get_lowest_layer_impl(t.next_layer(), has_next_layer<typename std::decay< decltype(t.next_layer())>::type>{})
```

<a id="sym-1621901"></a>

## boost::beast::detail::BufferSequence::~BufferSequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_traits.hpp, строка 83 · prototype

```
boost::beast::detail::BufferSequence::~BufferSequence()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621902"></a>

## boost::beast::detail::BufferSequence::BufferSequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_traits.hpp, строка 84 · prototype

```
boost::beast::detail::BufferSequence::BufferSequence(BufferSequence const &)
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621903"></a>

## boost::beast::detail::BufferSequence::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_traits.hpp, строка 85 · function

```
const_iterator boost::beast::detail::BufferSequence::begin() const
```

AST · строки 85–85

```
85 Возвращает {}
```

<a id="sym-1621904"></a>

## boost::beast::detail::BufferSequence::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_traits.hpp, строка 86 · function

```
const_iterator boost::beast::detail::BufferSequence::end() const
```

AST · строки 86–86

```
86 Возвращает {}
```

<a id="sym-1621905"></a>

## boost::beast::detail::StreamHandler::StreamHandler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_traits.hpp, строка 99 · prototype

```
boost::beast::detail::StreamHandler::StreamHandler(StreamHandler const &)
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621906"></a>

## boost::beast::detail::StreamHandler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/stream_traits.hpp, строка 100 · function

```
void boost::beast::detail::StreamHandler::operator ()(error_code,std::size_t)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1621907"></a>

## boost::beast::detail::string_literals::operator ""_sv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/string.hpp, строка 26 · function

```
string_view boost::beast::detail::string_literals::operator ""_sv(char const * p,std::size_t n)
```

AST · строки 26–29

```
28 Возвращает string_view{p, n}
```

<a id="sym-1621908"></a>

## boost::beast::detail::ascii_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/string.hpp, строка 35 · function

```
char boost::beast::detail::ascii_tolower(char c)
```

AST · строки 35–39

```
37 Возвращает ((static_cast<unsigned>(c) - 65U) < 26) ? c + 'a' - 'A' : c
```

<a id="sym-1621909"></a>

## boost::beast::detail::temporary_buffer::temporary_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 24 · prototype

```
boost::beast::detail::temporary_buffer::temporary_buffer()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621910"></a>

## boost::beast::detail::temporary_buffer::temporary_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 25 · prototype

```
boost::beast::detail::temporary_buffer::temporary_buffer(temporary_buffer const &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1621911"></a>

## boost::beast::detail::temporary_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 26 · prototype

```
temporary_buffer & boost::beast::detail::temporary_buffer::operator =(temporary_buffer const &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1621912"></a>

## boost::beast::detail::temporary_buffer::~temporary_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 28 · function

```
boost::beast::detail::temporary_buffer::~temporary_buffer()
```

Передаёт управление deallocate с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает deallocate(data_)
```

<a id="sym-1621913"></a>

## boost::beast::detail::temporary_buffer::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 35 · prototype

```
BOOST_BEAST_DECL void boost::beast::detail::temporary_buffer::append(string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621914"></a>

## boost::beast::detail::temporary_buffer::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 39 · prototype

```
BOOST_BEAST_DECL void boost::beast::detail::temporary_buffer::append(string_view s1,string_view s2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621915"></a>

## boost::beast::detail::temporary_buffer::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 42 · function

```
string_view boost::beast::detail::temporary_buffer::view() const
```

AST · строки 42–45

```
44 Возвращает {data_, size_}
```

<a id="sym-1621916"></a>

## boost::beast::detail::temporary_buffer::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 48 · function

```
bool boost::beast::detail::temporary_buffer::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 48–51

```
50 Возвращает size_ == 0
```

<a id="sym-1621917"></a>

## boost::beast::detail::temporary_buffer::unchecked_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 56 · prototype

```
BOOST_BEAST_DECL void boost::beast::detail::temporary_buffer::unchecked_append(string_view s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 29](symbols-1622.md#sym-1621811) · [строка 37](symbols-1622.md#sym-1621812)

<a id="sym-1621918"></a>

## boost::beast::detail::temporary_buffer::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 60 · prototype

```
BOOST_BEAST_DECL void boost::beast::detail::temporary_buffer::grow(std::size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 28](symbols-1622.md#sym-1621811) · [строка 36](symbols-1622.md#sym-1621812)

<a id="sym-1621919"></a>

## boost::beast::detail::temporary_buffer::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/temporary_buffer.hpp, строка 63 · function

```
void boost::beast::detail::temporary_buffer::deallocate(char * data)
```

AST · строки 63–67

```
65 Если (data != buffer_)
66   Операция — delete[] data
```

<a id="sym-1621920"></a>

## boost::beast::detail::tuple_element_impl::tuple_element_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/tuple.hpp, строка 29 · function

```
boost::beast::detail::tuple_element_impl::tuple_element_impl(T const & t_)
```

AST · строки 29–32

```
30 Инициализирует — : t(t_)
31 Пустое тело функции.
```

<a id="sym-1621921"></a>

## boost::beast::detail::tuple_element_impl::tuple_element_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/tuple.hpp, строка 34 · function

```
boost::beast::detail::tuple_element_impl::tuple_element_impl(T && t_)
```

AST · строки 34–37

```
35 Инициализирует — : t(std::move(t_))
36 Пустое тело функции.
```

<a id="sym-1621922"></a>

## boost::beast::detail::tuple_element_impl::tuple_element_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/tuple.hpp, строка 45 · function

```
boost::beast::detail::tuple_element_impl::tuple_element_impl(T & t_)
```

AST · строки 45–48

```
46 Инициализирует — : t(t_)
47 Пустое тело функции.
```

<a id="sym-1621923"></a>

## boost::beast::detail::tuple_impl::tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/tuple.hpp, строка 60 · function

```
boost::beast::detail::tuple_impl::tuple_impl(Us &&...us)
```

AST · строки 60–64

```
61 Инициализирует — : tuple_element_impl<Is, Ts>( std::forward<Us>(us))...
63 Пустое тело функции.
```

<a id="sym-1621924"></a>

## boost::beast::detail::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/tuple.hpp, строка 72 · function

```
boost::beast::detail::tuple::tuple(Us &&...us)
```

AST файла · строки 72–77

```
73 Инициализирует — : tuple_impl< boost::mp11::index_sequence_for<Ts...>, Ts...>{ std::forward<Us>(us)...}
76 Пустое тело функции.
```

<a id="sym-1621925"></a>

## boost::beast::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/tuple.hpp, строка 82 · function

```
T & boost::beast::detail::get(tuple_element_impl<I,T> & te)
```

AST · строки 82–85

```
84 Возвращает te.t
```

<a id="sym-1621926"></a>

## boost::beast::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/tuple.hpp, строка 89 · function

```
T const & boost::beast::detail::get(tuple_element_impl<I,T> const & te)
```

AST · строки 89–92

```
91 Возвращает te.t
```

<a id="sym-1621927"></a>

## boost::beast::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/tuple.hpp, строка 96 · function

```
T && boost::beast::detail::get(tuple_element_impl<I,T> && te)
```

Возвращает результат std::move с аргументами te.t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает std::move(te.t)
```

<a id="sym-1621928"></a>

## boost::beast::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/tuple.hpp, строка 103 · function

```
T & boost::beast::detail::get(tuple_element_impl<I,T &> && te)
```

AST · строки 103–106

```
105 Возвращает te.t
```

<a id="sym-1621929"></a>

## boost::beast::detail::max_sizeof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/type_traits.hpp, строка 24 · function

```
std::size_t  boost::beast::detail::max_sizeof()
```

Возвращает результат sizeof с аргументами U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает sizeof(U)
```

<a id="sym-1621930"></a>

## boost::beast::detail::max_sizeof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/type_traits.hpp, строка 31 · function

```
std::size_t  boost::beast::detail::max_sizeof()
```

AST · строки 31–36

```
33 Возвращает max_sizeof<U0>() > max_sizeof<U1, Us...>() ? max_sizeof<U0>() : max_sizeof<U1, Us...>()
```

<a id="sym-1621931"></a>

## boost::beast::detail::max_alignof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/type_traits.hpp, строка 40 · function

```
std::size_t  boost::beast::detail::max_alignof()
```

Возвращает результат alignof с аргументами U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает alignof(U)
```

<a id="sym-1621932"></a>

## boost::beast::detail::max_alignof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/type_traits.hpp, строка 47 · function

```
std::size_t  boost::beast::detail::max_alignof()
```

AST · строки 47–52

```
49 Возвращает max_alignof<U0>() > max_alignof<U1, Us...>() ? max_alignof<U0>() : max_alignof<U1, Us...>()
```

<a id="sym-1621933"></a>

## boost::beast::detail::launder_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/type_traits.hpp, строка 80 · function

```
T boost::beast::detail::launder_cast(U * u)
```

AST · строки 80–89

```
82 Ветка препроцессора — #if defined(__cpp_lib_launder) && __cpp_lib_launder >= 201606
83   Возвращает std::launder(reinterpret_cast<T>(u))
84   Ветка препроцессора — #elif defined(BOOST_GCC) && BOOST_GCC_VERSION > 80000
85     Возвращает __builtin_launder(reinterpret_cast<T>(u))
86     Ветка препроцессора — #else
87       Возвращает reinterpret_cast<T>(u)
```

<a id="sym-1621934"></a>

## boost::beast::detail::variant::destroy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 39 · function

```
void boost::beast::detail::variant::destroy::operator ()(mp11::mp_size_t<0>)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1621935"></a>

## boost::beast::detail::variant::destroy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 44 · function

```
void boost::beast::detail::variant::destroy::operator ()(I)
```

AST · строки 44–49

```
46 Операция — using T = mp11::mp_at_c<variant, I::value - 1>;
48 Вызывает detail::launder_cast<T*>(&self.buf_)->~T()
```

<a id="sym-1621936"></a>

## boost::beast::detail::variant::copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 57 · function

```
void boost::beast::detail::variant::copy::operator ()(mp11::mp_size_t<0>)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1621937"></a>

## boost::beast::detail::variant::copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 62 · function

```
void boost::beast::detail::variant::copy::operator ()(I)
```

AST · строки 62–69

```
64 Операция — using T = mp11::mp_at_c<variant, I::value - 1>;
66 Операция — ::new(&self.buf_) T( *detail::launder_cast<T const*>(&other.buf_))
68 Записывает в self.i_ значение I::value
```

<a id="sym-1621938"></a>

## boost::beast::detail::variant::move::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 77 · function

```
void boost::beast::detail::variant::move::operator ()(mp11::mp_size_t<0>)
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1621939"></a>

## boost::beast::detail::variant::move::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 82 · function

```
void boost::beast::detail::variant::move::operator ()(I)
```

AST · строки 82–90

```
84 Операция — using T = mp11::mp_at_c<variant, I::value - 1>;
86 Операция — ::new(&self.buf_) T(std::move( *detail::launder_cast<T*>(&other.buf_)))
88 Вызывает detail::launder_cast<T*>(&other.buf_)->~T()
89 Записывает в self.i_ значение I::value
```

<a id="sym-1621940"></a>

## boost::beast::detail::variant::equals::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 98 · function

```
bool boost::beast::detail::variant::equals::operator ()(mp11::mp_size_t<0>)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–101

```
100 Возвращает true
```

<a id="sym-1621941"></a>

## boost::beast::detail::variant::equals::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 104 · function

```
bool boost::beast::detail::variant::equals::operator ()(I)
```

AST · строки 104–111

```
106 Операция — using T = mp11::mp_at_c<variant, I::value - 1>;
108 Возвращает *detail::launder_cast<T const*>(&self.buf_) == *detail::launder_cast<T const*>(&other.buf_)
```

<a id="sym-1621942"></a>

## boost::beast::detail::variant::destruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 115 · function

```
void boost::beast::detail::variant::destruct()
```

AST · строки 115–121

```
117 Вызывает mp11::mp_with_index< sizeof...(TN) + 1>( i_, destroy{*this})
120 Записывает в i_ значение 0
```

<a id="sym-1621943"></a>

## boost::beast::detail::variant::copy_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 123 · function

```
void boost::beast::detail::variant::copy_construct(variant const & other)
```

AST · строки 123–128

```
125 Вызывает mp11::mp_with_index< sizeof...(TN) + 1>( other.i_, copy{*this, other})
```

<a id="sym-1621944"></a>

## boost::beast::detail::variant::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 130 · function

```
void boost::beast::detail::variant::move_construct(variant & other)
```

AST · строки 130–136

```
132 Вызывает mp11::mp_with_index< sizeof...(TN) + 1>( other.i_, move{*this, other})
135 Записывает в other.i_ значение 0
```

<a id="sym-1621945"></a>

## boost::beast::detail::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 139 · prototype

```
boost::beast::detail::variant::variant()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621946"></a>

## boost::beast::detail::variant::~variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 141 · function

```
boost::beast::detail::variant::~variant()
```

Передаёт управление destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает destruct()
```

<a id="sym-1621947"></a>

## boost::beast::detail::variant::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 147 · function

```
bool boost::beast::detail::variant::operator ==(variant const & other) const
```

AST · строки 147–154

```
149 Если (i_ != other.i_)
150   Возвращает false
151 Возвращает mp11::mp_with_index< sizeof...(TN) + 1>( i_, equals{*this, other})
```

<a id="sym-1621948"></a>

## boost::beast::detail::variant::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 158 · function

```
unsigned char boost::beast::detail::variant::index() const
```

AST · строки 158–161

```
160 Возвращает i_
```

<a id="sym-1621949"></a>

## boost::beast::detail::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 164 · function

```
boost::beast::detail::variant::variant(variant && other)
```

Передаёт управление move_construct с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает move_construct(other)
```

<a id="sym-1621950"></a>

## boost::beast::detail::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 169 · function

```
boost::beast::detail::variant::variant(variant const & other)
```

Передаёт управление copy_construct с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает copy_construct(other)
```

<a id="sym-1621951"></a>

## boost::beast::detail::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 175 · function

```
variant & boost::beast::detail::variant::operator =(variant && other)
```

Границы Ctags · строки 175–183

```
177 Если (this != &other)
179   Вызывает destruct()
180   Вызывает move_construct(other)
182 Возвращает *this
```

<a id="sym-1621952"></a>

## boost::beast::detail::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 185 · function

```
variant & boost::beast::detail::variant::operator =(variant const & other)
```

Границы Ctags · строки 185–194

```
187 Если (this != &other)
189   Вызывает destruct()
190   Вызывает copy_construct(other)
193 Возвращает *this
```

<a id="sym-1621953"></a>

## boost::beast::detail::variant::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 198 · function

```
void boost::beast::detail::variant::emplace(Args &&...args)
```

AST · строки 198–204

```
200 Вызывает destruct()
201 Операция — ::new(&buf_) mp11::mp_at_c<variant, I - 1>( std::forward<Args>(args)...)
203 Записывает в i_ значение I
```

<a id="sym-1621954"></a>

## boost::beast::detail::variant::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 208 · function

```
mp11::mp_at_c<variant,I-1> & boost::beast::detail::variant::get()
```

AST · строки 208–213

```
210 Вызывает BOOST_ASSERT(i_ == I)
211 Возвращает *detail::launder_cast< mp11::mp_at_c<variant, I - 1>*>(&buf_)
```

<a id="sym-1621955"></a>

## boost::beast::detail::variant::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 217 · function

```
mp11::mp_at_c<variant,I-1> const & boost::beast::detail::variant::get() const
```

AST · строки 217–222

```
219 Вызывает BOOST_ASSERT(i_ == I)
220 Возвращает *detail::launder_cast< mp11::mp_at_c<variant, I - 1> const*>(&buf_)
```

<a id="sym-1621956"></a>

## boost::beast::detail::variant::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/variant.hpp, строка 225 · function

```
void boost::beast::detail::variant::reset()
```

Передаёт управление destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает destruct()
```

<a id="sym-1621957"></a>

## boost::beast::detail::varint_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/varint.hpp, строка 26 · function

```
std::size_t boost::beast::detail::varint_size(std::size_t value)
```

AST · строки 26–35

```
28 Объявляет — std::size_t n = 1;
29 Цикл с условием — while(value > 127)
31   Операция — ++n
32   Обновляет value операцией /= с 128
34 Возвращает n
```

<a id="sym-1621958"></a>

## boost::beast::detail::varint_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/varint.hpp, строка 39 · function

```
std::size_t boost::beast::detail::varint_read(FwdIt & first)
```

AST · строки 39–55

```
41 Операция — using value_type = typename std::iterator_traits<FwdIt>::value_type;
43 Вызывает BOOST_STATIC_ASSERT( std::is_integral<value_type>::value && sizeof(value_type) == 1)
46 Объявляет — std::size_t value = 0;
47 Объявляет — std::size_t factor = 1;
48 Цикл с условием — while((*first & 0x80) != 0)
50   Обновляет value операцией += с (*first++ & 0x7f) * factor
51   Обновляет factor операцией *= с 128
53 Обновляет value операцией += с *first++ * factor
54 Возвращает value
```

<a id="sym-1621959"></a>

## boost::beast::detail::varint_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/varint.hpp, строка 59 · function

```
void boost::beast::detail::varint_write(FwdIt & first,std::size_t value)
```

AST · строки 59–73

```
61 Операция — using value_type = typename std::iterator_traits<FwdIt>::value_type;
63 Вызывает BOOST_STATIC_ASSERT( std::is_integral<value_type>::value && sizeof(value_type) == 1)
66 Цикл с условием — while(value > 127)
68   Записывает в *first++ значение static_cast<value_type>( 0x80 | value)
70   Обновляет value операцией /= с 128
72 Записывает в *first++ значение static_cast<value_type>(value)
```

<a id="sym-1621960"></a>

## boost::beast::detail::win32_unicode_path::win32_unicode_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/win32_unicode_path.hpp, строка 31 · function

```
boost::beast::detail::win32_unicode_path::win32_unicode_path(const char * utf8_path,error_code & ec)
```

AST · строки 31–54

```
32 Объявляет — int ret = mb2wide(utf8_path, static_buf_.data(), static_buf_.size());
34 Если (ret == 0)
36   Объявляет — int sz = mb2wide(utf8_path, nullptr, 0);
37   Если (sz == 0)
39     Вызывает ec.assign(boost::winapi::GetLastError(), system_category())
41     Завершает вызов без значения
43   Вызывает dynamic_buf_.resize(sz)
44   Объявляет — int ret2 = mb2wide(utf8_path, dynamic_buf_.data(), dynamic_buf_.size());
47   Если (ret2 == 0)
49     Вызывает ec.assign(boost::winapi::GetLastError(), system_category())
51     Завершает вызов без значения
```

<a id="sym-1621961"></a>

## boost::beast::detail::win32_unicode_path::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/win32_unicode_path.hpp, строка 56 · function

```
WCHAR_ const * boost::beast::detail::win32_unicode_path::c_str() const
```

AST · строки 56–61

```
58 Возвращает dynamic_buf_.empty() ? static_buf_.data() : dynamic_buf_.data()
```

<a id="sym-1621962"></a>

## boost::beast::detail::win32_unicode_path::mb2wide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/win32_unicode_path.hpp, строка 64 · function

```
int boost::beast::detail::win32_unicode_path::mb2wide(const char * utf8_path,WCHAR_ * buf,size_t sz)
```

AST · строки 64–71

```
66 Возвращает boost::winapi::MultiByteToWideChar( boost::winapi::CP_UTF8_, boost::winapi::MB_ERR_INVALID_CHARS_, utf8_path, -1, buf, static_cast<int>(sz))
```

<a id="sym-1621963"></a>

## boost::beast::detail::execution_work_guard::execution_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/work_guard.hpp, строка 50 · function

```
boost::beast::detail::execution_work_guard::execution_work_guard(Executor const & exec)
```

AST · строки 50–54

```
51 Инициализирует — : ex_(net::prefer(exec, net::execution::outstanding_work.tracked))
52 Пустое тело функции.
```

<a id="sym-1621964"></a>

## boost::beast::detail::execution_work_guard::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/work_guard.hpp, строка 57 · function

```
executor_type boost::beast::detail::execution_work_guard::get_executor() const
```

AST · строки 57–61

```
59 Вызывает BOOST_ASSERT(ex_.has_value())
60 Возвращает *ex_
```

<a id="sym-1621965"></a>

## boost::beast::detail::execution_work_guard::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/work_guard.hpp, строка 63 · function

```
void boost::beast::detail::execution_work_guard::reset()
```

Передаёт управление ex_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает ex_.reset()
```

<a id="sym-1621966"></a>

## boost::beast::detail::make_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detail/work_guard.hpp, строка 93 · function

```
select_work_guard_t<Executor> boost::beast::detail::make_work_guard(Executor const & exec)
```

AST · строки 93–96

```
95 Возвращает select_work_guard_t<Executor>(exec)
```

<a id="sym-1621967"></a>

## boost::beast::detail::is_tls_client_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 84 · prototype

```
boost::tribool boost::beast::detail::is_tls_client_hello(ConstBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621968)

<a id="sym-1621968"></a>

## boost::beast::detail::is_tls_client_hello

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 96 · function

```
boost::tribool boost::beast::detail::is_tls_client_hello(ConstBufferSequence const & buffers)
```

AST · строки 96–169

```
99 Операция — static_assert( net::is_const_buffer_sequence<ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
123 Объявляет — unsigned char buf[9];
124 Объявляет — auto const n = net::buffer_copy( net::mutable_buffer(buf, sizeof(buf)), buffers);
128 Если (n < 1)
129   Возвращает boost::indeterminate
132 Если (buf[0] != 0x16)
133   Возвращает false
136 Если (n < 5)
137   Возвращает boost::indeterminate
140 Объявляет — std::uint32_t const length = (buf[3] << 8) + buf[4];
144 Если (length < 34)
145   Возвращает false
148 Если (n < 6)
149   Возвращает boost::indeterminate
152 Если (buf[5] != 0x01)
153   Возвращает false
156 Если (n < 9)
157   Возвращает boost::indeterminate
160 Объявляет — std::uint32_t const size = (buf[6] << 16) + (buf[7] << 8) + buf[8];
164 Если (size + 4 > length)
165   Возвращает false
168 Возвращает true
```

<a id="sym-1621969"></a>

## boost::beast::detect_ssl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 213 · function

```
bool boost::beast::detect_ssl(SyncReadStream & stream,DynamicBuffer & buffer,error_code & ec)
```

AST · строки 213–264

```
218 Операция — namespace beast = boost::beast;
222 Операция — static_assert( is_sync_read_stream<SyncReadStream>::value, "SyncReadStream type requirements not met");
226 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
231 Цикл — for(;;)
235   Объявляет — auto const result = detail::is_tls_client_hello(buffer.data());
238   Если (! boost::indeterminate(result))
241     Записывает в ec значение {}
242     Возвращает static_cast<bool>(result)
251   Объявляет — std::size_t const bytes_transferred = stream.read_some( buffer.prepare(beast::read_size(buffer, 1536)), ec);
255   Вызывает buffer.commit(bytes_transferred)
258   Если (ec)
259     Выходит из ближайшего цикла или switch — break;
263 Возвращает false
```

<a id="sym-1621970"></a>

## boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 323 · prototype

```
boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (error_code,bool))
```

[Разбор связанной реализации](symbols-1622.md#sym-1621973)

<a id="sym-1621971"></a>

## boost::beast::detail::run_detect_ssl_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 370 · function

```
executor_type boost::beast::detail::run_detect_ssl_op::get_executor() const
```

Возвращает результат stream->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает stream->get_executor()
```

<a id="sym-1621972"></a>

## boost::beast::detail::run_detect_ssl_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 379 · function

```
void boost::beast::detail::run_detect_ssl_op::operator ()(DetectHandler && h,DynamicBuffer * b)
```

AST · строки 379–388

```
383 Вызывает detect_ssl_op< typename std::decay<DetectHandler>::type, AsyncReadStream, DynamicBuffer>( std::forward<DetectHandler>(h), *stream, *b)
```

<a id="sym-1621973"></a>

## boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 402 · function

```
boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (error_code,bool))
```

Границы Ctags · строки 402–439

```
410 Операция — static_assert( is_async_read_stream<AsyncReadStream>::value, "SyncReadStream type requirements not met");
414 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
433 Возвращает net::async_initiate< CompletionToken, void(error_code, bool)>( detail::run_detect_ssl_op<AsyncReadStream>{&stream}, token, &buffer)
```

<a id="sym-1621974"></a>

## boost::beast::detail::detect_ssl_op::detect_ssl_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 494 · prototype

```
boost::beast::detail::detect_ssl_op::detect_ssl_op(detect_ssl_op &&)
```

Явное объявление · строки 494–494

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621975"></a>

## boost::beast::detail::detect_ssl_op::detect_ssl_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 501 · function

```
boost::beast::detail::detect_ssl_op::detect_ssl_op(DetectHandler_ && handler,AsyncReadStream & stream,DynamicBuffer & buffer)
```

AST · строки 501–520

```
505 Инициализирует — : beast::async_base< DetectHandler, beast::executor_type<AsyncReadStream>>( std::forward<DetectHandler_>(handler), stream.get_executor()) , stream_(stream) , buffer_(buffer)
519 Вызывает (*this)({}, 0, false)
```

<a id="sym-1621976"></a>

## boost::beast::detail::detect_ssl_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 528 · prototype

```
void boost::beast::detail::detect_ssl_op::operator ()(error_code ec,std::size_t bytes_transferred,bool cont=true)
```

[Разбор связанной реализации](symbols-1622.md#sym-1621977)

Комментарий исходника

```
Our main entry point. This will get called as our
intermediate operations complete. Definition below.

The parameter `cont` indicates if we are being called subsequently
from the original invocation
```

<a id="sym-1621977"></a>

## boost::beast::detail::detect_ssl_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/detect_ssl.hpp, строка 556 · function

```
void boost::beast::detail::detect_ssl_op::operator ()(error_code ec,std::size_t bytes_transferred,bool cont)
```

AST с фрагментами · строки 556–655

```
558 Операция — namespace beast = boost::beast;
561 Вложенное определение — reenter(*this)
623 Если (! cont)
628   Записывает в ec_ значение ec
636   Операция — yield { BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_detect_ssl"))
642   Вызывает stream_.async_read_some(buffer_.prepare(0), std::move(*this))
646 Вызывает BOOST_BEAST_ASSIGN_EC(ec, ec_)
```

<a id="sym-1621978"></a>

## boost::beast::generic_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/error.hpp, строка 32 · prototype

```
error_category const & boost::beast::generic_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621979"></a>

## boost::beast::system_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/error.hpp, строка 40 · prototype

```
error_category const & boost::beast::system_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621980"></a>

## boost::beast::file_posix::native_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 49 · prototype

```
BOOST_BEAST_DECL int boost::beast::file_posix::native_close(int & fd)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 76](symbols-1623.md#sym-1622328) · [строка 91](symbols-1623.md#sym-1622330) · [строка 101](symbols-1623.md#sym-1622331) · [строка 197](symbols-1623.md#sym-1622333)

<a id="sym-1621981"></a>

## boost::beast::file_posix::~file_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 63 · prototype

```
BOOST_BEAST_DECL boost::beast::file_posix::~file_posix()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621982"></a>

## boost::beast::file_posix::file_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 69 · prototype

```
boost::beast::file_posix::file_posix()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621983"></a>

## boost::beast::file_posix::file_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 76 · prototype

```
BOOST_BEAST_DECL boost::beast::file_posix::file_posix(file_posix && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621984"></a>

## boost::beast::file_posix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 83 · prototype

```
BOOST_BEAST_DECL file_posix & boost::beast::file_posix::operator =(file_posix && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621985"></a>

## boost::beast::file_posix::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 87 · function

```
native_handle_type boost::beast::file_posix::native_handle() const
```

AST · строки 87–90

```
89 Возвращает fd_
```

<a id="sym-1621986"></a>

## boost::beast::file_posix::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 100 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_posix::native_handle(native_handle_type fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621987"></a>

## boost::beast::file_posix::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 104 · function

```
bool boost::beast::file_posix::is_open() const
```

Результат определяет оператор != для левого операнда fd_ и правого операнда -1.

AST · строки 104–107

```
106 Возвращает fd_ != -1
```

<a id="sym-1621988"></a>

## boost::beast::file_posix::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 115 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_posix::close(error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621989"></a>

## boost::beast::file_posix::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 127 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_posix::open(char const * path,file_mode mode,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621990"></a>

## boost::beast::file_posix::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 137 · prototype

```
BOOST_BEAST_DECL std::uint64_t boost::beast::file_posix::size(error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1621991"></a>

## boost::beast::file_posix::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 147 · prototype

```
BOOST_BEAST_DECL std::uint64_t boost::beast::file_posix::pos(error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1621992"></a>

## boost::beast::file_posix::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 157 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_posix::seek(std::uint64_t offset,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621993"></a>

## boost::beast::file_posix::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 169 · prototype

```
BOOST_BEAST_DECL std::size_t boost::beast::file_posix::read(void * buffer,std::size_t n,error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1621994"></a>

## boost::beast::file_posix::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_posix.hpp, строка 181 · prototype

```
BOOST_BEAST_DECL std::size_t boost::beast::file_posix::write(void const * buffer,std::size_t n,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621995"></a>

## boost::beast::file_stdio::~file_stdio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 43 · prototype

```
BOOST_BEAST_DECL boost::beast::file_stdio::~file_stdio()
```

Реализация для этой записи пока не установлена.

<a id="sym-1621996"></a>

## boost::beast::file_stdio::file_stdio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 49 · prototype

```
boost::beast::file_stdio::file_stdio()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1621997"></a>

## boost::beast::file_stdio::file_stdio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 56 · prototype

```
BOOST_BEAST_DECL boost::beast::file_stdio::file_stdio(file_stdio && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621998"></a>

## boost::beast::file_stdio::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 63 · prototype

```
BOOST_BEAST_DECL file_stdio & boost::beast::file_stdio::operator =(file_stdio && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1621999"></a>

## boost::beast::file_stdio::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 67 · function

```
std::FILE * boost::beast::file_stdio::native_handle() const
```

AST · строки 67–70

```
69 Возвращает f_
```

<a id="sym-1622000"></a>

## boost::beast::file_stdio::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 80 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_stdio::native_handle(std::FILE * f)
```

Реализация для этой записи пока не установлена.

