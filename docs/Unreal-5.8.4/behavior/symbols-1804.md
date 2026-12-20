# Записи 1803001–1804000

[По модулям](README.md) · [Предыдущий том](symbols-1803.md) · [Следующий том](symbols-1805.md)

<a id="sym-1803001"></a>

## Eigen::TensorEvaluator::EvalShardedByInnerDimContext::blockSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1433 · function

```
Index Eigen::TensorEvaluator::EvalShardedByInnerDimContext::blockSize(Index k,int num_threads)
```

AST · строки 1433–1444

```
1434 Объявляет — const auto round_up = [=](Index index) -> Index { const Index kmultiple = packet_size <= 8 ? 8 : packet_size; return divup<Index>(index, kmultiple) * kmultiple; };
1439 Объявляет — const Index target_block_size = round_up(divup<Index>(k, num_threads));
1440 Объявляет — const Index desired_min_block_size = 12 * packet_size;
1442 Возвращает numext::mini<Index>( k, numext::maxi<Index>(desired_min_block_size, target_block_size))
```

<a id="sym-1803002"></a>

## Eigen::TensorEvaluator::EvalShardedByInnerDimContext::blockSize::__anon1ec95ad10702

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1434 · function

```
Index Eigen::TensorEvaluator::EvalShardedByInnerDimContext::blockSize::__anon1ec95ad10702(Index index)
```

Лямбда AST · строки 1434–1437

```
1434 Захват лямбды — [=]
1435 Объявляет — const Index kmultiple = packet_size <= 8 ? 8 : packet_size;
1436 Возвращает divup<Index>(index, kmultiple) * kmultiple
```

<a id="sym-1803003"></a>

## Eigen::TensorEvaluator::EvalShardedByInnerDimContext::EvalShardedByInnerDimContext

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1446 · prototype

```
Eigen::TensorEvaluator::EvalShardedByInnerDimContext::EvalShardedByInnerDimContext(const EvalShardedByInnerDimContext &)
```

Явное объявление · строки 1446–1446

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1803004"></a>

## Eigen::TensorEvaluator::EvalShardedByInnerDimContext::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1447 · prototype

```
void Eigen::TensorEvaluator::EvalShardedByInnerDimContext::operator =(const EvalShardedByInnerDimContext &)
```

Явное объявление · строки 1447–1447

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1803005"></a>

## Eigen::TensorEvaluator::shardByCol

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1456 · function

```
bool Eigen::TensorEvaluator::shardByCol(Index m,Index n,Index num_threads)
```

AST · строки 1456–1481

```
1463 Если (m / num_threads >= Traits::nr && // and not enough data for vectorization over columns (n / num_threads < Traits::nr || // ... or barely enough data for vectorization over columns, // but it is not evenly dividable across threads (n / num_threads < 4 * Traits::nr && (n % (num_threads * Traits::nr)) != 0 && // ... and it is evenly dividable across threads for rows ((m % (num_threads * Traits::nr)) == 0 || // .. or it is not evenly dividable for both dimensions but // there is much more data over rows so that corner effects are // mitigated. (m / n >= 6)))))
1476   Возвращает false
1479 Если (n / num_threads < 16 * Traits::nr && m > n * 32)
1479   Возвращает false
1480 Возвращает true
```

<a id="sym-1803006"></a>

## Eigen::TensorEvaluator::coarsenM

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1483 · function

```
Index Eigen::TensorEvaluator::coarsenM(Index m,Index n,Index bm,Index bn,Index bk,Index gn,int num_threads,bool shard_by_col) const
```

AST · строки 1483–1505

```
1485 Объявляет — Index gm = 1;
1486 Объявляет — Index gm1 = 1;
1487 Объявляет — Index nm0 = divup(m, bm);
1488 Объявляет — Index nm1 = nm0;
1489 Цикл — for (;;)
1493   Цикл с условием — while (gm1 <= nm0 && nm1 == divup(nm0, gm1))
1493     Операция — gm1++
1494   Если (gm1 > nm0)
1494     Выходит из ближайшего цикла или switch — break;
1496   Объявляет — int res = checkGrain(m, n, bm, bn, bk, gm1, gn, gm, gn, num_threads, shard_by_col);
1498   Если (res < 0)
1498     Выходит из ближайшего цикла или switch — break;
1499   Записывает в nm1 значение divup(nm0, gm1)
1500   Если (res == 0)
1500     Переходит к следующей итерации — continue;
1502   Записывает в gm значение gm1
1504 Возвращает gm
```

<a id="sym-1803007"></a>

## Eigen::TensorEvaluator::coarsenN

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1507 · function

```
Index Eigen::TensorEvaluator::coarsenN(Index m,Index n,Index bm,Index bn,Index bk,Index gm,int num_threads,bool shard_by_col) const
```

AST · строки 1507–1524

```
1509 Объявляет — Index gn = 1;
1510 Объявляет — Index gn1 = 1;
1511 Объявляет — Index nn0 = divup(n, bn);
1512 Объявляет — Index nn1 = nn0;
1513 Цикл — for (;;)
1514   Цикл с условием — while (gn1 <= nn0 && nn1 == divup(nn0, gn1))
1514     Операция — gn1++
1515   Если (gn1 > nn0)
1515     Выходит из ближайшего цикла или switch — break;
1516   Объявляет — int res = checkGrain(m, n, bm, bn, bk, gm, gn1, gm, gn, num_threads, shard_by_col);
1518   Если (res < 0)
1518     Выходит из ближайшего цикла или switch — break;
1519   Записывает в nn1 значение divup(nn0, gn1)
1520   Если (res == 0)
1520     Переходит к следующей итерации — continue;
1521   Записывает в gn значение gn1
1523 Возвращает gn
```

<a id="sym-1803008"></a>

## Eigen::TensorEvaluator::checkGrain

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1528 · function

```
int Eigen::TensorEvaluator::checkGrain(Index m,Index n,Index bm,Index bn,Index bk,Index gm,Index gn,Index oldgm,Index oldgn,int num_threads,bool shard_by_col) const
```

AST · строки 1528–1556

```
1531 Объявляет — const TensorOpCost cost = contractionCost(bm * gm, bn * gn, bm, bn, bk, shard_by_col, true);
1533 Объявляет — double taskSize = TensorCostModel<ThreadPoolDevice>::taskSize( static_cast<double>(bm) * gm * bn * gn, cost);
1537 Если (taskSize < 1)
1537   Возвращает 1
1539 Если (taskSize > 2)
1539   Возвращает -1
1546 Объявляет — Index nm0 = divup(m, bm);
1547 Объявляет — Index nn0 = divup(n, bn);
1548 Объявляет — Index new_tasks = divup(nm0, gm) * divup(nn0, gn);
1549 Объявляет — double new_parallelism = static_cast<double>(new_tasks) / (divup<int>(new_tasks, num_threads) * num_threads);
1551 Объявляет — Index old_tasks = divup(nm0, oldgm) * divup(nn0, oldgn);
1552 Объявляет — double old_parallelism = static_cast<double>(old_tasks) / (divup<int>(old_tasks, num_threads) * num_threads);
1554 Если (new_parallelism > old_parallelism || new_parallelism == 1)
1554   Возвращает 1
1555 Возвращает 0
```

<a id="sym-1803009"></a>

## Eigen::TensorEvaluator::contractionCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1558 · function

```
TensorOpCost Eigen::TensorEvaluator::contractionCost(Index m,Index n,Index bm,Index bn,Index bk,bool shard_by_col,bool prepacked) const
```

AST · строки 1558–1585

```
1560 Объявляет — const int packed_size = std::min<int>(PacketType<LhsScalar, Device>::size, PacketType<RhsScalar, Device>::size);
1562 Объявляет — const int output_packet_size = internal::unpacket_traits<PacketReturnType>::size;
1563 Объявляет — const double kd = static_cast<double>(bk);
1564 Объявляет — double compute_bandwidth = computeBandwidth(false, bm, bn, bk);
1566 Объявляет — TensorOpCost cost = TensorOpCost(0, 0, kd * compute_bandwidth, true, packed_size);
1568 Обновляет cost операцией += с TensorOpCost(0, sizeof(CoeffReturnType), 0, true, output_packet_size)
1569 Если (prepacked)
1573   Возвращает cost
1576 Объявляет — TensorOpCost lhsCost = this->m_leftImpl.costPerCoeff(true) * (kd / n);
1577 Объявляет — TensorOpCost rhsCost = this->m_rightImpl.costPerCoeff(true) * (kd / m);
1580 Если (shard_by_col)
1581   Вызывает lhsCost.dropMemoryCost()
1582 Иначе
1583   Вызывает rhsCost.dropMemoryCost()
1584 Возвращает cost + lhsCost + rhsCost
```

<a id="sym-1803010"></a>

## Eigen::TensorEvaluator::shardByInnerDim

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1589 · function

```
bool Eigen::TensorEvaluator::shardByInnerDim(Index m,Index n,Index k,int num_threads,int num_threads_by_k)
```

AST · строки 1589–1612

```
1591 Объявляет — std::ptrdiff_t bufsize = m * n * sizeof(Scalar);
1592 Объявляет — bool shard_by_k = false;
1593 Если (n == 1 || // If mat*vec or... num_threads_by_k < 2 || // running single threaded or... num_threads_by_k < num_threads || // sharding by k gives less parallelism or... bufsize > l3CacheSize() / num_threads_by_k || // need more buffer space // than L3 cache or... k / num_threads_by_k < 2 * Traits::nr)
1600   Записывает в shard_by_k значение false
1601 Иначе
1601   Если (numext::maxi(m, n) / num_threads < Traits::nr || // both other dimensions are tiny or... // k per thread is not small and... (k / num_threads_by_k > 8 * Traits::nr && // one of the outer dimensions is tiny or sharding by k offers // more parallelism. (numext::mini(m, n) < 2 * Traits::nr || num_threads_by_k > num_threads)))
1609     Записывает в shard_by_k значение true
1611 Возвращает shard_by_k
```

<a id="sym-1803011"></a>

## Eigen::TensorEvaluator::contractionCostPerInnerDim

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1614 · function

```
TensorOpCost Eigen::TensorEvaluator::contractionCostPerInnerDim(Index m,Index n,Index k) const
```

AST · строки 1614–1626

```
1616 Объявляет — const int output_packet_size = internal::unpacket_traits<PacketReturnType>::size;
1617 Объявляет — TensorOpCost cost(0, 0, (computeBandwidth(true, m, n, k) * m) * n, true, output_packet_size);
1619 Обновляет cost операцией += с TensorOpCost(0, sizeof(CoeffReturnType), 0, true, output_packet_size)
1620 Объявляет — TensorOpCost lhsCost = this->m_leftImpl.costPerCoeff(true) * m;
1621 Объявляет — TensorOpCost rhsCost = this->m_rightImpl.costPerCoeff(true) * n;
1624 Вызывает lhsCost.dropMemoryCost()
1625 Возвращает cost + lhsCost + rhsCost
```

<a id="sym-1803012"></a>

## Eigen::TensorEvaluator::numThreadsInnerDim

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1628 · function

```
int Eigen::TensorEvaluator::numThreadsInnerDim(Index m,Index n,Index k) const
```

AST · строки 1628–1651

```
1629 Объявляет — const int output_packet_size = internal::unpacket_traits<PacketReturnType>::size;
1630 Объявляет — TensorOpCost cost = contractionCostPerInnerDim(m, n, k);
1631 Объявляет — double total_parallel_cost = TensorCostModel<ThreadPoolDevice>::totalCost(k, cost);
1635 Объявляет — double reduction_cost = TensorCostModel<ThreadPoolDevice>::totalCost( m * n, TensorOpCost(2, 1, 1, true, output_packet_size));
1637 Объявляет — int num_threads = 1;
1638 Объявляет — double min_cost = total_parallel_cost;
1639 Объявляет — double kPerThreadOverHead = 3000;
1640 Объявляет — double kFixedOverHead = 100000;
1641 Цикл — for (int nt = 2; nt <= this->m_device.numThreads(); nt += 2)
1642   Объявляет — double sequential_cost = kFixedOverHead + nt * (reduction_cost + kPerThreadOverHead);
1644   Объявляет — double parallel_cost = total_parallel_cost / nt + sequential_cost;
1645   Если (parallel_cost < min_cost)
1646     Записывает в num_threads значение nt
1647     Записывает в min_cost значение parallel_cost
1650 Возвращает num_threads
```

<a id="sym-1803013"></a>

## Eigen::TensorEvaluator::computeBandwidth

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorContractionThreadPool.h, строка 1653 · function

```
double Eigen::TensorEvaluator::computeBandwidth(bool shard_by_col,Index bm,Index bn,Index bk) const
```

AST · строки 1653–1672

```
1658 Объявляет — double computeBandwidth = bk == 1 ? 4.0 : (shard_by_col ? bn : bm) < Traits::nr || (shard_by_col ? bm : bn) < Traits::mr ? 2.0 : 0.5;
1664 Ветка препроцессора — #ifndef EIGEN_VECTORIZE_FMA
1669   Если (computeBandwidth == 0.5)
1669     Записывает в computeBandwidth значение 1.0
1671 Возвращает computeBandwidth
```

<a id="sym-1803014"></a>

## Eigen::PacketConverter::PacketConverter

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 59 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PacketConverter::PacketConverter(const TensorEvaluator & impl)
```

AST · строки 59–60

```
60 Инициализирует — : m_impl(impl)
60 Пустое тело функции.
```

<a id="sym-1803015"></a>

## Eigen::PacketConverter::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 63 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TgtPacket Eigen::PacketConverter::packet(Index index) const
```

AST · строки 63–65

```
64 Возвращает internal::pcast<SrcPacket, TgtPacket>(m_impl.template packet<LoadMode>(index))
```

<a id="sym-1803016"></a>

## Eigen::PacketConverter::PacketConverter

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 75 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PacketConverter::PacketConverter(const TensorEvaluator & impl)
```

AST · строки 75–76

```
76 Инициализирует — : m_impl(impl)
76 Пустое тело функции.
```

<a id="sym-1803017"></a>

## Eigen::PacketConverter::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 79 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TgtPacket Eigen::PacketConverter::packet(Index index) const
```

AST · строки 79–86

```
80 Объявляет — const int SrcPacketSize = internal::unpacket_traits<SrcPacket>::size;
82 Объявляет — SrcPacket src1 = m_impl.template packet<LoadMode>(index);
83 Объявляет — SrcPacket src2 = m_impl.template packet<LoadMode>(index + SrcPacketSize);
84 Объявляет — TgtPacket result = internal::pcast<SrcPacket, TgtPacket>(src1, src2);
85 Возвращает result
```

<a id="sym-1803018"></a>

## Eigen::PacketConverter::PacketConverter

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 95 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PacketConverter::PacketConverter(const TensorEvaluator & impl)
```

AST · строки 95–96

```
96 Инициализирует — : m_impl(impl)
96 Пустое тело функции.
```

<a id="sym-1803019"></a>

## Eigen::PacketConverter::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 99 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TgtPacket Eigen::PacketConverter::packet(Index index) const
```

AST · строки 99–108

```
100 Объявляет — const int SrcPacketSize = internal::unpacket_traits<SrcPacket>::size;
102 Объявляет — SrcPacket src1 = m_impl.template packet<LoadMode>(index);
103 Объявляет — SrcPacket src2 = m_impl.template packet<LoadMode>(index + SrcPacketSize);
104 Объявляет — SrcPacket src3 = m_impl.template packet<LoadMode>(index + 2 * SrcPacketSize);
105 Объявляет — SrcPacket src4 = m_impl.template packet<LoadMode>(index + 3 * SrcPacketSize);
106 Объявляет — TgtPacket result = internal::pcast<SrcPacket, TgtPacket>(src1, src2, src3, src4);
107 Возвращает result
```

<a id="sym-1803020"></a>

## Eigen::PacketConverter::PacketConverter

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 117 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PacketConverter::PacketConverter(const TensorEvaluator & impl)
```

AST · строки 117–118

```
118 Инициализирует — : m_impl(impl)
118 Пустое тело функции.
```

<a id="sym-1803021"></a>

## Eigen::PacketConverter::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 121 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TgtPacket Eigen::PacketConverter::packet(Index index) const
```

AST · строки 121–134

```
122 Объявляет — const int SrcPacketSize = internal::unpacket_traits<SrcPacket>::size;
124 Объявляет — SrcPacket src1 = m_impl.template packet<LoadMode>(index);
125 Объявляет — SrcPacket src2 = m_impl.template packet<LoadMode>(index + 1 * SrcPacketSize);
126 Объявляет — SrcPacket src3 = m_impl.template packet<LoadMode>(index + 2 * SrcPacketSize);
127 Объявляет — SrcPacket src4 = m_impl.template packet<LoadMode>(index + 3 * SrcPacketSize);
128 Объявляет — SrcPacket src5 = m_impl.template packet<LoadMode>(index + 4 * SrcPacketSize);
129 Объявляет — SrcPacket src6 = m_impl.template packet<LoadMode>(index + 5 * SrcPacketSize);
130 Объявляет — SrcPacket src7 = m_impl.template packet<LoadMode>(index + 6 * SrcPacketSize);
131 Объявляет — SrcPacket src8 = m_impl.template packet<LoadMode>(index + 7 * SrcPacketSize);
132 Объявляет — TgtPacket result = internal::pcast<SrcPacket, TgtPacket>(src1, src2, src3, src4, src5, src6, src7, src8);
133 Возвращает result
```

<a id="sym-1803022"></a>

## Eigen::PacketConverter::PacketConverter

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 143 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PacketConverter::PacketConverter(const TensorEvaluator & impl)
```

AST · строки 143–144

```
144 Инициализирует — : m_impl(impl), m_maxIndex(impl.dimensions().TotalSize())
144 Пустое тело функции.
```

<a id="sym-1803023"></a>

## Eigen::PacketConverter::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 147 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TgtPacket Eigen::PacketConverter::packet(Index index) const
```

AST с фрагментами · строки 147–168

```
148 Объявляет — const int SrcPacketSize = internal::unpacket_traits<SrcPacket>::size;
152 Если (m_impl.data() && (index + SrcPacketSize < m_maxIndex))
154   Возвращает internal::pcast<SrcPacket, TgtPacket>(m_impl.template packet<Unaligned>(index))
155 Иначе
156   Объявляет — const int TgtPacketSize = internal::unpacket_traits<TgtPacket>::size;
157   Операция — typedef typename internal::unpacket_traits<SrcPacket>::type SrcType;
158   Операция — typedef typename internal::unpacket_traits<TgtPacket>::type TgtType;
159   Объявляет — internal::scalar_cast_op<SrcType, TgtType> converter;
160   Объявляет — EIGEN_ALIGN_MAX typename internal::unpacket_traits<TgtPacket>::type values[TgtPacketSize];
161   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
162   Операция — i < TgtPacketSize
162   Фрагмент с неоднозначным синтаксисом — ++i)
163   Записывает в values[i] значение converter(m_impl.coeff(index+i))
165   Объявляет — TgtPacket rslt = internal::pload<TgtPacket>(values);
166   Возвращает rslt
```

<a id="sym-1803024"></a>

## Eigen::TensorConversionOp::TensorConversionOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 186 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorConversionOp::TensorConversionOp(const XprType & xpr)
```

Границы Ctags · строки 186–187

```
187 Пустое тело функции.
```

<a id="sym-1803025"></a>

## Eigen::TensorConversionOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 191 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorConversionOp::expression() const
```

AST · строки 191–191

```
191 Возвращает m_xpr
```

<a id="sym-1803026"></a>

## Eigen::ConversionSubExprEval::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 198 · function

```
EIGEN_STRONG_INLINE bool Eigen::ConversionSubExprEval::run(Eval & impl,EvalPointerType)
```

AST · строки 198–201

```
199 Вызывает impl.evalSubExprsIfNeeded(NULL)
200 Возвращает true
```

<a id="sym-1803027"></a>

## Eigen::ConversionSubExprEval::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 205 · function

```
EIGEN_STRONG_INLINE bool Eigen::ConversionSubExprEval::run(Eval & impl,EvalPointerType data)
```

Возвращает результат impl.evalSubExprsIfNeeded с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–207

```
206 Возвращает impl.evalSubExprsIfNeeded(data)
```

<a id="sym-1803028"></a>

## Eigen::ConversionSubExprEvalAsync::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 214 · function

```
EIGEN_STRONG_INLINE void Eigen::ConversionSubExprEvalAsync::run(Eval & impl,EvalPointerType,EvalSubExprsCallback done)
```

AST · строки 214–216

```
215 Вызывает impl.evalSubExprsIfNeededAsync(nullptr, std::move(done))
```

<a id="sym-1803029"></a>

## Eigen::ConversionSubExprEvalAsync::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 223 · function

```
EIGEN_STRONG_INLINE void Eigen::ConversionSubExprEvalAsync::run(Eval & impl,EvalPointerType data,EvalSubExprsCallback done)
```

AST · строки 223–225

```
224 Вызывает impl.evalSubExprsIfNeededAsync(data, std::move(done))
```

<a id="sym-1803030"></a>

## Eigen::internal::CoeffConv::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 234 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TargetType Eigen::internal::CoeffConv::run(const TensorEvaluator<ArgType,Device> & impl,Index index)
```

AST · строки 234–237

```
235 Объявляет — internal::scalar_cast_op<SrcType, TargetType> converter;
236 Возвращает converter(impl.coeff(index))
```

<a id="sym-1803031"></a>

## Eigen::internal::CoeffConv::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 243 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TargetType Eigen::internal::CoeffConv::run(const TensorEvaluator<ArgType,Device> & impl,Index index)
```

Возвращает результат impl.coeff с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–245

```
244 Возвращает impl.coeff(index)
```

<a id="sym-1803032"></a>

## Eigen::internal::PacketConv::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 256 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TargetPacket Eigen::internal::PacketConv::run(const TensorEvaluator<ArgType,Device> & impl,Index index)
```

AST с фрагментами · строки 256–265

```
257 Объявляет — internal::scalar_cast_op<SrcType, TargetType> converter;
258 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<TargetType>::type values[PacketSize];
259 Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
260 Операция — i < PacketSize
260 Фрагмент с неоднозначным синтаксисом — ++i)
261 Записывает в values[i] значение converter(impl.coeff(index+i))
263 Объявляет — TargetPacket rslt = internal::pload<TargetPacket>(values);
264 Возвращает rslt
```

<a id="sym-1803033"></a>

## Eigen::internal::PacketConv::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 274 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TargetPacket Eigen::internal::PacketConv::run(const TensorEvaluator<ArgType,Device> & impl,Index index)
```

AST · строки 274–280

```
275 Объявляет — const int SrcCoeffRatio = internal::type_casting_traits<SrcType, TargetType>::SrcCoeffRatio;
276 Объявляет — const int TgtCoeffRatio = internal::type_casting_traits<SrcType, TargetType>::TgtCoeffRatio;
277 Объявляет — PacketConverter<TensorEvaluator<ArgType, Device>, SrcPacket, TargetPacket, SrcCoeffRatio, TgtCoeffRatio> converter(impl);
279 Возвращает converter.template packet<LoadMode>(index)
```

<a id="sym-1803034"></a>

## Eigen::internal::PacketConv::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 289 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TargetPacket Eigen::internal::PacketConv::run(const TensorEvaluator<ArgType,Device> & impl,Index index)
```

AST с фрагментами · строки 289–293

```
290 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<TargetType>::type values[PacketSize];
291 Цикл — for (int i = 0; i < PacketSize; ++i)
291   Записывает в values[i] значение impl.coeff(index+i)
292 Возвращает internal::pload<TargetPacket>(values)
```

<a id="sym-1803035"></a>

## Eigen::internal::PacketConv::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 299 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TargetPacket Eigen::internal::PacketConv::run(const TensorEvaluator<ArgType,Device> & impl,Index index)
```

AST · строки 299–301

```
300 Возвращает impl.template packet<LoadMode>(index)
```

<a id="sym-1803036"></a>

## Eigen::TensorEvaluator::TensorConversionOpBlockFactory::expr

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 354 · function

```
XprType<ArgXprType>::type Eigen::TensorEvaluator::TensorConversionOpBlockFactory::expr(const ArgXprType & expr) const
```

AST с фрагментами · строки 354–356

```
355 Возвращает typename XprType<ArgXprType>::type(expr)
```

<a id="sym-1803037"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 364 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 364–367

```
366 Пустое тело функции.
```

<a id="sym-1803038"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 369 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Возвращает результат m_impl.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 369–369

```
369 Возвращает m_impl.dimensions()
```

<a id="sym-1803039"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 371 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

AST · строки 371–374

```
373 Возвращает ConversionSubExprEval<IsSameType, TensorEvaluator<ArgType, Device>, EvaluatorPointerType>::run(m_impl, data)
```

<a id="sym-1803040"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 378 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType data,EvalSubExprsCallback done)
```

AST · строки 378–383

```
380 Вызывает ConversionSubExprEvalAsync<IsSameType, TensorEvaluator<ArgType, Device>, EvaluatorPointerType, EvalSubExprsCallback>::run(m_impl, data, std::move(done))
```

<a id="sym-1803041"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 386 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает m_impl.cleanup()
```

<a id="sym-1803042"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 391 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 391–394

```
393 Возвращает internal::CoeffConv<SrcType, TargetType, IsSameType>::run(m_impl,index)
```

<a id="sym-1803043"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 398 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 398–410

```
402 Объявляет — const bool Vectorizable = IsSameType ? TensorEvaluator<ArgType, Device>::PacketAccess : int(TensorEvaluator<ArgType, Device>::PacketAccess) & int(internal::type_casting_traits<SrcType, TargetType>::VectorizedCast);
408 Возвращает internal::PacketConv<PacketSourceType, PacketReturnType, LoadMode, Vectorizable, IsSameType>::run(m_impl, index)
```

<a id="sym-1803044"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 413 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 413–425

```
414 Объявляет — const double cast_cost = TensorOpCost::CastCost<SrcType, TargetType>();
415 Если (vectorized)
416   Объявляет — const double SrcCoeffRatio = internal::type_casting_traits<SrcType, TargetType>::SrcCoeffRatio;
418   Объявляет — const double TgtCoeffRatio = internal::type_casting_traits<SrcType, TargetType>::TgtCoeffRatio;
420   Возвращает m_impl.costPerCoeff(vectorized) * (SrcCoeffRatio / PacketSize) + TensorOpCost(0, 0, TgtCoeffRatio * (cast_cost / PacketSize))
422 Иначе
423   Возвращает m_impl.costPerCoeff(vectorized) + TensorOpCost(0, 0, cast_cost)
```

<a id="sym-1803045"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 428 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

Возвращает результат m_impl.getResourceRequirements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–430

```
429 Возвращает m_impl.getResourceRequirements()
```

<a id="sym-1803046"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 433 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 433–437

```
435 Возвращает TensorBlock(m_impl.block(desc, scratch), TensorConversionOpBlockFactory())
```

<a id="sym-1803047"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 439 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 439–439

```
439 Возвращает NULL
```

<a id="sym-1803048"></a>

## Eigen::TensorEvaluator::impl

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 442 · function

```
const TensorEvaluator<ArgType,Device> & Eigen::TensorEvaluator::impl() const
```

Границы Ctags · строки 442–442

```
442 Возвращает m_impl
```

<a id="sym-1803049"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConversion.h, строка 445 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 445–447

```
446 Вызывает m_impl.bind(cgh)
```

<a id="sym-1803050"></a>

## Eigen::internal::IndexMapper::IndexMapper

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 27 · function

```
Eigen::internal::IndexMapper::IndexMapper(const InputDims & input_dims,const array<Index,NumKernelDims> & kernel_dims,const array<Index,NumKernelDims> & indices)
```

AST · строки 27–114

```
30 Объявляет — array<Index, NumDims> dimensions = input_dims;
31 Цикл — for (int i = 0; i < NumKernelDims; ++i)
32   Объявляет — const Index index = indices[i];
33   Объявляет — const Index input_dim = input_dims[index];
34   Объявляет — const Index kernel_dim = kernel_dims[i];
35   Объявляет — const Index result_dim = input_dim - kernel_dim + 1;
36   Записывает в dimensions[index] значение result_dim
39 Объявляет — array<Index, NumDims> inputStrides;
40 Объявляет — array<Index, NumDims> outputStrides;
41 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
42   Записывает в inputStrides[0] значение 1
43   Записывает в outputStrides[0] значение 1
44   Цикл — for (int i = 1; i < NumDims; ++i)
45     Записывает в inputStrides[i] значение inputStrides[i-1] * input_dims[i-1]
46     Записывает в outputStrides[i] значение outputStrides[i-1] * dimensions[i-1]
48 Иначе
49   Записывает в inputStrides[NumDims - 1] значение 1
50   Записывает в outputStrides[NumDims - 1] значение 1
51   Цикл — for (int i = static_cast<int>(NumDims) - 2; i >= 0; --i)
52     Записывает в inputStrides[i] значение inputStrides[i + 1] * input_dims[i + 1]
53     Записывает в outputStrides[i] значение outputStrides[i + 1] * dimensions[i + 1]
57 Объявляет — array<Index, NumDims> gpuInputDimensions;
58 Объявляет — array<Index, NumDims> gpuOutputDimensions;
59 Объявляет — array<Index, NumDims> tmp = dimensions;
60 Объявляет — array<Index, NumDims> ordering;
61 Объявляет — const size_t offset = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - NumKernelDims;
64 Цикл — for (int i = 0; i < NumKernelDims; ++i)
65   Объявляет — const Index index = i + offset;
66   Записывает в ordering[index] значение indices[i]
67   Записывает в tmp[indices[i]] значение -1
68   Записывает в gpuInputDimensions[index] значение input_dims[indices[i]]
69   Записывает в gpuOutputDimensions[index] значение dimensions[indices[i]]
72 Объявляет — int written = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? NumKernelDims : 0;
75 Цикл — for (int i = 0; i < NumDims; ++i)
76   Если (tmp[i] >= 0)
77     Записывает в ordering[written] значение i
78     Записывает в gpuInputDimensions[written] значение input_dims[i]
79     Записывает в gpuOutputDimensions[written] значение dimensions[i]
80     Операция — ++written
84 Цикл — for (int i = 0; i < NumDims; ++i)
85   Записывает в m_inputStrides[i] значение inputStrides[ordering[i]]
86   Записывает в m_outputStrides[i] значение outputStrides[ordering[i]]
89 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
90   Цикл — for (int i = 0; i < NumDims; ++i)
91     Если (i > NumKernelDims)
92       Записывает в m_gpuInputStrides[i] значение m_gpuInputStrides[i - 1] * gpuInputDimensions[i - 1]
94       Записывает в m_gpuOutputStrides[i] значение m_gpuOutputStrides[i - 1] * gpuOutputDimensions[i - 1]
96     Иначе
97       Записывает в m_gpuInputStrides[i] значение 1
98       Записывает в m_gpuOutputStrides[i] значение 1
101 Иначе
102   Цикл — for (int i = NumDims - 1; i >= 0; --i)
103     Если (static_cast<size_t>(i + 1) < offset)
104       Записывает в m_gpuInputStrides[i] значение m_gpuInputStrides[i + 1] * gpuInputDimensions[i + 1]
106       Записывает в m_gpuOutputStrides[i] значение m_gpuOutputStrides[i + 1] * gpuOutputDimensions[i + 1]
108     Иначе
109       Записывает в m_gpuInputStrides[i] значение 1
110       Записывает в m_gpuOutputStrides[i] значение 1
```

<a id="sym-1803051"></a>

## Eigen::internal::IndexMapper::mapGpuInputPlaneToTensorInputOffset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 116 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Index Eigen::internal::IndexMapper::mapGpuInputPlaneToTensorInputOffset(Index p) const
```

AST · строки 116–138

```
117 Объявляет — Index inputIndex = 0;
118 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
119   Цикл — for (int d = NumDims - 1; d > NumKernelDims; --d)
120     Объявляет — const Index idx = p / m_gpuInputStrides[d];
121     Обновляет inputIndex операцией += с idx * m_inputStrides[d]
122     Обновляет p операцией -= с idx * m_gpuInputStrides[d]
124   Обновляет inputIndex операцией += с p * m_inputStrides[NumKernelDims]
125 Иначе
126   Объявляет — std::ptrdiff_t limit = 0;
127   Если (NumKernelDims < NumDims)
128     Записывает в limit значение NumDims - NumKernelDims - 1
130   Цикл — for (int d = 0; d < limit; ++d)
131     Объявляет — const Index idx = p / m_gpuInputStrides[d];
132     Обновляет inputIndex операцией += с idx * m_inputStrides[d]
133     Обновляет p операцией -= с idx * m_gpuInputStrides[d]
135   Обновляет inputIndex операцией += с p * m_inputStrides[limit]
137 Возвращает inputIndex
```

<a id="sym-1803052"></a>

## Eigen::internal::IndexMapper::mapGpuOutputPlaneToTensorOutputOffset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 140 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Index Eigen::internal::IndexMapper::mapGpuOutputPlaneToTensorOutputOffset(Index p) const
```

AST · строки 140–162

```
141 Объявляет — Index outputIndex = 0;
142 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
143   Цикл — for (int d = NumDims - 1; d > NumKernelDims; --d)
144     Объявляет — const Index idx = p / m_gpuOutputStrides[d];
145     Обновляет outputIndex операцией += с idx * m_outputStrides[d]
146     Обновляет p операцией -= с idx * m_gpuOutputStrides[d]
148   Обновляет outputIndex операцией += с p * m_outputStrides[NumKernelDims]
149 Иначе
150   Объявляет — std::ptrdiff_t limit = 0;
151   Если (NumKernelDims < NumDims)
152     Записывает в limit значение NumDims - NumKernelDims - 1
154   Цикл — for (int d = 0; d < limit; ++d)
155     Объявляет — const Index idx = p / m_gpuOutputStrides[d];
156     Обновляет outputIndex операцией += с idx * m_outputStrides[d]
157     Обновляет p операцией -= с idx * m_gpuOutputStrides[d]
159   Обновляет outputIndex операцией += с p * m_outputStrides[limit]
161 Возвращает outputIndex
```

<a id="sym-1803053"></a>

## Eigen::internal::IndexMapper::mapGpuInputKernelToTensorInputOffset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 164 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Index Eigen::internal::IndexMapper::mapGpuInputKernelToTensorInputOffset(Index i) const
```

AST · строки 164–169

```
165 Объявляет — const size_t offset = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - NumKernelDims;
168 Возвращает i * m_inputStrides[offset]
```

<a id="sym-1803054"></a>

## Eigen::internal::IndexMapper::mapGpuOutputKernelToTensorOutputOffset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 171 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Index Eigen::internal::IndexMapper::mapGpuOutputKernelToTensorOutputOffset(Index i) const
```

AST · строки 171–176

```
172 Объявляет — const size_t offset = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - NumKernelDims;
175 Возвращает i * m_outputStrides[offset]
```

<a id="sym-1803055"></a>

## Eigen::internal::IndexMapper::mapGpuInputKernelToTensorInputOffset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 178 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Index Eigen::internal::IndexMapper::mapGpuInputKernelToTensorInputOffset(Index i,Index j) const
```

AST · строки 178–183

```
179 Объявляет — const size_t offset = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - NumKernelDims;
182 Возвращает i * m_inputStrides[offset] + j * m_inputStrides[offset + 1]
```

<a id="sym-1803056"></a>

## Eigen::internal::IndexMapper::mapGpuOutputKernelToTensorOutputOffset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 185 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Index Eigen::internal::IndexMapper::mapGpuOutputKernelToTensorOutputOffset(Index i,Index j) const
```

AST · строки 185–190

```
186 Объявляет — const size_t offset = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - NumKernelDims;
189 Возвращает i * m_outputStrides[offset] + j * m_outputStrides[offset + 1]
```

<a id="sym-1803057"></a>

## Eigen::internal::IndexMapper::mapGpuInputKernelToTensorInputOffset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 192 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Index Eigen::internal::IndexMapper::mapGpuInputKernelToTensorInputOffset(Index i,Index j,Index k) const
```

AST · строки 192–198

```
193 Объявляет — const size_t offset = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - NumKernelDims;
196 Возвращает i * m_inputStrides[offset] + j * m_inputStrides[offset + 1] + k * m_inputStrides[offset + 2]
```

<a id="sym-1803058"></a>

## Eigen::internal::IndexMapper::mapGpuOutputKernelToTensorOutputOffset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 200 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Index Eigen::internal::IndexMapper::mapGpuOutputKernelToTensorOutputOffset(Index i,Index j,Index k) const
```

AST · строки 200–206

```
201 Объявляет — const size_t offset = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - NumKernelDims;
204 Возвращает i * m_outputStrides[offset] + j * m_outputStrides[offset + 1] + k * m_outputStrides[offset + 2]
```

<a id="sym-1803059"></a>

## Eigen::TensorConvolutionOp::TensorConvolutionOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 270 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorConvolutionOp::TensorConvolutionOp(const InputXprType & input,const KernelXprType & kernel,const Indices & dims)
```

Границы Ctags · строки 270–271

```
271 Пустое тело функции.
```

<a id="sym-1803060"></a>

## Eigen::TensorConvolutionOp::indices

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 274 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Indices & Eigen::TensorConvolutionOp::indices() const
```

Границы Ctags · строки 274–274

```
274 Возвращает m_indices
```

<a id="sym-1803061"></a>

## Eigen::TensorConvolutionOp::inputExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 279 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename internal::remove_all<typename InputXprType::Nested>::type & Eigen::TensorConvolutionOp::inputExpression() const
```

AST · строки 279–279

```
279 Возвращает m_input_xpr
```

<a id="sym-1803062"></a>

## Eigen::TensorConvolutionOp::kernelExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 283 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename internal::remove_all<typename KernelXprType::Nested>::type & Eigen::TensorConvolutionOp::kernelExpression() const
```

AST · строки 283–283

```
283 Возвращает m_kernel_xpr
```

<a id="sym-1803063"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 323 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 323–383

```
326 Вызывает EIGEN_STATIC_ASSERT((static_cast<int>(TensorEvaluator<InputArgType, Device>::Layout) == static_cast<int>(TensorEvaluator<KernelArgType, Device>::Layout)), YOU_MADE_A_PROGRAMMING_MISTAKE)
328 Объявляет — const typename TensorEvaluator<InputArgType, Device>::Dimensions& input_dims = m_inputImpl.dimensions();
329 Объявляет — const typename TensorEvaluator<KernelArgType, Device>::Dimensions& kernel_dims = m_kernelImpl.dimensions();
331 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
332   Записывает в m_inputStride[0] значение 1
333   Цикл — for (int i = 1; i < NumDims; ++i)
334     Записывает в m_inputStride[i] значение m_inputStride[i - 1] * input_dims[i - 1]
336 Иначе
337   Записывает в m_inputStride[NumDims - 1] значение 1
338   Цикл — for (int i = NumDims - 2; i >= 0; --i)
339     Записывает в m_inputStride[i] значение m_inputStride[i + 1] * input_dims[i + 1]
343 Записывает в m_dimensions значение m_inputImpl.dimensions()
344 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
345   Цикл — for (int i = 0; i < NumKernelDims; ++i)
346     Объявляет — const Index index = op.indices()[i];
347     Объявляет — const Index input_dim = input_dims[index];
348     Объявляет — const Index kernel_dim = kernel_dims[i];
349     Объявляет — const Index result_dim = input_dim - kernel_dim + 1;
350     Записывает в m_dimensions[index] значение result_dim
351     Если (i > 0)
352       Записывает в m_kernelStride[i] значение m_kernelStride[i - 1] * kernel_dims[i - 1]
353     Иначе
354       Записывает в m_kernelStride[0] значение 1
356     Записывает в m_indexStride[i] значение m_inputStride[index]
359   Записывает в m_outputStride[0] значение 1
360   Цикл — for (int i = 1; i < NumDims; ++i)
361     Записывает в m_outputStride[i] значение m_outputStride[i - 1] * m_dimensions[i - 1]
363 Иначе
364   Цикл — for (int i = NumKernelDims - 1; i >= 0; --i)
365     Объявляет — const Index index = op.indices()[i];
366     Объявляет — const Index input_dim = input_dims[index];
367     Объявляет — const Index kernel_dim = kernel_dims[i];
368     Объявляет — const Index result_dim = input_dim - kernel_dim + 1;
369     Записывает в m_dimensions[index] значение result_dim
370     Если (i < NumKernelDims - 1)
371       Записывает в m_kernelStride[i] значение m_kernelStride[i + 1] * kernel_dims[i + 1]
372     Иначе
373       Записывает в m_kernelStride[NumKernelDims - 1] значение 1
375     Записывает в m_indexStride[i] значение m_inputStride[index]
378   Записывает в m_outputStride[NumDims - 1] значение 1
379   Цикл — for (int i = NumDims - 2; i >= 0; --i)
380     Записывает в m_outputStride[i] значение m_outputStride[i + 1] * m_dimensions[i + 1]
```

<a id="sym-1803064"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 385 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 385–385

```
385 Возвращает m_dimensions
```

<a id="sym-1803065"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 387 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(Scalar *)
```

AST · строки 387–391

```
388 Вызывает m_inputImpl.evalSubExprsIfNeeded(NULL)
389 Вызывает preloadKernel()
390 Возвращает true
```

<a id="sym-1803066"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 392 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 392–399

```
393 Вызывает m_inputImpl.cleanup()
394 Если (m_local_kernel)
395   Вызывает m_device.deallocate((void*)m_kernel)
396   Записывает в m_local_kernel значение false
398 Записывает в m_kernel значение NULL
```

<a id="sym-1803067"></a>

## Eigen::TensorEvaluator::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 401 · function

```
void Eigen::TensorEvaluator::evalTo(typename XprType::Scalar * buffer)
```

AST · строки 401–407

```
402 Вызывает evalSubExprsIfNeeded(NULL)
403 Цикл — for (int i = 0; i < dimensions().TotalSize(); ++i)
404   Обновляет buffer[i] операцией += с coeff(i)
406 Вызывает cleanup()
```

<a id="sym-1803068"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 409 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 409–414

```
411 Объявляет — CoeffReturnType result = CoeffReturnType(0);
412 Вызывает convolve(firstInput(index), 0, NumKernelDims-1, result)
413 Возвращает result
```

<a id="sym-1803069"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 417 · function

```
EIGEN_DEVICE_FUNC PacketReturnType Eigen::TensorEvaluator::packet(const Index index) const
```

AST с фрагментами · строки 417–459

```
419 Объявляет — Index indices[2] = {index, index+PacketSize-1};
420 Объявляет — Index startInputs[2] = {0, 0};
421 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
422   Цикл — for (int i = NumDims - 1; i > 0; --i)
423     Объявляет — const Index idx0 = indices[0] / m_outputStride[i];
424     Объявляет — const Index idx1 = indices[1] / m_outputStride[i];
425     Обновляет startInputs[0] операцией += с idx0 * m_inputStride[i]
426     Обновляет startInputs[1] операцией += с idx1 * m_inputStride[i]
427     Обновляет indices[0] операцией -= с idx0 * m_outputStride[i]
428     Обновляет indices[1] операцией -= с idx1 * m_outputStride[i]
430 Иначе
431   Цикл — for (int i = 0; i < NumDims - 1; ++i)
432     Объявляет — const Index idx0 = indices[0] / m_outputStride[i];
433     Объявляет — const Index idx1 = indices[1] / m_outputStride[i];
434     Обновляет startInputs[0] операцией += с idx0 * m_inputStride[i]
435     Обновляет startInputs[1] операцией += с idx1 * m_inputStride[i]
436     Обновляет indices[0] операцией -= с idx0 * m_outputStride[i]
437     Обновляет indices[1] операцией -= с idx1 * m_outputStride[i]
440 Обновляет startInputs[0] операцией += с indices[0]
441 Обновляет startInputs[1] операцией += с indices[1]
443 Если (startInputs[1]-startInputs[0] == PacketSize-1)
444   Объявляет — PacketReturnType result = internal::pset1<PacketReturnType>(0);
445   Вызывает convolvePacket(startInputs[0], 0, NumKernelDims-1, result)
446   Возвращает result
447 Иначе
448   Объявляет — EIGEN_ALIGN_MAX Scalar data[PacketSize];
449   Записывает в data[0] значение Scalar(0)
450   Вызывает convolve(startInputs[0], 0, NumKernelDims-1, data[0])
451   Цикл — for (int i = 1; i < PacketSize-1; ++i)
452     Записывает в data[i] значение Scalar(0)
453     Вызывает convolve(firstInput(index+i), 0, NumKernelDims-1, data[i])
455   Записывает в data[PacketSize-1] значение Scalar(0)
456   Вызывает convolve(startInputs[1], 0, NumKernelDims-1, data[PacketSize-1])
457   Возвращает internal::pload<PacketReturnType>(data)
```

<a id="sym-1803070"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 462 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 462–476

```
463 Объявляет — const double kernel_size = m_kernelImpl.dimensions().TotalSize();
465 Объявляет — const double convolve_compute_cost = TensorOpCost::AddCost<Scalar>() + TensorOpCost::MulCost<Scalar>();
467 Объявляет — const double firstIndex_compute_cost = NumDims * (2 * TensorOpCost::AddCost<Index>() + 2 * TensorOpCost::MulCost<Index>() + TensorOpCost::DivCost<Index>());
471 Возвращает TensorOpCost(0, 0, firstIndex_compute_cost, vectorized, PacketSize) + kernel_size * (m_inputImpl.costPerCoeff(vectorized) + m_kernelImpl.costPerCoeff(vectorized) + TensorOpCost(0, 0, convolve_compute_cost, vectorized, PacketSize))
```

<a id="sym-1803071"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 478 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 478–478

```
478 Возвращает NULL
```

<a id="sym-1803072"></a>

## Eigen::TensorEvaluator::firstInput

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 481 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::firstInput(Index index) const
```

AST · строки 481–498

```
482 Объявляет — Index startInput = 0;
483 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
484   Цикл — for (int i = NumDims - 1; i > 0; --i)
485     Объявляет — const Index idx = index / m_outputStride[i];
486     Обновляет startInput операцией += с idx * m_inputStride[i]
487     Обновляет index операцией -= с idx * m_outputStride[i]
489 Иначе
490   Цикл — for (int i = 0; i < NumDims - 1; ++i)
491     Объявляет — const Index idx = index / m_outputStride[i];
492     Обновляет startInput операцией += с idx * m_inputStride[i]
493     Обновляет index операцией -= с idx * m_outputStride[i]
496 Обновляет startInput операцией += с index
497 Возвращает startInput
```

<a id="sym-1803073"></a>

## Eigen::TensorEvaluator::convolve

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 500 · function

```
EIGEN_DEVICE_FUNC void Eigen::TensorEvaluator::convolve(Index firstIndex,Index firstKernel,int DimIndex,CoeffReturnType & accum) const
```

AST · строки 500–510

```
501 Цикл — for (int j = 0; j < m_kernelImpl.dimensions()[DimIndex]; ++j)
502   Объявляет — const Index input = firstIndex + j * m_indexStride[DimIndex];
503   Объявляет — const Index kernel = firstKernel + j * m_kernelStride[DimIndex];
504   Если (DimIndex > 0)
505     Вызывает convolve(input, kernel, DimIndex-1, accum)
506   Иначе
507     Обновляет accum операцией += с m_inputImpl.coeff(input) * m_kernel[kernel]
```

<a id="sym-1803074"></a>

## Eigen::TensorEvaluator::convolvePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 513 · function

```
EIGEN_DEVICE_FUNC void Eigen::TensorEvaluator::convolvePacket(Index firstIndex,Index firstKernel,int DimIndex,Packet & accum) const
```

AST · строки 513–523

```
514 Цикл — for (int j = 0; j < m_kernelImpl.dimensions()[DimIndex]; ++j)
515   Объявляет — const Index input = firstIndex + j * m_indexStride[DimIndex];
516   Объявляет — const Index kernel = firstKernel + j * m_kernelStride[DimIndex];
517   Если (DimIndex > 0)
518     Вызывает convolvePacket(input, kernel, DimIndex-1, accum)
519   Иначе
520     Записывает в accum значение internal::pmadd<Packet>(m_inputImpl.template packet<Unaligned>(input), internal::pset1<Packet>(m_kernel[kernel]), accum)
```

<a id="sym-1803075"></a>

## Eigen::TensorEvaluator::preloadKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 525 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::preloadKernel()
```

AST · строки 525–543

```
528 Объявляет — const Scalar* in_place = m_kernelImpl.data();
529 Если (in_place)
530   Записывает в m_kernel значение in_place
531   Записывает в m_local_kernel значение false
532 Иначе
533   Объявляет — size_t kernel_sz = m_kernelImpl.dimensions().TotalSize() * sizeof(Scalar);
534   Объявляет — Scalar* local = (Scalar*)m_device.allocate_temp(kernel_sz);
535   Операция — typedef TensorEvalToOp<const KernelArgType> EvalTo;
536   Объявляет — EvalTo evalToTmp(local, m_kernelArg);
537   Объявляет — const bool Vectorize = internal::IsVectorizable<Device, KernelArgType>::value;
538   Вызывает internal::TensorExecutor<const EvalTo, Device, Vectorize>::run(evalToTmp, m_device)
540   Записывает в m_kernel значение local
541   Записывает в m_local_kernel значение true
```

<a id="sym-1803076"></a>

## Eigen::GetKernelSize::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 568 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::GetKernelSize::operator () (const int) const
```

AST · строки 568–570

```
569 Возвращает StaticKernelSize
```

<a id="sym-1803077"></a>

## Eigen::GetKernelSize::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 574 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::GetKernelSize::operator () (const int kernelSize) const
```

AST · строки 574–576

```
575 Возвращает kernelSize
```

<a id="sym-1803078"></a>

## Eigen::EigenConvolutionKernel1D

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 581 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::EigenConvolutionKernel1D(InputEvaluator eval,const internal::IndexMapper<Index,InputDims,1,InputEvaluator::Layout> indexMapper,const float * __restrict kernel,const int numPlanes,const int numX,const int maxX,const int kernelSize,float * buffer)
```

AST с фрагментами · строки 581–629

```
587 Ветка препроцессора — #if defined(EIGEN_HIPCC)
588   Фрагмент с неоднозначным синтаксисом — HIP_DYNAMIC_SHARED(float, s)
589   Ветка препроцессора — #else
590     Объявляет — extern __shared__ float s[];
593 Объявляет — const int first_x = blockIdx.x * maxX;
594 Объявляет — const int last_x = (first_x + maxX < numX ? first_x + maxX : numX) - 1;
595 Объявляет — const int num_x_input = last_x - first_x + GetKernelSize<StaticKernelSize>()(kernelSize);
596 Объявляет — const int num_x_output = last_x - first_x + 1;
598 Объявляет — const int first_plane = blockIdx.y * blockDim.y;
599 Объявляет — const int plane_stride = blockDim.y * gridDim.y;
601 Цикл — for (int p = first_plane + threadIdx.y; p < numPlanes; p += plane_stride)
603   Объявляет — const int plane_input_offset = indexMapper.mapGpuInputPlaneToTensorInputOffset(p);
604   Объявляет — const int plane_kernel_offset = threadIdx.y * num_x_input;
605   Операция — #pragma unroll
606   Цикл — for (int i = threadIdx.x; i < num_x_input; i += blockDim.x)
607     Объявляет — const int tensor_index = plane_input_offset + indexMapper.mapGpuInputKernelToTensorInputOffset(i+first_x);
608     Записывает в s[i + plane_kernel_offset] значение eval.coeff(tensor_index)
611   Вызывает __syncthreads()
614   Объявляет — const int plane_output_offset = indexMapper.mapGpuOutputPlaneToTensorOutputOffset(p);
616   Операция — #pragma unroll
617   Цикл — for (int i = threadIdx.x; i < num_x_output; i += blockDim.x)
618     Объявляет — const int kernel_offset = plane_kernel_offset + i;
619     Объявляет — float result = 0.0f;
620     Операция — #pragma unroll
621     Цикл — for (int k = 0; k < GetKernelSize<StaticKernelSize>()(kernelSize); ++k)
622       Обновляет result операцией += с s[k + kernel_offset] * kernel[k]
624     Объявляет — const int tensor_index = plane_output_offset + indexMapper.mapGpuOutputKernelToTensorOutputOffset(i+first_x);
625     Записывает в buffer[tensor_index] значение result
627   Вызывает __syncthreads()
```

<a id="sym-1803079"></a>

## Eigen::EigenConvolutionKernel2D

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 633 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::EigenConvolutionKernel2D(InputEvaluator eval,const internal::IndexMapper<Index,InputDims,2,InputEvaluator::Layout> indexMapper,const float * __restrict kernel,const int numPlanes,const int numX,const int maxX,const int numY,const int maxY,const int kernelSizeX,const int kernelSizeY,float * buffer)
```

AST с фрагментами · строки 633–701

```
640 Ветка препроцессора — #if defined(EIGEN_HIPCC)
641   Фрагмент с неоднозначным синтаксисом — HIP_DYNAMIC_SHARED(float, s)
642   Ветка препроцессора — #else
643     Объявляет — extern __shared__ float s[];
646 Объявляет — const int first_x = blockIdx.x * maxX;
647 Объявляет — const int last_x = (first_x + maxX < numX ? first_x + maxX : numX) - 1;
648 Объявляет — const int num_x_input = last_x - first_x + GetKernelSize<StaticKernelSizeX>()(kernelSizeX);
649 Объявляет — const int num_x_output = last_x - first_x + 1;
651 Объявляет — const int first_y = blockIdx.y * maxY;
652 Объявляет — const int last_y = (first_y + maxY < numY ? first_y + maxY : numY) - 1;
653 Объявляет — const int num_y_input = last_y - first_y + GetKernelSize<StaticKernelSizeY>()(kernelSizeY);
654 Объявляет — const int num_y_output = last_y - first_y + 1;
656 Объявляет — const int first_plane = blockIdx.z * blockDim.z;
657 Объявляет — const int plane_stride = blockDim.z * gridDim.z;
659 Цикл — for (int p = first_plane + threadIdx.z; p < numPlanes; p += plane_stride)
661   Объявляет — const int plane_input_offset = indexMapper.mapGpuInputPlaneToTensorInputOffset(p);
662   Объявляет — const int plane_kernel_offset = threadIdx.z * num_y_input;
665   Операция — #pragma unroll
666   Цикл — for (int j = threadIdx.y; j < num_y_input; j += blockDim.y)
667     Объявляет — const int input_offset = num_x_input * (j + plane_kernel_offset);
668     Операция — #pragma unroll
669     Цикл — for (int i = threadIdx.x; i < num_x_input; i += blockDim.x)
670       Объявляет — const int tensor_index = plane_input_offset + indexMapper.mapGpuInputKernelToTensorInputOffset(i+first_x, j+first_y);
671       Записывает в s[i + input_offset] значение eval.coeff(tensor_index)
675   Вызывает __syncthreads()
678   Объявляет — const int plane_output_offset = indexMapper.mapGpuOutputPlaneToTensorOutputOffset(p);
680   Операция — #pragma unroll
681   Цикл — for (int j = threadIdx.y; j < num_y_output; j += blockDim.y)
682     Операция — #pragma unroll
683     Цикл — for (int i = threadIdx.x; i < num_x_output; i += blockDim.x)
684       Объявляет — float result = 0.0f;
685       Операция — #pragma unroll
686       Цикл — for (int l = 0; l < GetKernelSize<StaticKernelSizeY>()(kernelSizeY); ++l)
687         Объявляет — const int kernel_offset = kernelSizeX * l;
688         Объявляет — const int input_offset = i + num_x_input * (j + l + plane_kernel_offset);
689         Операция — #pragma unroll
690         Цикл — for (int k = 0; k < GetKernelSize<StaticKernelSizeX>()(kernelSizeX); ++k)
691           Обновляет result операцией += с s[k + input_offset] * kernel[k + kernel_offset]
694       Объявляет — const int tensor_index = plane_output_offset + indexMapper.mapGpuOutputKernelToTensorOutputOffset(i+first_x, j+first_y);
695       Записывает в buffer[tensor_index] значение result
699   Вызывает __syncthreads()
```

<a id="sym-1803080"></a>

## Eigen::EigenConvolutionKernel3D

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 704 · function

```
__global__ EIGEN_HIP_LAUNCH_BOUNDS_1024 void Eigen::EigenConvolutionKernel3D(InputEvaluator eval,const internal::IndexMapper<Index,InputDims,3,InputEvaluator::Layout> indexMapper,const float * __restrict kernel,const size_t numPlanes,const size_t numX,const size_t maxX,const size_t numY,const size_t maxY,const size_t numZ,const size_t maxZ,const size_t kernelSizeX,const size_t kernelSizeY,const size_t kernelSizeZ,float * buffer)
```

AST с фрагментами · строки 704–771

```
712 Ветка препроцессора — #if defined(EIGEN_HIPCC)
713   Фрагмент с неоднозначным синтаксисом — HIP_DYNAMIC_SHARED(float, s)
714   Ветка препроцессора — #else
715     Объявляет — extern __shared__ float s[];
719 Объявляет — const int first_x = blockIdx.x * maxX;
720 Объявляет — const int last_x = (first_x + maxX < numX ? first_x + maxX : numX) - 1;
721 Объявляет — const int num_x_input = last_x - first_x + kernelSizeX;
723 Объявляет — const int first_y = blockIdx.y * maxY;
724 Объявляет — const int last_y = (first_y + maxY < numY ? first_y + maxY : numY) - 1;
725 Объявляет — const int num_y_input = last_y - first_y + kernelSizeY;
727 Объявляет — const int first_z = blockIdx.z * maxZ;
728 Объявляет — const int last_z = (first_z + maxZ < numZ ? first_z + maxZ : numZ) - 1;
729 Объявляет — const int num_z_input = last_z - first_z + kernelSizeZ;
731 Цикл — for (int p = 0; p < numPlanes; ++p)
733   Объявляет — const int plane_input_offset = indexMapper.mapGpuInputPlaneToTensorInputOffset(p);
734   Объявляет — const int plane_kernel_offset = 0;
736   Цикл — for (int k = threadIdx.z; k < num_z_input; k += blockDim.z)
737     Цикл — for (int j = threadIdx.y; j < num_y_input; j += blockDim.y)
738       Цикл — for (int i = threadIdx.x; i < num_x_input; i += blockDim.x)
739         Объявляет — const int tensor_index = plane_input_offset + indexMapper.mapGpuInputKernelToTensorInputOffset(i+first_x, j+first_y, k+first_z);
740         Записывает в s[i + num_x_input * (j + num_y_input * (k + plane_kernel_offset))] значение eval.coeff(tensor_index)
745   Вызывает __syncthreads()
748   Объявляет — const int num_z_output = last_z - first_z + 1;
749   Объявляет — const int num_y_output = last_y - first_y + 1;
750   Объявляет — const int num_x_output = last_x - first_x + 1;
751   Объявляет — const int plane_output_offset = indexMapper.mapGpuOutputPlaneToTensorOutputOffset(p);
753   Цикл — for (int k = threadIdx.z; k < num_z_output; k += blockDim.z)
754     Цикл — for (int j = threadIdx.y; j < num_y_output; j += blockDim.y)
755       Цикл — for (int i = threadIdx.x; i < num_x_output; i += blockDim.x)
756         Объявляет — float result = 0.0f;
757         Цикл — for (int n = 0; n < kernelSizeZ; ++n)
758           Цикл — for (int m = 0; m < kernelSizeY; ++m)
759             Цикл — for (int l = 0; l < kernelSizeX; ++l)
760               Обновляет result операцией += с s[i + l + num_x_input * (j + m + num_y_input * (k + n + plane_kernel_offset))] * kernel[l + kernelSizeX * (m + kernelSizeY * n)]
764         Объявляет — const int tensor_index = plane_output_offset + indexMapper.mapGpuOutputKernelToTensorOutputOffset(i+first_x, j+first_y, k+first_z);
765         Записывает в buffer[tensor_index] значение result
769   Вызывает __syncthreads()
```

<a id="sym-1803081"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 800 · function

```
Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const GpuDevice & device)
```

AST · строки 800–816

```
801 Инициализирует — : m_inputImpl(op.inputExpression(), device), m_kernelImpl(op.kernelExpression(), device), m_kernelArg(op.kernelExpression()), m_indices(op.indices()), m_buf(NULL), m_kernel(NULL), m_local_kernel(false), m_device(device)
803 Вызывает EIGEN_STATIC_ASSERT((static_cast<int>(TensorEvaluator<InputArgType, GpuDevice>::Layout) == static_cast<int>(TensorEvaluator<KernelArgType, GpuDevice>::Layout)), YOU_MADE_A_PROGRAMMING_MISTAKE)
805 Объявляет — const typename TensorEvaluator<InputArgType, GpuDevice>::Dimensions& input_dims = m_inputImpl.dimensions();
806 Объявляет — const typename TensorEvaluator<KernelArgType, GpuDevice>::Dimensions& kernel_dims = m_kernelImpl.dimensions();
808 Записывает в m_dimensions значение m_inputImpl.dimensions()
809 Цикл — for (int i = 0; i < NumKernelDims; ++i)
810   Объявляет — const Index index = op.indices()[i];
811   Объявляет — const Index input_dim = input_dims[index];
812   Объявляет — const Index kernel_dim = kernel_dims[i];
813   Объявляет — const Index result_dim = input_dim - kernel_dim + 1;
814   Записывает в m_dimensions[index] значение result_dim
```

<a id="sym-1803082"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 823 · function

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 823–823

```
823 Возвращает m_dimensions
```

<a id="sym-1803083"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 825 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(Scalar * data)
```

AST · строки 825–836

```
826 Вызывает preloadKernel()
827 Вызывает m_inputImpl.evalSubExprsIfNeeded(NULL)
828 Если (data)
829   Вызывает executeEval(data)
830   Возвращает false
831 Иначе
832   Записывает в m_buf значение (Scalar*)m_device.allocate(dimensions().TotalSize() * sizeof(Scalar))
833   Вызывает executeEval(m_buf)
834   Возвращает true
```

<a id="sym-1803084"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 838 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 838–849

```
839 Вызывает m_inputImpl.cleanup()
840 Если (m_buf)
841   Вызывает m_device.deallocate(m_buf)
842   Записывает в m_buf значение NULL
844 Если (m_local_kernel)
845   Вызывает m_device.deallocate((void*)m_kernel)
846   Записывает в m_local_kernel значение false
848 Записывает в m_kernel значение NULL
```

<a id="sym-1803085"></a>

## Eigen::TensorEvaluator::preloadKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 851 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::preloadKernel()
```

AST · строки 851–869

```
854 Объявляет — const Scalar* in_place = m_kernelImpl.data();
855 Если (in_place)
856   Записывает в m_kernel значение in_place
857   Записывает в m_local_kernel значение false
858 Иначе
859   Объявляет — size_t kernel_sz = m_kernelImpl.dimensions().TotalSize() * sizeof(Scalar);
860   Объявляет — Scalar* local = (Scalar*)m_device.allocate(kernel_sz);
861   Операция — typedef TensorEvalToOp<const KernelArgType> EvalTo;
862   Объявляет — EvalTo evalToTmp(local, m_kernelArg);
863   Объявляет — const bool PacketAccess = internal::IsVectorizable<GpuDevice, KernelArgType>::value;
864   Вызывает internal::TensorExecutor<const EvalTo, GpuDevice, PacketAccess>::run(evalToTmp, m_device)
866   Записывает в m_kernel значение local
867   Записывает в m_local_kernel значение true
```

<a id="sym-1803086"></a>

## Eigen::TensorEvaluator::ceil

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 871 · function

```
unsigned int Eigen::TensorEvaluator::ceil(unsigned int num,unsigned int denom)
```

AST · строки 871–877

```
872 Объявляет — const unsigned int rounded_toward_zero = num / denom;
873 Если (num > rounded_toward_zero * denom)
874   Возвращает rounded_toward_zero + 1
876 Возвращает rounded_toward_zero
```

<a id="sym-1803087"></a>

## Eigen::TensorEvaluator::executeEval

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 879 · function

```
void Eigen::TensorEvaluator::executeEval(Scalar * data) const
```

AST · строки 879–1076

```
880 Операция — typedef typename TensorEvaluator<InputArgType, GpuDevice>::Dimensions InputDims;
882 Объявляет — const int maxSharedMem = m_device.sharedMemPerBlock();
883 Объявляет — const int maxThreadsPerBlock = m_device.maxGpuThreadsPerBlock();
884 Объявляет — const int maxBlocksPerProcessor = m_device.maxGpuThreadsPerMultiProcessor() / maxThreadsPerBlock;
885 Объявляет — const int numMultiProcessors = m_device.getNumGpuMultiProcessors();
886 Объявляет — const int warpSize = 32;
888 Выбор ветви — switch (NumKernelDims)
889   Ветка 1
890     Объявляет — const int kernel_size = m_kernelImpl.dimensions().TotalSize();
892     Объявляет — const int numX = dimensions()[m_indices[0]];
893     Объявляет — const int numP = dimensions().TotalSize() / numX;
894     Объявляет — int maxX;
895     Объявляет — dim3 block_size;
897     Объявляет — const int single_stride_dim = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : m_inputImpl.dimensions().rank() - 1;
901     Если (m_indices[0] == single_stride_dim)
903       Объявляет — const int inner_dim = ((maxSharedMem / (sizeof(Scalar)) - kernel_size + 1 + 31) / 32) * 32;
904       Записывает в maxX значение numext::mini<int>(inner_dim, numX)
905       Объявляет — const int maxP = numext::mini<int>(maxSharedMem / ((kernel_size - 1 + maxX) * sizeof(Scalar)), numP);
906       Записывает в block_size.x значение numext::mini(maxThreadsPerBlock, maxX)
907       Записывает в block_size.y значение numext::mini<int>(maxThreadsPerBlock / block_size.x, maxP)
909     Иначе
911       Объявляет — const int inner_dim = maxSharedMem / ((warpSize + kernel_size) * sizeof(Scalar));
912       Объявляет — const int maxP = numext::mini<int>(inner_dim, numP);
913       Записывает в maxX значение numext::mini<int>(maxSharedMem / (inner_dim * sizeof(Scalar)) - kernel_size + 1, numX)
915       Записывает в block_size.x значение numext::mini(warpSize, maxX)
916       Записывает в block_size.y значение numext::mini<int>(maxThreadsPerBlock/block_size.x, maxP)
919     Объявляет — const int shared_mem = block_size.y * (maxX + kernel_size - 1) * sizeof(Scalar);
920     Вызывает gpu_assert(shared_mem <= maxSharedMem)
922     Объявляет — const int num_x_blocks = ceil(numX, maxX);
923     Объявляет — const int blocksPerProcessor = numext::mini(maxBlocksPerProcessor, maxSharedMem / shared_mem);
924     Объявляет — const int num_y_blocks = ceil(numMultiProcessors * blocksPerProcessor, num_x_blocks);
926     Объявляет — dim3 num_blocks(num_x_blocks, numext::mini<int>(num_y_blocks, ceil(numP, block_size.y)));
931     Объявляет — const array<Index, 1> indices(m_indices[0]);
932     Объявляет — const array<Index, 1> kernel_dims(m_kernelImpl.dimensions()[0]);
933     Объявляет — internal::IndexMapper<Index, InputDims, 1, Layout> indexMapper( m_inputImpl.dimensions(), kernel_dims, indices);
935     Выбор ветви — switch(kernel_size)
936       Ветка 4
937         Вызывает LAUNCH_GPU_KERNEL((EigenConvolutionKernel1D<TensorEvaluator<InputArgType, GpuDevice>, Index, InputDims, 4>), num_blocks, block_size, shared_mem, m_device, m_inputImpl, indexMapper, m_kernel, numP, numX, maxX, 4, data)
938         Выходит из ближайшего цикла или switch — break;
940       Ветка 7
941         Вызывает LAUNCH_GPU_KERNEL((EigenConvolutionKernel1D<TensorEvaluator<InputArgType, GpuDevice>, Index, InputDims, 7>), num_blocks, block_size, shared_mem, m_device, m_inputImpl, indexMapper, m_kernel, numP, numX, maxX, 7, data)
942         Выходит из ближайшего цикла или switch — break;
944       Ветка default
945         Вызывает LAUNCH_GPU_KERNEL((EigenConvolutionKernel1D<TensorEvaluator<InputArgType, GpuDevice>, Index, InputDims, Dynamic>), num_blocks, block_size, shared_mem, m_device, m_inputImpl, indexMapper, m_kernel, numP, numX, maxX, kernel_size, data)
948     Выходит из ближайшего цикла или switch — break;
951   Ветка 2
952     Объявляет — const int idxX = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : 1;
954     Объявляет — const int idxY = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 1 : 0;
956     Объявляет — const int kernel_size_x = m_kernelImpl.dimensions()[idxX];
957     Объявляет — const int kernel_size_y = m_kernelImpl.dimensions()[idxY];
959     Объявляет — const int numX = dimensions()[m_indices[idxX]];
960     Объявляет — const int numY = dimensions()[m_indices[idxY]];
961     Объявляет — const int numP = dimensions().TotalSize() / (numX*numY);
963     Объявляет — const float scaling_factor = sqrtf(static_cast<float>(maxSharedMem) / (sizeof(Scalar) * kernel_size_y * kernel_size_x));
966     Объявляет — int inner_dim = ((static_cast<int>(scaling_factor * kernel_size_x) - kernel_size_x + 1 + 32) / 32) * 32;
967     Объявляет — const int maxX = numext::mini<int>(inner_dim, numX);
968     Объявляет — const int maxY = numext::mini<int>(maxSharedMem / (sizeof(Scalar) * (maxX + kernel_size_x - 1)) - kernel_size_y + 1, numY);
969     Объявляет — const int maxP = numext::mini<int>(maxSharedMem / ((kernel_size_x - 1 + maxX) * (kernel_size_y - 1 + maxY) * sizeof(Scalar)), numP);
971     Объявляет — dim3 block_size;
972     Записывает в block_size.x значение numext::mini(1024, maxX)
973     Записывает в block_size.y значение numext::mini<int>(1024/block_size.x, maxY)
974     Записывает в block_size.z значение numext::mini<int>(1024/(block_size.x*block_size.y), maxP)
976     Объявляет — const int shared_mem = block_size.z * (maxX + kernel_size_x - 1) * (maxY + kernel_size_y - 1) * sizeof(Scalar);
977     Вызывает gpu_assert(shared_mem <= maxSharedMem)
979     Объявляет — const int num_x_blocks = ceil(numX, maxX);
980     Объявляет — const int num_y_blocks = ceil(numY, maxY);
981     Объявляет — const int blocksPerProcessor = numext::mini(maxBlocksPerProcessor, maxSharedMem / shared_mem);
982     Объявляет — const int num_z_blocks = ceil(numMultiProcessors * blocksPerProcessor, num_x_blocks * num_y_blocks);
984     Объявляет — dim3 num_blocks(num_x_blocks, num_y_blocks, numext::mini<int>(num_z_blocks, ceil(numP, block_size.z)));
989     Объявляет — const array<Index, 2> indices(m_indices[idxX], m_indices[idxY]);
990     Объявляет — const array<Index, 2> kernel_dims(m_kernelImpl.dimensions()[idxX], m_kernelImpl.dimensions()[idxY]);
992     Объявляет — internal::IndexMapper<Index, InputDims, 2, Layout> indexMapper( m_inputImpl.dimensions(), kernel_dims, indices);
994     Выбор ветви — switch (kernel_size_x)
995       Ветка 4
996         Выбор ветви — switch (kernel_size_y)
997           Ветка 7
998             Вызывает LAUNCH_GPU_KERNEL((EigenConvolutionKernel2D<TensorEvaluator<InputArgType, GpuDevice>, Index, InputDims, 4, 7>), num_blocks, block_size, shared_mem, m_device, m_inputImpl, indexMapper, m_kernel, numP, numX, maxX, numY, maxY, 4, 7, data)
999             Выходит из ближайшего цикла или switch — break;
1001           Ветка default
1002             Вызывает LAUNCH_GPU_KERNEL((EigenConvolutionKernel2D<TensorEvaluator<InputArgType, GpuDevice>, Index, InputDims, 4, Dynamic>), num_blocks, block_size, shared_mem, m_device, m_inputImpl, indexMapper, m_kernel, numP, numX, maxX, numY, maxY, 4, kernel_size_y, data)
1003             Выходит из ближайшего цикла или switch — break;
1006         Выходит из ближайшего цикла или switch — break;
1008       Ветка 7
1009         Выбор ветви — switch (kernel_size_y)
1010           Ветка 4
1011             Вызывает LAUNCH_GPU_KERNEL((EigenConvolutionKernel2D<TensorEvaluator<InputArgType, GpuDevice>, Index, InputDims, 7, 4>), num_blocks, block_size, shared_mem, m_device, m_inputImpl, indexMapper, m_kernel, numP, numX, maxX, numY, maxY, 7, 4, data)
1012             Выходит из ближайшего цикла или switch — break;
1014           Ветка default
1015             Вызывает LAUNCH_GPU_KERNEL((EigenConvolutionKernel2D<TensorEvaluator<InputArgType, GpuDevice>, Index, InputDims, 7, Dynamic>), num_blocks, block_size, shared_mem, m_device, m_inputImpl, indexMapper, m_kernel, numP, numX, maxX, numY, maxY, 7, kernel_size_y, data)
1016             Выходит из ближайшего цикла или switch — break;
1019         Выходит из ближайшего цикла или switch — break;
1021       Ветка default
1022         Вызывает LAUNCH_GPU_KERNEL((EigenConvolutionKernel2D<TensorEvaluator<InputArgType, GpuDevice>, Index, InputDims, Dynamic, Dynamic>), num_blocks, block_size, shared_mem, m_device, m_inputImpl, indexMapper, m_kernel, numP, numX, maxX, numY, maxY, kernel_size_x, kernel_size_y, data)
1023         Выходит из ближайшего цикла или switch — break;
1026     Выходит из ближайшего цикла или switch — break;
1029   Ветка 3
1030     Объявляет — const int idxX = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : 2;
1032     Объявляет — const int idxY = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 1 : 1;
1034     Объявляет — const int idxZ = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 2 : 0;
1037     Объявляет — const int kernel_size_x = m_kernelImpl.dimensions()[idxX];
1038     Объявляет — const int kernel_size_y = m_kernelImpl.dimensions()[idxY];
1039     Объявляет — const int kernel_size_z = m_kernelImpl.dimensions()[idxZ];
1041     Объявляет — const int numX = dimensions()[m_indices[idxX]];
1042     Объявляет — const int numY = dimensions()[m_indices[idxY]];
1043     Объявляет — const int numZ = dimensions()[m_indices[idxZ]];
1044     Объявляет — const int numP = dimensions().TotalSize() / (numX*numY*numZ);
1046     Объявляет — const int maxX = numext::mini<int>(128, numext::mini<int>(maxSharedMem / (sizeof(Scalar) * kernel_size_y * kernel_size_z) - kernel_size_x + 1, numX));
1047     Объявляет — const int maxY = numext::mini<int>(128, numext::mini<int>(maxSharedMem / (sizeof(Scalar) * (maxX + kernel_size_x - 1) * kernel_size_z) - kernel_size_y + 1, numY));
1048     Объявляет — const int maxZ = numext::mini<int>(128, numext::mini<int>(maxSharedMem / (sizeof(Scalar) * (maxX + kernel_size_x - 1) * (maxY + kernel_size_y - 1)) - kernel_size_z + 1, numZ));
1050     Объявляет — dim3 block_size;
1051     Записывает в block_size.x значение numext::mini(32, maxX)
1052     Записывает в block_size.y значение numext::mini(32, maxY)
1053     Записывает в block_size.z значение numext::mini<int>(1024/(block_size.x*block_size.y), maxZ)
1054     Объявляет — dim3 num_blocks(ceil(numX, maxX), ceil(numY, maxY), ceil(numZ, maxZ));
1056     Объявляет — const int shared_mem = (maxX + kernel_size_x - 1) * (maxY + kernel_size_y - 1) * (maxZ + kernel_size_z - 1) * sizeof(Scalar);
1057     Вызывает gpu_assert(shared_mem <= maxSharedMem)
1060     Объявляет — const array<Index, 3> indices(m_indices[idxX], m_indices[idxY], m_indices[idxZ]);
1062     Объявляет — const array<Index, 3> kernel_dims(m_kernelImpl.dimensions()[idxX], m_kernelImpl.dimensions()[idxY], m_kernelImpl.dimensions()[idxZ]);
1065     Объявляет — internal::IndexMapper<Index, InputDims, 3, Layout> indexMapper( m_inputImpl.dimensions(), kernel_dims, indices);
1068     Вызывает LAUNCH_GPU_KERNEL((EigenConvolutionKernel3D<TensorEvaluator<InputArgType, GpuDevice>, Index, InputDims>), num_blocks, block_size, shared_mem, m_device, m_inputImpl, indexMapper, m_kernel, numP, numX, maxX, numY, maxY, numZ, maxZ, kernel_size_x, kernel_size_y, kernel_size_z, data)
1069     Выходит из ближайшего цикла или switch — break;
1072   Ветка default
1073     Вызывает EIGEN_STATIC_ASSERT((NumKernelDims >= 1 && NumKernelDims <= 3), THIS_METHOD_IS_ONLY_FOR_OBJECTS_OF_A_SPECIFIC_SIZE)
```

<a id="sym-1803088"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 1078 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 1078–1083

```
1080 Вызывает eigen_assert(m_buf)
1081 Вызывает eigen_assert(index < m_dimensions.TotalSize())
1082 Возвращает m_buf[index]
```

<a id="sym-1803089"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 1086 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(const Index index) const
```

AST · строки 1086–1091

```
1088 Вызывает eigen_assert(m_buf)
1089 Вызывает eigen_assert(index < m_dimensions.TotalSize())
1090 Возвращает internal::ploadt<PacketReturnType, LoadMode>(m_buf+index)
```

<a id="sym-1803090"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 1094 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 1094–1110

```
1097 Объявляет — const double kernel_size = m_kernelImpl.dimensions().TotalSize();
1099 Объявляет — const double convolve_compute_cost = TensorOpCost::AddCost<Scalar>() + TensorOpCost::MulCost<Scalar>();
1101 Объявляет — const double firstIndex_compute_cost = NumDims * (2 * TensorOpCost::AddCost<Index>() + 2 * TensorOpCost::MulCost<Index>() + TensorOpCost::DivCost<Index>());
1105 Возвращает TensorOpCost(0, 0, firstIndex_compute_cost, vectorized, PacketSize) + kernel_size * (m_inputImpl.costPerCoeff(vectorized) + m_kernelImpl.costPerCoeff(vectorized) + TensorOpCost(0, 0, convolve_compute_cost, vectorized, PacketSize))
```

<a id="sym-1803091"></a>

## Eigen::TensorEvaluator::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolution.h, строка 1114 · prototype

```
TensorEvaluator & Eigen::TensorEvaluator::operator =(const TensorEvaluator &)
```

Комментарий исходника

```
No assignment (copies are needed by the kernels)
```

<a id="sym-1803092"></a>

## Eigen::EigenConvolutionKernel::EigenConvolutionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 45 · function

```
Eigen::EigenConvolutionKernel::EigenConvolutionKernel(Local_accessor local_acc_,Evaluator device_evaluator_,Kernel_accessor kernel_filter_,Buffer_accessor buffer_acc_,internal::IndexMapper<Index,InputDims,1,Evaluator::Layout> indexMapper_,const size_t kernelSize_,const cl::sycl::range<2> input_range_)
```

AST · строки 45–55

```
49 Инициализирует — : local_acc(local_acc_), device_evaluator(device_evaluator_), kernel_filter(kernel_filter_), buffer_acc(buffer_acc_), indexMapper(indexMapper_), kernelSize(kernelSize_), input_range(input_range_)
55 Пустое тело функции.
```

<a id="sym-1803093"></a>

## Eigen::EigenConvolutionKernel::boundary_check

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 58 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::EigenConvolutionKernel::boundary_check(const BooleanDim2 boolean_check)
```

AST · строки 58–60

```
59 Возвращает (boolean_check[0] && boolean_check[1])
```

<a id="sym-1803094"></a>

## Eigen::EigenConvolutionKernel::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 61 · function

```
void Eigen::EigenConvolutionKernel::operator ()(cl::sycl::nd_item<2> itemID)
```

AST · строки 61–96

```
62 Объявляет — auto buffer_ptr = buffer_acc.get_pointer();
63 Объявляет — auto kernel_ptr = kernel_filter.get_pointer();
65 Объявляет — const size_t num_input = (itemID.get_local_range()[0] + kernelSize - 1);
66 Объявляет — const size_t plane_kernel_offset = itemID.get_local_id(1) * num_input;
67 Объявляет — const size_t input_offset = itemID.get_group(0) * itemID.get_local_range()[0];
68 Объявляет — const size_t plane_tensor_offset = indexMapper.mapGpuInputPlaneToTensorInputOffset(itemID.get_global_id(1));
70 Цикл — for (size_t i = itemID.get_local_id(0); i < num_input; i += itemID.get_local_range()[0])
71   Объявляет — const size_t local_index = i + plane_kernel_offset;
72   Объявляет — const size_t tensor_index = plane_tensor_offset + indexMapper.mapGpuInputKernelToTensorInputOffset(i + input_offset);
75   Записывает в local_acc[local_index] значение (((i + input_offset) < (input_range[0] + kernelSize - 1)) && itemID.get_global_id(1) < input_range[1]) ? device_evaluator.coeff(tensor_index) : CoeffReturnType(0)
81 Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
84 Объявляет — const size_t first_output_start = itemID.get_group(0) * (itemID.get_local_range()[0]);
85 Если (boundary_check(itemID.get_global_id() < input_range))
86   Объявляет — CoeffReturnType result = static_cast<CoeffReturnType>(0);
87   Объявляет — const size_t index = plane_kernel_offset + itemID.get_local_id(0);
88   Цикл — for (size_t k = 0; k < kernelSize; ++k)
89     Обновляет result операцией += с (local_acc[k + index] * kernel_ptr[k])
91   Объявляет — const size_t tensor_index = indexMapper.mapGpuOutputPlaneToTensorOutputOffset(itemID.get_global_id(1)) + indexMapper.mapGpuOutputKernelToTensorOutputOffset(itemID.get_local_id(0) + first_output_start);
94   Записывает в buffer_ptr[tensor_index] значение result
```

<a id="sym-1803095"></a>

## Eigen::EigenConvolutionKernel::EigenConvolutionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 112 · function

```
Eigen::EigenConvolutionKernel::EigenConvolutionKernel(Local_accessor local_acc_,Evaluator device_evaluator_,Kernel_accessor kernel_filter_,Buffer_accessor buffer_acc_,internal::IndexMapper<Index,InputDims,2,Evaluator::Layout> indexMapper_,const cl::sycl::range<2> kernel_size_,const cl::sycl::range<3> input_range_)
```

AST · строки 112–122

```
116 Инициализирует — : local_acc(local_acc_), device_evaluator(device_evaluator_), kernel_filter(kernel_filter_), buffer_acc(buffer_acc_), indexMapper(indexMapper_), kernel_size(kernel_size_), input_range(input_range_)
122 Пустое тело функции.
```

<a id="sym-1803096"></a>

## Eigen::EigenConvolutionKernel::boundary_check

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 124 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::EigenConvolutionKernel::boundary_check(const BooleanDim3 boolean_check)
```

AST · строки 124–126

```
125 Возвращает (boolean_check[0] && boolean_check[1] && boolean_check[2])
```

<a id="sym-1803097"></a>

## Eigen::EigenConvolutionKernel::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 128 · function

```
void Eigen::EigenConvolutionKernel::operator ()(cl::sycl::nd_item<3> itemID)
```

AST · строки 128–181

```
129 Объявляет — auto buffer_ptr = buffer_acc.get_pointer();
130 Объявляет — auto kernel_ptr = kernel_filter.get_pointer();
132 Объявляет — const auto num_input = cl::sycl::range<2>{ (cl::sycl::range<2>(itemID.get_local_range()[0], itemID.get_local_range()[1]) + kernel_size - 1)};
135 Объявляет — const size_t plane_input_offset = indexMapper.mapGpuInputPlaneToTensorInputOffset(itemID.get_global_id(2));
136 Объявляет — const size_t plane_kernel_offset = itemID.get_local_id(2) * num_input[1];
138 Объявляет — const auto input_offset = cl::sycl::range<2>{itemID.get_group(0) * itemID.get_local_range()[0], itemID.get_group(1) * itemID.get_local_range()[1]};
142 Объявляет — bool in_range_dim2 = itemID.get_global_id(2) < input_range[2];
143 Цикл — for (size_t j = itemID.get_local_id(1); j < num_input[1]; j += itemID.get_local_range()[1])
144   Объявляет — const size_t local_input_offset = num_input[0] * (j + plane_kernel_offset);
145   Объявляет — bool in_range_dim1 = ((j + input_offset[1]) < (input_range[1] + kernel_size[1] - 1));
146   Цикл — for (size_t i = itemID.get_local_id(0); i < num_input[0]; i += itemID.get_local_range()[0])
147     Объявляет — const size_t local_index = i + local_input_offset;
148     Объявляет — const size_t tensor_index = plane_input_offset + indexMapper.mapGpuInputKernelToTensorInputOffset( i + input_offset[0], j + input_offset[1]);
150     Записывает в local_acc[local_index] значение (((i + input_offset[0]) < (input_range[0] + kernel_size[0] - 1)) && in_range_dim1 && in_range_dim2) ? device_evaluator.coeff(tensor_index) : CoeffReturnType(0)
157 Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
160 Объявляет — const auto output_offset = cl::sycl::range<2>{itemID.get_group(0) * itemID.get_local_range()[0], itemID.get_group(1) * itemID.get_local_range()[1]};
163 Если (boundary_check(itemID.get_global_id() < input_range))
164   Объявляет — CoeffReturnType result = static_cast<CoeffReturnType>(0);
166   Цикл — for (size_t j = 0; j < kernel_size[1]; j++)
167     Объявляет — size_t kernel_offset = kernel_size[0] * j;
168     Объявляет — const size_t index = (num_input[0] * (plane_kernel_offset + j + itemID.get_local_id(1))) + itemID.get_local_id(0);
170     Цикл — for (size_t i = 0; i < kernel_size[0]; i++)
171       Обновляет result операцией += с (local_acc[i + index] * kernel_ptr[i + kernel_offset])
174   Объявляет — const size_t tensor_index = indexMapper.mapGpuOutputPlaneToTensorOutputOffset(itemID.get_global_id(2)) + indexMapper.mapGpuOutputKernelToTensorOutputOffset(itemID.get_local_id(0) + output_offset[0], itemID.get_local_id(1) + output_offset[1]);
179   Записывает в buffer_ptr[tensor_index] значение result
```

<a id="sym-1803098"></a>

## Eigen::EigenConvolutionKernel::EigenConvolutionKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 199 · function

```
Eigen::EigenConvolutionKernel::EigenConvolutionKernel(Local_accessor local_acc_,Evaluator device_evaluator_,Kernel_accessor kernel_filter_,Buffer_accessor buffer_acc_,internal::IndexMapper<Index,InputDims,3,Evaluator::Layout> indexMapper_,const cl::sycl::range<3> kernel_size_,const cl::sycl::range<3> input_range_,const size_t numP_)
```

AST · строки 199–211

```
204 Инициализирует — : local_acc(local_acc_), device_evaluator(device_evaluator_), kernel_filter(kernel_filter_), buffer_acc(buffer_acc_), indexMapper(indexMapper_), kernel_size(kernel_size_), input_range(input_range_), numP(numP_)
211 Пустое тело функции.
```

<a id="sym-1803099"></a>

## Eigen::EigenConvolutionKernel::boundary_check

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 213 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::EigenConvolutionKernel::boundary_check(const BooleanDim3 boolean_check)
```

AST · строки 213–215

```
214 Возвращает (boolean_check[0] && boolean_check[1] && boolean_check[2])
```

<a id="sym-1803100"></a>

## Eigen::EigenConvolutionKernel::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 216 · function

```
void Eigen::EigenConvolutionKernel::operator ()(cl::sycl::nd_item<3> itemID)
```

AST · строки 216–271

```
217 Объявляет — auto buffer_ptr = buffer_acc.get_pointer();
218 Объявляет — auto kernel_ptr = kernel_filter.get_pointer();
219 Объявляет — const auto num_input = cl::sycl::range<3>{itemID.get_local_range() + kernel_size - 1};
221 Объявляет — const auto input_offset = cl::sycl::range<3>{itemID.get_group().get_id() * itemID.get_local_range()};
223 Объявляет — const auto output_offset = cl::sycl::range<3>{itemID.get_group().get_id() * itemID.get_local_range() + itemID.get_local_id()};
226 Цикл — for (size_t p = 0; p < numP; p++)
228   Объявляет — const size_t plane_input_offset = indexMapper.mapGpuInputPlaneToTensorInputOffset(p);
229   Цикл — for (size_t k = itemID.get_local_id(2); k < num_input[2]; k += itemID.get_local_range()[2])
230     Объявляет — size_t local_index_dim2 = num_input[0] * num_input[1] * k;
231     Объявляет — bool cond_k_dim = (k + input_offset[2] < (input_range[2] + kernel_size[2] - 1));
232     Цикл — for (size_t j = itemID.get_local_id(1); j < num_input[1]; j += itemID.get_local_range()[1])
233       Объявляет — bool cond_j_dim = cond_k_dim && (j + input_offset[1] < (input_range[1] + kernel_size[1] - 1));
234       Объявляет — size_t local_index_dim1 = (num_input[0] * j) + local_index_dim2;
235       Цикл — for (size_t i = itemID.get_local_id(0); i < num_input[0]; i += itemID.get_local_range()[0])
236         Объявляет — bool conds = cond_j_dim && (i + input_offset[0] < (input_range[0] + kernel_size[0] - 1));
237         Объявляет — const size_t local_index = local_index_dim1 + i;
238         Объявляет — const size_t tensor_index = plane_input_offset + indexMapper.mapGpuInputKernelToTensorInputOffset( i + input_offset[0], j + input_offset[1], k + input_offset[2]);
241         Записывает в local_acc[local_index] значение conds ? device_evaluator.coeff(tensor_index) : CoeffReturnType(0)
245   Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
249   Если (boundary_check(itemID.get_global_id() < input_range))
250     Объявляет — CoeffReturnType result = static_cast<CoeffReturnType>(0);
251     Цикл — for (size_t k = 0; k < kernel_size[2]; k++)
252       Цикл — for (size_t j = 0; j < kernel_size[1]; j++)
253         Цикл — for (size_t i = 0; i < kernel_size[0]; i++)
254           Объявляет — const size_t kernel_index = i + kernel_size[0] * (j + kernel_size[1] * k);
255           Объявляет — const size_t local_index = ((i + itemID.get_local_id(0)) + num_input[0] * ((j + itemID.get_local_id(1)) + num_input[1] * (k + itemID.get_local_id(2))));
259           Обновляет result операцией += с (local_acc[local_index] * kernel_ptr[kernel_index])
263     Объявляет — const size_t tensor_index = indexMapper.mapGpuOutputPlaneToTensorOutputOffset(p) + indexMapper.mapGpuOutputKernelToTensorOutputOffset(output_offset[0], output_offset[1], output_offset[2]);
266     Записывает в buffer_ptr[tensor_index] значение result
269   Вызывает itemID.barrier(cl::sycl::access::fence_space::local_space)
```

<a id="sym-1803101"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 308 · function

```
Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Eigen::SyclDevice & device)
```

AST · строки 308–333

```
309 Инициализирует — : m_inputImpl(op.inputExpression(), device), m_kernelArg(op.kernelExpression()), m_kernelImpl(op.kernelExpression(), device), m_indices(op.indices()), m_buf(NULL), m_kernel(NULL), m_local_kernel(false), m_device(device)
317 Вызывает EIGEN_STATIC_ASSERT((static_cast<int>(TensorEvaluator<InputArgType, Eigen::SyclDevice>::Layout) == static_cast<int>(TensorEvaluator<KernelArgType, Eigen::SyclDevice>::Layout)), YOU_MADE_A_PROGRAMMING_MISTAKE)
321 Объявляет — const typename TensorEvaluator<InputArgType, Eigen::SyclDevice>::Dimensions &input_dims = m_inputImpl.dimensions();
322 Объявляет — const typename TensorEvaluator<KernelArgType, Eigen::SyclDevice>::Dimensions &kernel_dims = m_kernelImpl.dimensions();
325 Записывает в m_dimensions значение m_inputImpl.dimensions()
326 Цикл — for (int i = 0; i < NumKernelDims; ++i)
327   Объявляет — const Index index = op.indices()[i];
328   Объявляет — const Index input_dim = input_dims[index];
329   Объявляет — const Index kernel_dim = kernel_dims[i];
330   Объявляет — const Index result_dim = input_dim - kernel_dim + 1;
331   Записывает в m_dimensions[index] значение result_dim
```

<a id="sym-1803102"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 335 · function

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 335–335

```
335 Возвращает m_dimensions
```

<a id="sym-1803103"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 337 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

AST · строки 337–349

```
338 Вызывает preloadKernel()
339 Вызывает m_inputImpl.evalSubExprsIfNeeded(NULL)
340 Если (data)
341   Вызывает executeEval(data)
342   Возвращает false
343 Иначе
344   Записывает в m_buf значение (EvaluatorPointerType)m_device.get( (Scalar *)m_device.allocate_temp(dimensions().TotalSize() * sizeof(Scalar)))
346   Вызывает executeEval(m_buf)
347   Возвращает true
```

<a id="sym-1803104"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 351 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 351–362

```
352 Вызывает m_inputImpl.cleanup()
353 Если (m_buf)
354   Вызывает m_device.deallocate_temp(m_buf)
355   Записывает в m_buf значение NULL
357 Если (m_local_kernel)
358   Вызывает m_device.deallocate_temp(m_kernel)
359   Записывает в m_local_kernel значение false
361 Записывает в m_kernel значение NULL
```

<a id="sym-1803105"></a>

## Eigen::TensorEvaluator::device

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 364 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Device & Eigen::TensorEvaluator::device() const
```

Границы Ctags · строки 364–364

```
364 Возвращает m_device
```

<a id="sym-1803106"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 366 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 366–366

```
366 Возвращает m_buf
```

<a id="sym-1803107"></a>

## Eigen::TensorEvaluator::preloadKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 368 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::preloadKernel()
```

AST · строки 368–385

```
371 Объявляет — typename KernelStorage::Type in_place = m_kernelImpl.data();
372 Если (in_place)
373   Записывает в m_kernel значение in_place
374   Записывает в m_local_kernel значение false
375 Иначе
376   Объявляет — ptrdiff_t kernel_sz = m_kernelImpl.dimensions().TotalSize() * sizeof(Scalar);
377   Объявляет — EvaluatorPointerType local = (EvaluatorPointerType)m_device.get((Scalar *)m_device.allocate_temp(kernel_sz));
378   Операция — typedef TensorEvalToOp<const KernelArgType> EvalTo;
379   Объявляет — EvalTo evalToTmp(m_device.get(local), m_kernelArg);
380   Объявляет — const bool PacketAccess = internal::IsVectorizable<Eigen::SyclDevice, KernelArgType>::value;
381   Вызывает internal::TensorExecutor<const EvalTo, Eigen::SyclDevice, PacketAccess>::run(evalToTmp, m_device)
382   Записывает в m_kernel значение local
383   Записывает в m_local_kernel значение true
```

<a id="sym-1803108"></a>

## Eigen::TensorEvaluator::executeEval

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 387 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::executeEval(EvaluatorPointerType data) const
```

AST · строки 387–492

```
388 Операция — typedef TensorEvaluator<InputArgType, Eigen::SyclDevice> InputEvaluator;
389 Операция — typedef typename InputEvaluator::Dimensions InputDims;
390 Выбор ветви — switch (NumKernelDims)
391   Ветка 1
392     Объявляет — const size_t numX = dimensions()[m_indices[0]];
393     Объявляет — const size_t numP = dimensions().TotalSize() / numX;
394     Объявляет — const auto input_dim = std::array<size_t, 2>{numX, numP};
395     Объявляет — auto global_range = cl::sycl::range<2>{};
396     Объявляет — auto local_range = cl::sycl::range<2>{};
397     Объявляет — const size_t kernel_size = m_kernelImpl.dimensions().TotalSize();
399     Вызывает m_device.parallel_for_setup(input_dim, global_range, local_range)
400     Объявляет — const size_t local_memory_size = (local_range[0] + kernel_size - 1) * (local_range[1]);
401     Вызывает gpu_assert(static_cast<unsigned long>(local_memory_size) <= m_device.sharedMemPerBlock())
402     Объявляет — const array<Index, 1> indices{{m_indices[0]}};
403     Объявляет — const array<Index, 1> kernel_dims{{m_kernelImpl.dimensions()[0]}};
404     Объявляет — internal::IndexMapper<Index, InputDims, 1, Layout> indexMapper(m_inputImpl.dimensions(), kernel_dims, indices);
406     Операция — typedef EigenConvolutionKernel<InputEvaluator, CoeffReturnType, Scalar, Index, InputDims, typename KernelStorage::Type, EvaluatorPointerType, convolution_type::CONV1D> ConvKernel;
410     Вызывает m_device.template binary_kernel_launcher<CoeffReturnType, ConvKernel>( m_inputImpl, m_kernel, data, cl::sycl::nd_range<2>(global_range, local_range), local_memory_size, indexMapper, kernel_size, cl::sycl::range<2>(input_dim[0], input_dim[1]))
413     Выходит из ближайшего цикла или switch — break;
416   Ветка 2
417     Объявляет — auto kernel_index = std::array<size_t, 2>{static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : 1, static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 1 : 0};
419     Объявляет — auto kernel_size = cl::sycl::range<2>{(size_t)m_kernelImpl.dimensions()[kernel_index[0]], (size_t)m_kernelImpl.dimensions()[kernel_index[1]]};
421     Объявляет — const size_t numX = dimensions()[m_indices[kernel_index[0]]];
422     Объявляет — const size_t numY = dimensions()[m_indices[kernel_index[1]]];
423     Объявляет — const size_t numP = dimensions().TotalSize() / (numX * numY);
424     Объявляет — auto input_dim = std::array<size_t, 3>{numX, numY, numP};
426     Объявляет — auto global_range = cl::sycl::range<3>{};
427     Объявляет — auto local_range = cl::sycl::range<3>{};
429     Вызывает m_device.parallel_for_setup(input_dim, global_range, local_range)
431     Объявляет — const size_t local_memory_size = (local_range[0] + kernel_size[0] - 1) * (local_range[1] + kernel_size[1] - 1) * local_range[2];
433     Вызывает gpu_assert(static_cast<unsigned long>(local_memory_size) <= m_device.sharedMemPerBlock())
434     Объявляет — const array<Index, 2> indices{{m_indices[kernel_index[0]], m_indices[kernel_index[1]]}};
435     Объявляет — const array<Index, 2> kernel_dims{ {m_kernelImpl.dimensions()[kernel_index[0]], m_kernelImpl.dimensions()[kernel_index[1]]}};
437     Объявляет — internal::IndexMapper<Index, InputDims, 2, Layout> indexMapper(m_inputImpl.dimensions(), kernel_dims, indices);
438     Операция — typedef EigenConvolutionKernel<InputEvaluator, CoeffReturnType, Scalar, Index, InputDims, typename KernelStorage::Type, EvaluatorPointerType, convolution_type::CONV2D> ConvKernel;
441     Вызывает m_device.template binary_kernel_launcher<CoeffReturnType, ConvKernel>( m_inputImpl, m_kernel, data, cl::sycl::nd_range<3>(global_range, local_range), local_memory_size, indexMapper, kernel_size, cl::sycl::range<3>{input_dim[0], input_dim[1], input_dim[2]})
444     Выходит из ближайшего цикла или switch — break;
447   Ветка 3
448     Объявляет — auto kernel_index = std::array<size_t, 3>{static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : 2, static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 1 : 1, static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 2 : 0};
452     Объявляет — auto kernel_size = cl::sycl::range<3>{(size_t)m_kernelImpl.dimensions()[kernel_index[0]], (size_t)m_kernelImpl.dimensions()[kernel_index[1]], (size_t)m_kernelImpl.dimensions()[kernel_index[2]]};
456     Объявляет — const size_t numX = dimensions()[m_indices[kernel_index[0]]];
457     Объявляет — const size_t numY = dimensions()[m_indices[kernel_index[1]]];
458     Объявляет — const size_t numZ = dimensions()[m_indices[kernel_index[2]]];
459     Объявляет — auto input_dim = std::array<size_t, 3>{numX, numY, numZ};
460     Объявляет — const size_t numP = dimensions().TotalSize() / (numX * numY * numZ);
462     Объявляет — const array<Index, 3> indices{ {m_indices[kernel_index[0]], m_indices[kernel_index[1]], m_indices[kernel_index[2]]}};
464     Объявляет — const array<Index, 3> kernel_dims{{m_kernelImpl.dimensions()[kernel_index[0]], m_kernelImpl.dimensions()[kernel_index[1]], m_kernelImpl.dimensions()[kernel_index[2]]}};
468     Объявляет — internal::IndexMapper<Index, InputDims, 3, Layout> indexMapper(m_inputImpl.dimensions(), kernel_dims, indices);
470     Объявляет — auto global_range = cl::sycl::range<3>{};
471     Объявляет — auto local_range = cl::sycl::range<3>{};
473     Вызывает m_device.parallel_for_setup(input_dim, global_range, local_range)
474     Объявляет — auto local_memory_range = (local_range + kernel_size - 1);
475     Объявляет — const size_t local_memory_size = local_memory_range[0] * local_memory_range[1] * local_memory_range[2];
477     Вызывает gpu_assert(static_cast<unsigned long>(local_memory_size) <= m_device.sharedMemPerBlock())
478     Операция — typedef EigenConvolutionKernel<InputEvaluator, CoeffReturnType, Scalar, Index, InputDims, typename KernelStorage::Type, EvaluatorPointerType, convolution_type::CONV3D> ConvKernel;
481     Вызывает m_device.template binary_kernel_launcher<CoeffReturnType, ConvKernel>( m_inputImpl, m_kernel, data, cl::sycl::nd_range<3>(global_range, local_range), local_memory_size, indexMapper, kernel_size, cl::sycl::range<3>(input_dim[0], input_dim[1], input_dim[2]), numP)
484     Выходит из ближайшего цикла или switch — break;
487   Ветка default
488     Вызывает EIGEN_STATIC_ASSERT((NumKernelDims >= 1 && NumKernelDims <= 3), THIS_METHOD_IS_ONLY_FOR_OBJECTS_OF_A_SPECIFIC_SIZE)
```

<a id="sym-1803109"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 494 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 494–498

```
495 Вызывает eigen_assert(m_buf != NULL)
496 Вызывает eigen_assert(index < m_dimensions.TotalSize())
497 Возвращает m_buf[index]
```

<a id="sym-1803110"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 501 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(const Index index) const
```

AST · строки 501–505

```
502 Вызывает eigen_assert(m_buf != NULL)
503 Вызывает eigen_assert(index < m_dimensions.TotalSize())
504 Возвращает internal::ploadt<PacketReturnType, LoadMode>(m_buf + index)
```

<a id="sym-1803111"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 507 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 507–519

```
510 Объявляет — const double kernel_size = m_kernelImpl.dimensions().TotalSize();
512 Объявляет — const double convolve_compute_cost = TensorOpCost::AddCost<Scalar>() + TensorOpCost::MulCost<Scalar>();
513 Объявляет — const double firstIndex_compute_cost = NumDims * (2 * TensorOpCost::AddCost<Index>() + 2 * TensorOpCost::MulCost<Index>() + TensorOpCost::DivCost<Index>());
516 Возвращает TensorOpCost(0, 0, firstIndex_compute_cost, vectorized, PacketSize) + kernel_size * (m_inputImpl.costPerCoeff(vectorized) + m_kernelImpl.costPerCoeff(vectorized) + TensorOpCost(0, 0, convolve_compute_cost, vectorized, PacketSize))
```

<a id="sym-1803112"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 521 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

AST · строки 521–526

```
522 Вызывает m_kernelImpl.bind(cgh)
523 Вызывает m_inputImpl.bind(cgh)
524 Вызывает m_buf.bind(cgh)
525 Вызывает m_kernel.bind(cgh)
```

<a id="sym-1803113"></a>

## Eigen::TensorEvaluator::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorConvolutionSycl.h, строка 530 · prototype

```
TensorEvaluator & Eigen::TensorEvaluator::operator =(const TensorEvaluator &)
```

Комментарий исходника

```
No assignment (copies are needed by the kernels)
```

<a id="sym-1803114"></a>

## Eigen::TensorOpCost::MulCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 31 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::TensorOpCost::MulCost()
```

AST · строки 31–34

```
32 Возвращает internal::functor_traits< internal::scalar_product_op<ArgType, ArgType> >::Cost
```

<a id="sym-1803115"></a>

## Eigen::TensorOpCost::AddCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 36 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::TensorOpCost::AddCost()
```

AST · строки 36–38

```
37 Возвращает internal::functor_traits<internal::scalar_sum_op<ArgType> >::Cost
```

<a id="sym-1803116"></a>

## Eigen::TensorOpCost::DivCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 40 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::TensorOpCost::DivCost()
```

AST · строки 40–43

```
41 Возвращает internal::functor_traits< internal::scalar_quotient_op<ArgType, ArgType> >::Cost
```

<a id="sym-1803117"></a>

## Eigen::TensorOpCost::ModCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 45 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::TensorOpCost::ModCost()
```

AST · строки 45–47

```
46 Возвращает internal::functor_traits<internal::scalar_mod_op<ArgType> >::Cost
```

<a id="sym-1803118"></a>

## Eigen::TensorOpCost::CastCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 49 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::TensorOpCost::CastCost()
```

AST · строки 49–52

```
50 Возвращает internal::functor_traits< internal::scalar_cast_op<SrcType, TargetType> >::Cost
```

<a id="sym-1803119"></a>

## Eigen::TensorOpCost::TensorOpCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 55 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorOpCost::TensorOpCost()
```

AST · строки 55–55

```
55 Инициализирует — : bytes_loaded_(0), bytes_stored_(0), compute_cycles_(0)
55 Пустое тело функции.
```

<a id="sym-1803120"></a>

## Eigen::TensorOpCost::TensorOpCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 57 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorOpCost::TensorOpCost(double bytes_loaded,double bytes_stored,double compute_cycles)
```

AST · строки 57–60

```
58 Инициализирует — : bytes_loaded_(bytes_loaded), bytes_stored_(bytes_stored), compute_cycles_(compute_cycles)
60 Пустое тело функции.
```

<a id="sym-1803121"></a>

## Eigen::TensorOpCost::TensorOpCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 63 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorOpCost::TensorOpCost(double bytes_loaded,double bytes_stored,double compute_cycles,bool vectorized,double packet_size)
```

AST · строки 63–72

```
65 Инициализирует — : bytes_loaded_(bytes_loaded), bytes_stored_(bytes_stored), compute_cycles_(vectorized ? compute_cycles / packet_size : compute_cycles)
69 Вызывает eigen_assert(bytes_loaded >= 0 && (numext::isfinite)(bytes_loaded))
70 Вызывает eigen_assert(bytes_stored >= 0 && (numext::isfinite)(bytes_stored))
71 Вызывает eigen_assert(compute_cycles >= 0 && (numext::isfinite)(compute_cycles))
```

<a id="sym-1803122"></a>

## Eigen::TensorOpCost::bytes_loaded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 74 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::TensorOpCost::bytes_loaded() const
```

AST · строки 74–76

```
75 Возвращает bytes_loaded_
```

<a id="sym-1803123"></a>

## Eigen::TensorOpCost::bytes_stored

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 77 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::TensorOpCost::bytes_stored() const
```

AST · строки 77–79

```
78 Возвращает bytes_stored_
```

<a id="sym-1803124"></a>

## Eigen::TensorOpCost::compute_cycles

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::TensorOpCost::compute_cycles() const
```

AST · строки 80–82

```
81 Возвращает compute_cycles_
```

<a id="sym-1803125"></a>

## Eigen::TensorOpCost::total_cost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 83 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::TensorOpCost::total_cost(double load_cost,double store_cost,double compute_cost) const
```

AST · строки 83–87

```
85 Возвращает load_cost * bytes_loaded_ + store_cost * bytes_stored_ + compute_cost * compute_cycles_
```

<a id="sym-1803126"></a>

## Eigen::TensorOpCost::dropMemoryCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 91 · function

```
EIGEN_DEVICE_FUNC void Eigen::TensorOpCost::dropMemoryCost()
```

AST · строки 91–94

```
92 Записывает в bytes_loaded_ значение 0
93 Записывает в bytes_stored_ значение 0
```

<a id="sym-1803127"></a>

## Eigen::TensorOpCost::cwiseMin

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 97 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorOpCost::cwiseMin(const TensorOpCost & rhs) const
```

AST · строки 97–103

```
99 Объявляет — double bytes_loaded = numext::mini(bytes_loaded_, rhs.bytes_loaded());
100 Объявляет — double bytes_stored = numext::mini(bytes_stored_, rhs.bytes_stored());
101 Объявляет — double compute_cycles = numext::mini(compute_cycles_, rhs.compute_cycles());
102 Возвращает TensorOpCost(bytes_loaded, bytes_stored, compute_cycles)
```

<a id="sym-1803128"></a>

## Eigen::TensorOpCost::cwiseMax

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 106 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorOpCost::cwiseMax(const TensorOpCost & rhs) const
```

AST · строки 106–112

```
108 Объявляет — double bytes_loaded = numext::maxi(bytes_loaded_, rhs.bytes_loaded());
109 Объявляет — double bytes_stored = numext::maxi(bytes_stored_, rhs.bytes_stored());
110 Объявляет — double compute_cycles = numext::maxi(compute_cycles_, rhs.compute_cycles());
111 Возвращает TensorOpCost(bytes_loaded, bytes_stored, compute_cycles)
```

<a id="sym-1803129"></a>

## Eigen::TensorOpCost::operator +=

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 114 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost & Eigen::TensorOpCost::operator +=(const TensorOpCost & rhs)
```

Границы Ctags · строки 114–120

```
116 Обновляет bytes_loaded_ операцией += с rhs.bytes_loaded()
117 Обновляет bytes_stored_ операцией += с rhs.bytes_stored()
118 Обновляет compute_cycles_ операцией += с rhs.compute_cycles()
119 Возвращает *this
```

<a id="sym-1803130"></a>

## Eigen::TensorOpCost::operator *=

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 122 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost & Eigen::TensorOpCost::operator *=(double rhs)
```

Границы Ctags · строки 122–127

```
123 Обновляет bytes_loaded_ операцией *= с rhs
124 Обновляет bytes_stored_ операцией *= с rhs
125 Обновляет compute_cycles_ операцией *= с rhs
126 Возвращает *this
```

<a id="sym-1803131"></a>

## Eigen::operator +

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 129 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::operator +(TensorOpCost lhs,const TensorOpCost & rhs)
```

AST · строки 129–133

```
131 Обновляет lhs операцией += с rhs
132 Возвращает lhs
```

<a id="sym-1803132"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 134 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::operator *(TensorOpCost lhs,double rhs)
```

AST · строки 134–138

```
136 Обновляет lhs операцией *= с rhs
137 Возвращает lhs
```

<a id="sym-1803133"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 139 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::operator *(double lhs,TensorOpCost rhs)
```

AST · строки 139–143

```
141 Обновляет rhs операцией *= с lhs
142 Возвращает rhs
```

<a id="sym-1803134"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 145 · function

```
std::ostream & Eigen::operator <<(std::ostream & os,const TensorOpCost & tc)
```

Границы Ctags · строки 145–149

```
146 Возвращает os << "[bytes_loaded = " << tc.bytes_loaded() << ", bytes_stored = " << tc.bytes_stored() << ", compute_cycles = " << tc.compute_cycles() << "]"
```

<a id="sym-1803135"></a>

## Eigen::TensorCostModel::numThreads

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 174 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::TensorCostModel::numThreads(double output_size,const TensorOpCost & cost_per_coeff,int max_threads)
```

AST · строки 174–182

```
176 Объявляет — double cost = totalCost(output_size, cost_per_coeff);
177 Объявляет — double threads = (cost - kStartupCycles) / kPerThreadCycles + 0.9;
179 Записывает в threads значение numext::mini<double>(threads, GenericNumTraits<int>::highest())
180 Возвращает numext::mini(max_threads, numext::maxi<int>(1, static_cast<int>(threads)))
```

<a id="sym-1803136"></a>

## Eigen::TensorCostModel::taskSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 187 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::TensorCostModel::taskSize(double output_size,const TensorOpCost & cost_per_coeff)
```

AST · строки 187–190

```
189 Возвращает totalCost(output_size, cost_per_coeff) / kTaskSize
```

<a id="sym-1803137"></a>

## Eigen::TensorCostModel::totalCost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCostModel.h, строка 192 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::TensorCostModel::totalCost(double output_size,const TensorOpCost & cost_per_coeff)
```

AST · строки 192–209

```
203 Объявляет — const double kLoadCycles = 1.0 / 64 * 11;
204 Объявляет — const double kStoreCycles = 1.0 / 64 * 11;
206 Возвращает output_size * cost_per_coeff.total_cost(kLoadCycles, kStoreCycles, kDeviceCyclesPerComputeCycle)
```

<a id="sym-1803138"></a>

## Eigen::TensorCustomUnaryOp::TensorCustomUnaryOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 63 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorCustomUnaryOp::TensorCustomUnaryOp(const XprType & expr,const CustomUnaryFunc & func)
```

Границы Ctags · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-1803139"></a>

## Eigen::TensorCustomUnaryOp::func

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 67 · function

```
EIGEN_DEVICE_FUNC const CustomUnaryFunc & Eigen::TensorCustomUnaryOp::func() const
```

Границы Ctags · строки 67–67

```
67 Возвращает m_func
```

<a id="sym-1803140"></a>

## Eigen::TensorCustomUnaryOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 71 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorCustomUnaryOp::expression() const
```

AST · строки 71–71

```
71 Возвращает m_expr
```

<a id="sym-1803141"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 109 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const ArgType & op,const Device & device)
```

Границы Ctags · строки 109–113

```
112 Записывает в m_dimensions значение op.func().dimensions(op.expression())
```

<a id="sym-1803142"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 115 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 115–115

```
115 Возвращает m_dimensions
```

<a id="sym-1803143"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 117 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

AST · строки 117–127

```
118 Если (data)
119   Вызывает evalTo(data)
120   Возвращает false
121 Иначе
122   Записывает в m_result значение static_cast<EvaluatorPointerType>(m_device.get( (CoeffReturnType*) m_device.allocate_temp(dimensions().TotalSize() * sizeof(Scalar))))
124   Вызывает evalTo(m_result)
125   Возвращает true
```

<a id="sym-1803144"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 129 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 129–134

```
130 Если (m_result)
131   Вызывает m_device.deallocate_temp(m_result)
132   Записывает в m_result значение NULL
```

<a id="sym-1803145"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 136 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

Возвращает результат индексирования m_result значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_result.

AST · строки 136–138

```
137 Возвращает m_result[index]
```

<a id="sym-1803146"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 141 · function

```
EIGEN_DEVICE_FUNC PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 141–143

```
142 Возвращает internal::ploadt<PacketReturnType, LoadMode>(m_result + index)
```

<a id="sym-1803147"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 145 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 145–148

```
147 Возвращает TensorOpCost(sizeof(CoeffReturnType), 0, 0, vectorized, PacketSize)
```

<a id="sym-1803148"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 150 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 150–150

```
150 Возвращает m_result
```

<a id="sym-1803149"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 154 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_result.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 154–156

```
155 Вызывает m_result.bind(cgh)
```

<a id="sym-1803150"></a>

## Eigen::TensorEvaluator::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 160 · function

```
void Eigen::TensorEvaluator::evalTo(EvaluatorPointerType data)
```

AST · строки 160–163

```
161 Объявляет — TensorMap<Tensor<CoeffReturnType, NumDims, Layout, Index> > result(m_device.get(data), m_dimensions);
162 Вызывает m_op.func().eval(m_op.expression(), result, m_device)
```

<a id="sym-1803151"></a>

## Eigen::TensorCustomBinaryOp::TensorCustomBinaryOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 229 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorCustomBinaryOp::TensorCustomBinaryOp(const LhsXprType & lhs,const RhsXprType & rhs,const CustomBinaryFunc & func)
```

Границы Ctags · строки 229–231

```
231 Пустое тело функции.
```

<a id="sym-1803152"></a>

## Eigen::TensorCustomBinaryOp::func

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 234 · function

```
EIGEN_DEVICE_FUNC const CustomBinaryFunc & Eigen::TensorCustomBinaryOp::func() const
```

Границы Ctags · строки 234–234

```
234 Возвращает m_func
```

<a id="sym-1803153"></a>

## Eigen::TensorCustomBinaryOp::lhsExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 238 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename LhsXprType::Nested>::type & Eigen::TensorCustomBinaryOp::lhsExpression() const
```

AST · строки 238–238

```
238 Возвращает m_lhs_xpr
```

<a id="sym-1803154"></a>

## Eigen::TensorCustomBinaryOp::rhsExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 242 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename RhsXprType::Nested>::type & Eigen::TensorCustomBinaryOp::rhsExpression() const
```

AST · строки 242–242

```
242 Возвращает m_rhs_xpr
```

<a id="sym-1803155"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 282 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 282–286

```
285 Записывает в m_dimensions значение op.func().dimensions(op.lhsExpression(), op.rhsExpression())
```

<a id="sym-1803156"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 288 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 288–288

```
288 Возвращает m_dimensions
```

<a id="sym-1803157"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 290 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

AST · строки 290–300

```
291 Если (data)
292   Вызывает evalTo(data)
293   Возвращает false
294 Иначе
295   Записывает в m_result значение static_cast<EvaluatorPointerType>(m_device.get( (CoeffReturnType*) m_device.allocate_temp(dimensions().TotalSize() * sizeof(CoeffReturnType))))
297   Вызывает evalTo(m_result)
298   Возвращает true
```

<a id="sym-1803158"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 302 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 302–307

```
303 Если (m_result != NULL)
304   Вызывает m_device.deallocate_temp(m_result)
305   Записывает в m_result значение NULL
```

<a id="sym-1803159"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 309 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

Возвращает результат индексирования m_result значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_result.

AST · строки 309–311

```
310 Возвращает m_result[index]
```

<a id="sym-1803160"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 314 · function

```
EIGEN_DEVICE_FUNC PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 314–316

```
315 Возвращает internal::ploadt<PacketReturnType, LoadMode>(m_result + index)
```

<a id="sym-1803161"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 318 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 318–321

```
320 Возвращает TensorOpCost(sizeof(CoeffReturnType), 0, 0, vectorized, PacketSize)
```

<a id="sym-1803162"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 323 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 323–323

```
323 Возвращает m_result
```

<a id="sym-1803163"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 327 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_result.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 327–329

```
328 Вызывает m_result.bind(cgh)
```

<a id="sym-1803164"></a>

## Eigen::TensorEvaluator::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorCustomOp.h, строка 333 · function

```
void Eigen::TensorEvaluator::evalTo(EvaluatorPointerType data)
```

AST · строки 333–336

```
334 Объявляет — TensorMap<Tensor<CoeffReturnType, NumDims, Layout> > result(m_device.get(data), m_dimensions);
335 Вызывает m_op.func().eval(m_op.lhsExpression(), m_op.rhsExpression(), result, m_device)
```

<a id="sym-1803165"></a>

## Eigen::TensorDevice::TensorDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDevice.h, строка 29 · function

```
Eigen::TensorDevice::TensorDevice(const DeviceType & device,ExpressionType & expression)
```

AST · строки 29–29

```
29 Инициализирует — : m_device(device), m_expression(expression)
29 Пустое тело функции.
```

<a id="sym-1803166"></a>

## Eigen::TensorDevice::EIGEN_DEFAULT_COPY_CONSTRUCTOR

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDevice.h, строка 31 · function

```
Eigen::TensorDevice::EIGEN_DEFAULT_COPY_CONSTRUCTOR(TensorDevice)
```

Границы Ctags · строки 31–39

```
35 Операция — typedef TensorAssignOp<ExpressionType, const OtherDerived> Assign;
36 Объявляет — Assign assign(m_expression, other);
37 Вызывает internal::TensorExecutor<const Assign, DeviceType>::run(assign, m_device)
38 Возвращает *this
```

<a id="sym-1803167"></a>

## Eigen::TensorDevice::operator +=

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDevice.h, строка 42 · function

```
EIGEN_STRONG_INLINE TensorDevice & Eigen::TensorDevice::operator +=(const OtherDerived & other)
```

Границы Ctags · строки 42–50

```
43 Операция — typedef typename OtherDerived::Scalar Scalar;
44 Операция — typedef TensorCwiseBinaryOp<internal::scalar_sum_op<Scalar>, const ExpressionType, const OtherDerived> Sum;
45 Объявляет — Sum sum(m_expression, other);
46 Операция — typedef TensorAssignOp<ExpressionType, const Sum> Assign;
47 Объявляет — Assign assign(m_expression, sum);
48 Вызывает internal::TensorExecutor<const Assign, DeviceType>::run(assign, m_device)
49 Возвращает *this
```

<a id="sym-1803168"></a>

## Eigen::TensorDevice::operator -=

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDevice.h, строка 53 · function

```
EIGEN_STRONG_INLINE TensorDevice & Eigen::TensorDevice::operator -=(const OtherDerived & other)
```

Границы Ctags · строки 53–61

```
54 Операция — typedef typename OtherDerived::Scalar Scalar;
55 Операция — typedef TensorCwiseBinaryOp<internal::scalar_difference_op<Scalar>, const ExpressionType, const OtherDerived> Difference;
56 Объявляет — Difference difference(m_expression, other);
57 Операция — typedef TensorAssignOp<ExpressionType, const Difference> Assign;
58 Объявляет — Assign assign(m_expression, difference);
59 Вызывает internal::TensorExecutor<const Assign, DeviceType>::run(assign, m_device)
60 Возвращает *this
```

<a id="sym-1803169"></a>

## Eigen::TensorAsyncDevice::TensorAsyncDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDevice.h, строка 85 · function

```
Eigen::TensorAsyncDevice::TensorAsyncDevice(const DeviceType & device,ExpressionType & expression,DoneCallback done)
```

AST · строки 85–87

```
87 Инициализирует — : m_device(device), m_expression(expression), m_done(std::move(done))
87 Пустое тело функции.
```

<a id="sym-1803170"></a>

## Eigen::TensorAsyncDevice::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDevice.h, строка 90 · function

```
EIGEN_STRONG_INLINE TensorAsyncDevice & Eigen::TensorAsyncDevice::operator =(const OtherDerived & other)
```

Границы Ctags · строки 90–99

```
91 Операция — typedef TensorAssignOp<ExpressionType, const OtherDerived> Assign;
92 Операция — typedef internal::TensorExecutor<const Assign, DeviceType> Executor;
94 Объявляет — Assign assign(m_expression, other);
95 Вызывает Executor::run(assign, m_device)
96 Вызывает m_done()
98 Возвращает *this
```

<a id="sym-1803171"></a>

## Eigen::TensorAsyncDevice::TensorAsyncDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDevice.h, строка 112 · function

```
Eigen::TensorAsyncDevice::TensorAsyncDevice(const ThreadPoolDevice & device,ExpressionType & expression,DoneCallback done)
```

AST · строки 112–114

```
114 Инициализирует — : m_device(device), m_expression(expression), m_done(std::move(done))
114 Пустое тело функции.
```

<a id="sym-1803172"></a>

## Eigen::TensorAsyncDevice::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDevice.h, строка 117 · function

```
EIGEN_STRONG_INLINE TensorAsyncDevice & Eigen::TensorAsyncDevice::operator =(const OtherDerived & other)
```

Границы Ctags · строки 117–126

```
118 Операция — typedef TensorAssignOp<ExpressionType, const OtherDerived> Assign;
119 Операция — typedef internal::TensorAsyncExecutor<const Assign, ThreadPoolDevice, DoneCallback> Executor;
122 Объявляет — Assign assign(m_expression, other);
123 Вызывает Executor::runAsync(assign, m_device, std::move(m_done))
125 Возвращает *this
```

<a id="sym-1803173"></a>

## Eigen::DefaultDevice::allocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 18 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void * Eigen::DefaultDevice::allocate(size_t num_bytes) const
```

Возвращает результат internal::aligned_malloc с аргументами num_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–20

```
19 Возвращает internal::aligned_malloc(num_bytes)
```

<a id="sym-1803174"></a>

## Eigen::DefaultDevice::deallocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 21 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DefaultDevice::deallocate(void * buffer) const
```

Передаёт управление internal::aligned_free с аргументами buffer. Сам вызов записан как отдельная инструкция.

AST · строки 21–23

```
22 Вызывает internal::aligned_free(buffer)
```

<a id="sym-1803175"></a>

## Eigen::DefaultDevice::allocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 24 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void * Eigen::DefaultDevice::allocate_temp(size_t num_bytes) const
```

Возвращает результат allocate с аргументами num_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–26

```
25 Возвращает allocate(num_bytes)
```

<a id="sym-1803176"></a>

## Eigen::DefaultDevice::deallocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 27 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DefaultDevice::deallocate_temp(void * buffer) const
```

Передаёт управление deallocate с аргументами buffer. Сам вызов записан как отдельная инструкция.

AST · строки 27–29

```
28 Вызывает deallocate(buffer)
```

<a id="sym-1803177"></a>

## Eigen::DefaultDevice::memcpy

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 30 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DefaultDevice::memcpy(void * dst,const void * src,size_t n) const
```

AST · строки 30–32

```
31 Вызывает ::memcpy(dst, src, n)
```

<a id="sym-1803178"></a>

## Eigen::DefaultDevice::memcpyHostToDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 33 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DefaultDevice::memcpyHostToDevice(void * dst,const void * src,size_t n) const
```

Передаёт управление memcpy с аргументами dst, src, n. Сам вызов записан как отдельная инструкция.

AST · строки 33–35

```
34 Вызывает memcpy(dst, src, n)
```

<a id="sym-1803179"></a>

## Eigen::DefaultDevice::memcpyDeviceToHost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 36 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DefaultDevice::memcpyDeviceToHost(void * dst,const void * src,size_t n) const
```

Передаёт управление memcpy с аргументами dst, src, n. Сам вызов записан как отдельная инструкция.

AST · строки 36–38

```
37 Вызывает memcpy(dst, src, n)
```

<a id="sym-1803180"></a>

## Eigen::DefaultDevice::memset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 39 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DefaultDevice::memset(void * buffer,int c,size_t n) const
```

AST · строки 39–41

```
40 Вызывает ::memset(buffer, c, n)
```

<a id="sym-1803181"></a>

## Eigen::DefaultDevice::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 43 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Type Eigen::DefaultDevice::get(Type data) const
```

AST · строки 43–45

```
44 Возвращает data
```

<a id="sym-1803182"></a>

## Eigen::DefaultDevice::numThreads

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 47 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE size_t Eigen::DefaultDevice::numThreads() const
```

AST · строки 47–58

```
48 Ветка препроцессора — #if !defined(EIGEN_GPU_COMPILE_PHASE)
50   Возвращает 1
51   Ветка препроцессора — #elif defined(EIGEN_HIP_DEVICE_COMPILE)
53     Возвращает 64
54     Ветка препроцессора — #else
56       Возвращает 32
```

<a id="sym-1803183"></a>

## Eigen::DefaultDevice::firstLevelCacheSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 60 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE size_t Eigen::DefaultDevice::firstLevelCacheSize() const
```

AST · строки 60–71

```
61 Ветка препроцессора — #if !defined(EIGEN_GPU_COMPILE_PHASE) && !defined(SYCL_DEVICE_ONLY)
63   Возвращает l1CacheSize()
64   Ветка препроцессора — #elif defined(EIGEN_HIP_DEVICE_COMPILE)
66     Возвращает 48*1024
67     Ветка препроцессора — #else
69       Возвращает 48*1024
```

<a id="sym-1803184"></a>

## Eigen::DefaultDevice::lastLevelCacheSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 73 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE size_t Eigen::DefaultDevice::lastLevelCacheSize() const
```

AST · строки 73–84

```
74 Ветка препроцессора — #if !defined(EIGEN_GPU_COMPILE_PHASE) && !defined(SYCL_DEVICE_ONLY)
76   Возвращает l3CacheSize()
77   Ветка препроцессора — #elif defined(EIGEN_HIP_DEVICE_COMPILE)
79     Возвращает firstLevelCacheSize()
80     Ветка препроцессора — #else
82       Возвращает firstLevelCacheSize()
```

<a id="sym-1803185"></a>

## Eigen::DefaultDevice::majorDeviceVersion

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceDefault.h, строка 86 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::DefaultDevice::majorDeviceVersion() const
```

AST · строки 86–99

```
87 Ветка препроцессора — #if !defined(EIGEN_GPU_COMPILE_PHASE)
90   Возвращает 1
91   Ветка препроцессора — #elif defined(EIGEN_HIP_DEVICE_COMPILE)
94     Возвращает 1
95     Ветка препроцессора — #else
97       Возвращает EIGEN_CUDA_ARCH / 100
```

<a id="sym-1803186"></a>

## Eigen::StreamInterface::~StreamInterface

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 26 · function

```
Eigen::StreamInterface::~StreamInterface()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1803187"></a>

## Eigen::StreamInterface::stream

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 28 · prototype

```
const gpuStream_t & Eigen::StreamInterface::stream() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1803188"></a>

## Eigen::StreamInterface::deviceProperties

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 29 · prototype

```
const gpuDeviceProp_t & Eigen::StreamInterface::deviceProperties() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1803189"></a>

## Eigen::StreamInterface::allocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 32 · prototype

```
void * Eigen::StreamInterface::allocate(size_t num_bytes) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1803190"></a>

## Eigen::StreamInterface::deallocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 33 · prototype

```
void Eigen::StreamInterface::deallocate(void * buffer) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1803191"></a>

## Eigen::StreamInterface::scratchpad

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 36 · prototype

```
void * Eigen::StreamInterface::scratchpad() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1803192"></a>

## Eigen::StreamInterface::semaphore

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 42 · prototype

```
unsigned int * Eigen::StreamInterface::semaphore() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1803193"></a>

## Eigen::GpuDeviceProperties::GpuDeviceProperties

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 47 · function

```
Eigen::GpuDeviceProperties::GpuDeviceProperties()
```

AST · строки 47–48

```
47 Инициализирует — : initialized_(false), first_(true), device_properties_(nullptr)
48 Пустое тело функции.
```

<a id="sym-1803194"></a>

## Eigen::GpuDeviceProperties::~GpuDeviceProperties

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 50 · function

```
Eigen::GpuDeviceProperties::~GpuDeviceProperties()
```

AST · строки 50–54

```
51 Если (device_properties_)
52   Операция — delete[] device_properties_
```

<a id="sym-1803195"></a>

## Eigen::GpuDeviceProperties::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 56 · function

```
EIGEN_STRONG_INLINE const gpuDeviceProp_t & Eigen::GpuDeviceProperties::get(int device) const
```

Возвращает результат индексирования device_properties_ значением device. Проверка допустимости индекса внутри оператора [] зависит от типа device_properties_.

Границы Ctags · строки 56–58

```
57 Возвращает device_properties_[device]
```

<a id="sym-1803196"></a>

## Eigen::GpuDeviceProperties::isInitialized

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 60 · function

```
EIGEN_STRONG_INLINE bool Eigen::GpuDeviceProperties::isInitialized() const
```

AST · строки 60–62

```
61 Возвращает initialized_
```

<a id="sym-1803197"></a>

## Eigen::GpuDeviceProperties::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 64 · function

```
void Eigen::GpuDeviceProperties::initialize()
```

AST · строки 64–105

```
65 Если (!initialized_)
72   Если (first_.exchange(false))
74     Объявляет — int num_devices;
75     Объявляет — gpuError_t status = gpuGetDeviceCount(&num_devices);
76     Если (status != gpuSuccess)
77       Операция — std::cerr << "Failed to get the number of GPU devices: " << gpuGetErrorString(status) << std::endl
80       Вызывает gpu_assert(status == gpuSuccess)
82     Записывает в device_properties_ значение new gpuDeviceProp_t[num_devices]
83     Цикл — for (int i = 0; i < num_devices; ++i)
84       Записывает в status значение gpuGetDeviceProperties(&device_properties_[i], i)
85       Если (status != gpuSuccess)
86         Операция — std::cerr << "Failed to initialize GPU device #" << i << ": " << gpuGetErrorString(status) << std::endl
91         Вызывает gpu_assert(status == gpuSuccess)
95     Вызывает std::atomic_thread_fence(std::memory_order_release)
96     Записывает в initialized_ значение true
97   Иначе
99     Цикл с условием — while (!initialized_)
100       Вызывает std::atomic_thread_fence(std::memory_order_acquire)
101       Вызывает std::this_thread::sleep_for(std::chrono::milliseconds(1000))
```

<a id="sym-1803198"></a>

## Eigen::GetGpuDeviceProperties

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 113 · function

```
EIGEN_ALWAYS_INLINE const GpuDeviceProperties & Eigen::GetGpuDeviceProperties()
```

Границы Ctags · строки 113–119

```
114 Объявляет — static GpuDeviceProperties* deviceProperties = new GpuDeviceProperties();
115 Если (!deviceProperties->isInitialized())
116   Вызывает deviceProperties->initialize()
118 Возвращает *deviceProperties
```

<a id="sym-1803199"></a>

## Eigen::GetGpuDeviceProperties

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 121 · function

```
EIGEN_ALWAYS_INLINE const gpuDeviceProp_t & Eigen::GetGpuDeviceProperties(int device)
```

Границы Ctags · строки 121–123

```
122 Возвращает GetGpuDeviceProperties().get(device)
```

<a id="sym-1803200"></a>

## Eigen::GpuStreamDevice::GpuStreamDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 130 · function

```
Eigen::GpuStreamDevice::GpuStreamDevice()
```

AST · строки 130–132

```
130 Инициализирует — : stream_(&default_stream), scratch_(NULL), semaphore_(NULL)
131 Вызывает gpuGetDevice(&device_)
```

<a id="sym-1803201"></a>

## Eigen::GpuStreamDevice::GpuStreamDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 134 · function

```
Eigen::GpuStreamDevice::GpuStreamDevice(int device)
```

AST · строки 134–134

```
134 Инициализирует — : stream_(&default_stream), device_(device), scratch_(NULL), semaphore_(NULL)
134 Пустое тело функции.
```

<a id="sym-1803202"></a>

## Eigen::GpuStreamDevice::GpuStreamDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 139 · function

```
Eigen::GpuStreamDevice::GpuStreamDevice(const gpuStream_t * stream,int device=-1)
```

AST с фрагментами · строки 139–151

```
140 Инициализирует — : stream_(stream), device_(device), scratch_(NULL), semaphore_(NULL)
141 Если (device < 0)
142   Вызывает gpuGetDevice(&device_)
143 Иначе
144   Объявляет — int num_devices;
145   Объявляет — gpuError_t err = gpuGetDeviceCount(&num_devices);
146   Вызывает EIGEN_UNUSED_VARIABLE(err)
147   Вызывает gpu_assert(err == gpuSuccess)
148   Вызывает gpu_assert(device < num_devices)
149   Записывает в device_ значение device
```

<a id="sym-1803203"></a>

## Eigen::GpuStreamDevice::~GpuStreamDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 153 · function

```
Eigen::GpuStreamDevice::~GpuStreamDevice()
```

AST · строки 153–157

```
154 Если (scratch_)
155   Вызывает deallocate(scratch_)
```

<a id="sym-1803204"></a>

## Eigen::GpuStreamDevice::stream

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 159 · function

```
const gpuStream_t & Eigen::GpuStreamDevice::stream() const
```

Границы Ctags · строки 159–159

```
159 Возвращает *stream_
```

<a id="sym-1803205"></a>

## Eigen::GpuStreamDevice::deviceProperties

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 160 · function

```
const gpuDeviceProp_t & Eigen::GpuStreamDevice::deviceProperties() const
```

Возвращает результат GetGpuDeviceProperties с аргументами device_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 160–162

```
161 Возвращает GetGpuDeviceProperties(device_)
```

<a id="sym-1803206"></a>

## Eigen::GpuStreamDevice::allocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 163 · function

```
void * Eigen::GpuStreamDevice::allocate(size_t num_bytes) const
```

AST с фрагментами · строки 163–172

```
164 Объявляет — gpuError_t err = gpuSetDevice(device_);
165 Вызывает EIGEN_UNUSED_VARIABLE(err)
166 Вызывает gpu_assert(err == gpuSuccess)
167 Объявляет — void* result;
168 Записывает в err значение gpuMalloc(&result, num_bytes)
169 Вызывает gpu_assert(err == gpuSuccess)
170 Вызывает gpu_assert(result != NULL)
171 Возвращает result
```

<a id="sym-1803207"></a>

## Eigen::GpuStreamDevice::deallocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 173 · function

```
void Eigen::GpuStreamDevice::deallocate(void * buffer) const
```

AST с фрагментами · строки 173–180

```
174 Объявляет — gpuError_t err = gpuSetDevice(device_);
175 Вызывает EIGEN_UNUSED_VARIABLE(err)
176 Вызывает gpu_assert(err == gpuSuccess)
177 Вызывает gpu_assert(buffer != NULL)
178 Записывает в err значение gpuFree(buffer)
179 Вызывает gpu_assert(err == gpuSuccess)
```

<a id="sym-1803208"></a>

## Eigen::GpuStreamDevice::scratchpad

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 182 · function

```
void * Eigen::GpuStreamDevice::scratchpad() const
```

AST · строки 182–187

```
183 Если (scratch_ == NULL)
184   Записывает в scratch_ значение allocate(kGpuScratchSize + sizeof(unsigned int))
186 Возвращает scratch_
```

<a id="sym-1803209"></a>

## Eigen::GpuStreamDevice::semaphore

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 189 · function

```
unsigned int * Eigen::GpuStreamDevice::semaphore() const
```

AST с фрагментами · строки 189–198

```
190 Если (semaphore_ == NULL)
191   Объявляет — char* scratch = static_cast<char*>(scratchpad()) + kGpuScratchSize;
192   Записывает в semaphore_ значение reinterpret_cast<unsigned int*>(scratch)
193   Объявляет — gpuError_t err = gpuMemsetAsync(semaphore_, 0, sizeof(unsigned int), *stream_);
194   Вызывает EIGEN_UNUSED_VARIABLE(err)
195   Вызывает gpu_assert(err == gpuSuccess)
197 Возвращает semaphore_
```

<a id="sym-1803210"></a>

## Eigen::GpuDevice::GpuDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 210 · function

```
Eigen::GpuDevice::GpuDevice(const StreamInterface * stream)
```

AST · строки 210–212

```
210 Инициализирует — : stream_(stream), max_blocks_(INT_MAX)
211 Вызывает eigen_assert(stream)
```

<a id="sym-1803211"></a>

## Eigen::GpuDevice::GpuDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 213 · function

```
Eigen::GpuDevice::GpuDevice(const StreamInterface * stream,int num_blocks)
```

AST · строки 213–215

```
213 Инициализирует — : stream_(stream), max_blocks_(num_blocks)
214 Вызывает eigen_assert(stream)
```

<a id="sym-1803212"></a>

## Eigen::GpuDevice::stream

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 217 · function

```
EIGEN_STRONG_INLINE const gpuStream_t & Eigen::GpuDevice::stream() const
```

Возвращает результат stream_->stream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 217–219

```
218 Возвращает stream_->stream()
```

<a id="sym-1803213"></a>

## Eigen::GpuDevice::allocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 221 · function

```
EIGEN_STRONG_INLINE void * Eigen::GpuDevice::allocate(size_t num_bytes) const
```

Возвращает результат stream_->allocate с аргументами num_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–223

```
222 Возвращает stream_->allocate(num_bytes)
```

<a id="sym-1803214"></a>

## Eigen::GpuDevice::deallocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 225 · function

```
EIGEN_STRONG_INLINE void Eigen::GpuDevice::deallocate(void * buffer) const
```

Передаёт управление stream_->deallocate с аргументами buffer. Сам вызов записан как отдельная инструкция.

AST · строки 225–227

```
226 Вызывает stream_->deallocate(buffer)
```

<a id="sym-1803215"></a>

## Eigen::GpuDevice::allocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 229 · function

```
EIGEN_STRONG_INLINE void * Eigen::GpuDevice::allocate_temp(size_t num_bytes) const
```

Возвращает результат stream_->allocate с аргументами num_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–231

```
230 Возвращает stream_->allocate(num_bytes)
```

<a id="sym-1803216"></a>

## Eigen::GpuDevice::deallocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 233 · function

```
EIGEN_STRONG_INLINE void Eigen::GpuDevice::deallocate_temp(void * buffer) const
```

Передаёт управление stream_->deallocate с аргументами buffer. Сам вызов записан как отдельная инструкция.

AST · строки 233–235

```
234 Вызывает stream_->deallocate(buffer)
```

<a id="sym-1803217"></a>

## Eigen::GpuDevice::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 238 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Type Eigen::GpuDevice::get(Type data) const
```

AST · строки 238–240

```
239 Возвращает data
```

<a id="sym-1803218"></a>

## Eigen::GpuDevice::scratchpad

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 242 · function

```
EIGEN_STRONG_INLINE void * Eigen::GpuDevice::scratchpad() const
```

Возвращает результат stream_->scratchpad без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–244

```
243 Возвращает stream_->scratchpad()
```

<a id="sym-1803219"></a>

## Eigen::GpuDevice::semaphore

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 246 · function

```
EIGEN_STRONG_INLINE unsigned int * Eigen::GpuDevice::semaphore() const
```

Возвращает результат stream_->semaphore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–248

```
247 Возвращает stream_->semaphore()
```

<a id="sym-1803220"></a>

## Eigen::GpuDevice::memcpy

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 250 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::GpuDevice::memcpy(void * dst,const void * src,size_t n) const
```

AST с фрагментами · строки 250–262

```
251 Ветка препроцессора — #ifndef EIGEN_GPU_COMPILE_PHASE
252   Объявляет — gpuError_t err = gpuMemcpyAsync(dst, src, n, gpuMemcpyDeviceToDevice, stream_->stream());
254   Вызывает EIGEN_UNUSED_VARIABLE(err)
255   Вызывает gpu_assert(err == gpuSuccess)
256   Ветка препроцессора — #else
257     Вызывает EIGEN_UNUSED_VARIABLE(dst)
258     Вызывает EIGEN_UNUSED_VARIABLE(src)
259     Вызывает EIGEN_UNUSED_VARIABLE(n)
260     Вызывает eigen_assert(false && "The default device should be used instead to generate kernel code")
```

<a id="sym-1803221"></a>

## Eigen::GpuDevice::memcpyHostToDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 264 · function

```
EIGEN_STRONG_INLINE void Eigen::GpuDevice::memcpyHostToDevice(void * dst,const void * src,size_t n) const
```

AST с фрагментами · строки 264–269

```
265 Объявляет — gpuError_t err = gpuMemcpyAsync(dst, src, n, gpuMemcpyHostToDevice, stream_->stream());
267 Вызывает EIGEN_UNUSED_VARIABLE(err)
268 Вызывает gpu_assert(err == gpuSuccess)
```

<a id="sym-1803222"></a>

## Eigen::GpuDevice::memcpyDeviceToHost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 271 · function

```
EIGEN_STRONG_INLINE void Eigen::GpuDevice::memcpyDeviceToHost(void * dst,const void * src,size_t n) const
```

AST с фрагментами · строки 271–276

```
272 Объявляет — gpuError_t err = gpuMemcpyAsync(dst, src, n, gpuMemcpyDeviceToHost, stream_->stream());
274 Вызывает EIGEN_UNUSED_VARIABLE(err)
275 Вызывает gpu_assert(err == gpuSuccess)
```

<a id="sym-1803223"></a>

## Eigen::GpuDevice::memset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 278 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::GpuDevice::memset(void * buffer,int c,size_t n) const
```

AST с фрагментами · строки 278–286

```
279 Ветка препроцессора — #ifndef EIGEN_GPU_COMPILE_PHASE
280   Объявляет — gpuError_t err = gpuMemsetAsync(buffer, c, n, stream_->stream());
281   Вызывает EIGEN_UNUSED_VARIABLE(err)
282   Вызывает gpu_assert(err == gpuSuccess)
283   Ветка препроцессора — #else
284     Вызывает eigen_assert(false && "The default device should be used instead to generate kernel code")
```

<a id="sym-1803224"></a>

## Eigen::GpuDevice::numThreads

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 288 · function

```
EIGEN_STRONG_INLINE size_t Eigen::GpuDevice::numThreads() const
```

AST · строки 288–291

```
290 Возвращает 32
```

<a id="sym-1803225"></a>

## Eigen::GpuDevice::firstLevelCacheSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 293 · function

```
EIGEN_STRONG_INLINE size_t Eigen::GpuDevice::firstLevelCacheSize() const
```

AST · строки 293–296

```
295 Возвращает 48*1024
```

<a id="sym-1803226"></a>

## Eigen::GpuDevice::lastLevelCacheSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 298 · function

```
EIGEN_STRONG_INLINE size_t Eigen::GpuDevice::lastLevelCacheSize() const
```

Возвращает результат firstLevelCacheSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–302

```
301 Возвращает firstLevelCacheSize()
```

<a id="sym-1803227"></a>

## Eigen::GpuDevice::synchronize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 304 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::GpuDevice::synchronize() const
```

AST · строки 304–316

```
305 Ветка препроцессора — #ifndef EIGEN_GPU_COMPILE_PHASE
306   Объявляет — gpuError_t err = gpuStreamSynchronize(stream_->stream());
307   Если (err != gpuSuccess)
308     Операция — std::cerr << "Error detected in GPU stream: " << gpuGetErrorString(err) << std::endl
311     Вызывает gpu_assert(err == gpuSuccess)
313   Ветка препроцессора — #else
314     Вызывает gpu_assert(false && "The default device should be used instead to generate kernel code")
```

<a id="sym-1803228"></a>

## Eigen::GpuDevice::getNumGpuMultiProcessors

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 318 · function

```
EIGEN_STRONG_INLINE int Eigen::GpuDevice::getNumGpuMultiProcessors() const
```

AST · строки 318–320

```
319 Возвращает stream_->deviceProperties().multiProcessorCount
```

<a id="sym-1803229"></a>

## Eigen::GpuDevice::maxGpuThreadsPerBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 321 · function

```
EIGEN_STRONG_INLINE int Eigen::GpuDevice::maxGpuThreadsPerBlock() const
```

AST · строки 321–323

```
322 Возвращает stream_->deviceProperties().maxThreadsPerBlock
```

<a id="sym-1803230"></a>

## Eigen::GpuDevice::maxGpuThreadsPerMultiProcessor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 324 · function

```
EIGEN_STRONG_INLINE int Eigen::GpuDevice::maxGpuThreadsPerMultiProcessor() const
```

AST · строки 324–326

```
325 Возвращает stream_->deviceProperties().maxThreadsPerMultiProcessor
```

<a id="sym-1803231"></a>

## Eigen::GpuDevice::sharedMemPerBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 327 · function

```
EIGEN_STRONG_INLINE int Eigen::GpuDevice::sharedMemPerBlock() const
```

AST · строки 327–329

```
328 Возвращает stream_->deviceProperties().sharedMemPerBlock
```

<a id="sym-1803232"></a>

## Eigen::GpuDevice::majorDeviceVersion

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 330 · function

```
EIGEN_STRONG_INLINE int Eigen::GpuDevice::majorDeviceVersion() const
```

AST · строки 330–332

```
331 Возвращает stream_->deviceProperties().major
```

<a id="sym-1803233"></a>

## Eigen::GpuDevice::minorDeviceVersion

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 333 · function

```
EIGEN_STRONG_INLINE int Eigen::GpuDevice::minorDeviceVersion() const
```

AST · строки 333–335

```
334 Возвращает stream_->deviceProperties().minor
```

<a id="sym-1803234"></a>

## Eigen::GpuDevice::maxBlocks

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 337 · function

```
EIGEN_STRONG_INLINE int Eigen::GpuDevice::maxBlocks() const
```

AST · строки 337–339

```
338 Возвращает max_blocks_
```

<a id="sym-1803235"></a>

## Eigen::GpuDevice::ok

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 343 · function

```
bool Eigen::GpuDevice::ok() const
```

AST · строки 343–350

```
344 Ветка препроцессора — #ifdef EIGEN_GPUCC
345   Объявляет — gpuError_t error = gpuStreamQuery(stream_->stream());
346   Возвращает (error == gpuSuccess) || (error == gpuErrorNotReady)
347   Ветка препроцессора — #else
348     Возвращает false
```

<a id="sym-1803236"></a>

## Eigen::setGpuSharedMemConfig

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceGpu.h, строка 373 · function

```
EIGEN_DEVICE_FUNC void Eigen::setGpuSharedMemConfig(gpuSharedMemConfig config)
```

AST с фрагментами · строки 373–381

```
374 Ветка препроцессора — #ifndef EIGEN_GPU_COMPILE_PHASE
375   Объявляет — gpuError_t status = gpuDeviceSetSharedMemConfig(config);
376   Вызывает EIGEN_UNUSED_VARIABLE(status)
377   Вызывает gpu_assert(status == gpuSuccess)
378   Ветка препроцессора — #else
379     Вызывает EIGEN_UNUSED_VARIABLE(config)
```

<a id="sym-1803237"></a>

## Eigen::TensorSycl::internal::SyclDeviceInfo::SyclDeviceInfo

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 26 · function

```
Eigen::TensorSycl::internal::SyclDeviceInfo::SyclDeviceInfo(cl::sycl::queue queue)
```

AST · строки 26–55

```
27 Инициализирует — : local_mem_type( queue.get_device() .template get_info<cl::sycl::info::device::local_mem_type>()), max_work_item_sizes( queue.get_device() .template get_info< cl::sycl::info::device::max_work_item_sizes>()), max_mem_alloc_size( queue.get_device() .template get_info< cl::sycl::info::device::max_mem_alloc_size>()), max_compute_units(queue.get_device() .template get_info< cl::sycl::info::device::max_compute_units>()), max_work_group_size( queue.get_device() .template get_info< cl::sycl::info::device::max_work_group_size>()), local_mem_size( queue.get_device() .template get_info<cl::sycl::info::device::local_mem_size>()), platform_name(queue.get_device() .get_platform() .template get_info<cl::sycl::info::platform::name>()), device_name(queue.get_device() .template get_info<cl::sycl::info::device::name>()), device_vendor( queue.get_device() .template get_info<cl::sycl::info::device::vendor>())
55 Пустое тело функции.
```

<a id="sym-1803238"></a>

## Eigen::get_sycl_supported_devices

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 75 · function

```
decltype(cl::sycl::device::get_devices ()) Eigen::get_sycl_supported_devices()
```

AST · строки 75–103

```
77 Ветка препроцессора — #ifdef EIGEN_SYCL_USE_DEFAULT_SELECTOR
78   Возвращает {cl::sycl::device(cl::sycl::default_selector())}
79   Ветка препроцессора — #else
80     Объявляет — std::vector<cl::sycl::device> supported_devices;
81     Объявляет — auto platform_list = cl::sycl::platform::get_platforms();
82     Перебор — for (const auto &platform : platform_list)
83       Объявляет — auto device_list = platform.get_devices();
84       Объявляет — auto platform_name = platform.template get_info<cl::sycl::info::platform::name>();
86       Вызывает std::transform(platform_name.begin(), platform_name.end(), platform_name.begin(), ::tolower)
88       Перебор — for (const auto &device : device_list)
89         Объявляет — auto vendor = device.template get_info<cl::sycl::info::device::vendor>();
90         Вызывает std::transform(vendor.begin(), vendor.end(), vendor.begin(), ::tolower)
91         Объявляет — bool unsupported_condition = (device.is_cpu() && platform_name.find("amd") != std::string::npos && vendor.find("apu") == std::string::npos) || (platform_name.find("experimental") != std::string::npos) || device.is_host();
96         Если (!unsupported_condition)
97           Вызывает supported_devices.push_back(device)
101     Возвращает supported_devices
```

<a id="sym-1803239"></a>

## Eigen::QueueInterface::QueueInterface

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 109 · function

```
Eigen::QueueInterface::QueueInterface(const DeviceOrSelector & dev_or_sel,cl::sycl::async_handler handler,unsigned num_threads=std::thread::hardware_concurrency ())
```

AST с фрагментами · строки 109–126

```
112 Инициализирует — : m_queue(dev_or_sel, handler), #ifdef EIGEN_SYCL_USE_PROGRAM_CLASS m_prog(m_queue.get_context(), get_sycl_supported_devices()), #endif m_thread_pool(num_threads), m_device_info(m_queue)
118 Ветка препроцессора — #ifdef EIGEN_SYCL_USE_PROGRAM_CLASS
119   Вызывает m_prog.build_with_kernel_type<DeviceOrSelector>()
120   Объявляет — auto f = [&](cl::sycl::handler &cgh) { cgh.single_task<DeviceOrSelector>(m_prog.get_kernel<DeviceOrSelector>(), [=]() {}) };
124   Вызывает EIGEN_SYCL_TRY_CATCH(m_queue.submit(f))
```

<a id="sym-1803240"></a>

## Eigen::QueueInterface::QueueInterface::__anon49600da60102

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 120 · function

```
Eigen::QueueInterface::QueueInterface::__anon49600da60102(cl::sycl::handler &cgh)
```

Лямбда AST с фрагментами · строки 120–123

```
120 Захват лямбды — [&]
121 Вызывает cgh.single_task<DeviceOrSelector>(m_prog.get_kernel<DeviceOrSelector>(), [=]() {})
```

<a id="sym-1803241"></a>

## Eigen::QueueInterface::QueueInterface::__anon49600da60102::__anon49600da60202

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 122 · function

```
Eigen::QueueInterface::QueueInterface::__anon49600da60102::__anon49600da60202()
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [=]
122 Пустое тело функции.
```

<a id="sym-1803242"></a>

## Eigen::QueueInterface::__anon49600da60302

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 133 · function

```
Eigen::QueueInterface::__anon49600da60302(cl::sycl::exception_list l)
```

Лямбда AST · строки 133–135

```
133 Захват лямбды — [this]
134 Записывает в this->exception_caught_ значение this->sycl_async_handler(l)
```

<a id="sym-1803243"></a>

## Eigen::QueueInterface::QueueInterface

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 129 · function

```
Eigen::QueueInterface::QueueInterface(const DeviceOrSelector & dev_or_sel,unsigned num_threads=std::thread::hardware_concurrency ())
```

AST · строки 129–136

```
132 Инициализирует — : QueueInterface(dev_or_sel, [this](cl::sycl::exception_list l) { this->exception_caught_ = this->sycl_async_handler(l); }, num_threads)
136 Пустое тело функции.
```

<a id="sym-1803244"></a>

## Eigen::QueueInterface::program

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 139 · function

```
EIGEN_STRONG_INLINE cl::sycl::program & Eigen::QueueInterface::program() const
```

Границы Ctags · строки 139–139

```
139 Возвращает m_prog
```

<a id="sym-1803245"></a>

## Eigen::QueueInterface::attach_buffer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 143 · function

```
EIGEN_STRONG_INLINE void * Eigen::QueueInterface::attach_buffer(cl::sycl::buffer<buffer_scalar_t,1> & buf) const
```

AST · строки 143–147

```
145 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
146 Возвращает static_cast<void *>(pMapper.add_pointer(buf))
```

<a id="sym-1803246"></a>

## Eigen::QueueInterface::detach_buffer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 150 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::detach_buffer(void * p) const
```

AST · строки 150–153

```
151 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
152 Вызывает TensorSycl::internal::SYCLfree<false>(p, pMapper)
```

<a id="sym-1803247"></a>

## Eigen::QueueInterface::allocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 163 · function

```
EIGEN_STRONG_INLINE void * Eigen::QueueInterface::allocate(size_t num_bytes) const
```

AST · строки 163–172

```
164 Ветка препроцессора — #if EIGEN_MAX_ALIGN_BYTES > 0
165   Объявляет — size_t align = num_bytes % EIGEN_MAX_ALIGN_BYTES;
166   Если (align > 0)
167     Обновляет num_bytes операцией += с EIGEN_MAX_ALIGN_BYTES - align
170 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
171 Возвращает TensorSycl::internal::SYCLmalloc(num_bytes, pMapper)
```

<a id="sym-1803248"></a>

## Eigen::QueueInterface::allocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 174 · function

```
EIGEN_STRONG_INLINE void * Eigen::QueueInterface::allocate_temp(size_t num_bytes) const
```

AST · строки 174–202

```
175 Ветка препроцессора — #if EIGEN_MAX_ALIGN_BYTES > 0
176   Объявляет — size_t align = num_bytes % EIGEN_MAX_ALIGN_BYTES;
177   Если (align > 0)
178     Обновляет num_bytes операцией += с EIGEN_MAX_ALIGN_BYTES - align
181 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
182 Ветка препроцессора — #ifndef EIGEN_SYCL_NO_REUSE_BUFFERS
183   Если (scratch_buffers.empty())
184     Возвращает TensorSycl::internal::SYCLmalloc(num_bytes, pMapper)
185     Операция — ;
186   Иначе
187     Цикл — for (auto it = scratch_buffers.begin(); it != scratch_buffers.end();)
188       Объявляет — auto buff = pMapper.get_buffer(*it);
189       Если (buff.get_size() >= num_bytes)
190         Объявляет — auto ptr = *it;
191         Вызывает scratch_buffers.erase(it)
192         Возвращает ptr
193       Иначе
194         Операция — ++it
197     Возвращает TensorSycl::internal::SYCLmalloc(num_bytes, pMapper)
199   Ветка препроцессора — #else
200     Возвращает TensorSycl::internal::SYCLmalloc(num_bytes, pMapper)
```

<a id="sym-1803249"></a>

## Eigen::QueueInterface::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 206 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorSycl::internal::RangeAccess<cl::sycl::access::mode::read_write,data_t> Eigen::QueueInterface::get(data_t * data) const
```

AST · строки 206–208

```
207 Возвращает get_range_accessor<cl::sycl::access::mode::read_write, data_t>(data)
```

<a id="sym-1803250"></a>

## Eigen::QueueInterface::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 210 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE data_t * Eigen::QueueInterface::get(TensorSycl::internal::RangeAccess<cl::sycl::access::mode::read_write,data_t> data) const
```

AST · строки 210–215

```
214 Возвращает static_cast<data_t *>(data.get_virtual_pointer())
```

<a id="sym-1803251"></a>

## Eigen::QueueInterface::deallocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 217 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::deallocate_temp(void * p) const
```

AST · строки 217–224

```
218 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
219 Ветка препроцессора — #ifndef EIGEN_SYCL_NO_REUSE_BUFFERS
220   Вызывает scratch_buffers.insert(p)
221   Ветка препроцессора — #else
222     Вызывает TensorSycl::internal::SYCLfree(p, pMapper)
```

<a id="sym-1803252"></a>

## Eigen::QueueInterface::deallocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 226 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::deallocate_temp(const TensorSycl::internal::RangeAccess<AcMd,T> & p) const
```

AST · строки 226–229

```
228 Вызывает deallocate_temp(p.get_virtual_pointer())
```

<a id="sym-1803253"></a>

## Eigen::QueueInterface::deallocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 233 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::deallocate(void * p) const
```

AST · строки 233–236

```
234 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
235 Вызывает TensorSycl::internal::SYCLfree(p, pMapper)
```

<a id="sym-1803254"></a>

## Eigen::QueueInterface::deallocate_all

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 238 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::deallocate_all() const
```

AST · строки 238–244

```
239 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
240 Вызывает TensorSycl::internal::SYCLfreeAll(pMapper)
241 Ветка препроцессора — #ifndef EIGEN_SYCL_NO_REUSE_BUFFERS
242   Вызывает scratch_buffers.clear()
```

<a id="sym-1803255"></a>

## Eigen::QueueInterface::memcpyHostToDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 250 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::memcpyHostToDevice(void * dst,const void * src,size_t n,std::function<void ()> callback) const
```

AST · строки 250–272

```
253 Объявляет — static const auto write_mode = cl::sycl::access::mode::discard_write;
254 Объявляет — static const auto global_access = cl::sycl::access::target::global_buffer;
255 Операция — typedef cl::sycl::accessor<buffer_scalar_t, 1, write_mode, global_access> write_accessor;
257 Если (n == 0)
258   Если (callback)
258     Вызывает callback()
259   Завершает вызов без значения
261 Обновляет n операцией /= с sizeof(buffer_scalar_t)
262 Объявляет — auto f = [&](cl::sycl::handler &cgh) { write_accessor dst_acc = get_range_accessor<write_mode>(cgh, dst, n); buffer_scalar_t const *ptr = static_cast<buffer_scalar_t const *>(src); auto non_deleter = [](buffer_scalar_t const *) {}; std::shared_ptr<const buffer_scalar_t> s_ptr(ptr, non_deleter); cgh.copy(s_ptr, dst_acc); };
269 Объявляет — cl::sycl::event e;
270 Вызывает EIGEN_SYCL_TRY_CATCH(e = m_queue.submit(f))
271 Вызывает synchronize_and_callback(e, callback)
```

<a id="sym-1803256"></a>

## Eigen::QueueInterface::memcpyHostToDevice::__anon49600da60402

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 262 · function

```
Eigen::QueueInterface::memcpyHostToDevice::__anon49600da60402(cl::sycl::handler &cgh)
```

Лямбда AST · строки 262–268

```
262 Захват лямбды — [&]
263 Объявляет — write_accessor dst_acc = get_range_accessor<write_mode>(cgh, dst, n);
264 Объявляет — buffer_scalar_t const *ptr = static_cast<buffer_scalar_t const *>(src);
265 Объявляет — auto non_deleter = [](buffer_scalar_t const *) {};
266 Объявляет — std::shared_ptr<const buffer_scalar_t> s_ptr(ptr, non_deleter);
267 Вызывает cgh.copy(s_ptr, dst_acc)
```

<a id="sym-1803257"></a>

## Eigen::QueueInterface::memcpyHostToDevice::__anon49600da60402::__anon49600da60502

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 265 · function

```
Eigen::QueueInterface::memcpyHostToDevice::__anon49600da60402::__anon49600da60502(buffer_scalar_t const *)
```

Лямбда AST · строки 265–265

```
265 Захват лямбды — []
265 Пустое тело функции.
```

<a id="sym-1803258"></a>

## Eigen::QueueInterface::memcpyDeviceToHost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 278 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::memcpyDeviceToHost(void * dst,const void * src,size_t n,std::function<void ()> callback) const
```

AST · строки 278–300

```
281 Объявляет — static const auto read_mode = cl::sycl::access::mode::read;
282 Объявляет — static const auto global_access = cl::sycl::access::target::global_buffer;
283 Операция — typedef cl::sycl::accessor<buffer_scalar_t, 1, read_mode, global_access> read_accessor;
285 Если (n == 0)
286   Если (callback)
286     Вызывает callback()
287   Завершает вызов без значения
289 Обновляет n операцией /= с sizeof(buffer_scalar_t)
290 Объявляет — auto f = [&](cl::sycl::handler &cgh) { read_accessor src_acc = get_range_accessor<read_mode>(cgh, src, n); buffer_scalar_t *ptr = static_cast<buffer_scalar_t *>(dst); auto non_deleter = [](buffer_scalar_t *) {}; std::shared_ptr<buffer_scalar_t> s_ptr(ptr, non_deleter); cgh.copy(src_acc, s_ptr); };
297 Объявляет — cl::sycl::event e;
298 Вызывает EIGEN_SYCL_TRY_CATCH(e = m_queue.submit(f))
299 Вызывает synchronize_and_callback(e, callback)
```

<a id="sym-1803259"></a>

## Eigen::QueueInterface::memcpyDeviceToHost::__anon49600da60602

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 290 · function

```
Eigen::QueueInterface::memcpyDeviceToHost::__anon49600da60602(cl::sycl::handler &cgh)
```

Лямбда AST · строки 290–296

```
290 Захват лямбды — [&]
291 Объявляет — read_accessor src_acc = get_range_accessor<read_mode>(cgh, src, n);
292 Объявляет — buffer_scalar_t *ptr = static_cast<buffer_scalar_t *>(dst);
293 Объявляет — auto non_deleter = [](buffer_scalar_t *) {};
294 Объявляет — std::shared_ptr<buffer_scalar_t> s_ptr(ptr, non_deleter);
295 Вызывает cgh.copy(src_acc, s_ptr)
```

<a id="sym-1803260"></a>

## Eigen::QueueInterface::memcpyDeviceToHost::__anon49600da60602::__anon49600da60702

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 293 · function

```
Eigen::QueueInterface::memcpyDeviceToHost::__anon49600da60602::__anon49600da60702(buffer_scalar_t *)
```

Лямбда AST · строки 293–293

```
293 Захват лямбды — []
293 Пустое тело функции.
```

<a id="sym-1803261"></a>

## Eigen::QueueInterface::memcpy

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 305 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::memcpy(void * dst,const void * src,size_t n) const
```

AST · строки 305–320

```
306 Объявляет — static const auto read_mode = cl::sycl::access::mode::read;
307 Объявляет — static const auto write_mode = cl::sycl::access::mode::discard_write;
308 Если (n == 0)
309   Завершает вызов без значения
311 Обновляет n операцией /= с sizeof(buffer_scalar_t)
312 Объявляет — auto f = [&](cl::sycl::handler &cgh) { auto src_acc = get_range_accessor<read_mode>(cgh, src, n); auto dst_acc = get_range_accessor<write_mode>(cgh, dst, n); cgh.copy(src_acc, dst_acc); };
317 Объявляет — cl::sycl::event e;
318 Вызывает EIGEN_SYCL_TRY_CATCH(e = m_queue.submit(f))
319 Вызывает async_synchronize(e)
```

<a id="sym-1803262"></a>

## Eigen::QueueInterface::memcpy::__anon49600da60802

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 312 · function

```
Eigen::QueueInterface::memcpy::__anon49600da60802(cl::sycl::handler &cgh)
```

Лямбда AST · строки 312–316

```
312 Захват лямбды — [&]
313 Объявляет — auto src_acc = get_range_accessor<read_mode>(cgh, src, n);
314 Объявляет — auto dst_acc = get_range_accessor<write_mode>(cgh, dst, n);
315 Вызывает cgh.copy(src_acc, dst_acc)
```

<a id="sym-1803263"></a>

## Eigen::QueueInterface::memset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 325 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::memset(void * data,int c,size_t n) const
```

AST · строки 325–341

```
326 Объявляет — static const auto write_mode = cl::sycl::access::mode::discard_write;
327 Если (n == 0)
328   Завершает вызов без значения
330 Обновляет n операцией /= с sizeof(buffer_scalar_t)
331 Объявляет — auto f = [&](cl::sycl::handler &cgh) { auto dst_acc = get_range_accessor<write_mode>(cgh, data, n); // The cast to uint8_t is here to match the behaviour of the standard // memset. The cast to buffer_scalar_t is needed to match the type of the // accessor (in case buffer_scalar_t is not uint8_t) cgh.fill(dst_acc, static_cast<buffer_scalar_t>(static_cast<uint8_t>(c))); };
338 Объявляет — cl::sycl::event e;
339 Вызывает EIGEN_SYCL_TRY_CATCH(e = m_queue.submit(f))
340 Вызывает async_synchronize(e)
```

<a id="sym-1803264"></a>

## Eigen::QueueInterface::memset::__anon49600da60902

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 331 · function

```
Eigen::QueueInterface::memset::__anon49600da60902(cl::sycl::handler &cgh)
```

Лямбда AST · строки 331–337

```
331 Захват лямбды — [&]
332 Объявляет — auto dst_acc = get_range_accessor<write_mode>(cgh, data, n);
336 Вызывает cgh.fill(dst_acc, static_cast<buffer_scalar_t>(static_cast<uint8_t>(c)))
```

<a id="sym-1803265"></a>

## Eigen::QueueInterface::get_range_accessor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 352 · function

```
EIGEN_STRONG_INLINE TensorSycl::internal::RangeAccess<AcMd,T> Eigen::QueueInterface::get_range_accessor(const void * ptr) const
```

AST · строки 352–378

```
353 Объявляет — static const auto global_access = cl::sycl::access::target::global_buffer;
354 Объявляет — static const auto is_place_holder = cl::sycl::access::placeholder::true_t;
355 Операция — typedef TensorSycl::internal::RangeAccess<AcMd, T> ret_type;
356 Операция — typedef const TensorSycl::internal::buffer_data_type_t *internal_ptr_t;
358 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
360 Объявляет — auto original_buffer = pMapper.get_buffer(ptr);
361 Объявляет — const ptrdiff_t offset = pMapper.get_offset(ptr);
362 Объявляет — const ptrdiff_t typed_offset = offset / sizeof(T);
363 Вызывает eigen_assert(typed_offset >= 0)
364 Объявляет — const auto typed_size = original_buffer.get_size() / sizeof(T);
365 Объявляет — auto buffer = original_buffer.template reinterpret< typename Eigen::internal::remove_const<T>::type>( cl::sycl::range<1>(typed_size));
368 Объявляет — const ptrdiff_t size = buffer.get_count() - typed_offset;
369 Вызывает eigen_assert(size >= 0)
370 Операция — typedef cl::sycl::accessor<typename Eigen::internal::remove_const<T>::type, 1, AcMd, global_access, is_place_holder> placeholder_accessor_t;
373 Объявляет — const auto start_ptr = static_cast<internal_ptr_t>(ptr) - offset;
374 Возвращает ret_type(placeholder_accessor_t(buffer, cl::sycl::range<1>(size), cl::sycl::id<1>(typed_offset)), static_cast<size_t>(typed_offset), reinterpret_cast<std::intptr_t>(start_ptr))
```

<a id="sym-1803266"></a>

## Eigen::QueueInterface::get_range_accessor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 385 · function

```
EIGEN_STRONG_INLINE cl::sycl::accessor<buffer_scalar_t,1,AcMd,cl::sycl::access::target::global_buffer> Eigen::QueueInterface::get_range_accessor(cl::sycl::handler & cgh,const void * ptr,const Index n_bytes) const
```

AST · строки 385–396

```
387 Объявляет — static const auto global_access = cl::sycl::access::target::global_buffer;
388 Вызывает eigen_assert(n_bytes >= 0)
389 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
390 Объявляет — auto buffer = pMapper.get_buffer(ptr);
391 Объявляет — const ptrdiff_t offset = pMapper.get_offset(ptr);
392 Вызывает eigen_assert(offset >= 0)
393 Вызывает eigen_assert(offset + n_bytes <= buffer.get_size())
394 Возвращает buffer.template get_access<AcMd, global_access>( cgh, cl::sycl::range<1>(n_bytes), cl::sycl::id<1>(offset))
```

<a id="sym-1803267"></a>

## Eigen::QueueInterface::get_sycl_accessor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 405 · function

```
EIGEN_STRONG_INLINE cl::sycl::accessor<buffer_scalar_t,1,AcMd,cl::sycl::access::target::global_buffer> Eigen::QueueInterface::get_sycl_accessor(cl::sycl::handler & cgh,const void * ptr) const
```

AST · строки 405–410

```
406 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
407 Возвращает pMapper.get_buffer(ptr) .template get_access<AcMd, cl::sycl::access::target::global_buffer>( cgh)
```

<a id="sym-1803268"></a>

## Eigen::QueueInterface::get_sycl_buffer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 412 · function

```
EIGEN_STRONG_INLINE cl::sycl::buffer<buffer_scalar_t,1> Eigen::QueueInterface::get_sycl_buffer(const void * ptr) const
```

Границы Ctags · строки 412–416

```
414 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
415 Возвращает pMapper.get_buffer(ptr)
```

<a id="sym-1803269"></a>

## Eigen::QueueInterface::get_offset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 418 · function

```
EIGEN_STRONG_INLINE ptrdiff_t Eigen::QueueInterface::get_offset(const void * ptr) const
```

AST · строки 418–421

```
419 Объявляет — std::lock_guard<std::mutex> lock(pmapper_mutex_);
420 Возвращает pMapper.get_offset(ptr)
```

<a id="sym-1803270"></a>

## Eigen::QueueInterface::binary_kernel_launcher

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 426 · function

```
EIGEN_ALWAYS_INLINE void Eigen::QueueInterface::binary_kernel_launcher(const Lhs & lhs,const Rhs & rhs,OutPtr outptr,Range thread_range,Index scratchSize,T...var) const
```

AST с фрагментами · строки 426–451

```
431 Объявляет — auto kernel_functor = [=](cl::sycl::handler &cgh) { // binding the placeholder accessors to a commandgroup handler lhs.bind(cgh); rhs.bind(cgh); outptr.bind(cgh); typedef cl::sycl::accessor<OutScalar, 1, cl::sycl::access::mode::read_write, cl::sycl::access::target::local> LocalAccessor; LocalAccessor scratch(cl::sycl::range<1>(scratchSize), cgh); cgh.parallel_for( #ifdef EIGEN_SYCL_USE_PROGRAM_CLASS program().template get_kernel<sycl_kernel>(), #endif thread_range, sycl_kernel(scratch, lhs, rhs, outptr, var...)); };
448 Объявляет — cl::sycl::event e;
449 Вызывает EIGEN_SYCL_TRY_CATCH(e = m_queue.submit(kernel_functor))
450 Вызывает async_synchronize(e)
```

<a id="sym-1803271"></a>

## Eigen::QueueInterface::binary_kernel_launcher::__anon49600da60a02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 431 · function

```
Eigen::QueueInterface::binary_kernel_launcher::__anon49600da60a02(cl::sycl::handler &cgh)
```

Лямбда AST с фрагментами · строки 431–447

```
431 Захват лямбды — [=]
433 Вызывает lhs.bind(cgh)
434 Вызывает rhs.bind(cgh)
435 Вызывает outptr.bind(cgh)
436 Операция — typedef cl::sycl::accessor<OutScalar, 1, cl::sycl::access::mode::read_write, cl::sycl::access::target::local> LocalAccessor;
441 Объявляет — LocalAccessor scratch(cl::sycl::range<1>(scratchSize), cgh);
442 Фрагмент с неоднозначным синтаксисом — cgh.parallel_for(
443 Ветка препроцессора — #ifdef EIGEN_SYCL_USE_PROGRAM_CLASS
444   Операция — program().template get_kernel<sycl_kernel>(), #endif thread_range, sycl_kernel(scratch, lhs, rhs, outptr, var...)
```

<a id="sym-1803272"></a>

## Eigen::QueueInterface::unary_kernel_launcher

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 455 · function

```
EIGEN_ALWAYS_INLINE void Eigen::QueueInterface::unary_kernel_launcher(const InPtr & inptr,OutPtr & outptr,Range thread_range,Index scratchSize,T...var) const
```

AST с фрагментами · строки 455–479

```
460 Объявляет — auto kernel_functor = [=](cl::sycl::handler &cgh) { // binding the placeholder accessors to a commandgroup handler inptr.bind(cgh); outptr.bind(cgh); typedef cl::sycl::accessor<OutScalar, 1, cl::sycl::access::mode::read_write, cl::sycl::access::target::local> LocalAccessor; LocalAccessor scratch(cl::sycl::range<1>(scratchSize), cgh); cgh.parallel_for( #ifdef EIGEN_SYCL_USE_PROGRAM_CLASS program().template get_kernel<sycl_kernel>(), #endif thread_range, sycl_kernel(scratch, inptr, outptr, var...)); };
476 Объявляет — cl::sycl::event e;
477 Вызывает EIGEN_SYCL_TRY_CATCH(e = m_queue.submit(kernel_functor))
478 Вызывает async_synchronize(e)
```

<a id="sym-1803273"></a>

## Eigen::QueueInterface::unary_kernel_launcher::__anon49600da60b02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 460 · function

```
Eigen::QueueInterface::unary_kernel_launcher::__anon49600da60b02(cl::sycl::handler &cgh)
```

Лямбда AST с фрагментами · строки 460–475

```
460 Захват лямбды — [=]
462 Вызывает inptr.bind(cgh)
463 Вызывает outptr.bind(cgh)
464 Операция — typedef cl::sycl::accessor<OutScalar, 1, cl::sycl::access::mode::read_write, cl::sycl::access::target::local> LocalAccessor;
469 Объявляет — LocalAccessor scratch(cl::sycl::range<1>(scratchSize), cgh);
470 Фрагмент с неоднозначным синтаксисом — cgh.parallel_for(
471 Ветка препроцессора — #ifdef EIGEN_SYCL_USE_PROGRAM_CLASS
472   Операция — program().template get_kernel<sycl_kernel>(), #endif thread_range, sycl_kernel(scratch, inptr, outptr, var...)
```

<a id="sym-1803274"></a>

## Eigen::QueueInterface::nullary_kernel_launcher

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 483 · function

```
EIGEN_ALWAYS_INLINE void Eigen::QueueInterface::nullary_kernel_launcher(const InPtr & inptr,Range thread_range,Index scratchSize,T...var) const
```

AST с фрагментами · строки 483–505

```
487 Объявляет — auto kernel_functor = [=](cl::sycl::handler &cgh) { // binding the placeholder accessors to a commandgroup handler inptr.bind(cgh); typedef cl::sycl::accessor<OutScalar, 1, cl::sycl::access::mode::read_write, cl::sycl::access::target::local> LocalAccessor; LocalAccessor scratch(cl::sycl::range<1>(scratchSize), cgh); cgh.parallel_for( #ifdef EIGEN_SYCL_USE_PROGRAM_CLASS program().template get_kernel<sycl_kernel>(), #endif thread_range, sycl_kernel(scratch, inptr, var...)); };
502 Объявляет — cl::sycl::event e;
503 Вызывает EIGEN_SYCL_TRY_CATCH(e = m_queue.submit(kernel_functor))
504 Вызывает async_synchronize(e)
```

<a id="sym-1803275"></a>

## Eigen::QueueInterface::nullary_kernel_launcher::__anon49600da60c02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 487 · function

```
Eigen::QueueInterface::nullary_kernel_launcher::__anon49600da60c02(cl::sycl::handler &cgh)
```

Лямбда AST с фрагментами · строки 487–501

```
487 Захват лямбды — [=]
489 Вызывает inptr.bind(cgh)
490 Операция — typedef cl::sycl::accessor<OutScalar, 1, cl::sycl::access::mode::read_write, cl::sycl::access::target::local> LocalAccessor;
495 Объявляет — LocalAccessor scratch(cl::sycl::range<1>(scratchSize), cgh);
496 Фрагмент с неоднозначным синтаксисом — cgh.parallel_for(
497 Ветка препроцессора — #ifdef EIGEN_SYCL_USE_PROGRAM_CLASS
498   Операция — program().template get_kernel<sycl_kernel>(), #endif thread_range, sycl_kernel(scratch, inptr, var...)
```

<a id="sym-1803276"></a>

## Eigen::QueueInterface::synchronize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 508 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::synchronize() const
```

AST · строки 508–514

```
509 Ветка препроцессора — #ifdef EIGEN_EXCEPTIONS
510   Вызывает m_queue.wait_and_throw()
511   Ветка препроцессора — #else
512     Вызывает m_queue.wait()
```

<a id="sym-1803277"></a>

## Eigen::QueueInterface::async_synchronize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 517 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::async_synchronize(cl::sycl::event e) const
```

AST · строки 517–522

```
518 Вызывает set_latest_event(e)
519 Ветка препроцессора — #ifndef EIGEN_SYCL_ASYNC_EXECUTION
520   Вызывает synchronize()
```

<a id="sym-1803278"></a>

## Eigen::QueueInterface::parallel_for_setup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 525 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::parallel_for_setup(Index n,Index & tileSize,Index & rng,Index & GRange) const
```

AST · строки 525–540

```
527 Записывает в tileSize значение static_cast<Index>(getNearestPowerOfTwoWorkGroupSize())
528 Записывает в tileSize значение std::min(static_cast<Index>(EIGEN_SYCL_LOCAL_THREAD_DIM0 * EIGEN_SYCL_LOCAL_THREAD_DIM1), static_cast<Index>(tileSize))
531 Записывает в rng значение n
532 Если (rng == 0)
532   Записывает в rng значение static_cast<Index>(1)
533 Записывает в GRange значение rng
534 Если (tileSize > GRange)
535   Записывает в tileSize значение GRange
536 Иначе
536   Если (GRange > tileSize)
537     Объявляет — Index xMode = static_cast<Index>(GRange % tileSize);
538     Если (xMode != 0)
538       Обновляет GRange операцией += с static_cast<Index>(tileSize - xMode)
```

<a id="sym-1803279"></a>

## Eigen::QueueInterface::parallel_for_setup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 545 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::parallel_for_setup(const std::array<Index,2> & input_dim,cl::sycl::range<2> & global_range,cl::sycl::range<2> & local_range) const
```

AST · строки 545–579

```
548 Объявляет — std::array<Index, 2> input_range = input_dim;
549 Объявляет — Index max_workgroup_Size = static_cast<Index>(getNearestPowerOfTwoWorkGroupSize());
551 Записывает в max_workgroup_Size значение std::min(static_cast<Index>(EIGEN_SYCL_LOCAL_THREAD_DIM0 * EIGEN_SYCL_LOCAL_THREAD_DIM1), static_cast<Index>(max_workgroup_Size))
555 Объявляет — Index pow_of_2 = static_cast<Index>(std::log2(max_workgroup_Size));
556 Записывает в local_range[1] значение static_cast<Index>(std::pow(2, static_cast<Index>(pow_of_2 / 2)))
558 Записывает в input_range[1] значение input_dim[1]
559 Если (input_range[1] == 0)
559   Записывает в input_range[1] значение static_cast<Index>(1)
560 Записывает в global_range[1] значение input_range[1]
561 Если (local_range[1] > global_range[1])
562   Записывает в local_range[1] значение global_range[1]
563 Иначе
563   Если (global_range[1] > local_range[1])
564     Объявляет — Index xMode = static_cast<Index>(global_range[1] % local_range[1]);
565     Если (xMode != 0)
566       Обновляет global_range[1] операцией += с static_cast<Index>(local_range[1] - xMode)
568 Записывает в local_range[0] значение static_cast<Index>(max_workgroup_Size / local_range[1])
569 Записывает в input_range[0] значение input_dim[0]
570 Если (input_range[0] == 0)
570   Записывает в input_range[0] значение static_cast<Index>(1)
571 Записывает в global_range[0] значение input_range[0]
572 Если (local_range[0] > global_range[0])
573   Записывает в local_range[0] значение global_range[0]
574 Иначе
574   Если (global_range[0] > local_range[0])
575     Объявляет — Index xMode = static_cast<Index>(global_range[0] % local_range[0]);
576     Если (xMode != 0)
577       Обновляет global_range[0] операцией += с static_cast<Index>(local_range[0] - xMode)
```

<a id="sym-1803280"></a>

## Eigen::QueueInterface::parallel_for_setup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 584 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::parallel_for_setup(const std::array<Index,3> & input_dim,cl::sycl::range<3> & global_range,cl::sycl::range<3> & local_range) const
```

AST · строки 584–633

```
587 Объявляет — std::array<Index, 3> input_range = input_dim;
588 Объявляет — Index max_workgroup_Size = static_cast<Index>(getNearestPowerOfTwoWorkGroupSize());
590 Записывает в max_workgroup_Size значение std::min(static_cast<Index>(EIGEN_SYCL_LOCAL_THREAD_DIM0 * EIGEN_SYCL_LOCAL_THREAD_DIM1), static_cast<Index>(max_workgroup_Size))
594 Объявляет — Index pow_of_2 = static_cast<Index>(std::log2(max_workgroup_Size));
595 Записывает в local_range[2] значение static_cast<Index>(std::pow(2, static_cast<Index>(pow_of_2 / 3)))
597 Записывает в input_range[2] значение input_dim[2]
598 Если (input_range[2] == 0)
598   Записывает в input_range[1] значение static_cast<Index>(1)
599 Записывает в global_range[2] значение input_range[2]
600 Если (local_range[2] > global_range[2])
601   Записывает в local_range[2] значение global_range[2]
602 Иначе
602   Если (global_range[2] > local_range[2])
603     Объявляет — Index xMode = static_cast<Index>(global_range[2] % local_range[2]);
604     Если (xMode != 0)
605       Обновляет global_range[2] операцией += с static_cast<Index>(local_range[2] - xMode)
607 Записывает в pow_of_2 значение static_cast<Index>( std::log2(static_cast<Index>(max_workgroup_Size / local_range[2])))
609 Записывает в local_range[1] значение static_cast<Index>(std::pow(2, static_cast<Index>(pow_of_2 / 2)))
611 Записывает в input_range[1] значение input_dim[1]
612 Если (input_range[1] == 0)
612   Записывает в input_range[1] значение static_cast<Index>(1)
613 Записывает в global_range[1] значение input_range[1]
614 Если (local_range[1] > global_range[1])
615   Записывает в local_range[1] значение global_range[1]
616 Иначе
616   Если (global_range[1] > local_range[1])
617     Объявляет — Index xMode = static_cast<Index>(global_range[1] % local_range[1]);
618     Если (xMode != 0)
619       Обновляет global_range[1] операцией += с static_cast<Index>(local_range[1] - xMode)
621 Записывает в local_range[0] значение static_cast<Index>(max_workgroup_Size / (local_range[1] * local_range[2]))
623 Записывает в input_range[0] значение input_dim[0]
624 Если (input_range[0] == 0)
624   Записывает в input_range[0] значение static_cast<Index>(1)
625 Записывает в global_range[0] значение input_range[0]
626 Если (local_range[0] > global_range[0])
627   Записывает в local_range[0] значение global_range[0]
628 Иначе
628   Если (global_range[0] > local_range[0])
629     Объявляет — Index xMode = static_cast<Index>(global_range[0] % local_range[0]);
630     Если (xMode != 0)
631       Обновляет global_range[0] операцией += с static_cast<Index>(local_range[0] - xMode)
```

<a id="sym-1803281"></a>

## Eigen::QueueInterface::has_local_memory

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 635 · function

```
EIGEN_STRONG_INLINE bool Eigen::QueueInterface::has_local_memory() const
```

AST · строки 635–644

```
636 Ветка препроцессора — #if !defined(EIGEN_SYCL_LOCAL_MEM) && defined(EIGEN_SYCL_NO_LOCAL_MEM)
637   Возвращает false
638   Ветка препроцессора — #elif defined(EIGEN_SYCL_LOCAL_MEM) && !defined(EIGEN_SYCL_NO_LOCAL_MEM)
639     Возвращает true
640     Ветка препроцессора — #else
641       Возвращает m_device_info.local_mem_type == cl::sycl::info::local_mem_type::local
```

<a id="sym-1803282"></a>

## Eigen::QueueInterface::max_buffer_size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 646 · function

```
EIGEN_STRONG_INLINE unsigned long Eigen::QueueInterface::max_buffer_size() const
```

AST · строки 646–648

```
647 Возвращает m_device_info.max_mem_alloc_size
```

<a id="sym-1803283"></a>

## Eigen::QueueInterface::getNumSyclMultiProcessors

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 650 · function

```
EIGEN_STRONG_INLINE unsigned long Eigen::QueueInterface::getNumSyclMultiProcessors() const
```

AST · строки 650–652

```
651 Возвращает m_device_info.max_compute_units
```

<a id="sym-1803284"></a>

## Eigen::QueueInterface::maxSyclThreadsPerBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 654 · function

```
EIGEN_STRONG_INLINE unsigned long Eigen::QueueInterface::maxSyclThreadsPerBlock() const
```

AST · строки 654–656

```
655 Возвращает m_device_info.max_work_group_size
```

<a id="sym-1803285"></a>

## Eigen::QueueInterface::maxWorkItemSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 658 · function

```
EIGEN_STRONG_INLINE cl::sycl::id<3> Eigen::QueueInterface::maxWorkItemSizes() const
```

Границы Ctags · строки 658–660

```
659 Возвращает m_device_info.max_work_item_sizes
```

<a id="sym-1803286"></a>

## Eigen::QueueInterface::majorDeviceVersion

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 663 · function

```
EIGEN_STRONG_INLINE int Eigen::QueueInterface::majorDeviceVersion() const
```

AST · строки 663–663

```
663 Возвращает 1
```

<a id="sym-1803287"></a>

## Eigen::QueueInterface::maxSyclThreadsPerMultiProcessor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 665 · function

```
EIGEN_STRONG_INLINE unsigned long Eigen::QueueInterface::maxSyclThreadsPerMultiProcessor() const
```

AST · строки 665–668

```
667 Возвращает 2
```

<a id="sym-1803288"></a>

## Eigen::QueueInterface::sharedMemPerBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 670 · function

```
EIGEN_STRONG_INLINE size_t Eigen::QueueInterface::sharedMemPerBlock() const
```

AST · строки 670–672

```
671 Возвращает m_device_info.local_mem_size
```

<a id="sym-1803289"></a>

## Eigen::QueueInterface::getNearestPowerOfTwoWorkGroupSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 676 · function

```
EIGEN_STRONG_INLINE size_t Eigen::QueueInterface::getNearestPowerOfTwoWorkGroupSize() const
```

Возвращает результат getPowerOfTwo с аргументами m_device_info.max_work_group_size, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–678

```
677 Возвращает getPowerOfTwo(m_device_info.max_work_group_size, false)
```

<a id="sym-1803290"></a>

## Eigen::QueueInterface::getPlatformName

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 680 · function

```
EIGEN_STRONG_INLINE std::string Eigen::QueueInterface::getPlatformName() const
```

Границы Ctags · строки 680–682

```
681 Возвращает m_device_info.platform_name
```

<a id="sym-1803291"></a>

## Eigen::QueueInterface::getDeviceName

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 684 · function

```
EIGEN_STRONG_INLINE std::string Eigen::QueueInterface::getDeviceName() const
```

Границы Ctags · строки 684–686

```
685 Возвращает m_device_info.device_name
```

<a id="sym-1803292"></a>

## Eigen::QueueInterface::getDeviceVendor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 688 · function

```
EIGEN_STRONG_INLINE std::string Eigen::QueueInterface::getDeviceVendor() const
```

Границы Ctags · строки 688–690

```
689 Возвращает m_device_info.device_vendor
```

<a id="sym-1803293"></a>

## Eigen::QueueInterface::getPowerOfTwo

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 695 · function

```
EIGEN_STRONG_INLINE size_t Eigen::QueueInterface::getPowerOfTwo(size_t wGSize,bool roundUp) const
```

AST · строки 695–706

```
696 Если (roundUp)
696   Операция — --wGSize
697 Обновляет wGSize операцией |= с (wGSize >> 1)
698 Обновляет wGSize операцией |= с (wGSize >> 2)
699 Обновляет wGSize операцией |= с (wGSize >> 4)
700 Обновляет wGSize операцией |= с (wGSize >> 8)
701 Обновляет wGSize операцией |= с (wGSize >> 16)
702 Ветка препроцессора — #if EIGEN_ARCH_x86_64 || EIGEN_ARCH_ARM64 || EIGEN_OS_WIN64
703   Обновляет wGSize операцией |= с (wGSize >> 32)
705 Возвращает ((!roundUp) ? (wGSize - (wGSize >> 1)) : ++wGSize)
```

<a id="sym-1803294"></a>

## Eigen::QueueInterface::sycl_queue

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 708 · function

```
EIGEN_STRONG_INLINE cl::sycl::queue & Eigen::QueueInterface::sycl_queue() const
```

Границы Ctags · строки 708–708

```
708 Возвращает m_queue
```

<a id="sym-1803295"></a>

## Eigen::QueueInterface::ok

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 712 · function

```
EIGEN_STRONG_INLINE bool Eigen::QueueInterface::ok() const
```

AST · строки 712–717

```
713 Если (!exception_caught_)
714   Вызывает synchronize()
716 Возвращает !exception_caught_
```

<a id="sym-1803296"></a>

## Eigen::QueueInterface::get_latest_event

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 719 · function

```
EIGEN_STRONG_INLINE cl::sycl::event Eigen::QueueInterface::get_latest_event() const
```

Границы Ctags · строки 719–727

```
720 Ветка препроцессора — #ifdef EIGEN_SYCL_STORE_LATEST_EVENT
721   Объявляет — std::lock_guard<std::mutex> lock(event_mutex_);
722   Возвращает latest_events_[std::this_thread::get_id()]
723   Ветка препроцессора — #else
724     Вызывает eigen_assert(false)
725     Возвращает cl::sycl::event()
```

<a id="sym-1803297"></a>

## Eigen::QueueInterface::~QueueInterface

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 730 · function

```
Eigen::QueueInterface::~QueueInterface()
```

AST · строки 730–735

```
731 Вызывает pMapper.clear()
732 Ветка препроцессора — #ifndef EIGEN_SYCL_NO_REUSE_BUFFERS
733   Вызывает scratch_buffers.clear()
```

<a id="sym-1803298"></a>

## Eigen::QueueInterface::set_latest_event

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 738 · function

```
EIGEN_STRONG_INLINE void Eigen::QueueInterface::set_latest_event(cl::sycl::event e) const
```

AST · строки 738–745

```
739 Ветка препроцессора — #ifdef EIGEN_SYCL_STORE_LATEST_EVENT
740   Объявляет — std::lock_guard<std::mutex> lock(event_mutex_);
741   Записывает в latest_events_[std::this_thread::get_id()] значение e
742   Ветка препроцессора — #else
743     Вызывает EIGEN_UNUSED_VARIABLE(e)
```

<a id="sym-1803299"></a>

## Eigen::QueueInterface::synchronize_and_callback

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 747 · function

```
void Eigen::QueueInterface::synchronize_and_callback(cl::sycl::event e,const std::function<void ()> & callback) const
```

AST · строки 747–767

```
749 Вызывает set_latest_event(e)
750 Если (callback)
751   Объявляет — auto callback_ = [=]() { #ifdef EIGEN_EXCEPTIONS cl::sycl::event(e).wait_and_throw(); #else cl::sycl::event(e).wait(); #endif callback(); };
759   Вызывает m_thread_pool.Schedule(std::move(callback_))
760 Иначе
761   Ветка препроцессора — #ifdef EIGEN_EXCEPTIONS
762     Вызывает m_queue.wait_and_throw()
763     Ветка препроцессора — #else
764       Вызывает m_queue.wait()
```

<a id="sym-1803300"></a>

## Eigen::QueueInterface::synchronize_and_callback::__anon49600da60d02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 751 · function

```
Eigen::QueueInterface::synchronize_and_callback::__anon49600da60d02()
```

Лямбда AST · строки 751–758

```
751 Захват лямбды — [=]
752 Ветка препроцессора — #ifdef EIGEN_EXCEPTIONS
753   Вызывает cl::sycl::event(e).wait_and_throw()
754   Ветка препроцессора — #else
755     Вызывает cl::sycl::event(e).wait()
757 Вызывает callback()
```

<a id="sym-1803301"></a>

## Eigen::QueueInterface::sycl_async_handler

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 769 · function

```
bool Eigen::QueueInterface::sycl_async_handler(cl::sycl::exception_list exceptions) const
```

AST · строки 769–778

```
770 Объявляет — bool exception_caught = false;
771 Перебор — for (const auto &e : exceptions)
772   Если (e)
773     Записывает в exception_caught значение true
774     Вызывает EIGEN_THROW_X(e)
777 Возвращает exception_caught
```

<a id="sym-1803302"></a>

## Eigen::SyclDeviceBase::SyclDeviceBase

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 815 · function

```
Eigen::SyclDeviceBase::SyclDeviceBase(const QueueInterface * queue_stream)
```

AST · строки 815–816

```
816 Инициализирует — : m_queue_stream(queue_stream)
816 Пустое тело функции.
```

<a id="sym-1803303"></a>

## Eigen::SyclDeviceBase::queue_stream

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 817 · function

```
EIGEN_STRONG_INLINE const QueueInterface * Eigen::SyclDeviceBase::queue_stream() const
```

AST · строки 817–819

```
818 Возвращает m_queue_stream
```

<a id="sym-1803304"></a>

## Eigen::SyclDevice::SyclDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 825 · function

```
Eigen::SyclDevice::SyclDevice(const QueueInterface * queue_stream)
```

AST · строки 825–826

```
826 Инициализирует — : SyclDeviceBase(queue_stream)
826 Пустое тело функции.
```

<a id="sym-1803305"></a>

## Eigen::SyclDevice::get_range_accessor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 831 · function

```
EIGEN_STRONG_INLINE TensorSycl::internal::RangeAccess<AcMd,T> Eigen::SyclDevice::get_range_accessor(const void * ptr) const
```

AST · строки 831–833

```
832 Возвращает queue_stream()->template get_range_accessor<AcMd, T>(ptr)
```

<a id="sym-1803306"></a>

## Eigen::SyclDevice::get_sycl_accessor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 839 · function

```
EIGEN_STRONG_INLINE cl::sycl::accessor<buffer_scalar_t,1,AcMd,cl::sycl::access::target::global_buffer> Eigen::SyclDevice::get_sycl_accessor(cl::sycl::handler & cgh,const void * ptr) const
```

AST · строки 839–841

```
840 Возвращает queue_stream()->template get_sycl_accessor<AcMd>(cgh, ptr)
```

<a id="sym-1803307"></a>

## Eigen::SyclDevice::get_sycl_buffer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 844 · function

```
EIGEN_STRONG_INLINE cl::sycl::buffer<buffer_scalar_t,1> Eigen::SyclDevice::get_sycl_buffer(const void * ptr) const
```

Границы Ctags · строки 844–847

```
846 Возвращает queue_stream()->get_sycl_buffer(ptr)
```

<a id="sym-1803308"></a>

## Eigen::SyclDevice::parallel_for_setup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 852 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::parallel_for_setup(Index n,Index & tileSize,Index & rng,Index & GRange) const
```

AST · строки 852–855

```
854 Вызывает queue_stream()->parallel_for_setup(n, tileSize, rng, GRange)
```

<a id="sym-1803309"></a>

## Eigen::SyclDevice::parallel_for_setup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 860 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::parallel_for_setup(const std::array<Index,2> & input_dim,cl::sycl::range<2> & global_range,cl::sycl::range<2> & local_range) const
```

AST · строки 860–864

```
863 Вызывает queue_stream()->parallel_for_setup(input_dim, global_range, local_range)
```

<a id="sym-1803310"></a>

## Eigen::SyclDevice::parallel_for_setup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 869 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::parallel_for_setup(const std::array<Index,3> & input_dim,cl::sycl::range<3> & global_range,cl::sycl::range<3> & local_range) const
```

AST · строки 869–873

```
872 Вызывает queue_stream()->parallel_for_setup(input_dim, global_range, local_range)
```

<a id="sym-1803311"></a>

## Eigen::SyclDevice::allocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 876 · function

```
EIGEN_STRONG_INLINE void * Eigen::SyclDevice::allocate(size_t num_bytes) const
```

AST · строки 876–878

```
877 Возвращает queue_stream()->allocate(num_bytes)
```

<a id="sym-1803312"></a>

## Eigen::SyclDevice::allocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 880 · function

```
EIGEN_STRONG_INLINE void * Eigen::SyclDevice::allocate_temp(size_t num_bytes) const
```

AST · строки 880–882

```
881 Возвращает queue_stream()->allocate_temp(num_bytes)
```

<a id="sym-1803313"></a>

## Eigen::SyclDevice::deallocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 885 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::deallocate(void * p) const
```

AST · строки 885–887

```
886 Вызывает queue_stream()->deallocate(p)
```

<a id="sym-1803314"></a>

## Eigen::SyclDevice::deallocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 889 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::deallocate_temp(void * buffer) const
```

AST · строки 889–891

```
890 Вызывает queue_stream()->deallocate_temp(buffer)
```

<a id="sym-1803315"></a>

## Eigen::SyclDevice::deallocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 893 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::deallocate_temp(const TensorSycl::internal::RangeAccess<AcMd,T> & buffer) const
```

AST · строки 893–896

```
895 Вызывает queue_stream()->deallocate_temp(buffer)
```

<a id="sym-1803316"></a>

## Eigen::SyclDevice::deallocate_all

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 897 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::deallocate_all() const
```

AST · строки 897–899

```
898 Вызывает queue_stream()->deallocate_all()
```

<a id="sym-1803317"></a>

## Eigen::SyclDevice::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 904 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorSycl::internal::RangeAccess<cl::sycl::access::mode::read_write,data_t> Eigen::SyclDevice::get(data_t * data) const
```

AST · строки 904–906

```
905 Возвращает queue_stream()->get(data)
```

<a id="sym-1803318"></a>

## Eigen::SyclDevice::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 908 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE data_t * Eigen::SyclDevice::get(TensorSycl::internal::RangeAccess<cl::sycl::access::mode::read_write,data_t> data) const
```

AST · строки 908–913

```
912 Возвращает queue_stream()->get(data)
```

<a id="sym-1803319"></a>

## Eigen::SyclDevice::attach_buffer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 916 · function

```
EIGEN_STRONG_INLINE void * Eigen::SyclDevice::attach_buffer(cl::sycl::buffer<buffer_scalar_t,1> & buf) const
```

AST · строки 916–919

```
918 Возвращает queue_stream()->attach_buffer(buf)
```

<a id="sym-1803320"></a>

## Eigen::SyclDevice::detach_buffer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 921 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::detach_buffer(void * p) const
```

AST · строки 921–923

```
922 Вызывает queue_stream()->detach_buffer(p)
```

<a id="sym-1803321"></a>

## Eigen::SyclDevice::get_offset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 924 · function

```
EIGEN_STRONG_INLINE ptrdiff_t Eigen::SyclDevice::get_offset(const void * ptr) const
```

AST · строки 924–926

```
925 Возвращает queue_stream()->get_offset(ptr)
```

<a id="sym-1803322"></a>

## Eigen::SyclDevice::isDeviceSuitable

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 929 · function

```
EIGEN_STRONG_INLINE bool Eigen::SyclDevice::isDeviceSuitable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 929–929

```
929 Возвращает true
```

<a id="sym-1803323"></a>

## Eigen::SyclDevice::memcpyHostToDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 933 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::memcpyHostToDevice(Index * dst,const Index * src,size_t n,std::function<void ()> callback={}) const
```

AST · строки 933–937

```
936 Вызывает queue_stream()->memcpyHostToDevice(dst, src, n, callback)
```

<a id="sym-1803324"></a>

## Eigen::SyclDevice::memcpyDeviceToHost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 940 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::memcpyDeviceToHost(void * dst,const Index * src,size_t n,std::function<void ()> callback={}) const
```

AST · строки 940–944

```
943 Вызывает queue_stream()->memcpyDeviceToHost(dst, src, n, callback)
```

<a id="sym-1803325"></a>

## Eigen::SyclDevice::memcpy

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 947 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::memcpy(void * dst,const Index * src,size_t n) const
```

AST · строки 947–949

```
948 Вызывает queue_stream()->memcpy(dst, src, n)
```

<a id="sym-1803326"></a>

## Eigen::SyclDevice::memset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 951 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::memset(void * data,int c,size_t n) const
```

AST · строки 951–953

```
952 Вызывает queue_stream()->memset(data, c, n)
```

<a id="sym-1803327"></a>

## Eigen::SyclDevice::sycl_queue

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 955 · function

```
EIGEN_STRONG_INLINE cl::sycl::queue & Eigen::SyclDevice::sycl_queue() const
```

Границы Ctags · строки 955–957

```
956 Возвращает queue_stream()->sycl_queue()
```

<a id="sym-1803328"></a>

## Eigen::SyclDevice::program

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 959 · function

```
EIGEN_STRONG_INLINE cl::sycl::program & Eigen::SyclDevice::program() const
```

Границы Ctags · строки 959–961

```
960 Возвращает queue_stream()->program()
```

<a id="sym-1803329"></a>

## Eigen::SyclDevice::firstLevelCacheSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 964 · function

```
EIGEN_STRONG_INLINE size_t Eigen::SyclDevice::firstLevelCacheSize() const
```

AST · строки 964–964

```
964 Возвращает 48 * 1024
```

<a id="sym-1803330"></a>

## Eigen::SyclDevice::lastLevelCacheSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 966 · function

```
EIGEN_STRONG_INLINE size_t Eigen::SyclDevice::lastLevelCacheSize() const
```

Возвращает результат firstLevelCacheSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–970

```
969 Возвращает firstLevelCacheSize()
```

<a id="sym-1803331"></a>

## Eigen::SyclDevice::getNumSyclMultiProcessors

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 971 · function

```
EIGEN_STRONG_INLINE unsigned long Eigen::SyclDevice::getNumSyclMultiProcessors() const
```

AST · строки 971–973

```
972 Возвращает queue_stream()->getNumSyclMultiProcessors()
```

<a id="sym-1803332"></a>

## Eigen::SyclDevice::maxSyclThreadsPerBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 974 · function

```
EIGEN_STRONG_INLINE unsigned long Eigen::SyclDevice::maxSyclThreadsPerBlock() const
```

AST · строки 974–976

```
975 Возвращает queue_stream()->maxSyclThreadsPerBlock()
```

<a id="sym-1803333"></a>

## Eigen::SyclDevice::maxWorkItemSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 977 · function

```
EIGEN_STRONG_INLINE cl::sycl::id<3> Eigen::SyclDevice::maxWorkItemSizes() const
```

Границы Ctags · строки 977–979

```
978 Возвращает queue_stream()->maxWorkItemSizes()
```

<a id="sym-1803334"></a>

## Eigen::SyclDevice::maxSyclThreadsPerMultiProcessor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 980 · function

```
EIGEN_STRONG_INLINE unsigned long Eigen::SyclDevice::maxSyclThreadsPerMultiProcessor() const
```

AST · строки 980–983

```
982 Возвращает queue_stream()->maxSyclThreadsPerMultiProcessor()
```

<a id="sym-1803335"></a>

## Eigen::SyclDevice::sharedMemPerBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 984 · function

```
EIGEN_STRONG_INLINE size_t Eigen::SyclDevice::sharedMemPerBlock() const
```

AST · строки 984–986

```
985 Возвращает queue_stream()->sharedMemPerBlock()
```

<a id="sym-1803336"></a>

## Eigen::SyclDevice::getNearestPowerOfTwoWorkGroupSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 987 · function

```
EIGEN_STRONG_INLINE size_t Eigen::SyclDevice::getNearestPowerOfTwoWorkGroupSize() const
```

AST · строки 987–989

```
988 Возвращает queue_stream()->getNearestPowerOfTwoWorkGroupSize()
```

<a id="sym-1803337"></a>

## Eigen::SyclDevice::getPowerOfTwo

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 991 · function

```
EIGEN_STRONG_INLINE size_t Eigen::SyclDevice::getPowerOfTwo(size_t val,bool roundUp) const
```

AST · строки 991–993

```
992 Возвращает queue_stream()->getPowerOfTwo(val, roundUp)
```

<a id="sym-1803338"></a>

## Eigen::SyclDevice::majorDeviceVersion

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 995 · function

```
EIGEN_STRONG_INLINE int Eigen::SyclDevice::majorDeviceVersion() const
```

AST · строки 995–997

```
996 Возвращает queue_stream()->majorDeviceVersion()
```

<a id="sym-1803339"></a>

## Eigen::SyclDevice::synchronize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 999 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::synchronize() const
```

AST · строки 999–1001

```
1000 Вызывает queue_stream()->synchronize()
```

<a id="sym-1803340"></a>

## Eigen::SyclDevice::async_synchronize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1002 · function

```
EIGEN_STRONG_INLINE void Eigen::SyclDevice::async_synchronize(cl::sycl::event e=cl::sycl::event ()) const
```

AST · строки 1002–1005

```
1004 Вызывает queue_stream()->async_synchronize(e)
```

<a id="sym-1803341"></a>

## Eigen::SyclDevice::get_latest_event

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1006 · function

```
EIGEN_STRONG_INLINE cl::sycl::event Eigen::SyclDevice::get_latest_event() const
```

Границы Ctags · строки 1006–1008

```
1007 Возвращает queue_stream()->get_latest_event()
```

<a id="sym-1803342"></a>

## Eigen::SyclDevice::ok

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1012 · function

```
EIGEN_STRONG_INLINE bool Eigen::SyclDevice::ok() const
```

AST · строки 1012–1012

```
1012 Возвращает queue_stream()->ok()
```

<a id="sym-1803343"></a>

## Eigen::SyclDevice::has_local_memory

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1014 · function

```
EIGEN_STRONG_INLINE bool Eigen::SyclDevice::has_local_memory() const
```

AST · строки 1014–1016

```
1015 Возвращает queue_stream()->has_local_memory()
```

<a id="sym-1803344"></a>

## Eigen::SyclDevice::max_buffer_size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1017 · function

```
EIGEN_STRONG_INLINE long Eigen::SyclDevice::max_buffer_size() const
```

AST · строки 1017–1019

```
1018 Возвращает queue_stream()->max_buffer_size()
```

<a id="sym-1803345"></a>

## Eigen::SyclDevice::getPlatformName

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1020 · function

```
EIGEN_STRONG_INLINE std::string Eigen::SyclDevice::getPlatformName() const
```

Границы Ctags · строки 1020–1022

```
1021 Возвращает queue_stream()->getPlatformName()
```

<a id="sym-1803346"></a>

## Eigen::SyclDevice::getDeviceName

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1023 · function

```
EIGEN_STRONG_INLINE std::string Eigen::SyclDevice::getDeviceName() const
```

Границы Ctags · строки 1023–1025

```
1024 Возвращает queue_stream()->getDeviceName()
```

<a id="sym-1803347"></a>

## Eigen::SyclDevice::getDeviceVendor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1026 · function

```
EIGEN_STRONG_INLINE std::string Eigen::SyclDevice::getDeviceVendor() const
```

Границы Ctags · строки 1026–1028

```
1027 Возвращает queue_stream()->getDeviceVendor()
```

<a id="sym-1803348"></a>

## Eigen::SyclDevice::binary_kernel_launcher

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1030 · function

```
EIGEN_ALWAYS_INLINE void Eigen::SyclDevice::binary_kernel_launcher(T...var) const
```

AST · строки 1030–1033

```
1031 Вызывает queue_stream()->template binary_kernel_launcher<OutScalar, KernelType>( var...)
```

<a id="sym-1803349"></a>

## Eigen::SyclDevice::unary_kernel_launcher

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1035 · function

```
EIGEN_ALWAYS_INLINE void Eigen::SyclDevice::unary_kernel_launcher(T...var) const
```

AST · строки 1035–1038

```
1036 Вызывает queue_stream()->template unary_kernel_launcher<OutScalar, KernelType>( var...)
```

<a id="sym-1803350"></a>

## Eigen::SyclDevice::nullary_kernel_launcher

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceSycl.h, строка 1041 · function

```
EIGEN_ALWAYS_INLINE void Eigen::SyclDevice::nullary_kernel_launcher(T...var) const
```

AST · строки 1041–1044

```
1042 Вызывает queue_stream()->template nullary_kernel_launcher<OutScalar, KernelType>( var...)
```

<a id="sym-1803351"></a>

## Eigen::FunctionWrapperWithNotification::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 19 · function

```
void Eigen::FunctionWrapperWithNotification::run(Notification * n,Function f,Args...args)
```

AST · строки 19–24

```
20 Вызывает f(args...)
21 Если (n)
22   Вызывает n->Notify()
```

<a id="sym-1803352"></a>

## Eigen::FunctionWrapperWithBarrier::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 29 · function

```
void Eigen::FunctionWrapperWithBarrier::run(Barrier * b,Function f,Args...args)
```

AST · строки 29–34

```
30 Вызывает f(args...)
31 Если (b)
32   Вызывает b->Notify()
```

<a id="sym-1803353"></a>

## Eigen::wait_until_ready

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 38 · function

```
EIGEN_STRONG_INLINE void Eigen::wait_until_ready(SyncType * n)
```

AST · строки 38–42

```
39 Если (n)
40   Вызывает n->Wait()
```

<a id="sym-1803354"></a>

## Eigen::Allocator::~Allocator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 47 · function

```
Eigen::Allocator::~Allocator()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1803355"></a>

## Eigen::Allocator::allocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 48 · prototype

```
void * Eigen::Allocator::allocate(size_t num_bytes) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1803356"></a>

## Eigen::Allocator::deallocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 49 · prototype

```
void Eigen::Allocator::deallocate(void * buffer) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1803357"></a>

## Eigen::ThreadPoolDevice::ThreadPoolDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 55 · function

```
Eigen::ThreadPoolDevice::ThreadPoolDevice(ThreadPoolInterface * pool,int num_cores,Allocator * allocator=nullptr)
```

AST · строки 55–56

```
56 Инициализирует — : pool_(pool), num_threads_(num_cores), allocator_(allocator)
56 Пустое тело функции.
```

<a id="sym-1803358"></a>

## Eigen::ThreadPoolDevice::allocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 58 · function

```
EIGEN_STRONG_INLINE void * Eigen::ThreadPoolDevice::allocate(size_t num_bytes) const
```

AST · строки 58–61

```
59 Возвращает allocator_ ? allocator_->allocate(num_bytes) : internal::aligned_malloc(num_bytes)
```

<a id="sym-1803359"></a>

## Eigen::ThreadPoolDevice::deallocate

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 63 · function

```
EIGEN_STRONG_INLINE void Eigen::ThreadPoolDevice::deallocate(void * buffer) const
```

AST · строки 63–69

```
64 Если (allocator_)
65   Вызывает allocator_->deallocate(buffer)
66 Иначе
67   Вызывает internal::aligned_free(buffer)
```

<a id="sym-1803360"></a>

## Eigen::ThreadPoolDevice::allocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 71 · function

```
EIGEN_STRONG_INLINE void * Eigen::ThreadPoolDevice::allocate_temp(size_t num_bytes) const
```

Возвращает результат allocate с аргументами num_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает allocate(num_bytes)
```

<a id="sym-1803361"></a>

## Eigen::ThreadPoolDevice::deallocate_temp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 75 · function

```
EIGEN_STRONG_INLINE void Eigen::ThreadPoolDevice::deallocate_temp(void * buffer) const
```

Передаёт управление deallocate с аргументами buffer. Сам вызов записан как отдельная инструкция.

AST · строки 75–77

```
76 Вызывает deallocate(buffer)
```

<a id="sym-1803362"></a>

## Eigen::ThreadPoolDevice::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Type Eigen::ThreadPoolDevice::get(Type data) const
```

AST · строки 80–82

```
81 Возвращает data
```

<a id="sym-1803363"></a>

## Eigen::ThreadPoolDevice::memcpy

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 84 · function

```
EIGEN_STRONG_INLINE void Eigen::ThreadPoolDevice::memcpy(void * dst,const void * src,size_t n) const
```

AST · строки 84–113

```
85 Ветка препроцессора — #ifdef __ANDROID__
86   Вызывает ::memcpy(dst, src, n)
87   Ветка препроцессора — #else
92     Объявляет — const size_t kMinBlockSize = 32768;
93     Объявляет — const size_t num_threads = CostModel::numThreads(n, TensorOpCost(1.0, 1.0, 0), 4);
94     Если (n <= kMinBlockSize || num_threads < 2)
95       Вызывает ::memcpy(dst, src, n)
96     Иначе
97       Объявляет — const char* src_ptr = static_cast<const char*>(src);
98       Объявляет — char* dst_ptr = static_cast<char*>(dst);
99       Объявляет — const size_t blocksize = (n + (num_threads - 1)) / num_threads;
100       Объявляет — Barrier barrier(static_cast<int>(num_threads - 1));
102       Цикл — for (size_t i = 1; i < num_threads; ++i)
103         Вызывает enqueue_with_barrier(&barrier, [n, i, src_ptr, dst_ptr, blocksize] { ::memcpy(dst_ptr + i * blocksize, src_ptr + i * blocksize, numext::mini(blocksize, n - (i * blocksize))); })
109       Вызывает ::memcpy(dst_ptr, src_ptr, blocksize)
110       Вызывает barrier.Wait()
```

<a id="sym-1803364"></a>

## Eigen::ThreadPoolDevice::memcpyHostToDevice

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 114 · function

```
EIGEN_STRONG_INLINE void Eigen::ThreadPoolDevice::memcpyHostToDevice(void * dst,const void * src,size_t n) const
```

Передаёт управление memcpy с аргументами dst, src, n. Сам вызов записан как отдельная инструкция.

AST · строки 114–116

```
115 Вызывает memcpy(dst, src, n)
```

<a id="sym-1803365"></a>

## Eigen::ThreadPoolDevice::memcpyDeviceToHost

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 117 · function

```
EIGEN_STRONG_INLINE void Eigen::ThreadPoolDevice::memcpyDeviceToHost(void * dst,const void * src,size_t n) const
```

Передаёт управление memcpy с аргументами dst, src, n. Сам вызов записан как отдельная инструкция.

AST · строки 117–119

```
118 Вызывает memcpy(dst, src, n)
```

<a id="sym-1803366"></a>

## Eigen::ThreadPoolDevice::memset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 121 · function

```
EIGEN_STRONG_INLINE void Eigen::ThreadPoolDevice::memset(void * buffer,int c,size_t n) const
```

AST · строки 121–123

```
122 Вызывает ::memset(buffer, c, n)
```

<a id="sym-1803367"></a>

## Eigen::ThreadPoolDevice::numThreads

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 125 · function

```
EIGEN_STRONG_INLINE int Eigen::ThreadPoolDevice::numThreads() const
```

AST · строки 125–127

```
126 Возвращает num_threads_
```

<a id="sym-1803368"></a>

## Eigen::ThreadPoolDevice::numThreadsInPool

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 131 · function

```
EIGEN_STRONG_INLINE int Eigen::ThreadPoolDevice::numThreadsInPool() const
```

Возвращает результат pool_->NumThreads без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–133

```
132 Возвращает pool_->NumThreads()
```

<a id="sym-1803369"></a>

## Eigen::ThreadPoolDevice::firstLevelCacheSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 135 · function

```
EIGEN_STRONG_INLINE size_t Eigen::ThreadPoolDevice::firstLevelCacheSize() const
```

Возвращает результат l1CacheSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает l1CacheSize()
```

<a id="sym-1803370"></a>

## Eigen::ThreadPoolDevice::lastLevelCacheSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 139 · function

```
EIGEN_STRONG_INLINE size_t Eigen::ThreadPoolDevice::lastLevelCacheSize() const
```

AST · строки 139–142

```
141 Возвращает l3CacheSize() / num_threads_
```

<a id="sym-1803371"></a>

## Eigen::ThreadPoolDevice::majorDeviceVersion

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 144 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE int Eigen::ThreadPoolDevice::majorDeviceVersion() const
```

AST · строки 144–147

```
146 Возвращает 1
```

<a id="sym-1803372"></a>

## Eigen::ThreadPoolDevice::enqueue

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 150 · function

```
EIGEN_STRONG_INLINE Notification * Eigen::ThreadPoolDevice::enqueue(Function && f,Args &&...args) const
```

AST · строки 150–157

```
152 Объявляет — Notification* n = new Notification();
153 Вызывает pool_->Schedule( std::bind(&FunctionWrapperWithNotification<Function, Args...>::run, n, std::move(f), args...))
156 Возвращает n
```

<a id="sym-1803373"></a>

## Eigen::ThreadPoolDevice::enqueue_with_barrier

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 160 · function

```
EIGEN_STRONG_INLINE void Eigen::ThreadPoolDevice::enqueue_with_barrier(Barrier * b,Function && f,Args &&...args) const
```

AST · строки 160–165

```
162 Вызывает pool_->Schedule( std::bind(&FunctionWrapperWithBarrier<Function, Args...>::run, b, std::move(f), args...))
```

<a id="sym-1803374"></a>

## Eigen::ThreadPoolDevice::enqueueNoNotification

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 168 · function

```
EIGEN_STRONG_INLINE void Eigen::ThreadPoolDevice::enqueueNoNotification(Function && f,Args &&...args) const
```

AST · строки 168–175

```
170 Если (sizeof...(args) > 0)
171   Вызывает pool_->Schedule(std::bind(std::move(f), args...))
172 Иначе
173   Вызывает pool_->Schedule(std::move(f))
```

<a id="sym-1803375"></a>

## Eigen::ThreadPoolDevice::currentThreadId

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 179 · function

```
EIGEN_STRONG_INLINE int Eigen::ThreadPoolDevice::currentThreadId() const
```

Возвращает результат pool_->CurrentThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–181

```
180 Возвращает pool_->CurrentThreadId()
```

<a id="sym-1803376"></a>

## Eigen::ThreadPoolDevice::parallelFor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 190 · function

```
void Eigen::ThreadPoolDevice::parallelFor(Index n,const TensorOpCost & cost,std::function<Index (Index)> block_align,std::function<void (Index,Index)> f) const
```

AST · строки 190–234

```
193 Если (EIGEN_PREDICT_FALSE(n <= 0))
194   Завершает вызов без значения
196 Иначе
196   Если (n == 1 || numThreads() == 1 || CostModel::numThreads(n, cost, static_cast<int>(numThreads())) == 1)
198     Вызывает f(0, n)
199     Завершает вызов без значения
203 Объявляет — ParallelForBlock block = CalculateParallelForBlock(n, cost, block_align);
208 Объявляет — Barrier barrier(static_cast<unsigned int>(block.count));
209 Объявляет — std::function<void(Index, Index)> handleRange;
210 Записывает в handleRange значение [=, &handleRange, &barrier, &f](Index firstIdx, Index lastIdx) { while (lastIdx - firstIdx > block.size) { // Split into halves and schedule the second half on a different thread. const Index midIdx = firstIdx + divup((lastIdx - firstIdx) / 2, block.size) * block.size; pool_->Schedule([=, &handleRange]() { handleRange(midIdx, lastIdx); }); lastIdx = midIdx; } // Single block or less, execute directly. f(firstIdx, lastIdx); barrier.Notify(); }
223 Если (block.count <= numThreads())
226   Вызывает handleRange(0, n)
227 Иначе
230   Вызывает pool_->Schedule([=, &handleRange]() { handleRange(0, n); })
233 Вызывает barrier.Wait()
```

<a id="sym-1803377"></a>

## Eigen::ThreadPoolDevice::parallelFor::__anon73a467fd0102

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 211 · function

```
Eigen::ThreadPoolDevice::parallelFor::__anon73a467fd0102(Index firstIdx, Index lastIdx)
```

Лямбда AST · строки 211–221

```
210 Захват лямбды — [=, &handleRange, &barrier, &f]
212 Цикл с условием — while (lastIdx - firstIdx > block.size)
214   Объявляет — const Index midIdx = firstIdx + divup((lastIdx - firstIdx) / 2, block.size) * block.size;
215   Вызывает pool_->Schedule([=, &handleRange]() { handleRange(midIdx, lastIdx); })
216   Записывает в lastIdx значение midIdx
219 Вызывает f(firstIdx, lastIdx)
220 Вызывает barrier.Notify()
```

<a id="sym-1803378"></a>

## Eigen::ThreadPoolDevice::parallelFor::__anon73a467fd0102::__anon73a467fd0202

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 215 · function

```
Eigen::ThreadPoolDevice::parallelFor::__anon73a467fd0102::__anon73a467fd0202()
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [=, &handleRange]
215 Вызывает handleRange(midIdx, lastIdx)
```

<a id="sym-1803379"></a>

## Eigen::ThreadPoolDevice::parallelFor::__anon73a467fd0302

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 230 · function

```
Eigen::ThreadPoolDevice::parallelFor::__anon73a467fd0302()
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — [=, &handleRange]
230 Вызывает handleRange(0, n)
```

<a id="sym-1803380"></a>

## Eigen::ThreadPoolDevice::parallelFor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 237 · function

```
void Eigen::ThreadPoolDevice::parallelFor(Index n,const TensorOpCost & cost,std::function<void (Index,Index)> f) const
```

AST · строки 237–240

```
239 Вызывает parallelFor(n, cost, nullptr, std::move(f))
```

<a id="sym-1803381"></a>

## Eigen::ThreadPoolDevice::parallelForAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 249 · function

```
void Eigen::ThreadPoolDevice::parallelForAsync(Index n,const TensorOpCost & cost,std::function<Index (Index)> block_align,std::function<void (Index,Index)> f,std::function<void ()> done) const
```

AST · строки 249–295

```
254 Если (n <= 1 || numThreads() == 1 || CostModel::numThreads(n, cost, static_cast<int>(numThreads())) == 1)
256   Вызывает f(0, n)
257   Вызывает done()
258   Завершает вызов без значения
262 Объявляет — ParallelForBlock block = CalculateParallelForBlock(n, cost, block_align);
264 Объявляет — ParallelForAsyncContext* const ctx = new ParallelForAsyncContext(block.count, std::move(f), std::move(done));
270 Записывает в ctx->handle_range значение [this, ctx, block](Index firstIdx, Index lastIdx) { while (lastIdx - firstIdx > block.size) { // Split into halves and schedule the second half on a different thread. const Index midIdx = firstIdx + divup((lastIdx - firstIdx) / 2, block.size) * block.size; pool_->Schedule( [ctx, midIdx, lastIdx]() { ctx->handle_range(midIdx, lastIdx); }); lastIdx = midIdx; } // Single block or less, execute directly. ctx->f(firstIdx, lastIdx); // Delete async context if it was the last block. if (ctx->count.fetch_sub(1) == 1) delete ctx; }
286 Если (block.count <= numThreads())
289   Вызывает ctx->handle_range(0, n)
290 Иначе
293   Вызывает pool_->Schedule([ctx, n]() { ctx->handle_range(0, n); })
```

<a id="sym-1803382"></a>

## Eigen::ThreadPoolDevice::parallelForAsync::__anon73a467fd0402

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 270 · function

```
Eigen::ThreadPoolDevice::parallelForAsync::__anon73a467fd0402(Index firstIdx, Index lastIdx)
```

Лямбда AST · строки 270–284

```
270 Захват лямбды — [this, ctx, block]
271 Цикл с условием — while (lastIdx - firstIdx > block.size)
273   Объявляет — const Index midIdx = firstIdx + divup((lastIdx - firstIdx) / 2, block.size) * block.size;
274   Вызывает pool_->Schedule( [ctx, midIdx, lastIdx]() { ctx->handle_range(midIdx, lastIdx); })
276   Записывает в lastIdx значение midIdx
280 Вызывает ctx->f(firstIdx, lastIdx)
283 Если (ctx->count.fetch_sub(1) == 1)
283   Операция — delete ctx
```

<a id="sym-1803383"></a>

## Eigen::ThreadPoolDevice::parallelForAsync::__anon73a467fd0402::__anon73a467fd0502

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 275 · function

```
Eigen::ThreadPoolDevice::parallelForAsync::__anon73a467fd0402::__anon73a467fd0502()
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [ctx, midIdx, lastIdx]
275 Вызывает ctx->handle_range(midIdx, lastIdx)
```

<a id="sym-1803384"></a>

## Eigen::ThreadPoolDevice::parallelForAsync::__anon73a467fd0602

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 293 · function

```
Eigen::ThreadPoolDevice::parallelForAsync::__anon73a467fd0602()
```

Лямбда AST · строки 293–293

```
293 Захват лямбды — [ctx, n]
293 Вызывает ctx->handle_range(0, n)
```

<a id="sym-1803385"></a>

## Eigen::ThreadPoolDevice::parallelForAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 298 · function

```
void Eigen::ThreadPoolDevice::parallelForAsync(Index n,const TensorOpCost & cost,std::function<void (Index,Index)> f,std::function<void ()> done) const
```

AST · строки 298–302

```
301 Вызывает parallelForAsync(n, cost, nullptr, std::move(f), std::move(done))
```

<a id="sym-1803386"></a>

## Eigen::ThreadPoolDevice::getPool

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 305 · function

```
ThreadPoolInterface * Eigen::ThreadPoolDevice::getPool() const
```

AST · строки 305–305

```
305 Возвращает pool_
```

<a id="sym-1803387"></a>

## Eigen::ThreadPoolDevice::allocator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 308 · function

```
Allocator * Eigen::ThreadPoolDevice::allocator() const
```

AST · строки 308–308

```
308 Возвращает allocator_
```

<a id="sym-1803388"></a>

## Eigen::ThreadPoolDevice::ParallelForAsyncContext::ParallelForAsyncContext

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 316 · function

```
Eigen::ThreadPoolDevice::ParallelForAsyncContext::ParallelForAsyncContext(Index block_count,std::function<void (Index,Index)> block_f,std::function<void ()> done_callback)
```

AST · строки 316–321

```
319 Инициализирует — : count(block_count), f(std::move(block_f)), done(std::move(done_callback))
321 Пустое тело функции.
```

<a id="sym-1803389"></a>

## Eigen::ThreadPoolDevice::ParallelForAsyncContext::~ParallelForAsyncContext

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 322 · function

```
Eigen::ThreadPoolDevice::ParallelForAsyncContext::~ParallelForAsyncContext()
```

Передаёт управление done без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 322–322

```
322 Вызывает done()
```

<a id="sym-1803390"></a>

## Eigen::ThreadPoolDevice::CalculateParallelForBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDeviceThreadPool.h, строка 341 · function

```
ParallelForBlock Eigen::ThreadPoolDevice::CalculateParallelForBlock(const Index n,const TensorOpCost & cost,std::function<Index (Index)> block_align) const
```

AST · строки 341–399

```
344 Объявляет — const double block_size_f = 1.0 / CostModel::taskSize(1, cost);
345 Объявляет — const Index max_oversharding_factor = 4;
346 Объявляет — Index block_size = numext::mini( n, numext::maxi<Index>( divup<Index>(n, max_oversharding_factor * numThreads()), block_size_f));
350 Объявляет — const Index max_block_size = numext::mini(n, 2 * block_size);
352 Если (block_align)
353   Объявляет — Index new_block_size = block_align(block_size);
354   Вызывает eigen_assert(new_block_size >= block_size)
355   Записывает в block_size значение numext::mini(n, new_block_size)
358 Объявляет — Index block_count = divup(n, block_size);
362 Объявляет — double max_efficiency = static_cast<double>(block_count) / (divup<int>(block_count, numThreads()) * numThreads());
368 Цикл — for (Index prev_block_count = block_count; max_efficiency < 1.0 && prev_block_count > 1;)
372   Объявляет — Index coarser_block_size = divup(n, prev_block_count - 1);
373   Если (block_align)
374     Объявляет — Index new_block_size = block_align(coarser_block_size);
375     Вызывает eigen_assert(new_block_size >= coarser_block_size)
376     Записывает в coarser_block_size значение numext::mini(n, new_block_size)
378   Если (coarser_block_size > max_block_size)
379     Выходит из ближайшего цикла или switch — break;
382   Объявляет — const Index coarser_block_count = divup(n, coarser_block_size);
383   Вызывает eigen_assert(coarser_block_count < prev_block_count)
384   Записывает в prev_block_count значение coarser_block_count
385   Объявляет — const double coarser_efficiency = static_cast<double>(coarser_block_count) / (divup<int>(coarser_block_count, numThreads()) * numThreads());
388   Если (coarser_efficiency + 0.01 >= max_efficiency)
390     Записывает в block_size значение coarser_block_size
391     Записывает в block_count значение coarser_block_count
392     Если (max_efficiency < coarser_efficiency)
393       Записывает в max_efficiency значение coarser_efficiency
398 Возвращает {block_size, block_count}
```

<a id="sym-1803391"></a>

## Eigen::DimensionList::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 27 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE const Index Eigen::DimensionList::operator [] (const Index i) const
```

AST · строки 27–27

```
27 Возвращает i
```

<a id="sym-1803392"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 39 · function

```
const Index Eigen::internal::array_get(DimensionList<Index,Rank> &)
```

AST · строки 39–41

```
40 Возвращает n
```

<a id="sym-1803393"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 42 · function

```
const Index Eigen::internal::array_get(const DimensionList<Index,Rank> &)
```

AST · строки 42–44

```
43 Возвращает n
```

<a id="sym-1803394"></a>

## Eigen::internal::index_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 50 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_known_statically_impl::run(const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–52

```
51 Возвращает true
```

<a id="sym-1803395"></a>

## Eigen::internal::index_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 56 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_known_statically_impl::run(const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–58

```
57 Возвращает true
```

<a id="sym-1803396"></a>

## Eigen::internal::all_indices_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 63 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::all_indices_known_statically_impl::run()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–65

```
64 Возвращает true
```

<a id="sym-1803397"></a>

## Eigen::internal::all_indices_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 69 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::all_indices_known_statically_impl::run()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–71

```
70 Возвращает true
```

<a id="sym-1803398"></a>

## Eigen::internal::indices_statically_known_to_increase_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 76 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::indices_statically_known_to_increase_impl::run()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–78

```
77 Возвращает true
```

<a id="sym-1803399"></a>

## Eigen::internal::indices_statically_known_to_increase_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 82 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::indices_statically_known_to_increase_impl::run()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–84

```
83 Возвращает true
```

<a id="sym-1803400"></a>

## Eigen::internal::index_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 89 · function

```
bool Eigen::internal::index_statically_eq_impl::run(const DenseIndex i,const DenseIndex value)
```

Результат определяет оператор == для левого операнда i и правого операнда value.

AST · строки 89–91

```
90 Возвращает i == value
```

<a id="sym-1803401"></a>

## Eigen::internal::index_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 95 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_eq_impl::run(const DenseIndex i,const DenseIndex value)
```

Результат определяет оператор == для левого операнда i и правого операнда value.

AST · строки 95–97

```
96 Возвращает i == value
```

<a id="sym-1803402"></a>

## Eigen::internal::index_statically_ne_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 102 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_ne_impl::run(const DenseIndex i,const DenseIndex value)
```

Результат определяет оператор != для левого операнда i и правого операнда value.

AST · строки 102–104

```
103 Возвращает i != value
```

<a id="sym-1803403"></a>

## Eigen::internal::index_statically_ne_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 108 · function

```
bool Eigen::internal::index_statically_ne_impl::run(const DenseIndex i,const DenseIndex value)
```

Результат определяет оператор != для левого операнда i и правого операнда value.

AST · строки 108–110

```
109 Возвращает i != value
```

<a id="sym-1803404"></a>

## Eigen::internal::index_statically_gt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 115 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_gt_impl::run(const DenseIndex i,const DenseIndex value)
```

Результат определяет оператор > для левого операнда i и правого операнда value.

AST · строки 115–117

```
116 Возвращает i > value
```

<a id="sym-1803405"></a>

## Eigen::internal::index_statically_gt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 121 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_gt_impl::run(const DenseIndex i,const DenseIndex value)
```

Результат определяет оператор > для левого операнда i и правого операнда value.

AST · строки 121–123

```
122 Возвращает i > value
```

<a id="sym-1803406"></a>

## Eigen::internal::index_statically_lt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 128 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_lt_impl::run(const DenseIndex i,const DenseIndex value)
```

Результат определяет оператор < для левого операнда i и правого операнда value.

AST · строки 128–130

```
129 Возвращает i < value
```

<a id="sym-1803407"></a>

## Eigen::internal::index_statically_lt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 134 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_lt_impl::run(const DenseIndex i,const DenseIndex value)
```

Результат определяет оператор < для левого операнда i и правого операнда value.

AST · строки 134–136

```
135 Возвращает i < value
```

<a id="sym-1803408"></a>

## Eigen::internal::index_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 142 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_known_statically_impl::run(const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–144

```
143 Возвращает true
```

<a id="sym-1803409"></a>

## Eigen::internal::index_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 148 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_known_statically_impl::run(const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–150

```
149 Возвращает true
```

<a id="sym-1803410"></a>

## Eigen::internal::all_indices_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 155 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::all_indices_known_statically_impl::run()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 155–157

```
156 Возвращает true
```

<a id="sym-1803411"></a>

## Eigen::internal::all_indices_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 161 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::all_indices_known_statically_impl::run()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–163

```
162 Возвращает true
```

<a id="sym-1803412"></a>

## Eigen::internal::indices_statically_known_to_increase_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 168 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::indices_statically_known_to_increase_impl::run()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–170

```
169 Возвращает true
```

<a id="sym-1803413"></a>

## Eigen::internal::indices_statically_known_to_increase_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 174 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::indices_statically_known_to_increase_impl::run()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–176

```
175 Возвращает true
```

<a id="sym-1803414"></a>

## Eigen::internal::index_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 181 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_eq_impl::run(const DenseIndex,const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–183

```
182 Возвращает false
```

<a id="sym-1803415"></a>

## Eigen::internal::index_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 187 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_eq_impl::run(const DenseIndex,const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 187–189

```
188 Возвращает false
```

<a id="sym-1803416"></a>

## Eigen::internal::index_statically_ne_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 194 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_ne_impl::run(const DenseIndex,const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–196

```
195 Возвращает false
```

<a id="sym-1803417"></a>

## Eigen::internal::index_statically_ne_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 200 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_ne_impl::run(const DenseIndex,const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–202

```
201 Возвращает false
```

<a id="sym-1803418"></a>

## Eigen::internal::index_statically_gt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 207 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_gt_impl::run(const DenseIndex,const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–209

```
208 Возвращает false
```

<a id="sym-1803419"></a>

## Eigen::internal::index_statically_gt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 213 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_gt_impl::run(const DenseIndex,const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 213–215

```
214 Возвращает false
```

<a id="sym-1803420"></a>

## Eigen::internal::index_statically_lt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 220 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_lt_impl::run(const DenseIndex,const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 220–222

```
221 Возвращает false
```

<a id="sym-1803421"></a>

## Eigen::internal::index_statically_lt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensionList.h, строка 226 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_lt_impl::run(const DenseIndex,const DenseIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 226–228

```
227 Возвращает false
```

<a id="sym-1803422"></a>

## Eigen::internal::fixed_size_tensor_index_linearization_helper::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 44 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::fixed_size_tensor_index_linearization_helper::run(array<Index,NumIndices> const & indices,const Dimensions & dimensions)
```

AST · строки 44–50

```
47 Возвращает array_get<RowMajor ? n - 1 : (NumIndices - n)>(indices) + dget<RowMajor ? n - 1 : (NumIndices - n), Dimensions>::value * fixed_size_tensor_index_linearization_helper<Index, NumIndices, n - 1, RowMajor>::run(indices, dimensions)
```

<a id="sym-1803423"></a>

## Eigen::internal::fixed_size_tensor_index_linearization_helper::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 57 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::fixed_size_tensor_index_linearization_helper::run(array<Index,NumIndices> const &,const Dimensions &)
```

AST · строки 57–60

```
59 Возвращает 0
```

<a id="sym-1803424"></a>

## Eigen::internal::fixed_size_tensor_index_extraction_helper::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 67 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::fixed_size_tensor_index_extraction_helper::run(const Index index,const Dimensions & dimensions)
```

AST · строки 67–73

```
70 Объявляет — const Index mult = (index == n-1) ? 1 : 0;
71 Возвращает array_get<n-1>(dimensions) * mult + fixed_size_tensor_index_extraction_helper<Index, n - 1>::run(index, dimensions)
```

<a id="sym-1803425"></a>

## Eigen::internal::fixed_size_tensor_index_extraction_helper::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::fixed_size_tensor_index_extraction_helper::run(const Index,const Dimensions &)
```

AST · строки 80–84

```
83 Возвращает 0
```

<a id="sym-1803426"></a>

## Eigen::Sizes::rank

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 99 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::ptrdiff_t Eigen::Sizes::rank() const
```

Границы Ctags · строки 99–101

```
100 Возвращает Base::count
```

<a id="sym-1803427"></a>

## Eigen::Sizes::TotalSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 103 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::ptrdiff_t Eigen::Sizes::TotalSize()
```

Возвращает результат internal::arg_prod с аргументами Indices.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–105

```
104 Возвращает internal::arg_prod(Indices...)
```

<a id="sym-1803428"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 107 · function

```
EIGEN_DEVICE_FUNC Eigen::Sizes::Sizes()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1803429"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 109 · function

```
EIGEN_DEVICE_FUNC Eigen::Sizes::Sizes(const array<DenseIndex,Base::count> &)
```

AST · строки 109–111

```
109 Пустое тело функции.
```

<a id="sym-1803430"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 113 · function

```
EIGEN_DEVICE_FUNC Eigen::Sizes::Sizes(DenseIndex...)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1803431"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 114 · function

```
EIGEN_DEVICE_FUNC Eigen::Sizes::Sizes(std::initializer_list<std::ptrdiff_t>)
```

AST · строки 114–116

```
114 Пустое тело функции.
```

<a id="sym-1803432"></a>

## Eigen::Sizes::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 119 · function

```
Sizes & Eigen::Sizes::operator =(const T &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 119–122

```
121 Возвращает *this
```

<a id="sym-1803433"></a>

## Eigen::Sizes::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 124 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::ptrdiff_t Eigen::Sizes::operator [] (const std::ptrdiff_t index) const
```

Границы Ctags · строки 124–126

```
125 Возвращает internal::fixed_size_tensor_index_extraction_helper<std::ptrdiff_t, Base::count>::run(index, t)
```

<a id="sym-1803434"></a>

## Eigen::Sizes::IndexOfColMajor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 129 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ptrdiff_t Eigen::Sizes::IndexOfColMajor(const array<DenseIndex,Base::count> & indices) const
```

AST · строки 129–131

```
130 Возвращает internal::fixed_size_tensor_index_linearization_helper<DenseIndex, Base::count, Base::count, false>::run(indices, t)
```

<a id="sym-1803435"></a>

## Eigen::Sizes::IndexOfRowMajor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 133 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ptrdiff_t Eigen::Sizes::IndexOfRowMajor(const array<DenseIndex,Base::count> & indices) const
```

AST · строки 133–135

```
134 Возвращает internal::fixed_size_tensor_index_linearization_helper<DenseIndex, Base::count, Base::count, true>::run(indices, t)
```

<a id="sym-1803436"></a>

## Eigen::internal::array_prod

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 140 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::ptrdiff_t Eigen::internal::array_prod(const Sizes<Indices...> &)
```

Границы Ctags · строки 140–142

```
141 Возвращает Sizes<Indices...>::total_size
```

<a id="sym-1803437"></a>

## Eigen::Sizes::rank

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 161 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ptrdiff_t Eigen::Sizes::rank() const
```

AST · строки 161–163

```
162 Возвращает count
```

<a id="sym-1803438"></a>

## Eigen::Sizes::TotalSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 165 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ptrdiff_t Eigen::Sizes::TotalSize()
```

AST · строки 165–167

```
166 Возвращает internal::arg_prod<Base>::value
```

<a id="sym-1803439"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 169 · function

```
Eigen::Sizes::Sizes()
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1803440"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 171 · function

```
Eigen::Sizes::Sizes(const array<DenseIndex,Base::count> &)
```

AST · строки 171–173

```
171 Пустое тело функции.
```

<a id="sym-1803441"></a>

## Eigen::Sizes::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 174 · function

```
Sizes & Eigen::Sizes::operator =(const T &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 174–177

```
176 Возвращает *this
```

<a id="sym-1803442"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 180 · function

```
Eigen::Sizes::Sizes(DenseIndex...)
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1803443"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 181 · function

```
Eigen::Sizes::Sizes(std::initializer_list<std::ptrdiff_t>)
```

AST · строки 181–183

```
181 Пустое тело функции.
```

<a id="sym-1803444"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 185 · function

```
EIGEN_DEVICE_FUNC Eigen::Sizes::Sizes(const DenseIndex)
```

AST · строки 185–186

```
185 Пустое тело функции.
```

<a id="sym-1803445"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 187 · function

```
EIGEN_DEVICE_FUNC Eigen::Sizes::Sizes(const DenseIndex,const DenseIndex)
```

AST · строки 187–188

```
187 Пустое тело функции.
```

<a id="sym-1803446"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 189 · function

```
EIGEN_DEVICE_FUNC Eigen::Sizes::Sizes(const DenseIndex,const DenseIndex,const DenseIndex)
```

AST · строки 189–190

```
189 Пустое тело функции.
```

<a id="sym-1803447"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 191 · function

```
EIGEN_DEVICE_FUNC Eigen::Sizes::Sizes(const DenseIndex,const DenseIndex,const DenseIndex,const DenseIndex)
```

AST · строки 191–192

```
191 Пустое тело функции.
```

<a id="sym-1803448"></a>

## Eigen::Sizes::Sizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 193 · function

```
EIGEN_DEVICE_FUNC Eigen::Sizes::Sizes(const DenseIndex,const DenseIndex,const DenseIndex,const DenseIndex,const DenseIndex)
```

AST · строки 193–194

```
193 Пустое тело функции.
```

<a id="sym-1803449"></a>

## Eigen::Sizes::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 197 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::Sizes::operator [] (const Index index) const
```

AST · строки 197–213

```
198 Выбор ветви — switch (index)
199   Ветка 0
200     Возвращает internal::get<0, Base>::value
201   Ветка 1
202     Возвращает internal::get<1, Base>::value
203   Ветка 2
204     Возвращает internal::get<2, Base>::value
205   Ветка 3
206     Возвращает internal::get<3, Base>::value
207   Ветка 4
208     Возвращает internal::get<4, Base>::value
209   Ветка default
210     Вызывает eigen_assert(false && "index overflow")
211     Возвращает static_cast<Index>(-1)
```

<a id="sym-1803450"></a>

## Eigen::Sizes::IndexOfColMajor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 216 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ptrdiff_t Eigen::Sizes::IndexOfColMajor(const array<DenseIndex,Base::count> & indices) const
```

AST · строки 216–218

```
217 Возвращает internal::fixed_size_tensor_index_linearization_helper<DenseIndex, Base::count, Base::count, false>::run(indices, *reinterpret_cast<const Base*>(this))
```

<a id="sym-1803451"></a>

## Eigen::Sizes::IndexOfRowMajor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 220 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ptrdiff_t Eigen::Sizes::IndexOfRowMajor(const array<DenseIndex,Base::count> & indices) const
```

AST · строки 220–222

```
221 Возвращает internal::fixed_size_tensor_index_linearization_helper<DenseIndex, Base::count, Base::count, true>::run(indices, *reinterpret_cast<const Base*>(this))
```

<a id="sym-1803452"></a>

## Eigen::internal::array_prod

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 227 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::ptrdiff_t Eigen::internal::array_prod(const Sizes<V1,V2,V3,V4,V5> &)
```

Границы Ctags · строки 227–229

```
228 Возвращает Sizes<V1, V2, V3, V4, V5>::total_size
```

<a id="sym-1803453"></a>

## Eigen::internal::tensor_index_linearization_helper::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 240 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::tensor_index_linearization_helper::run(array<Index,NumIndices> const & indices,array<Index,NumIndices> const & dimensions)
```

AST · строки 240–245

```
242 Возвращает array_get<RowMajor ? n : (NumIndices - n - 1)>(indices) + array_get<RowMajor ? n : (NumIndices - n - 1)>(dimensions) * tensor_index_linearization_helper<Index, NumIndices, n - 1, RowMajor>::run(indices, dimensions)
```

<a id="sym-1803454"></a>

## Eigen::internal::tensor_index_linearization_helper::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 252 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::tensor_index_linearization_helper::run(array<Index,NumIndices> const & indices,array<Index,NumIndices> const &)
```

AST · строки 252–255

```
254 Возвращает array_get<RowMajor ? 0 : NumIndices - 1>(indices)
```

<a id="sym-1803455"></a>

## Eigen::DSizes::rank

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 267 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::DSizes::rank() const
```

AST · строки 267–269

```
268 Возвращает NumDims
```

<a id="sym-1803456"></a>

## Eigen::DSizes::TotalSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 271 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE DenseIndex Eigen::DSizes::TotalSize() const
```

AST · строки 271–273

```
272 Возвращает (NumDims == 0) ? 1 : internal::array_prod(*static_cast<const Base*>(this))
```

<a id="sym-1803457"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 275 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::DSizes::DSizes()
```

AST · строки 275–279

```
276 Цикл — for (int i = 0 ; i < NumDims; ++i)
277   Записывает в (*this)[i] значение 0
```

<a id="sym-1803458"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 280 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const array<DenseIndex,NumDims> & a)
```

Границы Ctags · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1803459"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 282 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const DenseIndex i0)
```

AST · строки 282–285

```
283 Вызывает eigen_assert(NumDims == 1)
284 Записывает в (*this)[0] значение i0
```

<a id="sym-1803460"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 287 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const DimensionList<DenseIndex,NumDims> & a)
```

AST · строки 287–291

```
288 Цикл — for (int i = 0 ; i < NumDims; ++i)
289   Записывает в (*this)[i] значение a[i]
```

<a id="sym-1803461"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 297 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const array<OtherIndex,NumDims> & other,typename internal::enable_if<internal::is_same<DenseIndex,typename internal::promote_index_type<DenseIndex,OtherIndex>::type>::value,void * >::type=0)
```

AST · строки 297–310

```
307 Цикл — for (int i = 0; i < NumDims; ++i)
308   Записывает в (*this)[i] значение static_cast<DenseIndex>(other[i])
```

<a id="sym-1803462"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 315 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const Eigen::IndexList<FirstType,OtherTypes...> & dimensions)
```

AST · строки 315–319

```
316 Цикл — for (int i = 0; i < dimensions.count; ++i)
317   Записывает в (*this)[i] значение dimensions[i]
```

<a id="sym-1803463"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 324 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const Sizes<Indices...> & a)
```

AST · строки 324–328

```
325 Цикл — for (int i = 0 ; i < NumDims; ++i)
326   Записывает в (*this)[i] значение a[i]
```

<a id="sym-1803464"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 331 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const Sizes<V1,V2,V3,V4,V5> & a)
```

AST · строки 331–335

```
332 Цикл — for (int i = 0 ; i < NumDims; ++i)
333   Записывает в (*this)[i] значение a[i]
```

<a id="sym-1803465"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 340 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::DSizes::DSizes(DenseIndex firstDimension,DenseIndex secondDimension,IndexTypes...otherDimensions)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1803465)

<a id="sym-1803466"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 344 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const DenseIndex i0,const DenseIndex i1)
```

AST · строки 344–348

```
345 Вызывает eigen_assert(NumDims == 2)
346 Записывает в (*this)[0] значение i0
347 Записывает в (*this)[1] значение i1
```

<a id="sym-1803467"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 349 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const DenseIndex i0,const DenseIndex i1,const DenseIndex i2)
```

AST · строки 349–354

```
350 Вызывает eigen_assert(NumDims == 3)
351 Записывает в (*this)[0] значение i0
352 Записывает в (*this)[1] значение i1
353 Записывает в (*this)[2] значение i2
```

<a id="sym-1803468"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 355 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const DenseIndex i0,const DenseIndex i1,const DenseIndex i2,const DenseIndex i3)
```

AST · строки 355–361

```
356 Вызывает eigen_assert(NumDims == 4)
357 Записывает в (*this)[0] значение i0
358 Записывает в (*this)[1] значение i1
359 Записывает в (*this)[2] значение i2
360 Записывает в (*this)[3] значение i3
```

<a id="sym-1803469"></a>

## Eigen::DSizes::DSizes

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 362 · function

```
EIGEN_DEVICE_FUNC Eigen::DSizes::DSizes(const DenseIndex i0,const DenseIndex i1,const DenseIndex i2,const DenseIndex i3,const DenseIndex i4)
```

AST · строки 362–369

```
363 Вызывает eigen_assert(NumDims == 5)
364 Записывает в (*this)[0] значение i0
365 Записывает в (*this)[1] значение i1
366 Записывает в (*this)[2] значение i2
367 Записывает в (*this)[3] значение i3
368 Записывает в (*this)[4] значение i4
```

<a id="sym-1803470"></a>

## Eigen::DSizes::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 372 · function

```
EIGEN_DEVICE_FUNC DSizes & Eigen::DSizes::operator =(const array<DenseIndex,NumDims> & other)
```

Границы Ctags · строки 372–375

```
373 Записывает в *static_cast<Base*>(this) значение other
374 Возвращает *this
```

<a id="sym-1803471"></a>

## Eigen::DSizes::IndexOfColMajor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 378 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE DenseIndex Eigen::DSizes::IndexOfColMajor(const array<DenseIndex,NumDims> & indices) const
```

AST · строки 378–380

```
379 Возвращает internal::tensor_index_linearization_helper<DenseIndex, NumDims, NumDims - 1, false>::run(indices, *static_cast<const Base*>(this))
```

<a id="sym-1803472"></a>

## Eigen::DSizes::IndexOfRowMajor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 381 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE DenseIndex Eigen::DSizes::IndexOfRowMajor(const array<DenseIndex,NumDims> & indices) const
```

AST · строки 381–383

```
382 Возвращает internal::tensor_index_linearization_helper<DenseIndex, NumDims, NumDims - 1, true>::run(indices, *static_cast<const Base*>(this))
```

<a id="sym-1803473"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 387 · function

```
std::ostream & Eigen::operator <<(std::ostream & os,const DSizes<IndexType,NumDims> & dims)
```

Границы Ctags · строки 387–396

```
389 Операция — os << "["
390 Цикл — for (int i = 0; i < NumDims; ++i)
391   Если (i > 0)
391     Операция — os << ", "
392   Операция — os << dims[i]
394 Операция — os << "]"
395 Возвращает os
```

<a id="sym-1803474"></a>

## Eigen::internal::tensor_vsize_index_linearization_helper::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 404 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::tensor_vsize_index_linearization_helper::run(array<Index,NumIndices> const & indices,std::vector<DenseIndex> const & dimensions)
```

AST · строки 404–409

```
406 Возвращает array_get<RowMajor ? n : (NumIndices - n - 1)>(indices) + array_get<RowMajor ? n : (NumIndices - n - 1)>(dimensions) * tensor_vsize_index_linearization_helper<Index, NumIndices, n - 1, RowMajor>::run(indices, dimensions)
```

<a id="sym-1803475"></a>

## Eigen::internal::tensor_vsize_index_linearization_helper::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 416 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::tensor_vsize_index_linearization_helper::run(array<Index,NumIndices> const & indices,std::vector<DenseIndex> const &)
```

AST · строки 416–419

```
418 Возвращает array_get<RowMajor ? 0 : NumIndices - 1>(indices)
```

<a id="sym-1803476"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 439 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::ptrdiff_t Eigen::internal::array_get(const Sizes<Indices...> &)
```

Границы Ctags · строки 439–441

```
440 Возвращает get<n, internal::numeric_list<std::ptrdiff_t, Indices...> >::value
```

<a id="sym-1803477"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 442 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::ptrdiff_t Eigen::internal::array_get(const Sizes<> &)
```

Границы Ctags · строки 442–445

```
443 Вызывает eigen_assert(false && "should never be called")
444 Возвращает -1
```

<a id="sym-1803478"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 453 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::ptrdiff_t Eigen::internal::array_get(const Sizes<V1,V2,V3,V4,V5> &)
```

Границы Ctags · строки 453–455

```
454 Возвращает get<n, typename Sizes<V1,V2,V3,V4,V5>::Base>::value
```

<a id="sym-1803479"></a>

## Eigen::internal::sizes_match_below_dim::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 462 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::internal::sizes_match_below_dim::run(Dims1 &,Dims2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 462–464

```
463 Возвращает false
```

<a id="sym-1803480"></a>

## Eigen::internal::sizes_match_below_dim::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 468 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::internal::sizes_match_below_dim::run(Dims1 & dims1,Dims2 & dims2)
```

AST · строки 468–471

```
469 Возвращает (array_get<n-1>(dims1) == array_get<n-1>(dims2)) && sizes_match_below_dim<Dims1, Dims2, n-1, n-1>::run(dims1, dims2)
```

<a id="sym-1803481"></a>

## Eigen::internal::sizes_match_below_dim::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 475 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::internal::sizes_match_below_dim::run(Dims1 &,Dims2 &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 475–477

```
476 Возвращает true
```

<a id="sym-1803482"></a>

## Eigen::dimensions_match

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorDimensions.h, строка 484 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::dimensions_match(Dims1 dims1,Dims2 dims2)
```

AST · строки 484–486

```
485 Возвращает internal::sizes_match_below_dim<Dims1, Dims2, internal::array_size<Dims1>::value, internal::array_size<Dims2>::value>::run(dims1, dims2)
```

<a id="sym-1803483"></a>

## Eigen::TensorEvalToOp::TensorEvalToOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 81 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorEvalToOp::TensorEvalToOp(PointerType buffer,const XprType & expr)
```

Границы Ctags · строки 81–82

```
82 Пустое тело функции.
```

<a id="sym-1803484"></a>

## Eigen::TensorEvalToOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 86 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorEvalToOp::expression() const
```

AST · строки 86–86

```
86 Возвращает m_xpr
```

<a id="sym-1803485"></a>

## Eigen::TensorEvalToOp::buffer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 88 · function

```
EIGEN_DEVICE_FUNC PointerType Eigen::TensorEvalToOp::buffer() const
```

AST · строки 88–88

```
88 Возвращает m_buffer
```

<a id="sym-1803486"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 134 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 134–135

```
135 Пустое тело функции.
```

<a id="sym-1803487"></a>

## Eigen::TensorEvaluator::~TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 138 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::~TensorEvaluator()
```

AST · строки 138–139

```
138 Пустое тело функции.
```

<a id="sym-1803488"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 142 · function

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Возвращает результат m_impl.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142–142

```
142 Возвращает m_impl.dimensions()
```

<a id="sym-1803489"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 144 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType scalar)
```

AST · строки 144–148

```
145 Вызывает EIGEN_UNUSED_VARIABLE(scalar)
146 Вызывает eigen_assert(scalar == NULL)
147 Возвращает m_impl.evalSubExprsIfNeeded(m_buffer)
```

<a id="sym-1803490"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 152 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType scalar,EvalSubExprsCallback done)
```

AST · строки 152–157

```
154 Вызывает EIGEN_UNUSED_VARIABLE(scalar)
155 Вызывает eigen_assert(scalar == NULL)
156 Вызывает m_impl.evalSubExprsIfNeededAsync(m_buffer, std::move(done))
```

<a id="sym-1803491"></a>

## Eigen::TensorEvaluator::evalScalar

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 160 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalScalar(Index i)
```

AST · строки 160–162

```
161 Записывает в m_buffer[i] значение m_impl.coeff(i)
```

<a id="sym-1803492"></a>

## Eigen::TensorEvaluator::evalPacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 163 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalPacket(Index i)
```

AST · строки 163–165

```
164 Вызывает internal::pstoret<CoeffReturnType, PacketReturnType, Aligned>(m_buffer + i, m_impl.template packet<TensorEvaluator<ArgType, Device>::IsAligned ? Aligned : Unaligned>(i))
```

<a id="sym-1803493"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 168 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

Возвращает результат m_impl.getResourceRequirements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–170

```
169 Возвращает m_impl.getResourceRequirements()
```

<a id="sym-1803494"></a>

## Eigen::TensorEvaluator::evalBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 172 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalBlock(TensorBlockDesc & desc,TensorBlockScratch & scratch)
```

AST · строки 172–192

```
175 Вызывает desc.template AddDestinationBuffer<Layout>( /*dst_base=*/m_buffer + desc.offset(), /*dst_strides=*/internal::strides<Layout>(m_impl.dimensions()))
179 Объявляет — ArgTensorBlock block = m_impl.block(desc, scratch, /*root_of_expr_ast=*/true);
184 Если (block.kind() != internal::TensorBlockKind::kMaterializedInOutput)
185   Вызывает TensorBlockAssignment::Run( TensorBlockAssignment::target( desc.dimensions(), internal::strides<Layout>(m_impl.dimensions()), m_buffer, desc.offset()), block.expr())
191 Вызывает block.cleanup()
```

<a id="sym-1803495"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 194 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–196

```
195 Вызывает m_impl.cleanup()
```

<a id="sym-1803496"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 198 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

Возвращает результат индексирования m_buffer значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_buffer.

AST · строки 198–201

```
200 Возвращает m_buffer[index]
```

<a id="sym-1803497"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 204 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 204–207

```
206 Возвращает internal::ploadt<PacketReturnType, LoadMode>(m_buffer + index)
```

<a id="sym-1803498"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 209 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 209–214

```
212 Возвращает m_impl.costPerCoeff(vectorized) + TensorOpCost(0, sizeof(CoeffReturnType), 0, vectorized, PacketSize)
```

<a id="sym-1803499"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 216 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 216–216

```
216 Возвращает m_buffer
```

<a id="sym-1803500"></a>

## Eigen::TensorEvaluator::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 217 · function

```
ArgType Eigen::TensorEvaluator::expression() const
```

AST · строки 217–217

```
217 Возвращает m_expression
```

<a id="sym-1803501"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvalTo.h, строка 220 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

AST · строки 220–223

```
221 Вызывает m_impl.bind(cgh)
222 Вызывает m_buffer.bind(cgh)
```

<a id="sym-1803502"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 66 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const Derived & m,const Device & device)
```

Границы Ctags · строки 66–70

```
70 Пустое тело функции.
```

<a id="sym-1803503"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 73 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 73–73

```
73 Возвращает m_dims
```

<a id="sym-1803504"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 75 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType dest)
```

AST · строки 75–81

```
76 Если (!NumTraits<typename internal::remove_const<Scalar>::type>::RequireInitialization && dest)
77   Вызывает m_device.memcpy((void*)(m_device.get(dest)), m_device.get(m_data), m_dims.TotalSize() * sizeof(Scalar))
78   Возвращает false
80 Возвращает true
```

<a id="sym-1803505"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 85 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType dest,EvalSubExprsCallback done)
```

AST · строки 85–89

```
88 Вызывает done(evalSubExprsIfNeeded(dest))
```

<a id="sym-1803506"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 92 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1803507"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 94 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 94–97

```
95 Вызывает eigen_assert(m_data != NULL)
96 Возвращает m_data[index]
```

<a id="sym-1803508"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 99 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType & Eigen::TensorEvaluator::coeffRef(Index index)
```

Границы Ctags · строки 99–102

```
100 Вызывает eigen_assert(m_data != NULL)
101 Возвращает m_data[index]
```

<a id="sym-1803509"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 105 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 105–108

```
107 Возвращает internal::ploadt<PacketReturnType, LoadMode>(m_data + index)
```

<a id="sym-1803510"></a>

## Eigen::TensorEvaluator::partialPacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 117 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::enable_if<internal::unpacket_traits<PacketReturnTypeT>::masked_load_available,PacketReturnTypeT>::type Eigen::TensorEvaluator::partialPacket(Index index,typename internal::unpacket_traits<PacketReturnTypeT>::mask_t umask) const
```

AST · строки 117–120

```
119 Возвращает internal::ploadu<PacketReturnTypeT>(m_data + index, umask)
```

<a id="sym-1803511"></a>

## Eigen::TensorEvaluator::writePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 123 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writePacket(Index index,const PacketReturnType & x)
```

AST · строки 123–126

```
125 Возвращает internal::pstoret<Scalar, PacketReturnType, StoreMode>(m_data + index, x)
```

<a id="sym-1803512"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 128 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(const array<DenseIndex,NumCoords> & coords) const
```

AST · строки 128–135

```
129 Вызывает eigen_assert(m_data != NULL)
130 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
131   Возвращает m_data[m_dims.IndexOfColMajor(coords)]
132 Иначе
133   Возвращает m_data[m_dims.IndexOfRowMajor(coords)]
```

<a id="sym-1803513"></a>

## Eigen::TensorEvaluator::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 138 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType & Eigen::TensorEvaluator::coeffRef(const array<DenseIndex,NumCoords> & coords)
```

AST · строки 138–145

```
139 Вызывает eigen_assert(m_data != NULL)
140 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
141   Возвращает m_data[m_dims.IndexOfColMajor(coords)]
142 Иначе
143   Возвращает m_data[m_dims.IndexOfRowMajor(coords)]
```

<a id="sym-1803514"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 147 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 147–150

```
148 Возвращает TensorOpCost(sizeof(CoeffReturnType), 0, 0, vectorized, PacketType<CoeffReturnType, Device>::size)
```

<a id="sym-1803515"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 153 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

Возвращает результат internal::TensorBlockResourceRequirements::any без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает internal::TensorBlockResourceRequirements::any()
```

<a id="sym-1803516"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 158 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 158–162

```
160 Вызывает assert(m_data != NULL)
161 Возвращает TensorBlock::materialize(m_data, m_dims, desc, scratch)
```

<a id="sym-1803517"></a>

## Eigen::TensorEvaluator::writeBlock

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 165 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::writeBlock(const TensorBlockDesc & desc,const TensorBlock & block)
```

AST · строки 165–179

```
167 Вызывает assert(m_data != NULL)
169 Операция — typedef typename TensorBlock::XprType TensorBlockExpr;
170 Операция — typedef internal::TensorBlockAssignment<Scalar, NumCoords, TensorBlockExpr, Index> TensorBlockAssign;
174 Вызывает TensorBlockAssign::Run( TensorBlockAssign::target(desc.dimensions(), internal::strides<Layout>(m_dims), m_data, desc.offset()), block.expr())
```

<a id="sym-1803518"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 181 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 181–181

```
181 Возвращает m_data
```

<a id="sym-1803519"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 185 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_data.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 185–187

```
186 Вызывает m_data.bind(cgh)
```

<a id="sym-1803520"></a>

## Eigen::__anond208776e0211::loadConstant

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 197 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::__anond208776e0211::loadConstant(const T * address)
```

AST · строки 197–199

```
198 Возвращает *address
```

<a id="sym-1803521"></a>

## Eigen::__anond208776e0211::loadConstant

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 203 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float Eigen::__anond208776e0211::loadConstant(const float * address)
```

Возвращает результат __ldg с аргументами address. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–205

```
204 Возвращает __ldg(address)
```

<a id="sym-1803522"></a>

## Eigen::__anond208776e0211::loadConstant

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 207 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::__anond208776e0211::loadConstant(const double * address)
```

Возвращает результат __ldg с аргументами address. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–209

```
208 Возвращает __ldg(address)
```

<a id="sym-1803523"></a>

## Eigen::__anond208776e0211::loadConstant

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 211 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::half Eigen::__anond208776e0211::loadConstant(const Eigen::half * address)
```

AST · строки 211–213

```
212 Возвращает Eigen::half(half_impl::raw_uint16_to_half(__ldg(&address->x)))
```

<a id="sym-1803524"></a>

## Eigen::__anond208776e0211::loadConstant

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 218 · function

```
T & Eigen::__anond208776e0211::loadConstant(const Eigen::TensorSycl::internal::RangeAccess<AcMd,T> & address)
```

Границы Ctags · строки 218–220

```
219 Возвращает *address
```

<a id="sym-1803525"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 265 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const Derived & m,const Device & device)
```

Границы Ctags · строки 265–267

```
267 Пустое тело функции.
```

<a id="sym-1803526"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 269 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 269–269

```
269 Возвращает m_dims
```

<a id="sym-1803527"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 271 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

AST · строки 271–277

```
272 Если (!NumTraits<typename internal::remove_const<Scalar>::type>::RequireInitialization && data)
273   Вызывает m_device.memcpy((void*)(m_device.get(data)),m_device.get(m_data), m_dims.TotalSize() * sizeof(Scalar))
274   Возвращает false
276 Возвращает true
```

<a id="sym-1803528"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 281 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType dest,EvalSubExprsCallback done)
```

AST · строки 281–285

```
284 Вызывает done(evalSubExprsIfNeeded(dest))
```

<a id="sym-1803529"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 288 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1803530"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 290 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 290–293

```
291 Вызывает eigen_assert(m_data != NULL)
292 Возвращает loadConstant(m_data+index)
```

<a id="sym-1803531"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 296 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 296–299

```
298 Возвращает internal::ploadt_ro<PacketReturnType, LoadMode>(m_data + index)
```

<a id="sym-1803532"></a>

## Eigen::TensorEvaluator::partialPacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 308 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::enable_if<internal::unpacket_traits<PacketReturnTypeT>::masked_load_available,PacketReturnTypeT>::type Eigen::TensorEvaluator::partialPacket(Index index,typename internal::unpacket_traits<PacketReturnTypeT>::mask_t umask) const
```

AST · строки 308–311

```
310 Возвращает internal::ploadu<PacketReturnTypeT>(m_data + index, umask)
```

<a id="sym-1803533"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 313 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(const array<DenseIndex,NumCoords> & coords) const
```

AST · строки 313–318

```
314 Вызывает eigen_assert(m_data != NULL)
315 Объявляет — const Index index = (static_cast<int>(Layout) == static_cast<int>(ColMajor)) ? m_dims.IndexOfColMajor(coords) : m_dims.IndexOfRowMajor(coords);
317 Возвращает loadConstant(m_data+index)
```

<a id="sym-1803534"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 320 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 320–323

```
321 Возвращает TensorOpCost(sizeof(CoeffReturnType), 0, 0, vectorized, PacketType<CoeffReturnType, Device>::size)
```

<a id="sym-1803535"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 326 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

Возвращает результат internal::TensorBlockResourceRequirements::any без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–328

```
327 Возвращает internal::TensorBlockResourceRequirements::any()
```

<a id="sym-1803536"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 331 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 331–335

```
333 Вызывает assert(m_data != NULL)
334 Возвращает TensorBlock::materialize(m_data, m_dims, desc, scratch)
```

<a id="sym-1803537"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 337 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 337–337

```
337 Возвращает m_data
```

<a id="sym-1803538"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 340 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_data.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 340–342

```
341 Вызывает m_data.bind(cgh)
```

<a id="sym-1803539"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 360 · function

```
Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

AST · строки 360–362

```
361 Инициализирует — : m_functor(op.functor()), m_argImpl(op.nestedExpression(), device), m_wrapper()
362 Пустое тело функции.
```

<a id="sym-1803540"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 391 · function

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Возвращает результат m_argImpl.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 391–391

```
391 Возвращает m_argImpl.dimensions()
```

<a id="sym-1803541"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 393 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 393–393

```
393 Возвращает true
```

<a id="sym-1803542"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 397 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType,EvalSubExprsCallback done)
```

Передаёт управление done с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает done(true)
```

<a id="sym-1803543"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 403 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 403–403

```
403 Пустое тело функции.
```

<a id="sym-1803544"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 405 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

Возвращает результат m_wrapper с аргументами m_functor, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает m_wrapper(m_functor, index)
```

<a id="sym-1803545"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 411 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 411–414

```
413 Возвращает m_wrapper.template packetOp<PacketReturnType, Index>(m_functor, index)
```

<a id="sym-1803546"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 417 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 417–420

```
418 Возвращает TensorOpCost(sizeof(CoeffReturnType), 0, 0, vectorized, PacketType<CoeffReturnType, Device>::size)
```

<a id="sym-1803547"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 422 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 422–422

```
422 Возвращает NULL
```

<a id="sym-1803548"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 426 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_argImpl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 426–428

```
427 Вызывает m_argImpl.bind(cgh)
```

<a id="sym-1803549"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 457 · function

```
Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

AST · строки 457–461

```
458 Инициализирует — : m_device(device), m_functor(op.functor()), m_argImpl(op.nestedExpression(), device)
461 Пустое тело функции.
```

<a id="sym-1803550"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 485 · function

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Возвращает результат m_argImpl.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 485–485

```
485 Возвращает m_argImpl.dimensions()
```

<a id="sym-1803551"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 487 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 487–490

```
488 Вызывает m_argImpl.evalSubExprsIfNeeded(NULL)
489 Возвращает true
```

<a id="sym-1803552"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 494 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType,EvalSubExprsCallback done)
```

AST · строки 494–497

```
496 Вызывает m_argImpl.evalSubExprsIfNeededAsync(nullptr, [done](bool) { done(true); })
```

<a id="sym-1803553"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0602

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 496 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0602(bool)
```

Лямбда AST · строки 496–496

```
496 Захват лямбды — [done]
496 Вызывает done(true)
```

<a id="sym-1803554"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 500 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_argImpl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 500–502

```
501 Вызывает m_argImpl.cleanup()
```

<a id="sym-1803555"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 504 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 504–507

```
506 Возвращает m_functor(m_argImpl.coeff(index))
```

<a id="sym-1803556"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 510 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 510–513

```
512 Возвращает m_functor.packetOp(m_argImpl.template packet<LoadMode>(index))
```

<a id="sym-1803557"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 515 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 515–519

```
516 Объявляет — const double functor_cost = internal::functor_traits<UnaryOp>::Cost;
517 Возвращает m_argImpl.costPerCoeff(vectorized) + TensorOpCost(0, 0, functor_cost, vectorized, PacketSize)
```

<a id="sym-1803558"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 522 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

AST · строки 522–526

```
523 Объявляет — static const double functor_cost = internal::functor_traits<UnaryOp>::Cost;
524 Возвращает m_argImpl.getResourceRequirements().addCostPerCoeff( {0, 0, functor_cost / PacketSize})
```

<a id="sym-1803559"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 529 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 529–532

```
531 Возвращает TensorBlock(m_argImpl.block(desc, scratch), m_functor)
```

<a id="sym-1803560"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 534 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 534–534

```
534 Возвращает NULL
```

<a id="sym-1803561"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 538 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_argImpl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 538–540

```
539 Вызывает m_argImpl.bind(cgh)
```

<a id="sym-1803562"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 573 · function

```
Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

AST · строки 573–581

```
574 Инициализирует — : m_device(device), m_functor(op.functor()), m_leftImpl(op.lhsExpression(), device), m_rightImpl(op.rhsExpression(), device)
579 Вызывает EIGEN_STATIC_ASSERT((static_cast<int>(TensorEvaluator<LeftArgType, Device>::Layout) == static_cast<int>(TensorEvaluator<RightArgType, Device>::Layout) || internal::traits<XprType>::NumDimensions <= 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
580 Вызывает eigen_assert(dimensions_match(m_leftImpl.dimensions(), m_rightImpl.dimensions()))
```

<a id="sym-1803563"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 609 · function

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Возвращает результат m_leftImpl.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 609–613

```
612 Возвращает m_leftImpl.dimensions()
```

<a id="sym-1803564"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 615 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 615–619

```
616 Вызывает m_leftImpl.evalSubExprsIfNeeded(NULL)
617 Вызывает m_rightImpl.evalSubExprsIfNeeded(NULL)
618 Возвращает true
```

<a id="sym-1803565"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 623 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType,EvalSubExprsCallback done)
```

AST · строки 623–630

```
626 Вызывает m_leftImpl.evalSubExprsIfNeededAsync(nullptr, [this, done](bool) { m_rightImpl.evalSubExprsIfNeededAsync(nullptr, [done](bool) { done(true); }); })
```

<a id="sym-1803566"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0802

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 626 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0802(bool)
```

Лямбда AST · строки 626–629

```
626 Захват лямбды — [this, done]
627 Вызывает m_rightImpl.evalSubExprsIfNeededAsync(nullptr, [done](bool) { done(true); })
```

<a id="sym-1803567"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0802::__anond208776e0902

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 628 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0802::__anond208776e0902(bool)
```

Лямбда AST · строки 628–628

```
628 Захват лямбды — [done]
628 Вызывает done(true)
```

<a id="sym-1803568"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 633 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 633–636

```
634 Вызывает m_leftImpl.cleanup()
635 Вызывает m_rightImpl.cleanup()
```

<a id="sym-1803569"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 638 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 638–641

```
640 Возвращает m_functor(m_leftImpl.coeff(index), m_rightImpl.coeff(index))
```

<a id="sym-1803570"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 643 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 643–646

```
645 Возвращает m_functor.packetOp(m_leftImpl.template packet<LoadMode>(index), m_rightImpl.template packet<LoadMode>(index))
```

<a id="sym-1803571"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 649 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 649–654

```
650 Объявляет — const double functor_cost = internal::functor_traits<BinaryOp>::Cost;
651 Возвращает m_leftImpl.costPerCoeff(vectorized) + m_rightImpl.costPerCoeff(vectorized) + TensorOpCost(0, 0, functor_cost, vectorized, PacketSize)
```

<a id="sym-1803572"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 657 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

AST · строки 657–663

```
658 Объявляет — static const double functor_cost = internal::functor_traits<BinaryOp>::Cost;
659 Возвращает internal::TensorBlockResourceRequirements::merge( m_leftImpl.getResourceRequirements(), m_rightImpl.getResourceRequirements()) .addCostPerCoeff({0, 0, functor_cost / PacketSize})
```

<a id="sym-1803573"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 666 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 666–671

```
668 Вызывает desc.DropDestinationBuffer()
669 Возвращает TensorBlock(m_leftImpl.block(desc, scratch), m_rightImpl.block(desc, scratch), m_functor)
```

<a id="sym-1803574"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 673 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 673–673

```
673 Возвращает NULL
```

<a id="sym-1803575"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 677 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

AST · строки 677–680

```
678 Вызывает m_leftImpl.bind(cgh)
679 Вызывает m_rightImpl.bind(cgh)
```

<a id="sym-1803576"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 711 · function

```
Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

AST с фрагментами · строки 711–733

```
712 Инициализирует — : m_functor(op.functor()), m_arg1Impl(op.arg1Expression(), device), m_arg2Impl(op.arg2Expression(), device), m_arg3Impl(op.arg3Expression(), device)
717 Вызывает EIGEN_STATIC_ASSERT((static_cast<int>(TensorEvaluator<Arg1Type, Device>::Layout) == static_cast<int>(TensorEvaluator<Arg3Type, Device>::Layout) || internal::traits<XprType>::NumDimensions <= 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
719 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<typename internal::traits<Arg1Type>::StorageKind, typename internal::traits<Arg2Type>::StorageKind>::value), STORAGE_KIND_MUST_MATCH)
722 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<typename internal::traits<Arg1Type>::StorageKind, typename internal::traits<Arg3Type>::StorageKind>::value), STORAGE_KIND_MUST_MATCH)
725 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<typename internal::traits<Arg1Type>::Index, typename internal::traits<Arg2Type>::Index>::value), STORAGE_INDEX_MUST_MATCH)
728 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<typename internal::traits<Arg1Type>::Index, typename internal::traits<Arg3Type>::Index>::value), STORAGE_INDEX_MUST_MATCH)
732 Вызывает eigen_assert(dimensions_match(m_arg1Impl.dimensions(), m_arg2Impl.dimensions()) && dimensions_match(m_arg1Impl.dimensions(), m_arg3Impl.dimensions()))
```

<a id="sym-1803577"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 748 · function

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Возвращает результат m_arg1Impl.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 748–752

```
751 Возвращает m_arg1Impl.dimensions()
```

<a id="sym-1803578"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 754 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 754–759

```
755 Вызывает m_arg1Impl.evalSubExprsIfNeeded(NULL)
756 Вызывает m_arg2Impl.evalSubExprsIfNeeded(NULL)
757 Вызывает m_arg3Impl.evalSubExprsIfNeeded(NULL)
758 Возвращает true
```

<a id="sym-1803579"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 760 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 760–764

```
761 Вызывает m_arg1Impl.cleanup()
762 Вызывает m_arg2Impl.cleanup()
763 Вызывает m_arg3Impl.cleanup()
```

<a id="sym-1803580"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 766 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 766–769

```
768 Возвращает m_functor(m_arg1Impl.coeff(index), m_arg2Impl.coeff(index), m_arg3Impl.coeff(index))
```

<a id="sym-1803581"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 771 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 771–776

```
773 Возвращает m_functor.packetOp(m_arg1Impl.template packet<LoadMode>(index), m_arg2Impl.template packet<LoadMode>(index), m_arg3Impl.template packet<LoadMode>(index))
```

<a id="sym-1803582"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 779 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 779–785

```
780 Объявляет — const double functor_cost = internal::functor_traits<TernaryOp>::Cost;
781 Возвращает m_arg1Impl.costPerCoeff(vectorized) + m_arg2Impl.costPerCoeff(vectorized) + m_arg3Impl.costPerCoeff(vectorized) + TensorOpCost(0, 0, functor_cost, vectorized, PacketSize)
```

<a id="sym-1803583"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 787 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 787–787

```
787 Возвращает NULL
```

<a id="sym-1803584"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 791 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

AST · строки 791–795

```
792 Вызывает m_arg1Impl.bind(cgh)
793 Вызывает m_arg2Impl.bind(cgh)
794 Вызывает m_arg3Impl.bind(cgh)
```

<a id="sym-1803585"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 831 · function

```
Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

AST · строки 831–840

```
832 Инициализирует — : m_condImpl(op.ifExpression(), device), m_thenImpl(op.thenExpression(), device), m_elseImpl(op.elseExpression(), device)
836 Вызывает EIGEN_STATIC_ASSERT((static_cast<int>(TensorEvaluator<IfArgType, Device>::Layout) == static_cast<int>(TensorEvaluator<ThenArgType, Device>::Layout)), YOU_MADE_A_PROGRAMMING_MISTAKE)
837 Вызывает EIGEN_STATIC_ASSERT((static_cast<int>(TensorEvaluator<IfArgType, Device>::Layout) == static_cast<int>(TensorEvaluator<ElseArgType, Device>::Layout)), YOU_MADE_A_PROGRAMMING_MISTAKE)
838 Вызывает eigen_assert(dimensions_match(m_condImpl.dimensions(), m_thenImpl.dimensions()))
839 Вызывает eigen_assert(dimensions_match(m_thenImpl.dimensions(), m_elseImpl.dimensions()))
```

<a id="sym-1803586"></a>

## Eigen::TensorEvaluator::TensorSelectOpBlockFactory::expr

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 870 · function

```
XprType<IfArgXprType,ThenArgXprType,ElseArgXprType>::type Eigen::TensorEvaluator::TensorSelectOpBlockFactory::expr(const IfArgXprType & if_expr,const ThenArgXprType & then_expr,const ElseArgXprType & else_expr) const
```

AST с фрагментами · строки 870–873

```
872 Возвращает typename XprType<IfArgXprType, ThenArgXprType, ElseArgXprType>::type(if_expr, then_expr, else_expr)
```

<a id="sym-1803587"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 882 · function

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Возвращает результат m_condImpl.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 882–886

```
885 Возвращает m_condImpl.dimensions()
```

<a id="sym-1803588"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 888 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 888–893

```
889 Вызывает m_condImpl.evalSubExprsIfNeeded(NULL)
890 Вызывает m_thenImpl.evalSubExprsIfNeeded(NULL)
891 Вызывает m_elseImpl.evalSubExprsIfNeeded(NULL)
892 Возвращает true
```

<a id="sym-1803589"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 897 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType,EvalSubExprsCallback done)
```

AST · строки 897–904

```
899 Вызывает m_condImpl.evalSubExprsIfNeeded(nullptr, [this, done](bool) { m_thenImpl.evalSubExprsIfNeeded(nullptr, [this, done](bool) { m_elseImpl.evalSubExprsIfNeeded(nullptr, [done](bool) { done(true); }); }); })
```

<a id="sym-1803590"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0c02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 899 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0c02(bool)
```

Лямбда AST · строки 899–903

```
899 Захват лямбды — [this, done]
900 Вызывает m_thenImpl.evalSubExprsIfNeeded(nullptr, [this, done](bool) { m_elseImpl.evalSubExprsIfNeeded(nullptr, [done](bool) { done(true); }); })
```

<a id="sym-1803591"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0c02::__anond208776e0d02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 900 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0c02::__anond208776e0d02(bool)
```

Лямбда AST · строки 900–902

```
900 Захват лямбды — [this, done]
901 Вызывает m_elseImpl.evalSubExprsIfNeeded(nullptr, [done](bool) { done(true); })
```

<a id="sym-1803592"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0c02::__anond208776e0d02::__anond208776e0e02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 901 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond208776e0c02::__anond208776e0d02::__anond208776e0e02(bool)
```

Лямбда AST · строки 901–901

```
901 Захват лямбды — [done]
901 Вызывает done(true)
```

<a id="sym-1803593"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 907 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 907–911

```
908 Вызывает m_condImpl.cleanup()
909 Вызывает m_thenImpl.cleanup()
910 Вызывает m_elseImpl.cleanup()
```

<a id="sym-1803594"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 913 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 913–916

```
915 Возвращает m_condImpl.coeff(index) ? m_thenImpl.coeff(index) : m_elseImpl.coeff(index)
```

<a id="sym-1803595"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 918 · function

```
EIGEN_DEVICE_FUNC PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 918–929

```
920 Объявляет — internal::Selector<PacketSize> select;
921 Объявляет — EIGEN_UNROLL_LOOP for (Index i = 0;
922 Операция — i < PacketSize
922 Фрагмент с неоднозначным синтаксисом — ++i)
923 Записывает в select.select[i] значение m_condImpl.coeff(index+i)
925 Возвращает internal::pblend(select, m_thenImpl.template packet<LoadMode>(index), m_elseImpl.template packet<LoadMode>(index))
```

<a id="sym-1803596"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 932 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 932–936

```
933 Возвращает m_condImpl.costPerCoeff(vectorized) + m_thenImpl.costPerCoeff(vectorized) .cwiseMax(m_elseImpl.costPerCoeff(vectorized))
```

<a id="sym-1803597"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 939 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

AST · строки 939–950

```
940 Объявляет — auto then_req = m_thenImpl.getResourceRequirements();
941 Объявляет — auto else_req = m_elseImpl.getResourceRequirements();
943 Объявляет — auto merged_req = internal::TensorBlockResourceRequirements::merge(then_req, else_req);
945 Записывает в merged_req.cost_per_coeff значение then_req.cost_per_coeff.cwiseMax(else_req.cost_per_coeff)
948 Возвращает internal::TensorBlockResourceRequirements::merge( m_condImpl.getResourceRequirements(), merged_req)
```

<a id="sym-1803598"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 953 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 953–962

```
957 Вызывает desc.DropDestinationBuffer()
959 Возвращает TensorBlock( m_condImpl.block(desc, scratch), m_thenImpl.block(desc, scratch), m_elseImpl.block(desc, scratch), TensorSelectOpBlockFactory())
```

<a id="sym-1803599"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 964 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 964–964

```
964 Возвращает NULL
```

<a id="sym-1803600"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorEvaluator.h, строка 968 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

AST · строки 968–972

```
969 Вызывает m_condImpl.bind(cgh)
970 Вызывает m_thenImpl.bind(cgh)
971 Вызывает m_elseImpl.bind(cgh)
```

<a id="sym-1803601"></a>

## Eigen::internal::TensorExecutor::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 96 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::TensorExecutor::run(const Expression & expr,const Device & device=Device ())
```

AST · строки 96–107

```
98 Объявляет — TensorEvaluator<Expression, Device> evaluator(expr, device);
99 Объявляет — const bool needs_assign = evaluator.evalSubExprsIfNeeded(NULL);
100 Если (needs_assign)
101   Объявляет — const StorageIndex size = array_prod(evaluator.dimensions());
102   Цикл — for (StorageIndex i = 0; i < size; ++i)
103     Вызывает evaluator.evalScalar(i)
106 Вызывает evaluator.cleanup()
```

<a id="sym-1803602"></a>

## Eigen::internal::TensorExecutor::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 128 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::TensorExecutor::run(const Expression & expr,const DefaultDevice & device=DefaultDevice ())
```

AST · строки 128–156

```
130 Объявляет — TensorEvaluator<Expression, DefaultDevice> evaluator(expr, device);
131 Объявляет — const bool needs_assign = evaluator.evalSubExprsIfNeeded(NULL);
132 Если (needs_assign)
133   Объявляет — const StorageIndex size = array_prod(evaluator.dimensions());
134   Объявляет — const int PacketSize = unpacket_traits<typename TensorEvaluator< Expression, DefaultDevice>::PacketReturnType>::size;
140   Объявляет — const StorageIndex UnrolledSize = (size / (4 * PacketSize)) * 4 * PacketSize;
142   Цикл — for (StorageIndex i = 0; i < UnrolledSize; i += 4 * PacketSize)
143     Цикл — for (StorageIndex j = 0; j < 4; j++)
144       Вызывает evaluator.evalPacket(i + j * PacketSize)
147   Объявляет — const StorageIndex VectorizedSize = (size / PacketSize) * PacketSize;
148   Цикл — for (StorageIndex i = UnrolledSize; i < VectorizedSize; i += PacketSize)
149     Вызывает evaluator.evalPacket(i)
151   Цикл — for (StorageIndex i = VectorizedSize; i < size; ++i)
152     Вызывает evaluator.evalScalar(i)
155 Вызывает evaluator.cleanup()
```

<a id="sym-1803603"></a>

## Eigen::internal::TensorExecutor::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 176 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::TensorExecutor::run(const Expression & expr,const DefaultDevice & device=DefaultDevice ())
```

AST с фрагментами · строки 176–211

```
178 Операция — typedef TensorBlockMapper<NumDims, Evaluator::Layout, StorageIndex> TensorBlockMapper;
181 Операция — typedef internal::TensorBlockDescriptor<NumDims, StorageIndex> TensorBlockDesc;
183 Операция — typedef internal::TensorBlockScratchAllocator<DefaultDevice> TensorBlockScratch;
186 Объявляет — Evaluator evaluator(expr, device);
189 Объявляет — const bool needs_assign = evaluator.evalSubExprsIfNeeded(NULL);
191 Если (needs_assign)
193   Объявляет — const TensorBlockResourceRequirements requirements = evaluator.getResourceRequirements();
196   Объявляет — const TensorBlockMapper block_mapper( typename TensorBlockDesc::Dimensions(evaluator.dimensions()), requirements);
201   Объявляет — TensorBlockScratch scratch(device);
203   Объявляет — const StorageIndex total_block_count = block_mapper.blockCount();
204   Цикл — for (StorageIndex i = 0; i < total_block_count; ++i)
205     Объявляет — TensorBlockDesc desc = block_mapper.blockDescriptor(i);
206     Вызывает evaluator.evalBlock(desc, scratch)
207     Вызывает scratch.reset()
210 Вызывает evaluator.cleanup()
```

<a id="sym-1803604"></a>

## Eigen::internal::TensorExecutorTilingContext::TensorExecutorTilingContext

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 229 · prototype

```
Eigen::internal::TensorExecutorTilingContext::TensorExecutorTilingContext()
```

Явное объявление · строки 229–229

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1803605"></a>

## Eigen::internal::TensorExecutorTilingContext::TensorExecutorTilingContext

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 230 · function

```
Eigen::internal::TensorExecutorTilingContext::TensorExecutorTilingContext(const TensorBlockMapper & b_mapper,const TensorOpCost & b_cost,size_t b_aligned_size)
```

AST · строки 230–234

```
232 Инициализирует — : block_mapper(b_mapper), cost(b_cost), aligned_blocksize(b_aligned_size)
234 Пустое тело функции.
```

<a id="sym-1803606"></a>

## Eigen::internal::GetTensorExecutorTilingContext

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 244 · function

```
TensorExecutorTilingContext<TensorBlockMapper> Eigen::internal::GetTensorExecutorTilingContext(const Evaluator & evaluator)
```

AST с фрагментами · строки 244–267

```
247 Объявляет — TensorBlockResourceRequirements requirements = evaluator.getResourceRequirements();
251 Объявляет — double taskSize = TensorCostModel<ThreadPoolDevice>::taskSize( 1, requirements.cost_per_coeff);
253 Записывает в requirements.size значение static_cast<size_t>(1.0 / taskSize)
255 Объявляет — TensorBlockMapper block_mapper( typename TensorBlockMapper::Dimensions(evaluator.dimensions()), requirements);
259 Объявляет — size_t block_size = block_mapper.blockTotalSize();
260 Объявляет — const size_t align = numext::maxi(EIGEN_MAX_ALIGN_BYTES, 1);
261 Объявляет — const size_t aligned_blocksize = align * divup<size_t>(block_size * sizeof(typename Evaluator::Scalar), align);
265 Возвращает {block_mapper, requirements.cost_per_coeff * block_size, aligned_blocksize}
```

<a id="sym-1803607"></a>

## Eigen::internal::EvalRange::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 271 · function

```
void Eigen::internal::EvalRange::run(Evaluator * evaluator_in,const StorageIndex firstIdx,const StorageIndex lastIdx)
```

AST · строки 271–278

```
273 Объявляет — Evaluator evaluator = *evaluator_in;
274 Вызывает eigen_assert(lastIdx >= firstIdx)
275 Цикл — for (StorageIndex i = firstIdx; i < lastIdx; ++i)
276   Вызывает evaluator.evalScalar(i)
```

<a id="sym-1803608"></a>

## Eigen::internal::EvalRange::alignBlockSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 280 · function

```
StorageIndex Eigen::internal::EvalRange::alignBlockSize(StorageIndex size)
```

AST · строки 280–280

```
280 Возвращает size
```

<a id="sym-1803609"></a>

## Eigen::internal::EvalRange::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 288 · function

```
void Eigen::internal::EvalRange::run(Evaluator * evaluator_in,const StorageIndex firstIdx,const StorageIndex lastIdx)
```

AST · строки 288–312

```
290 Объявляет — Evaluator evaluator = *evaluator_in;
291 Вызывает eigen_assert(lastIdx >= firstIdx)
292 Объявляет — StorageIndex i = firstIdx;
293 Если (lastIdx - firstIdx >= PacketSize)
294   Вызывает eigen_assert(firstIdx % PacketSize == 0)
295   Объявляет — StorageIndex last_chunk_offset = lastIdx - 4 * PacketSize;
299   Цикл — for (; i <= last_chunk_offset; i += 4 * PacketSize)
300     Цикл — for (StorageIndex j = 0; j < 4; j++)
301       Вызывает evaluator.evalPacket(i + j * PacketSize)
304   Записывает в last_chunk_offset значение lastIdx - PacketSize
305   Цикл — for (; i <= last_chunk_offset; i += PacketSize)
306     Вызывает evaluator.evalPacket(i)
309 Цикл — for (; i < lastIdx; ++i)
310   Вызывает evaluator.evalScalar(i)
```

<a id="sym-1803610"></a>

## Eigen::internal::EvalRange::alignBlockSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 314 · function

```
StorageIndex Eigen::internal::EvalRange::alignBlockSize(StorageIndex size)
```

AST · строки 314–321

```
316 Если (size >= 16 * PacketSize)
317   Возвращает (size + 4 * PacketSize - 1) & ~(4 * PacketSize - 1)
320 Возвращает (size + PacketSize - 1) & ~(PacketSize - 1)
```

<a id="sym-1803611"></a>

## Eigen::internal::TensorExecutor::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 329 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::TensorExecutor::run(const Expression & expr,const ThreadPoolDevice & device)
```

AST · строки 329–345

```
331 Операция — typedef TensorEvaluator<Expression, ThreadPoolDevice> Evaluator;
332 Операция — typedef EvalRange<Evaluator, StorageIndex, Vectorizable> EvalRange;
334 Объявляет — Evaluator evaluator(expr, device);
335 Объявляет — const bool needs_assign = evaluator.evalSubExprsIfNeeded(nullptr);
336 Если (needs_assign)
337   Объявляет — const StorageIndex size = array_prod(evaluator.dimensions());
338   Вызывает device.parallelFor(size, evaluator.costPerCoeff(Vectorizable), EvalRange::alignBlockSize, [&evaluator](StorageIndex firstIdx, StorageIndex lastIdx) { EvalRange::run(&evaluator, firstIdx, lastIdx); })
344 Вызывает evaluator.cleanup()
```

<a id="sym-1803612"></a>

## Eigen::internal::TensorExecutor::run::__anon423bd8ea0602

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 340 · function

```
Eigen::internal::TensorExecutor::run::__anon423bd8ea0602(StorageIndex firstIdx, StorageIndex lastIdx)
```

Лямбда AST · строки 340–342

```
340 Захват лямбды — [&evaluator]
341 Вызывает EvalRange::run(&evaluator, firstIdx, lastIdx)
```

<a id="sym-1803613"></a>

## Eigen::internal::TensorExecutor::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 367 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::TensorExecutor::run(const Expression & expr,const ThreadPoolDevice & device)
```

AST · строки 367–400

```
369 Объявляет — Evaluator evaluator(expr, device);
371 Объявляет — const bool needs_assign = evaluator.evalSubExprsIfNeeded(nullptr);
372 Если (needs_assign)
373   Объявляет — const TilingContext tiling = internal::GetTensorExecutorTilingContext<Evaluator, BlockMapper, Vectorizable>(evaluator);
377   Объявляет — auto eval_block = [&device, &evaluator, &tiling](IndexType firstBlockIdx, IndexType lastBlockIdx) { TensorBlockScratch scratch(device); for (IndexType block_idx = firstBlockIdx; block_idx < lastBlockIdx; ++block_idx) { TensorBlockDesc desc = tiling.block_mapper.blockDescriptor(block_idx); evaluator.evalBlock(desc, scratch); scratch.reset(); } };
390   Если (tiling.block_mapper.blockCount() == 1)
391     Объявляет — TensorBlockScratch scratch(device);
392     Объявляет — TensorBlockDesc desc(0, tiling.block_mapper.blockDimensions());
393     Вызывает evaluator.evalBlock(desc, scratch)
394   Иначе
395     Вызывает device.parallelFor(tiling.block_mapper.blockCount(), tiling.cost, eval_block)
399 Вызывает evaluator.cleanup()
```

<a id="sym-1803614"></a>

## Eigen::internal::TensorExecutor::run::__anon423bd8ea0702

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 378 · function

```
Eigen::internal::TensorExecutor::run::__anon423bd8ea0702(IndexType firstBlockIdx, IndexType lastBlockIdx)
```

Лямбда AST · строки 378–387

```
377 Захват лямбды — [&device, &evaluator, &tiling]
379 Объявляет — TensorBlockScratch scratch(device);
381 Цикл — for (IndexType block_idx = firstBlockIdx; block_idx < lastBlockIdx; ++block_idx)
383   Объявляет — TensorBlockDesc desc = tiling.block_mapper.blockDescriptor(block_idx);
384   Вызывает evaluator.evalBlock(desc, scratch)
385   Вызывает scratch.reset()
```

<a id="sym-1803615"></a>

## Eigen::internal::TensorAsyncExecutor::runAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 411 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::TensorAsyncExecutor::runAsync(const Expression & expr,const ThreadPoolDevice & device,DoneCallback done)
```

AST · строки 411–435

```
414 Объявляет — TensorAsyncExecutorContext* const ctx = new TensorAsyncExecutorContext(expr, device, std::move(done));
417 Объявляет — const auto on_eval_subexprs = [ctx, &device](bool need_assign) -> void { if (!need_assign) { delete ctx; return; } typedef EvalRange<Evaluator, StorageIndex, Vectorizable> EvalRange; const StorageIndex size = array_prod(ctx->evaluator.dimensions()); device.parallelForAsync( size, ctx->evaluator.costPerCoeff(Vectorizable), EvalRange::alignBlockSize, [ctx](StorageIndex firstIdx, StorageIndex lastIdx) { EvalRange::run(&ctx->evaluator, firstIdx, lastIdx); }, [ctx]() { delete ctx; }); };
434 Вызывает ctx->evaluator.evalSubExprsIfNeededAsync(nullptr, on_eval_subexprs)
```

<a id="sym-1803616"></a>

## Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0802

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 417 · function

```
void Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0802(bool need_assign)
```

Лямбда AST · строки 417–432

```
417 Захват лямбды — [ctx, &device]
418 Если (!need_assign)
419   Операция — delete ctx
420   Завершает вызов без значения
423 Операция — typedef EvalRange<Evaluator, StorageIndex, Vectorizable> EvalRange;
424 Объявляет — const StorageIndex size = array_prod(ctx->evaluator.dimensions());
425 Вызывает device.parallelForAsync( size, ctx->evaluator.costPerCoeff(Vectorizable), EvalRange::alignBlockSize, [ctx](StorageIndex firstIdx, StorageIndex lastIdx) { EvalRange::run(&ctx->evaluator, firstIdx, lastIdx); }, [ctx]() { delete ctx; })
```

<a id="sym-1803617"></a>

## Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0802::__anon423bd8ea0902

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 428 · function

```
Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0802::__anon423bd8ea0902(StorageIndex firstIdx, StorageIndex lastIdx)
```

Лямбда AST · строки 428–430

```
428 Захват лямбды — [ctx]
429 Вызывает EvalRange::run(&ctx->evaluator, firstIdx, lastIdx)
```

<a id="sym-1803618"></a>

## Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0802::__anon423bd8ea0a02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 431 · function

```
Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0802::__anon423bd8ea0a02()
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [ctx]
431 Операция — delete ctx
```

<a id="sym-1803619"></a>

## Eigen::internal::TensorAsyncExecutor::TensorAsyncExecutorContext::TensorAsyncExecutorContext

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 439 · function

```
Eigen::internal::TensorAsyncExecutor::TensorAsyncExecutorContext::TensorAsyncExecutorContext(const Expression & expr,const ThreadPoolDevice & thread_pool,DoneCallback done)
```

AST · строки 439–442

```
442 Инициализирует — : evaluator(expr, thread_pool), on_done(std::move(done))
442 Пустое тело функции.
```

<a id="sym-1803620"></a>

## Eigen::internal::TensorAsyncExecutor::TensorAsyncExecutorContext::~TensorAsyncExecutorContext

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 444 · function

```
Eigen::internal::TensorAsyncExecutor::TensorAsyncExecutorContext::~TensorAsyncExecutorContext()
```

AST · строки 444–447

```
445 Вызывает evaluator.cleanup()
446 Вызывает on_done()
```

<a id="sym-1803621"></a>

## Eigen::internal::TensorAsyncExecutor::runAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 474 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::TensorAsyncExecutor::runAsync(const Expression & expr,const ThreadPoolDevice & device,DoneCallback done)
```

AST · строки 474–516

```
478 Объявляет — TensorAsyncExecutorContext* const ctx = new TensorAsyncExecutorContext(expr, device, std::move(done));
481 Объявляет — const auto on_eval_subexprs = [ctx](bool need_assign) -> void { if (!need_assign) { delete ctx; return; } ctx->tiling = internal::GetTensorExecutorTilingContext< Evaluator, BlockMapper, Vectorizable>(ctx->evaluator); auto eval_block = [ctx](IndexType firstBlockIdx, IndexType lastBlockIdx) { TensorBlockScratch scratch(ctx->device); for (IndexType block_idx = firstBlockIdx; block_idx < lastBlockIdx; ++block_idx) { TensorBlockDesc desc = ctx->tiling.block_mapper.blockDescriptor(block_idx); ctx->evaluator.evalBlock(desc, scratch); scratch.reset(); } }; // Evaluate small expressions directly as a single block. if (ctx->tiling.block_mapper.blockCount() == 1) { TensorBlockScratch scratch(ctx->device); TensorBlockDesc desc(0, ctx->tiling.block_mapper.blockDimensions()); ctx->evaluator.evalBlock(desc, scratch); delete ctx; } else { ctx->device.parallelForAsync(ctx->tiling.block_mapper.blockCount(), ctx->tiling.cost, eval_block, [ctx]() { delete ctx; }); } };
515 Вызывает ctx->evaluator.evalSubExprsIfNeededAsync(nullptr, on_eval_subexprs)
```

<a id="sym-1803622"></a>

## Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0b02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 481 · function

```
void Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0b02(bool need_assign)
```

Лямбда AST · строки 481–513

```
481 Захват лямбды — [ctx]
482 Если (!need_assign)
483   Операция — delete ctx
484   Завершает вызов без значения
487 Записывает в ctx->tiling значение internal::GetTensorExecutorTilingContext< Evaluator, BlockMapper, Vectorizable>(ctx->evaluator)
490 Объявляет — auto eval_block = [ctx](IndexType firstBlockIdx, IndexType lastBlockIdx) { TensorBlockScratch scratch(ctx->device); for (IndexType block_idx = firstBlockIdx; block_idx < lastBlockIdx; ++block_idx) { TensorBlockDesc desc = ctx->tiling.block_mapper.blockDescriptor(block_idx); ctx->evaluator.evalBlock(desc, scratch); scratch.reset(); } };
503 Если (ctx->tiling.block_mapper.blockCount() == 1)
504   Объявляет — TensorBlockScratch scratch(ctx->device);
505   Объявляет — TensorBlockDesc desc(0, ctx->tiling.block_mapper.blockDimensions());
506   Вызывает ctx->evaluator.evalBlock(desc, scratch)
507   Операция — delete ctx
508 Иначе
509   Вызывает ctx->device.parallelForAsync(ctx->tiling.block_mapper.blockCount(), ctx->tiling.cost, eval_block, [ctx]() { delete ctx; })
```

<a id="sym-1803623"></a>

## Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0b02::__anon423bd8ea0c02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 490 · function

```
Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0b02::__anon423bd8ea0c02(IndexType firstBlockIdx, IndexType lastBlockIdx)
```

Лямбда AST · строки 490–500

```
490 Захват лямбды — [ctx]
491 Объявляет — TensorBlockScratch scratch(ctx->device);
493 Цикл — for (IndexType block_idx = firstBlockIdx; block_idx < lastBlockIdx; ++block_idx)
495   Объявляет — TensorBlockDesc desc = ctx->tiling.block_mapper.blockDescriptor(block_idx);
497   Вызывает ctx->evaluator.evalBlock(desc, scratch)
498   Вызывает scratch.reset()
```

<a id="sym-1803624"></a>

## Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0b02::__anon423bd8ea0d02

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 511 · function

```
Eigen::internal::TensorAsyncExecutor::runAsync::__anon423bd8ea0b02::__anon423bd8ea0d02()
```

Лямбда AST · строки 511–511

```
511 Захват лямбды — [ctx]
511 Операция — delete ctx
```

<a id="sym-1803625"></a>

## Eigen::internal::TensorAsyncExecutor::TensorAsyncExecutorContext::TensorAsyncExecutorContext

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 520 · function

```
Eigen::internal::TensorAsyncExecutor::TensorAsyncExecutorContext::TensorAsyncExecutorContext(const Expression & expr,const ThreadPoolDevice & thread_pool,DoneCallback done)
```

AST · строки 520–525

```
523 Инициализирует — : device(thread_pool), evaluator(expr, thread_pool), on_done(std::move(done))
525 Пустое тело функции.
```

<a id="sym-1803626"></a>

## Eigen::internal::TensorAsyncExecutor::TensorAsyncExecutorContext::~TensorAsyncExecutorContext

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 527 · function

```
Eigen::internal::TensorAsyncExecutor::TensorAsyncExecutorContext::~TensorAsyncExecutorContext()
```

AST · строки 527–530

```
528 Вызывает evaluator.cleanup()
529 Вызывает on_done()
```

<a id="sym-1803627"></a>

## Eigen::internal::TensorExecutor::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 550 · prototype

```
void Eigen::internal::TensorExecutor::run(const Expression & expr,const GpuDevice & device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1803628"></a>

## Eigen::internal::EigenMetaKernelEval::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 557 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::EigenMetaKernelEval::run(Evaluator & eval,StorageIndex firstIdx,StorageIndex lastIdx,StorageIndex step_size)
```

AST · строки 557–561

```
558 Цикл — for (StorageIndex i = firstIdx; i < lastIdx; i += step_size)
559   Вызывает eval.evalScalar(i)
```

<a id="sym-1803629"></a>

## Eigen::internal::EigenMetaKernelEval::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 567 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::EigenMetaKernelEval::run(Evaluator & eval,StorageIndex firstIdx,StorageIndex lastIdx,StorageIndex step_size)
```

AST · строки 567–580

```
568 Объявляет — const StorageIndex PacketSize = unpacket_traits<typename Evaluator::PacketReturnType>::size;
569 Объявляет — const StorageIndex vectorized_size = (lastIdx / PacketSize) * PacketSize;
570 Объявляет — const StorageIndex vectorized_step_size = step_size * PacketSize;
573 Цикл — for (StorageIndex i = firstIdx * PacketSize; i < vectorized_size; i += vectorized_step_size)
575   Вызывает eval.evalPacket(i)
577 Цикл — for (StorageIndex i = vectorized_size + firstIdx; i < lastIdx; i += step_size)
578   Вызывает eval.evalScalar(i)
```

<a id="sym-1803630"></a>

## Eigen::internal::EigenMetaKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 586 · function

```
__global__ void __launch_bounds__ (1024) Eigen::internal::EigenMetaKernel(Evaluator eval,StorageIndex size)
```

AST · строки 586–593

```
588 Объявляет — const StorageIndex first_index = blockIdx.x * blockDim.x + threadIdx.x;
589 Объявляет — const StorageIndex step_size = blockDim.x * gridDim.x;
591 Объявляет — const bool vectorizable = Evaluator::PacketAccess & Evaluator::IsAligned;
592 Вызывает EigenMetaKernelEval<Evaluator, StorageIndex, vectorizable>::run(eval, first_index, size, step_size)
```

<a id="sym-1803631"></a>

## Eigen::internal::TensorExecutor::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 597 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::TensorExecutor::run(const Expression & expr,const GpuDevice & device)
```

AST · строки 597–615

```
599 Объявляет — TensorEvaluator<Expression, GpuDevice> evaluator(expr, device);
600 Объявляет — const bool needs_assign = evaluator.evalSubExprsIfNeeded(nullptr);
601 Если (needs_assign)
603   Объявляет — const int block_size = device.maxGpuThreadsPerBlock();
604   Объявляет — const int max_blocks = device.getNumGpuMultiProcessors() * device.maxGpuThreadsPerMultiProcessor() / block_size;
606   Объявляет — const StorageIndex size = array_prod(evaluator.dimensions());
608   Объявляет — const int num_blocks = numext::maxi<int>(numext::mini<int>(max_blocks, divup<int>(size, block_size)), 1);
610   Вызывает LAUNCH_GPU_KERNEL( (EigenMetaKernel<TensorEvaluator<Expression, GpuDevice>, StorageIndex>), num_blocks, block_size, 0, device, evaluator, size)
614 Вызывает evaluator.cleanup()
```

<a id="sym-1803632"></a>

## Eigen::internal::ExecExprFunctorKernel::ExecExprFunctorKernel

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 629 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::ExecExprFunctorKernel::ExecExprFunctorKernel(const Scratch,Evaluator evaluator_,const Index range_)
```

Границы Ctags · строки 629–631

```
631 Пустое тело функции.
```

<a id="sym-1803633"></a>

## Eigen::internal::ExecExprFunctorKernel::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 633 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::ExecExprFunctorKernel::operator ()(cl::sycl::nd_item<1> itemID)
```

Передаёт управление compute с аргументами itemID. Сам вызов записан как отдельная инструкция.

AST · строки 633–636

```
635 Вызывает compute(itemID)
```

<a id="sym-1803634"></a>

## Eigen::internal::ExecExprFunctorKernel::compute

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 639 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE typename std::enable_if<!is_vec>::type Eigen::internal::ExecExprFunctorKernel::compute(const cl::sycl::nd_item<1> & itemID)
```

AST · строки 639–646

```
640 Объявляет — Index gId = static_cast<Index>(itemID.get_global_linear_id());
641 Объявляет — Index total_threads = itemID.get_global_range(0);
643 Цикл — for (Index i = gId; i < range; i += total_threads)
644   Вызывает evaluator.evalScalar(i)
```

<a id="sym-1803635"></a>

## Eigen::internal::ExecExprFunctorKernel::compute

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 649 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE typename std::enable_if<is_vec>::type Eigen::internal::ExecExprFunctorKernel::compute(const cl::sycl::nd_item<1> & itemID)
```

AST · строки 649–662

```
650 Объявляет — const Index vectorizedRange = (range / Evaluator::PacketSize) * Evaluator::PacketSize;
652 Объявляет — Index gId = static_cast<Index>(itemID.get_global_linear_id());
653 Объявляет — const Index step = Evaluator::PacketSize * itemID.get_global_range(0);
654 Объявляет — const Index start = Evaluator::PacketSize * gId;
655 Цикл — for (Index i = start; i < vectorizedRange; i += step)
656   Вызывает evaluator.evalPacket(i)
658 Обновляет gId операцией += с vectorizedRange
659 Цикл — for (Index i = gId; i < range; i += itemID.get_global_range(0))
660   Вызывает evaluator.evalScalar(i)
```

<a id="sym-1803636"></a>

## Eigen::internal::TensorExecutor::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExecutor.h, строка 669 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::TensorExecutor::run(const Expression & expr,const Eigen::SyclDevice & dev)
```

AST · строки 669–694

```
671 Операция — typedef Eigen::TensorEvaluator<Expression, Eigen::SyclDevice> Evaluator;
672 Объявляет — Evaluator evaluator(expr, dev);
673 Объявляет — const bool needs_assign = evaluator.evalSubExprsIfNeeded(NULL);
674 Если (needs_assign)
675   Объявляет — Index range, GRange, tileSize;
676   Объявляет — Index total_size = ::Eigen::internal::array_prod(evaluator.dimensions());
677   Записывает в total_size значение (total_size == 0) ? 1 : total_size
678   Объявляет — const int PacketSize = Eigen::PacketType<typename Evaluator::CoeffReturnType, Eigen::SyclDevice>::size;
681   Объявляет — Index vectorizable_threads = static_cast<Index>(total_size / PacketSize);
682   Вызывает dev.parallel_for_setup(vectorizable_threads, tileSize, range, GRange)
683   Записывает в range значение total_size
685   Вызывает dev.template nullary_kernel_launcher< typename Evaluator::CoeffReturnType, ExecExprFunctorKernel<Evaluator> >( evaluator, cl::sycl::nd_range<1>(cl::sycl::range<1>(GRange), cl::sycl::range<1>(tileSize)), Index(1), range)
693 Вызывает evaluator.cleanup()
```

<a id="sym-1803637"></a>

## Eigen::TensorCwiseNullaryOp::TensorCwiseNullaryOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 62 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorCwiseNullaryOp::TensorCwiseNullaryOp(const XprType & xpr,const NullaryOp & func=NullaryOp ())
```

Границы Ctags · строки 62–63

```
63 Пустое тело функции.
```

<a id="sym-1803638"></a>

## Eigen::TensorCwiseNullaryOp::nestedExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 67 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorCwiseNullaryOp::nestedExpression() const
```

AST · строки 67–67

```
67 Возвращает m_xpr
```

<a id="sym-1803639"></a>

## Eigen::TensorCwiseNullaryOp::functor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 70 · function

```
EIGEN_DEVICE_FUNC const NullaryOp & Eigen::TensorCwiseNullaryOp::functor() const
```

Границы Ctags · строки 70–70

```
70 Возвращает m_functor
```

<a id="sym-1803640"></a>

## Eigen::TensorCwiseUnaryOp::TensorCwiseUnaryOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 127 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorCwiseUnaryOp::TensorCwiseUnaryOp(const XprType & xpr,const UnaryOp & func=UnaryOp ())
```

Границы Ctags · строки 127–128

```
128 Пустое тело функции.
```

<a id="sym-1803641"></a>

## Eigen::TensorCwiseUnaryOp::functor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 131 · function

```
EIGEN_DEVICE_FUNC const UnaryOp & Eigen::TensorCwiseUnaryOp::functor() const
```

Границы Ctags · строки 131–131

```
131 Возвращает m_functor
```

<a id="sym-1803642"></a>

## Eigen::TensorCwiseUnaryOp::nestedExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 136 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorCwiseUnaryOp::nestedExpression() const
```

AST · строки 136–136

```
136 Возвращает m_xpr
```

<a id="sym-1803643"></a>

## Eigen::TensorCwiseBinaryOp::TensorCwiseBinaryOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 208 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorCwiseBinaryOp::TensorCwiseBinaryOp(const LhsXprType & lhs,const RhsXprType & rhs,const BinaryOp & func=BinaryOp ())
```

Границы Ctags · строки 208–209

```
209 Пустое тело функции.
```

<a id="sym-1803644"></a>

## Eigen::TensorCwiseBinaryOp::functor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 212 · function

```
EIGEN_DEVICE_FUNC const BinaryOp & Eigen::TensorCwiseBinaryOp::functor() const
```

Границы Ctags · строки 212–212

```
212 Возвращает m_functor
```

<a id="sym-1803645"></a>

## Eigen::TensorCwiseBinaryOp::lhsExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 217 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename LhsXprType::Nested>::type & Eigen::TensorCwiseBinaryOp::lhsExpression() const
```

AST · строки 217–217

```
217 Возвращает m_lhs_xpr
```

<a id="sym-1803646"></a>

## Eigen::TensorCwiseBinaryOp::rhsExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 221 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename RhsXprType::Nested>::type & Eigen::TensorCwiseBinaryOp::rhsExpression() const
```

AST · строки 221–221

```
221 Возвращает m_rhs_xpr
```

<a id="sym-1803647"></a>

## Eigen::TensorCwiseTernaryOp::TensorCwiseTernaryOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 288 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorCwiseTernaryOp::TensorCwiseTernaryOp(const Arg1XprType & arg1,const Arg2XprType & arg2,const Arg3XprType & arg3,const TernaryOp & func=TernaryOp ())
```

Границы Ctags · строки 288–289

```
289 Пустое тело функции.
```

<a id="sym-1803648"></a>

## Eigen::TensorCwiseTernaryOp::functor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 292 · function

```
EIGEN_DEVICE_FUNC const TernaryOp & Eigen::TensorCwiseTernaryOp::functor() const
```

Границы Ctags · строки 292–292

```
292 Возвращает m_functor
```

<a id="sym-1803649"></a>

## Eigen::TensorCwiseTernaryOp::arg1Expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 297 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename Arg1XprType::Nested>::type & Eigen::TensorCwiseTernaryOp::arg1Expression() const
```

AST · строки 297–297

```
297 Возвращает m_arg1_xpr
```

<a id="sym-1803650"></a>

## Eigen::TensorCwiseTernaryOp::arg2Expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 301 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename Arg2XprType::Nested>::type & Eigen::TensorCwiseTernaryOp::arg2Expression() const
```

AST · строки 301–301

```
301 Возвращает m_arg2_xpr
```

<a id="sym-1803651"></a>

## Eigen::TensorCwiseTernaryOp::arg3Expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 305 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename Arg3XprType::Nested>::type & Eigen::TensorCwiseTernaryOp::arg3Expression() const
```

AST · строки 305–305

```
305 Возвращает m_arg3_xpr
```

<a id="sym-1803652"></a>

## Eigen::TensorSelectOp::TensorSelectOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 364 · function

```
EIGEN_DEVICE_FUNC Eigen::TensorSelectOp::TensorSelectOp(const IfXprType & a_condition,const ThenXprType & a_then,const ElseXprType & a_else)
```

AST · строки 364–368

```
367 Инициализирует — : m_condition(a_condition), m_then(a_then), m_else(a_else)
368 Пустое тело функции.
```

<a id="sym-1803653"></a>

## Eigen::TensorSelectOp::ifExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 371 · function

```
EIGEN_DEVICE_FUNC const IfXprType & Eigen::TensorSelectOp::ifExpression() const
```

Границы Ctags · строки 371–371

```
371 Возвращает m_condition
```

<a id="sym-1803654"></a>

## Eigen::TensorSelectOp::thenExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 374 · function

```
EIGEN_DEVICE_FUNC const ThenXprType & Eigen::TensorSelectOp::thenExpression() const
```

Границы Ctags · строки 374–374

```
374 Возвращает m_then
```

<a id="sym-1803655"></a>

## Eigen::TensorSelectOp::elseExpression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorExpr.h, строка 377 · function

```
EIGEN_DEVICE_FUNC const ElseXprType & Eigen::TensorSelectOp::elseExpression() const
```

Границы Ctags · строки 377–377

```
377 Возвращает m_else
```

<a id="sym-1803656"></a>

## Eigen::MakeComplex::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 29 · function

```
EIGEN_DEVICE_FUNC T Eigen::MakeComplex::operator () (const T & val) const
```

AST · строки 29–29

```
29 Возвращает val
```

<a id="sym-1803657"></a>

## Eigen::MakeComplex::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 35 · function

```
EIGEN_DEVICE_FUNC std::complex<T> Eigen::MakeComplex::operator () (const T & val) const
```

AST · строки 35–35

```
35 Возвращает std::complex<T>(val, 0)
```

<a id="sym-1803658"></a>

## Eigen::MakeComplex::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 41 · function

```
EIGEN_DEVICE_FUNC std::complex<T> Eigen::MakeComplex::operator () (const std::complex<T> & val) const
```

AST · строки 41–41

```
41 Возвращает val
```

<a id="sym-1803659"></a>

## Eigen::PartOf::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 45 · function

```
T Eigen::PartOf::operator () (const T & val) const
```

AST · строки 45–45

```
45 Возвращает val
```

<a id="sym-1803660"></a>

## Eigen::PartOf::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 49 · function

```
T Eigen::PartOf::operator () (const std::complex<T> & val) const
```

Возвращает результат val.real без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает val.real()
```

<a id="sym-1803661"></a>

## Eigen::PartOf::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 53 · function

```
T Eigen::PartOf::operator () (const std::complex<T> & val) const
```

Возвращает результат val.imag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает val.imag()
```

<a id="sym-1803662"></a>

## Eigen::TensorFFTOp::TensorFFTOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 97 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorFFTOp::TensorFFTOp(const XprType & expr,const FFT & fft)
```

Границы Ctags · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1803663"></a>

## Eigen::TensorFFTOp::fft

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 101 · function

```
EIGEN_DEVICE_FUNC const FFT & Eigen::TensorFFTOp::fft() const
```

Границы Ctags · строки 101–101

```
101 Возвращает m_fft
```

<a id="sym-1803664"></a>

## Eigen::TensorFFTOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 104 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorFFTOp::expression() const
```

Границы Ctags · строки 104–106

```
105 Возвращает m_xpr
```

<a id="sym-1803665"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 147 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 147–166

```
148 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
149 Цикл — for (int i = 0; i < NumDims; ++i)
150   Вызывает eigen_assert(input_dims[i] > 0)
151   Записывает в m_dimensions[i] значение input_dims[i]
154 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
155   Записывает в m_strides[0] значение 1
156   Цикл — for (int i = 1; i < NumDims; ++i)
157     Записывает в m_strides[i] значение m_strides[i - 1] * m_dimensions[i - 1]
159 Иначе
160   Записывает в m_strides[NumDims - 1] значение 1
161   Цикл — for (int i = NumDims - 2; i >= 0; --i)
162     Записывает в m_strides[i] значение m_strides[i + 1] * m_dimensions[i + 1]
165 Записывает в m_size значение m_dimensions.TotalSize()
```

<a id="sym-1803666"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 168 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 168–170

```
169 Возвращает m_dimensions
```

<a id="sym-1803667"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 172 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType data)
```

AST · строки 172–182

```
173 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
174 Если (data)
175   Вызывает evalToBuf(data)
176   Возвращает false
177 Иначе
178   Записывает в m_data значение (EvaluatorPointerType)m_device.get((CoeffReturnType*)(m_device.allocate_temp(sizeof(CoeffReturnType) * m_size)))
179   Вызывает evalToBuf(m_data)
180   Возвращает true
```

<a id="sym-1803668"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 184 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 184–190

```
185 Если (m_data)
186   Вызывает m_device.deallocate(m_data)
187   Записывает в m_data значение NULL
189 Вызывает m_impl.cleanup()
```

<a id="sym-1803669"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 192 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

Возвращает результат индексирования m_data значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

AST · строки 192–194

```
193 Возвращает m_data[index]
```

<a id="sym-1803670"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 198 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 198–200

```
199 Возвращает internal::ploadt<PacketReturnType, LoadMode>(m_data + index)
```

<a id="sym-1803671"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 203 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 203–205

```
204 Возвращает TensorOpCost(sizeof(CoeffReturnType), 0, 0, vectorized, PacketSize)
```

<a id="sym-1803672"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 207 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 207–207

```
207 Возвращает m_data
```

<a id="sym-1803673"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 210 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_data.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 210–212

```
211 Вызывает m_data.bind(cgh)
```

<a id="sym-1803674"></a>

## Eigen::TensorEvaluator::evalToBuf

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 216 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalToBuf(EvaluatorPointerType data)
```

AST · строки 216–318

```
217 Объявляет — const bool write_to_out = internal::is_same<OutputScalar, ComplexScalar>::value;
218 Объявляет — ComplexScalar* buf = write_to_out ? (ComplexScalar*)data : (ComplexScalar*)m_device.allocate(sizeof(ComplexScalar) * m_size);
220 Цикл — for (Index i = 0; i < m_size; ++i)
221   Записывает в buf[i] значение MakeComplex<internal::is_same<InputScalar, RealScalar>::value>()(m_impl.coeff(i))
224 Цикл — for (size_t i = 0; i < m_fft.size(); ++i)
225   Объявляет — Index dim = m_fft[i];
226   Вызывает eigen_assert(dim >= 0 && dim < NumDims)
227   Объявляет — Index line_len = m_dimensions[dim];
228   Вызывает eigen_assert(line_len >= 1)
229   Объявляет — ComplexScalar* line_buf = (ComplexScalar*)m_device.allocate(sizeof(ComplexScalar) * line_len);
230   Объявляет — const bool is_power_of_two = isPowerOfTwo(line_len);
231   Объявляет — const Index good_composite = is_power_of_two ? 0 : findGoodComposite(line_len);
232   Объявляет — const Index log_len = is_power_of_two ? getLog2(line_len) : getLog2(good_composite);
234   Объявляет — ComplexScalar* a = is_power_of_two ? NULL : (ComplexScalar*)m_device.allocate(sizeof(ComplexScalar) * good_composite);
235   Объявляет — ComplexScalar* b = is_power_of_two ? NULL : (ComplexScalar*)m_device.allocate(sizeof(ComplexScalar) * good_composite);
236   Объявляет — ComplexScalar* pos_j_base_powered = is_power_of_two ? NULL : (ComplexScalar*)m_device.allocate(sizeof(ComplexScalar) * (line_len + 1));
237   Если (!is_power_of_two)
264     Цикл — for (int j = 0; j < line_len + 1; ++j)
265       Объявляет — double arg = ((EIGEN_PI * j) * j) / line_len;
266       Объявляет — std::complex<double> tmp(numext::cos(arg), numext::sin(arg));
267       Записывает в pos_j_base_powered[j] значение static_cast<ComplexScalar>(tmp)
271   Цикл — for (Index partial_index = 0; partial_index < m_size / line_len; ++partial_index)
272     Объявляет — const Index base_offset = getBaseOffsetFromIndex(partial_index, dim);
275     Объявляет — const Index stride = m_strides[dim];
276     Если (stride == 1)
277       Вызывает m_device.memcpy(line_buf, &buf[base_offset], line_len*sizeof(ComplexScalar))
278     Иначе
279       Объявляет — Index offset = base_offset;
280       Цикл — for (int j = 0; j < line_len; ++j, offset += stride)
281         Записывает в line_buf[j] значение buf[offset]
286     Если (is_power_of_two)
287       Вызывает processDataLineCooleyTukey(line_buf, line_len, log_len)
289     Иначе
290       Вызывает processDataLineBluestein(line_buf, line_len, good_composite, log_len, a, b, pos_j_base_powered)
294     Если (FFTDir == FFT_FORWARD && stride == 1)
295       Вызывает m_device.memcpy(&buf[base_offset], line_buf, line_len*sizeof(ComplexScalar))
296     Иначе
297       Объявляет — Index offset = base_offset;
298       Объявляет — const ComplexScalar div_factor = ComplexScalar(1.0 / line_len, 0);
299       Цикл — for (int j = 0; j < line_len; ++j, offset += stride)
300         Записывает в buf[offset] значение (FFTDir == FFT_FORWARD) ? line_buf[j] : line_buf[j] * div_factor
304   Вызывает m_device.deallocate(line_buf)
305   Если (!is_power_of_two)
306     Вызывает m_device.deallocate(a)
307     Вызывает m_device.deallocate(b)
308     Вызывает m_device.deallocate(pos_j_base_powered)
312 Если (!write_to_out)
313   Цикл — for (Index i = 0; i < m_size; ++i)
314     Записывает в data[i] значение PartOf<FFTResultType>()(buf[i])
316   Вызывает m_device.deallocate(buf)
```

<a id="sym-1803675"></a>

## Eigen::TensorEvaluator::isPowerOfTwo

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 320 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::isPowerOfTwo(Index x)
```

AST · строки 320–323

```
321 Вызывает eigen_assert(x > 0)
322 Возвращает !(x & (x - 1))
```

<a id="sym-1803676"></a>

## Eigen::TensorEvaluator::findGoodComposite

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 326 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::findGoodComposite(Index n)
```

AST · строки 326–330

```
327 Объявляет — Index i = 2;
328 Цикл с условием — while (i < 2 * n - 1)
328   Обновляет i операцией *= с 2
329 Возвращает i
```

<a id="sym-1803677"></a>

## Eigen::TensorEvaluator::getLog2

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 332 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::getLog2(Index m)
```

AST · строки 332–336

```
333 Объявляет — Index log2m = 0;
334 Цикл с условием — while (m >>= 1)
334   Операция — log2m++
335 Возвращает log2m
```

<a id="sym-1803678"></a>

## Eigen::TensorEvaluator::processDataLineCooleyTukey

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 339 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::processDataLineCooleyTukey(ComplexScalar * line_buf,Index line_len,Index log_len)
```

AST · строки 339–343

```
340 Вызывает eigen_assert(isPowerOfTwo(line_len))
341 Вызывает scramble_FFT(line_buf, line_len)
342 Вызывает compute_1D_Butterfly<FFTDir>(line_buf, line_len, log_len)
```

<a id="sym-1803679"></a>

## Eigen::TensorEvaluator::processDataLineBluestein

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 346 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::processDataLineBluestein(ComplexScalar * line_buf,Index line_len,Index good_composite,Index log_len,ComplexScalar * a,ComplexScalar * b,const ComplexScalar * pos_j_base_powered)
```

AST · строки 346–409

```
347 Объявляет — Index n = line_len;
348 Объявляет — Index m = good_composite;
349 Объявляет — ComplexScalar* data = line_buf;
351 Цикл — for (Index i = 0; i < n; ++i)
352   Если (FFTDir == FFT_FORWARD)
353     Записывает в a[i] значение data[i] * numext::conj(pos_j_base_powered[i])
355   Иначе
356     Записывает в a[i] значение data[i] * pos_j_base_powered[i]
359 Цикл — for (Index i = n; i < m; ++i)
360   Записывает в a[i] значение ComplexScalar(0, 0)
363 Цикл — for (Index i = 0; i < n; ++i)
364   Если (FFTDir == FFT_FORWARD)
365     Записывает в b[i] значение pos_j_base_powered[i]
367   Иначе
368     Записывает в b[i] значение numext::conj(pos_j_base_powered[i])
371 Цикл — for (Index i = n; i < m - n; ++i)
372   Записывает в b[i] значение ComplexScalar(0, 0)
374 Цикл — for (Index i = m - n; i < m; ++i)
375   Если (FFTDir == FFT_FORWARD)
376     Записывает в b[i] значение pos_j_base_powered[m-i]
378   Иначе
379     Записывает в b[i] значение numext::conj(pos_j_base_powered[m-i])
383 Вызывает scramble_FFT(a, m)
384 Вызывает compute_1D_Butterfly<FFT_FORWARD>(a, m, log_len)
386 Вызывает scramble_FFT(b, m)
387 Вызывает compute_1D_Butterfly<FFT_FORWARD>(b, m, log_len)
389 Цикл — for (Index i = 0; i < m; ++i)
390   Обновляет a[i] операцией *= с b[i]
393 Вызывает scramble_FFT(a, m)
394 Вызывает compute_1D_Butterfly<FFT_REVERSE>(a, m, log_len)
397 Цикл — for (Index i = 0; i < m; ++i)
398   Обновляет a[i] операцией /= с m
401 Цикл — for (Index i = 0; i < n; ++i)
402   Если (FFTDir == FFT_FORWARD)
403     Записывает в data[i] значение a[i] * numext::conj(pos_j_base_powered[i])
405   Иначе
406     Записывает в data[i] значение a[i] * pos_j_base_powered[i]
```

<a id="sym-1803680"></a>

## Eigen::TensorEvaluator::scramble_FFT

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 411 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::scramble_FFT(ComplexScalar * data,Index n)
```

AST · строки 411–425

```
412 Вызывает eigen_assert(isPowerOfTwo(n))
413 Объявляет — Index j = 1;
414 Цикл — for (Index i = 1; i < n; ++i)
415   Если (j > i)
416     Вызывает std::swap(data[j-1], data[i-1])
418   Объявляет — Index m = n >> 1;
419   Цикл с условием — while (m >= 2 && j > m)
420     Обновляет j операцией -= с m
421     Обновляет m операцией >>= с 1
423   Обновляет j операцией += с m
```

<a id="sym-1803681"></a>

## Eigen::TensorEvaluator::butterfly_2

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 428 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::butterfly_2(ComplexScalar * data)
```

AST · строки 428–432

```
429 Объявляет — ComplexScalar tmp = data[1];
430 Записывает в data[1] значение data[0] - data[1]
431 Обновляет data[0] операцией += с tmp
```

<a id="sym-1803682"></a>

## Eigen::TensorEvaluator::butterfly_4

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 435 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::butterfly_4(ComplexScalar * data)
```

AST · строки 435–449

```
436 Объявляет — ComplexScalar tmp[4];
437 Записывает в tmp[0] значение data[0] + data[1]
438 Записывает в tmp[1] значение data[0] - data[1]
439 Записывает в tmp[2] значение data[2] + data[3]
440 Если (Dir == FFT_FORWARD)
441   Записывает в tmp[3] значение ComplexScalar(0.0, -1.0) * (data[2] - data[3])
442 Иначе
443   Записывает в tmp[3] значение ComplexScalar(0.0, 1.0) * (data[2] - data[3])
445 Записывает в data[0] значение tmp[0] + tmp[2]
446 Записывает в data[1] значение tmp[1] + tmp[3]
447 Записывает в data[2] значение tmp[0] - tmp[2]
448 Записывает в data[3] значение tmp[1] - tmp[3]
```

<a id="sym-1803683"></a>

## Eigen::TensorEvaluator::butterfly_8

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 452 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::butterfly_8(ComplexScalar * data)
```

AST · строки 452–496

```
453 Объявляет — ComplexScalar tmp_1[8];
454 Объявляет — ComplexScalar tmp_2[8];
456 Записывает в tmp_1[0] значение data[0] + data[1]
457 Записывает в tmp_1[1] значение data[0] - data[1]
458 Записывает в tmp_1[2] значение data[2] + data[3]
459 Если (Dir == FFT_FORWARD)
460   Записывает в tmp_1[3] значение (data[2] - data[3]) * ComplexScalar(0, -1)
461 Иначе
462   Записывает в tmp_1[3] значение (data[2] - data[3]) * ComplexScalar(0, 1)
464 Записывает в tmp_1[4] значение data[4] + data[5]
465 Записывает в tmp_1[5] значение data[4] - data[5]
466 Записывает в tmp_1[6] значение data[6] + data[7]
467 Если (Dir == FFT_FORWARD)
468   Записывает в tmp_1[7] значение (data[6] - data[7]) * ComplexScalar(0, -1)
469 Иначе
470   Записывает в tmp_1[7] значение (data[6] - data[7]) * ComplexScalar(0, 1)
472 Записывает в tmp_2[0] значение tmp_1[0] + tmp_1[2]
473 Записывает в tmp_2[1] значение tmp_1[1] + tmp_1[3]
474 Записывает в tmp_2[2] значение tmp_1[0] - tmp_1[2]
475 Записывает в tmp_2[3] значение tmp_1[1] - tmp_1[3]
476 Записывает в tmp_2[4] значение tmp_1[4] + tmp_1[6]
478 Операция — #define SQRT2DIV2 0.7071067811865476
479 Если (Dir == FFT_FORWARD)
480   Записывает в tmp_2[5] значение (tmp_1[5] + tmp_1[7]) * ComplexScalar(SQRT2DIV2, -SQRT2DIV2)
481   Записывает в tmp_2[6] значение (tmp_1[4] - tmp_1[6]) * ComplexScalar(0, -1)
482   Записывает в tmp_2[7] значение (tmp_1[5] - tmp_1[7]) * ComplexScalar(-SQRT2DIV2, -SQRT2DIV2)
483 Иначе
484   Записывает в tmp_2[5] значение (tmp_1[5] + tmp_1[7]) * ComplexScalar(SQRT2DIV2, SQRT2DIV2)
485   Записывает в tmp_2[6] значение (tmp_1[4] - tmp_1[6]) * ComplexScalar(0, 1)
486   Записывает в tmp_2[7] значение (tmp_1[5] - tmp_1[7]) * ComplexScalar(-SQRT2DIV2, SQRT2DIV2)
488 Записывает в data[0] значение tmp_2[0] + tmp_2[4]
489 Записывает в data[1] значение tmp_2[1] + tmp_2[5]
490 Записывает в data[2] значение tmp_2[2] + tmp_2[6]
491 Записывает в data[3] значение tmp_2[3] + tmp_2[7]
492 Записывает в data[4] значение tmp_2[0] - tmp_2[4]
493 Записывает в data[5] значение tmp_2[1] - tmp_2[5]
494 Записывает в data[6] значение tmp_2[2] - tmp_2[6]
495 Записывает в data[7] значение tmp_2[3] - tmp_2[7]
```

<a id="sym-1803684"></a>

## Eigen::TensorEvaluator::butterfly_1D_merge

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 499 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::butterfly_1D_merge(ComplexScalar * data,Index n,Index n_power_of_2)
```

AST · строки 499–535

```
504 Объявляет — const RealScalar wtemp = m_sin_PI_div_n_LUT[n_power_of_2];
505 Объявляет — const RealScalar wpi = (Dir == FFT_FORWARD) ? m_minus_sin_2_PI_div_n_LUT[n_power_of_2] : -m_minus_sin_2_PI_div_n_LUT[n_power_of_2];
509 Объявляет — const ComplexScalar wp(wtemp, wpi);
510 Объявляет — const ComplexScalar wp_one = wp + ComplexScalar(1, 0);
511 Объявляет — const ComplexScalar wp_one_2 = wp_one * wp_one;
512 Объявляет — const ComplexScalar wp_one_3 = wp_one_2 * wp_one;
513 Объявляет — const ComplexScalar wp_one_4 = wp_one_3 * wp_one;
514 Объявляет — const Index n2 = n / 2;
515 Объявляет — ComplexScalar w(1.0, 0.0);
516 Цикл — for (Index i = 0; i < n2; i += 4)
517   Объявляет — ComplexScalar temp0(data[i + n2] * w);
518   Объявляет — ComplexScalar temp1(data[i + 1 + n2] * w * wp_one);
519   Объявляет — ComplexScalar temp2(data[i + 2 + n2] * w * wp_one_2);
520   Объявляет — ComplexScalar temp3(data[i + 3 + n2] * w * wp_one_3);
521   Записывает в w значение w * wp_one_4
523   Записывает в data[i + n2] значение data[i] - temp0
524   Обновляет data[i] операцией += с temp0
526   Записывает в data[i + 1 + n2] значение data[i + 1] - temp1
527   Обновляет data[i + 1] операцией += с temp1
529   Записывает в data[i + 2 + n2] значение data[i + 2] - temp2
530   Обновляет data[i + 2] операцией += с temp2
532   Записывает в data[i + 3 + n2] значение data[i + 3] - temp3
533   Обновляет data[i + 3] операцией += с temp3
```

<a id="sym-1803685"></a>

## Eigen::TensorEvaluator::compute_1D_Butterfly

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 538 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::compute_1D_Butterfly(ComplexScalar * data,Index n,Index n_power_of_2)
```

AST · строки 538–552

```
540 Вызывает eigen_assert(isPowerOfTwo(n))
541 Если (n > 8)
542   Вызывает compute_1D_Butterfly<Dir>(data, n / 2, n_power_of_2 - 1)
543   Вызывает compute_1D_Butterfly<Dir>(data + n / 2, n / 2, n_power_of_2 - 1)
544   Вызывает butterfly_1D_merge<Dir>(data, n, n_power_of_2)
545 Иначе
545   Если (n == 8)
546     Вызывает butterfly_8<Dir>(data)
547   Иначе
547     Если (n == 4)
548       Вызывает butterfly_4<Dir>(data)
549     Иначе
549       Если (n == 2)
550         Вызывает butterfly_2<Dir>(data)
```

<a id="sym-1803686"></a>

## Eigen::TensorEvaluator::getBaseOffsetFromIndex

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 554 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::getBaseOffsetFromIndex(Index index,Index omitted_dim) const
```

AST · строки 554–577

```
555 Объявляет — Index result = 0;
557 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
558   Цикл — for (int i = NumDims - 1; i > omitted_dim; --i)
559     Объявляет — const Index partial_m_stride = m_strides[i] / m_dimensions[omitted_dim];
560     Объявляет — const Index idx = index / partial_m_stride;
561     Обновляет index операцией -= с idx * partial_m_stride
562     Обновляет result операцией += с idx * m_strides[i]
564   Обновляет result операцией += с index
566 Иначе
567   Цикл — for (Index i = 0; i < omitted_dim; ++i)
568     Объявляет — const Index partial_m_stride = m_strides[i] / m_dimensions[omitted_dim];
569     Объявляет — const Index idx = index / partial_m_stride;
570     Обновляет index операцией -= с idx * partial_m_stride
571     Обновляет result операцией += с idx * m_strides[i]
573   Обновляет result операцией += с index
576 Возвращает result
```

<a id="sym-1803687"></a>

## Eigen::TensorEvaluator::getIndexFromOffset

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFFT.h, строка 579 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::getIndexFromOffset(Index base,Index omitted_dim,Index offset) const
```

AST · строки 579–582

```
580 Объявляет — Index result = base + offset * m_strides[omitted_dim] ;
581 Возвращает result
```

<a id="sym-1803688"></a>

## Eigen::TensorFixedSize::rank

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 62 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorFixedSize::rank() const
```

AST · строки 62–62

```
62 Возвращает NumIndices
```

<a id="sym-1803689"></a>

## Eigen::TensorFixedSize::dimension

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 63 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorFixedSize::dimension(std::size_t n) const
```

AST · строки 63–63

```
63 Возвращает m_storage.dimensions()[n]
```

<a id="sym-1803690"></a>

## Eigen::TensorFixedSize::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorFixedSize::dimensions() const
```

Возвращает результат m_storage.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–64

```
64 Возвращает m_storage.dimensions()
```

<a id="sym-1803691"></a>

## Eigen::TensorFixedSize::size

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 65 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorFixedSize::size() const
```

Возвращает результат m_storage.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает m_storage.size()
```

<a id="sym-1803692"></a>

## Eigen::TensorFixedSize::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 66 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar * Eigen::TensorFixedSize::data()
```

Возвращает результат m_storage.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает m_storage.data()
```

<a id="sym-1803693"></a>

## Eigen::TensorFixedSize::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 67 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar * Eigen::TensorFixedSize::data() const
```

Возвращает результат m_storage.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает m_storage.data()
```

<a id="sym-1803694"></a>

## Eigen::TensorFixedSize::base

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 72 · function

```
Self & Eigen::TensorFixedSize::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 72–72

```
72 Возвращает *this
```

<a id="sym-1803695"></a>

## Eigen::TensorFixedSize::base

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 73 · function

```
const Self & Eigen::TensorFixedSize::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 73–73

```
73 Возвращает *this
```

<a id="sym-1803696"></a>

## Eigen::TensorFixedSize::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 77 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::coeff(Index firstIndex,IndexTypes...otherIndices) const
```

Границы Ctags с фрагментами · строки 77–82

```
80 Вызывает EIGEN_STATIC_ASSERT(sizeof...(otherIndices) + 1 == NumIndices, YOU_MADE_A_PROGRAMMING_MISTAKE)
81 Возвращает coeff(array<Index, NumIndices>{{firstIndex, otherIndices...}})
```

<a id="sym-1803697"></a>

## Eigen::TensorFixedSize::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 86 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::coeff(const array<Index,NumIndices> & indices) const
```

Границы Ctags · строки 86–90

```
88 Вызывает eigen_internal_assert(checkIndexRange(indices))
89 Возвращает m_storage.data()[linearizedIndex(indices)]
```

<a id="sym-1803698"></a>

## Eigen::TensorFixedSize::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 93 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::coeff(Index index) const
```

Границы Ctags · строки 93–97

```
95 Вызывает eigen_internal_assert(index >= 0 && index < size())
96 Возвращает m_storage.data()[index]
```

<a id="sym-1803699"></a>

## Eigen::TensorFixedSize::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 100 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::coeff() const
```

Границы Ctags · строки 100–104

```
102 Вызывает EIGEN_STATIC_ASSERT(NumIndices == 0, YOU_MADE_A_PROGRAMMING_MISTAKE)
103 Возвращает m_storage.data()[0]
```

<a id="sym-1803700"></a>

## Eigen::TensorFixedSize::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 109 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::coeffRef(Index firstIndex,IndexTypes...otherIndices)
```

Границы Ctags с фрагментами · строки 109–114

```
112 Вызывает EIGEN_STATIC_ASSERT(sizeof...(otherIndices) + 1 == NumIndices, YOU_MADE_A_PROGRAMMING_MISTAKE)
113 Возвращает coeffRef(array<Index, NumIndices>{{firstIndex, otherIndices...}})
```

<a id="sym-1803701"></a>

## Eigen::TensorFixedSize::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 118 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::coeffRef(const array<Index,NumIndices> & indices)
```

Границы Ctags · строки 118–122

```
120 Вызывает eigen_internal_assert(checkIndexRange(indices))
121 Возвращает m_storage.data()[linearizedIndex(indices)]
```

<a id="sym-1803702"></a>

## Eigen::TensorFixedSize::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 125 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::coeffRef(Index index)
```

Границы Ctags · строки 125–129

```
127 Вызывает eigen_internal_assert(index >= 0 && index < size())
128 Возвращает m_storage.data()[index]
```

<a id="sym-1803703"></a>

## Eigen::TensorFixedSize::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 132 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::coeffRef()
```

Границы Ctags · строки 132–136

```
134 Вызывает EIGEN_STATIC_ASSERT(NumIndices == 0, YOU_MADE_A_PROGRAMMING_MISTAKE)
135 Возвращает m_storage.data()[0]
```

<a id="sym-1803704"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 140 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::operator ()(Index firstIndex,IndexTypes...otherIndices) const
```

Границы Ctags с фрагментами · строки 140–145

```
143 Вызывает EIGEN_STATIC_ASSERT(sizeof...(otherIndices) + 1 == NumIndices, YOU_MADE_A_PROGRAMMING_MISTAKE)
144 Возвращает this->operator()(array<Index, NumIndices>{{firstIndex, otherIndices...}})
```

<a id="sym-1803705"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 148 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::operator ()(Index i0,Index i1) const
```

Границы Ctags · строки 148–157

```
150 Если (Options&RowMajor)
151   Объявляет — const Index index = i1 + i0 * m_storage.dimensions()[1];
152   Возвращает m_storage.data()[index]
153 Иначе
154   Объявляет — const Index index = i0 + i1 * m_storage.dimensions()[0];
155   Возвращает m_storage.data()[index]
```

<a id="sym-1803706"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 159 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::operator ()(Index i0,Index i1,Index i2) const
```

Границы Ctags · строки 159–168

```
161 Если (Options&RowMajor)
162   Объявляет — const Index index = i2 + m_storage.dimensions()[2] * (i1 + m_storage.dimensions()[1] * i0);
163   Возвращает m_storage.data()[index]
164 Иначе
165   Объявляет — const Index index = i0 + m_storage.dimensions()[0] * (i1 + m_storage.dimensions()[1] * i2);
166   Возвращает m_storage.data()[index]
```

<a id="sym-1803707"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 170 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::operator ()(Index i0,Index i1,Index i2,Index i3) const
```

Границы Ctags · строки 170–179

```
172 Если (Options&RowMajor)
173   Объявляет — const Index index = i3 + m_storage.dimensions()[3] * (i2 + m_storage.dimensions()[2] * (i1 + m_storage.dimensions()[1] * i0));
174   Возвращает m_storage.data()[index]
175 Иначе
176   Объявляет — const Index index = i0 + m_storage.dimensions()[0] * (i1 + m_storage.dimensions()[1] * (i2 + m_storage.dimensions()[2] * i3));
177   Возвращает m_storage.data()[index]
```

<a id="sym-1803708"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 181 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::operator ()(Index i0,Index i1,Index i2,Index i3,Index i4) const
```

Границы Ctags · строки 181–190

```
183 Если (Options&RowMajor)
184   Объявляет — const Index index = i4 + m_storage.dimensions()[4] * (i3 + m_storage.dimensions()[3] * (i2 + m_storage.dimensions()[2] * (i1 + m_storage.dimensions()[1] * i0)));
185   Возвращает m_storage.data()[index]
186 Иначе
187   Объявляет — const Index index = i0 + m_storage.dimensions()[0] * (i1 + m_storage.dimensions()[1] * (i2 + m_storage.dimensions()[2] * (i3 + m_storage.dimensions()[3] * i4)));
188   Возвращает m_storage.data()[index]
```

<a id="sym-1803709"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 195 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::operator ()(const array<Index,NumIndices> & indices) const
```

Границы Ctags · строки 195–199

```
197 Вызывает eigen_assert(checkIndexRange(indices))
198 Возвращает coeff(indices)
```

<a id="sym-1803710"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 202 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::operator ()(Index index) const
```

Границы Ctags · строки 202–206

```
204 Вызывает eigen_internal_assert(index >= 0 && index < size())
205 Возвращает coeff(index)
```

<a id="sym-1803711"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 209 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::operator ()() const
```

Границы Ctags · строки 209–213

```
211 Вызывает EIGEN_STATIC_ASSERT(NumIndices == 0, YOU_MADE_A_PROGRAMMING_MISTAKE)
212 Возвращает coeff()
```

<a id="sym-1803712"></a>

## Eigen::TensorFixedSize::operator []

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 216 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TensorFixedSize::operator [](Index index) const
```

Границы Ctags · строки 216–221

```
219 Вызывает EIGEN_STATIC_ASSERT(NumIndices == 1, YOU_MADE_A_PROGRAMMING_MISTAKE)
220 Возвращает coeff(index)
```

<a id="sym-1803713"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 225 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::operator ()(Index firstIndex,IndexTypes...otherIndices)
```

Границы Ctags с фрагментами · строки 225–230

```
228 Вызывает EIGEN_STATIC_ASSERT(sizeof...(otherIndices) + 1 == NumIndices, YOU_MADE_A_PROGRAMMING_MISTAKE)
229 Возвращает operator()(array<Index, NumIndices>{{firstIndex, otherIndices...}})
```

<a id="sym-1803714"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 233 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::operator ()(Index i0,Index i1)
```

Границы Ctags · строки 233–242

```
235 Если (Options&RowMajor)
236   Объявляет — const Index index = i1 + i0 * m_storage.dimensions()[1];
237   Возвращает m_storage.data()[index]
238 Иначе
239   Объявляет — const Index index = i0 + i1 * m_storage.dimensions()[0];
240   Возвращает m_storage.data()[index]
```

<a id="sym-1803715"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 244 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::operator ()(Index i0,Index i1,Index i2)
```

Границы Ctags · строки 244–253

```
246 Если (Options&RowMajor)
247   Объявляет — const Index index = i2 + m_storage.dimensions()[2] * (i1 + m_storage.dimensions()[1] * i0);
248   Возвращает m_storage.data()[index]
249 Иначе
250   Объявляет — const Index index = i0 + m_storage.dimensions()[0] * (i1 + m_storage.dimensions()[1] * i2);
251   Возвращает m_storage.data()[index]
```

<a id="sym-1803716"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 255 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::operator ()(Index i0,Index i1,Index i2,Index i3)
```

Границы Ctags · строки 255–264

```
257 Если (Options&RowMajor)
258   Объявляет — const Index index = i3 + m_storage.dimensions()[3] * (i2 + m_storage.dimensions()[2] * (i1 + m_storage.dimensions()[1] * i0));
259   Возвращает m_storage.data()[index]
260 Иначе
261   Объявляет — const Index index = i0 + m_storage.dimensions()[0] * (i1 + m_storage.dimensions()[1] * (i2 + m_storage.dimensions()[2] * i3));
262   Возвращает m_storage.data()[index]
```

<a id="sym-1803717"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 266 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::operator ()(Index i0,Index i1,Index i2,Index i3,Index i4)
```

Границы Ctags · строки 266–275

```
268 Если (Options&RowMajor)
269   Объявляет — const Index index = i4 + m_storage.dimensions()[4] * (i3 + m_storage.dimensions()[3] * (i2 + m_storage.dimensions()[2] * (i1 + m_storage.dimensions()[1] * i0)));
270   Возвращает m_storage.data()[index]
271 Иначе
272   Объявляет — const Index index = i0 + m_storage.dimensions()[0] * (i1 + m_storage.dimensions()[1] * (i2 + m_storage.dimensions()[2] * (i3 + m_storage.dimensions()[3] * i4)));
273   Возвращает m_storage.data()[index]
```

<a id="sym-1803718"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 279 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::operator ()(const array<Index,NumIndices> & indices)
```

Границы Ctags · строки 279–283

```
281 Вызывает eigen_assert(checkIndexRange(indices))
282 Возвращает coeffRef(indices)
```

<a id="sym-1803719"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 286 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::operator ()(Index index)
```

Границы Ctags · строки 286–290

```
288 Вызывает eigen_assert(index >= 0 && index < size())
289 Возвращает coeffRef(index)
```

<a id="sym-1803720"></a>

## Eigen::TensorFixedSize::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 293 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::operator ()()
```

Границы Ctags · строки 293–297

```
295 Вызывает EIGEN_STATIC_ASSERT(NumIndices == 0, YOU_MADE_A_PROGRAMMING_MISTAKE)
296 Возвращает coeffRef()
```

<a id="sym-1803721"></a>

## Eigen::TensorFixedSize::operator []

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 300 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::TensorFixedSize::operator [](Index index)
```

Границы Ctags с фрагментами · строки 300–305

```
303 Вызывает EIGEN_STATIC_ASSERT(NumIndices == 1, YOU_MADE_A_PROGRAMMING_MISTAKE)
304 Возвращает coeffRef(index)
```

<a id="sym-1803722"></a>

## Eigen::TensorFixedSize::TensorFixedSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 308 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorFixedSize::TensorFixedSize()
```

Границы Ctags · строки 308–311

```
310 Пустое тело функции.
```

<a id="sym-1803723"></a>

## Eigen::TensorFixedSize::TensorFixedSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 314 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorFixedSize::TensorFixedSize(const Self & other)
```

Границы Ctags · строки 314–317

```
316 Пустое тело функции.
```

<a id="sym-1803724"></a>

## Eigen::TensorFixedSize::TensorFixedSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 320 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorFixedSize::TensorFixedSize(Self && other)
```

Границы Ctags · строки 320–323

```
322 Пустое тело функции.
```

<a id="sym-1803725"></a>

## Eigen::TensorFixedSize::TensorFixedSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 328 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorFixedSize::TensorFixedSize(const TensorBase<OtherDerived,ReadOnlyAccessors> & other)
```

AST · строки 328–333

```
330 Операция — typedef TensorAssignOp<TensorFixedSize, const OtherDerived> Assign;
331 Объявляет — Assign assign(*this, other.derived());
332 Вызывает internal::TensorExecutor<const Assign, DefaultDevice>::run(assign, DefaultDevice())
```

<a id="sym-1803726"></a>

## Eigen::TensorFixedSize::TensorFixedSize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 336 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorFixedSize::TensorFixedSize(const TensorBase<OtherDerived,WriteAccessors> & other)
```

AST · строки 336–341

```
338 Операция — typedef TensorAssignOp<TensorFixedSize, const OtherDerived> Assign;
339 Объявляет — Assign assign(*this, other.derived());
340 Вызывает internal::TensorExecutor<const Assign, DefaultDevice>::run(assign, DefaultDevice())
```

<a id="sym-1803727"></a>

## Eigen::TensorFixedSize::checkIndexRange

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 350 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::TensorFixedSize::checkIndexRange(const array<Index,NumIndices> &) const
```

AST · строки 350–363

```
352 Объявляет — using internal::array_apply_and_reduce;
353 Объявляет — using internal::array_zip_and_reduce;
354 Объявляет — using internal::greater_equal_zero_op;
355 Объявляет — using internal::logical_and_op;
356 Объявляет — using internal::lesser_op;
358 Возвращает true
```

<a id="sym-1803728"></a>

## Eigen::TensorFixedSize::linearizedIndex

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFixedSize.h, строка 366 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorFixedSize::linearizedIndex(const array<Index,NumIndices> & indices) const
```

AST · строки 366–373

```
368 Если (Options&RowMajor)
369   Возвращает m_storage.dimensions().IndexOfRowMajor(indices)
370 Иначе
371   Возвращает m_storage.dimensions().IndexOfColMajor(indices)
```

<a id="sym-1803729"></a>

## Eigen::TensorForcedEvalOp::TensorForcedEvalOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 69 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorForcedEvalOp::TensorForcedEvalOp(const XprType & expr)
```

Границы Ctags · строки 69–70

```
70 Пустое тело функции.
```

<a id="sym-1803730"></a>

## Eigen::TensorForcedEvalOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 74 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorForcedEvalOp::expression() const
```

AST · строки 74–74

```
74 Возвращает m_xpr
```

<a id="sym-1803731"></a>

## Eigen::internal::non_integral_type_placement_new::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 84 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::non_integral_type_placement_new::operator ()(Index numValues,StorageType m_buffer)
```

AST · строки 84–89

```
86 Если (!internal::is_arithmetic<CoeffReturnType>::value)
87   Цикл — for (Index i = 0; i < numValues; ++i)
87     Операция — new (m_buffer + i) CoeffReturnType()
```

<a id="sym-1803732"></a>

## Eigen::internal::non_integral_type_placement_new::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 98 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::non_integral_type_placement_new::operator ()(Index,StorageType)
```

AST · строки 98–99

```
98 Пустое тело функции.
```

<a id="sym-1803733"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 138 · function

```
Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

AST · строки 138–141

```
139 Инициализирует — : m_impl(op.expression(), device), m_op(op.expression()), m_device(device), m_buffer(NULL)
141 Пустое тело функции.
```

<a id="sym-1803734"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 143 · function

```
EIGEN_DEVICE_FUNC const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Возвращает результат m_impl.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143–143

```
143 Возвращает m_impl.dimensions()
```

<a id="sym-1803735"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 145 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 145–161

```
146 Объявляет — const Index numValues = internal::array_prod(m_impl.dimensions());
147 Записывает в m_buffer значение m_device.get((CoeffReturnType*)m_device.allocate_temp(numValues * sizeof(CoeffReturnType)))
149 Вызывает internal::non_integral_type_placement_new<Device, CoeffReturnType>()(numValues, m_buffer)
151 Операция — typedef TensorEvalToOp< const typename internal::remove_const<ArgType>::type > EvalTo;
152 Объявляет — EvalTo evalToTmp(m_device.get(m_buffer), m_op);
154 Вызывает internal::TensorExecutor< const EvalTo, typename internal::remove_const<Device>::type, /*Vectorizable=*/internal::IsVectorizable<Device, const ArgType>::value, /*Tiling=*/internal::IsTileable<Device, const ArgType>::value>:: run(evalToTmp, m_device)
160 Возвращает true
```

<a id="sym-1803736"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 165 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType,EvalSubExprsCallback done)
```

AST · строки 165–182

```
167 Объявляет — const Index numValues = internal::array_prod(m_impl.dimensions());
168 Записывает в m_buffer значение m_device.get((CoeffReturnType*)m_device.allocate_temp( numValues * sizeof(CoeffReturnType)))
170 Операция — typedef TensorEvalToOp<const typename internal::remove_const<ArgType>::type> EvalTo;
172 Объявляет — EvalTo evalToTmp(m_device.get(m_buffer), m_op);
174 Объявляет — auto on_done = std::bind([](EvalSubExprsCallback done_) { done_(true); }, std::move(done));
176 Вызывает internal::TensorAsyncExecutor< const EvalTo, typename internal::remove_const<Device>::type, decltype(on_done), /*Vectorizable=*/internal::IsVectorizable<Device, const ArgType>::value, /*Tiling=*/internal::IsTileable<Device, const ArgType>::value>:: runAsync(evalToTmp, m_device, std::move(on_done))
```

<a id="sym-1803737"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anon807ac4560302

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 174 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anon807ac4560302(EvalSubExprsCallback done_)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — []
174 Вызывает done_(true)
```

<a id="sym-1803738"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 185 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 185–188

```
186 Вызывает m_device.deallocate_temp(m_buffer)
187 Записывает в m_buffer значение NULL
```

<a id="sym-1803739"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 190 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

Возвращает результат индексирования m_buffer значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_buffer.

AST · строки 190–193

```
192 Возвращает m_buffer[index]
```

<a id="sym-1803740"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 196 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST · строки 196–199

```
198 Возвращает internal::ploadt<PacketReturnType, LoadMode>(m_buffer + index)
```

<a id="sym-1803741"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 202 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

Возвращает результат internal::TensorBlockResourceRequirements::any без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–204

```
203 Возвращает internal::TensorBlockResourceRequirements::any()
```

<a id="sym-1803742"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 207 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 207–211

```
209 Вызывает assert(m_buffer != NULL)
210 Возвращает TensorBlock::materialize(m_buffer, m_impl.dimensions(), desc, scratch)
```

<a id="sym-1803743"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 213 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 213–215

```
214 Возвращает TensorOpCost(sizeof(CoeffReturnType), 0, 0, vectorized, PacketSize)
```

<a id="sym-1803744"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 218 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 218–218

```
218 Возвращает m_buffer
```

<a id="sym-1803745"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForcedEval.h, строка 222 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

AST · строки 222–225

```
223 Вызывает m_buffer.bind(cgh)
224 Вызывает m_impl.bind(cgh)
```

<a id="sym-1803746"></a>

## Eigen::constCast

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForwardDeclarations.h, строка 27 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T * Eigen::constCast(const T * data)
```

AST · строки 27–29

```
28 Возвращает const_cast<T*>(data)
```

<a id="sym-1803747"></a>

## Eigen::constCast

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorForwardDeclarations.h, строка 115 · function

```
EIGEN_STRONG_INLINE const Eigen::TensorSycl::internal::RangeAccess<cl::sycl::access::mode::read_write,T> & Eigen::constCast(const Eigen::TensorSycl::internal::RangeAccess<cl::sycl::access::mode::read_write,T> & data)
```

AST · строки 115–117

```
116 Возвращает data
```

<a id="sym-1803748"></a>

## Eigen::internal::scalar_mod_op::scalar_mod_op

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 22 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::scalar_mod_op::scalar_mod_op(const Scalar & divisor)
```

Границы Ctags · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1803749"></a>

## Eigen::internal::scalar_mod_op::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 23 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::scalar_mod_op::operator () (const Scalar & a) const
```

AST · строки 23–23

```
23 Возвращает a % m_divisor
```

<a id="sym-1803750"></a>

## Eigen::internal::scalar_mod2_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 36 · function

```
Eigen::internal::scalar_mod2_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_mod2_op)
```

Границы Ctags · строки 36–37

```
37 Возвращает a % b
```

<a id="sym-1803751"></a>

## Eigen::internal::scalar_fmod_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 45 · function

```
Eigen::internal::scalar_fmod_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_fmod_op)
```

Возвращает результат numext::fmod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–49

```
48 Возвращает numext::fmod(a, b)
```

<a id="sym-1803752"></a>

## Eigen::internal::SumReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 70 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::SumReducer::reduce(const T t,T * accum) const
```

AST · строки 70–73

```
71 Объявляет — internal::scalar_sum_op<T> sum_op;
72 Записывает в *accum значение sum_op(*accum, t)
```

<a id="sym-1803753"></a>

## Eigen::internal::SumReducer::reducePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 75 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::SumReducer::reducePacket(const Packet & p,Packet * accum) const
```

AST · строки 75–77

```
76 Записывает в (*accum) значение padd<Packet>(*accum, p)
```

<a id="sym-1803754"></a>

## Eigen::internal::SumReducer::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 79 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::SumReducer::initialize() const
```

AST · строки 79–82

```
80 Объявляет — internal::scalar_cast_op<int, T> conv;
81 Возвращает conv(0)
```

<a id="sym-1803755"></a>

## Eigen::internal::SumReducer::initializePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 84 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::SumReducer::initializePacket() const
```

AST · строки 84–86

```
85 Возвращает pset1<Packet>(initialize())
```

<a id="sym-1803756"></a>

## Eigen::internal::SumReducer::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 87 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::SumReducer::finalize(const T accum) const
```

AST · строки 87–89

```
88 Возвращает accum
```

<a id="sym-1803757"></a>

## Eigen::internal::SumReducer::finalizePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 91 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::SumReducer::finalizePacket(const Packet & vaccum) const
```

AST · строки 91–93

```
92 Возвращает vaccum
```

<a id="sym-1803758"></a>

## Eigen::internal::SumReducer::finalizeBoth

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 95 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::SumReducer::finalizeBoth(const T saccum,const Packet & vaccum) const
```

AST · строки 95–98

```
96 Объявляет — internal::scalar_sum_op<T> sum_op;
97 Возвращает sum_op(saccum, predux(vaccum))
```

<a id="sym-1803759"></a>

## Eigen::internal::MeanReducer::MeanReducer

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 114 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::MeanReducer::MeanReducer()
```

AST · строки 114–114

```
114 Инициализирует — : scalarCount_(0), packetCount_(0)
114 Пустое тело функции.
```

<a id="sym-1803760"></a>

## Eigen::internal::MeanReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 116 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::MeanReducer::reduce(const T t,T * accum)
```

AST · строки 116–120

```
117 Объявляет — internal::scalar_sum_op<T> sum_op;
118 Записывает в *accum значение sum_op(*accum, t)
119 Операция — scalarCount_++
```

<a id="sym-1803761"></a>

## Eigen::internal::MeanReducer::reducePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 122 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::MeanReducer::reducePacket(const Packet & p,Packet * accum)
```

AST · строки 122–125

```
123 Записывает в (*accum) значение padd<Packet>(*accum, p)
124 Операция — packetCount_++
```

<a id="sym-1803762"></a>

## Eigen::internal::MeanReducer::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 127 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MeanReducer::initialize() const
```

AST · строки 127–130

```
128 Объявляет — internal::scalar_cast_op<int, T> conv;
129 Возвращает conv(0)
```

<a id="sym-1803763"></a>

## Eigen::internal::MeanReducer::initializePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 132 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::MeanReducer::initializePacket() const
```

AST · строки 132–134

```
133 Возвращает pset1<Packet>(initialize())
```

<a id="sym-1803764"></a>

## Eigen::internal::MeanReducer::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 135 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MeanReducer::finalize(const T accum) const
```

AST · строки 135–138

```
136 Объявляет — internal::scalar_quotient_op<T> quotient_op;
137 Возвращает quotient_op(accum, T(scalarCount_))
```

<a id="sym-1803765"></a>

## Eigen::internal::MeanReducer::finalizePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 140 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::MeanReducer::finalizePacket(const Packet & vaccum) const
```

AST · строки 140–142

```
141 Возвращает pdiv(vaccum, pset1<Packet>(T(packetCount_)))
```

<a id="sym-1803766"></a>

## Eigen::internal::MeanReducer::finalizeBoth

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 144 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MeanReducer::finalizeBoth(const T saccum,const Packet & vaccum) const
```

AST · строки 144–150

```
145 Объявляет — internal::scalar_sum_op<T> sum_op;
146 Объявляет — internal::scalar_quotient_op<T> quotient_op;
147 Возвращает quotient_op( sum_op(saccum, predux(vaccum)), T(scalarCount_ + packetCount_ * unpacket_traits<Packet>::size))
```

<a id="sym-1803767"></a>

## Eigen::internal::MinMaxBottomValue::bottom_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 171 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MinMaxBottomValue::bottom_value()
```

AST · строки 171–173

```
172 Возвращает Eigen::NumTraits<T>::lowest()
```

<a id="sym-1803768"></a>

## Eigen::internal::MinMaxBottomValue::bottom_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 177 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MinMaxBottomValue::bottom_value()
```

AST · строки 177–179

```
178 Возвращает -Eigen::NumTraits<T>::infinity()
```

<a id="sym-1803769"></a>

## Eigen::internal::MinMaxBottomValue::bottom_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 183 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MinMaxBottomValue::bottom_value()
```

AST · строки 183–185

```
184 Возвращает Eigen::NumTraits<T>::highest()
```

<a id="sym-1803770"></a>

## Eigen::internal::MinMaxBottomValue::bottom_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 189 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MinMaxBottomValue::bottom_value()
```

AST · строки 189–191

```
190 Возвращает Eigen::NumTraits<T>::infinity()
```

<a id="sym-1803771"></a>

## Eigen::internal::MaxReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 197 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::MaxReducer::reduce(const T t,T * accum) const
```

AST · строки 197–200

```
198 Объявляет — scalar_max_op<T, T, NaNPropagation> op;
199 Записывает в *accum значение op(t, *accum)
```

<a id="sym-1803772"></a>

## Eigen::internal::MaxReducer::reducePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 202 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::MaxReducer::reducePacket(const Packet & p,Packet * accum) const
```

AST · строки 202–205

```
203 Объявляет — scalar_max_op<T, T, NaNPropagation> op;
204 Записывает в (*accum) значение op.packetOp(*accum, p)
```

<a id="sym-1803773"></a>

## Eigen::internal::MaxReducer::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 206 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MaxReducer::initialize() const
```

AST · строки 206–208

```
207 Возвращает MinMaxBottomValue<T, /*IsMax=*/true, Eigen::NumTraits<T>::IsInteger>::bottom_value()
```

<a id="sym-1803774"></a>

## Eigen::internal::MaxReducer::initializePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 210 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::MaxReducer::initializePacket() const
```

AST · строки 210–212

```
211 Возвращает pset1<Packet>(initialize())
```

<a id="sym-1803775"></a>

## Eigen::internal::MaxReducer::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 213 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MaxReducer::finalize(const T accum) const
```

AST · строки 213–215

```
214 Возвращает accum
```

<a id="sym-1803776"></a>

## Eigen::internal::MaxReducer::finalizePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 217 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::MaxReducer::finalizePacket(const Packet & vaccum) const
```

AST · строки 217–219

```
218 Возвращает vaccum
```

<a id="sym-1803777"></a>

## Eigen::internal::MaxReducer::finalizeBoth

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 221 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MaxReducer::finalizeBoth(const T saccum,const Packet & vaccum) const
```

AST · строки 221–224

```
222 Объявляет — scalar_max_op<T, T, NaNPropagation> op;
223 Возвращает op(saccum, op.predux(vaccum))
```

<a id="sym-1803778"></a>

## Eigen::internal::MinReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 239 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::MinReducer::reduce(const T t,T * accum) const
```

AST · строки 239–242

```
240 Объявляет — scalar_min_op<T, T, NaNPropagation> op;
241 Записывает в *accum значение op(t, *accum)
```

<a id="sym-1803779"></a>

## Eigen::internal::MinReducer::reducePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 244 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::MinReducer::reducePacket(const Packet & p,Packet * accum) const
```

AST · строки 244–247

```
245 Объявляет — scalar_min_op<T, T, NaNPropagation> op;
246 Записывает в (*accum) значение op.packetOp(*accum, p)
```

<a id="sym-1803780"></a>

## Eigen::internal::MinReducer::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 248 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MinReducer::initialize() const
```

AST · строки 248–250

```
249 Возвращает MinMaxBottomValue<T, /*IsMax=*/false, Eigen::NumTraits<T>::IsInteger>::bottom_value()
```

<a id="sym-1803781"></a>

## Eigen::internal::MinReducer::initializePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 252 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::MinReducer::initializePacket() const
```

AST · строки 252–254

```
253 Возвращает pset1<Packet>(initialize())
```

<a id="sym-1803782"></a>

## Eigen::internal::MinReducer::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 255 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MinReducer::finalize(const T accum) const
```

AST · строки 255–257

```
256 Возвращает accum
```

<a id="sym-1803783"></a>

## Eigen::internal::MinReducer::finalizePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 259 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::MinReducer::finalizePacket(const Packet & vaccum) const
```

AST · строки 259–261

```
260 Возвращает vaccum
```

<a id="sym-1803784"></a>

## Eigen::internal::MinReducer::finalizeBoth

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 263 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::MinReducer::finalizeBoth(const T saccum,const Packet & vaccum) const
```

AST · строки 263–266

```
264 Объявляет — scalar_min_op<T, T, NaNPropagation> op;
265 Возвращает op(saccum, op.predux(vaccum))
```

<a id="sym-1803785"></a>

## Eigen::internal::ProdReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 281 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ProdReducer::reduce(const T t,T * accum) const
```

AST · строки 281–284

```
282 Объявляет — internal::scalar_product_op<T> prod_op;
283 Записывает в (*accum) значение prod_op(*accum, t)
```

<a id="sym-1803786"></a>

## Eigen::internal::ProdReducer::reducePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 286 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ProdReducer::reducePacket(const Packet & p,Packet * accum) const
```

AST · строки 286–288

```
287 Записывает в (*accum) значение pmul<Packet>(*accum, p)
```

<a id="sym-1803787"></a>

## Eigen::internal::ProdReducer::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 289 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::ProdReducer::initialize() const
```

AST · строки 289–292

```
290 Объявляет — internal::scalar_cast_op<int, T> conv;
291 Возвращает conv(1)
```

<a id="sym-1803788"></a>

## Eigen::internal::ProdReducer::initializePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 294 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::ProdReducer::initializePacket() const
```

AST · строки 294–296

```
295 Возвращает pset1<Packet>(initialize())
```

<a id="sym-1803789"></a>

## Eigen::internal::ProdReducer::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 297 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::ProdReducer::finalize(const T accum) const
```

AST · строки 297–299

```
298 Возвращает accum
```

<a id="sym-1803790"></a>

## Eigen::internal::ProdReducer::finalizePacket

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 301 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::ProdReducer::finalizePacket(const Packet & vaccum) const
```

AST · строки 301–303

```
302 Возвращает vaccum
```

<a id="sym-1803791"></a>

## Eigen::internal::ProdReducer::finalizeBoth

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 305 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::ProdReducer::finalizeBoth(const T saccum,const Packet & vaccum) const
```

AST · строки 305–308

```
306 Объявляет — internal::scalar_product_op<T> prod_op;
307 Возвращает prod_op(saccum, predux_mul(vaccum))
```

<a id="sym-1803792"></a>

## Eigen::internal::AndReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 324 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::AndReducer::reduce(bool t,bool * accum) const
```

AST · строки 324–326

```
325 Записывает в *accum значение *accum && t
```

<a id="sym-1803793"></a>

## Eigen::internal::AndReducer::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 327 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::internal::AndReducer::initialize() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 327–329

```
328 Возвращает true
```

<a id="sym-1803794"></a>

## Eigen::internal::AndReducer::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 330 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::internal::AndReducer::finalize(bool accum) const
```

AST · строки 330–332

```
331 Возвращает accum
```

<a id="sym-1803795"></a>

## Eigen::internal::OrReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 347 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::OrReducer::reduce(bool t,bool * accum) const
```

AST · строки 347–349

```
348 Записывает в *accum значение *accum || t
```

<a id="sym-1803796"></a>

## Eigen::internal::OrReducer::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 350 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::internal::OrReducer::initialize() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 350–352

```
351 Возвращает false
```

<a id="sym-1803797"></a>

## Eigen::internal::OrReducer::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 353 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::internal::OrReducer::finalize(bool accum) const
```

AST · строки 353–355

```
354 Возвращает accum
```

<a id="sym-1803798"></a>

## Eigen::internal::ArgMaxTupleReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 372 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ArgMaxTupleReducer::reduce(const T t,T * accum) const
```

AST · строки 372–378

```
373 Если (t.second < accum->second)
374   Завершает вызов без значения
375 Иначе
375   Если (t.second > accum->second || accum->first > t.first )
376     Записывает в *accum значение t
```

<a id="sym-1803799"></a>

## Eigen::internal::ArgMaxTupleReducer::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 379 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::ArgMaxTupleReducer::initialize() const
```

AST · строки 379–381

```
380 Возвращает T(0, NumTraits<typename T::second_type>::lowest())
```

<a id="sym-1803800"></a>

## Eigen::internal::ArgMaxTupleReducer::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 382 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::ArgMaxTupleReducer::finalize(const T & accum) const
```

AST · строки 382–384

```
383 Возвращает accum
```

<a id="sym-1803801"></a>

## Eigen::internal::ArgMinTupleReducer::reduce

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 400 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ArgMinTupleReducer::reduce(const T & t,T * accum) const
```

AST · строки 400–406

```
401 Если (t.second > accum->second)
402   Завершает вызов без значения
403 Иначе
403   Если (t.second < accum->second || accum->first > t.first)
404     Записывает в *accum значение t
```

<a id="sym-1803802"></a>

## Eigen::internal::ArgMinTupleReducer::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 407 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::ArgMinTupleReducer::initialize() const
```

AST · строки 407–409

```
408 Возвращает T(0, NumTraits<typename T::second_type>::highest())
```

<a id="sym-1803803"></a>

## Eigen::internal::ArgMinTupleReducer::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 410 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::ArgMinTupleReducer::finalize(const T & accum) const
```

AST · строки 410–412

```
411 Возвращает accum
```

<a id="sym-1803804"></a>

## Eigen::internal::GaussianGenerator::GaussianGenerator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 431 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::GaussianGenerator::GaussianGenerator(const array<T,NumDims> & means,const array<T,NumDims> & std_devs)
```

Границы Ctags с фрагментами · строки 431–439

```
435 Объявляет — EIGEN_UNROLL_LOOP for (size_t i = 0;
436 Операция — i < NumDims
436 Фрагмент с неоднозначным синтаксисом — ++i)
437 Записывает в m_two_sigmas[i] значение std_devs[i] * std_devs[i] * 2
```

<a id="sym-1803805"></a>

## Eigen::internal::GaussianGenerator::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 441 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::GaussianGenerator::operator ()(const array<Index,NumDims> & coordinates) const
```

AST с фрагментами · строки 441–449

```
442 Объявляет — T tmp = T(0);
443 Объявляет — EIGEN_UNROLL_LOOP for (size_t i = 0;
444 Операция — i < NumDims
444 Фрагмент с неоднозначным синтаксисом — ++i)
445 Объявляет — T offset = coordinates[i] - m_means[i];
446 Обновляет tmp операцией += с offset * offset / m_two_sigmas[i]
448 Возвращает numext::exp(-tmp)
```

<a id="sym-1803806"></a>

## Eigen::internal::scalar_clamp_op::scalar_clamp_op

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 468 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::scalar_clamp_op::scalar_clamp_op(const Scalar & _min,const Scalar & _max)
```

Границы Ctags · строки 468–468

```
468 Пустое тело функции.
```

<a id="sym-1803807"></a>

## Eigen::internal::scalar_clamp_op::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 470 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::internal::scalar_clamp_op::operator ()(const Scalar & x) const
```

AST · строки 470–472

```
471 Возвращает numext::mini(numext::maxi(x, m_min), m_max)
```

<a id="sym-1803808"></a>

## Eigen::internal::scalar_clamp_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorFunctors.h, строка 475 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_clamp_op::packetOp(const Packet & x) const
```

AST · строки 475–477

```
476 Возвращает internal::pmin(internal::pmax(x, pset1<Packet>(m_min)), pset1<Packet>(m_max))
```

<a id="sym-1803809"></a>

## Eigen::TensorGeneratorOp::TensorGeneratorOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorGeneratorOp::TensorGeneratorOp(const XprType & expr,const Generator & generator)
```

Границы Ctags · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1803810"></a>

## Eigen::TensorGeneratorOp::generator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 68 · function

```
EIGEN_DEVICE_FUNC const Generator & Eigen::TensorGeneratorOp::generator() const
```

Границы Ctags · строки 68–68

```
68 Возвращает m_generator
```

<a id="sym-1803811"></a>

## Eigen::TensorGeneratorOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 72 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorGeneratorOp::expression() const
```

AST · строки 72–72

```
72 Возвращает m_xpr
```

<a id="sym-1803812"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 114 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags с фрагментами · строки 114–135

```
117 Объявляет — TensorEvaluator<ArgType, Device> argImpl(op.expression(), device);
118 Записывает в m_dimensions значение argImpl.dimensions()
120 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
121   Записывает в m_strides[0] значение 1
122   Объявляет — EIGEN_UNROLL_LOOP for (int i = 1;
123   Операция — i < NumDims
123   Фрагмент с неоднозначным синтаксисом — ++i)
124   Записывает в m_strides[i] значение m_strides[i - 1] * m_dimensions[i - 1]
125   Если (m_strides[i] != 0)
125     Записывает в m_fast_strides[i] значение IndexDivisor(m_strides[i])
127 Иначе
128   Записывает в m_strides[NumDims - 1] значение 1
129   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 2;
130   Операция — i >= 0
130   Фрагмент с неоднозначным синтаксисом — --i)
131   Записывает в m_strides[i] значение m_strides[i + 1] * m_dimensions[i + 1]
132   Если (m_strides[i] != 0)
132     Записывает в m_fast_strides[i] значение IndexDivisor(m_strides[i])
```

<a id="sym-1803813"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 137 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 137–137

```
137 Возвращает m_dimensions
```

<a id="sym-1803814"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 139 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–141

```
140 Возвращает true
```

<a id="sym-1803815"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 142 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

AST · строки 142–143

```
142 Пустое тело функции.
```

<a id="sym-1803816"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 145 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 145–150

```
147 Объявляет — array<Index, NumDims> coords;
148 Вызывает extract_coordinates(index, coords)
149 Возвращает m_generator(coords)
```

<a id="sym-1803817"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 153 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 153–165

```
155 Объявляет — const int packetSize = PacketType<CoeffReturnType, Device>::size;
156 Вызывает EIGEN_STATIC_ASSERT((packetSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
157 Вызывает eigen_assert(index+packetSize-1 < dimensions().TotalSize())
159 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[packetSize];
160 Цикл — for (int i = 0; i < packetSize; ++i)
161   Записывает в values[i] значение coeff(index+i)
163 Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
164 Возвращает rslt
```

<a id="sym-1803818"></a>

## Eigen::TensorEvaluator::getResourceRequirements

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 168 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE internal::TensorBlockResourceRequirements Eigen::TensorEvaluator::getResourceRequirements() const
```

AST · строки 168–173

```
169 Объявляет — const size_t target_size = m_device.firstLevelCacheSize();
171 Возвращает internal::TensorBlockResourceRequirements::skewed<Scalar>( target_size)
```

<a id="sym-1803819"></a>

## Eigen::TensorEvaluator::block

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 183 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorBlock Eigen::TensorEvaluator::block(TensorBlockDesc & desc,TensorBlockScratch & scratch,bool=false) const
```

AST · строки 183–256

```
185 Объявляет — static const bool is_col_major = static_cast<int>(Layout) == static_cast<int>(ColMajor);
189 Объявляет — array<Index, NumDims> coords;
190 Вызывает extract_coordinates(desc.offset(), coords)
191 Объявляет — array<Index, NumDims> initial_coords = coords;
194 Объявляет — Index offset = 0;
198 Объявляет — array<BlockIteratorState, NumDims> it;
199 Цикл — for (int i = 0; i < NumDims; ++i)
200   Объявляет — const int dim = is_col_major ? i : NumDims - 1 - i;
201   Записывает в it[i].size значение desc.dimension(dim)
202   Записывает в it[i].stride значение i == 0 ? 1 : (it[i - 1].size * it[i - 1].stride)
203   Записывает в it[i].span значение it[i].stride * (it[i].size - 1)
204   Записывает в it[i].count значение 0
206 Вызывает eigen_assert(it[0].stride == 1)
209 Объявляет — const typename TensorBlock::Storage block_storage = TensorBlock::prepareStorage(desc, scratch);
212 Объявляет — CoeffReturnType* block_buffer = block_storage.data();
214 Объявляет — static const int packet_size = PacketType<CoeffReturnType, Device>::size;
216 Объявляет — static const int inner_dim = is_col_major ? 0 : NumDims - 1;
217 Объявляет — const Index inner_dim_size = it[0].size;
218 Объявляет — const Index inner_dim_vectorized = inner_dim_size - packet_size;
220 Цикл с условием — while (it[NumDims - 1].count < it[NumDims - 1].size)
221   Объявляет — Index i = 0;
223   Цикл — for (; i <= inner_dim_vectorized; i += packet_size)
224     Цикл — for (Index j = 0; j < packet_size; ++j)
225       Объявляет — array<Index, NumDims> j_coords = coords;
226       Обновляет j_coords[inner_dim] операцией += с j
227       Записывает в *(block_buffer + offset + i + j) значение m_generator(j_coords)
229     Обновляет coords[inner_dim] операцией += с packet_size
232   Цикл — for (; i < inner_dim_size; ++i)
233     Записывает в *(block_buffer + offset + i) значение m_generator(coords)
234     Операция — coords[inner_dim]++
236   Записывает в coords[inner_dim] значение initial_coords[inner_dim]
239   Если (NumDims == 1)
239     Выходит из ближайшего цикла или switch — break;
242   Цикл — for (i = 1; i < NumDims; ++i)
243     Если (++it[i].count < it[i].size)
244       Обновляет offset операцией += с it[i].stride
245       Операция — coords[is_col_major ? i : NumDims - 1 - i]++
246       Выходит из ближайшего цикла или switch — break;
248     Если (i != NumDims - 1)
248       Записывает в it[i].count значение 0
249     Записывает в coords[is_col_major ? i : NumDims - 1 - i] значение initial_coords[is_col_major ? i : NumDims - 1 - i]
251     Обновляет offset операцией -= с it[i].span
255 Возвращает block_storage.AsTensorMaterializedBlock()
```

<a id="sym-1803820"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 259 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool) const
```

AST · строки 259–264

```
262 Возвращает TensorOpCost(0, 0, TensorOpCost::AddCost<Scalar>() + TensorOpCost::MulCost<Scalar>())
```

<a id="sym-1803821"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 266 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 266–266

```
266 Возвращает NULL
```

<a id="sym-1803822"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 270 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler &) const
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1803823"></a>

## Eigen::TensorEvaluator::extract_coordinates

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGenerator.h, строка 275 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::extract_coordinates(Index index,array<Index,NumDims> & coords) const
```

AST · строки 275–291

```
276 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
277   Цикл — for (int i = NumDims - 1; i > 0; --i)
278     Объявляет — const Index idx = index / m_fast_strides[i];
279     Обновляет index операцией -= с idx * m_strides[i]
280     Записывает в coords[i] значение idx
282   Записывает в coords[0] значение index
283 Иначе
284   Цикл — for (int i = 0; i < NumDims - 1; ++i)
285     Объявляет — const Index idx = index / m_fast_strides[i];
286     Обновляет index операцией -= с idx * m_strides[i]
287     Записывает в coords[i] значение idx
289   Записывает в coords[NumDims-1] значение index
```

<a id="sym-1803824"></a>

## Eigen::betainc

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorGlobalFunctions.h, строка 24 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const TensorCwiseTernaryOp<internal::scalar_betainc_op<typename XDerived::Scalar>,const ADerived,const BDerived,const XDerived> Eigen::betainc(const ADerived & a,const BDerived & b,const XDerived & x)
```

AST · строки 24–29

```
25 Возвращает TensorCwiseTernaryOp< internal::scalar_betainc_op<typename XDerived::Scalar>, const ADerived, const BDerived, const XDerived>( a, b, x, internal::scalar_betainc_op<typename XDerived::Scalar>())
```

<a id="sym-1803825"></a>

## Eigen::internal::TensorPrinter::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIO.h, строка 20 · function

```
void Eigen::internal::TensorPrinter::run(std::ostream & os,const Tensor & tensor)
```

AST · строки 20–30

```
21 Операция — typedef typename internal::remove_const<typename Tensor::Scalar>::type Scalar;
22 Операция — typedef typename Tensor::Index Index;
23 Объявляет — const Index total_size = internal::array_prod(tensor.dimensions());
24 Если (total_size > 0)
25   Объявляет — const Index first_dim = Eigen::internal::array_get<0>(tensor.dimensions());
26   Объявляет — static const int layout = Tensor::Layout;
27   Объявляет — Map<const Array<Scalar, Dynamic, Dynamic, layout> > matrix(const_cast<Scalar*>(tensor.data()), first_dim, total_size/first_dim);
28   Операция — os << matrix
```

<a id="sym-1803826"></a>

## Eigen::internal::TensorPrinter::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIO.h, строка 37 · function

```
void Eigen::internal::TensorPrinter::run(std::ostream & os,const Tensor & tensor)
```

AST · строки 37–45

```
38 Операция — typedef typename internal::remove_const<typename Tensor::Scalar>::type Scalar;
39 Операция — typedef typename Tensor::Index Index;
40 Объявляет — const Index total_size = internal::array_prod(tensor.dimensions());
41 Если (total_size > 0)
42   Объявляет — Map<const Array<Scalar, Dynamic, 1> > array(const_cast<Scalar*>(tensor.data()), total_size);
43   Операция — os << array
```

<a id="sym-1803827"></a>

## Eigen::internal::TensorPrinter::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIO.h, строка 52 · function

```
void Eigen::internal::TensorPrinter::run(std::ostream & os,const Tensor & tensor)
```

AST · строки 52–54

```
53 Операция — os << tensor.coeff(0)
```

<a id="sym-1803828"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIO.h, строка 59 · function

```
std::ostream & Eigen::operator <<(std::ostream & os,const TensorBase<T,ReadOnlyAccessors> & expr)
```

Границы Ctags · строки 59–75

```
60 Операция — typedef TensorEvaluator<const TensorForcedEvalOp<const T>, DefaultDevice> Evaluator;
61 Операция — typedef typename Evaluator::Dimensions Dimensions;
64 Объявляет — TensorForcedEvalOp<const T> eval = expr.eval();
65 Объявляет — Evaluator tensor(eval, DefaultDevice());
66 Вызывает tensor.evalSubExprsIfNeeded(NULL)
69 Объявляет — static const int rank = internal::array_size<Dimensions>::value;
70 Вызывает internal::TensorPrinter<Evaluator, rank>::run(os, tensor)
73 Вызывает tensor.cleanup()
74 Возвращает os
```

<a id="sym-1803829"></a>

## Eigen::internal::ImagePatchCopyOp::Run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 62 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ImagePatchCopyOp::Run(const Self & self,const Index num_coeff_to_copy,const Index dst_index,Scalar * dst_data,const Index src_index)
```

AST · строки 62–69

```
65 Объявляет — const Impl& impl = self.impl();
66 Цикл — for (Index i = 0; i < num_coeff_to_copy; ++i)
67   Записывает в dst_data[dst_index + i] значение impl.coeff(src_index + i)
```

<a id="sym-1803830"></a>

## Eigen::internal::ImagePatchCopyOp::Run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 78 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ImagePatchCopyOp::Run(const Self & self,const Index num_coeff_to_copy,const Index dst_index,Scalar * dst_data,const Index src_index)
```

AST · строки 78–92

```
81 Объявляет — const Impl& impl = self.impl();
82 Объявляет — const Index packet_size = internal::unpacket_traits<Packet>::size;
83 Объявляет — const Index vectorized_size = (num_coeff_to_copy / packet_size) * packet_size;
85 Цикл — for (Index i = 0; i < vectorized_size; i += packet_size)
86   Объявляет — Packet p = impl.template packet<Unaligned>(src_index + i);
87   Вызывает internal::pstoret<Scalar, Packet, Unaligned>(dst_data + dst_index + i, p)
89 Цикл — for (Index i = vectorized_size; i < num_coeff_to_copy; ++i)
90   Записывает в dst_data[dst_index + i] значение impl.coeff(src_index + i)
```

<a id="sym-1803831"></a>

## Eigen::internal::ImagePatchPaddingOp::Run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 100 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ImagePatchPaddingOp::Run(const Index num_coeff_to_pad,const Scalar padding_value,const Index dst_index,Scalar * dst_data)
```

AST · строки 100–114

```
103 Объявляет — const Index packet_size = internal::unpacket_traits<Packet>::size;
104 Объявляет — const Packet padded_packet = internal::pset1<Packet>(padding_value);
105 Объявляет — const Index vectorized_size = (num_coeff_to_pad / packet_size) * packet_size;
107 Цикл — for (Index i = 0; i < vectorized_size; i += packet_size)
108   Вызывает internal::pstoret<Scalar, Packet, Unaligned>(dst_data + dst_index + i, padded_packet)
111 Цикл — for (Index i = vectorized_size; i < num_coeff_to_pad; ++i)
112   Записывает в dst_data[dst_index + i] значение padding_value
```

<a id="sym-1803832"></a>

## Eigen::TensorImagePatchOp::TensorImagePatchOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 130 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorImagePatchOp::TensorImagePatchOp(const XprType & expr,DenseIndex patch_rows,DenseIndex patch_cols,DenseIndex row_strides,DenseIndex col_strides,DenseIndex in_row_strides,DenseIndex in_col_strides,DenseIndex row_inflate_strides,DenseIndex col_inflate_strides,PaddingType padding_type,Scalar padding_value)
```

Границы Ctags · строки 130–140

```
140 Пустое тело функции.
```

<a id="sym-1803833"></a>

## Eigen::TensorImagePatchOp::TensorImagePatchOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 142 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorImagePatchOp::TensorImagePatchOp(const XprType & expr,DenseIndex patch_rows,DenseIndex patch_cols,DenseIndex row_strides,DenseIndex col_strides,DenseIndex in_row_strides,DenseIndex in_col_strides,DenseIndex row_inflate_strides,DenseIndex col_inflate_strides,DenseIndex padding_top,DenseIndex padding_bottom,DenseIndex padding_left,DenseIndex padding_right,Scalar padding_value)
```

Границы Ctags · строки 142–155

```
155 Пустое тело функции.
```

<a id="sym-1803834"></a>

## Eigen::TensorImagePatchOp::patch_rows

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 159 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::patch_rows() const
```

AST · строки 159–159

```
159 Возвращает m_patch_rows
```

<a id="sym-1803835"></a>

## Eigen::TensorImagePatchOp::patch_cols

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 161 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::patch_cols() const
```

AST · строки 161–161

```
161 Возвращает m_patch_cols
```

<a id="sym-1803836"></a>

## Eigen::TensorImagePatchOp::row_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 163 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::row_strides() const
```

AST · строки 163–163

```
163 Возвращает m_row_strides
```

<a id="sym-1803837"></a>

## Eigen::TensorImagePatchOp::col_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 165 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::col_strides() const
```

AST · строки 165–165

```
165 Возвращает m_col_strides
```

<a id="sym-1803838"></a>

## Eigen::TensorImagePatchOp::in_row_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 167 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::in_row_strides() const
```

AST · строки 167–167

```
167 Возвращает m_in_row_strides
```

<a id="sym-1803839"></a>

## Eigen::TensorImagePatchOp::in_col_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 169 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::in_col_strides() const
```

AST · строки 169–169

```
169 Возвращает m_in_col_strides
```

<a id="sym-1803840"></a>

## Eigen::TensorImagePatchOp::row_inflate_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 171 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::row_inflate_strides() const
```

AST · строки 171–171

```
171 Возвращает m_row_inflate_strides
```

<a id="sym-1803841"></a>

## Eigen::TensorImagePatchOp::col_inflate_strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 173 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::col_inflate_strides() const
```

AST · строки 173–173

```
173 Возвращает m_col_inflate_strides
```

<a id="sym-1803842"></a>

## Eigen::TensorImagePatchOp::padding_explicit

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 175 · function

```
EIGEN_DEVICE_FUNC bool Eigen::TensorImagePatchOp::padding_explicit() const
```

AST · строки 175–175

```
175 Возвращает m_padding_explicit
```

<a id="sym-1803843"></a>

## Eigen::TensorImagePatchOp::padding_top

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 177 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::padding_top() const
```

AST · строки 177–177

```
177 Возвращает m_padding_top
```

<a id="sym-1803844"></a>

## Eigen::TensorImagePatchOp::padding_bottom

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 179 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::padding_bottom() const
```

AST · строки 179–179

```
179 Возвращает m_padding_bottom
```

<a id="sym-1803845"></a>

## Eigen::TensorImagePatchOp::padding_left

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 181 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::padding_left() const
```

AST · строки 181–181

```
181 Возвращает m_padding_left
```

<a id="sym-1803846"></a>

## Eigen::TensorImagePatchOp::padding_right

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 183 · function

```
EIGEN_DEVICE_FUNC DenseIndex Eigen::TensorImagePatchOp::padding_right() const
```

AST · строки 183–183

```
183 Возвращает m_padding_right
```

<a id="sym-1803847"></a>

## Eigen::TensorImagePatchOp::padding_type

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 185 · function

```
EIGEN_DEVICE_FUNC PaddingType Eigen::TensorImagePatchOp::padding_type() const
```

AST · строки 185–185

```
185 Возвращает m_padding_type
```

<a id="sym-1803848"></a>

## Eigen::TensorImagePatchOp::padding_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 187 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::TensorImagePatchOp::padding_value() const
```

AST · строки 187–187

```
187 Возвращает m_padding_value
```

<a id="sym-1803849"></a>

## Eigen::TensorImagePatchOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 191 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorImagePatchOp::expression() const
```

AST · строки 191–191

```
191 Возвращает m_xpr
```

<a id="sym-1803850"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 245 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 245–388

```
248 Вызывает EIGEN_STATIC_ASSERT((NumDims >= 4), YOU_MADE_A_PROGRAMMING_MISTAKE)
250 Записывает в m_paddingValue значение op.padding_value()
252 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
255 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
256   Записывает в m_inputDepth значение input_dims[0]
257   Записывает в m_inputRows значение input_dims[1]
258   Записывает в m_inputCols значение input_dims[2]
259 Иначе
260   Записывает в m_inputDepth значение input_dims[NumInputDims-1]
261   Записывает в m_inputRows значение input_dims[NumInputDims-2]
262   Записывает в m_inputCols значение input_dims[NumInputDims-3]
265 Записывает в m_row_strides значение op.row_strides()
266 Записывает в m_col_strides значение op.col_strides()
269 Записывает в m_in_row_strides значение op.in_row_strides()
270 Записывает в m_in_col_strides значение op.in_col_strides()
271 Записывает в m_row_inflate_strides значение op.row_inflate_strides()
272 Записывает в m_col_inflate_strides значение op.col_inflate_strides()
286 Записывает в m_input_rows_eff значение (m_inputRows - 1) * m_row_inflate_strides + 1
287 Записывает в m_input_cols_eff значение (m_inputCols - 1) * m_col_inflate_strides + 1
288 Записывает в m_patch_rows_eff значение op.patch_rows() + (op.patch_rows() - 1) * (m_in_row_strides - 1)
289 Записывает в m_patch_cols_eff значение op.patch_cols() + (op.patch_cols() - 1) * (m_in_col_strides - 1)
291 Если (op.padding_explicit())
292   Записывает в m_outputRows значение numext::ceil((m_input_rows_eff + op.padding_top() + op.padding_bottom() - m_patch_rows_eff + 1.f) / static_cast<float>(m_row_strides))
293   Записывает в m_outputCols значение numext::ceil((m_input_cols_eff + op.padding_left() + op.padding_right() - m_patch_cols_eff + 1.f) / static_cast<float>(m_col_strides))
294   Записывает в m_rowPaddingTop значение op.padding_top()
295   Записывает в m_colPaddingLeft значение op.padding_left()
296 Иначе
298   Выбор ветви — switch (op.padding_type())
299     Ветка PADDING_VALID
300       Записывает в m_outputRows значение numext::ceil((m_input_rows_eff - m_patch_rows_eff + 1.f) / static_cast<float>(m_row_strides))
301       Записывает в m_outputCols значение numext::ceil((m_input_cols_eff - m_patch_cols_eff + 1.f) / static_cast<float>(m_col_strides))
303       Записывает в m_rowPaddingTop значение numext::maxi<Index>(0, ((m_outputRows - 1) * m_row_strides + m_patch_rows_eff - m_input_rows_eff) / 2)
304       Записывает в m_colPaddingLeft значение numext::maxi<Index>(0, ((m_outputCols - 1) * m_col_strides + m_patch_cols_eff - m_input_cols_eff) / 2)
305       Выходит из ближайшего цикла или switch — break;
306     Ветка PADDING_SAME
307       Записывает в m_outputRows значение numext::ceil(m_input_rows_eff / static_cast<float>(m_row_strides))
308       Записывает в m_outputCols значение numext::ceil(m_input_cols_eff / static_cast<float>(m_col_strides))
310       Записывает в m_rowPaddingTop значение ((m_outputRows - 1) * m_row_strides + m_patch_rows_eff - m_input_rows_eff) / 2
311       Записывает в m_colPaddingLeft значение ((m_outputCols - 1) * m_col_strides + m_patch_cols_eff - m_input_cols_eff) / 2
314       Записывает в m_rowPaddingTop значение numext::maxi<Index>(0, m_rowPaddingTop)
315       Записывает в m_colPaddingLeft значение numext::maxi<Index>(0, m_colPaddingLeft)
316       Выходит из ближайшего цикла или switch — break;
317     Ветка default
318       Вызывает eigen_assert(false && "unexpected padding")
319       Записывает в m_outputCols значение 0
320       Записывает в m_outputRows значение 0
323 Вызывает eigen_assert(m_outputRows > 0)
324 Вызывает eigen_assert(m_outputCols > 0)
327 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
334   Записывает в m_dimensions[0] значение input_dims[0]
335   Записывает в m_dimensions[1] значение op.patch_rows()
336   Записывает в m_dimensions[2] значение op.patch_cols()
337   Записывает в m_dimensions[3] значение m_outputRows * m_outputCols
338   Цикл — for (int i = 4; i < NumDims; ++i)
339     Записывает в m_dimensions[i] значение input_dims[i-1]
341 Иначе
348   Записывает в m_dimensions[NumDims-1] значение input_dims[NumInputDims-1]
349   Записывает в m_dimensions[NumDims-2] значение op.patch_rows()
350   Записывает в m_dimensions[NumDims-3] значение op.patch_cols()
351   Записывает в m_dimensions[NumDims-4] значение m_outputRows * m_outputCols
352   Цикл — for (int i = NumDims-5; i >= 0; --i)
353     Записывает в m_dimensions[i] значение input_dims[i]
358 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
359   Записывает в m_colStride значение m_dimensions[1]
360   Записывает в m_patchStride значение m_colStride * m_dimensions[2] * m_dimensions[0]
361   Записывает в m_otherStride значение m_patchStride * m_dimensions[3]
362 Иначе
363   Записывает в m_colStride значение m_dimensions[NumDims-2]
364   Записывает в m_patchStride значение m_colStride * m_dimensions[NumDims-3] * m_dimensions[NumDims-1]
365   Записывает в m_otherStride значение m_patchStride * m_dimensions[NumDims-4]
369 Записывает в m_rowInputStride значение m_inputDepth
370 Записывает в m_colInputStride значение m_inputDepth * m_inputRows
371 Записывает в m_patchInputStride значение m_inputDepth * m_inputRows * m_inputCols
374 Записывает в m_fastOtherStride значение internal::TensorIntDivisor<Index>(m_otherStride)
375 Записывает в m_fastPatchStride значение internal::TensorIntDivisor<Index>(m_patchStride)
376 Записывает в m_fastColStride значение internal::TensorIntDivisor<Index>(m_colStride)
377 Записывает в m_fastInflateRowStride значение internal::TensorIntDivisor<Index>(m_row_inflate_strides)
378 Записывает в m_fastInflateColStride значение internal::TensorIntDivisor<Index>(m_col_inflate_strides)
379 Записывает в m_fastInputColsEff значение internal::TensorIntDivisor<Index>(m_input_cols_eff)
382 Записывает в m_fastOutputRows значение internal::TensorIntDivisor<Index>(m_outputRows)
383 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
384   Записывает в m_fastOutputDepth значение internal::TensorIntDivisor<Index>(m_dimensions[0])
385 Иначе
386   Записывает в m_fastOutputDepth значение internal::TensorIntDivisor<Index>(m_dimensions[NumDims-1])
```

<a id="sym-1803851"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 390 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 390–390

```
390 Возвращает m_dimensions
```

<a id="sym-1803852"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 392 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 392–395

```
393 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
394 Возвращает true
```

<a id="sym-1803853"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 399 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::evalSubExprsIfNeededAsync(EvaluatorPointerType,EvalSubExprsCallback done)
```

AST · строки 399–402

```
401 Вызывает m_impl.evalSubExprsIfNeededAsync(nullptr, [done](bool) { done(true); })
```

<a id="sym-1803854"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond37a1c0e0202

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 401 · function

```
Eigen::TensorEvaluator::evalSubExprsIfNeededAsync::__anond37a1c0e0202(bool)
```

Лямбда AST · строки 401–401

```
401 Захват лямбды — [done]
401 Вызывает done(true)
```

<a id="sym-1803855"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 405 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 405–407

```
406 Вызывает m_impl.cleanup()
```

<a id="sym-1803856"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 409 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 409–445

```
412 Объявляет — const Index patchIndex = index / m_fastPatchStride;
414 Объявляет — const Index patchOffset = (index - patchIndex * m_patchStride) / m_fastOutputDepth;
417 Объявляет — const Index otherIndex = (NumDims == 4) ? 0 : index / m_fastOtherStride;
418 Объявляет — const Index patch2DIndex = (NumDims == 4) ? patchIndex : (index - otherIndex * m_otherStride) / m_fastPatchStride;
421 Объявляет — const Index colIndex = patch2DIndex / m_fastOutputRows;
422 Объявляет — const Index colOffset = patchOffset / m_fastColStride;
423 Объявляет — const Index inputCol = colIndex * m_col_strides + colOffset * m_in_col_strides - m_colPaddingLeft;
424 Объявляет — const Index origInputCol = (m_col_inflate_strides == 1) ? inputCol : ((inputCol >= 0) ? (inputCol / m_fastInflateColStride) : 0);
425 Если (inputCol < 0 || inputCol >= m_input_cols_eff || ((m_col_inflate_strides != 1) && (inputCol != origInputCol * m_col_inflate_strides)))
427   Возвращает Scalar(m_paddingValue)
431 Объявляет — const Index rowIndex = patch2DIndex - colIndex * m_outputRows;
432 Объявляет — const Index rowOffset = patchOffset - colOffset * m_colStride;
433 Объявляет — const Index inputRow = rowIndex * m_row_strides + rowOffset * m_in_row_strides - m_rowPaddingTop;
434 Объявляет — const Index origInputRow = (m_row_inflate_strides == 1) ? inputRow : ((inputRow >= 0) ? (inputRow / m_fastInflateRowStride) : 0);
435 Если (inputRow < 0 || inputRow >= m_input_rows_eff || ((m_row_inflate_strides != 1) && (inputRow != origInputRow * m_row_inflate_strides)))
437   Возвращает Scalar(m_paddingValue)
440 Объявляет — const int depth_index = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - 1;
441 Объявляет — const Index depth = index - (index / m_fastOutputDepth) * m_dimensions[depth_index];
443 Объявляет — const Index inputIndex = depth + origInputRow * m_rowInputStride + origInputCol * m_colInputStride + otherIndex * m_patchInputStride;
444 Возвращает m_impl.coeff(inputIndex)
```

<a id="sym-1803857"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 448 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 448–504

```
450 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
451 Вызывает eigen_assert(index+PacketSize-1 < dimensions().TotalSize())
453 Если (m_in_row_strides != 1 || m_in_col_strides != 1 || m_row_inflate_strides != 1 || m_col_inflate_strides != 1)
454   Возвращает packetWithPossibleZero(index)
457 Объявляет — const Index indices[2] = {index, index + PacketSize - 1};
458 Объявляет — const Index patchIndex = indices[0] / m_fastPatchStride;
459 Если (patchIndex != indices[1] / m_fastPatchStride)
460   Возвращает packetWithPossibleZero(index)
462 Объявляет — const Index otherIndex = (NumDims == 4) ? 0 : indices[0] / m_fastOtherStride;
463 Вызывает eigen_assert(otherIndex == indices[1] / m_fastOtherStride)
466 Объявляет — const Index patchOffsets[2] = {(indices[0] - patchIndex * m_patchStride) / m_fastOutputDepth, (indices[1] - patchIndex * m_patchStride) / m_fastOutputDepth};
469 Объявляет — const Index patch2DIndex = (NumDims == 4) ? patchIndex : (indices[0] - otherIndex * m_otherStride) / m_fastPatchStride;
470 Вызывает eigen_assert(patch2DIndex == (indices[1] - otherIndex * m_otherStride) / m_fastPatchStride)
472 Объявляет — const Index colIndex = patch2DIndex / m_fastOutputRows;
473 Объявляет — const Index colOffsets[2] = {patchOffsets[0] / m_fastColStride, patchOffsets[1] / m_fastColStride};
476 Объявляет — const Index inputCols[2] = {colIndex * m_col_strides + colOffsets[0] - m_colPaddingLeft, colIndex * m_col_strides + colOffsets[1] - m_colPaddingLeft};
478 Если (inputCols[1] < 0 || inputCols[0] >= m_inputCols)
479   Возвращает internal::pset1<PacketReturnType>(Scalar(m_paddingValue))
482 Если (inputCols[0] == inputCols[1])
483   Объявляет — const Index rowIndex = patch2DIndex - colIndex * m_outputRows;
484   Объявляет — const Index rowOffsets[2] = {patchOffsets[0] - colOffsets[0]*m_colStride, patchOffsets[1] - colOffsets[1]*m_colStride};
485   Вызывает eigen_assert(rowOffsets[0] <= rowOffsets[1])
487   Объявляет — const Index inputRows[2] = {rowIndex * m_row_strides + rowOffsets[0] - m_rowPaddingTop, rowIndex * m_row_strides + rowOffsets[1] - m_rowPaddingTop};
490   Если (inputRows[1] < 0 || inputRows[0] >= m_inputRows)
491     Возвращает internal::pset1<PacketReturnType>(Scalar(m_paddingValue))
494   Если (inputRows[0] >= 0 && inputRows[1] < m_inputRows)
496     Объявляет — const int depth_index = static_cast<int>(Layout) == static_cast<int>(ColMajor) ? 0 : NumDims - 1;
497     Объявляет — const Index depth = index - (index / m_fastOutputDepth) * m_dimensions[depth_index];
498     Объявляет — const Index inputIndex = depth + inputRows[0] * m_rowInputStride + inputCols[0] * m_colInputStride + otherIndex * m_patchInputStride;
499     Возвращает m_impl.template packet<Unaligned>(inputIndex)
503 Возвращает packetWithPossibleZero(index)
```

<a id="sym-1803858"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 506 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 506–506

```
506 Возвращает NULL
```

<a id="sym-1803859"></a>

## Eigen::TensorEvaluator::impl

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 508 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const TensorEvaluator<ArgType,Device> & Eigen::TensorEvaluator::impl() const
```

Границы Ctags · строки 508–508

```
508 Возвращает m_impl
```

<a id="sym-1803860"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 512 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 512–514

```
513 Вызывает m_impl.bind(cgh)
```

<a id="sym-1803861"></a>

## Eigen::TensorEvaluator::rowPaddingTop

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 517 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::rowPaddingTop() const
```

AST · строки 517–517

```
517 Возвращает m_rowPaddingTop
```

<a id="sym-1803862"></a>

## Eigen::TensorEvaluator::colPaddingLeft

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 518 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::colPaddingLeft() const
```

AST · строки 518–518

```
518 Возвращает m_colPaddingLeft
```

<a id="sym-1803863"></a>

## Eigen::TensorEvaluator::outputRows

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 519 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::outputRows() const
```

AST · строки 519–519

```
519 Возвращает m_outputRows
```

<a id="sym-1803864"></a>

## Eigen::TensorEvaluator::outputCols

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 520 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::outputCols() const
```

AST · строки 520–520

```
520 Возвращает m_outputCols
```

<a id="sym-1803865"></a>

## Eigen::TensorEvaluator::userRowStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 521 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::userRowStride() const
```

AST · строки 521–521

```
521 Возвращает m_row_strides
```

<a id="sym-1803866"></a>

## Eigen::TensorEvaluator::userColStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 522 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::userColStride() const
```

AST · строки 522–522

```
522 Возвращает m_col_strides
```

<a id="sym-1803867"></a>

## Eigen::TensorEvaluator::userInRowStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 523 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::userInRowStride() const
```

AST · строки 523–523

```
523 Возвращает m_in_row_strides
```

<a id="sym-1803868"></a>

## Eigen::TensorEvaluator::userInColStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 524 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::userInColStride() const
```

AST · строки 524–524

```
524 Возвращает m_in_col_strides
```

<a id="sym-1803869"></a>

## Eigen::TensorEvaluator::rowInflateStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 525 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::rowInflateStride() const
```

AST · строки 525–525

```
525 Возвращает m_row_inflate_strides
```

<a id="sym-1803870"></a>

## Eigen::TensorEvaluator::colInflateStride

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 526 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TensorEvaluator::colInflateStride() const
```

AST · строки 526–526

```
526 Возвращает m_col_inflate_strides
```

<a id="sym-1803871"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 529 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 529–538

```
533 Объявляет — const double compute_cost = 3 * TensorOpCost::DivCost<Index>() + 6 * TensorOpCost::MulCost<Index>() + 8 * TensorOpCost::MulCost<Index>();
536 Возвращает m_impl.costPerCoeff(vectorized) + TensorOpCost(0, 0, compute_cost, vectorized, PacketSize)
```

<a id="sym-1803872"></a>

## Eigen::TensorEvaluator::packetWithPossibleZero

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorImagePatch.h, строка 541 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packetWithPossibleZero(Index index) const
```

AST с фрагментами · строки 541–550

```
543 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
544 Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
545 Операция — i < PacketSize
545 Фрагмент с неоднозначным синтаксисом — ++i)
546 Записывает в values[i] значение coeff(index+i)
548 Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
549 Возвращает rslt
```

<a id="sym-1803873"></a>

## Eigen::type2index::operator Index

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 43 · function

```
EIGEN_DEVICE_FUNC  Eigen::type2index::operator Index() const
```

Границы Ctags · строки 43–43

```
43 Возвращает n
```

<a id="sym-1803874"></a>

## Eigen::type2index::set

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 44 · function

```
EIGEN_DEVICE_FUNC void Eigen::type2index::set(Index val)
```

Передаёт управление eigen_assert с аргументами val == n. Сам вызов записан как отдельная инструкция.

AST · строки 44–46

```
45 Вызывает eigen_assert(val == n)
```

<a id="sym-1803875"></a>

## Eigen::type2indexpair::operator IndexPair<Index>

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 56 · function

```
EIGEN_DEVICE_FUNC Eigen::type2indexpair::operator IndexPair<Index>() const
```

Границы Ctags · строки 56–58

```
57 Возвращает IndexPair<Index>(f, s)
```

<a id="sym-1803876"></a>

## Eigen::type2indexpair::set

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 60 · function

```
EIGEN_DEVICE_FUNC void Eigen::type2indexpair::set(const IndexPair<Index> & val)
```

AST · строки 60–63

```
61 Вызывает eigen_assert(val.first == f)
62 Вызывает eigen_assert(val.second == s)
```

<a id="sym-1803877"></a>

## Eigen::NumTraits::epsilon

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 78 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Real Eigen::NumTraits::epsilon()
```

AST · строки 78–78

```
78 Возвращает 0
```

<a id="sym-1803878"></a>

## Eigen::NumTraits::dummy_precision

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 79 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Real Eigen::NumTraits::dummy_precision()
```

AST · строки 79–79

```
79 Возвращает 0
```

<a id="sym-1803879"></a>

## Eigen::NumTraits::highest

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Real Eigen::NumTraits::highest()
```

AST · строки 80–80

```
80 Возвращает n
```

<a id="sym-1803880"></a>

## Eigen::NumTraits::lowest

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 81 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Real Eigen::NumTraits::lowest()
```

AST · строки 81–81

```
81 Возвращает n
```

<a id="sym-1803881"></a>

## Eigen::internal::update_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 86 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::update_value(T & val,Index new_val)
```

AST · строки 86–88

```
87 Записывает в val значение internal::convert_index<T>(new_val)
```

<a id="sym-1803882"></a>

## Eigen::internal::update_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 90 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::update_value(type2index<n> & val,Index new_val)
```

Передаёт управление val.set с аргументами new_val. Сам вызов записан как отдельная инструкция.

AST · строки 90–92

```
91 Вызывает val.set(new_val)
```

<a id="sym-1803883"></a>

## Eigen::internal::update_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 95 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::update_value(T & val,IndexPair<Index> new_val)
```

Выполняет присваивание val из new_val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–97

```
96 Записывает в val значение new_val
```

<a id="sym-1803884"></a>

## Eigen::internal::update_value

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 99 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::update_value(type2indexpair<f,s> & val,IndexPair<Index> new_val)
```

Передаёт управление val.set с аргументами new_val. Сам вызов записан как отдельная инструкция.

AST · строки 99–101

```
100 Вызывает val.set(new_val)
```

<a id="sym-1803885"></a>

## Eigen::internal::IndexTuple::IndexTuple

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 149 · function

```
EIGEN_DEVICE_FUNC  Eigen::internal::IndexTuple::IndexTuple()
```

Границы Ctags · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1803886"></a>

## Eigen::internal::IndexTuple::IndexTuple

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 150 · function

```
EIGEN_DEVICE_FUNC  Eigen::internal::IndexTuple::IndexTuple(const T & v,const O...o)
```

Границы Ctags · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1803887"></a>

## Eigen::internal::IndexTuple::IndexTuple

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 161 · function

```
EIGEN_DEVICE_FUNC  Eigen::internal::IndexTuple::IndexTuple()
```

Границы Ctags · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1803888"></a>

## Eigen::internal::IndexTuple::IndexTuple

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 162 · function

```
EIGEN_DEVICE_FUNC  Eigen::internal::IndexTuple::IndexTuple(const T & v)
```

Границы Ctags · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1803889"></a>

## Eigen::internal::IndexTupleExtractor::get_val

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 178 · function

```
EIGEN_DEVICE_FUNC ValType & Eigen::internal::IndexTupleExtractor::get_val(IndexTuple<T,O...> & val)
```

Границы Ctags · строки 178–180

```
179 Возвращает IndexTupleExtractor<N-1, O...>::get_val(val.others)
```

<a id="sym-1803890"></a>

## Eigen::internal::IndexTupleExtractor::get_val

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 182 · function

```
EIGEN_DEVICE_FUNC const ValType & Eigen::internal::IndexTupleExtractor::get_val(const IndexTuple<T,O...> & val)
```

Границы Ctags · строки 182–184

```
183 Возвращает IndexTupleExtractor<N-1, O...>::get_val(val.others)
```

<a id="sym-1803891"></a>

## Eigen::internal::IndexTupleExtractor::set_val

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 186 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::IndexTupleExtractor::set_val(IndexTuple<T,O...> & val,V & new_val)
```

AST · строки 186–188

```
187 Вызывает IndexTupleExtractor<N-1, O...>::set_val(val.others, new_val)
```

<a id="sym-1803892"></a>

## Eigen::internal::IndexTupleExtractor::get_val

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 197 · function

```
EIGEN_DEVICE_FUNC ValType & Eigen::internal::IndexTupleExtractor::get_val(IndexTuple<T,O...> & val)
```

Границы Ctags · строки 197–199

```
198 Возвращает val.head
```

<a id="sym-1803893"></a>

## Eigen::internal::IndexTupleExtractor::get_val

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 200 · function

```
EIGEN_DEVICE_FUNC const ValType & Eigen::internal::IndexTupleExtractor::get_val(const IndexTuple<T,O...> & val)
```

Границы Ctags · строки 200–202

```
201 Возвращает val.head
```

<a id="sym-1803894"></a>

## Eigen::internal::IndexTupleExtractor::set_val

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 204 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::IndexTupleExtractor::set_val(IndexTuple<T,O...> & val,V & new_val)
```

Выполняет присваивание val.head из new_val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–206

```
205 Записывает в val.head значение new_val
```

<a id="sym-1803895"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 212 · function

```
EIGEN_DEVICE_FUNC typename IndexTupleExtractor<N,T,O...>::ValType & Eigen::internal::array_get(IndexTuple<T,O...> & tuple)
```

Границы Ctags · строки 212–214

```
213 Возвращает IndexTupleExtractor<N, T, O...>::get_val(tuple)
```

<a id="sym-1803896"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 216 · function

```
EIGEN_DEVICE_FUNC const typename IndexTupleExtractor<N,T,O...>::ValType & Eigen::internal::array_get(const IndexTuple<T,O...> & tuple)
```

Границы Ctags · строки 216–218

```
217 Возвращает IndexTupleExtractor<N, T, O...>::get_val(tuple)
```

<a id="sym-1803897"></a>

## Eigen::internal::tuple_coeff::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 234 · function

```
EIGEN_DEVICE_FUNC ValueT Eigen::internal::tuple_coeff::get(const Index i,const IndexTuple<T...> & t)
```

AST · строки 234–237

```
236 Возвращает (i == Idx ? array_get<Idx>(t) : tuple_coeff<Idx-1, ValueT>::get(i, t))
```

<a id="sym-1803898"></a>

## Eigen::internal::tuple_coeff::set

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 239 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::tuple_coeff::set(const Index i,IndexTuple<T...> & t,const ValueT & value)
```

AST · строки 239–245

```
240 Если (i == Idx)
241   Вызывает update_value(array_get<Idx>(t), value)
242 Иначе
243   Вызывает tuple_coeff<Idx-1, ValueT>::set(i, t, value)
```

<a id="sym-1803899"></a>

## Eigen::internal::tuple_coeff::value_known_statically

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 248 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::tuple_coeff::value_known_statically(const Index i,const IndexTuple<T...> & t)
```

AST · строки 248–251

```
249 Возвращает ((i == Idx) & is_compile_time_constant<typename IndexTupleExtractor<Idx, T...>::ValType>::value) || tuple_coeff<Idx-1, ValueT>::value_known_statically(i, t)
```

<a id="sym-1803900"></a>

## Eigen::internal::tuple_coeff::values_up_to_known_statically

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 254 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::tuple_coeff::values_up_to_known_statically(const IndexTuple<T...> & t)
```

AST · строки 254–257

```
255 Возвращает is_compile_time_constant<typename IndexTupleExtractor<Idx, T...>::ValType>::value && tuple_coeff<Idx-1, ValueT>::values_up_to_known_statically(t)
```

<a id="sym-1803901"></a>

## Eigen::internal::tuple_coeff::values_up_to_statically_known_to_increase

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 260 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::tuple_coeff::values_up_to_statically_known_to_increase(const IndexTuple<T...> & t)
```

AST · строки 260–265

```
261 Возвращает is_compile_time_constant<typename IndexTupleExtractor<Idx, T...>::ValType>::value && is_compile_time_constant<typename IndexTupleExtractor<Idx, T...>::ValType>::value && array_get<Idx>(t) > array_get<Idx-1>(t) && tuple_coeff<Idx-1, ValueT>::values_up_to_statically_known_to_increase(t)
```

<a id="sym-1803902"></a>

## Eigen::internal::tuple_coeff::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 271 · function

```
EIGEN_DEVICE_FUNC ValueT Eigen::internal::tuple_coeff::get(const Index,const IndexTuple<T...> & t)
```

AST · строки 271–274

```
273 Возвращает array_get<0>(t)/* * (i == 0)*/
```

<a id="sym-1803903"></a>

## Eigen::internal::tuple_coeff::set

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 276 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::tuple_coeff::set(const Index i,IndexTuple<T...> & t,const ValueT value)
```

AST · строки 276–279

```
277 Вызывает eigen_assert (i == 0)
278 Вызывает update_value(array_get<0>(t), value)
```

<a id="sym-1803904"></a>

## Eigen::internal::tuple_coeff::value_known_statically

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 281 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::tuple_coeff::value_known_statically(const Index i,const IndexTuple<T...> &)
```

AST · строки 281–283

```
282 Возвращает is_compile_time_constant<typename IndexTupleExtractor<0, T...>::ValType>::value && (i == 0)
```

<a id="sym-1803905"></a>

## Eigen::internal::tuple_coeff::values_up_to_known_statically

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 286 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::tuple_coeff::values_up_to_known_statically(const IndexTuple<T...> &)
```

AST · строки 286–288

```
287 Возвращает is_compile_time_constant<typename IndexTupleExtractor<0, T...>::ValType>::value
```

<a id="sym-1803906"></a>

## Eigen::internal::tuple_coeff::values_up_to_statically_known_to_increase

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 291 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::tuple_coeff::values_up_to_statically_known_to_increase(const IndexTuple<T...> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 291–293

```
292 Возвращает true
```

<a id="sym-1803907"></a>

## Eigen::IndexList::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 301 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Index Eigen::IndexList::operator [] (const Index i) const
```

AST · строки 301–303

```
302 Возвращает internal::tuple_coeff<internal::array_size<internal::IndexTuple<FirstType, OtherTypes...> >::value-1, Index>::get(i, *this)
```

<a id="sym-1803908"></a>

## Eigen::IndexList::get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 304 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Index Eigen::IndexList::get(const Index i) const
```

AST · строки 304–306

```
305 Возвращает internal::tuple_coeff<internal::array_size<internal::IndexTuple<FirstType, OtherTypes...> >::value-1, Index>::get(i, *this)
```

<a id="sym-1803909"></a>

## Eigen::IndexList::set

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 307 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC void Eigen::IndexList::set(const Index i,const Index value)
```

AST · строки 307–309

```
308 Возвращает internal::tuple_coeff<internal::array_size<internal::IndexTuple<FirstType, OtherTypes...> >::value-1, Index>::set(i, *this, value)
```

<a id="sym-1803910"></a>

## Eigen::IndexList::IndexList

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 311 · function

```
EIGEN_DEVICE_FUNC  Eigen::IndexList::IndexList(const internal::IndexTuple<FirstType,OtherTypes...> & other)
```

Границы Ctags · строки 311–311

```
311 Пустое тело функции.
```

<a id="sym-1803911"></a>

## Eigen::IndexList::IndexList

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 312 · function

```
EIGEN_DEVICE_FUNC  Eigen::IndexList::IndexList(FirstType & first,OtherTypes...other)
```

Границы Ctags · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-1803912"></a>

## Eigen::IndexList::IndexList

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 313 · function

```
EIGEN_DEVICE_FUNC  Eigen::IndexList::IndexList()
```

Границы Ctags · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-1803913"></a>

## Eigen::IndexList::value_known_statically

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 315 · function

```
EIGEN_DEVICE_FUNC bool Eigen::IndexList::value_known_statically(const Index i) const
```

AST · строки 315–317

```
316 Возвращает internal::tuple_coeff<internal::array_size<internal::IndexTuple<FirstType, OtherTypes...> >::value-1, Index>::value_known_statically(i, *this)
```

<a id="sym-1803914"></a>

## Eigen::IndexList::all_values_known_statically

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 318 · function

```
EIGEN_DEVICE_FUNC bool Eigen::IndexList::all_values_known_statically() const
```

AST · строки 318–320

```
319 Возвращает internal::tuple_coeff<internal::array_size<internal::IndexTuple<FirstType, OtherTypes...> >::value-1, Index>::values_up_to_known_statically(*this)
```

<a id="sym-1803915"></a>

## Eigen::IndexList::values_statically_known_to_increase

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 322 · function

```
EIGEN_DEVICE_FUNC bool Eigen::IndexList::values_statically_known_to_increase() const
```

AST · строки 322–324

```
323 Возвращает internal::tuple_coeff<internal::array_size<internal::IndexTuple<FirstType, OtherTypes...> >::value-1, Index>::values_up_to_statically_known_to_increase(*this)
```

<a id="sym-1803916"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 328 · function

```
std::ostream & Eigen::operator <<(std::ostream & os,const IndexList<FirstType,OtherTypes...> & dims)
```

Границы Ctags · строки 328–337

```
330 Операция — os << "["
331 Цикл — for (size_t i = 0; i < 1 + sizeof...(OtherTypes); ++i)
332   Если (i > 0)
332     Операция — os << ", "
333   Операция — os << dims[i]
335 Операция — os << "]"
336 Возвращает os
```

<a id="sym-1803917"></a>

## Eigen::make_index_list

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 340 · function

```
IndexList<FirstType,OtherTypes...> Eigen::make_index_list(FirstType val1,OtherTypes...other_vals)
```

AST · строки 340–342

```
341 Возвращает IndexList<FirstType, OtherTypes...>(val1, other_vals...)
```

<a id="sym-1803918"></a>

## Eigen::IndexPairList::operator [] 

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 347 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC IndexPair<Index> Eigen::IndexPairList::operator [] (const Index i) const
```

AST · строки 347–349

```
348 Возвращает internal::tuple_coeff<internal::array_size<internal::IndexTuple<FirstType, OtherTypes...> >::value-1, IndexPair<Index>>::get(i, *this)
```

<a id="sym-1803919"></a>

## Eigen::IndexPairList::set

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 350 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC void Eigen::IndexPairList::set(const Index i,const IndexPair<Index> value)
```

AST · строки 350–352

```
351 Возвращает internal::tuple_coeff<internal::array_size<internal::IndexTuple<FirstType, OtherTypes...>>::value-1, IndexPair<Index> >::set(i, *this, value)
```

<a id="sym-1803920"></a>

## Eigen::IndexPairList::IndexPairList

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 354 · function

```
EIGEN_DEVICE_FUNC  Eigen::IndexPairList::IndexPairList(const internal::IndexTuple<FirstType,OtherTypes...> & other)
```

Границы Ctags · строки 354–354

```
354 Пустое тело функции.
```

<a id="sym-1803921"></a>

## Eigen::IndexPairList::IndexPairList

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 355 · function

```
EIGEN_DEVICE_FUNC  Eigen::IndexPairList::IndexPairList()
```

Границы Ctags · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-1803922"></a>

## Eigen::IndexPairList::value_known_statically

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 357 · function

```
EIGEN_DEVICE_FUNC bool Eigen::IndexPairList::value_known_statically(const Index i) const
```

AST · строки 357–359

```
358 Возвращает internal::tuple_coeff<internal::array_size<internal::IndexTuple<FirstType, OtherTypes...> >::value-1, Index>::value_known_statically(i, *this)
```

<a id="sym-1803923"></a>

## Eigen::internal::array_prod

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 365 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::array_prod(const IndexList<FirstType,OtherTypes...> & sizes)
```

AST с фрагментами · строки 365–372

```
366 Объявляет — Index result = 1;
367 Объявляет — EIGEN_UNROLL_LOOP for (size_t i = 0;
368 Операция — i < array_size<IndexList<FirstType, OtherTypes...> >::value
368 Фрагмент с неоднозначным синтаксисом — ++i)
369 Обновляет result операцией *= с sizes[i]
371 Возвращает result
```

<a id="sym-1803924"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 388 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::array_get(IndexList<FirstType,OtherTypes...> & a)
```

AST · строки 388–390

```
389 Возвращает IndexTupleExtractor<N, FirstType, OtherTypes...>::get_val(a)
```

<a id="sym-1803925"></a>

## Eigen::internal::array_get

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 391 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::array_get(const IndexList<FirstType,OtherTypes...> & a)
```

AST · строки 391–393

```
392 Возвращает IndexTupleExtractor<N, FirstType, OtherTypes...>::get_val(a)
```

<a id="sym-1803926"></a>

## Eigen::internal::index_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 397 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_known_statically_impl::run(const Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 397–399

```
398 Возвращает false
```

<a id="sym-1803927"></a>

## Eigen::internal::index_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 404 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_known_statically_impl::run(const Index i)
```

AST · строки 404–406

```
405 Возвращает IndexList<FirstType, OtherTypes...>().value_known_statically(i)
```

<a id="sym-1803928"></a>

## Eigen::internal::index_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 411 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_known_statically_impl::run(const Index i)
```

AST · строки 411–413

```
412 Возвращает IndexList<FirstType, OtherTypes...>().value_known_statically(i)
```

<a id="sym-1803929"></a>

## Eigen::internal::all_indices_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 419 · function

```
bool Eigen::internal::all_indices_known_statically_impl::run()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 419–421

```
420 Возвращает false
```

<a id="sym-1803930"></a>

## Eigen::internal::all_indices_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 426 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::all_indices_known_statically_impl::run()
```

AST · строки 426–428

```
427 Возвращает IndexList<FirstType, OtherTypes...>().all_values_known_statically()
```

<a id="sym-1803931"></a>

## Eigen::internal::all_indices_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 433 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::all_indices_known_statically_impl::run()
```

AST · строки 433–435

```
434 Возвращает IndexList<FirstType, OtherTypes...>().all_values_known_statically()
```

<a id="sym-1803932"></a>

## Eigen::internal::indices_statically_known_to_increase_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 441 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::indices_statically_known_to_increase_impl::run()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 441–443

```
442 Возвращает false
```

<a id="sym-1803933"></a>

## Eigen::internal::indices_statically_known_to_increase_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 448 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::indices_statically_known_to_increase_impl::run()
```

AST · строки 448–450

```
449 Возвращает Eigen::IndexList<FirstType, OtherTypes...>().values_statically_known_to_increase()
```

<a id="sym-1803934"></a>

## Eigen::internal::indices_statically_known_to_increase_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 455 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::indices_statically_known_to_increase_impl::run()
```

AST · строки 455–457

```
456 Возвращает Eigen::IndexList<FirstType, OtherTypes...>().values_statically_known_to_increase()
```

<a id="sym-1803935"></a>

## Eigen::internal::index_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 463 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_eq_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 463–465

```
464 Возвращает false
```

<a id="sym-1803936"></a>

## Eigen::internal::index_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 470 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_eq_impl::run(const Index i,const Index value)
```

AST · строки 470–473

```
471 Возвращает IndexList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexList<FirstType, OtherTypes...>().get(i) == value)
```

<a id="sym-1803937"></a>

## Eigen::internal::index_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 478 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_eq_impl::run(const Index i,const Index value)
```

AST · строки 478–481

```
479 Возвращает IndexList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexList<FirstType, OtherTypes...>().get(i) == value)
```

<a id="sym-1803938"></a>

## Eigen::internal::index_statically_ne_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 487 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_ne_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 487–489

```
488 Возвращает false
```

<a id="sym-1803939"></a>

## Eigen::internal::index_statically_ne_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 494 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_ne_impl::run(const Index i,const Index value)
```

AST · строки 494–497

```
495 Возвращает IndexList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexList<FirstType, OtherTypes...>().get(i) != value)
```

<a id="sym-1803940"></a>

## Eigen::internal::index_statically_ne_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 502 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_ne_impl::run(const Index i,const Index value)
```

AST · строки 502–505

```
503 Возвращает IndexList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexList<FirstType, OtherTypes...>().get(i) != value)
```

<a id="sym-1803941"></a>

## Eigen::internal::index_statically_gt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 511 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_gt_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 511–513

```
512 Возвращает false
```

<a id="sym-1803942"></a>

## Eigen::internal::index_statically_gt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 518 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_gt_impl::run(const Index i,const Index value)
```

AST · строки 518–521

```
519 Возвращает IndexList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexList<FirstType, OtherTypes...>().get(i) > value)
```

<a id="sym-1803943"></a>

## Eigen::internal::index_statically_gt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 526 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_gt_impl::run(const Index i,const Index value)
```

AST · строки 526–529

```
527 Возвращает IndexList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexList<FirstType, OtherTypes...>().get(i) > value)
```

<a id="sym-1803944"></a>

## Eigen::internal::index_statically_lt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 536 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_lt_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 536–538

```
537 Возвращает false
```

<a id="sym-1803945"></a>

## Eigen::internal::index_statically_lt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 543 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_lt_impl::run(const Index i,const Index value)
```

AST · строки 543–546

```
544 Возвращает IndexList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexList<FirstType, OtherTypes...>().get(i) < value)
```

<a id="sym-1803946"></a>

## Eigen::internal::index_statically_lt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 551 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_statically_lt_impl::run(const Index i,const Index value)
```

AST · строки 551–554

```
552 Возвращает IndexList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexList<FirstType, OtherTypes...>().get(i) < value)
```

<a id="sym-1803947"></a>

## Eigen::internal::index_pair_first_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 561 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_pair_first_statically_eq_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 561–563

```
562 Возвращает false
```

<a id="sym-1803948"></a>

## Eigen::internal::index_pair_first_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 568 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_pair_first_statically_eq_impl::run(const Index i,const Index value)
```

AST с фрагментами · строки 568–571

```
569 Возвращает IndexPairList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexPairList<FirstType, OtherTypes...>().operator[](i).first == value)
```

<a id="sym-1803949"></a>

## Eigen::internal::index_pair_first_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 576 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_pair_first_statically_eq_impl::run(const Index i,const Index value)
```

AST с фрагментами · строки 576–579

```
577 Возвращает IndexPairList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexPairList<FirstType, OtherTypes...>().operator[](i).first == value)
```

<a id="sym-1803950"></a>

## Eigen::internal::index_pair_second_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 586 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_pair_second_statically_eq_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 586–588

```
587 Возвращает false
```

<a id="sym-1803951"></a>

## Eigen::internal::index_pair_second_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 593 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_pair_second_statically_eq_impl::run(const Index i,const Index value)
```

AST с фрагментами · строки 593–596

```
594 Возвращает IndexPairList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexPairList<FirstType, OtherTypes...>().operator[](i).second == value)
```

<a id="sym-1803952"></a>

## Eigen::internal::index_pair_second_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 601 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::index_pair_second_statically_eq_impl::run(const Index i,const Index value)
```

AST с фрагментами · строки 601–604

```
602 Возвращает IndexPairList<FirstType, OtherTypes...>().value_known_statically(i) & (IndexPairList<FirstType, OtherTypes...>().operator[](i).second == value)
```

<a id="sym-1803953"></a>

## Eigen::internal::index_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 618 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_known_statically_impl::run(const Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 618–620

```
619 Возвращает false
```

<a id="sym-1803954"></a>

## Eigen::internal::all_indices_known_statically_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 625 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::all_indices_known_statically_impl::run()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 625–627

```
626 Возвращает false
```

<a id="sym-1803955"></a>

## Eigen::internal::indices_statically_known_to_increase_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 632 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::indices_statically_known_to_increase_impl::run()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 632–634

```
633 Возвращает false
```

<a id="sym-1803956"></a>

## Eigen::internal::index_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 639 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_eq_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 639–641

```
640 Возвращает false
```

<a id="sym-1803957"></a>

## Eigen::internal::index_statically_ne_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 646 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_ne_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 646–648

```
647 Возвращает false
```

<a id="sym-1803958"></a>

## Eigen::internal::index_statically_gt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 653 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_gt_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 653–655

```
654 Возвращает false
```

<a id="sym-1803959"></a>

## Eigen::internal::index_statically_lt_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 660 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_statically_lt_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 660–662

```
661 Возвращает false
```

<a id="sym-1803960"></a>

## Eigen::internal::index_pair_first_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 667 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_pair_first_statically_eq_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 667–669

```
668 Возвращает false
```

<a id="sym-1803961"></a>

## Eigen::internal::index_pair_second_statically_eq_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 674 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::index_pair_second_statically_eq_impl::run(Index,Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 674–676

```
675 Возвращает false
```

<a id="sym-1803962"></a>

## Eigen::internal::index_known_statically

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 690 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR bool Eigen::internal::index_known_statically(Index i)
```

AST · строки 690–692

```
691 Возвращает index_known_statically_impl<T>::run(i)
```

<a id="sym-1803963"></a>

## Eigen::internal::all_indices_known_statically

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 695 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR bool Eigen::internal::all_indices_known_statically()
```

AST · строки 695–697

```
696 Возвращает all_indices_known_statically_impl<T>::run()
```

<a id="sym-1803964"></a>

## Eigen::internal::indices_statically_known_to_increase

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 700 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR bool Eigen::internal::indices_statically_known_to_increase()
```

AST · строки 700–702

```
701 Возвращает indices_statically_known_to_increase_impl<T>::run()
```

<a id="sym-1803965"></a>

## Eigen::internal::index_statically_eq

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 705 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR bool Eigen::internal::index_statically_eq(Index i,Index value)
```

AST · строки 705–707

```
706 Возвращает index_statically_eq_impl<T>::run(i, value)
```

<a id="sym-1803966"></a>

## Eigen::internal::index_statically_ne

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 710 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR bool Eigen::internal::index_statically_ne(Index i,Index value)
```

AST · строки 710–712

```
711 Возвращает index_statically_ne_impl<T>::run(i, value)
```

<a id="sym-1803967"></a>

## Eigen::internal::index_statically_gt

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 715 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR bool Eigen::internal::index_statically_gt(Index i,Index value)
```

AST · строки 715–717

```
716 Возвращает index_statically_gt_impl<T>::run(i, value)
```

<a id="sym-1803968"></a>

## Eigen::internal::index_statically_lt

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 720 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR bool Eigen::internal::index_statically_lt(Index i,Index value)
```

AST · строки 720–722

```
721 Возвращает index_statically_lt_impl<T>::run(i, value)
```

<a id="sym-1803969"></a>

## Eigen::internal::index_pair_first_statically_eq

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 725 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR bool Eigen::internal::index_pair_first_statically_eq(Index i,Index value)
```

AST · строки 725–727

```
726 Возвращает index_pair_first_statically_eq_impl<T>::run(i, value)
```

<a id="sym-1803970"></a>

## Eigen::internal::index_pair_second_statically_eq

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIndexList.h, строка 730 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR bool Eigen::internal::index_pair_second_statically_eq(Index i,Index value)
```

AST · строки 730–732

```
731 Возвращает index_pair_second_statically_eq_impl<T>::run(i, value)
```

<a id="sym-1803971"></a>

## Eigen::TensorInflationOp::TensorInflationOp

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 62 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorInflationOp::TensorInflationOp(const XprType & expr,const Strides & strides)
```

Границы Ctags · строки 62–63

```
63 Пустое тело функции.
```

<a id="sym-1803972"></a>

## Eigen::TensorInflationOp::strides

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 66 · function

```
EIGEN_DEVICE_FUNC const Strides & Eigen::TensorInflationOp::strides() const
```

Границы Ctags · строки 66–66

```
66 Возвращает m_strides
```

<a id="sym-1803973"></a>

## Eigen::TensorInflationOp::expression

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 70 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename XprType::Nested>::type & Eigen::TensorInflationOp::expression() const
```

AST · строки 70–70

```
70 Возвращает m_xpr
```

<a id="sym-1803974"></a>

## Eigen::TensorEvaluator::TensorEvaluator

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 106 · function

```
EIGEN_STRONG_INLINE Eigen::TensorEvaluator::TensorEvaluator(const XprType & op,const Device & device)
```

Границы Ctags · строки 106–136

```
109 Записывает в m_dimensions значение m_impl.dimensions()
111 Цикл — for (int i = 0; i < NumDims; ++i)
112   Записывает в m_dimensions[i] значение (m_dimensions[i] - 1) * op.strides()[i] + 1
116 Цикл — for (int i = 0; i < NumDims; ++i)
117   Записывает в m_fastStrides[i] значение internal::TensorIntDivisor<Index>(m_strides[i])
120 Объявляет — const typename TensorEvaluator<ArgType, Device>::Dimensions& input_dims = m_impl.dimensions();
121 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
122   Записывает в m_outputStrides[0] значение 1
123   Записывает в m_inputStrides[0] значение 1
124   Цикл — for (int i = 1; i < NumDims; ++i)
125     Записывает в m_outputStrides[i] значение m_outputStrides[i-1] * m_dimensions[i-1]
126     Записывает в m_inputStrides[i] значение m_inputStrides[i-1] * input_dims[i-1]
128 Иначе
129   Записывает в m_outputStrides[NumDims-1] значение 1
130   Записывает в m_inputStrides[NumDims-1] значение 1
131   Цикл — for (int i = NumDims - 2; i >= 0; --i)
132     Записывает в m_outputStrides[i] значение m_outputStrides[i+1] * m_dimensions[i+1]
133     Записывает в m_inputStrides[i] значение m_inputStrides[i+1] * input_dims[i+1]
```

<a id="sym-1803975"></a>

## Eigen::TensorEvaluator::dimensions

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 138 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Dimensions & Eigen::TensorEvaluator::dimensions() const
```

Границы Ctags · строки 138–138

```
138 Возвращает m_dimensions
```

<a id="sym-1803976"></a>

## Eigen::TensorEvaluator::evalSubExprsIfNeeded

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 140 · function

```
EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::evalSubExprsIfNeeded(EvaluatorPointerType)
```

AST · строки 140–143

```
141 Вызывает m_impl.evalSubExprsIfNeeded(NULL)
142 Возвращает true
```

<a id="sym-1803977"></a>

## Eigen::TensorEvaluator::cleanup

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 144 · function

```
EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::cleanup()
```

Передаёт управление m_impl.cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–146

```
145 Вызывает m_impl.cleanup()
```

<a id="sym-1803978"></a>

## Eigen::TensorEvaluator::getInputIndex

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 150 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::TensorEvaluator::getInputIndex(Index index,Index * inputIndex) const
```

AST с фрагментами · строки 150–185

```
152 Вызывает eigen_assert(index < dimensions().TotalSize())
153 Записывает в *inputIndex значение 0
154 Если (static_cast<int>(Layout) == static_cast<int>(ColMajor))
155   Объявляет — EIGEN_UNROLL_LOOP for (int i = NumDims - 1;
156   Операция — i > 0
156   Фрагмент с неоднозначным синтаксисом — --i)
157   Объявляет — const Index idx = index / m_outputStrides[i];
158   Если (idx != idx / m_fastStrides[i] * m_strides[i])
159     Возвращает false
161   Обновляет *inputIndex операцией += с idx / m_strides[i] * m_inputStrides[i]
162   Обновляет index операцией -= с idx * m_outputStrides[i]
164   Если (index != index / m_fastStrides[0] * m_strides[0])
165     Возвращает false
167   Обновляет *inputIndex операцией += с index / m_strides[0]
168   Возвращает true
169 Иначе
170   Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
171   Операция — i < NumDims - 1
171   Фрагмент с неоднозначным синтаксисом — ++i)
172   Объявляет — const Index idx = index / m_outputStrides[i];
173   Если (idx != idx / m_fastStrides[i] * m_strides[i])
174     Возвращает false
176   Обновляет *inputIndex операцией += с idx / m_strides[i] * m_inputStrides[i]
177   Обновляет index операцией -= с idx * m_outputStrides[i]
179   Если (index != index / m_fastStrides[NumDims-1] * m_strides[NumDims-1])
180     Возвращает false
182   Обновляет *inputIndex операцией += с index / m_strides[NumDims - 1]
184 Возвращает true
```

<a id="sym-1803979"></a>

## Eigen::TensorEvaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 187 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::TensorEvaluator::coeff(Index index) const
```

AST · строки 187–195

```
189 Объявляет — Index inputIndex = 0;
190 Если (getInputIndex(index, &inputIndex))
191   Возвращает m_impl.coeff(inputIndex)
192 Иначе
193   Возвращает Scalar(0)
```

<a id="sym-1803980"></a>

## Eigen::TensorEvaluator::packet

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 200 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorEvaluator::packet(Index index) const
```

AST с фрагментами · строки 200–212

```
202 Вызывает EIGEN_STATIC_ASSERT((PacketSize > 1), YOU_MADE_A_PROGRAMMING_MISTAKE)
203 Вызывает eigen_assert(index+PacketSize-1 < dimensions().TotalSize())
205 Объявляет — EIGEN_ALIGN_MAX typename internal::remove_const<CoeffReturnType>::type values[PacketSize];
206 Объявляет — EIGEN_UNROLL_LOOP for (int i = 0;
207 Операция — i < PacketSize
207 Фрагмент с неоднозначным синтаксисом — ++i)
208 Записывает в values[i] значение coeff(index+i)
210 Объявляет — PacketReturnType rslt = internal::pload<PacketReturnType>(values);
211 Возвращает rslt
```

<a id="sym-1803981"></a>

## Eigen::TensorEvaluator::costPerCoeff

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 214 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TensorOpCost Eigen::TensorEvaluator::costPerCoeff(bool vectorized) const
```

AST · строки 214–225

```
215 Объявляет — const double compute_cost = NumDims * (3 * TensorOpCost::DivCost<Index>() + 3 * TensorOpCost::MulCost<Index>() + 2 * TensorOpCost::AddCost<Index>());
218 Объявляет — const double input_size = m_impl.dimensions().TotalSize();
219 Объявляет — const double output_size = m_dimensions.TotalSize();
220 Если (output_size == 0)
221   Возвращает TensorOpCost()
222 Возвращает m_impl.costPerCoeff(vectorized) + TensorOpCost(sizeof(CoeffReturnType) * input_size / output_size, 0, compute_cost, vectorized, PacketSize)
```

<a id="sym-1803982"></a>

## Eigen::TensorEvaluator::data

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 227 · function

```
EIGEN_DEVICE_FUNC EvaluatorPointerType Eigen::TensorEvaluator::data() const
```

AST · строки 227–227

```
227 Возвращает NULL
```

<a id="sym-1803983"></a>

## Eigen::TensorEvaluator::bind

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInflation.h, строка 231 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorEvaluator::bind(cl::sycl::handler & cgh) const
```

Передаёт управление m_impl.bind с аргументами cgh. Сам вызов записан как отдельная инструкция.

AST · строки 231–233

```
232 Вызывает m_impl.bind(cgh)
```

<a id="sym-1803984"></a>

## Eigen::internal::Initializer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInitializer.h, строка 31 · function

```
void Eigen::internal::Initializer::run(TensorEvaluator<Derived,DefaultDevice> & tensor,Eigen::array<typename traits<Derived>::Index,traits<Derived>::NumDimensions> * indices,const InitList & vals)
```

AST · строки 31–39

```
34 Объявляет — int i = 0;
35 Перебор — for (const auto& v : vals)
36   Записывает в (*indices)[traits<Derived>::NumDimensions - N] значение i++
37   Вызывает Initializer<Derived, N - 1>::run(tensor, indices, v)
```

<a id="sym-1803985"></a>

## Eigen::internal::Initializer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInitializer.h, строка 46 · function

```
void Eigen::internal::Initializer::run(TensorEvaluator<Derived,DefaultDevice> & tensor,Eigen::array<typename traits<Derived>::Index,traits<Derived>::NumDimensions> * indices,const InitList & vals)
```

AST · строки 46–55

```
49 Объявляет — int i = 0;
51 Перебор — for (const auto& v : vals)
52   Записывает в (*indices)[traits<Derived>::NumDimensions - 1] значение i++
53   Записывает в tensor.coeffRef(*indices) значение v
```

<a id="sym-1803986"></a>

## Eigen::internal::Initializer::run

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInitializer.h, строка 62 · function

```
void Eigen::internal::Initializer::run(TensorEvaluator<Derived,DefaultDevice> & tensor,Eigen::array<typename traits<Derived>::Index,traits<Derived>::NumDimensions> *,const InitList & v)
```

AST · строки 62–66

```
65 Записывает в tensor.coeffRef(0) значение v
```

<a id="sym-1803987"></a>

## Eigen::internal::initialize_tensor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorInitializer.h, строка 71 · function

```
void Eigen::internal::initialize_tensor(TensorEvaluator<Derived,DefaultDevice> & tensor,const typename Initializer<Derived,traits<Derived>::NumDimensions>::InitList & vals)
```

AST · строки 71–75

```
73 Объявляет — Eigen::array<typename traits<Derived>::Index, traits<Derived>::NumDimensions> indices;
74 Вызывает Initializer<Derived, traits<Derived>::NumDimensions>::run(tensor, &indices, vals)
```

<a id="sym-1803988"></a>

## Eigen::internal::__anon8a44e6e90111::count_leading_zeros

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 36 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE typename internal::enable_if<sizeof (T)==4,int>::type Eigen::internal::__anon8a44e6e90111::count_leading_zeros(const T val)
```

AST · строки 36–50

```
38 Ветка препроцессора — #ifdef EIGEN_GPU_COMPILE_PHASE
39   Возвращает __clz(val)
40   Ветка препроцессора — #elif defined(SYCL_DEVICE_ONLY)
41     Возвращает cl::sycl::clz(val)
42     Ветка препроцессора — #elif EIGEN_COMP_MSVC
43       Объявляет — unsigned long index;
44       Вызывает _BitScanReverse(&index, val)
45       Возвращает 31 - index
46       Ветка препроцессора — #else
47         Вызывает EIGEN_STATIC_ASSERT(sizeof(unsigned long long) == 8, YOU_MADE_A_PROGRAMMING_MISTAKE)
48         Возвращает __builtin_clz(static_cast<uint32_t>(val))
```

<a id="sym-1803989"></a>

## Eigen::internal::__anon8a44e6e90111::count_leading_zeros

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 54 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE typename internal::enable_if<sizeof (T)==8,int>::type Eigen::internal::__anon8a44e6e90111::count_leading_zeros(const T val)
```

AST · строки 54–78

```
56 Ветка препроцессора — #ifdef EIGEN_GPU_COMPILE_PHASE
57   Возвращает __clzll(val)
58   Ветка препроцессора — #elif defined(SYCL_DEVICE_ONLY)
59     Возвращает static_cast<int>(cl::sycl::clz(val))
60     Ветка препроцессора — #elif EIGEN_COMP_MSVC && EIGEN_ARCH_x86_64
61       Объявляет — unsigned long index;
62       Вызывает _BitScanReverse64(&index, val)
63       Возвращает 63 - index
64       Ветка препроцессора — #elif EIGEN_COMP_MSVC
66         Объявляет — unsigned int lo = (unsigned int)(val&0xffffffff);
67         Объявляет — unsigned int hi = (unsigned int)((val>>32)&0xffffffff);
68         Объявляет — int n;
69         Если (hi==0)
70           Записывает в n значение 32 + count_leading_zeros<unsigned int>(lo)
71         Иначе
72           Записывает в n значение count_leading_zeros<unsigned int>(hi)
73         Возвращает n
74         Ветка препроцессора — #else
75           Вызывает EIGEN_STATIC_ASSERT(sizeof(unsigned long long) == 8, YOU_MADE_A_PROGRAMMING_MISTAKE)
76           Возвращает __builtin_clzll(static_cast<uint64_t>(val))
```

<a id="sym-1803990"></a>

## Eigen::internal::__anon8a44e6e90111::muluh

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 92 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE uint32_t Eigen::internal::__anon8a44e6e90111::muluh(const uint32_t a,const T b)
```

AST · строки 92–100

```
93 Ветка препроцессора — #if defined(EIGEN_GPU_COMPILE_PHASE)
94   Возвращает __umulhi(a, b)
95   Ветка препроцессора — #elif defined(SYCL_DEVICE_ONLY)
96     Возвращает cl::sycl::mul_hi(a, static_cast<uint32_t>(b))
97     Ветка препроцессора — #else
98       Возвращает (static_cast<uint64_t>(a) * b) >> 32
```

<a id="sym-1803991"></a>

## Eigen::internal::__anon8a44e6e90111::muluh

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 103 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE uint64_t Eigen::internal::__anon8a44e6e90111::muluh(const uint64_t a,const T b)
```

AST · строки 103–114

```
104 Ветка препроцессора — #if defined(EIGEN_GPU_COMPILE_PHASE)
105   Возвращает __umul64hi(a, b)
106   Ветка препроцессора — #elif defined(SYCL_DEVICE_ONLY)
107     Возвращает cl::sycl::mul_hi(a, static_cast<uint64_t>(b))
108     Ветка препроцессора — #elif EIGEN_HAS_BUILTIN_INT128
109       Объявляет — __uint128_t v = static_cast<__uint128_t>(a) * static_cast<__uint128_t>(b);
110       Возвращает static_cast<uint64_t>(v >> 64)
111       Ветка препроцессора — #else
112         Возвращает (TensorUInt128<static_val<0>, uint64_t>(a) * TensorUInt128<static_val<0>, uint64_t>(b)).upper()
```

<a id="sym-1803992"></a>

## Eigen::internal::__anon8a44e6e90111::DividerHelper::computeMultiplier

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 118 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE uint32_t Eigen::internal::__anon8a44e6e90111::DividerHelper::computeMultiplier(const int log_div,const T divider)
```

AST · строки 118–121

```
119 Вызывает EIGEN_STATIC_ASSERT(N == 32, YOU_MADE_A_PROGRAMMING_MISTAKE)
120 Возвращает static_cast<uint32_t>((static_cast<uint64_t>(1) << (N+log_div)) / divider - (static_cast<uint64_t>(1) << N) + 1)
```

<a id="sym-1803993"></a>

## Eigen::internal::__anon8a44e6e90111::DividerHelper::computeMultiplier

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 126 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE uint64_t Eigen::internal::__anon8a44e6e90111::DividerHelper::computeMultiplier(const int log_div,const T divider)
```

AST · строки 126–136

```
127 Ветка препроцессора — #if EIGEN_HAS_BUILTIN_INT128 && !defined(EIGEN_GPU_COMPILE_PHASE) && !defined(SYCL_DEVICE_ONLY)
128   Возвращает static_cast<uint64_t>((static_cast<__uint128_t>(1) << (64+log_div)) / static_cast<__uint128_t>(divider) - (static_cast<__uint128_t>(1) << 64) + 1)
129   Ветка препроцессора — #else
130     Объявляет — const uint64_t shift = 1ULL << log_div;
131     Объявляет — TensorUInt128<uint64_t, uint64_t> result = TensorUInt128<uint64_t, static_val<0> >(shift, 0) / TensorUInt128<static_val<0>, uint64_t>(divider) - TensorUInt128<static_val<1>, static_val<0> >(1, 0) + TensorUInt128<static_val<0>, static_val<1> >(1);
134     Возвращает static_cast<uint64_t>(result)
```

<a id="sym-1803994"></a>

## Eigen::internal::TensorIntDivisor::TensorIntDivisor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 144 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::TensorIntDivisor::TensorIntDivisor()
```

AST · строки 144–148

```
145 Записывает в multiplier значение 0
146 Записывает в shift1 значение 0
147 Записывает в shift2 значение 0
```

<a id="sym-1803995"></a>

## Eigen::internal::TensorIntDivisor::TensorIntDivisor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 153 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::TensorIntDivisor::TensorIntDivisor(const T divider)
```

AST · строки 153–168

```
154 Объявляет — const int N = DividerTraits<T>::N;
155 Вызывает eigen_assert(static_cast<typename UnsignedTraits<T>::type>(divider) < NumTraits<UnsignedType>::highest()/2)
156 Вызывает eigen_assert(divider > 0)
159 Объявляет — const int leading_zeros = count_leading_zeros(static_cast<UnsignedType>(divider));
160 Объявляет — int log_div = N - leading_zeros;
162 Если ((static_cast<typename UnsignedTraits<T>::type>(1) << (log_div-1)) == static_cast<typename UnsignedTraits<T>::type>(divider))
163   Операция — log_div--
165 Записывает в multiplier значение DividerHelper<N, T>::computeMultiplier(log_div, divider)
166 Записывает в shift1 значение log_div > 1 ? 1 : log_div
167 Записывает в shift2 значение log_div > 1 ? log_div-1 : 0
```

<a id="sym-1803996"></a>

## Eigen::internal::TensorIntDivisor::divide

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 172 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::TensorIntDivisor::divide(const T numerator) const
```

AST · строки 172–179

```
173 Вызывает eigen_assert(static_cast<typename UnsignedTraits<T>::type>(numerator) < NumTraits<UnsignedType>::highest()/2)
176 Объявляет — UnsignedType t1 = muluh(multiplier, numerator);
177 Объявляет — UnsignedType t = (static_cast<UnsignedType>(numerator) - t1) >> shift1;
178 Возвращает (t1 + t) >> shift2
```

<a id="sym-1803997"></a>

## Eigen::internal::TensorIntDivisor::TensorIntDivisor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 195 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::TensorIntDivisor::TensorIntDivisor()
```

AST · строки 195–198

```
196 Записывает в magic значение 0
197 Записывает в shift значение 0
```

<a id="sym-1803998"></a>

## Eigen::internal::TensorIntDivisor::TensorIntDivisor

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 200 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::TensorIntDivisor::TensorIntDivisor(int32_t divider)
```

AST · строки 200–203

```
201 Вызывает eigen_assert(divider >= 2)
202 Вызывает calcMagic(divider)
```

<a id="sym-1803999"></a>

## Eigen::internal::TensorIntDivisor::divide

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 205 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE int Eigen::internal::TensorIntDivisor::divide(const int32_t n) const
```

AST · строки 205–214

```
206 Ветка препроцессора — #ifdef EIGEN_GPU_COMPILE_PHASE
207   Возвращает (__umulhi(magic, n) >> shift)
208   Ветка препроцессора — #elif defined(SYCL_DEVICE_ONLY)
209     Возвращает (cl::sycl::mul_hi(magic, static_cast<uint32_t>(n)) >> shift)
210     Ветка препроцессора — #else
211       Объявляет — uint64_t v = static_cast<uint64_t>(magic) * static_cast<uint64_t>(n);
212       Возвращает (static_cast<uint32_t>(v >> 32) >> shift)
```

<a id="sym-1804000"></a>

## Eigen::internal::TensorIntDivisor::calcMagic

Source/ThirdParty/Eigen/unsupported/Eigen/CXX11/src/Tensor/TensorIntDiv.h, строка 219 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::TensorIntDivisor::calcMagic(int32_t d)
```

AST · строки 219–247

```
220 Объявляет — const unsigned two31 = 0x80000000;
221 Объявляет — unsigned ad = d;
222 Объявляет — unsigned t = two31 + (ad >> 31);
223 Объявляет — unsigned anc = t - 1 - t%ad;
224 Объявляет — int p = 31;
225 Объявляет — unsigned q1 = two31/anc;
226 Объявляет — unsigned r1 = two31 - q1*anc;
227 Объявляет — unsigned q2 = two31/ad;
228 Объявляет — unsigned r2 = two31 - q2*ad;
229 Объявляет — unsigned delta = 0;
230 Тело цикла — do
231   Записывает в p значение p + 1
232   Записывает в q1 значение 2*q1
233   Записывает в r1 значение 2*r1
234   Если (r1 >= anc)
235     Записывает в q1 значение q1 + 1
236     Записывает в r1 значение r1 - anc
237   Записывает в q2 значение 2*q2
238   Записывает в r2 значение 2*r2
239   Если (r2 >= ad)
240     Записывает в q2 значение q2 + 1
241     Записывает в r2 значение r2 - ad
242   Записывает в delta значение ad - r2
230 Условие продолжения — (q1 < delta || (q1 == delta && r1 == 0))
245 Записывает в magic значение (unsigned)(q2 + 1)
246 Записывает в shift значение p - 32
```

