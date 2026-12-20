# Записи 1874001–1875000

[По модулям](README.md) · [Предыдущий том](symbols-1874.md) · [Следующий том](symbols-1876.md)

<a id="sym-1874001"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::~OpAccumulator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 652 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::~OpAccumulator()
```

AST · строки 652–652

```
652 Если (mIsRoot)
652   Операция — delete mOrigOp
652 Иначе
652   Операция — delete mOp
```

<a id="sym-1874002"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 654 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::process(bool threaded=true)
```

AST · строки 654–662

```
656 Объявляет — IterRange range(mIter);
657 Если (threaded)
658   Вызывает tbb::parallel_reduce(range, *this)
659 Иначе
660   Вызывает (*this)(range)
```

<a id="sym-1874003"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 664 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::operator ()(const IterRange & r)
```

AST · строки 664–664

```
664 Цикл — for (IterRange it(r); it.test(); ++it)
664   Вызывает (*mOp)(it.iterator())
```

<a id="sym-1874004"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 666 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::join(OpAccumulator & other)
```

Передаёт управление mOp->join с аргументами *other.mOp. Сам вызов записан как отдельная инструкция.

AST · строки 666–666

```
666 Вызывает mOp->join(*other.mOp)
```

<a id="sym-1874005"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::accumulate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 683 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::accumulate(const IterT & iter,XformOp & op,bool threaded)
```

AST · строки 683–687

```
685 Объявляет — typename valxform::OpAccumulator<IterT, XformOp> proc(iter, op);
686 Вызывает proc.process(threaded)
```

<a id="sym-1874006"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::transformVectors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VectorTransformer.h, строка 27 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::transformVectors(GridType &,const Mat4d &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874015)

<a id="sym-1874007"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::HomogeneousMatMul::HomogeneousMatMul

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VectorTransformer.h, строка 38 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::HomogeneousMatMul::HomogeneousMatMul(const Mat4d & _mat)
```

AST · строки 38–38

```
38 Инициализирует — : mat(_mat)
38 Пустое тело функции.
```

<a id="sym-1874008"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::HomogeneousMatMul::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VectorTransformer.h, строка 39 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::HomogeneousMatMul::operator ()(const TreeIterT & it) const
```

AST · строки 39–43

```
41 Объявляет — Vec3d v(*it);
42 Вызывает it.setValue(mat.transformH(v))
```

<a id="sym-1874009"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatMul::MatMul

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VectorTransformer.h, строка 49 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MatMul::MatMul(const Mat4d & _mat)
```

AST · строки 49–49

```
49 Инициализирует — : mat(_mat)
49 Пустое тело функции.
```

<a id="sym-1874010"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatMul::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VectorTransformer.h, строка 51 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MatMul::operator ()(const TreeIterT & it) const
```

AST · строки 51–55

```
53 Объявляет — Vec3d v(*it);
54 Вызывает it.setValue(mat.transform3x3(v))
```

<a id="sym-1874011"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatMulNormalize::MatMulNormalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VectorTransformer.h, строка 61 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MatMulNormalize::MatMulNormalize(const Mat4d & _mat)
```

AST · строки 61–61

```
61 Инициализирует — : mat(_mat)
61 Пустое тело функции.
```

<a id="sym-1874012"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatMulNormalize::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VectorTransformer.h, строка 63 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MatMulNormalize::operator ()(const TreeIterT & it) const
```

AST · строки 63–69

```
65 Объявляет — Vec3d v(*it);
66 Записывает в v значение mat.transform3x3(v)
67 Вызывает v.normalize()
68 Вызывает it.setValue(v)
```

<a id="sym-1874013"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doTransformVectors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VectorTransformer.h, строка 79 · function

```
std::enable_if<!VecTraits<typename GridType::ValueType>::IsVec,void>::type openvdb::OPENVDB_VERSION_NAME::tools::doTransformVectors(GridType &,const Mat4d &)
```

AST · строки 79–82

```
81 Вызывает OPENVDB_THROW(TypeError, "tools::transformVectors() requires a vector-valued grid")
```

<a id="sym-1874014"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doTransformVectors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VectorTransformer.h, строка 87 · function

```
std::enable_if<VecTraits<typename GridType::ValueType>::IsVec,void>::type openvdb::OPENVDB_VERSION_NAME::tools::doTransformVectors(GridType & grid,const Mat4d & mat)
```

AST · строки 87–118

```
89 Если (!grid.isInWorldSpace())
89   Завершает вызов без значения
91 Объявляет — const VecType vecType = grid.getVectorType();
92 Выбор ветви — switch (vecType)
93   Ветка VEC_COVARIANT
94   Ветка VEC_COVARIANT_NORMALIZE
96     Объявляет — Mat4d invmat = mat.inverse();
97     Записывает в invmat значение invmat.transpose()
99     Если (vecType == VEC_COVARIANT_NORMALIZE)
100       Вызывает foreach(grid.beginValueAll(), MatMulNormalize(invmat))
101     Иначе
102       Вызывает foreach(grid.beginValueAll(), MatMul(invmat))
104     Выходит из ближайшего цикла или switch — break;
107   Ветка VEC_CONTRAVARIANT_RELATIVE
108     Вызывает foreach(grid.beginValueAll(), MatMul(mat))
109     Выходит из ближайшего цикла или switch — break;
111   Ветка VEC_CONTRAVARIANT_ABSOLUTE
112     Вызывает foreach(grid.beginValueAll(), HomogeneousMatMul(mat))
113     Выходит из ближайшего цикла или switch — break;
115   Ветка VEC_INVARIANT
116     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1874015"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::transformVectors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VectorTransformer.h, строка 126 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::transformVectors(GridType & grid,const Mat4d & mat)
```

AST · строки 126–129

```
128 Вызывает doTransformVectors<GridType>(grid, mat)
```

<a id="sym-1874016"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiscreteField::DiscreteField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 50 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DiscreteField::DiscreteField(const VelGridT & vel)
```

AST · строки 50–54

```
51 Инициализирует — : mAccessor(vel.tree()) , mTransform(&vel.transform())
53 Пустое тело функции.
```

<a id="sym-1874017"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiscreteField::DiscreteField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 57 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DiscreteField::DiscreteField(const DiscreteField & other)
```

AST · строки 57–61

```
58 Инициализирует — : mAccessor(other.mAccessor.tree()) , mTransform(other.mTransform)
60 Пустое тело функции.
```

<a id="sym-1874018"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiscreteField::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 66 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::tools::DiscreteField::transform() const
```

Границы Ctags · строки 66–66

```
66 Возвращает *mTransform
```

<a id="sym-1874019"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiscreteField::operator () 

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 72 · function

```
VectorType openvdb::OPENVDB_VERSION_NAME::tools::DiscreteField::operator () (const Vec3d & xyz,ValueType) const
```

AST · строки 72–75

```
74 Возвращает Interpolator::sample(mAccessor, mTransform->worldToIndex(xyz))
```

<a id="sym-1874020"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiscreteField::operator () 

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 81 · function

```
VectorType openvdb::OPENVDB_VERSION_NAME::tools::DiscreteField::operator () (const Coord & ijk,ValueType) const
```

Возвращает результат mAccessor.getValue с аргументами ijk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает mAccessor.getValue(ijk)
```

<a id="sym-1874021"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::EnrightField::EnrightField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 109 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::EnrightField::EnrightField()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1874022"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::EnrightField::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 114 · function

```
math::Transform openvdb::OPENVDB_VERSION_NAME::tools::EnrightField::transform() const
```

Возвращает результат math::Transform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает math::Transform()
```

<a id="sym-1874023"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::EnrightField::operator () 

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 118 · prototype

```
VectorType openvdb::OPENVDB_VERSION_NAME::tools::EnrightField::operator () (const Vec3d & xyz,ValueType time) const
```

Комментарий исходника

```
@return the velocity in world units, evaluated at the world
position xyz and at the specified time
```

<a id="sym-1874024"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::EnrightField::operator () 

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 121 · function

```
VectorType openvdb::OPENVDB_VERSION_NAME::tools::EnrightField::operator () (const Coord & ijk,ValueType time) const
```

AST · строки 121–124

```
123 Возвращает (*this)(ijk.asVec3d(), time)
```

<a id="sym-1874025"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::EnrightField::operator () 

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 129 · function

```
math::Vec3<ScalarT> openvdb::OPENVDB_VERSION_NAME::tools::EnrightField::operator () (const Vec3d & xyz,ValueType time) const
```

AST · строки 129–142

```
131 Объявляет — const ScalarT pi = math::pi<ScalarT>();
132 Объявляет — const ScalarT phase = pi / ScalarT(3);
133 Объявляет — const ScalarT Px = pi * ScalarT(xyz[0]), Py = pi * ScalarT(xyz[1]), Pz = pi * ScalarT(xyz[2]);
134 Объявляет — const ScalarT tr = math::Cos(ScalarT(time) * phase);
135 Объявляет — const ScalarT a = math::Sin(ScalarT(2)*Py);
136 Объявляет — const ScalarT b = -math::Sin(ScalarT(2)*Px);
137 Объявляет — const ScalarT c = math::Sin(ScalarT(2)*Pz);
138 Возвращает math::Vec3<ScalarT>( tr * ( ScalarT(2) * math::Pow2(math::Sin(Px)) * a * c ), tr * ( b * math::Pow2(math::Sin(Py)) * c ), tr * ( b * a * math::Pow2(math::Sin(Pz)) ))
```

<a id="sym-1874026"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VelocitySampler::VelocitySampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 160 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VelocitySampler::VelocitySampler(const GridT & grid)
```

AST · строки 160–164

```
160 Инициализирует — : mGrid(&grid), mAcc(grid.getAccessor())
163 Пустое тело функции.
```

<a id="sym-1874027"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VelocitySampler::VelocitySampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 166 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VelocitySampler::VelocitySampler(const VelocitySampler & other)
```

AST · строки 166–170

```
166 Инициализирует — : mGrid(other.mGrid), mAcc(mGrid->getAccessor())
169 Пустое тело функции.
```

<a id="sym-1874028"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VelocitySampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 179 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::VelocitySampler::sample(const LocationType & world,ValueType & result) const
```

AST · строки 179–184

```
181 Объявляет — const Vec3R xyz = mGrid->worldToIndex(Vec3R(world[0], world[1], world[2]));
182 Объявляет — bool active = Sampler<Order, Staggered>::sample(mAcc, xyz, result);
183 Возвращает active
```

<a id="sym-1874029"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VelocitySampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 192 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::VelocitySampler::sample(const LocationType & world) const
```

AST · строки 192–196

```
194 Объявляет — const Vec3R xyz = mGrid->worldToIndex(Vec3R(world[0], world[1], world[2]));
195 Возвращает Sampler<Order, Staggered>::sample(mAcc, xyz)
```

<a id="sym-1874030"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VelocityIntegrator::VelocityIntegrator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 221 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VelocityIntegrator::VelocityIntegrator(const GridT & velGrid)
```

AST · строки 221–224

```
221 Инициализирует — : mVelSampler(velGrid)
223 Пустое тело функции.
```

<a id="sym-1874031"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VelocityIntegrator::rungeKutta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VelocityFields.h, строка 230 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VelocityIntegrator::rungeKutta(const ElementType dt,LocationType & world) const
```

AST · строки 230–266

```
232 Операция — static_assert(OrderRK <= 4);
233 Объявляет — VecType P(static_cast<ElementType>(world[0]), static_cast<ElementType>(world[1]), static_cast<ElementType>(world[2]));
237 Если (OrderRK == 0)
238   Завершает вызов без значения
239 Иначе
239   Если (OrderRK == 1)
240     Объявляет — VecType V0;
241     Вызывает mVelSampler.sample(P, V0)
242     Записывает в P значение dt * V0
243   Иначе
243     Если (OrderRK == 2)
244       Объявляет — VecType V0, V1;
245       Вызывает mVelSampler.sample(P, V0)
246       Вызывает mVelSampler.sample(P + ElementType(0.5) * dt * V0, V1)
247       Записывает в P значение dt * V1
248     Иначе
248       Если (OrderRK == 3)
249         Объявляет — VecType V0, V1, V2;
250         Вызывает mVelSampler.sample(P, V0)
251         Вызывает mVelSampler.sample(P + ElementType(0.5) * dt * V0, V1)
252         Вызывает mVelSampler.sample(P + dt * (ElementType(2.0) * V1 - V0), V2)
253         Записывает в P значение dt * (V0 + ElementType(4.0) * V1 + V2) * ElementType(1.0 / 6.0)
254       Иначе
254         Если (OrderRK == 4)
255           Объявляет — VecType V0, V1, V2, V3;
256           Вызывает mVelSampler.sample(P, V0)
257           Вызывает mVelSampler.sample(P + ElementType(0.5) * dt * V0, V1)
258           Вызывает mVelSampler.sample(P + ElementType(0.5) * dt * V1, V2)
259           Вызывает mVelSampler.sample(P + dt * V2, V3)
260           Записывает в P значение dt * (V0 + ElementType(2.0) * (V1 + V2) + V3) * ElementType(1.0 / 6.0)
262 Операция — typedef typename LocationType::ValueType OutType;
263 Обновляет world операцией += с LocationType(static_cast<OutType>(P[0]), static_cast<OutType>(P[1]), static_cast<OutType>(P[2]))
```

<a id="sym-1874032"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::VolumeAdvection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 87 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::VolumeAdvection(const VelocityGridT & velGrid,InterrupterType * interrupter=nullptr)
```

AST · строки 87–98

```
88 Инициализирует — : mVelGrid(velGrid) , mInterrupter(interrupter) , mIntegrator( Scheme::SEMI ) , mLimiter( Scheme::CLAMP ) , mGrainSize( 128 ) , mSubSteps( 1 )
95 Объявляет — math::Extrema e = extrema(velGrid.cbeginValueAll(), /*threading*/true);
96 Вызывает e.add(velGrid.background().length())
97 Записывает в mMaxVelocity значение e.max()
```

<a id="sym-1874033"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::~VolumeAdvection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 100 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::~VolumeAdvection()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-1874034"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::spatialOrder

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 109 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::spatialOrder() const
```

AST · строки 109–110

```
109 Возвращает (mIntegrator == Scheme::MAC || mIntegrator == Scheme::BFECC) ? 2 : 1
```

<a id="sym-1874035"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::temporalOrder

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 117 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::temporalOrder() const
```

AST · строки 117–127

```
118 Выбор ветви — switch (mIntegrator)
119   Ветка Scheme::SEMI
119     Возвращает 1
120   Ветка Scheme::MID
120     Возвращает 2
121   Ветка Scheme::RK3
121     Возвращает 3
122   Ветка Scheme::RK4
122     Возвращает 4
123   Ветка Scheme::BFECC
123     Возвращает 2
124   Ветка Scheme::MAC
124     Возвращает 2
126 Возвращает 0
```

<a id="sym-1874036"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::setIntegrator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 130 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::setIntegrator(Scheme::SemiLagrangian integrator)
```

Выполняет присваивание mIntegrator из integrator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в mIntegrator значение integrator
```

<a id="sym-1874037"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getIntegrator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 133 · function

```
Scheme::SemiLagrangian openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getIntegrator() const
```

AST · строки 133–133

```
133 Возвращает mIntegrator
```

<a id="sym-1874038"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::setLimiter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 136 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::setLimiter(Scheme::Limiter limiter)
```

Выполняет присваивание mLimiter из limiter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в mLimiter значение limiter
```

<a id="sym-1874039"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getLimiter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 139 · function

```
Scheme::Limiter openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getLimiter() const
```

AST · строки 139–139

```
139 Возвращает mLimiter
```

<a id="sym-1874040"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::isLimiterOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 143 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::isLimiterOn() const
```

AST · строки 143–144

```
143 Возвращает this->spatialOrder()>1 && mLimiter != Scheme::NO_LIMITER
```

<a id="sym-1874041"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 148 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getGrainSize() const
```

AST · строки 148–148

```
148 Возвращает mGrainSize
```

<a id="sym-1874042"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::setGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 154 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::setGrainSize(size_t grainsize)
```

Выполняет присваивание mGrainSize из grainsize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–154

```
154 Записывает в mGrainSize значение grainsize
```

<a id="sym-1874043"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getSubSteps

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 158 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getSubSteps() const
```

AST · строки 158–158

```
158 Возвращает mSubSteps
```

<a id="sym-1874044"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::setSubSteps

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 165 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::setSubSteps(int substeps)
```

AST · строки 165–165

```
165 Записывает в mSubSteps значение math::Max(1, substeps)
```

<a id="sym-1874045"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getMaxVelocity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 169 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getMaxVelocity() const
```

AST · строки 169–169

```
169 Возвращает mMaxVelocity
```

<a id="sym-1874046"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getMaxDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 182 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::getMaxDistance(const VolumeGridT & inGrid,double dt) const
```

AST · строки 182–189

```
184 Если (!inGrid.hasUniformVoxels())
185   Вызывает OPENVDB_THROW(RuntimeError, "Volume grid does not have uniform voxels!")
187 Объявляет — const double d = mMaxVelocity*math::Abs(dt)/inGrid.voxelSize()[0];
188 Возвращает static_cast<int>( math::RoundUp(d) )
```

<a id="sym-1874047"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 211 · function

```
VolumeGridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::advect(const VolumeGridT & inGrid,double timeStep)
```

AST · строки 211–226

```
213 Объявляет — typename VolumeGridT::Ptr outGrid = inGrid.deepCopy();
214 Объявляет — const double dt = timeStep/mSubSteps;
215 Объявляет — const int n = this->getMaxDistance(inGrid, dt);
216 Вызывает dilateActiveValues( outGrid->tree(), n, NN_FACE, EXPAND_TILES)
217 Вызывает this->template cook<VolumeGridT, VolumeSamplerT>(*outGrid, inGrid, dt)
218 Цикл — for (int step = 1; step < mSubSteps; ++step)
219   Объявляет — typename VolumeGridT::Ptr tmpGrid = outGrid->deepCopy();
220   Вызывает dilateActiveValues( tmpGrid->tree(), n, NN_FACE, EXPAND_TILES)
221   Вызывает this->template cook<VolumeGridT, VolumeSamplerT>(*tmpGrid, *outGrid, dt)
222   Вызывает outGrid.swap( tmpGrid )
225 Возвращает outGrid
```

<a id="sym-1874048"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 258 · function

```
VolumeGridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::advect(const VolumeGridT & inGrid,const MaskGridT & mask,double timeStep)
```

AST · строки 258–283

```
260 Если (inGrid.transform() != mask.transform())
261   Вызывает OPENVDB_THROW(RuntimeError, "Volume grid and mask grid are misaligned! Consider " "resampling either of the two grids into the index space of the other.")
264 Объявляет — typename VolumeGridT::Ptr outGrid = inGrid.deepCopy();
265 Объявляет — const double dt = timeStep/mSubSteps;
266 Объявляет — const int n = this->getMaxDistance(inGrid, dt);
267 Вызывает dilateActiveValues( outGrid->tree(), n, NN_FACE, EXPAND_TILES)
268 Вызывает outGrid->topologyIntersection( mask )
269 Вызывает pruneInactive( outGrid->tree(), mGrainSize>0, mGrainSize )
270 Вызывает this->template cook<VolumeGridT, VolumeSamplerT>(*outGrid, inGrid, dt)
271 Вызывает outGrid->topologyUnion( inGrid )
273 Цикл — for (int step = 1; step < mSubSteps; ++step)
274   Объявляет — typename VolumeGridT::Ptr tmpGrid = outGrid->deepCopy();
275   Вызывает dilateActiveValues( tmpGrid->tree(), n, NN_FACE, EXPAND_TILES)
276   Вызывает tmpGrid->topologyIntersection( mask )
277   Вызывает pruneInactive( tmpGrid->tree(), mGrainSize>0, mGrainSize )
278   Вызывает this->template cook<VolumeGridT, VolumeSamplerT>(*tmpGrid, *outGrid, dt)
279   Вызывает tmpGrid->topologyUnion( inGrid )
280   Вызывает outGrid.swap( tmpGrid )
282 Возвращает outGrid
```

<a id="sym-1874049"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::VolumeAdvection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 287 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::VolumeAdvection(const VolumeAdvection &)
```

Комментарий исходника

```
disallow copy construction and copy by assignment!
```

<a id="sym-1874050"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 288 · prototype

```
VolumeAdvection & openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::operator =(const VolumeAdvection &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1874051"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::start

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 290 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::start(const char * str) const
```

AST · строки 290–293

```
292 Если (mInterrupter)
292   Вызывает mInterrupter->start(str)
```

<a id="sym-1874052"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::stop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 294 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::stop() const
```

AST · строки 294–297

```
296 Если (mInterrupter)
296   Вызывает mInterrupter->end()
```

<a id="sym-1874053"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::interrupt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 298 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::interrupt() const
```

AST · строки 298–305

```
300 Если (mInterrupter && util::wasInterrupted(mInterrupter))
301   Вызывает thread::cancelGroupExecution()
302   Возвращает true
304 Возвращает false
```

<a id="sym-1874054"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 308 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::cook(VolumeGridT & outGrid,const VolumeGridT & inGrid,double dt)
```

AST · строки 308–345

```
310 Выбор ветви — switch (mIntegrator)
311   Ветка Scheme::SEMI
312     Объявляет — Advect<VolumeGridT, 1, VolumeSamplerT> adv(inGrid, *this);
313     Вызывает adv.cook(outGrid, dt)
314     Выходит из ближайшего цикла или switch — break;
316   Ветка Scheme::MID
317     Объявляет — Advect<VolumeGridT, 2, VolumeSamplerT> adv(inGrid, *this);
318     Вызывает adv.cook(outGrid, dt)
319     Выходит из ближайшего цикла или switch — break;
321   Ветка Scheme::RK3
322     Объявляет — Advect<VolumeGridT, 3, VolumeSamplerT> adv(inGrid, *this);
323     Вызывает adv.cook(outGrid, dt)
324     Выходит из ближайшего цикла или switch — break;
326   Ветка Scheme::RK4
327     Объявляет — Advect<VolumeGridT, 4, VolumeSamplerT> adv(inGrid, *this);
328     Вызывает adv.cook(outGrid, dt)
329     Выходит из ближайшего цикла или switch — break;
331   Ветка Scheme::BFECC
332     Объявляет — Advect<VolumeGridT, 1, VolumeSamplerT> adv(inGrid, *this);
333     Вызывает adv.cook(outGrid, dt)
334     Выходит из ближайшего цикла или switch — break;
336   Ветка Scheme::MAC
337     Объявляет — Advect<VolumeGridT, 1, VolumeSamplerT> adv(inGrid, *this);
338     Вызывает adv.cook(outGrid, dt)
339     Выходит из ближайшего цикла или switch — break;
341   Ветка default
342     Вызывает OPENVDB_THROW(ValueError, "Spatial difference scheme not supported!")
344 Вызывает pruneInactive(outGrid.tree(), mGrainSize>0, mGrainSize)
```

<a id="sym-1874055"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::Advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 375 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::Advect(const VolumeGridT & inGrid,const VolumeAdvection & parent)
```

AST · строки 375–381

```
376 Инициализирует — : mTask(nullptr) , mInGrid(&inGrid) , mVelocityInt(parent.mVelGrid) , mParent(&parent)
380 Пустое тело функции.
```

<a id="sym-1874056"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 382 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::cook(const LeafRangeT & range)
```

AST · строки 382–389

```
384 Если (mParent->mGrainSize > 0)
385   Вызывает tbb::parallel_for(range, *this)
386 Иначе
387   Вызывает (*this)(range)
```

<a id="sym-1874057"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 390 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::operator ()(const LeafRangeT & range) const
```

AST · строки 390–394

```
392 Вызывает OPENVDB_ASSERT(mTask)
393 Вызывает mTask(const_cast<Advect*>(this), range)
```

<a id="sym-1874058"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 395 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::cook(VolumeGridT & outGrid,double time_step)
```

AST · строки 395–431

```
397 Операция — namespace ph = std::placeholders;
399 Вызывает mParent->start("Advecting volume")
400 Объявляет — LeafManagerT manager(outGrid.tree(), mParent->spatialOrder()==2 ? 1 : 0);
401 Объявляет — const LeafRangeT range = manager.leafRange(mParent->mGrainSize);
402 Объявляет — const RealT dt = static_cast<RealT>(-time_step);
403 Если (mParent->mIntegrator == Scheme::MAC)
404   Записывает в mTask значение std::bind(&Advect::rk, ph::_1, ph::_2, dt, 0, mInGrid)
405   Вызывает this->cook(range)
406   Записывает в mTask значение std::bind(&Advect::rk, ph::_1, ph::_2,-dt, 1, &outGrid)
407   Вызывает this->cook(range)
408   Записывает в mTask значение std::bind(&Advect::mac, ph::_1, ph::_2)
409   Вызывает this->cook(range)
410 Иначе
410   Если (mParent->mIntegrator == Scheme::BFECC)
411     Записывает в mTask значение std::bind(&Advect::rk, ph::_1, ph::_2, dt, 0, mInGrid)
412     Вызывает this->cook(range)
413     Записывает в mTask значение std::bind(&Advect::rk, ph::_1, ph::_2,-dt, 1, &outGrid)
414     Вызывает this->cook(range)
415     Записывает в mTask значение std::bind(&Advect::bfecc, ph::_1, ph::_2)
416     Вызывает this->cook(range)
417     Записывает в mTask значение std::bind(&Advect::rk, ph::_1, ph::_2, dt, 1, &outGrid)
418     Вызывает this->cook(range)
419     Вызывает manager.swapLeafBuffer(1)
420   Иначе
421     Записывает в mTask значение std::bind(&Advect::rk, ph::_1, ph::_2, dt, 0, mInGrid)
422     Вызывает this->cook(range)
425 Если (mParent->spatialOrder()==2)
425   Вызывает manager.removeAuxBuffers()
427 Записывает в mTask значение std::bind(&Advect::limiter, ph::_1, ph::_2, dt)
428 Вызывает this->cook(range)
430 Вызывает mParent->stop()
```

<a id="sym-1874059"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::mac

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 433 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::mac(const LeafRangeT & range) const
```

AST · строки 433–455

```
435 Если (mParent->interrupt())
435   Завершает вызов без значения
436 Вызывает OPENVDB_ASSERT( mParent->mIntegrator == Scheme::MAC )
437 Объявляет — AccT acc = mInGrid->getAccessor();
438 Цикл — for (typename LeafRangeT::Iterator leafIter = range.begin(); leafIter; ++leafIter)
439   Объявляет — ValueT* out0 = leafIter.buffer( 0 ).data();
440   Объявляет — const ValueT* out1 = leafIter.buffer( 1 ).data();
441   Объявляет — const LeafNodeT* leaf = acc.probeConstLeaf( leafIter->origin() );
442   Если (leaf != nullptr)
443     Объявляет — const ValueT* in0 = leaf->buffer().data();
444     Цикл — for (VoxelIterT voxelIter = leafIter->beginValueOn(); voxelIter; ++voxelIter)
445       Объявляет — const Index i = voxelIter.pos();
446       Обновляет out0[i] операцией += с RealT(0.5) * ( in0[i] - out1[i] )
448   Иначе
449     Цикл — for (VoxelIterT voxelIter = leafIter->beginValueOn(); voxelIter; ++voxelIter)
450       Объявляет — const Index i = voxelIter.pos();
451       Обновляет out0[i] операцией += с RealT(0.5) * ( acc.getValue(voxelIter.getCoord()) - out1[i] )
```

<a id="sym-1874060"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::bfecc

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 457 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::bfecc(const LeafRangeT & range) const
```

AST · строки 457–479

```
459 Если (mParent->interrupt())
459   Завершает вызов без значения
460 Вызывает OPENVDB_ASSERT( mParent->mIntegrator == Scheme::BFECC )
461 Объявляет — AccT acc = mInGrid->getAccessor();
462 Цикл — for (typename LeafRangeT::Iterator leafIter = range.begin(); leafIter; ++leafIter)
463   Объявляет — ValueT* out0 = leafIter.buffer( 0 ).data();
464   Объявляет — const ValueT* out1 = leafIter.buffer( 1 ).data();
465   Объявляет — const LeafNodeT* leaf = acc.probeConstLeaf(leafIter->origin());
466   Если (leaf != nullptr)
467     Объявляет — const ValueT* in0 = leaf->buffer().data();
468     Цикл — for (VoxelIterT voxelIter = leafIter->beginValueOn(); voxelIter; ++voxelIter)
469       Объявляет — const Index i = voxelIter.pos();
470       Записывает в out0[i] значение RealT(0.5)*( RealT(3)*in0[i] - out1[i] )
472   Иначе
473     Цикл — for (VoxelIterT voxelIter = leafIter->beginValueOn(); voxelIter; ++voxelIter)
474       Объявляет — const Index i = voxelIter.pos();
475       Записывает в out0[i] значение RealT(0.5)*( RealT(3)*acc.getValue(voxelIter.getCoord()) - out1[i] )
```

<a id="sym-1874061"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::rk

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 481 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::rk(const LeafRangeT & range,RealT dt,size_t n,const VolumeGridT * grid) const
```

AST · строки 481–495

```
483 Если (mParent->interrupt())
483   Завершает вызов без значения
484 Объявляет — const math::Transform& xform = mInGrid->transform();
485 Объявляет — AccT acc = grid->getAccessor();
486 Цикл — for (typename LeafRangeT::Iterator leafIter = range.begin(); leafIter; ++leafIter)
487   Объявляет — ValueT* phi = leafIter.buffer( n ).data();
488   Цикл — for (VoxelIterT voxelIter = leafIter->beginValueOn(); voxelIter; ++voxelIter)
489     Объявляет — ValueT& value = phi[voxelIter.pos()];
490     Объявляет — Vec3d wPos = xform.indexToWorld(voxelIter.getCoord());
491     Вызывает mVelocityInt.template rungeKutta<OrderRK, Vec3d>(dt, wPos)
492     Записывает в value значение SamplerT::sample(acc, xform.worldToIndex(wPos))
```

<a id="sym-1874062"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::limiter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeAdvect.h, строка 496 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeAdvection::Advect::limiter(const LeafRangeT & range,RealT dt) const
```

AST · строки 496–532

```
498 Если (mParent->interrupt())
498   Завершает вызов без значения
499 Объявляет — const bool doLimiter = mParent->isLimiterOn();
500 Объявляет — const bool doClamp = mParent->mLimiter == Scheme::CLAMP;
501 Объявляет — ValueT data[2][2][2], vMin, vMax;
502 Объявляет — const math::Transform& xform = mInGrid->transform();
503 Объявляет — AccT acc = mInGrid->getAccessor();
504 Объявляет — const ValueT backg = mInGrid->background();
505 Цикл — for (typename LeafRangeT::Iterator leafIter = range.begin(); leafIter; ++leafIter)
506   Объявляет — ValueT* phi = leafIter.buffer( 0 ).data();
507   Цикл — for (VoxelIterT voxelIter = leafIter->beginValueOn(); voxelIter; ++voxelIter)
508     Объявляет — ValueT& value = phi[voxelIter.pos()];
510     Если ( doLimiter )
511       Вызывает OPENVDB_ASSERT(OrderRK == 1)
512       Объявляет — Vec3d wPos = xform.indexToWorld(voxelIter.getCoord());
513       Вызывает mVelocityInt.template rungeKutta<1, Vec3d>(dt, wPos)
514       Объявляет — Vec3d iPos = xform.worldToIndex(wPos);
515       Объявляет — Coord ijk = Coord::floor( iPos );
516       Вызывает BoxSampler::getValues(data, acc, ijk)
517       Вызывает BoxSampler::extrema(data, vMin, vMax)
518       Если ( doClamp )
519         Записывает в value значение math::Clamp( value, vMin, vMax)
520       Иначе
520         Если (value < vMin || value > vMax )
521           Обновляет iPos операцией -= с Vec3R(ijk[0], ijk[1], ijk[2])
522           Записывает в value значение BoxSampler::trilinearInterpolation( data, iPos )
526     Если (math::isApproxEqual(value, backg, math::Delta<ValueT>::value()))
527       Записывает в value значение backg
528       Вызывает leafIter->setValueOff( voxelIter.pos() )
```

<a id="sym-1874063"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volumeToMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 56 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volumeToMesh(const GridType & grid,std::vector<Vec3s> & points,std::vector<Vec4I> & quads,double isovalue=0.0)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874266)

<a id="sym-1874064"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volumeToMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 85 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volumeToMesh(const GridType & grid,std::vector<Vec3s> & points,std::vector<Vec3I> & triangles,std::vector<Vec4I> & quads,double isovalue=0.0,double adaptivity=0.0,bool relaxDisorientedTriangles=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874265)

<a id="sym-1874065"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::PolygonPool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 107 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::PolygonPool()
```

[Разбор связанной реализации](symbols-1875.md#sym-1874250)

<a id="sym-1874066"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::PolygonPool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 108 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::PolygonPool(const size_t numQuads,const size_t numTriangles)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874251)

<a id="sym-1874067"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 110 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::copy(const PolygonPool & rhs)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874252)

<a id="sym-1874068"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::resetQuads

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 112 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::resetQuads(size_t size)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874253)

<a id="sym-1874069"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::clearQuads

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 113 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::clearQuads()
```

[Разбор связанной реализации](symbols-1875.md#sym-1874254)

<a id="sym-1874070"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::resetTriangles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 115 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::resetTriangles(size_t size)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874255)

<a id="sym-1874071"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::clearTriangles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 116 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::clearTriangles()
```

[Разбор связанной реализации](symbols-1875.md#sym-1874256)

<a id="sym-1874072"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::numQuads

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 121 · function

```
const size_t & openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::numQuads() const
```

Границы Ctags · строки 121–121

```
121 Возвращает mNumQuads
```

<a id="sym-1874073"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::quad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 123 · function

```
openvdb::Vec4I & openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::quad(size_t n)
```

Возвращает результат индексирования mQuads значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mQuads.

Границы Ctags · строки 123–123

```
123 Возвращает mQuads[n]
```

<a id="sym-1874074"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::quad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 124 · function

```
const openvdb::Vec4I & openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::quad(size_t n) const
```

Возвращает результат индексирования mQuads значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mQuads.

Границы Ctags · строки 124–124

```
124 Возвращает mQuads[n]
```

<a id="sym-1874075"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::numTriangles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 127 · function

```
const size_t & openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::numTriangles() const
```

Границы Ctags · строки 127–127

```
127 Возвращает mNumTriangles
```

<a id="sym-1874076"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::triangle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 129 · function

```
openvdb::Vec3I & openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::triangle(size_t n)
```

Возвращает результат индексирования mTriangles значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mTriangles.

Границы Ctags · строки 129–129

```
129 Возвращает mTriangles[n]
```

<a id="sym-1874077"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::triangle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 130 · function

```
const openvdb::Vec3I & openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::triangle(size_t n) const
```

Возвращает результат индексирования mTriangles значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mTriangles.

Границы Ctags · строки 130–130

```
130 Возвращает mTriangles[n]
```

<a id="sym-1874078"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::quadFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 135 · function

```
char & openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::quadFlags(size_t n)
```

Возвращает результат индексирования mQuadFlags значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mQuadFlags.

Границы Ctags · строки 135–135

```
135 Возвращает mQuadFlags[n]
```

<a id="sym-1874079"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::quadFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 136 · function

```
const char & openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::quadFlags(size_t n) const
```

Возвращает результат индексирования mQuadFlags значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mQuadFlags.

Границы Ctags · строки 136–136

```
136 Возвращает mQuadFlags[n]
```

<a id="sym-1874080"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::triangleFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 138 · function

```
char & openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::triangleFlags(size_t n)
```

Возвращает результат индексирования mTriangleFlags значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mTriangleFlags.

Границы Ctags · строки 138–138

```
138 Возвращает mTriangleFlags[n]
```

<a id="sym-1874081"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::triangleFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 139 · function

```
const char & openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::triangleFlags(size_t n) const
```

Возвращает результат индексирования mTriangleFlags значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mTriangleFlags.

Границы Ctags · строки 139–139

```
139 Возвращает mTriangleFlags[n]
```

<a id="sym-1874082"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::trimQuads

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 145 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::trimQuads(const size_t n,bool reallocate=false)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874257)

<a id="sym-1874083"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::trimTrinagles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 146 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::trimTrinagles(const size_t n,bool reallocate=false)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874258)

<a id="sym-1874084"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 150 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::operator =(const PolygonPool &)
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1874085"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::VolumeToMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 177 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::VolumeToMesh(double isovalue=0,double adaptivity=0,bool relaxDisorientedTriangles=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874259)

Комментарий исходника

```
@param isovalue                   Determines which isosurface to mesh.
@param adaptivity                 Adaptivity threshold [0 to 1]
@param relaxDisorientedTriangles  Toggle relaxing disoriented triangles during
adaptive meshing.
```

<a id="sym-1874086"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::pointListSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 184 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::pointListSize() const
```

AST · строки 184–184

```
184 Возвращает mPointListSize
```

<a id="sym-1874087"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::pointList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 185 · function

```
PointList & openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::pointList()
```

Границы Ctags · строки 185–185

```
185 Возвращает mPoints
```

<a id="sym-1874088"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::pointList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 186 · function

```
const PointList & openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::pointList() const
```

Границы Ctags · строки 186–186

```
186 Возвращает mPoints
```

<a id="sym-1874089"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::polygonPoolListSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 188 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::polygonPoolListSize() const
```

AST · строки 188–188

```
188 Возвращает mPolygonPoolListSize
```

<a id="sym-1874090"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::polygonPoolList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 189 · function

```
PolygonPoolList & openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::polygonPoolList()
```

Границы Ctags · строки 189–189

```
189 Возвращает mPolygons
```

<a id="sym-1874091"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::polygonPoolList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 190 · function

```
const PolygonPoolList & openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::polygonPoolList() const
```

Границы Ctags · строки 190–190

```
190 Возвращает mPolygons
```

<a id="sym-1874092"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::pointFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 192 · function

```
std::vector<uint8_t> & openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::pointFlags()
```

Границы Ctags · строки 192–192

```
192 Возвращает mPointFlags
```

<a id="sym-1874093"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::pointFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 193 · function

```
const std::vector<uint8_t> & openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::pointFlags() const
```

Границы Ctags · строки 193–193

```
193 Возвращает mPointFlags
```

<a id="sym-1874094"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 203 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::operator ()(const InputGridType &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874264)

Комментарий исходника

```
@brief Main call
@note Call with scalar typed grid.
```

<a id="sym-1874095"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setRefGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 230 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setRefGrid(const GridBase::ConstPtr & grid,double secAdaptivity=0)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874260)

Комментарий исходника

```
@brief  When surfacing fractured SDF fragments, the original unfractured
SDF grid can be used to eliminate seam lines and tag polygons that are
coincident with the reference surface with the @c POLYFLAG_EXTERIOR
flag and polygons that are in proximity to the seam lines with the
@c POLYFLAG_FRACTURE_SEAM flag. (The performance cost for using this
reference based scheme compared to the regular meshing scheme is
approximately 15% for the first fragment and neglect-able for
subsequent fragments.)

@note   Attributes from the original asset such as uv coordinates, normals etc.
are typically transferred to polygons that are marked with the
@c POLYFLAG_EXTERIOR flag. Polygons that are not marked with this flag
are interior to reference surface and might need projected UV coordinates
or a different material. Polygons marked as @c POLYFLAG_FRACTURE_SEAM can
be used to drive secondary elements such as debris and dust in a FX pipeline.

@param  grid            reference surface grid of @c GridT type.
@param  secAdaptivity   Secondary adaptivity threshold [0 to 1]. Used in regions
that do not exist in the reference grid. (Parts of the
fragment surface that are not coincident with the
reference surface.)
```

<a id="sym-1874096"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setSurfaceMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 236 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setSurfaceMask(const GridBase::ConstPtr & mask,bool invertMask=false)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874261)

Комментарий исходника

```
@param mask A boolean grid whose active topology defines the region to mesh.
@param invertMask Toggle to mesh the complement of the mask.
@note The mask's tree configuration has to match @c GridT's tree configuration.
```

<a id="sym-1874097"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setSpatialAdaptivity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 240 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setSpatialAdaptivity(const GridBase::ConstPtr & grid)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874262)

Комментарий исходника

```
@param grid A scalar grid used as a spatial multiplier for the adaptivity threshold.
@note The grid's tree configuration has to match @c GridT's tree configuration.
```

<a id="sym-1874098"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setAdaptivityMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 245 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setAdaptivityMask(const TreeBase::ConstPtr & tree)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874263)

Комментарий исходника

```
@param tree A boolean tree whose active topology defines the adaptivity mask.
@note The tree configuration has to match @c GridT's tree configuration.
```

<a id="sym-1874099"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::VolumeToMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 249 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::VolumeToMesh(const VolumeToMesh &)
```

Комментарий исходника

```
Disallow copying
```

<a id="sym-1874100"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 250 · prototype

```
VolumeToMesh & openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::operator =(const VolumeToMesh &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1874101"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::findFeaturePoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 280 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::tools::findFeaturePoint(const std::vector<Vec3d> & points,const std::vector<Vec3d> & normals)
```

AST · строки 280–368

```
284 Операция — using Mat3d = math::Mat3d;
286 Объявляет — Vec3d avgPos(0.0);
288 Если (points.empty())
288   Возвращает avgPos
290 Цикл — for (size_t n = 0, N = points.size(); n < N; ++n)
291   Обновляет avgPos операцией += с points[n]
294 Обновляет avgPos операцией /= с double(points.size())
298 Объявляет — double m00=0,m01=0,m02=0, m11=0,m12=0, m22=0;
303 Объявляет — Vec3d rhs(0.0);
305 Цикл — for (size_t n = 0, N = points.size(); n < N; ++n)
307   Объявляет — const Vec3d& n_ref = normals[n];
310   Обновляет m00 операцией += с n_ref[0] * n_ref[0]
311   Обновляет m11 операцией += с n_ref[1] * n_ref[1]
312   Обновляет m22 операцией += с n_ref[2] * n_ref[2]
314   Обновляет m01 операцией += с n_ref[0] * n_ref[1]
315   Обновляет m02 операцией += с n_ref[0] * n_ref[2]
316   Обновляет m12 операцией += с n_ref[1] * n_ref[2]
319   Обновляет rhs операцией += с n_ref * n_ref.dot(points[n] - avgPos)
322 Объявляет — Mat3d A(m00,m01,m02, m01,m11,m12, m02,m12,m22);
339 Объявляет — math::Mat3d eigenVectors;
340 Объявляет — Vec3d eigenValues;
342 Вызывает diagonalizeSymmetricMatrix(A, eigenVectors, eigenValues, 300)
344 Объявляет — Mat3d D = Mat3d::identity();
347 Объявляет — double tolerance = std::max(std::abs(eigenValues[0]), std::abs(eigenValues[1]));
348 Записывает в tolerance значение std::max(tolerance, std::abs(eigenValues[2]))
349 Обновляет tolerance операцией *= с 0.01
351 Объявляет — int clamped = 0;
352 Цикл — for (int i = 0; i < 3; ++i )
353   Если (std::abs(eigenValues[i]) < tolerance)
354     Записывает в D[i][i] значение 0.0
355     Операция — ++clamped
356   Иначе
357     Записывает в D[i][i] значение 1.0 / eigenValues[i]
362 Если (clamped < 3)
363   Объявляет — Mat3d pseudoInv = eigenVectors * D * eigenVectors.transpose();
364   Возвращает avgPos + pseudoInv * rhs
367 Возвращает avgPos
```

<a id="sym-1874102"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::FillArray::FillArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 384 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::FillArray::FillArray(ValueType * array,const ValueType & v)
```

AST · строки 384–384

```
384 Инициализирует — : mArray(array), mValue(v)
384 Пустое тело функции.
```

<a id="sym-1874103"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::FillArray::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 386 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::FillArray::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 386–391

```
387 Объявляет — const ValueType v = mValue;
388 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
389   Записывает в mArray[n] значение v
```

<a id="sym-1874104"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::fillArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 400 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::fillArray(ValueType * array,const ValueType & val,const size_t length)
```

AST · строки 400–406

```
402 Объявляет — const auto grainSize = std::max<size_t>( length / tbb::this_task_arena::max_concurrency(), 1024);
404 Объявляет — const tbb::blocked_range<size_t> range(0, length, grainSize);
405 Вызывает tbb::parallel_for(range, FillArray<ValueType>(array, val), tbb::simple_partitioner())
```

<a id="sym-1874105"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isPlanarQuad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 532 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isPlanarQuad(const Vec3d & p0,const Vec3d & p1,const Vec3d & p2,const Vec3d & p3,const double epsilon=0.001)
```

AST · строки 532–558

```
538 Объявляет — Vec3d normal = (p2-p0).cross(p1-p3);
539 Вызывает normal.normalize()
540 Объявляет — const Vec3d centroid = (p0 + p1 + p2 + p3);
541 Объявляет — const double d = centroid.dot(normal) * 0.25;
545 Объявляет — double absDist = std::abs(p0.dot(normal) - d);
546 Если (absDist > epsilon)
546   Возвращает false
548 Записывает в absDist значение std::abs(p1.dot(normal) - d)
549 Если (absDist > epsilon)
549   Возвращает false
551 Записывает в absDist значение std::abs(p2.dot(normal) - d)
552 Если (absDist > epsilon)
552   Возвращает false
554 Записывает в absDist значение std::abs(p3.dot(normal) - d)
555 Если (absDist > epsilon)
555   Возвращает false
557 Возвращает true
```

<a id="sym-1874106"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::packPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 574 · function

```
uint32_t openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::packPoint(const Vec3d & v)
```

AST · строки 574–587

```
576 Объявляет — uint32_t data = 0;
579 Вызывает OPENVDB_ASSERT(!(v.x() > 1.0) && !(v.y() > 1.0) && !(v.z() > 1.0))
580 Вызывает OPENVDB_ASSERT(!(v.x() < 0.0) && !(v.y() < 0.0) && !(v.z() < 0.0))
582 Обновляет data операцией |= с (uint32_t(v.x() * 1023.0) & MASK_FIRST_10_BITS) << 20
583 Обновляет data операцией |= с (uint32_t(v.y() * 1023.0) & MASK_FIRST_10_BITS) << 10
584 Обновляет data операцией |= с (uint32_t(v.z() * 1023.0) & MASK_FIRST_10_BITS)
586 Возвращает data
```

<a id="sym-1874107"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::unpackPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 590 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::unpackPoint(uint32_t data)
```

AST · строки 590–600

```
592 Объявляет — Vec3d v;
593 Записывает в v.z() значение double(data & MASK_FIRST_10_BITS) * 0.0009775171
594 Записывает в data значение data >> 10
595 Записывает в v.y() значение double(data & MASK_FIRST_10_BITS) * 0.0009775171
596 Записывает в data значение data >> 10
597 Записывает в v.x() значение double(data & MASK_FIRST_10_BITS) * 0.0009775171
599 Возвращает v
```

<a id="sym-1874108"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isBoolValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 607 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isBoolValue()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 607–607

```
607 Возвращает false
```

<a id="sym-1874109"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isBoolValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 610 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isBoolValue()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 610–610

```
610 Возвращает true
```

<a id="sym-1874110"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isInsideValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 613 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isInsideValue(T value,T isovalue)
```

Результат определяет оператор < для левого операнда value и правого операнда isovalue.

AST · строки 613–613

```
613 Возвращает value < isovalue
```

<a id="sym-1874111"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isInsideValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 616 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isInsideValue(bool value,bool)
```

AST · строки 616–616

```
616 Возвращает value
```

<a id="sym-1874112"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafBufferAccessor::LeafBufferAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 626 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafBufferAccessor::LeafBufferAccessor(const LeafT & leaf)
```

AST · строки 626–626

```
626 Инициализирует — : mData(leaf.buffer().data())
626 Пустое тело функции.
```

<a id="sym-1874113"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafBufferAccessor::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 627 · function

```
T openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafBufferAccessor::get(const Index idx) const
```

Возвращает результат индексирования mData значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

AST · строки 627–627

```
627 Возвращает mData[idx]
```

<a id="sym-1874114"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafBufferAccessor::LeafBufferAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 635 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafBufferAccessor::LeafBufferAccessor(const LeafT & leaf)
```

AST · строки 635–635

```
635 Инициализирует — : mLeaf(leaf)
635 Пустое тело функции.
```

<a id="sym-1874115"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafBufferAccessor::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 636 · function

```
T openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafBufferAccessor::get(const Index idx) const
```

Возвращает результат mLeaf.getValue с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–636

```
636 Возвращает mLeaf.getValue(idx)
```

<a id="sym-1874116"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isInternalLeafCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 643 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isInternalLeafCoord(const Coord & ijk)
```

AST · строки 643–649

```
645 Возвращает ijk[0] < int(LeafT::DIM - 1) && ijk[1] < int(LeafT::DIM - 1) && ijk[2] < int(LeafT::DIM - 1)
```

<a id="sym-1874117"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::getCellVertexValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 655 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::getCellVertexValues(const AccessorT & accessor,Coord ijk,std::array<ValueT,8> & values)
```

AST · строки 655–674

```
659 Записывает в values[0] значение ValueT(accessor.getValue(ijk))
660 Операция — ++ijk[0]
661 Записывает в values[1] значение ValueT(accessor.getValue(ijk))
662 Операция — ++ijk[2]
663 Записывает в values[2] значение ValueT(accessor.getValue(ijk))
664 Операция — --ijk[0]
665 Записывает в values[3] значение ValueT(accessor.getValue(ijk))
666 Операция — --ijk[2]
666 Операция — ++ijk[1]
667 Записывает в values[4] значение ValueT(accessor.getValue(ijk))
668 Операция — ++ijk[0]
669 Записывает в values[5] значение ValueT(accessor.getValue(ijk))
670 Операция — ++ijk[2]
671 Записывает в values[6] значение ValueT(accessor.getValue(ijk))
672 Операция — --ijk[0]
673 Записывает в values[7] значение ValueT(accessor.getValue(ijk))
```

<a id="sym-1874118"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::getCellVertexValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 680 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::getCellVertexValues(const LeafT & leaf,const Index offset,std::array<ValueT,8> & values)
```

AST · строки 680–694

```
684 Объявляет — const LeafBufferAccessor<LeafT> acc(leaf);
686 Записывает в values[0] значение ValueT(acc.get(offset))
687 Записывает в values[3] значение ValueT(acc.get(offset + 1))
688 Записывает в values[4] значение ValueT(acc.get(offset + LeafT::DIM))
689 Записывает в values[7] значение ValueT(acc.get(offset + LeafT::DIM + 1))
690 Записывает в values[1] значение ValueT(acc.get(offset + (LeafT::DIM * LeafT::DIM)))
691 Записывает в values[2] значение ValueT(acc.get(offset + (LeafT::DIM * LeafT::DIM) + 1))
692 Записывает в values[5] значение ValueT(acc.get(offset + (LeafT::DIM * LeafT::DIM) + LeafT::DIM))
693 Записывает в values[6] значение ValueT(acc.get(offset + (LeafT::DIM * LeafT::DIM) + LeafT::DIM + 1))
```

<a id="sym-1874119"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeSignFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 699 · function

```
uint8_t openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeSignFlags(const std::array<ValueType,8> & values,const ValueType iso)
```

AST · строки 699–711

```
701 Объявляет — unsigned signs = 0;
702 Обновляет signs операцией |= с isInsideValue(values[0], iso) ? 1u : 0u
703 Обновляет signs операцией |= с isInsideValue(values[1], iso) ? 2u : 0u
704 Обновляет signs операцией |= с isInsideValue(values[2], iso) ? 4u : 0u
705 Обновляет signs операцией |= с isInsideValue(values[3], iso) ? 8u : 0u
706 Обновляет signs операцией |= с isInsideValue(values[4], iso) ? 16u : 0u
707 Обновляет signs операцией |= с isInsideValue(values[5], iso) ? 32u : 0u
708 Обновляет signs операцией |= с isInsideValue(values[6], iso) ? 64u : 0u
709 Обновляет signs операцией |= с isInsideValue(values[7], iso) ? 128u : 0u
710 Возвращает uint8_t(signs)
```

<a id="sym-1874120"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalCellSigns

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 718 · function

```
uint8_t openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalCellSigns(const AccessorT & accessor,const Coord & ijk,typename AccessorT::ValueType iso)
```

AST · строки 718–738

```
720 Объявляет — unsigned signs = 0;
721 Объявляет — Coord coord = ijk;
722 Если (isInsideValue(accessor.getValue(coord), iso))
722   Обновляет signs операцией |= с 1u
723 Обновляет coord[0] операцией += с 1
724 Если (isInsideValue(accessor.getValue(coord), iso))
724   Обновляет signs операцией |= с 2u
725 Обновляет coord[2] операцией += с 1
726 Если (isInsideValue(accessor.getValue(coord), iso))
726   Обновляет signs операцией |= с 4u
727 Записывает в coord[0] значение ijk[0]
728 Если (isInsideValue(accessor.getValue(coord), iso))
728   Обновляет signs операцией |= с 8u
729 Обновляет coord[1] операцией += с 1
729 Записывает в coord[2] значение ijk[2]
730 Если (isInsideValue(accessor.getValue(coord), iso))
730   Обновляет signs операцией |= с 16u
731 Обновляет coord[0] операцией += с 1
732 Если (isInsideValue(accessor.getValue(coord), iso))
732   Обновляет signs операцией |= с 32u
733 Обновляет coord[2] операцией += с 1
734 Если (isInsideValue(accessor.getValue(coord), iso))
734   Обновляет signs операцией |= с 64u
735 Записывает в coord[0] значение ijk[0]
736 Если (isInsideValue(accessor.getValue(coord), iso))
736   Обновляет signs операцией |= с 128u
737 Возвращает uint8_t(signs)
```

<a id="sym-1874121"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalCellSigns

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 745 · function

```
uint8_t openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalCellSigns(const LeafT & leaf,const Index offset,typename LeafT::ValueType iso)
```

AST · строки 745–759

```
747 Объявляет — const LeafBufferAccessor<LeafT> acc(leaf);
749 Объявляет — unsigned signs = 0;
750 Если (isInsideValue(acc.get(offset), iso))
750   Обновляет signs операцией |= с 1u
751 Если (isInsideValue(acc.get(offset + (LeafT::DIM * LeafT::DIM)), iso))
751   Обновляет signs операцией |= с 2u
752 Если (isInsideValue(acc.get(offset + (LeafT::DIM * LeafT::DIM) + 1), iso))
752   Обновляет signs операцией |= с 4u
753 Если (isInsideValue(acc.get(offset + 1), iso))
753   Обновляет signs операцией |= с 8u
754 Если (isInsideValue(acc.get(offset + LeafT::DIM), iso))
754   Обновляет signs операцией |= с 16u
755 Если (isInsideValue(acc.get(offset + (LeafT::DIM * LeafT::DIM) + LeafT::DIM), iso))
755   Обновляет signs операцией |= с 32u
756 Если (isInsideValue(acc.get(offset + (LeafT::DIM * LeafT::DIM) + LeafT::DIM + 1), iso))
756   Обновляет signs операцией |= с 64u
757 Если (isInsideValue(acc.get(offset + LeafT::DIM + 1), iso))
757   Обновляет signs операцией |= с 128u
758 Возвращает uint8_t(signs)
```

<a id="sym-1874122"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::correctCellSigns

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 766 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::correctCellSigns(uint8_t & signs,const uint8_t face,const AccessorT & acc,Coord ijk,const typename AccessorT::ValueType iso)
```

AST · строки 766–800

```
772 Выбор ветви — switch (int(face))
773   Ветка 1
774     Обновляет ijk[2] операцией -= с 1
775     Если (sAmbiguousFace[evalCellSigns(acc, ijk, iso)] == 3)
775       Записывает в signs значение uint8_t(~signs)
776     Выходит из ближайшего цикла или switch — break;
777   Ветка 2
778     Обновляет ijk[0] операцией += с 1
779     Если (sAmbiguousFace[evalCellSigns(acc, ijk, iso)] == 4)
779       Записывает в signs значение uint8_t(~signs)
780     Выходит из ближайшего цикла или switch — break;
781   Ветка 3
782     Обновляет ijk[2] операцией += с 1
783     Если (sAmbiguousFace[evalCellSigns(acc, ijk, iso)] == 1)
783       Записывает в signs значение uint8_t(~signs)
784     Выходит из ближайшего цикла или switch — break;
785   Ветка 4
786     Обновляет ijk[0] операцией -= с 1
787     Если (sAmbiguousFace[evalCellSigns(acc, ijk, iso)] == 2)
787       Записывает в signs значение uint8_t(~signs)
788     Выходит из ближайшего цикла или switch — break;
789   Ветка 5
790     Обновляет ijk[1] операцией -= с 1
791     Если (sAmbiguousFace[evalCellSigns(acc, ijk, iso)] == 6)
791       Записывает в signs значение uint8_t(~signs)
792     Выходит из ближайшего цикла или switch — break;
793   Ветка 6
794     Обновляет ijk[1] операцией += с 1
795     Если (sAmbiguousFace[evalCellSigns(acc, ijk, iso)] == 5)
795       Записывает в signs значение uint8_t(~signs)
796     Выходит из ближайшего цикла или switch — break;
797   Ветка default
798     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1874123"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isNonManifold

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 805 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isNonManifold(const AccessorT & accessor,const Coord & ijk,typename AccessorT::ValueType isovalue,const int dim)
```

AST · строки 805–948

```
808 Объявляет — const int hDim = dim >> 1;
809 Объявляет — bool m, p[8];
811 Объявляет — Coord coord = ijk;
812 Записывает в p[0] значение isInsideValue(accessor.getValue(coord), isovalue)
813 Обновляет coord[0] операцией += с dim
814 Записывает в p[1] значение isInsideValue(accessor.getValue(coord), isovalue)
815 Обновляет coord[2] операцией += с dim
816 Записывает в p[2] значение isInsideValue(accessor.getValue(coord), isovalue)
817 Записывает в coord[0] значение ijk[0]
818 Записывает в p[3] значение isInsideValue(accessor.getValue(coord), isovalue)
819 Обновляет coord[1] операцией += с dim
819 Записывает в coord[2] значение ijk[2]
820 Записывает в p[4] значение isInsideValue(accessor.getValue(coord), isovalue)
821 Обновляет coord[0] операцией += с dim
822 Записывает в p[5] значение isInsideValue(accessor.getValue(coord), isovalue)
823 Обновляет coord[2] операцией += с dim
824 Записывает в p[6] значение isInsideValue(accessor.getValue(coord), isovalue)
825 Записывает в coord[0] значение ijk[0]
826 Записывает в p[7] значение isInsideValue(accessor.getValue(coord), isovalue)
829 Объявляет — unsigned signs = 0;
830 Если (p[0])
830   Обновляет signs операцией |= с 1u
831 Если (p[1])
831   Обновляет signs операцией |= с 2u
832 Если (p[2])
832   Обновляет signs операцией |= с 4u
833 Если (p[3])
833   Обновляет signs операцией |= с 8u
834 Если (p[4])
834   Обновляет signs операцией |= с 16u
835 Если (p[5])
835   Обновляет signs операцией |= с 32u
836 Если (p[6])
836   Обновляет signs операцией |= с 64u
837 Если (p[7])
837   Обновляет signs операцией |= с 128u
838 Если (!sAdaptable[signs])
838   Возвращает true
843 Объявляет — const int i = ijk[0], ip = ijk[0] + hDim, ipp = ijk[0] + dim;
844 Объявляет — const int j = ijk[1], jp = ijk[1] + hDim, jpp = ijk[1] + dim;
845 Объявляет — const int k = ijk[2], kp = ijk[2] + hDim, kpp = ijk[2] + dim;
848 Вызывает coord.reset(ip, j, k)
849 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
850 Если (p[0] != m && p[1] != m)
850   Возвращает true
853 Вызывает coord.reset(ipp, j, kp)
854 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
855 Если (p[1] != m && p[2] != m)
855   Возвращает true
858 Вызывает coord.reset(ip, j, kpp)
859 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
860 Если (p[2] != m && p[3] != m)
860   Возвращает true
863 Вызывает coord.reset(i, j, kp)
864 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
865 Если (p[0] != m && p[3] != m)
865   Возвращает true
868 Вызывает coord.reset(ip, jpp, k)
869 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
870 Если (p[4] != m && p[5] != m)
870   Возвращает true
873 Вызывает coord.reset(ipp, jpp, kp)
874 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
875 Если (p[5] != m && p[6] != m)
875   Возвращает true
878 Вызывает coord.reset(ip, jpp, kpp)
879 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
880 Если (p[6] != m && p[7] != m)
880   Возвращает true
883 Вызывает coord.reset(i, jpp, kp)
884 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
885 Если (p[7] != m && p[4] != m)
885   Возвращает true
888 Вызывает coord.reset(i, jp, k)
889 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
890 Если (p[0] != m && p[4] != m)
890   Возвращает true
893 Вызывает coord.reset(ipp, jp, k)
894 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
895 Если (p[1] != m && p[5] != m)
895   Возвращает true
898 Вызывает coord.reset(ipp, jp, kpp)
899 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
900 Если (p[2] != m && p[6] != m)
900   Возвращает true
904 Вызывает coord.reset(i, jp, kpp)
905 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
906 Если (p[3] != m && p[7] != m)
906   Возвращает true
912 Вызывает coord.reset(ip, jp, k)
913 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
914 Если (p[0] != m && p[1] != m && p[4] != m && p[5] != m)
914   Возвращает true
917 Вызывает coord.reset(ipp, jp, kp)
918 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
919 Если (p[1] != m && p[2] != m && p[5] != m && p[6] != m)
919   Возвращает true
922 Вызывает coord.reset(ip, jp, kpp)
923 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
924 Если (p[2] != m && p[3] != m && p[6] != m && p[7] != m)
924   Возвращает true
927 Вызывает coord.reset(i, jp, kp)
928 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
929 Если (p[0] != m && p[3] != m && p[4] != m && p[7] != m)
929   Возвращает true
932 Вызывает coord.reset(ip, j, kp)
933 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
934 Если (p[0] != m && p[1] != m && p[2] != m && p[3] != m)
934   Возвращает true
937 Вызывает coord.reset(ip, jpp, kp)
938 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
939 Если (p[4] != m && p[5] != m && p[6] != m && p[7] != m)
939   Возвращает true
942 Вызывает coord.reset(ip, jp, kp)
943 Записывает в m значение isInsideValue(accessor.getValue(coord), isovalue)
944 Если (p[0] != m && p[1] != m && p[2] != m && p[3] != m && p[4] != m && p[5] != m && p[6] != m && p[7] != m)
945   Возвращает true
947 Возвращает false
```

<a id="sym-1874124"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::mergeVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 956 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::mergeVoxels(LeafType & leaf,const Coord & start,const int dim,const int regionId)
```

AST · строки 956–968

```
958 Объявляет — Coord ijk;
959 Объявляет — const Coord end = start.offsetBy(dim);
961 Цикл — for (ijk[0] = start[0]; ijk[0] < end[0]; ++ijk[0])
962   Цикл — for (ijk[1] = start[1]; ijk[1] < end[1]; ++ijk[1])
963     Цикл — for (ijk[2] = start[2]; ijk[2] < end[2]; ++ijk[2])
964       Вызывает leaf.setValueOnly(ijk, regionId)
```

<a id="sym-1874125"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isMergeable

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 975 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::isMergeable(const LeafType & leaf,const Coord & start,const int dim,typename LeafType::ValueType::value_type adaptivity)
```

AST · строки 975–1005

```
980 Если (adaptivity < 1e-6)
980   Возвращает false
982 Операция — using VecT = typename LeafType::ValueType;
983 Объявляет — Coord ijk;
984 Объявляет — const Coord end = start.offsetBy(dim);
986 Объявляет — std::vector<VecT> norms;
987 Цикл — for (ijk[0] = start[0]; ijk[0] < end[0]; ++ijk[0])
988   Цикл — for (ijk[1] = start[1]; ijk[1] < end[1]; ++ijk[1])
989     Цикл — for (ijk[2] = start[2]; ijk[2] < end[2]; ++ijk[2])
990       Если (!leaf.isValueOn(ijk))
990         Переходит к следующей итерации — continue;
991       Вызывает norms.push_back(leaf.getValue(ijk))
996 Объявляет — const size_t N = norms.size();
997 Цикл — for (size_t ni = 0; ni < N; ++ni)
998   Объявляет — VecT n_i = norms[ni];
999   Цикл — for (size_t nj = 0; nj < N; ++nj)
1000     Объявляет — VecT n_j = norms[nj];
1001     Если ((1.0 - n_i.dot(n_j)) > adaptivity)
1001       Возвращает false
1004 Возвращает true
```

<a id="sym-1874126"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalZeroCrossing

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1012 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalZeroCrossing(double v0,double v1,double iso)
```

AST · строки 1012–1012

```
1012 Возвращает (iso - v0) / (v1 - v0)
```

<a id="sym-1874127"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computePoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1017 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computePoint(const std::array<double,8> & values,const unsigned char signs,const unsigned char edgeGroup,const double iso)
```

AST · строки 1017–1103

```
1022 Объявляет — Vec3d avg(0.0, 0.0, 0.0);
1023 Объявляет — int samples = 0;
1025 Если (sEdgeGroupTable[signs][1] == edgeGroup)
1026   Обновляет avg[0] операцией += с evalZeroCrossing(values[0], values[1], iso)
1027   Операция — ++samples
1030 Если (sEdgeGroupTable[signs][2] == edgeGroup)
1031   Обновляет avg[0] операцией += с 1.0
1032   Обновляет avg[2] операцией += с evalZeroCrossing(values[1], values[2], iso)
1033   Операция — ++samples
1036 Если (sEdgeGroupTable[signs][3] == edgeGroup)
1037   Обновляет avg[0] операцией += с evalZeroCrossing(values[3], values[2], iso)
1038   Обновляет avg[2] операцией += с 1.0
1039   Операция — ++samples
1042 Если (sEdgeGroupTable[signs][4] == edgeGroup)
1043   Обновляет avg[2] операцией += с evalZeroCrossing(values[0], values[3], iso)
1044   Операция — ++samples
1047 Если (sEdgeGroupTable[signs][5] == edgeGroup)
1048   Обновляет avg[0] операцией += с evalZeroCrossing(values[4], values[5], iso)
1049   Обновляет avg[1] операцией += с 1.0
1050   Операция — ++samples
1053 Если (sEdgeGroupTable[signs][6] == edgeGroup)
1054   Обновляет avg[0] операцией += с 1.0
1055   Обновляет avg[1] операцией += с 1.0
1056   Обновляет avg[2] операцией += с evalZeroCrossing(values[5], values[6], iso)
1057   Операция — ++samples
1060 Если (sEdgeGroupTable[signs][7] == edgeGroup)
1061   Обновляет avg[0] операцией += с evalZeroCrossing(values[7], values[6], iso)
1062   Обновляет avg[1] операцией += с 1.0
1063   Обновляет avg[2] операцией += с 1.0
1064   Операция — ++samples
1067 Если (sEdgeGroupTable[signs][8] == edgeGroup)
1068   Обновляет avg[1] операцией += с 1.0
1069   Обновляет avg[2] операцией += с evalZeroCrossing(values[4], values[7], iso)
1070   Операция — ++samples
1073 Если (sEdgeGroupTable[signs][9] == edgeGroup)
1074   Обновляет avg[1] операцией += с evalZeroCrossing(values[0], values[4], iso)
1075   Операция — ++samples
1078 Если (sEdgeGroupTable[signs][10] == edgeGroup)
1079   Обновляет avg[0] операцией += с 1.0
1080   Обновляет avg[1] операцией += с evalZeroCrossing(values[1], values[5], iso)
1081   Операция — ++samples
1084 Если (sEdgeGroupTable[signs][11] == edgeGroup)
1085   Обновляет avg[0] операцией += с 1.0
1086   Обновляет avg[1] операцией += с evalZeroCrossing(values[2], values[6], iso)
1087   Обновляет avg[2] операцией += с 1.0
1088   Операция — ++samples
1091 Если (sEdgeGroupTable[signs][12] == edgeGroup)
1092   Обновляет avg[1] операцией += с evalZeroCrossing(values[3], values[7], iso)
1093   Обновляет avg[2] операцией += с 1.0
1094   Операция — ++samples
1097 Если (samples > 1)
1098   Объявляет — const double w = 1.0 / double(samples);
1099   Обновляет avg операцией *= с w
1102 Возвращает avg
```

<a id="sym-1874128"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeMaskedPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1109 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeMaskedPoint(Vec3d & avg,const std::array<double,8> & values,const unsigned char signs,const unsigned char signsMask,const unsigned char edgeGroup,const double iso)
```

AST · строки 1109–1209

```
1116 Записывает в avg значение Vec3d(0.0, 0.0, 0.0)
1117 Объявляет — int samples = 0;
1119 Если (sEdgeGroupTable[signs][1] == edgeGroup && sEdgeGroupTable[signsMask][1] == 0)
1121   Обновляет avg[0] операцией += с evalZeroCrossing(values[0], values[1], iso)
1122   Операция — ++samples
1125 Если (sEdgeGroupTable[signs][2] == edgeGroup && sEdgeGroupTable[signsMask][2] == 0)
1127   Обновляет avg[0] операцией += с 1.0
1128   Обновляет avg[2] операцией += с evalZeroCrossing(values[1], values[2], iso)
1129   Операция — ++samples
1132 Если (sEdgeGroupTable[signs][3] == edgeGroup && sEdgeGroupTable[signsMask][3] == 0)
1134   Обновляет avg[0] операцией += с evalZeroCrossing(values[3], values[2], iso)
1135   Обновляет avg[2] операцией += с 1.0
1136   Операция — ++samples
1139 Если (sEdgeGroupTable[signs][4] == edgeGroup && sEdgeGroupTable[signsMask][4] == 0)
1141   Обновляет avg[2] операцией += с evalZeroCrossing(values[0], values[3], iso)
1142   Операция — ++samples
1145 Если (sEdgeGroupTable[signs][5] == edgeGroup && sEdgeGroupTable[signsMask][5] == 0)
1147   Обновляет avg[0] операцией += с evalZeroCrossing(values[4], values[5], iso)
1148   Обновляет avg[1] операцией += с 1.0
1149   Операция — ++samples
1152 Если (sEdgeGroupTable[signs][6] == edgeGroup && sEdgeGroupTable[signsMask][6] == 0)
1154   Обновляет avg[0] операцией += с 1.0
1155   Обновляет avg[1] операцией += с 1.0
1156   Обновляет avg[2] операцией += с evalZeroCrossing(values[5], values[6], iso)
1157   Операция — ++samples
1160 Если (sEdgeGroupTable[signs][7] == edgeGroup && sEdgeGroupTable[signsMask][7] == 0)
1162   Обновляет avg[0] операцией += с evalZeroCrossing(values[7], values[6], iso)
1163   Обновляет avg[1] операцией += с 1.0
1164   Обновляет avg[2] операцией += с 1.0
1165   Операция — ++samples
1168 Если (sEdgeGroupTable[signs][8] == edgeGroup && sEdgeGroupTable[signsMask][8] == 0)
1170   Обновляет avg[1] операцией += с 1.0
1171   Обновляет avg[2] операцией += с evalZeroCrossing(values[4], values[7], iso)
1172   Операция — ++samples
1175 Если (sEdgeGroupTable[signs][9] == edgeGroup && sEdgeGroupTable[signsMask][9] == 0)
1177   Обновляет avg[1] операцией += с evalZeroCrossing(values[0], values[4], iso)
1178   Операция — ++samples
1181 Если (sEdgeGroupTable[signs][10] == edgeGroup && sEdgeGroupTable[signsMask][10] == 0)
1183   Обновляет avg[0] операцией += с 1.0
1184   Обновляет avg[1] операцией += с evalZeroCrossing(values[1], values[5], iso)
1185   Операция — ++samples
1188 Если (sEdgeGroupTable[signs][11] == edgeGroup && sEdgeGroupTable[signsMask][11] == 0)
1190   Обновляет avg[0] операцией += с 1.0
1191   Обновляет avg[1] операцией += с evalZeroCrossing(values[2], values[6], iso)
1192   Обновляет avg[2] операцией += с 1.0
1193   Операция — ++samples
1196 Если (sEdgeGroupTable[signs][12] == edgeGroup && sEdgeGroupTable[signsMask][12] == 0)
1198   Обновляет avg[1] операцией += с evalZeroCrossing(values[3], values[7], iso)
1199   Обновляет avg[2] операцией += с 1.0
1200   Операция — ++samples
1203 Если (samples > 1)
1204   Объявляет — const double w = 1.0 / double(samples);
1205   Обновляет avg операцией *= с w
1208 Возвращает samples
```

<a id="sym-1874129"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeWeightedPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1215 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeWeightedPoint(const Vec3d & p,const std::array<double,8> & values,const unsigned char signs,const unsigned char edgeGroup,const double iso)
```

AST · строки 1215–1358

```
1221 Объявляет — std::vector<Vec3d> samples;
1222 Вызывает samples.reserve(8)
1224 Объявляет — Vec3d avg(0.0, 0.0, 0.0);
1226 Если (sEdgeGroupTable[signs][1] == edgeGroup)
1227   Записывает в avg[0] значение evalZeroCrossing(values[0], values[1], iso)
1228   Записывает в avg[1] значение 0.0
1229   Записывает в avg[2] значение 0.0
1231   Вызывает samples.push_back(avg)
1234 Если (sEdgeGroupTable[signs][2] == edgeGroup)
1235   Записывает в avg[0] значение 1.0
1236   Записывает в avg[1] значение 0.0
1237   Записывает в avg[2] значение evalZeroCrossing(values[1], values[2], iso)
1239   Вызывает samples.push_back(avg)
1242 Если (sEdgeGroupTable[signs][3] == edgeGroup)
1243   Записывает в avg[0] значение evalZeroCrossing(values[3], values[2], iso)
1244   Записывает в avg[1] значение 0.0
1245   Записывает в avg[2] значение 1.0
1247   Вызывает samples.push_back(avg)
1250 Если (sEdgeGroupTable[signs][4] == edgeGroup)
1251   Записывает в avg[0] значение 0.0
1252   Записывает в avg[1] значение 0.0
1253   Записывает в avg[2] значение evalZeroCrossing(values[0], values[3], iso)
1255   Вызывает samples.push_back(avg)
1258 Если (sEdgeGroupTable[signs][5] == edgeGroup)
1259   Записывает в avg[0] значение evalZeroCrossing(values[4], values[5], iso)
1260   Записывает в avg[1] значение 1.0
1261   Записывает в avg[2] значение 0.0
1263   Вызывает samples.push_back(avg)
1266 Если (sEdgeGroupTable[signs][6] == edgeGroup)
1267   Записывает в avg[0] значение 1.0
1268   Записывает в avg[1] значение 1.0
1269   Записывает в avg[2] значение evalZeroCrossing(values[5], values[6], iso)
1271   Вызывает samples.push_back(avg)
1274 Если (sEdgeGroupTable[signs][7] == edgeGroup)
1275   Записывает в avg[0] значение evalZeroCrossing(values[7], values[6], iso)
1276   Записывает в avg[1] значение 1.0
1277   Записывает в avg[2] значение 1.0
1279   Вызывает samples.push_back(avg)
1282 Если (sEdgeGroupTable[signs][8] == edgeGroup)
1283   Записывает в avg[0] значение 0.0
1284   Записывает в avg[1] значение 1.0
1285   Записывает в avg[2] значение evalZeroCrossing(values[4], values[7], iso)
1287   Вызывает samples.push_back(avg)
1290 Если (sEdgeGroupTable[signs][9] == edgeGroup)
1291   Записывает в avg[0] значение 0.0
1292   Записывает в avg[1] значение evalZeroCrossing(values[0], values[4], iso)
1293   Записывает в avg[2] значение 0.0
1295   Вызывает samples.push_back(avg)
1298 Если (sEdgeGroupTable[signs][10] == edgeGroup)
1299   Записывает в avg[0] значение 1.0
1300   Записывает в avg[1] значение evalZeroCrossing(values[1], values[5], iso)
1301   Записывает в avg[2] значение 0.0
1303   Вызывает samples.push_back(avg)
1306 Если (sEdgeGroupTable[signs][11] == edgeGroup)
1307   Записывает в avg[0] значение 1.0
1308   Записывает в avg[1] значение evalZeroCrossing(values[2], values[6], iso)
1309   Записывает в avg[2] значение 1.0
1311   Вызывает samples.push_back(avg)
1314 Если (sEdgeGroupTable[signs][12] == edgeGroup)
1315   Записывает в avg[0] значение 0.0
1316   Записывает в avg[1] значение evalZeroCrossing(values[3], values[7], iso)
1317   Записывает в avg[2] значение 1.0
1319   Вызывает samples.push_back(avg)
1322 Вызывает OPENVDB_ASSERT(!samples.empty())
1323 Если (samples.size() == 1)
1324   Возвращает samples.front()
1327 Объявляет — std::vector<double> weights;
1328 Вызывает weights.reserve(samples.size())
1330 Перебор — for (const Vec3d& s : samples)
1331   Вызывает weights.emplace_back((s-p).lengthSqr())
1334 Объявляет — double minWeight = weights.front();
1335 Объявляет — double maxWeight = weights.front();
1337 Цикл — for (size_t i = 1, I = weights.size(); i < I; ++i)
1338   Записывает в minWeight значение std::min(minWeight, weights[i])
1339   Записывает в maxWeight значение std::max(maxWeight, weights[i])
1342 Объявляет — const double offset = maxWeight + minWeight * 0.1;
1343 Цикл — for (size_t i = 0, I = weights.size(); i < I; ++i)
1344   Записывает в weights[i] значение offset - weights[i]
1347 Объявляет — double weightSum = 0.0;
1348 Цикл — for (size_t i = 0, I = weights.size(); i < I; ++i)
1349   Обновляет weightSum операцией += с weights[i]
1352 Вызывает avg.setZero()
1353 Цикл — for (size_t i = 0, I = samples.size(); i < I; ++i)
1354   Обновляет avg операцией += с samples[i] * (weights[i] / weightSum)
1357 Возвращает avg
```

<a id="sym-1874130"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeCellPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1364 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeCellPoints(std::array<Vec3d,4> & points,const std::array<double,8> & values,const unsigned char signs,const double iso)
```

AST · строки 1364–1375

```
1369 Объявляет — size_t offset = 0;
1370 Цикл — for (size_t n = 1, N = sEdgeGroupTable[signs][0] + 1; n < N; ++n, ++offset)
1371   Вызывает OPENVDB_ASSERT(offset < 4)
1372   Записывает в points[offset] значение computePoint(values, signs, uint8_t(n), iso)
1374 Возвращает offset
```

<a id="sym-1874131"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::matchEdgeGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1382 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::matchEdgeGroup(unsigned char groupId,unsigned char lhsSigns,unsigned char rhsSigns)
```

AST · строки 1382–1392

```
1384 Объявляет — int id = -1;
1385 Цикл — for (size_t i = 1; i <= 12; ++i)
1386   Если (sEdgeGroupTable[lhsSigns][i] == groupId && sEdgeGroupTable[rhsSigns][i] != 0)
1387     Записывает в id значение sEdgeGroupTable[rhsSigns][i]
1388     Выходит из ближайшего цикла или switch — break;
1391 Возвращает id
```

<a id="sym-1874132"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeCellPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1400 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeCellPoints(std::array<Vec3d,4> & points,std::array<bool,4> & weightedPointMask,const std::array<double,8> & lhsValues,const std::array<double,8> & rhsValues,const unsigned char lhsSigns,const unsigned char rhsSigns,const double iso,const size_t pointIdx,const uint32_t * seamPointArray)
```

AST · строки 1400–1436

```
1410 Объявляет — size_t offset = 0;
1411 Цикл — for (size_t n = 1, N = sEdgeGroupTable[lhsSigns][0] + 1; n < N; ++n, ++offset)
1413   Вызывает OPENVDB_ASSERT(offset < 4)
1414   Объявляет — const int id = matchEdgeGroup(uint8_t(n), lhsSigns, rhsSigns);
1416   Если (id != -1)
1418     Объявляет — const unsigned char e = uint8_t(id);
1419     Объявляет — const uint32_t quantizedPoint = seamPointArray[pointIdx + (id - 1)];
1421     Если ((quantizedPoint & MASK_DIRTY_BIT) && !(quantizedPoint & MASK_INVALID_BIT))
1422       Объявляет — const Vec3d p = unpackPoint(quantizedPoint);
1423       Записывает в points[offset] значение computeWeightedPoint(p, rhsValues, rhsSigns, e, iso)
1424       Записывает в weightedPointMask[offset] значение true
1425     Иначе
1426       Записывает в points[offset] значение computePoint(rhsValues, rhsSigns, e, iso)
1427       Записывает в weightedPointMask[offset] значение false
1430   Иначе
1431     Записывает в points[offset] значение computePoint(lhsValues, lhsSigns, uint8_t(n), iso)
1432     Записывает в weightedPointMask[offset] значение false
1435 Возвращает offset
```

<a id="sym-1874133"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::ComputePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1451 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::ComputePoints(Vec3s * pointArray,const InputTreeType & inputTree,const std::vector<Index32LeafNodeType * > & pointIndexLeafNodes,const std::vector<Int16LeafNodeType * > & signFlagsLeafNodes,const std::unique_ptr<Index32[]> & leafNodeOffsets,const math::Transform & xform,const double iso)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874136)

<a id="sym-1874134"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::setRefData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1459 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::setRefData(const InputTreeType & refInputTree,const Index32TreeType & refPointIndexTree,const Int16TreeType & refSignFlagsTree,const uint32_t * quantizedSeamLinePoints,uint8_t * seamLinePointsFlags)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874137)

<a id="sym-1874135"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1465 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::operator ()(const tbb::blocked_range<size_t> &) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874138)

<a id="sym-1874136"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::ComputePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1485 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::ComputePoints(Vec3s * pointArray,const InputTreeType & inputTree,const std::vector<Index32LeafNodeType * > & pointIndexLeafNodes,const std::vector<Int16LeafNodeType * > & signFlagsLeafNodes,const std::unique_ptr<Index32[]> & leafNodeOffsets,const math::Transform & xform,const double iso)
```

AST · строки 1485–1506

```
1493 Инициализирует — : mPoints(pointArray) , mInputTree(&inputTree) , mPointIndexNodes(pointIndexLeafNodes.data()) , mSignFlagsNodes(signFlagsLeafNodes.data()) , mNodeOffsets(leafNodeOffsets.get()) , mTransform(xform) , mIsovalue(iso) , mRefInputTree(nullptr) , mRefPointIndexTree(nullptr) , mRefSignFlagsTree(nullptr) , mQuantizedSeamLinePoints(nullptr) , mSeamLinePointsFlags(nullptr)
1505 Пустое тело функции.
```

<a id="sym-1874137"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::setRefData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1510 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::setRefData(const InputTreeType & refInputTree,const Index32TreeType & refPointIndexTree,const Int16TreeType & refSignFlagsTree,const uint32_t * quantizedSeamLinePoints,uint8_t * seamLinePointsFlags)
```

AST · строки 1510–1522

```
1517 Записывает в mRefInputTree значение &refInputTree
1518 Записывает в mRefPointIndexTree значение &refPointIndexTree
1519 Записывает в mRefSignFlagsTree значение &refSignFlagsTree
1520 Записывает в mQuantizedSeamLinePoints значение quantizedSeamLinePoints
1521 Записывает в mSeamLinePointsFlags значение seamLinePointsFlags
```

<a id="sym-1874138"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1526 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePoints::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1526–1711

```
1528 Операция — using InputTreeAccessor = tree::ValueAccessor<const InputTreeType>;
1529 Операция — using Index32TreeAccessor = tree::ValueAccessor<const Index32TreeType>;
1530 Операция — using Int16TreeAccessor = tree::ValueAccessor<const Int16TreeType>;
1532 Операция — using IndexType = typename Index32TreeType::ValueType;
1534 Операция — using IndexArray = std::vector<Index>;
1535 Операция — using IndexArrayMap = std::map<IndexType, IndexArray>;
1537 Объявляет — InputTreeAccessor inputAcc(*mInputTree);
1539 Объявляет — Vec3d xyz;
1540 Объявляет — Coord ijk;
1541 Объявляет — std::array<Vec3d, 4> points;
1542 Объявляет — std::array<bool, 4> weightedPointMask;
1543 Объявляет — std::array<double, 8> values, refValues;
1544 Объявляет — const double iso = mIsovalue;
1548 Объявляет — std::unique_ptr<InputTreeAccessor> refInputAcc;
1549 Объявляет — std::unique_ptr<Index32TreeAccessor> refPointIndexAcc;
1550 Объявляет — std::unique_ptr<Int16TreeAccessor> refSignFlagsAcc;
1552 Объявляет — const bool hasReferenceData = mRefInputTree && mRefPointIndexTree && mRefSignFlagsTree;
1554 Если (hasReferenceData)
1555   Вызывает refInputAcc.reset(new InputTreeAccessor(*mRefInputTree))
1556   Вызывает refPointIndexAcc.reset(new Index32TreeAccessor(*mRefPointIndexTree))
1557   Вызывает refSignFlagsAcc.reset(new Int16TreeAccessor(*mRefSignFlagsTree))
1560 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
1562   Объявляет — Index32LeafNodeType& pointIndexNode = *mPointIndexNodes[n];
1563   Объявляет — const Coord& origin = pointIndexNode.origin();
1565   Объявляет — const Int16LeafNodeType& signFlagsNode = *mSignFlagsNodes[n];
1566   Объявляет — const InputLeafNodeType * inputNode = inputAcc.probeConstLeaf(origin);
1569   Объявляет — const InputLeafNodeType * refInputNode = nullptr;
1570   Объявляет — const Index32LeafNodeType * refPointIndexNode = nullptr;
1571   Объявляет — const Int16LeafNodeType * refSignFlagsNode = nullptr;
1573   Если (hasReferenceData)
1574     Записывает в refInputNode значение refInputAcc->probeConstLeaf(origin)
1575     Записывает в refPointIndexNode значение refPointIndexAcc->probeConstLeaf(origin)
1576     Записывает в refSignFlagsNode значение refSignFlagsAcc->probeConstLeaf(origin)
1579   Объявляет — IndexType pointOffset = IndexType(mNodeOffsets[n]);
1580   Объявляет — IndexArrayMap regions;
1582   Объявляет — auto* const pidxData = pointIndexNode.buffer().data();
1583   Объявляет — const auto* const sfData = signFlagsNode.buffer().data();
1585   Цикл — for (auto it = pointIndexNode.beginValueOn(); it; ++it)
1587     Объявляет — const Index offset = it.pos();
1588     Объявляет — IndexType& id = pidxData[offset];
1590     Если (id != 0)
1591       Если (id != IndexType(util::INVALID_IDX))
1592         Вызывает regions[id].push_back(offset)
1594       Переходит к следующей итерации — continue;
1597     Записывает в id значение pointOffset
1599     Объявляет — const Int16 flags = sfData[offset];
1600     Объявляет — const uint8_t signs = uint8_t(SIGNS & flags);
1601     Объявляет — uint8_t refSigns = 0;
1603     Если ((flags & SEAM) && refPointIndexNode && refSignFlagsNode)
1604       Если (refSignFlagsNode->isValueOn(offset))
1605         Записывает в refSigns значение uint8_t(SIGNS & refSignFlagsNode->getValue(offset))
1609     Записывает в ijk значение Index32LeafNodeType::offsetToLocalCoord(offset)
1611     Объявляет — const bool inclusiveCell = inputNode && isInternalLeafCoord<InputLeafNodeType>(ijk);
1613     Обновляет ijk операцией += с origin
1615     Если (inclusiveCell)
1615       Вызывает getCellVertexValues(*inputNode, offset, values)
1616     Иначе
1616       Вызывает getCellVertexValues(inputAcc, ijk, values)
1618     Объявляет — size_t count, weightcount;
1620     Если (refSigns == 0)
1621       Записывает в count значение computeCellPoints(points, values, signs, iso)
1622       Записывает в weightcount значение 0
1623     Иначе
1624       Если (inclusiveCell && refInputNode)
1625         Вызывает getCellVertexValues(*refInputNode, offset, refValues)
1626       Иначе
1627         Вызывает getCellVertexValues(*refInputAcc, ijk, refValues)
1629       Записывает в count значение computeCellPoints(points, weightedPointMask, values, refValues, signs, refSigns, iso, refPointIndexNode->getValue(offset), mQuantizedSeamLinePoints)
1631       Записывает в weightcount значение count
1634     Записывает в xyz значение ijk.asVec3d()
1636     Цикл — for (size_t i = 0; i < count; ++i)
1638       Объявляет — Vec3d& point = points[i];
1641       Если (!std::isfinite(point[0]) || !std::isfinite(point[1]) || !std::isfinite(point[2]))
1645         Вызывает OPENVDB_THROW(ValueError, "VolumeToMesh encountered NaNs or infs in the input VDB!" " Hint: Check the input and consider using the \"Diagnostics\" tool " "to detect and resolve the NaNs.")
1651       Обновляет point операцией += с xyz
1652       Записывает в point значение mTransform.indexToWorld(point)
1654       Объявляет — Vec3s& pos = mPoints[pointOffset];
1655       Записывает в pos[0] значение float(point[0])
1656       Записывает в pos[1] значение float(point[1])
1657       Записывает в pos[2] значение float(point[2])
1659       Если (mSeamLinePointsFlags && weightcount && weightedPointMask[i])
1660         Записывает в mSeamLinePointsFlags[pointOffset] значение uint8_t(1)
1663       Операция — ++pointOffset
1668   Цикл — for (auto it = regions.begin(); it != regions.end(); ++it)
1670     Объявляет — Vec3d avg(0.0);
1672     Объявляет — const IndexArray& voxels = it->second;
1673     Цикл — for (size_t i = 0, I = voxels.size(); i < I; ++i)
1675       Объявляет — const Index offset = voxels[i];
1676       Записывает в ijk значение Index32LeafNodeType::offsetToLocalCoord(offset)
1678       Объявляет — const bool inclusiveCell = inputNode && isInternalLeafCoord<InputLeafNodeType>(ijk);
1680       Обновляет ijk операцией += с origin
1682       Записывает в pidxData[offset] значение pointOffset
1684       Объявляет — const uint8_t signs = uint8_t(SIGNS & sfData[offset]);
1686       Если (inclusiveCell)
1686         Вызывает getCellVertexValues(*inputNode, offset, values)
1687       Иначе
1687         Вызывает getCellVertexValues(inputAcc, ijk, values)
1689       Вызывает computeCellPoints(points, values, signs, iso)
1691       Обновляет avg[0] операцией += с double(ijk[0]) + points[0][0]
1692       Обновляет avg[1] операцией += с double(ijk[1]) + points[0][1]
1693       Обновляет avg[2] операцией += с double(ijk[2]) + points[0][2]
1696     Если (voxels.size() > 1)
1697       Объявляет — const double w = 1.0 / double(voxels.size());
1698       Обновляет avg операцией *= с w
1701     Записывает в avg значение mTransform.indexToWorld(avg)
1703     Объявляет — Vec3s& pos = mPoints[pointOffset];
1704     Записывает в pos[0] значение float(avg[0])
1705     Записывает в pos[1] значение float(avg[1])
1706     Записывает в pos[2] значение float(avg[2])
1708     Операция — ++pointOffset
```

<a id="sym-1874139"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SeamLineWeights::SeamLineWeights

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1729 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SeamLineWeights::SeamLineWeights(const std::vector<Int16LeafNodeType * > & signFlagsLeafNodes,const InputTreeType & inputTree,const Index32TreeType & refPointIndexTree,const Int16TreeType & refSignFlagsTree,uint32_t * quantizedPoints,InputValueType iso)
```

AST · строки 1729–1742

```
1735 Инициализирует — : mSignFlagsNodes(signFlagsLeafNodes.data()) , mInputTree(&inputTree) , mRefPointIndexTree(&refPointIndexTree) , mRefSignFlagsTree(&refSignFlagsTree) , mQuantizedPoints(quantizedPoints) , mIsovalue(iso)
1741 Пустое тело функции.
```

<a id="sym-1874140"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SeamLineWeights::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1744 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SeamLineWeights::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1744–1815

```
1746 Объявляет — tree::ValueAccessor<const InputTreeType> inputTreeAcc(*mInputTree);
1747 Объявляет — tree::ValueAccessor<const Index32TreeType> pointIndexTreeAcc(*mRefPointIndexTree);
1748 Объявляет — tree::ValueAccessor<const Int16TreeType> signFlagsTreeAcc(*mRefSignFlagsTree);
1750 Объявляет — std::array<double, 8> values;
1751 Объявляет — const double iso = double(mIsovalue);
1752 Объявляет — Coord ijk;
1753 Объявляет — Vec3d pos;
1755 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
1757   Объявляет — const Int16LeafNodeType& signFlagsNode = *mSignFlagsNodes[n];
1758   Объявляет — const Coord& origin = signFlagsNode.origin();
1760   Объявляет — const Int16LeafNodeType * refSignNode = signFlagsTreeAcc.probeConstLeaf(origin);
1761   Если (!refSignNode)
1761     Переходит к следующей итерации — continue;
1763   Объявляет — const Index32LeafNodeType* refPointIndexNode = pointIndexTreeAcc.probeConstLeaf(origin);
1765   Если (!refPointIndexNode)
1765     Переходит к следующей итерации — continue;
1767   Объявляет — const InputLeafNodeType* inputNode = inputTreeAcc.probeConstLeaf(origin);
1769   Объявляет — const auto* const sfData = signFlagsNode.buffer().data();
1770   Объявляет — const auto* const rfIdxData = refPointIndexNode->buffer().data();
1771   Объявляет — const auto* const rsData = refSignNode->buffer().data();
1773   Цикл — for (auto it = signFlagsNode.cbeginValueOn(); it; ++it)
1775     Объявляет — const Index offset = it.pos();
1776     Объявляет — const Int16 flags = sfData[offset];
1778     Записывает в ijk значение Index32LeafNodeType::offsetToLocalCoord(offset)
1780     Объявляет — const bool inclusiveCell = inputNode && isInternalLeafCoord<InputLeafNodeType>(ijk);
1782     Обновляет ijk операцией += с origin
1784     Если ((flags & SEAM) && refSignNode->isValueOn(offset))
1786       Объявляет — const uint8_t lhsSigns = uint8_t(SIGNS & flags);
1787       Объявляет — const uint8_t rhsSigns = uint8_t(SIGNS & rsData[offset]);
1789       Если (inclusiveCell)
1789         Вызывает getCellVertexValues(*inputNode, offset, values)
1790       Иначе
1790         Вызывает getCellVertexValues(inputTreeAcc, ijk, values)
1792       Цикл — for (unsigned i = 1, I = sEdgeGroupTable[lhsSigns][0] + 1; i < I; ++i)
1794         Объявляет — const int id = matchEdgeGroup(uint8_t(i), lhsSigns, rhsSigns);
1796         Если (id != -1)
1798           Объявляет — uint32_t& data = mQuantizedPoints[rfIdxData[offset] + (id - 1)];
1800           Если (!(data & MASK_DIRTY_BIT))
1802             Объявляет — const int samples = computeMaskedPoint( pos, values, lhsSigns, rhsSigns, uint8_t(i), iso);
1805             Если (samples > 0)
1805               Записывает в data значение packPoint(pos)
1806             Иначе
1806               Записывает в data значение MASK_INVALID_BIT
1808             Обновляет data операцией |= с MASK_DIRTY_BIT
```

<a id="sym-1874141"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SetSeamLineFlags::SetSeamLineFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1832 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SetSeamLineFlags::SetSeamLineFlags(const std::vector<LeafNodeType * > & signFlagsLeafNodes,const TreeType & refSignFlagsTree)
```

AST · строки 1832–1837

```
1834 Инициализирует — : mSignFlagsNodes(signFlagsLeafNodes.data()) , mRefSignFlagsTree(&refSignFlagsTree)
1836 Пустое тело функции.
```

<a id="sym-1874142"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SetSeamLineFlags::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1839 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SetSeamLineFlags::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1839–1872

```
1841 Объявляет — tree::ValueAccessor<const TreeType> refSignFlagsTreeAcc(*mRefSignFlagsTree);
1843 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
1845   Объявляет — LeafNodeType& signFlagsNode = *mSignFlagsNodes[n];
1846   Объявляет — const Coord& origin = signFlagsNode.origin();
1848   Объявляет — const LeafNodeType* refSignNode = refSignFlagsTreeAcc.probeConstLeaf(origin);
1849   Если (!refSignNode)
1849     Переходит к следующей итерации — continue;
1851   Объявляет — const auto* const rsData = refSignNode->buffer().data();
1852   Объявляет — auto* const sfData = signFlagsNode.buffer().data();
1854   Цикл — for (auto it = signFlagsNode.cbeginValueOn(); it; ++it)
1855     Объявляет — const Index offset = it.pos();
1857     Объявляет — const uint8_t rhsSigns = uint8_t(rsData[offset] & SIGNS);
1859     Если (sEdgeGroupTable[rhsSigns][0] > 0)
1861       Объявляет — typename LeafNodeType::ValueType& value = sfData[offset];
1862       Объявляет — const uint8_t lhsSigns = uint8_t(value & SIGNS);
1864       Если (rhsSigns != lhsSigns)
1865         Обновляет value операцией |= с SEAM
```

<a id="sym-1874143"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::TransferSeamLineFlags::TransferSeamLineFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1888 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::TransferSeamLineFlags::TransferSeamLineFlags(const std::vector<SignDataLeafNodeType * > & signFlagsLeafNodes,const BoolTreeType & maskTree)
```

AST · строки 1888–1893

```
1890 Инициализирует — : mSignFlagsNodes(signFlagsLeafNodes.data()) , mMaskTree(&maskTree)
1892 Пустое тело функции.
```

<a id="sym-1874144"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::TransferSeamLineFlags::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1895 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::TransferSeamLineFlags::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1895–1917

```
1897 Объявляет — tree::ValueAccessor<const BoolTreeType> maskAcc(*mMaskTree);
1899 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
1901   Объявляет — SignDataLeafNodeType& signFlagsNode = *mSignFlagsNodes[n];
1902   Объявляет — const Coord& origin = signFlagsNode.origin();
1904   Объявляет — const BoolLeafNodeType * maskNode = maskAcc.probeConstLeaf(origin);
1905   Если (!maskNode)
1905     Переходит к следующей итерации — continue;
1907   Объявляет — auto* const sfData = signFlagsNode.buffer().data();
1909   Цикл — for (auto it = signFlagsNode.cbeginValueOn(); it; ++it)
1910     Объявляет — const Index offset = it.pos();
1912     Если (maskNode->isValueOn(offset))
1913       Обновляет sfData[offset] операцией |= с SEAM
```

<a id="sym-1874145"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSeamLineVoxels::MaskSeamLineVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1931 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSeamLineVoxels::MaskSeamLineVoxels(const std::vector<LeafNodeType * > & signFlagsLeafNodes,const TreeType & signFlagsTree,BoolTreeType & mask)
```

AST · строки 1931–1939

```
1934 Инициализирует — : mSignFlagsNodes(signFlagsLeafNodes.data()) , mSignFlagsTree(&signFlagsTree) , mTempMask(false) , mMask(&mask)
1938 Пустое тело функции.
```

<a id="sym-1874146"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSeamLineVoxels::MaskSeamLineVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1941 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSeamLineVoxels::MaskSeamLineVoxels(MaskSeamLineVoxels & rhs,tbb::split)
```

AST · строки 1941–1947

```
1942 Инициализирует — : mSignFlagsNodes(rhs.mSignFlagsNodes) , mSignFlagsTree(rhs.mSignFlagsTree) , mTempMask(false) , mMask(&mTempMask)
1946 Пустое тело функции.
```

<a id="sym-1874147"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSeamLineVoxels::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1949 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSeamLineVoxels::join(MaskSeamLineVoxels & rhs)
```

Передаёт управление mMask->merge с аргументами *rhs.mMask. Сам вызов записан как отдельная инструкция.

AST · строки 1949–1949

```
1949 Вызывает mMask->merge(*rhs.mMask)
```

<a id="sym-1874148"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSeamLineVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 1951 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSeamLineVoxels::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 1951–2012

```
1953 Операция — using ValueOnCIter = typename LeafNodeType::ValueOnCIter;
1954 Операция — using ValueType = typename LeafNodeType::ValueType;
1956 Объявляет — tree::ValueAccessor<const TreeType> signFlagsAcc(*mSignFlagsTree);
1957 Объявляет — tree::ValueAccessor<BoolTreeType> maskAcc(*mMask);
1958 Объявляет — Coord ijk;
1960 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
1962   Объявляет — LeafNodeType& signFlagsNode = *mSignFlagsNodes[n];
1963   Объявляет — auto* const sfData = signFlagsNode.buffer().data();
1965   Цикл — for (ValueOnCIter it = signFlagsNode.cbeginValueOn(); it; ++it)
1967     Объявляет — const ValueType flags = sfData[it.pos()];
1969     Если (!(flags & SEAM) && (flags & EDGES))
1971       Записывает в ijk значение it.getCoord()
1973       Объявляет — bool isSeamLineVoxel = false;
1975       Если (flags & XEDGE)
1976         Обновляет ijk[1] операцией -= с 1
1977         Записывает в isSeamLineVoxel значение (signFlagsAcc.getValue(ijk) & SEAM)
1978         Обновляет ijk[2] операцией -= с 1
1979         Записывает в isSeamLineVoxel значение isSeamLineVoxel || (signFlagsAcc.getValue(ijk) & SEAM)
1980         Обновляет ijk[1] операцией += с 1
1981         Записывает в isSeamLineVoxel значение isSeamLineVoxel || (signFlagsAcc.getValue(ijk) & SEAM)
1982         Обновляет ijk[2] операцией += с 1
1985       Если (!isSeamLineVoxel && flags & YEDGE)
1986         Обновляет ijk[2] операцией -= с 1
1987         Записывает в isSeamLineVoxel значение isSeamLineVoxel || (signFlagsAcc.getValue(ijk) & SEAM)
1988         Обновляет ijk[0] операцией -= с 1
1989         Записывает в isSeamLineVoxel значение isSeamLineVoxel || (signFlagsAcc.getValue(ijk) & SEAM)
1990         Обновляет ijk[2] операцией += с 1
1991         Записывает в isSeamLineVoxel значение isSeamLineVoxel || (signFlagsAcc.getValue(ijk) & SEAM)
1992         Обновляет ijk[0] операцией += с 1
1995       Если (!isSeamLineVoxel && flags & ZEDGE)
1996         Обновляет ijk[1] операцией -= с 1
1997         Записывает в isSeamLineVoxel значение isSeamLineVoxel || (signFlagsAcc.getValue(ijk) & SEAM)
1998         Обновляет ijk[0] операцией -= с 1
1999         Записывает в isSeamLineVoxel значение isSeamLineVoxel || (signFlagsAcc.getValue(ijk) & SEAM)
2000         Обновляет ijk[1] операцией += с 1
2001         Записывает в isSeamLineVoxel значение isSeamLineVoxel || (signFlagsAcc.getValue(ijk) & SEAM)
2002         Обновляет ijk[0] операцией += с 1
2005       Если (isSeamLineVoxel)
2006         Вызывает maskAcc.setValue(it.getCoord(), true)
```

<a id="sym-1874149"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::markSeamLineData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2024 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::markSeamLineData(SignDataTreeType & signFlagsTree,const SignDataTreeType & refSignFlagsTree)
```

AST · строки 2024–2047

```
2026 Операция — using SignDataType = typename SignDataTreeType::ValueType;
2027 Операция — using SignDataLeafNodeType = typename SignDataTreeType::LeafNodeType;
2028 Операция — using BoolTreeType = typename SignDataTreeType::template ValueConverter<bool>::Type;
2030 Объявляет — std::vector<SignDataLeafNodeType*> signFlagsLeafNodes;
2031 Вызывает signFlagsTree.getNodes(signFlagsLeafNodes)
2033 Объявляет — const tbb::blocked_range<size_t> nodeRange(0, signFlagsLeafNodes.size());
2035 Вызывает tbb::parallel_for(nodeRange, SetSeamLineFlags<SignDataTreeType>(signFlagsLeafNodes, refSignFlagsTree))
2038 Объявляет — BoolTreeType seamLineMaskTree(false);
2040 Объявляет — MaskSeamLineVoxels<SignDataTreeType> maskSeamLine(signFlagsLeafNodes, signFlagsTree, seamLineMaskTree);
2043 Вызывает tbb::parallel_reduce(nodeRange, maskSeamLine)
2045 Вызывает tbb::parallel_for(nodeRange, TransferSeamLineFlags<BoolTreeType, SignDataType>(signFlagsLeafNodes, seamLineMaskTree))
```

<a id="sym-1874150"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::MergeVoxelRegions

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2076 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::MergeVoxelRegions(const InputGridType & inputGrid,const Index32TreeType & pointIndexTree,const std::vector<Index32LeafNodeType * > & pointIndexLeafNodes,const std::vector<Int16LeafNodeType * > & signFlagsLeafNodes,InputValueType iso,float adaptivity,bool invertSurfaceOrientation)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874155)

<a id="sym-1874151"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::setSpatialAdaptivity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2084 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::setSpatialAdaptivity(const FloatGridType & grid)
```

AST · строки 2084–2088

```
2086 Записывает в mSpatialAdaptivityTree значение &grid.tree()
2087 Записывает в mSpatialAdaptivityTransform значение &grid.transform()
```

<a id="sym-1874152"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::setAdaptivityMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2090 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::setAdaptivityMask(const BoolTreeType & mask)
```

AST · строки 2090–2093

```
2092 Записывает в mMaskTree значение &mask
```

<a id="sym-1874153"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::setRefSignFlagsData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2095 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::setRefSignFlagsData(const Int16TreeType & signFlagsData,float internalAdaptivity)
```

AST · строки 2095–2099

```
2097 Записывает в mRefSignFlagsTree значение &signFlagsData
2098 Записывает в mInternalAdaptivity значение internalAdaptivity
```

<a id="sym-1874154"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2101 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::operator ()(const tbb::blocked_range<size_t> &) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874156)

<a id="sym-1874155"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::MergeVoxelRegions

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2123 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::MergeVoxelRegions(const InputGridType & inputGrid,const Index32TreeType & pointIndexTree,const std::vector<Index32LeafNodeType * > & pointIndexLeafNodes,const std::vector<Int16LeafNodeType * > & signFlagsLeafNodes,InputValueType iso,float adaptivity,bool invertSurfaceOrientation)
```

AST · строки 2123–2145

```
2131 Инициализирует — : mInputTree(&inputGrid.tree()) , mInputTransform(&inputGrid.transform()) , mPointIndexTree(&pointIndexTree) , mPointIndexNodes(pointIndexLeafNodes.data()) , mSignFlagsNodes(signFlagsLeafNodes.data()) , mIsovalue(iso) , mSurfaceAdaptivity(adaptivity) , mInternalAdaptivity(adaptivity) , mInvertSurfaceOrientation(invertSurfaceOrientation) , mSpatialAdaptivityTree(nullptr) , mMaskTree(nullptr) , mRefSignFlagsTree(nullptr) , mSpatialAdaptivityTransform(nullptr)
2144 Пустое тело функции.
```

<a id="sym-1874156"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2150 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MergeVoxelRegions::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 2150–2343

```
2152 Операция — using Vec3sType = math::Vec3<float>;
2153 Операция — using Vec3sLeafNodeType = typename InputLeafNodeType::template ValueConverter<Vec3sType>::Type;
2155 Операция — using InputTreeAccessor = tree::ValueAccessor<const InputTreeType>;
2156 Операция — using FloatTreeAccessor = tree::ValueAccessor<const FloatTreeType>;
2157 Операция — using Index32TreeAccessor = tree::ValueAccessor<const Index32TreeType>;
2158 Операция — using Int16TreeAccessor = tree::ValueAccessor<const Int16TreeType>;
2159 Операция — using BoolTreeAccessor = tree::ValueAccessor<const BoolTreeType>;
2161 Объявляет — std::unique_ptr<FloatTreeAccessor> spatialAdaptivityAcc;
2162 Если (mSpatialAdaptivityTree && mSpatialAdaptivityTransform)
2163   Вызывает spatialAdaptivityAcc.reset(new FloatTreeAccessor(*mSpatialAdaptivityTree))
2166 Объявляет — std::unique_ptr<BoolTreeAccessor> maskAcc;
2167 Если (mMaskTree)
2168   Вызывает maskAcc.reset(new BoolTreeAccessor(*mMaskTree))
2171 Объявляет — std::unique_ptr<Int16TreeAccessor> refSignFlagsAcc;
2172 Если (mRefSignFlagsTree)
2173   Вызывает refSignFlagsAcc.reset(new Int16TreeAccessor(*mRefSignFlagsTree))
2176 Объявляет — InputTreeAccessor inputAcc(*mInputTree);
2177 Объявляет — Index32TreeAccessor pointIndexAcc(*mPointIndexTree);
2179 Объявляет — MaskLeafNodeType mask;
2181 Объявляет — const bool invertGradientDir = mInvertSurfaceOrientation || isBoolValue<InputValueType>();
2182 Объявляет — std::unique_ptr<Vec3sLeafNodeType> gradientNode;
2184 Объявляет — Coord ijk, end;
2185 Объявляет — const int LeafDim = InputLeafNodeType::DIM;
2187 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
2189   Вызывает mask.setValuesOff()
2191   Объявляет — const Int16LeafNodeType& signFlagsNode = *mSignFlagsNodes[n];
2192   Объявляет — Index32LeafNodeType& pointIndexNode = *mPointIndexNodes[n];
2194   Объявляет — const Coord& origin = pointIndexNode.origin();
2195   Записывает в end значение origin.offsetBy(LeafDim)
2198   Если (maskAcc)
2199     Объявляет — const BoolLeafNodeType* maskLeaf = maskAcc->probeConstLeaf(origin);
2200     Если (maskLeaf != nullptr)
2201       Цикл — for (auto it = maskLeaf->cbeginValueOn(); it; ++it)
2203         Вызывает mask.setActiveState(it.getCoord() & ~1u, true)
2208   Объявляет — float adaptivity = (refSignFlagsAcc && !refSignFlagsAcc->probeConstLeaf(origin)) ? mInternalAdaptivity : mSurfaceAdaptivity;
2211   Объявляет — bool useGradients = adaptivity < 1.0f;
2214   Объявляет — FloatLeafNodeType adaptivityLeaf(origin, adaptivity);
2216   Если (spatialAdaptivityAcc)
2217     Записывает в useGradients значение false
2218     Цикл — for (Index offset = 0; offset < FloatLeafNodeType::NUM_VALUES; ++offset)
2219       Записывает в ijk значение adaptivityLeaf.offsetToGlobalCoord(offset)
2220       Записывает в ijk значение mSpatialAdaptivityTransform->worldToIndexCellCentered( mInputTransform->indexToWorld(ijk))
2222       Объявляет — float weight = spatialAdaptivityAcc->getValue(ijk);
2223       Объявляет — float adaptivityValue = weight * adaptivity;
2224       Если (adaptivityValue < 1.0f)
2224         Записывает в useGradients значение true
2225       Вызывает adaptivityLeaf.setValueOnly(offset, adaptivityValue)
2230   Цикл — for (auto it = signFlagsNode.cbeginValueOn(); it; ++it)
2231     Объявляет — const Int16 flags = it.getValue();
2232     Объявляет — const unsigned char signs = static_cast<unsigned char>(SIGNS & int(flags));
2234     Если ((flags & SEAM) || !sAdaptable[signs] || sEdgeGroupTable[signs][0] > 1)
2236       Вызывает mask.setActiveState(it.getCoord() & ~1u, true)
2238     Иначе
2238       Если (flags & EDGES)
2240         Объявляет — bool maskRegion = false;
2242         Записывает в ijk значение it.getCoord()
2243         Если (!pointIndexAcc.isValueOn(ijk))
2243           Записывает в maskRegion значение true
2245         Если (!maskRegion && flags & XEDGE)
2246           Обновляет ijk[1] операцией -= с 1
2247           Если (!maskRegion && !pointIndexAcc.isValueOn(ijk))
2247             Записывает в maskRegion значение true
2248           Обновляет ijk[2] операцией -= с 1
2249           Если (!maskRegion && !pointIndexAcc.isValueOn(ijk))
2249             Записывает в maskRegion значение true
2250           Обновляет ijk[1] операцией += с 1
2251           Если (!maskRegion && !pointIndexAcc.isValueOn(ijk))
2251             Записывает в maskRegion значение true
2252           Обновляет ijk[2] операцией += с 1
2255         Если (!maskRegion && flags & YEDGE)
2256           Обновляет ijk[2] операцией -= с 1
2257           Если (!maskRegion && !pointIndexAcc.isValueOn(ijk))
2257             Записывает в maskRegion значение true
2258           Обновляет ijk[0] операцией -= с 1
2259           Если (!maskRegion && !pointIndexAcc.isValueOn(ijk))
2259             Записывает в maskRegion значение true
2260           Обновляет ijk[2] операцией += с 1
2261           Если (!maskRegion && !pointIndexAcc.isValueOn(ijk))
2261             Записывает в maskRegion значение true
2262           Обновляет ijk[0] операцией += с 1
2265         Если (!maskRegion && flags & ZEDGE)
2266           Обновляет ijk[1] операцией -= с 1
2267           Если (!maskRegion && !pointIndexAcc.isValueOn(ijk))
2267             Записывает в maskRegion значение true
2268           Обновляет ijk[0] операцией -= с 1
2269           Если (!maskRegion && !pointIndexAcc.isValueOn(ijk))
2269             Записывает в maskRegion значение true
2270           Обновляет ijk[1] операцией += с 1
2271           Если (!maskRegion && !pointIndexAcc.isValueOn(ijk))
2271             Записывает в maskRegion значение true
2272           Обновляет ijk[0] операцией += с 1
2275         Если (maskRegion)
2276           Вызывает mask.setActiveState(it.getCoord() & ~1u, true)
2282   Объявляет — int dim = 2;
2283   Цикл — for (ijk[0] = origin[0]; ijk[0] < end[0]; ijk[0] += dim)
2284     Цикл — for (ijk[1] = origin[1]; ijk[1] < end[1]; ijk[1] += dim)
2285       Цикл — for (ijk[2] = origin[2]; ijk[2] < end[2]; ijk[2] += dim)
2286         Если (!mask.isValueOn(ijk) && isNonManifold(inputAcc, ijk, mIsovalue, dim))
2287           Вызывает mask.setActiveState(ijk, true)
2295   Если (useGradients)
2297     Если (gradientNode)
2298       Вызывает gradientNode->setValuesOff()
2299     Иначе
2300       Вызывает gradientNode.reset(new Vec3sLeafNodeType())
2303     Цикл — for (auto it = signFlagsNode.cbeginValueOn(); it; ++it)
2305       Записывает в ijk значение it.getCoord()
2306       Если (!mask.isValueOn(ijk & ~1u))
2308         Объявляет — Vec3sType dir(math::ISGradient<math::CD_2ND>::result(inputAcc, ijk));
2309         Вызывает dir.normalize()
2311         Если (invertGradientDir)
2312           Записывает в dir значение -dir
2315         Вызывает gradientNode->setValueOn(it.pos(), dir)
2321   Объявляет — int regionId = 1;
2322   Цикл — for ( ; dim <= LeafDim; dim = dim << 1)
2323     Объявляет — const unsigned coordMask = ~((dim << 1) - 1);
2324     Цикл — for (ijk[0] = origin[0]; ijk[0] < end[0]; ijk[0] += dim)
2325       Цикл — for (ijk[1] = origin[1]; ijk[1] < end[1]; ijk[1] += dim)
2326         Цикл — for (ijk[2] = origin[2]; ijk[2] < end[2]; ijk[2] += dim)
2328           Записывает в adaptivity значение adaptivityLeaf.getValue(ijk)
2330           Если (mask.isValueOn(ijk) || isNonManifold(inputAcc, ijk, mIsovalue, dim) || (useGradients && !isMergeable(*gradientNode, ijk, dim, adaptivity)))
2334             Вызывает mask.setActiveState(ijk & coordMask, true)
2335           Иначе
2336             Вызывает mergeVoxels(pointIndexNode, ijk, dim, regionId++)
```

<a id="sym-1874157"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::UniformPrimBuilder::UniformPrimBuilder

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2352 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::UniformPrimBuilder::UniformPrimBuilder()
```

AST · строки 2352–2352

```
2352 Инициализирует — : mIdx(0), mPolygonPool(nullptr)
2352 Пустое тело функции.
```

<a id="sym-1874158"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::UniformPrimBuilder::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2354 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::UniformPrimBuilder::init(const size_t upperBound,PolygonPool & quadPool)
```

AST · строки 2354–2359

```
2356 Записывает в mPolygonPool значение &quadPool
2357 Вызывает mPolygonPool->resetQuads(upperBound)
2358 Записывает в mIdx значение 0
```

<a id="sym-1874159"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::UniformPrimBuilder::addPrim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2362 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::UniformPrimBuilder::addPrim(const math::Vec4<IndexType> & verts,bool reverse,char flags=0)
```

AST · строки 2362–2375

```
2364 Если (!reverse)
2365   Записывает в mPolygonPool->quad(mIdx) значение verts
2366 Иначе
2367   Объявляет — Vec4I& quad = mPolygonPool->quad(mIdx);
2368   Записывает в quad[0] значение verts[3]
2369   Записывает в quad[1] значение verts[2]
2370   Записывает в quad[2] значение verts[1]
2371   Записывает в quad[3] значение verts[0]
2373 Записывает в mPolygonPool->quadFlags(mIdx) значение flags
2374 Операция — ++mIdx
```

<a id="sym-1874160"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::UniformPrimBuilder::done

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2377 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::UniformPrimBuilder::done()
```

Передаёт управление mPolygonPool->trimQuads с аргументами mIdx. Сам вызов записан как отдельная инструкция.

AST · строки 2377–2380

```
2379 Вызывает mPolygonPool->trimQuads(mIdx)
```

<a id="sym-1874161"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::AdaptivePrimBuilder

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2391 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::AdaptivePrimBuilder()
```

AST · строки 2391–2391

```
2391 Инициализирует — : mQuadIdx(0), mTriangleIdx(0), mPolygonPool(nullptr)
2391 Пустое тело функции.
```

<a id="sym-1874162"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2393 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::init(const size_t upperBound,PolygonPool & polygonPool)
```

AST · строки 2393–2401

```
2395 Записывает в mPolygonPool значение &polygonPool
2396 Вызывает mPolygonPool->resetQuads(upperBound)
2397 Вызывает mPolygonPool->resetTriangles(upperBound)
2399 Записывает в mQuadIdx значение 0
2400 Записывает в mTriangleIdx значение 0
```

<a id="sym-1874163"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::addPrim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2404 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::addPrim(const math::Vec4<IndexType> & verts,bool reverse,char flags=0)
```

AST · строки 2404–2439

```
2406 Если (verts[0] != verts[1] && verts[0] != verts[2] && verts[0] != verts[3] && verts[1] != verts[2] && verts[1] != verts[3] && verts[2] != verts[3])
2408   Записывает в mPolygonPool->quadFlags(mQuadIdx) значение flags
2409   Вызывает addQuad(verts, reverse)
2410 Иначе
2410   Если ( verts[0] == verts[3] && verts[1] != verts[2] && verts[1] != verts[0] && verts[2] != verts[0])
2415     Записывает в mPolygonPool->triangleFlags(mTriangleIdx) значение flags
2416     Вызывает addTriangle(verts[0], verts[1], verts[2], reverse)
2417   Иначе
2417     Если ( verts[1] == verts[2] && verts[0] != verts[3] && verts[0] != verts[1] && verts[3] != verts[1])
2422       Записывает в mPolygonPool->triangleFlags(mTriangleIdx) значение flags
2423       Вызывает addTriangle(verts[0], verts[1], verts[3], reverse)
2424     Иначе
2424       Если ( verts[0] == verts[1] && verts[2] != verts[3] && verts[2] != verts[0] && verts[3] != verts[0])
2429         Записывает в mPolygonPool->triangleFlags(mTriangleIdx) значение flags
2430         Вызывает addTriangle(verts[0], verts[2], verts[3], reverse)
2431       Иначе
2431         Если ( verts[2] == verts[3] && verts[0] != verts[1] && verts[0] != verts[2] && verts[1] != verts[2])
2436           Записывает в mPolygonPool->triangleFlags(mTriangleIdx) значение flags
2437           Вызывает addTriangle(verts[0], verts[1], verts[2], reverse)
```

<a id="sym-1874164"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::done

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2442 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::done()
```

AST · строки 2442–2446

```
2444 Вызывает mPolygonPool->trimQuads(mQuadIdx, /*reallocate=*/true)
2445 Вызывает mPolygonPool->trimTrinagles(mTriangleIdx, /*reallocate=*/true)
```

<a id="sym-1874165"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::addQuad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2451 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::addQuad(const math::Vec4<IndexType> & verts,bool reverse)
```

AST · строки 2451–2463

```
2453 Если (!reverse)
2454   Записывает в mPolygonPool->quad(mQuadIdx) значение verts
2455 Иначе
2456   Объявляет — Vec4I& quad = mPolygonPool->quad(mQuadIdx);
2457   Записывает в quad[0] значение verts[3]
2458   Записывает в quad[1] значение verts[2]
2459   Записывает в quad[2] значение verts[1]
2460   Записывает в quad[3] значение verts[0]
2462 Операция — ++mQuadIdx
```

<a id="sym-1874166"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::addTriangle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2465 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptivePrimBuilder::addTriangle(unsigned v0,unsigned v1,unsigned v2,bool reverse)
```

AST · строки 2465–2479

```
2467 Объявляет — Vec3I& prim = mPolygonPool->triangle(mTriangleIdx);
2469 Записывает в prim[1] значение v1
2471 Если (!reverse)
2472   Записывает в prim[0] значение v0
2473   Записывает в prim[2] значение v2
2474 Иначе
2475   Записывает в prim[0] значение v2
2476   Записывает в prim[2] значение v0
2478 Операция — ++mTriangleIdx
```

<a id="sym-1874167"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::constructPolygons

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2488 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::constructPolygons(bool invertSurfaceOrientation,Int16 flags,Int16 refFlags,const Vec3i & offsets,const Coord & ijk,const SignAccT & signAcc,const IdxAccT & idxAcc,PrimBuilder & mesher)
```

AST · строки 2488–2601

```
2498 Операция — using IndexType = typename IdxAccT::ValueType;
2500 Объявляет — IndexType v0 = IndexType(util::INVALID_IDX);
2501 Объявляет — const bool isActive = idxAcc.probeValue(ijk, v0);
2502 Если (isActive == false || v0 == IndexType(util::INVALID_IDX))
2502   Завершает вызов без значения
2504 Объявляет — char tag[2];
2505 Записывает в tag[0] значение (flags & SEAM) ? POLYFLAG_FRACTURE_SEAM : 0
2506 Записывает в tag[1] значение tag[0] | char(POLYFLAG_EXTERIOR)
2508 Объявляет — bool isInside = flags & INSIDE;
2510 Записывает в isInside значение invertSurfaceOrientation ? !isInside : isInside
2512 Объявляет — Coord coord = ijk;
2513 Объявляет — math::Vec4<IndexType> quad(0,0,0,0);
2515 Если (flags & XEDGE)
2517   Записывает в quad[0] значение v0 + offsets[0]
2520   Операция — coord[1]--
2521   Объявляет — bool activeValues = idxAcc.probeValue(coord, quad[1]);
2522   Объявляет — uint8_t cell = uint8_t(SIGNS & signAcc.getValue(coord));
2523   Обновляет quad[1] операцией += с sEdgeGroupTable[cell][0] > 1 ? sEdgeGroupTable[cell][5] - 1 : 0
2526   Операция — coord[2]--
2527   Записывает в activeValues значение activeValues && idxAcc.probeValue(coord, quad[2])
2528   Записывает в cell значение uint8_t(SIGNS & signAcc.getValue(coord))
2529   Обновляет quad[2] операцией += с sEdgeGroupTable[cell][0] > 1 ? sEdgeGroupTable[cell][7] - 1 : 0
2532   Операция — coord[1]++
2533   Записывает в activeValues значение activeValues && idxAcc.probeValue(coord, quad[3])
2534   Записывает в cell значение uint8_t(SIGNS & signAcc.getValue(coord))
2535   Обновляет quad[3] операцией += с sEdgeGroupTable[cell][0] > 1 ? sEdgeGroupTable[cell][3] - 1 : 0
2537   Если (activeValues)
2538     Вызывает mesher.addPrim(quad, isInside, tag[bool(refFlags & XEDGE)])
2541   Операция — coord[2]++
2545 Если (flags & YEDGE)
2547   Записывает в quad[0] значение v0 + offsets[1]
2550   Операция — coord[2]--
2551   Объявляет — bool activeValues = idxAcc.probeValue(coord, quad[1]);
2552   Объявляет — uint8_t cell = uint8_t(SIGNS & signAcc.getValue(coord));
2553   Обновляет quad[1] операцией += с sEdgeGroupTable[cell][0] > 1 ? sEdgeGroupTable[cell][12] - 1 : 0
2556   Операция — coord[0]--
2557   Записывает в activeValues значение activeValues && idxAcc.probeValue(coord, quad[2])
2558   Записывает в cell значение uint8_t(SIGNS & signAcc.getValue(coord))
2559   Обновляет quad[2] операцией += с sEdgeGroupTable[cell][0] > 1 ? sEdgeGroupTable[cell][11] - 1 : 0
2562   Операция — coord[2]++
2563   Записывает в activeValues значение activeValues && idxAcc.probeValue(coord, quad[3])
2564   Записывает в cell значение uint8_t(SIGNS & signAcc.getValue(coord))
2565   Обновляет quad[3] операцией += с sEdgeGroupTable[cell][0] > 1 ? sEdgeGroupTable[cell][10] - 1 : 0
2567   Если (activeValues)
2568     Вызывает mesher.addPrim(quad, isInside, tag[bool(refFlags & YEDGE)])
2571   Операция — coord[0]++
2575 Если (flags & ZEDGE)
2577   Записывает в quad[0] значение v0 + offsets[2]
2580   Операция — coord[1]--
2581   Объявляет — bool activeValues = idxAcc.probeValue(coord, quad[1]);
2582   Объявляет — uint8_t cell = uint8_t(SIGNS & signAcc.getValue(coord));
2583   Обновляет quad[1] операцией += с sEdgeGroupTable[cell][0] > 1 ? sEdgeGroupTable[cell][8] - 1 : 0
2586   Операция — coord[0]--
2587   Записывает в activeValues значение activeValues && idxAcc.probeValue(coord, quad[2])
2588   Записывает в cell значение uint8_t(SIGNS & signAcc.getValue(coord))
2589   Обновляет quad[2] операцией += с sEdgeGroupTable[cell][0] > 1 ? sEdgeGroupTable[cell][6] - 1 : 0
2592   Операция — coord[1]++
2593   Записывает в activeValues значение activeValues && idxAcc.probeValue(coord, quad[3])
2594   Записывает в cell значение uint8_t(SIGNS & signAcc.getValue(coord))
2595   Обновляет quad[3] операцией += с sEdgeGroupTable[cell][0] > 1 ? sEdgeGroupTable[cell][2] - 1 : 0
2597   Если (activeValues)
2598     Вызывает mesher.addPrim(quad, !isInside, tag[bool(refFlags & ZEDGE)])
```

<a id="sym-1874168"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskTileBorders::MaskTileBorders

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2614 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskTileBorders::MaskTileBorders(const InputTreeType & inputTree,InputValueType iso,BoolTreeType & mask,const Vec4i * tileArray)
```

AST · строки 2614–2622

```
2616 Инициализирует — : mInputTree(&inputTree) , mIsovalue(iso) , mTempMask(false) , mMask(&mask) , mTileArray(tileArray)
2621 Пустое тело функции.
```

<a id="sym-1874169"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskTileBorders::MaskTileBorders

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2624 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskTileBorders::MaskTileBorders(MaskTileBorders & rhs,tbb::split)
```

AST · строки 2624–2631

```
2625 Инициализирует — : mInputTree(rhs.mInputTree) , mIsovalue(rhs.mIsovalue) , mTempMask(false) , mMask(&mTempMask) , mTileArray(rhs.mTileArray)
2630 Пустое тело функции.
```

<a id="sym-1874170"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskTileBorders::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2633 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskTileBorders::join(MaskTileBorders & rhs)
```

Передаёт управление mMask->merge с аргументами *rhs.mMask. Сам вызов записан как отдельная инструкция.

AST · строки 2633–2633

```
2633 Вызывает mMask->merge(*rhs.mMask)
```

<a id="sym-1874171"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskTileBorders::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2635 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskTileBorders::operator ()(const tbb::blocked_range<size_t> &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874172)

<a id="sym-1874172"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskTileBorders::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2648 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskTileBorders::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 2648–2776

```
2650 Объявляет — tree::ValueAccessor<const InputTreeType> inputTreeAcc(*mInputTree);
2652 Объявляет — CoordBBox region, bbox;
2653 Объявляет — Coord ijk, nijk;
2655 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
2657   Объявляет — const Vec4i& tile = mTileArray[n];
2659   Записывает в bbox.min()[0] значение tile[0]
2660   Записывает в bbox.min()[1] значение tile[1]
2661   Записывает в bbox.min()[2] значение tile[2]
2662   Записывает в bbox.max() значение bbox.min()
2663   Вызывает bbox.max().offset(tile[3])
2665   Объявляет — InputValueType value = mInputTree->background();
2667   Объявляет — const bool isInside = isInsideValue(inputTreeAcc.getValue(bbox.min()), mIsovalue);
2668   Объявляет — const int valueDepth = inputTreeAcc.getValueDepth(bbox.min());
2672   Записывает в ijk значение bbox.max()
2673   Записывает в nijk значение ijk
2674   Операция — ++nijk[0]
2676   Объявляет — bool processRegion = true;
2677   Если (valueDepth >= inputTreeAcc.getValueDepth(nijk))
2678     Записывает в processRegion значение isInside != isInsideValue(inputTreeAcc.getValue(nijk), mIsovalue)
2681   Если (processRegion)
2682     Записывает в region значение bbox
2683     Вызывает region.expand(1)
2684     Записывает в region.min()[0] значение region.max()[0] = ijk[0]
2685     Вызывает mMask->fill(region, false)
2689   Записывает в ijk значение bbox.min()
2690   Операция — --ijk[0]
2692   Записывает в processRegion значение true
2693   Если (valueDepth >= inputTreeAcc.getValueDepth(ijk))
2694     Записывает в processRegion значение (!inputTreeAcc.probeValue(ijk, value) && isInside != isInsideValue(value, mIsovalue))
2698   Если (processRegion)
2699     Записывает в region значение bbox
2700     Вызывает region.expand(1)
2701     Записывает в region.min()[0] значение region.max()[0] = ijk[0]
2702     Вызывает mMask->fill(region, false)
2708   Записывает в ijk значение bbox.max()
2709   Записывает в nijk значение ijk
2710   Операция — ++nijk[1]
2712   Записывает в processRegion значение true
2713   Если (valueDepth >= inputTreeAcc.getValueDepth(nijk))
2714     Записывает в processRegion значение isInside != isInsideValue(inputTreeAcc.getValue(nijk), mIsovalue)
2717   Если (processRegion)
2718     Записывает в region значение bbox
2719     Вызывает region.expand(1)
2720     Записывает в region.min()[1] значение region.max()[1] = ijk[1]
2721     Вызывает mMask->fill(region, false)
2725   Записывает в ijk значение bbox.min()
2726   Операция — --ijk[1]
2728   Записывает в processRegion значение true
2729   Если (valueDepth >= inputTreeAcc.getValueDepth(ijk))
2730     Записывает в processRegion значение (!inputTreeAcc.probeValue(ijk, value) && isInside != isInsideValue(value, mIsovalue))
2734   Если (processRegion)
2735     Записывает в region значение bbox
2736     Вызывает region.expand(1)
2737     Записывает в region.min()[1] значение region.max()[1] = ijk[1]
2738     Вызывает mMask->fill(region, false)
2744   Записывает в ijk значение bbox.max()
2745   Записывает в nijk значение ijk
2746   Операция — ++nijk[2]
2748   Записывает в processRegion значение true
2749   Если (valueDepth >= inputTreeAcc.getValueDepth(nijk))
2750     Записывает в processRegion значение isInside != isInsideValue(inputTreeAcc.getValue(nijk), mIsovalue)
2753   Если (processRegion)
2754     Записывает в region значение bbox
2755     Вызывает region.expand(1)
2756     Записывает в region.min()[2] значение region.max()[2] = ijk[2]
2757     Вызывает mMask->fill(region, false)
2760   Записывает в ijk значение bbox.min()
2761   Операция — --ijk[2]
2763   Записывает в processRegion значение true
2764   Если (valueDepth >= inputTreeAcc.getValueDepth(ijk))
2765     Записывает в processRegion значение (!inputTreeAcc.probeValue(ijk, value) && isInside != isInsideValue(value, mIsovalue))
2769   Если (processRegion)
2770     Записывает в region значение bbox
2771     Вызывает region.expand(1)
2772     Записывает в region.min()[2] значение region.max()[2] = ijk[2]
2773     Вызывает mMask->fill(region, false)
```

<a id="sym-1874173"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::maskActiveTileBorders

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2781 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::maskActiveTileBorders(const InputTreeType & inputTree,const typename InputTreeType::ValueType iso,typename InputTreeType::template ValueConverter<bool>::Type & mask)
```

AST · строки 2781–2814

```
2785 Объявляет — typename InputTreeType::ValueOnCIter tileIter(inputTree);
2786 Вызывает tileIter.setMaxDepth(InputTreeType::ValueOnCIter::LEAF_DEPTH - 1)
2788 Объявляет — size_t tileCount = 0;
2789 Цикл — for ( ; tileIter; ++tileIter)
2790   Операция — ++tileCount
2793 Если (tileCount > 0)
2794   Объявляет — std::unique_ptr<Vec4i[]> tiles(new Vec4i[tileCount]);
2796   Объявляет — CoordBBox bbox;
2797   Объявляет — size_t index = 0;
2799   Записывает в tileIter значение inputTree.cbeginValueOn()
2800   Вызывает tileIter.setMaxDepth(InputTreeType::ValueOnCIter::LEAF_DEPTH - 1)
2802   Цикл — for (; tileIter; ++tileIter)
2803     Объявляет — Vec4i& tile = tiles[index++];
2804     Вызывает tileIter.getBoundingBox(bbox)
2805     Записывает в tile[0] значение bbox.min()[0]
2806     Записывает в tile[1] значение bbox.min()[1]
2807     Записывает в tile[2] значение bbox.min()[2]
2808     Записывает в tile[3] значение bbox.max()[0] - bbox.min()[0]
2811   Объявляет — MaskTileBorders<InputTreeType> op(inputTree, iso, mask, tiles.get());
2812   Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, tileCount), op)
```

<a id="sym-1874174"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::PointListCopy::PointListCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2824 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::PointListCopy::PointListCopy(const PointList & pointsIn,std::vector<Vec3s> & pointsOut)
```

AST · строки 2824–2827

```
2825 Инициализирует — : mPointsIn(pointsIn) , mPointsOut(pointsOut)
2826 Пустое тело функции.
```

<a id="sym-1874175"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::PointListCopy::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2829 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::PointListCopy::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 2829–2834

```
2831 Цикл — for (size_t n = range.begin(); n < range.end(); ++n)
2832   Записывает в mPointsOut[n] значение mPointsIn[n]
```

<a id="sym-1874176"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::constructOffsetList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2851 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::constructOffsetList()
```

[Разбор связанной реализации](symbols-1875.md#sym-1874187)

<a id="sym-1874177"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::core

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2854 · function

```
const IndexVector & openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::core() const
```

Границы Ctags · строки 2854–2854

```
2854 Возвращает mCore
```

<a id="sym-1874178"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::minX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2858 · function

```
const IndexVector & openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::minX() const
```

Границы Ctags · строки 2858–2858

```
2858 Возвращает mMinX
```

<a id="sym-1874179"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::maxX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2861 · function

```
const IndexVector & openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::maxX() const
```

Границы Ctags · строки 2861–2861

```
2861 Возвращает mMaxX
```

<a id="sym-1874180"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::minY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2865 · function

```
const IndexVector & openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::minY() const
```

Границы Ctags · строки 2865–2865

```
2865 Возвращает mMinY
```

<a id="sym-1874181"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::maxY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2868 · function

```
const IndexVector & openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::maxY() const
```

Границы Ctags · строки 2868–2868

```
2868 Возвращает mMaxY
```

<a id="sym-1874182"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::minZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2872 · function

```
const IndexVector & openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::minZ() const
```

Границы Ctags · строки 2872–2872

```
2872 Возвращает mMinZ
```

<a id="sym-1874183"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::maxZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2875 · function

```
const IndexVector & openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::maxZ() const
```

Границы Ctags · строки 2875–2875

```
2875 Возвращает mMaxZ
```

<a id="sym-1874184"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::internalNeighborsX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2879 · function

```
const IndexVector & openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::internalNeighborsX() const
```

Границы Ctags · строки 2879–2879

```
2879 Возвращает mInternalNeighborsX
```

<a id="sym-1874185"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::internalNeighborsY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2882 · function

```
const IndexVector & openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::internalNeighborsY() const
```

Границы Ctags · строки 2882–2882

```
2882 Возвращает mInternalNeighborsY
```

<a id="sym-1874186"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::internalNeighborsZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2885 · function

```
const IndexVector & openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::internalNeighborsZ() const
```

Границы Ctags · строки 2885–2885

```
2885 Возвращает mInternalNeighborsZ
```

<a id="sym-1874187"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::constructOffsetList

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 2896 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodeVoxelOffsets::constructOffsetList()
```

AST · строки 2896–3029

```
2899 Вызывает mCore.clear()
2900 Вызывает mCore.reserve((LeafNodeType::DIM - 2) * (LeafNodeType::DIM - 2))
2902 Цикл — for (Index x = 1; x < (LeafNodeType::DIM - 1); ++x)
2903   Объявляет — const Index offsetX = x << (2 * LeafNodeType::LOG2DIM);
2904   Цикл — for (Index y = 1; y < (LeafNodeType::DIM - 1); ++y)
2905     Объявляет — const Index offsetXY = offsetX + (y << LeafNodeType::LOG2DIM);
2906     Цикл — for (Index z = 1; z < (LeafNodeType::DIM - 1); ++z)
2907       Вызывает mCore.push_back(offsetXY + z)
2913 Вызывает mInternalNeighborsX.clear()
2914 Вызывает mInternalNeighborsX.reserve(LeafNodeType::SIZE - (LeafNodeType::DIM * LeafNodeType::DIM))
2916 Цикл — for (Index x = 0; x < (LeafNodeType::DIM - 1); ++x)
2917   Объявляет — const Index offsetX = x << (2 * LeafNodeType::LOG2DIM);
2918   Цикл — for (Index y = 0; y < LeafNodeType::DIM; ++y)
2919     Объявляет — const Index offsetXY = offsetX + (y << LeafNodeType::LOG2DIM);
2920     Цикл — for (Index z = 0; z < LeafNodeType::DIM; ++z)
2921       Вызывает mInternalNeighborsX.push_back(offsetXY + z)
2927 Вызывает mInternalNeighborsY.clear()
2928 Вызывает mInternalNeighborsY.reserve(LeafNodeType::SIZE - (LeafNodeType::DIM * LeafNodeType::DIM))
2930 Цикл — for (Index x = 0; x < LeafNodeType::DIM; ++x)
2931   Объявляет — const Index offsetX = x << (2 * LeafNodeType::LOG2DIM);
2932   Цикл — for (Index y = 0; y < (LeafNodeType::DIM - 1); ++y)
2933     Объявляет — const Index offsetXY = offsetX + (y << LeafNodeType::LOG2DIM);
2934     Цикл — for (Index z = 0; z < LeafNodeType::DIM; ++z)
2935       Вызывает mInternalNeighborsY.push_back(offsetXY + z)
2941 Вызывает mInternalNeighborsZ.clear()
2942 Вызывает mInternalNeighborsZ.reserve(LeafNodeType::SIZE - (LeafNodeType::DIM * LeafNodeType::DIM))
2944 Цикл — for (Index x = 0; x < LeafNodeType::DIM; ++x)
2945   Объявляет — const Index offsetX = x << (2 * LeafNodeType::LOG2DIM);
2946   Цикл — for (Index y = 0; y < LeafNodeType::DIM; ++y)
2947     Объявляет — const Index offsetXY = offsetX + (y << LeafNodeType::LOG2DIM);
2948     Цикл — for (Index z = 0; z < (LeafNodeType::DIM - 1); ++z)
2949       Вызывает mInternalNeighborsZ.push_back(offsetXY + z)
2955 Вызывает mMinX.clear()
2956 Вызывает mMinX.reserve(LeafNodeType::DIM * LeafNodeType::DIM)
2958 Цикл — for (Index y = 0; y < LeafNodeType::DIM; ++y)
2959   Объявляет — const Index offsetXY = (y << LeafNodeType::LOG2DIM);
2960   Цикл — for (Index z = 0; z < LeafNodeType::DIM; ++z)
2961     Вызывает mMinX.push_back(offsetXY + z)
2967 Вызывает mMaxX.clear()
2968 Вызывает mMaxX.reserve(LeafNodeType::DIM * LeafNodeType::DIM)
2970 Объявляет — const Index offsetX = (LeafNodeType::DIM - 1) << (2 * LeafNodeType::LOG2DIM);
2971 Цикл — for (Index y = 0; y < LeafNodeType::DIM; ++y)
2972   Объявляет — const Index offsetXY = offsetX + (y << LeafNodeType::LOG2DIM);
2973   Цикл — for (Index z = 0; z < LeafNodeType::DIM; ++z)
2974     Вызывает mMaxX.push_back(offsetXY + z)
2980 Вызывает mMinY.clear()
2981 Вызывает mMinY.reserve(LeafNodeType::DIM * LeafNodeType::DIM)
2983 Цикл — for (Index x = 0; x < LeafNodeType::DIM; ++x)
2984   Объявляет — const Index offsetX = x << (2 * LeafNodeType::LOG2DIM);
2985   Цикл — for (Index z = 0; z < (LeafNodeType::DIM - 1); ++z)
2986     Вызывает mMinY.push_back(offsetX + z)
2992 Вызывает mMaxY.clear()
2993 Вызывает mMaxY.reserve(LeafNodeType::DIM * LeafNodeType::DIM)
2995 Объявляет — const Index offsetY = (LeafNodeType::DIM - 1) << LeafNodeType::LOG2DIM;
2996 Цикл — for (Index x = 0; x < LeafNodeType::DIM; ++x)
2997   Объявляет — const Index offsetX = x << (2 * LeafNodeType::LOG2DIM);
2998   Цикл — for (Index z = 0; z < (LeafNodeType::DIM - 1); ++z)
2999     Вызывает mMaxY.push_back(offsetX + offsetY + z)
3005 Вызывает mMinZ.clear()
3006 Вызывает mMinZ.reserve(LeafNodeType::DIM * LeafNodeType::DIM)
3008 Цикл — for (Index x = 0; x < LeafNodeType::DIM; ++x)
3009   Объявляет — const Index offsetX = x << (2 * LeafNodeType::LOG2DIM);
3010   Цикл — for (Index y = 0; y < LeafNodeType::DIM; ++y)
3011     Объявляет — const Index offsetXY = offsetX + (y << LeafNodeType::LOG2DIM);
3012     Вызывает mMinZ.push_back(offsetXY)
3018 Вызывает mMaxZ.clear()
3019 Вызывает mMaxZ.reserve(LeafNodeType::DIM * LeafNodeType::DIM)
3021 Цикл — for (Index x = 0; x < LeafNodeType::DIM; ++x)
3022   Объявляет — const Index offsetX = x << (2 * LeafNodeType::LOG2DIM);
3023   Цикл — for (Index y = 0; y < LeafNodeType::DIM; ++y)
3024     Объявляет — const Index offsetXY = offsetX + (y << LeafNodeType::LOG2DIM);
3025     Вызывает mMaxZ.push_back(offsetXY + (LeafNodeType::DIM - 1))
```

<a id="sym-1874188"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::VoxelEdgeAccessor::VoxelEdgeAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3042 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::VoxelEdgeAccessor::VoxelEdgeAccessor(AccessorT & _acc)
```

AST · строки 3042–3042

```
3042 Инициализирует — : acc(_acc)
3042 Пустое тело функции.
```

<a id="sym-1874189"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::VoxelEdgeAccessor::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3044 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::VoxelEdgeAccessor::set(Coord ijk)
```

AST · строки 3044–3070

```
3045 Если (_AXIS == 0)
3046   Вызывает acc.setActiveState(ijk)
3047   Операция — --ijk[1]
3048   Вызывает acc.setActiveState(ijk)
3049   Операция — --ijk[2]
3050   Вызывает acc.setActiveState(ijk)
3051   Операция — ++ijk[1]
3052   Вызывает acc.setActiveState(ijk)
3053 Иначе
3053   Если (_AXIS == 1)
3054     Вызывает acc.setActiveState(ijk)
3055     Операция — --ijk[2]
3056     Вызывает acc.setActiveState(ijk)
3057     Операция — --ijk[0]
3058     Вызывает acc.setActiveState(ijk)
3059     Операция — ++ijk[2]
3060     Вызывает acc.setActiveState(ijk)
3061   Иначе
3062     Вызывает acc.setActiveState(ijk)
3063     Операция — --ijk[1]
3064     Вызывает acc.setActiveState(ijk)
3065     Операция — --ijk[0]
3066     Вызывает acc.setActiveState(ijk)
3067     Операция — ++ijk[1]
3068     Вызывает acc.setActiveState(ijk)
```

<a id="sym-1874190"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalInternalVoxelEdges

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3079 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalInternalVoxelEdges(VoxelEdgeAcc & edgeAcc,const LeafNodeT & leafnode,const LeafNodeVoxelOffsets & voxels,const typename LeafNodeT::ValueType iso)
```

AST · строки 3079–3105

```
3084 Объявляет — Index nvo = 1;
3085 Объявляет — const std::vector<Index>* offsets = &voxels.internalNeighborsZ();
3087 Если (VoxelEdgeAcc::AXIS == 0)
3088   Записывает в nvo значение LeafNodeT::DIM * LeafNodeT::DIM
3089   Записывает в offsets значение &voxels.internalNeighborsX()
3090 Иначе
3090   Если (VoxelEdgeAcc::AXIS == 1)
3091     Записывает в nvo значение LeafNodeT::DIM
3092     Записывает в offsets значение &voxels.internalNeighborsY()
3095 Объявляет — const LeafBufferAccessor<LeafNodeT> lhsAcc(leafnode);
3097 Цикл — for (size_t n = 0, N = offsets->size(); n < N; ++n)
3098   Объявляет — const Index& pos = (*offsets)[n];
3099   Объявляет — const bool isActive = leafnode.isValueOn(pos) || leafnode.isValueOn(pos + nvo);
3100   Если (isActive && (isInsideValue(lhsAcc.get(pos), iso) != isInsideValue(lhsAcc.get((pos + nvo)), iso)))
3102     Вызывает edgeAcc.set(leafnode.offsetToGlobalCoord(pos))
```

<a id="sym-1874191"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalExternalVoxelEdges

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3113 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalExternalVoxelEdges(VoxelEdgeAcc & edgeAcc,const TreeAcc & acc,const LeafNodeT & lhsNode,const LeafNodeVoxelOffsets & voxels,const typename LeafNodeT::ValueType iso)
```

AST · строки 3113–3160

```
3119 Объявляет — const std::vector<Index>* lhsOffsets = &voxels.maxX();
3120 Объявляет — const std::vector<Index>* rhsOffsets = &voxels.minX();
3121 Объявляет — Coord ijk = lhsNode.origin();
3123 Если (VoxelEdgeAcc::AXIS == 0)
3124   Обновляет ijk[0] операцией += с LeafNodeT::DIM
3125 Иначе
3125   Если (VoxelEdgeAcc::AXIS == 1)
3126     Обновляет ijk[1] операцией += с LeafNodeT::DIM
3127     Записывает в lhsOffsets значение &voxels.maxY()
3128     Записывает в rhsOffsets значение &voxels.minY()
3129   Иначе
3129     Если (VoxelEdgeAcc::AXIS == 2)
3130       Обновляет ijk[2] операцией += с LeafNodeT::DIM
3131       Записывает в lhsOffsets значение &voxels.maxZ()
3132       Записывает в rhsOffsets значение &voxels.minZ()
3135 Объявляет — typename LeafNodeT::ValueType value;
3136 Объявляет — const LeafNodeT* rhsNodePt = acc.probeConstLeaf(ijk);
3138 Объявляет — const LeafBufferAccessor<LeafNodeT> lhsAcc(lhsNode);
3140 Если (rhsNodePt)
3141   Объявляет — const LeafBufferAccessor<LeafNodeT> rhsAcc(*rhsNodePt);
3143   Цикл — for (size_t n = 0, N = lhsOffsets->size(); n < N; ++n)
3144     Объявляет — const Index& pos = (*lhsOffsets)[n];
3145     Объявляет — bool isActive = lhsNode.isValueOn(pos) || rhsNodePt->isValueOn((*rhsOffsets)[n]);
3146     Если (isActive && (isInsideValue(lhsAcc.get(pos), iso) != isInsideValue(rhsAcc.get((*rhsOffsets)[n]), iso)))
3148       Вызывает edgeAcc.set(lhsNode.offsetToGlobalCoord(pos))
3151 Иначе
3151   Если (!acc.probeValue(ijk, value))
3152     Объявляет — const bool inside = isInsideValue(value, iso);
3153     Цикл — for (size_t n = 0, N = lhsOffsets->size(); n < N; ++n)
3154       Объявляет — const Index& pos = (*lhsOffsets)[n];
3155       Если (lhsNode.isValueOn(pos) && (inside != isInsideValue(lhsAcc.get(pos), iso)))
3156         Вызывает edgeAcc.set(lhsNode.offsetToGlobalCoord(pos))
```

<a id="sym-1874192"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalExternalVoxelEdgesInv

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3168 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::evalExternalVoxelEdgesInv(VoxelEdgeAcc & edgeAcc,const TreeAcc & acc,const LeafNodeT & leafnode,const LeafNodeVoxelOffsets & voxels,const typename LeafNodeT::ValueType iso)
```

AST · строки 3168–3204

```
3174 Объявляет — Coord ijk = leafnode.origin();
3175 Если (VoxelEdgeAcc::AXIS == 0)
3175   Операция — --ijk[0]
3176 Иначе
3176   Если (VoxelEdgeAcc::AXIS == 1)
3176     Операция — --ijk[1]
3177   Иначе
3177     Если (VoxelEdgeAcc::AXIS == 2)
3177       Операция — --ijk[2]
3179 Объявляет — typename LeafNodeT::ValueType value;
3180 Если (!acc.probeConstLeaf(ijk) && !acc.probeValue(ijk, value))
3182   Объявляет — const std::vector<Index>* offsets = &voxels.internalNeighborsX();
3183   Если (VoxelEdgeAcc::AXIS == 1)
3183     Записывает в offsets значение &voxels.internalNeighborsY()
3184   Иначе
3184     Если (VoxelEdgeAcc::AXIS == 2)
3184       Записывает в offsets значение &voxels.internalNeighborsZ()
3186   Объявляет — const LeafBufferAccessor<LeafNodeT> lhsAcc(leafnode);
3188   Объявляет — const bool inside = isInsideValue(value, iso);
3189   Цикл — for (size_t n = 0, N = offsets->size(); n < N; ++n)
3191     Объявляет — const Index& pos = (*offsets)[n];
3192     Если (leafnode.isValueOn(pos) && (inside != isInsideValue(lhsAcc.get(pos), iso)))
3195       Записывает в ijk значение leafnode.offsetToGlobalCoord(pos)
3196       Если (VoxelEdgeAcc::AXIS == 0)
3196         Операция — --ijk[0]
3197       Иначе
3197         Если (VoxelEdgeAcc::AXIS == 1)
3197           Операция — --ijk[1]
3198         Иначе
3198           Если (VoxelEdgeAcc::AXIS == 2)
3198             Операция — --ijk[2]
3200       Вызывает edgeAcc.set(ijk)
```

<a id="sym-1874193"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::IdentifyIntersectingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3215 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::IdentifyIntersectingVoxels(const InputTreeType & inputTree,const std::vector<const InputLeafNodeType * > & inputLeafNodes,const LeafNodeVoxelOffsets & offsets,BoolTreeType & intersectionTree,InputValueType iso)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874197)

<a id="sym-1874194"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::IdentifyIntersectingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3222 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::IdentifyIntersectingVoxels(IdentifyIntersectingVoxels &,tbb::split)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874198)

<a id="sym-1874195"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3223 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::operator ()(const tbb::blocked_range<size_t> &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874199)

<a id="sym-1874196"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3224 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::join(const IdentifyIntersectingVoxels & rhs)
```

AST · строки 3224–3226

```
3225 Вызывает mIntersectionAccessor.tree().merge(rhs.mIntersectionAccessor.tree())
```

<a id="sym-1874197"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::IdentifyIntersectingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3241 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::IdentifyIntersectingVoxels(const InputTreeType & inputTree,const std::vector<const InputLeafNodeType * > & inputLeafNodes,const LeafNodeVoxelOffsets & offsets,BoolTreeType & intersectionTree,InputValueType iso)
```

AST · строки 3241–3254

```
3247 Инициализирует — : mInputAccessor(inputTree) , mInputNodes(inputLeafNodes.data()) , mIntersectionTree(false) , mIntersectionAccessor(intersectionTree) , mOffsets(offsets) , mIsovalue(iso)
3253 Пустое тело функции.
```

<a id="sym-1874198"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::IdentifyIntersectingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3258 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::IdentifyIntersectingVoxels(IdentifyIntersectingVoxels & rhs,tbb::split)
```

AST · строки 3258–3267

```
3260 Инициализирует — : mInputAccessor(rhs.mInputAccessor.tree()) , mInputNodes(rhs.mInputNodes) , mIntersectionTree(false) , mIntersectionAccessor(mIntersectionTree) // use local tree. , mOffsets(rhs.mOffsets) , mIsovalue(rhs.mIsovalue)
3266 Пустое тело функции.
```

<a id="sym-1874199"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3272 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::IdentifyIntersectingVoxels::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 3272–3306

```
3274 Объявляет — VoxelEdgeAccessor<tree::ValueAccessor<BoolTreeType>, 0> xEdgeAcc(mIntersectionAccessor);
3275 Объявляет — VoxelEdgeAccessor<tree::ValueAccessor<BoolTreeType>, 1> yEdgeAcc(mIntersectionAccessor);
3276 Объявляет — VoxelEdgeAccessor<tree::ValueAccessor<BoolTreeType>, 2> zEdgeAcc(mIntersectionAccessor);
3278 Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
3280   Объявляет — const InputLeafNodeType& node = *mInputNodes[n];
3283   Вызывает evalInternalVoxelEdges(xEdgeAcc, node, mOffsets, mIsovalue)
3285   Вызывает evalInternalVoxelEdges(yEdgeAcc, node, mOffsets, mIsovalue)
3287   Вызывает evalInternalVoxelEdges(zEdgeAcc, node, mOffsets, mIsovalue)
3290   Вызывает evalExternalVoxelEdges(xEdgeAcc, mInputAccessor, node, mOffsets, mIsovalue)
3292   Вызывает evalExternalVoxelEdges(yEdgeAcc, mInputAccessor, node, mOffsets, mIsovalue)
3294   Вызывает evalExternalVoxelEdges(zEdgeAcc, mInputAccessor, node, mOffsets, mIsovalue)
3300   Вызывает evalExternalVoxelEdgesInv(xEdgeAcc, mInputAccessor, node, mOffsets, mIsovalue)
3302   Вызывает evalExternalVoxelEdgesInv(yEdgeAcc, mInputAccessor, node, mOffsets, mIsovalue)
3304   Вызывает evalExternalVoxelEdgesInv(zEdgeAcc, mInputAccessor, node, mOffsets, mIsovalue)
```

<a id="sym-1874200"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::identifySurfaceIntersectingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3311 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::identifySurfaceIntersectingVoxels(typename InputTreeType::template ValueConverter<bool>::Type & intersectionTree,const InputTreeType & inputTree,typename InputTreeType::ValueType isovalue)
```

AST · строки 3311–3330

```
3316 Операция — using InputLeafNodeType = typename InputTreeType::LeafNodeType;
3318 Объявляет — std::vector<const InputLeafNodeType*> inputLeafNodes;
3319 Вызывает inputTree.getNodes(inputLeafNodes)
3321 Объявляет — LeafNodeVoxelOffsets offsets;
3322 Вызывает offsets.constructOffsetList<InputLeafNodeType>()
3324 Объявляет — IdentifyIntersectingVoxels<InputTreeType> op( inputTree, inputLeafNodes, offsets, intersectionTree, isovalue);
3327 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, inputLeafNodes.size()), op)
3329 Вызывает maskActiveTileBorders(inputTree, isovalue, intersectionTree)
```

<a id="sym-1874201"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::MaskIntersectingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3345 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::MaskIntersectingVoxels(const InputTreeType & inputTree,const std::vector<BoolLeafNodeType * > & nodes,BoolTreeType & intersectionTree,InputValueType iso)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874205)

<a id="sym-1874202"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::MaskIntersectingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3351 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::MaskIntersectingVoxels(MaskIntersectingVoxels &,tbb::split)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874206)

<a id="sym-1874203"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3352 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::operator ()(const tbb::blocked_range<size_t> &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874207)

<a id="sym-1874204"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3353 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::join(const MaskIntersectingVoxels & rhs)
```

AST · строки 3353–3355

```
3354 Вызывает mIntersectionAccessor.tree().merge(rhs.mIntersectionAccessor.tree())
```

<a id="sym-1874205"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::MaskIntersectingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3369 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::MaskIntersectingVoxels(const InputTreeType & inputTree,const std::vector<BoolLeafNodeType * > & nodes,BoolTreeType & intersectionTree,InputValueType iso)
```

AST · строки 3369–3380

```
3374 Инициализирует — : mInputAccessor(inputTree) , mNodes(nodes.data()) , mIntersectionTree(false) , mIntersectionAccessor(intersectionTree) , mIsovalue(iso)
3379 Пустое тело функции.
```

<a id="sym-1874206"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::MaskIntersectingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3384 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::MaskIntersectingVoxels(MaskIntersectingVoxels & rhs,tbb::split)
```

AST · строки 3384–3392

```
3386 Инициализирует — : mInputAccessor(rhs.mInputAccessor.tree()) , mNodes(rhs.mNodes) , mIntersectionTree(false) , mIntersectionAccessor(mIntersectionTree) // use local tree. , mIsovalue(rhs.mIsovalue)
3391 Пустое тело функции.
```

<a id="sym-1874207"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3397 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskIntersectingVoxels::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 3397–3431

```
3399 Объявляет — VoxelEdgeAccessor<tree::ValueAccessor<BoolTreeType>, 0> xEdgeAcc(mIntersectionAccessor);
3400 Объявляет — VoxelEdgeAccessor<tree::ValueAccessor<BoolTreeType>, 1> yEdgeAcc(mIntersectionAccessor);
3401 Объявляет — VoxelEdgeAccessor<tree::ValueAccessor<BoolTreeType>, 2> zEdgeAcc(mIntersectionAccessor);
3403 Объявляет — Coord ijk;
3405 Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
3407   Объявляет — const BoolLeafNodeType& node = *mNodes[n];
3409   Цикл — for (auto it = node.cbeginValueOn(); it; ++it)
3411     Если (!it.getValue())
3413       Записывает в ijk значение it.getCoord()
3415       Объявляет — const bool inside = isInsideValue(mInputAccessor.getValue(ijk), mIsovalue);
3417       Если (inside != isInsideValue(mInputAccessor.getValue(ijk.offsetBy(1, 0, 0)), mIsovalue))
3418         Вызывает xEdgeAcc.set(ijk)
3421       Если (inside != isInsideValue(mInputAccessor.getValue(ijk.offsetBy(0, 1, 0)), mIsovalue))
3422         Вызывает yEdgeAcc.set(ijk)
3425       Если (inside != isInsideValue(mInputAccessor.getValue(ijk.offsetBy(0, 0, 1)), mIsovalue))
3426         Вызывает zEdgeAcc.set(ijk)
```

<a id="sym-1874208"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskBorderVoxels::MaskBorderVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3439 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskBorderVoxels::MaskBorderVoxels(const BoolTreeType & maskTree,const std::vector<BoolLeafNodeType * > & maskNodes,BoolTreeType & borderTree)
```

AST · строки 3439–3445

```
3442 Инициализирует — : mMaskTree(&maskTree) , mMaskNodes(maskNodes.data()) , mTmpBorderTree(false) , mBorderTree(&borderTree)
3445 Пустое тело функции.
```

<a id="sym-1874209"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskBorderVoxels::MaskBorderVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3447 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskBorderVoxels::MaskBorderVoxels(MaskBorderVoxels & rhs,tbb::split)
```

AST · строки 3447–3451

```
3448 Инициализирует — : mMaskTree(rhs.mMaskTree) , mMaskNodes(rhs.mMaskNodes) , mTmpBorderTree(false) , mBorderTree(&mTmpBorderTree)
3451 Пустое тело функции.
```

<a id="sym-1874210"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskBorderVoxels::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3453 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskBorderVoxels::join(MaskBorderVoxels & rhs)
```

Передаёт управление mBorderTree->merge с аргументами *rhs.mBorderTree. Сам вызов записан как отдельная инструкция.

AST · строки 3453–3453

```
3453 Вызывает mBorderTree->merge(*rhs.mBorderTree)
```

<a id="sym-1874211"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskBorderVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3455 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskBorderVoxels::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 3455–3502

```
3457 Объявляет — tree::ValueAccessor<const BoolTreeType> maskAcc(*mMaskTree);
3458 Объявляет — tree::ValueAccessor<BoolTreeType> borderAcc(*mBorderTree);
3459 Объявляет — Coord ijk;
3461 Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
3463   Объявляет — const BoolLeafNodeType& node = *mMaskNodes[n];
3465   Цикл — for (auto it = node.cbeginValueOn(); it; ++it)
3467     Записывает в ijk значение it.getCoord()
3469     Объявляет — const bool lhs = it.getValue();
3470     Объявляет — bool rhs = lhs;
3472     Объявляет — bool isEdgeVoxel = false;
3474     Обновляет ijk[2] операцией += с 1
3475     Записывает в isEdgeVoxel значение (maskAcc.probeValue(ijk, rhs) && lhs != rhs)
3477     Обновляет ijk[1] операцией += с 1
3478     Записывает в isEdgeVoxel значение isEdgeVoxel || (maskAcc.probeValue(ijk, rhs) && lhs != rhs)
3480     Обновляет ijk[0] операцией += с 1
3481     Записывает в isEdgeVoxel значение isEdgeVoxel || (maskAcc.probeValue(ijk, rhs) && lhs != rhs)
3483     Обновляет ijk[1] операцией -= с 1
3484     Записывает в isEdgeVoxel значение isEdgeVoxel || (maskAcc.probeValue(ijk, rhs) && lhs != rhs)
3487     Обновляет ijk[2] операцией -= с 1
3488     Записывает в isEdgeVoxel значение isEdgeVoxel || (maskAcc.probeValue(ijk, rhs) && lhs != rhs)
3490     Обновляет ijk[1] операцией += с 1
3491     Записывает в isEdgeVoxel значение isEdgeVoxel || (maskAcc.probeValue(ijk, rhs) && lhs != rhs)
3493     Обновляет ijk[0] операцией -= с 1
3494     Записывает в isEdgeVoxel значение isEdgeVoxel || (maskAcc.probeValue(ijk, rhs) && lhs != rhs)
3496     Если (isEdgeVoxel)
3497       Обновляет ijk[1] операцией -= с 1
3498       Вызывает borderAcc.setValue(ijk, true)
```

<a id="sym-1874212"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SyncMaskValues::SyncMaskValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3518 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SyncMaskValues::SyncMaskValues(const std::vector<BoolLeafNodeType * > & nodes,const BoolTreeType & mask)
```

AST · строки 3518–3520

```
3519 Инициализирует — : mNodes(nodes.data()) , mMaskTree(&mask)
3520 Пустое тело функции.
```

<a id="sym-1874213"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SyncMaskValues::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3522 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SyncMaskValues::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 3522–3543

```
3524 Операция — using ValueOnIter = typename BoolLeafNodeType::ValueOnIter;
3526 Объявляет — tree::ValueAccessor<const BoolTreeType> maskTreeAcc(*mMaskTree);
3528 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
3530   Объявляет — BoolLeafNodeType& node = *mNodes[n];
3532   Объявляет — const BoolLeafNodeType * maskNode = maskTreeAcc.probeConstLeaf(node.origin());
3534   Если (maskNode)
3535     Цикл — for (ValueOnIter it = node.beginValueOn(); it; ++it)
3536       Объявляет — const Index pos = it.pos();
3537       Если (maskNode->getValue(pos))
3538         Вызывает node.setValueOnly(pos, true)
```

<a id="sym-1874214"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSurface::MaskSurface

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3559 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSurface::MaskSurface(const std::vector<BoolLeafNodeType * > & nodes,const BoolTreeType & mask,const math::Transform & inputTransform,const math::Transform & maskTransform,const bool invert)
```

AST · строки 3559–3569

```
3564 Инициализирует — : mNodes(nodes.data()) , mMaskTree(&mask) , mInputTransform(inputTransform) , mMaskTransform(maskTransform) , mMatchingTransforms(mInputTransform == mMaskTransform) , mInvertMask(invert)
3569 Пустое тело функции.
```

<a id="sym-1874215"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSurface::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3571 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskSurface::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 3571–3620

```
3573 Операция — using ValueOnIter = typename BoolLeafNodeType::ValueOnIter;
3575 Объявляет — tree::ValueAccessor<const BoolTreeType> maskTreeAcc(*mMaskTree);
3577 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
3579   Объявляет — BoolLeafNodeType& node = *mNodes[n];
3581   Если (mMatchingTransforms)
3583     Объявляет — const BoolLeafNodeType * maskNode = maskTreeAcc.probeConstLeaf(node.origin());
3585     Если (maskNode)
3587       Цикл — for (ValueOnIter it = node.beginValueOn(); it; ++it)
3588         Объявляет — const Index pos = it.pos();
3589         Если (maskNode->isValueOn(pos) == mInvertMask)
3590           Вызывает node.setValueOnly(pos, true)
3594     Иначе
3596       Если (maskTreeAcc.isValueOn(node.origin()) == mInvertMask)
3597         Цикл — for (ValueOnIter it = node.beginValueOn(); it; ++it)
3598           Вызывает node.setValueOnly(it.pos(), true)
3604   Иначе
3606     Объявляет — Coord ijk;
3608     Цикл — for (ValueOnIter it = node.beginValueOn(); it; ++it)
3610       Записывает в ijk значение mMaskTransform.worldToIndexCellCentered( mInputTransform.indexToWorld(it.getCoord()))
3613       Если (maskTreeAcc.isValueOn(ijk) == mInvertMask)
3614         Вызывает node.setValueOnly(it.pos(), true)
```

<a id="sym-1874216"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::applySurfaceMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3634 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::applySurfaceMask(typename InputGridType::TreeType::template ValueConverter<bool>::Type & intersectionTree,typename InputGridType::TreeType::template ValueConverter<bool>::Type & borderTree,const InputGridType & inputGrid,const GridBase::ConstPtr & maskGrid,const bool invertMask,const typename InputGridType::ValueType isovalue)
```

AST · строки 3634–3694

```
3642 Операция — using InputTreeType = typename InputGridType::TreeType;
3643 Операция — using BoolTreeType = typename InputTreeType::template ValueConverter<bool>::Type;
3644 Операция — using BoolLeafNodeType = typename BoolTreeType::LeafNodeType;
3645 Операция — using BoolGridType = Grid<BoolTreeType>;
3647 Если (!maskGrid)
3647   Завершает вызов без значения
3648 Если (maskGrid->type() != BoolGridType::gridType())
3648   Завершает вызов без значения
3650 Объявляет — const math::Transform& transform = inputGrid.transform();
3651 Объявляет — const InputTreeType& inputTree = inputGrid.tree();
3653 Объявляет — const BoolGridType * surfaceMask = static_cast<const BoolGridType*>(maskGrid.get());
3655 Объявляет — const BoolTreeType& maskTree = surfaceMask->tree();
3656 Объявляет — const math::Transform& maskTransform = surfaceMask->transform();
3660 Объявляет — std::vector<BoolLeafNodeType*> intersectionLeafNodes;
3661 Вызывает intersectionTree.getNodes(intersectionLeafNodes)
3663 Объявляет — const tbb::blocked_range<size_t> intersectionRange(0, intersectionLeafNodes.size());
3665 Вызывает tbb::parallel_for(intersectionRange, MaskSurface<BoolTreeType>( intersectionLeafNodes, maskTree, transform, maskTransform, invertMask))
3672 Объявляет — MaskBorderVoxels<BoolTreeType> borderOp( intersectionTree, intersectionLeafNodes, borderTree);
3674 Вызывает tbb::parallel_reduce(intersectionRange, borderOp)
3679 Объявляет — BoolTreeType tmpIntersectionTree(false);
3681 Объявляет — MaskIntersectingVoxels<InputTreeType> op( inputTree, intersectionLeafNodes, tmpIntersectionTree, isovalue);
3684 Вызывает tbb::parallel_reduce(intersectionRange, op)
3686 Объявляет — std::vector<BoolLeafNodeType*> tmpIntersectionLeafNodes;
3687 Вызывает tmpIntersectionTree.getNodes(tmpIntersectionLeafNodes)
3689 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, tmpIntersectionLeafNodes.size()), SyncMaskValues<BoolTreeType>(tmpIntersectionLeafNodes, intersectionTree))
3692 Вызывает intersectionTree.clear()
3693 Вызывает intersectionTree.merge(tmpIntersectionTree)
```

<a id="sym-1874217"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::ComputeAuxiliaryData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3712 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::ComputeAuxiliaryData(const InputTreeType & inputTree,const std::vector<const BoolLeafNodeType * > & intersectionLeafNodes,Int16TreeType & signFlagsTree,Index32TreeType & pointIndexTree,InputValueType iso)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874221)

<a id="sym-1874218"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::ComputeAuxiliaryData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3718 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::ComputeAuxiliaryData(ComputeAuxiliaryData &,tbb::split)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874222)

<a id="sym-1874219"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3719 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::operator ()(const tbb::blocked_range<size_t> &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874223)

<a id="sym-1874220"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3720 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::join(const ComputeAuxiliaryData & rhs)
```

AST · строки 3720–3723

```
3721 Вызывает mSignFlagsAccessor.tree().merge(rhs.mSignFlagsAccessor.tree())
3722 Вызывает mPointIndexAccessor.tree().merge(rhs.mPointIndexAccessor.tree())
```

<a id="sym-1874221"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::ComputeAuxiliaryData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3739 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::ComputeAuxiliaryData(const InputTreeType & inputTree,const std::vector<const BoolLeafNodeType * > & intersectionLeafNodes,Int16TreeType & signFlagsTree,Index32TreeType & pointIndexTree,InputValueType iso)
```

AST · строки 3739–3754

```
3745 Инициализирует — : mInputAccessor(inputTree) , mIntersectionNodes(intersectionLeafNodes.data()) , mSignFlagsTree(0) , mSignFlagsAccessor(signFlagsTree) , mPointIndexTree(std::numeric_limits<Index32>::max()) , mPointIndexAccessor(pointIndexTree) , mIsovalue(iso)
3753 Вызывает pointIndexTree.root().setBackground(std::numeric_limits<Index32>::max(), false)
```

<a id="sym-1874222"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::ComputeAuxiliaryData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3758 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::ComputeAuxiliaryData(ComputeAuxiliaryData & rhs,tbb::split)
```

AST · строки 3758–3767

```
3759 Инициализирует — : mInputAccessor(rhs.mInputAccessor.tree()) , mIntersectionNodes(rhs.mIntersectionNodes) , mSignFlagsTree(0) , mSignFlagsAccessor(mSignFlagsTree) , mPointIndexTree(std::numeric_limits<Index32>::max()) , mPointIndexAccessor(mPointIndexTree) , mIsovalue(rhs.mIsovalue)
3766 Пустое тело функции.
```

<a id="sym-1874223"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3772 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputeAuxiliaryData::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 3772–3843

```
3774 Операция — using Int16LeafNodeType = typename Int16TreeType::LeafNodeType;
3776 Объявляет — Coord ijk;
3777 Объявляет — std::array<InputValueType, 8> cellVertexValues;
3778 Объявляет — std::unique_ptr<Int16LeafNodeType> signsNodePt(nullptr);
3780 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
3782   Объявляет — const BoolLeafNodeType& maskNode = *mIntersectionNodes[n];
3783   Объявляет — const Coord& origin = maskNode.origin();
3785   Объявляет — const InputLeafNodeType* leafPt = mInputAccessor.probeConstLeaf(origin);
3787   Если (!signsNodePt.get())
3787     Вызывает signsNodePt.reset(new Int16LeafNodeType(origin, 0))
3788   Иначе
3788     Вызывает signsNodePt->setOrigin(origin)
3790   Объявляет — bool updatedNode = false;
3792   Цикл — for (auto it = maskNode.cbeginValueOn(); it; ++it)
3794     Объявляет — const Index pos = it.pos();
3795     Записывает в ijk значение BoolLeafNodeType::offsetToLocalCoord(pos)
3797     Объявляет — const bool inclusiveCell = leafPt && isInternalLeafCoord<InputLeafNodeType>(ijk);
3799     Если (inclusiveCell)
3799       Вызывает getCellVertexValues(*leafPt, pos, cellVertexValues)
3800     Иначе
3800       Вызывает getCellVertexValues(mInputAccessor, origin + ijk, cellVertexValues)
3802     Объявляет — uint8_t signFlags = computeSignFlags(cellVertexValues, mIsovalue);
3804     Если (signFlags != 0 && signFlags != 0xFF)
3806       Объявляет — const bool inside = signFlags & 0x1;
3808       Объявляет — int edgeFlags = inside ? INSIDE : 0;
3810       Если (!it.getValue())
3811         Обновляет edgeFlags операцией |= с inside != ((signFlags & 0x02) != 0) ? XEDGE : 0
3812         Обновляет edgeFlags операцией |= с inside != ((signFlags & 0x10) != 0) ? YEDGE : 0
3813         Обновляет edgeFlags операцией |= с inside != ((signFlags & 0x08) != 0) ? ZEDGE : 0
3816       Объявляет — const uint8_t ambiguousCellFlags = sAmbiguousFace[signFlags];
3817       Если (ambiguousCellFlags != 0)
3818         Вызывает correctCellSigns(signFlags, ambiguousCellFlags, mInputAccessor, origin + ijk, mIsovalue)
3822       Обновляет edgeFlags операцией |= с int(signFlags)
3824       Вызывает signsNodePt->setValueOn(pos, Int16(edgeFlags))
3825       Записывает в updatedNode значение true
3829   Если (updatedNode)
3830     Объявляет — typename Index32TreeType::LeafNodeType* idxNode = mPointIndexAccessor.touchLeaf(origin);
3832     Вызывает idxNode->topologyUnion(*signsNodePt)
3835     Объявляет — auto* const idxData = idxNode->buffer().data();
3836     Цикл — for (auto it = idxNode->beginValueOn(); it; ++it)
3837       Записывает в idxData[it.pos()] значение 0
3840     Вызывает mSignFlagsAccessor.addLeaf(signsNodePt.release())
```

<a id="sym-1874224"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeAuxiliaryData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3848 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::computeAuxiliaryData(typename InputTreeType::template ValueConverter<Int16>::Type & signFlagsTree,typename InputTreeType::template ValueConverter<Index32>::Type & pointIndexTree,const typename InputTreeType::template ValueConverter<bool>::Type & intersectionTree,const InputTreeType & inputTree,typename InputTreeType::ValueType isovalue)
```

AST · строки 3848–3865

```
3855 Операция — using BoolTreeType = typename InputTreeType::template ValueConverter<bool>::Type;
3856 Операция — using BoolLeafNodeType = typename BoolTreeType::LeafNodeType;
3858 Объявляет — std::vector<const BoolLeafNodeType*> intersectionLeafNodes;
3859 Вызывает intersectionTree.getNodes(intersectionLeafNodes)
3861 Объявляет — ComputeAuxiliaryData<InputTreeType> op( inputTree, intersectionLeafNodes, signFlagsTree, pointIndexTree, isovalue);
3864 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, intersectionLeafNodes.size()), op)
```

<a id="sym-1874225"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodePointCount::LeafNodePointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3876 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodePointCount::LeafNodePointCount(const std::vector<Int16LeafNodeType * > & leafNodes,std::unique_ptr<Index32[]> & leafNodeCount)
```

AST · строки 3876–3879

```
3878 Инициализирует — : mLeafNodes(leafNodes.data()) , mData(leafNodeCount.get())
3879 Пустое тело функции.
```

<a id="sym-1874226"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodePointCount::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3881 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::LeafNodePointCount::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 3881–3897

```
3883 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
3885   Объявляет — Index32 count = 0;
3887   Объявляет — Int16 const * p = mLeafNodes[n]->buffer().data();
3888   Объявляет — Int16 const * const endP = p + Int16LeafNodeType::SIZE;
3890   Цикл с условием — while (p < endP)
3891     Обновляет count операцией += с Index32(sEdgeGroupTable[(SIGNS & *p)][0])
3892     Операция — ++p
3895   Записывает в mData[n] значение count
```

<a id="sym-1874227"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptiveLeafNodePointCount::AdaptiveLeafNodePointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3910 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptiveLeafNodePointCount::AdaptiveLeafNodePointCount(const std::vector<PointIndexLeafNode * > & pointIndexNodes,const std::vector<Int16LeafNodeType * > & signDataNodes,std::unique_ptr<Index32[]> & leafNodeCount)
```

AST · строки 3910–3915

```
3913 Инициализирует — : mPointIndexNodes(pointIndexNodes.data()) , mSignDataNodes(signDataNodes.data()) , mData(leafNodeCount.get())
3915 Пустое тело функции.
```

<a id="sym-1874228"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptiveLeafNodePointCount::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3917 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::AdaptiveLeafNodePointCount::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 3917–3943

```
3919 Операция — using IndexType = typename PointIndexLeafNode::ValueType;
3921 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
3923   Объявляет — const PointIndexLeafNode& node = *mPointIndexNodes[n];
3924   Объявляет — const Int16LeafNodeType& signNode = *mSignDataNodes[n];
3926   Объявляет — size_t count = 0;
3928   Объявляет — std::set<IndexType> uniqueRegions;
3930   Цикл — for (typename PointIndexLeafNode::ValueOnCIter it = node.cbeginValueOn(); it; ++it)
3932     Объявляет — IndexType id = it.getValue();
3934     Если (id == 0)
3935       Обновляет count операцией += с size_t(sEdgeGroupTable[(SIGNS & signNode.getValue(it.pos()))][0])
3936     Иначе
3936       Если (id != IndexType(util::INVALID_IDX))
3937         Вызывает uniqueRegions.insert(id)
3941   Записывает в mData[n] значение Index32(count + uniqueRegions.size())
```

<a id="sym-1874229"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MapPoints::MapPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3957 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MapPoints::MapPoints(const std::vector<PointIndexLeafNode * > & pointIndexNodes,const std::vector<Int16LeafNodeType * > & signDataNodes,std::unique_ptr<Index32[]> & leafNodeCount)
```

AST · строки 3957–3962

```
3960 Инициализирует — : mPointIndexNodes(pointIndexNodes.data()) , mSignDataNodes(signDataNodes.data()) , mData(leafNodeCount.get())
3962 Пустое тело функции.
```

<a id="sym-1874230"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MapPoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3964 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MapPoints::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 3964–3980

```
3966 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
3968   Объявляет — const Int16LeafNodeType& signNode = *mSignDataNodes[n];
3969   Объявляет — PointIndexLeafNode& indexNode = *mPointIndexNodes[n];
3971   Объявляет — Index32 pointOffset = mData[n];
3973   Цикл — for (auto it = indexNode.beginValueOn(); it; ++it)
3974     Объявляет — const Index pos = it.pos();
3975     Вызывает indexNode.setValueOnly(pos, pointOffset)
3976     Объявляет — const int signs = SIGNS & int(signNode.getValue(pos));
3977     Обновляет pointOffset операцией += с Index32(sEdgeGroupTable[signs][0])
```

<a id="sym-1874231"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePolygons::ComputePolygons

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 3998 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePolygons::ComputePolygons(const std::vector<Int16LeafNodeType * > & signFlagsLeafNodes,const Int16TreeType & signFlagsTree,const Index32TreeType & idxTree,PolygonPoolList & polygons,bool invertSurfaceOrientation)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874234)

<a id="sym-1874232"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePolygons::setRefSignTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4005 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePolygons::setRefSignTree(const Int16TreeType * r)
```

Выполняет присваивание mRefSignFlagsTree из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4005–4005

```
4005 Записывает в mRefSignFlagsTree значение r
```

<a id="sym-1874233"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePolygons::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4007 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePolygons::operator ()(const tbb::blocked_range<size_t> &) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874235)

<a id="sym-1874234"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePolygons::ComputePolygons

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4020 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePolygons::ComputePolygons(const std::vector<Int16LeafNodeType * > & signFlagsLeafNodes,const Int16TreeType & signFlagsTree,const Index32TreeType & idxTree,PolygonPoolList & polygons,bool invertSurfaceOrientation)
```

AST · строки 4020–4033

```
4026 Инициализирует — : mSignFlagsLeafNodes(signFlagsLeafNodes.data()) , mSignFlagsTree(&signFlagsTree) , mRefSignFlagsTree(nullptr) , mIndexTree(&idxTree) , mPolygonPoolList(&polygons) , mInvertSurfaceOrientation(invertSurfaceOrientation)
4032 Пустое тело функции.
```

<a id="sym-1874235"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePolygons::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4037 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ComputePolygons::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 4037–4116

```
4039 Операция — using Int16ValueAccessor = tree::ValueAccessor<const Int16TreeType>;
4040 Объявляет — Int16ValueAccessor signAcc(*mSignFlagsTree);
4042 Объявляет — tree::ValueAccessor<const Index32TreeType> idxAcc(*mIndexTree);
4044 Объявляет — const bool invertSurfaceOrientation = mInvertSurfaceOrientation;
4046 Объявляет — PrimBuilder mesher;
4047 Объявляет — size_t edgeCount;
4048 Объявляет — Coord ijk, origin;
4051 Объявляет — std::unique_ptr<Int16ValueAccessor> refSignAcc;
4052 Если (mRefSignFlagsTree)
4052   Вызывает refSignAcc.reset(new Int16ValueAccessor(*mRefSignFlagsTree))
4054 Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
4056   Объявляет — const Int16LeafNodeType& node = *mSignFlagsLeafNodes[n];
4057   Записывает в origin значение node.origin()
4060   Записывает в edgeCount значение 0
4061   Объявляет — typename Int16LeafNodeType::ValueOnCIter iter = node.cbeginValueOn();
4062   Цикл — for (; iter; ++iter)
4063     Если (iter.getValue() & XEDGE)
4063       Операция — ++edgeCount
4064     Если (iter.getValue() & YEDGE)
4064       Операция — ++edgeCount
4065     Если (iter.getValue() & ZEDGE)
4065       Операция — ++edgeCount
4068   Если (edgeCount == 0)
4068     Переходит к следующей итерации — continue;
4070   Вызывает mesher.init(edgeCount, (*mPolygonPoolList)[n])
4072   Объявляет — const Int16LeafNodeType *signleafPt = signAcc.probeConstLeaf(origin);
4073   Объявляет — const Index32LeafNodeType *idxLeafPt = idxAcc.probeConstLeaf(origin);
4075   Если (!signleafPt || !idxLeafPt)
4075     Переходит к следующей итерации — continue;
4077   Объявляет — const Int16LeafNodeType *refSignLeafPt = nullptr;
4078   Если (refSignAcc)
4078     Записывает в refSignLeafPt значение refSignAcc->probeConstLeaf(origin)
4080   Объявляет — Vec3i offsets;
4082   Цикл — for (iter = node.cbeginValueOn(); iter; ++iter)
4083     Записывает в ijk значение iter.getCoord()
4085     Объявляет — const Int16 flags = iter.getValue();
4086     Если (!(flags & 0xE00))
4086       Переходит к следующей итерации — continue;
4088     Объявляет — Int16 refFlags = 0;
4089     Если (refSignLeafPt)
4090       Записывает в refFlags значение refSignLeafPt->getValue(iter.pos())
4093     Объявляет — const uint8_t cell = uint8_t(SIGNS & flags);
4095     Если (sEdgeGroupTable[cell][0] > 1)
4096       Записывает в offsets[0] значение (sEdgeGroupTable[cell][1] - 1)
4097       Записывает в offsets[1] значение (sEdgeGroupTable[cell][9] - 1)
4098       Записывает в offsets[2] значение (sEdgeGroupTable[cell][4] - 1)
4100     Иначе
4101       Вызывает offsets.setZero()
4104     Если (ijk[0] > origin[0] && ijk[1] > origin[1] && ijk[2] > origin[2])
4105       Вызывает constructPolygons(invertSurfaceOrientation, flags, refFlags, offsets, ijk, *signleafPt, *idxLeafPt, mesher)
4107     Иначе
4108       Вызывает constructPolygons(invertSurfaceOrientation, flags, refFlags, offsets, ijk, signAcc, idxAcc, mesher)
4113   Вызывает mesher.done()
```

<a id="sym-1874236"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::CopyArray::CopyArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4125 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::CopyArray::CopyArray(T * outputArray,const T * inputArray,size_t outputOffset=0)
```

AST · строки 4125–4128

```
4126 Инициализирует — : mOutputArray(outputArray), mInputArray(inputArray), mOutputOffset(outputOffset)
4127 Пустое тело функции.
```

<a id="sym-1874237"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::CopyArray::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4130 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::CopyArray::operator ()(const tbb::blocked_range<size_t> & inputArrayRange) const
```

AST · строки 4130–4136

```
4132 Объявляет — const size_t offset = mOutputOffset;
4133 Цикл — for (size_t n = inputArrayRange.begin(), N = inputArrayRange.end(); n < N; ++n)
4134   Записывает в mOutputArray[offset + n] значение mInputArray[n]
```

<a id="sym-1874238"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::FlagAndCountQuadsToSubdivide::FlagAndCountQuadsToSubdivide

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4147 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::FlagAndCountQuadsToSubdivide::FlagAndCountQuadsToSubdivide(PolygonPoolList & polygons,const std::vector<uint8_t> & pointFlags,std::unique_ptr<openvdb::Vec3s[]> & points,std::unique_ptr<unsigned[]> & numQuadsToDivide)
```

AST · строки 4147–4156

```
4151 Инициализирует — : mPolygonPoolList(&polygons) , mPointFlags(pointFlags.data()) , mPoints(points.get()) , mNumQuadsToDivide(numQuadsToDivide.get())
4155 Пустое тело функции.
```

<a id="sym-1874239"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::FlagAndCountQuadsToSubdivide::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4158 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::FlagAndCountQuadsToSubdivide::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 4158–4194

```
4160 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
4162   Объявляет — PolygonPool& polygons = (*mPolygonPoolList)[n];
4164   Объявляет — unsigned count = 0;
4167   Цикл — for (size_t i = 0, I = polygons.numQuads(); i < I; ++i)
4169     Объявляет — char& flags = polygons.quadFlags(i);
4171     Если ((flags & POLYFLAG_FRACTURE_SEAM) && !(flags & POLYFLAG_EXTERIOR))
4173       Объявляет — Vec4I& quad = polygons.quad(i);
4175       Объявляет — const bool edgePoly = mPointFlags[quad[0]] || mPointFlags[quad[1]] || mPointFlags[quad[2]] || mPointFlags[quad[3]];
4178       Если (!edgePoly)
4178         Переходит к следующей итерации — continue;
4180       Объявляет — const Vec3s& p0 = mPoints[quad[0]];
4181       Объявляет — const Vec3s& p1 = mPoints[quad[1]];
4182       Объявляет — const Vec3s& p2 = mPoints[quad[2]];
4183       Объявляет — const Vec3s& p3 = mPoints[quad[3]];
4185       Если (!isPlanarQuad(p0, p1, p2, p3, 1e-6f))
4186         Обновляет flags операцией |= с POLYFLAG_SUBDIVIDED
4187         Операция — count++
4192   Записывает в mNumQuadsToDivide[n] значение count
```

<a id="sym-1874240"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SubdivideQuads::SubdivideQuads

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4206 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SubdivideQuads::SubdivideQuads(PolygonPoolList & polygons,const std::unique_ptr<openvdb::Vec3s[]> & points,size_t pointCount,std::unique_ptr<openvdb::Vec3s[]> & centroids,std::unique_ptr<unsigned[]> & numQuadsToDivide,std::unique_ptr<unsigned[]> & centroidOffsets)
```

AST · строки 4206–4219

```
4212 Инициализирует — : mPolygonPoolList(&polygons) , mPoints(points.get()) , mCentroids(centroids.get()) , mNumQuadsToDivide(numQuadsToDivide.get()) , mCentroidOffsets(centroidOffsets.get()) , mPointCount(pointCount)
4218 Пустое тело функции.
```

<a id="sym-1874241"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SubdivideQuads::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4221 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::SubdivideQuads::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 4221–4326

```
4223 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
4225   Объявляет — PolygonPool& polygons = (*mPolygonPoolList)[n];
4227   Объявляет — const size_t nonplanarCount = size_t(mNumQuadsToDivide[n]);
4229   Если (nonplanarCount > 0)
4231     Объявляет — PolygonPool tmpPolygons;
4232     Вызывает tmpPolygons.resetQuads(polygons.numQuads() - nonplanarCount)
4233     Вызывает tmpPolygons.resetTriangles(polygons.numTriangles() + size_t(4) * nonplanarCount)
4235     Объявляет — size_t offset = mCentroidOffsets[n];
4237     Объявляет — size_t triangleIdx = 0;
4239     Цикл — for (size_t i = 0, I = polygons.numQuads(); i < I; ++i)
4241       Объявляет — const char quadFlags = polygons.quadFlags(i);
4242       Если (!(quadFlags & POLYFLAG_SUBDIVIDED))
4242         Переходит к следующей итерации — continue;
4244       Объявляет — unsigned newPointIdx = unsigned(offset + mPointCount);
4246       Объявляет — openvdb::Vec4I& quad = polygons.quad(i);
4248       Записывает в mCentroids[offset] значение (mPoints[quad[0]] + mPoints[quad[1]] + mPoints[quad[2]] + mPoints[quad[3]]) * 0.25f
4251       Операция — ++offset
4254       Объявляет — Vec3I& triangle = tmpPolygons.triangle(triangleIdx);
4256       Записывает в triangle[0] значение quad[0]
4257       Записывает в triangle[1] значение newPointIdx
4258       Записывает в triangle[2] значение quad[3]
4260       Записывает в tmpPolygons.triangleFlags(triangleIdx) значение quadFlags
4263       Операция — ++triangleIdx
4266       Объявляет — Vec3I& triangle = tmpPolygons.triangle(triangleIdx);
4268       Записывает в triangle[0] значение quad[0]
4269       Записывает в triangle[1] значение quad[1]
4270       Записывает в triangle[2] значение newPointIdx
4272       Записывает в tmpPolygons.triangleFlags(triangleIdx) значение quadFlags
4275       Операция — ++triangleIdx
4278       Объявляет — Vec3I& triangle = tmpPolygons.triangle(triangleIdx);
4280       Записывает в triangle[0] значение quad[1]
4281       Записывает в triangle[1] значение quad[2]
4282       Записывает в triangle[2] значение newPointIdx
4284       Записывает в tmpPolygons.triangleFlags(triangleIdx) значение quadFlags
4288       Операция — ++triangleIdx
4291       Объявляет — Vec3I& triangle = tmpPolygons.triangle(triangleIdx);
4293       Записывает в triangle[0] значение quad[2]
4294       Записывает в triangle[1] значение quad[3]
4295       Записывает в triangle[2] значение newPointIdx
4297       Записывает в tmpPolygons.triangleFlags(triangleIdx) значение quadFlags
4300       Операция — ++triangleIdx
4302       Записывает в quad[0] значение util::INVALID_IDX
4306     Цикл — for (size_t i = 0, I = polygons.numTriangles(); i < I; ++i)
4307       Записывает в tmpPolygons.triangle(triangleIdx) значение polygons.triangle(i)
4308       Записывает в tmpPolygons.triangleFlags(triangleIdx) значение polygons.triangleFlags(i)
4309       Операция — ++triangleIdx
4312     Объявляет — size_t quadIdx = 0;
4313     Цикл — for (size_t i = 0, I = polygons.numQuads(); i < I; ++i)
4314       Объявляет — openvdb::Vec4I& quad = polygons.quad(i);
4316       Если (quad[0] != util::INVALID_IDX)
4317         Записывает в tmpPolygons.quad(quadIdx) значение quad
4318         Записывает в tmpPolygons.quadFlags(quadIdx) значение polygons.quadFlags(i)
4319         Операция — ++quadIdx
4323     Вызывает polygons.copy(tmpPolygons)
```

<a id="sym-1874242"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::subdivideNonplanarSeamLineQuads

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4339 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::subdivideNonplanarSeamLineQuads(PolygonPoolList & polygonPoolList,size_t polygonPoolListSize,PointList & pointList,size_t & pointListSize,std::vector<uint8_t> & pointFlags)
```

AST · строки 4339–4388

```
4346 Объявляет — const tbb::blocked_range<size_t> polygonPoolListRange(0, polygonPoolListSize);
4348 Объявляет — std::unique_ptr<unsigned[]> numQuadsToDivide(new unsigned[polygonPoolListSize]);
4350 Вызывает tbb::parallel_for(polygonPoolListRange, FlagAndCountQuadsToSubdivide(polygonPoolList, pointFlags, pointList, numQuadsToDivide))
4353 Объявляет — std::unique_ptr<unsigned[]> centroidOffsets(new unsigned[polygonPoolListSize]);
4355 Объявляет — size_t centroidCount = 0;
4358 Объявляет — unsigned sum = 0;
4359 Цикл — for (size_t n = 0, N = polygonPoolListSize; n < N; ++n)
4360   Записывает в centroidOffsets[n] значение sum
4361   Обновляет sum операцией += с numQuadsToDivide[n]
4363 Записывает в centroidCount значение size_t(sum)
4366 Объявляет — std::unique_ptr<Vec3s[]> centroidList(new Vec3s[centroidCount]);
4368 Вызывает tbb::parallel_for(polygonPoolListRange, SubdivideQuads(polygonPoolList, pointList, pointListSize, centroidList, numQuadsToDivide, centroidOffsets))
4372 Если (centroidCount > 0)
4374   Объявляет — const size_t newPointListSize = centroidCount + pointListSize;
4376   Объявляет — std::unique_ptr<openvdb::Vec3s[]> newPointList(new openvdb::Vec3s[newPointListSize]);
4378   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, pointListSize), CopyArray<Vec3s>(newPointList.get(), pointList.get()))
4381   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, newPointListSize - pointListSize), CopyArray<Vec3s>(newPointList.get(), centroidList.get(), pointListSize))
4384   Записывает в pointListSize значение newPointListSize
4385   Вызывает pointList.swap(newPointList)
4386   Вызывает pointFlags.resize(pointListSize, 0)
```

<a id="sym-1874243"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ReviseSeamLineFlags::ReviseSeamLineFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4393 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ReviseSeamLineFlags::ReviseSeamLineFlags(PolygonPoolList & polygons,const std::vector<uint8_t> & pointFlags)
```

AST · строки 4393–4398

```
4395 Инициализирует — : mPolygonPoolList(&polygons) , mPointFlags(pointFlags.data())
4397 Пустое тело функции.
```

<a id="sym-1874244"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ReviseSeamLineFlags::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4400 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::ReviseSeamLineFlags::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 4400–4443

```
4402 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
4404   Объявляет — PolygonPool& polygons = (*mPolygonPoolList)[n];
4406   Цикл — for (size_t i = 0, I = polygons.numQuads(); i < I; ++i)
4408     Объявляет — char& flags = polygons.quadFlags(i);
4410     Если (flags & POLYFLAG_FRACTURE_SEAM)
4412       Объявляет — openvdb::Vec4I& verts = polygons.quad(i);
4414       Объявляет — const bool hasSeamLinePoint = mPointFlags[verts[0]] || mPointFlags[verts[1]] || mPointFlags[verts[2]] || mPointFlags[verts[3]];
4418       Если (!hasSeamLinePoint)
4419         Обновляет flags операцией &= с ~POLYFLAG_FRACTURE_SEAM
4424   Цикл — for (size_t i = 0, I = polygons.numTriangles(); i < I; ++i)
4426     Объявляет — char& flags = polygons.triangleFlags(i);
4428     Если (flags & POLYFLAG_FRACTURE_SEAM)
4430       Объявляет — openvdb::Vec3I& verts = polygons.triangle(i);
4432       Объявляет — const bool hasSeamLinePoint = mPointFlags[verts[0]] || mPointFlags[verts[1]] || mPointFlags[verts[2]];
4435       Если (!hasSeamLinePoint)
4436         Обновляет flags операцией &= с ~POLYFLAG_FRACTURE_SEAM
```

<a id="sym-1874245"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::reviseSeamLineFlags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4452 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::reviseSeamLineFlags(PolygonPoolList & polygonPoolList,size_t polygonPoolListSize,std::vector<uint8_t> & pointFlags)
```

AST · строки 4452–4457

```
4455 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, polygonPoolListSize), ReviseSeamLineFlags(polygonPoolList, pointFlags))
```

<a id="sym-1874246"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskDisorientedTrianglePoints::MaskDisorientedTrianglePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4466 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskDisorientedTrianglePoints::MaskDisorientedTrianglePoints(const InputTreeType & inputTree,const PolygonPoolList & polygons,const PointList & pointList,std::unique_ptr<uint8_t[]> & pointMask,const math::Transform & transform,bool invertSurfaceOrientation)
```

AST · строки 4466–4476

```
4469 Инициализирует — : mInputTree(&inputTree) , mPolygonPoolList(&polygons) , mPointList(&pointList) , mPointMask(pointMask.get()) , mTransform(transform) , mInvertSurfaceOrientation(invertSurfaceOrientation)
4475 Пустое тело функции.
```

<a id="sym-1874247"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskDisorientedTrianglePoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4478 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::MaskDisorientedTrianglePoints::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 4478–4527

```
4480 Операция — using ValueType = typename InputTreeType::LeafNodeType::ValueType;
4482 Объявляет — tree::ValueAccessor<const InputTreeType> inputAcc(*mInputTree);
4483 Объявляет — Vec3s centroid, normal;
4484 Объявляет — Coord ijk;
4486 Объявляет — const bool invertGradientDir = mInvertSurfaceOrientation || isBoolValue<ValueType>();
4488 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
4490   Объявляет — const PolygonPool& polygons = (*mPolygonPoolList)[n];
4492   Цикл — for (size_t i = 0, I = polygons.numTriangles(); i < I; ++i)
4494     Объявляет — const Vec3I& verts = polygons.triangle(i);
4496     Объявляет — const Vec3s& v0 = (*mPointList)[verts[0]];
4497     Объявляет — const Vec3s& v1 = (*mPointList)[verts[1]];
4498     Объявляет — const Vec3s& v2 = (*mPointList)[verts[2]];
4500     Записывает в normal значение (v2 - v0).cross((v1 - v0))
4501     Вызывает normal.normalize()
4503     Записывает в centroid значение (v0 + v1 + v2) * (1.0f / 3.0f)
4504     Записывает в ijk значение mTransform.worldToIndexCellCentered(centroid)
4506     Объявляет — Vec3s dir( math::ISGradient<math::CD_2ND>::result(inputAcc, ijk) );
4507     Вызывает dir.normalize()
4509     Если (invertGradientDir)
4510       Записывает в dir значение -dir
4514     Если (dir.dot(normal) < -0.5f)
4519       Записывает в mPointMask[verts[0]] значение 1
4520       Записывает в mPointMask[verts[1]] значение 1
4521       Записывает в mPointMask[verts[2]] значение 1
```

<a id="sym-1874248"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::relaxDisorientedTriangles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4541 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::relaxDisorientedTriangles(bool invertSurfaceOrientation,const InputTree & inputTree,const math::Transform & transform,PolygonPoolList & polygonPoolList,size_t polygonPoolListSize,PointList & pointList,const size_t pointListSize)
```

AST · строки 4541–4610

```
4550 Объявляет — const tbb::blocked_range<size_t> polygonPoolListRange(0, polygonPoolListSize);
4552 Объявляет — std::unique_ptr<uint8_t[]> pointMask(new uint8_t[pointListSize]);
4553 Вызывает fillArray(pointMask.get(), uint8_t(0), pointListSize)
4555 Вызывает tbb::parallel_for(polygonPoolListRange, MaskDisorientedTrianglePoints<InputTree>( inputTree, polygonPoolList, pointList, pointMask, transform, invertSurfaceOrientation))
4559 Объявляет — std::unique_ptr<uint8_t[]> pointUpdates(new uint8_t[pointListSize]);
4560 Вызывает fillArray(pointUpdates.get(), uint8_t(0), pointListSize)
4562 Объявляет — std::unique_ptr<Vec3s[]> newPoints(new Vec3s[pointListSize]);
4563 Вызывает fillArray(newPoints.get(), Vec3s(0.0f, 0.0f, 0.0f), pointListSize)
4565 Цикл — for (size_t n = 0, N = polygonPoolListSize; n < N; ++n)
4567   Объявляет — PolygonPool& polygons = polygonPoolList[n];
4569   Цикл — for (size_t i = 0, I = polygons.numQuads(); i < I; ++i)
4570     Объявляет — openvdb::Vec4I& verts = polygons.quad(i);
4572     Цикл — for (int v = 0; v < 4; ++v)
4574       Объявляет — const unsigned pointIdx = verts[v];
4576       Если (pointMask[pointIdx] == 1)
4578         Обновляет newPoints[pointIdx] операцией += с pointList[verts[0]] + pointList[verts[1]] + pointList[verts[2]] + pointList[verts[3]]
4582         Записывает в pointUpdates[pointIdx] значение uint8_t(pointUpdates[pointIdx] + 4)
4587   Цикл — for (size_t i = 0, I = polygons.numTriangles(); i < I; ++i)
4588     Объявляет — openvdb::Vec3I& verts = polygons.triangle(i);
4590     Цикл — for (int v = 0; v < 3; ++v)
4592       Объявляет — const unsigned pointIdx = verts[v];
4594       Если (pointMask[pointIdx] == 1)
4595         Обновляет newPoints[pointIdx] операцией += с pointList[verts[0]] + pointList[verts[1]] + pointList[verts[2]]
4598         Записывает в pointUpdates[pointIdx] значение uint8_t(pointUpdates[pointIdx] + 3)
4604 Цикл — for (size_t n = 0, N = pointListSize; n < N; ++n)
4605   Если (pointUpdates[n] > 0)
4606     Объявляет — const double weight = 1.0 / double(pointUpdates[n]);
4607     Записывает в pointList[n] значение newPoints[n] * float(weight)
```

<a id="sym-1874249"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::doVolumeToMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4615 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volume_to_mesh_internal::doVolumeToMesh(const GridType & grid,std::vector<Vec3s> & points,std::vector<Vec3I> & triangles,std::vector<Vec4I> & quads,double isovalue,double adaptivity,bool relaxDisorientedTriangles)
```

AST · строки 4615–4669

```
4624 Операция — static_assert(std::is_scalar<typename GridType::ValueType>::value, "volume to mesh conversion is supported only for scalar grids");
4627 Объявляет — VolumeToMesh mesher(isovalue, adaptivity, relaxDisorientedTriangles);
4628 Вызывает mesher(grid)
4631 Вызывает points.clear()
4632 Вызывает points.resize(mesher.pointListSize())
4635 Объявляет — volume_to_mesh_internal::PointListCopy ptnCpy(mesher.pointList(), points);
4636 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, points.size()), ptnCpy)
4637 Вызывает mesher.pointList().reset(nullptr)
4640 Объявляет — PolygonPoolList& polygonPoolList = mesher.polygonPoolList();
4643 Объявляет — size_t numQuads = 0, numTriangles = 0;
4644 Цикл — for (size_t n = 0, N = mesher.polygonPoolListSize(); n < N; ++n)
4645   Объявляет — openvdb::tools::PolygonPool& polygons = polygonPoolList[n];
4646   Обновляет numTriangles операцией += с polygons.numTriangles()
4647   Обновляет numQuads операцией += с polygons.numQuads()
4650 Вызывает triangles.clear()
4651 Вызывает triangles.resize(numTriangles)
4652 Вызывает quads.clear()
4653 Вызывает quads.resize(numQuads)
4657 Объявляет — size_t qIdx = 0, tIdx = 0;
4658 Цикл — for (size_t n = 0, N = mesher.polygonPoolListSize(); n < N; ++n)
4659   Объявляет — openvdb::tools::PolygonPool& polygons = polygonPoolList[n];
4661   Цикл — for (size_t i = 0, I = polygons.numQuads(); i < I; ++i)
4662     Записывает в quads[qIdx++] значение polygons.quad(i)
4665   Цикл — for (size_t i = 0, I = polygons.numTriangles(); i < I; ++i)
4666     Записывает в triangles[tIdx++] значение polygons.triangle(i)
```

<a id="sym-1874250"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::PolygonPool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4680 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::PolygonPool()
```

AST · строки 4680–4688

```
4681 Инициализирует — : mNumQuads(0) , mNumTriangles(0) , mQuads(nullptr) , mTriangles(nullptr) , mQuadFlags(nullptr) , mTriangleFlags(nullptr)
4687 Пустое тело функции.
```

<a id="sym-1874251"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::PolygonPool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4692 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::PolygonPool(const size_t numQuads,const size_t numTriangles)
```

AST · строки 4692–4700

```
4693 Инициализирует — : mNumQuads(numQuads) , mNumTriangles(numTriangles) , mQuads(new openvdb::Vec4I[mNumQuads]) , mTriangles(new openvdb::Vec3I[mNumTriangles]) , mQuadFlags(new char[mNumQuads]) , mTriangleFlags(new char[mNumTriangles])
4699 Пустое тело функции.
```

<a id="sym-1874252"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4704 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::copy(const PolygonPool & rhs)
```

AST · строки 4704–4718

```
4706 Вызывает resetQuads(rhs.numQuads())
4707 Вызывает resetTriangles(rhs.numTriangles())
4709 Цикл — for (size_t i = 0; i < mNumQuads; ++i)
4710   Записывает в mQuads[i] значение rhs.mQuads[i]
4711   Записывает в mQuadFlags[i] значение rhs.mQuadFlags[i]
4714 Цикл — for (size_t i = 0; i < mNumTriangles; ++i)
4715   Записывает в mTriangles[i] значение rhs.mTriangles[i]
4716   Записывает в mTriangleFlags[i] значение rhs.mTriangleFlags[i]
```

<a id="sym-1874253"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::resetQuads

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4722 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::resetQuads(size_t size)
```

AST · строки 4722–4727

```
4724 Записывает в mNumQuads значение size
4725 Вызывает mQuads.reset(new openvdb::Vec4I[mNumQuads])
4726 Вызывает mQuadFlags.reset(new char[mNumQuads])
```

<a id="sym-1874254"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::clearQuads

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4731 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::clearQuads()
```

AST · строки 4731–4736

```
4733 Записывает в mNumQuads значение 0
4734 Вызывает mQuads.reset(nullptr)
4735 Вызывает mQuadFlags.reset(nullptr)
```

<a id="sym-1874255"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::resetTriangles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4740 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::resetTriangles(size_t size)
```

AST · строки 4740–4745

```
4742 Записывает в mNumTriangles значение size
4743 Вызывает mTriangles.reset(new openvdb::Vec3I[mNumTriangles])
4744 Вызывает mTriangleFlags.reset(new char[mNumTriangles])
```

<a id="sym-1874256"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::clearTriangles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4749 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::clearTriangles()
```

AST · строки 4749–4754

```
4751 Записывает в mNumTriangles значение 0
4752 Вызывает mTriangles.reset(nullptr)
4753 Вызывает mTriangleFlags.reset(nullptr)
```

<a id="sym-1874257"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::trimQuads

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4758 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::trimQuads(const size_t n,bool reallocate)
```

AST · строки 4758–4783

```
4760 Если (!(n < mNumQuads))
4760   Возвращает false
4762 Если (reallocate)
4764   Если (n == 0)
4765     Вызывает mQuads.reset(nullptr)
4766   Иначе
4768     Объявляет — std::unique_ptr<openvdb::Vec4I[]> quads(new openvdb::Vec4I[n]);
4769     Объявляет — std::unique_ptr<char[]> flags(new char[n]);
4771     Цикл — for (size_t i = 0; i < n; ++i)
4772       Записывает в quads[i] значение mQuads[i]
4773       Записывает в flags[i] значение mQuadFlags[i]
4776     Вызывает mQuads.swap(quads)
4777     Вызывает mQuadFlags.swap(flags)
4781 Записывает в mNumQuads значение n
4782 Возвращает true
```

<a id="sym-1874258"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::trimTrinagles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4787 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PolygonPool::trimTrinagles(const size_t n,bool reallocate)
```

AST · строки 4787–4812

```
4789 Если (!(n < mNumTriangles))
4789   Возвращает false
4791 Если (reallocate)
4793   Если (n == 0)
4794     Вызывает mTriangles.reset(nullptr)
4795   Иначе
4797     Объявляет — std::unique_ptr<openvdb::Vec3I[]> triangles(new openvdb::Vec3I[n]);
4798     Объявляет — std::unique_ptr<char[]> flags(new char[n]);
4800     Цикл — for (size_t i = 0; i < n; ++i)
4801       Записывает в triangles[i] значение mTriangles[i]
4802       Записывает в flags[i] значение mTriangleFlags[i]
4805     Вызывает mTriangles.swap(triangles)
4806     Вызывает mTriangleFlags.swap(flags)
4810 Записывает в mNumTriangles значение n
4811 Возвращает true
```

<a id="sym-1874259"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::VolumeToMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4819 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::VolumeToMesh(double isovalue,double adaptivity,bool relaxDisorientedTriangles)
```

AST · строки 4819–4839

```
4820 Инициализирует — : mPoints(nullptr) , mPolygons() , mPointListSize(0) , mSeamPointListSize(0) , mPolygonPoolListSize(0) , mIsovalue(isovalue) , mPrimAdaptivity(adaptivity) , mSecAdaptivity(0.0) , mRefGrid(GridBase::ConstPtr()) , mSurfaceMaskGrid(GridBase::ConstPtr()) , mAdaptivityGrid(GridBase::ConstPtr()) , mAdaptivityMaskTree(TreeBase::ConstPtr()) , mRefSignTree(TreeBase::Ptr()) , mRefIdxTree(TreeBase::Ptr()) , mInvertSurfaceMask(false) , mRelaxDisorientedTriangles(relaxDisorientedTriangles) , mQuantizedSeamPoints(nullptr) , mPointFlags(0)
4838 Пустое тело функции.
```

<a id="sym-1874260"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setRefGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4843 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setRefGrid(const GridBase::ConstPtr & grid,double secAdaptivity)
```

AST · строки 4843–4853

```
4845 Записывает в mRefGrid значение grid
4846 Записывает в mSecAdaptivity значение secAdaptivity
4849 Записывает в mRefSignTree значение TreeBase::Ptr()
4850 Записывает в mRefIdxTree значение TreeBase::Ptr()
4851 Записывает в mSeamPointListSize значение 0
4852 Вызывает mQuantizedSeamPoints.reset(nullptr)
```

<a id="sym-1874261"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setSurfaceMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4857 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setSurfaceMask(const GridBase::ConstPtr & mask,bool invertMask)
```

AST · строки 4857–4861

```
4859 Записывает в mSurfaceMaskGrid значение mask
4860 Записывает в mInvertSurfaceMask значение invertMask
```

<a id="sym-1874262"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setSpatialAdaptivity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4865 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setSpatialAdaptivity(const GridBase::ConstPtr & grid)
```

Выполняет присваивание mAdaptivityGrid из grid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4865–4868

```
4867 Записывает в mAdaptivityGrid значение grid
```

<a id="sym-1874263"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setAdaptivityMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4872 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::setAdaptivityMask(const TreeBase::ConstPtr & tree)
```

Выполняет присваивание mAdaptivityMaskTree из tree. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4872–4875

```
4874 Записывает в mAdaptivityMaskTree значение tree
```

<a id="sym-1874264"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 4880 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeToMesh::operator ()(const InputGridType & inputGrid)
```

AST · строки 4880–5179

```
4884 Операция — using InputTreeType = typename InputGridType::TreeType;
4885 Операция — using InputLeafNodeType = typename InputTreeType::LeafNodeType;
4886 Операция — using InputValueType = typename InputLeafNodeType::ValueType;
4890 Операция — using FloatTreeType = typename InputTreeType::template ValueConverter<float>::Type;
4891 Операция — using FloatGridType = Grid<FloatTreeType>;
4892 Операция — using BoolTreeType = typename InputTreeType::template ValueConverter<bool>::Type;
4893 Операция — using Int16TreeType = typename InputTreeType::template ValueConverter<Int16>::Type;
4894 Операция — using Int16LeafNodeType = typename Int16TreeType::LeafNodeType;
4895 Операция — using Index32TreeType = typename InputTreeType::template ValueConverter<Index32>::Type;
4896 Операция — using Index32LeafNodeType = typename Index32TreeType::LeafNodeType;
4899 Записывает в mPointListSize значение 0
4900 Вызывает mPoints.reset()
4901 Записывает в mPolygonPoolListSize значение 0
4902 Вызывает mPolygons.reset()
4903 Вызывает mPointFlags.clear()
4907 Объявляет — const math::Transform& transform = inputGrid.transform();
4908 Объявляет — const InputValueType isovalue = InputValueType(mIsovalue);
4909 Объявляет — const float adaptivityThreshold = float(mPrimAdaptivity);
4910 Объявляет — const bool adaptive = mPrimAdaptivity > 1e-7 || mSecAdaptivity > 1e-7;
4916 Объявляет — const bool invertSurfaceOrientation = (!volume_to_mesh_internal::isBoolValue<InputValueType>() && (inputGrid.getGridClass() != openvdb::GRID_LEVEL_SET));
4921 Объявляет — const InputTreeType& inputTree = inputGrid.tree();
4923 Объявляет — BoolTreeType intersectionTree(false), adaptivityMask(false);
4925 Если (mAdaptivityMaskTree && mAdaptivityMaskTree->type() == BoolTreeType::treeType())
4926   Объявляет — const BoolTreeType *refAdaptivityMask= static_cast<const BoolTreeType*>(mAdaptivityMaskTree.get());
4928   Вызывает adaptivityMask.topologyUnion(*refAdaptivityMask)
4931 Объявляет — Int16TreeType signFlagsTree(0);
4932 Объявляет — Index32TreeType pointIndexTree(std::numeric_limits<Index32>::max());
4937 Вызывает volume_to_mesh_internal::identifySurfaceIntersectingVoxels( intersectionTree, inputTree, isovalue)
4940 Вызывает volume_to_mesh_internal::applySurfaceMask(intersectionTree, adaptivityMask, inputGrid, mSurfaceMaskGrid, mInvertSurfaceMask, isovalue)
4943 Если (intersectionTree.empty())
4943   Завершает вызов без значения
4945 Вызывает volume_to_mesh_internal::computeAuxiliaryData( signFlagsTree, pointIndexTree, intersectionTree, inputTree, isovalue)
4948 Вызывает intersectionTree.clear()
4950 Объявляет — std::vector<Index32LeafNodeType*> pointIndexLeafNodes;
4951 Вызывает pointIndexTree.getNodes(pointIndexLeafNodes)
4953 Объявляет — std::vector<Int16LeafNodeType*> signFlagsLeafNodes;
4954 Вызывает signFlagsTree.getNodes(signFlagsLeafNodes)
4956 Объявляет — const tbb::blocked_range<size_t> auxiliaryLeafNodeRange(0, signFlagsLeafNodes.size());
4961 Объявляет — Int16TreeType* refSignFlagsTree = nullptr;
4962 Объявляет — Index32TreeType* refPointIndexTree = nullptr;
4963 Объявляет — InputTreeType const* refInputTree = nullptr;
4965 Если (mRefGrid && mRefGrid->type() == InputGridType::gridType())
4967   Объявляет — const InputGridType* refGrid = static_cast<const InputGridType*>(mRefGrid.get());
4968   Записывает в refInputTree значение &refGrid->tree()
4970   Если (!mRefSignTree && !mRefIdxTree)
4974     Объявляет — typename Int16TreeType::Ptr refSignFlagsTreePt(new Int16TreeType(0));
4975     Объявляет — typename Index32TreeType::Ptr refPointIndexTreePt( new Index32TreeType(std::numeric_limits<Index32>::max()));
4978     Объявляет — BoolTreeType refIntersectionTree(false);
4980     Вызывает volume_to_mesh_internal::identifySurfaceIntersectingVoxels( refIntersectionTree, *refInputTree, isovalue)
4983     Вызывает volume_to_mesh_internal::computeAuxiliaryData(*refSignFlagsTreePt, *refPointIndexTreePt, refIntersectionTree, *refInputTree, isovalue)
4986     Записывает в mRefSignTree значение refSignFlagsTreePt
4987     Записывает в mRefIdxTree значение refPointIndexTreePt
4990   Если (mRefSignTree && mRefIdxTree)
4994     Записывает в refSignFlagsTree значение static_cast<Int16TreeType*>(mRefSignTree.get())
4995     Записывает в refPointIndexTree значение static_cast<Index32TreeType*>(mRefIdxTree.get())
4999   Если (refSignFlagsTree && refPointIndexTree)
5003     Вызывает volume_to_mesh_internal::markSeamLineData(signFlagsTree, *refSignFlagsTree)
5005     Если (mSeamPointListSize == 0)
5009       Объявляет — std::vector<Int16LeafNodeType*> refSignFlagsLeafNodes;
5010       Вызывает refSignFlagsTree->getNodes(refSignFlagsLeafNodes)
5012       Объявляет — std::unique_ptr<Index32[]> leafNodeOffsets( new Index32[refSignFlagsLeafNodes.size()]);
5015       Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, refSignFlagsLeafNodes.size()), volume_to_mesh_internal::LeafNodePointCount<Int16LeafNodeType::LOG2DIM>( refSignFlagsLeafNodes, leafNodeOffsets))
5020       Объявляет — Index32 count = 0;
5021       Цикл — for (size_t n = 0, N = refSignFlagsLeafNodes.size(); n < N; ++n)
5022         Объявляет — const Index32 tmp = leafNodeOffsets[n];
5023         Записывает в leafNodeOffsets[n] значение count
5024         Обновляет count операцией += с tmp
5026       Записывает в mSeamPointListSize значение size_t(count)
5029       Если (mSeamPointListSize != 0)
5031         Вызывает mQuantizedSeamPoints.reset(new uint32_t[mSeamPointListSize])
5033         Вызывает std::memset(mQuantizedSeamPoints.get(), 0, sizeof(uint32_t) * mSeamPointListSize)
5035         Объявляет — std::vector<Index32LeafNodeType*> refPointIndexLeafNodes;
5036         Вызывает refPointIndexTree->getNodes(refPointIndexLeafNodes)
5038         Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, refPointIndexLeafNodes.size()), volume_to_mesh_internal::MapPoints<Index32LeafNodeType>( refPointIndexLeafNodes, refSignFlagsLeafNodes, leafNodeOffsets))
5044     Если (mSeamPointListSize != 0)
5046       Вызывает tbb::parallel_for(auxiliaryLeafNodeRange, volume_to_mesh_internal::SeamLineWeights<InputTreeType>( signFlagsLeafNodes, inputTree, *refPointIndexTree, *refSignFlagsTree, mQuantizedSeamPoints.get(), isovalue))
5054 Объявляет — const bool referenceMeshing = refSignFlagsTree && refPointIndexTree && refInputTree;
5059 Объявляет — std::unique_ptr<Index32[]> leafNodeOffsets(new Index32[signFlagsLeafNodes.size()]);
5061 Если (adaptive)
5062   Объявляет — volume_to_mesh_internal::MergeVoxelRegions<InputGridType> mergeOp( inputGrid, pointIndexTree, pointIndexLeafNodes, signFlagsLeafNodes, isovalue, adaptivityThreshold, invertSurfaceOrientation);
5066   Если (mAdaptivityGrid && mAdaptivityGrid->type() == FloatGridType::gridType())
5067     Объявляет — const FloatGridType* adaptivityGrid = static_cast<const FloatGridType*>(mAdaptivityGrid.get());
5069     Вызывает mergeOp.setSpatialAdaptivity(*adaptivityGrid)
5072   Если (!adaptivityMask.empty())
5073     Вызывает mergeOp.setAdaptivityMask(adaptivityMask)
5076   Если (referenceMeshing)
5077     Вызывает mergeOp.setRefSignFlagsData(*refSignFlagsTree, float(mSecAdaptivity))
5080   Вызывает tbb::parallel_for(auxiliaryLeafNodeRange, mergeOp)
5082   Объявляет — volume_to_mesh_internal::AdaptiveLeafNodePointCount<Index32LeafNodeType> op(pointIndexLeafNodes, signFlagsLeafNodes, leafNodeOffsets);
5085   Вызывает tbb::parallel_for(auxiliaryLeafNodeRange, op)
5087 Иначе
5089   Объявляет — volume_to_mesh_internal::LeafNodePointCount<Int16LeafNodeType::LOG2DIM> op(signFlagsLeafNodes, leafNodeOffsets);
5092   Вызывает tbb::parallel_for(auxiliaryLeafNodeRange, op)
5097 Объявляет — Index32 pointCount = 0;
5098 Цикл — for (size_t n = 0, N = signFlagsLeafNodes.size(); n < N; ++n)
5099   Объявляет — const Index32 tmp = leafNodeOffsets[n];
5100   Записывает в leafNodeOffsets[n] значение pointCount
5101   Обновляет pointCount операцией += с tmp
5104 Записывает в mPointListSize значение size_t(pointCount)
5105 Вызывает mPoints.reset(new openvdb::Vec3s[mPointListSize])
5106 Вызывает mPointFlags.clear()
5113 Объявляет — volume_to_mesh_internal::ComputePoints<InputTreeType> op(mPoints.get(), inputTree, pointIndexLeafNodes, signFlagsLeafNodes, leafNodeOffsets, transform, mIsovalue);
5117 Если (referenceMeshing)
5118   Вызывает mPointFlags.resize(mPointListSize)
5119   Вызывает op.setRefData(*refInputTree, *refPointIndexTree, *refSignFlagsTree, mQuantizedSeamPoints.get(), mPointFlags.data())
5123 Вызывает tbb::parallel_for(auxiliaryLeafNodeRange, op)
5129 Записывает в mPolygonPoolListSize значение signFlagsLeafNodes.size()
5130 Вызывает mPolygons.reset(new PolygonPool[mPolygonPoolListSize])
5132 Если (adaptive)
5134   Операция — using PrimBuilder = volume_to_mesh_internal::AdaptivePrimBuilder;
5136   Объявляет — volume_to_mesh_internal::ComputePolygons<Int16TreeType, PrimBuilder> op(signFlagsLeafNodes, signFlagsTree, pointIndexTree, mPolygons, invertSurfaceOrientation);
5140   Если (referenceMeshing)
5141     Вызывает op.setRefSignTree(refSignFlagsTree)
5144   Вызывает tbb::parallel_for(auxiliaryLeafNodeRange, op)
5146 Иначе
5148   Операция — using PrimBuilder = volume_to_mesh_internal::UniformPrimBuilder;
5150   Объявляет — volume_to_mesh_internal::ComputePolygons<Int16TreeType, PrimBuilder> op(signFlagsLeafNodes, signFlagsTree, pointIndexTree, mPolygons, invertSurfaceOrientation);
5154   Если (referenceMeshing)
5155     Вызывает op.setRefSignTree(refSignFlagsTree)
5158   Вызывает tbb::parallel_for(auxiliaryLeafNodeRange, op)
5162 Вызывает signFlagsTree.clear()
5163 Вызывает pointIndexTree.clear()
5166 Если (adaptive && mRelaxDisorientedTriangles)
5167   Вызывает volume_to_mesh_internal::relaxDisorientedTriangles(invertSurfaceOrientation, inputTree, transform, mPolygons, mPolygonPoolListSize, mPoints, mPointListSize)
5172 Если (referenceMeshing)
5173   Вызывает volume_to_mesh_internal::subdivideNonplanarSeamLineQuads( mPolygons, mPolygonPoolListSize, mPoints, mPointListSize, mPointFlags)
5176   Вызывает volume_to_mesh_internal::reviseSeamLineFlags(mPolygons, mPolygonPoolListSize, mPointFlags)
```

<a id="sym-1874265"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volumeToMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 5186 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volumeToMesh(const GridType & grid,std::vector<Vec3s> & points,std::vector<Vec3I> & triangles,std::vector<Vec4I> & quads,double isovalue,double adaptivity,bool relaxDisorientedTriangles)
```

Передаёт управление volume_to_mesh_internal::doVolumeToMesh с аргументами grid, points, triangles, quads, isovalue, adaptivity, relaxDisorientedTriangles. Сам вызов записан как отдельная инструкция.

AST · строки 5186–5197

```
5195 Вызывает volume_to_mesh_internal::doVolumeToMesh(grid, points, triangles, quads, isovalue, adaptivity, relaxDisorientedTriangles)
```

<a id="sym-1874266"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::volumeToMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToMesh.h, строка 5200 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::volumeToMesh(const GridType & grid,std::vector<Vec3s> & points,std::vector<Vec4I> & quads,double isovalue)
```

AST · строки 5200–5208

```
5206 Объявляет — std::vector<Vec3I> triangles;
5207 Вызывает volumeToMesh(grid, points, triangles, quads, isovalue, 0.0, true)
```

<a id="sym-1874267"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::fillWithSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 62 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::fillWithSpheres(const GridT & grid,std::vector<openvdb::Vec4s> & spheres,const Vec2i & sphereCount=Vec2i (1,50),bool overlapping=false,float minRadius=1.0,float maxRadius=std::numeric_limits<float>::max (),float isovalue=0.0,int instanceCount=10000,InterrupterT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874311)

<a id="sym-1874268"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 102 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::create(const GridT & grid,float isovalue=0.0,InterrupterT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874312)

Комментарий исходника

```
@brief Extract surface points and construct a spatial acceleration structure.

@return a null pointer if the initialization fails for any reason,
otherwise a unique pointer to a newly-allocated ClosestSurfacePoint object.

@param grid         a scalar level set or fog volume
@param isovalue     the voxel value that determines the surface of the volume
The default value of zero works for signed distance fields,
while fog volumes require a larger positive value
(0.5 is a good initial guess).
@param interrupter  pointer to an object adhering to the util::NullInterrupter interface.
```

<a id="sym-1874269"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::search

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 108 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::search(const std::vector<Vec3R> & points,std::vector<float> & distances)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874315)

Комментарий исходника

```
@brief Compute the distance from each input point to its closest surface point.
@param points       input list of points in world space
@param distances    output list of closest surface point distances
```

<a id="sym-1874270"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::searchAndReplace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 113 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::searchAndReplace(std::vector<Vec3R> & points,std::vector<float> & distances)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874316)

Комментарий исходника

```
@brief Overwrite each input point with its closest surface point.
@param points       input/output list of points in world space
@param distances    output list of closest surface point distances
```

<a id="sym-1874271"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::indexTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 116 · function

```
const Index32TreeT & openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::indexTree() const
```

Границы Ctags · строки 116–116

```
116 Возвращает *mIdxTreePt
```

<a id="sym-1874272"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::signTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 118 · function

```
const Int16TreeT & openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::signTree() const
```

Границы Ctags · строки 118–118

```
118 Возвращает *mSignTreePt
```

<a id="sym-1874273"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::ClosestSurfacePoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 132 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::ClosestSurfacePoint()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1874274"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 134 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::initialize(const GridT &,float isovalue,InterrupterT *)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874313)

<a id="sym-1874275"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::search

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 135 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::search(std::vector<Vec3R> &,std::vector<float> &,bool transformPoints)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874314)

<a id="sym-1874276"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::PointAccessor::PointAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 150 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::PointAccessor::PointAccessor(std::vector<Vec3R> & points)
```

AST · строки 150–153

```
151 Инициализирует — : mPoints(points)
152 Пустое тело функции.
```

<a id="sym-1874277"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::PointAccessor::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 155 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::PointAccessor::add(const Vec3R & pos)
```

Передаёт управление mPoints.push_back с аргументами pos. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает mPoints.push_back(pos)
```

<a id="sym-1874278"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::LeafOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 169 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::LeafOp(std::vector<Vec4R> & leafBoundingSpheres,const std::vector<const Index32LeafT * > & leafNodes,const math::Transform & transform,const PointList & surfacePointList)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874281)

<a id="sym-1874279"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 174 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::run(bool threaded=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874282)

<a id="sym-1874280"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 177 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::operator ()(const tbb::blocked_range<size_t> &) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874283)

<a id="sym-1874281"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::LeafOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 187 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::LeafOp(std::vector<Vec4R> & leafBoundingSpheres,const std::vector<const Index32LeafT * > & leafNodes,const math::Transform & transform,const PointList & surfacePointList)
```

AST · строки 187–197

```
192 Инициализирует — : mLeafBoundingSpheres(leafBoundingSpheres) , mLeafNodes(leafNodes) , mTransform(transform) , mSurfacePointList(surfacePointList)
196 Пустое тело функции.
```

<a id="sym-1874282"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 201 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::run(bool threaded)
```

AST · строки 201–208

```
203 Если (threaded)
204   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mLeafNodes.size()), *this)
205 Иначе
206   Вызывает (*this)(tbb::blocked_range<size_t>(0, mLeafNodes.size()))
```

<a id="sym-1874283"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 212 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::LeafOp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 212–241

```
214 Объявляет — typename Index32LeafT::ValueOnCIter iter;
215 Объявляет — Vec3s avg;
217 Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
218   Записывает в avg[0] значение 0.0
219   Записывает в avg[1] значение 0.0
220   Записывает в avg[2] значение 0.0
222   Объявляет — int count = 0;
223   Цикл — for (iter = mLeafNodes[n]->cbeginValueOn(); iter; ++iter)
224     Обновляет avg операцией += с mSurfacePointList[iter.getValue()]
225     Операция — ++count
227   Если (count > 1)
227     Обновляет avg операцией *= с float(1.0 / double(count))
229   Объявляет — float maxDist = 0.0;
230   Цикл — for (iter = mLeafNodes[n]->cbeginValueOn(); iter; ++iter)
231     Объявляет — float tmpDist = (mSurfacePointList[iter.getValue()] - avg).lengthSqr();
232     Если (tmpDist > maxDist)
232       Записывает в maxDist значение tmpDist
235   Объявляет — Vec4R& sphere = mLeafBoundingSpheres[n];
236   Записывает в sphere[0] значение avg[0]
237   Записывает в sphere[1] значение avg[1]
238   Записывает в sphere[2] значение avg[2]
239   Записывает в sphere[3] значение maxDist * 2.0
```

<a id="sym-1874284"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::NodeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 249 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::NodeOp(std::vector<Vec4R> & nodeBoundingSpheres,const std::vector<IndexRange> & leafRanges,const std::vector<Vec4R> & leafBoundingSpheres)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874287)

<a id="sym-1874285"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 253 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::run(bool threaded=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874288)

<a id="sym-1874286"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 255 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::operator ()(const tbb::blocked_range<size_t> &) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874289)

<a id="sym-1874287"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::NodeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 264 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::NodeOp(std::vector<Vec4R> & nodeBoundingSpheres,const std::vector<IndexRange> & leafRanges,const std::vector<Vec4R> & leafBoundingSpheres)
```

AST · строки 264–271

```
267 Инициализирует — : mNodeBoundingSpheres(nodeBoundingSpheres) , mLeafRanges(leafRanges) , mLeafBoundingSpheres(leafBoundingSpheres)
270 Пустое тело функции.
```

<a id="sym-1874288"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 274 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::run(bool threaded)
```

AST · строки 274–281

```
276 Если (threaded)
277   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mLeafRanges.size()), *this)
278 Иначе
279   Вызывает (*this)(tbb::blocked_range<size_t>(0, mLeafRanges.size()))
```

<a id="sym-1874289"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 284 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::NodeOp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 284–324

```
286 Объявляет — Vec3d avg, pos;
288 Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
290   Записывает в avg[0] значение 0.0
291   Записывает в avg[1] значение 0.0
292   Записывает в avg[2] значение 0.0
294   Объявляет — int count = int(mLeafRanges[n].second) - int(mLeafRanges[n].first);
296   Цикл — for (size_t i = mLeafRanges[n].first; i < mLeafRanges[n].second; ++i)
297     Обновляет avg[0] операцией += с mLeafBoundingSpheres[i][0]
298     Обновляет avg[1] операцией += с mLeafBoundingSpheres[i][1]
299     Обновляет avg[2] операцией += с mLeafBoundingSpheres[i][2]
302   Если (count > 1)
302     Обновляет avg операцией *= с float(1.0 / double(count))
305   Объявляет — double maxDist = 0.0;
307   Цикл — for (size_t i = mLeafRanges[n].first; i < mLeafRanges[n].second; ++i)
308     Записывает в pos[0] значение mLeafBoundingSpheres[i][0]
309     Записывает в pos[1] значение mLeafBoundingSpheres[i][1]
310     Записывает в pos[2] значение mLeafBoundingSpheres[i][2]
311     Объявляет — const auto radiusSqr = mLeafBoundingSpheres[i][3];
313     Объявляет — double tmpDist = (pos - avg).lengthSqr() + radiusSqr;
314     Если (tmpDist > maxDist)
314       Записывает в maxDist значение tmpDist
317   Объявляет — Vec4R& sphere = mNodeBoundingSpheres[n];
319   Записывает в sphere[0] значение avg[0]
320   Записывает в sphere[1] значение avg[1]
321   Записывает в sphere[2] значение avg[2]
322   Записывает в sphere[3] значение maxDist * 2.0
```

<a id="sym-1874290"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::ClosestPointDist

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 336 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::ClosestPointDist(std::vector<Vec3R> & instancePoints,std::vector<float> & instanceDistances,const PointList & surfacePointList,const std::vector<const Index32LeafT * > & leafNodes,const std::vector<IndexRange> & leafRanges,const std::vector<Vec4R> & leafBoundingSpheres,const std::vector<Vec4R> & nodeBoundingSpheres,size_t maxNodeLeafs,bool transformPoints=false)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874295)

<a id="sym-1874291"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 348 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::run(bool threaded=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874296)

<a id="sym-1874292"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 351 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::operator ()(const tbb::blocked_range<size_t> &) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874299)

<a id="sym-1874293"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::evalLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 355 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::evalLeaf(size_t index,const Index32LeafT & leaf) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874297)

<a id="sym-1874294"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::evalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 356 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::evalNode(size_t pointIndex,size_t nodeIndex) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874298)

<a id="sym-1874295"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::ClosestPointDist

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 377 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::ClosestPointDist(std::vector<Vec3R> & instancePoints,std::vector<float> & instanceDistances,const PointList & surfacePointList,const std::vector<const Index32LeafT * > & leafNodes,const std::vector<IndexRange> & leafRanges,const std::vector<Vec4R> & leafBoundingSpheres,const std::vector<Vec4R> & nodeBoundingSpheres,size_t maxNodeLeafs,bool transformPoints)
```

AST · строки 377–399

```
387 Инициализирует — : mInstancePoints(instancePoints) , mInstanceDistances(instanceDistances) , mSurfacePointList(surfacePointList) , mLeafNodes(leafNodes) , mLeafRanges(leafRanges) , mLeafBoundingSpheres(leafBoundingSpheres) , mNodeBoundingSpheres(nodeBoundingSpheres) , mLeafDistances(maxNodeLeafs, 0.0) , mNodeDistances(leafRanges.size(), 0.0) , mTransformPoints(transformPoints) , mClosestPointIndex(0)
398 Пустое тело функции.
```

<a id="sym-1874296"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 404 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::run(bool threaded)
```

AST · строки 404–411

```
406 Если (threaded)
407   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mInstancePoints.size()), *this)
408 Иначе
409   Вызывает (*this)(tbb::blocked_range<size_t>(0, mInstancePoints.size()))
```

<a id="sym-1874297"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::evalLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 415 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::evalLeaf(size_t index,const Index32LeafT & leaf) const
```

AST · строки 415–431

```
417 Объявляет — typename Index32LeafT::ValueOnCIter iter;
418 Объявляет — const Vec3s center = mInstancePoints[index];
419 Объявляет — size_t& closestPointIndex = const_cast<size_t&>(mClosestPointIndex);
421 Цикл — for (iter = leaf.cbeginValueOn(); iter; ++iter)
423   Объявляет — const Vec3s& point = mSurfacePointList[iter.getValue()];
424   Объявляет — float tmpDist = (point - center).lengthSqr();
426   Если (tmpDist < mInstanceDistances[index])
427     Записывает в mInstanceDistances[index] значение tmpDist
428     Записывает в closestPointIndex значение iter.getValue()
```

<a id="sym-1874298"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::evalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 436 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::evalNode(size_t pointIndex,size_t nodeIndex) const
```

AST · строки 436–476

```
438 Если (nodeIndex >= mLeafRanges.size())
438   Завершает вызов без значения
440 Объявляет — const Vec3R& pos = mInstancePoints[pointIndex];
441 Объявляет — float minDist = mInstanceDistances[pointIndex];
442 Объявляет — size_t minDistIdx = 0;
443 Объявляет — Vec3R center;
444 Объявляет — bool updatedDist = false;
446 Цикл — for (size_t i = mLeafRanges[nodeIndex].first, n = 0; i < mLeafRanges[nodeIndex].second; ++i, ++n)
449   Объявляет — float& distToLeaf = const_cast<float&>(mLeafDistances[n]);
451   Записывает в center[0] значение mLeafBoundingSpheres[i][0]
452   Записывает в center[1] значение mLeafBoundingSpheres[i][1]
453   Записывает в center[2] значение mLeafBoundingSpheres[i][2]
454   Объявляет — const auto radiusSqr = mLeafBoundingSpheres[i][3];
456   Записывает в distToLeaf значение float(std::max(0.0, (pos - center).lengthSqr() - radiusSqr))
458   Если (distToLeaf < minDist)
459     Записывает в minDist значение distToLeaf
460     Записывает в minDistIdx значение i
461     Записывает в updatedDist значение true
465 Если (!updatedDist)
465   Завершает вызов без значения
467 Вызывает evalLeaf(pointIndex, *mLeafNodes[minDistIdx])
469 Цикл — for (size_t i = mLeafRanges[nodeIndex].first, n = 0; i < mLeafRanges[nodeIndex].second; ++i, ++n)
472   Если (mLeafDistances[n] < mInstanceDistances[pointIndex] && i != minDistIdx)
473     Вызывает evalLeaf(pointIndex, *mLeafNodes[i])
```

<a id="sym-1874299"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 481 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::ClosestPointDist::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 481–518

```
483 Объявляет — Vec3R center;
484 Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
486   Объявляет — const Vec3R& pos = mInstancePoints[n];
487   Объявляет — float minDist = mInstanceDistances[n];
488   Объявляет — size_t minDistIdx = 0;
490   Цикл — for (size_t i = 0, I = mNodeDistances.size(); i < I; ++i)
491     Объявляет — float& distToNode = const_cast<float&>(mNodeDistances[i]);
493     Записывает в center[0] значение mNodeBoundingSpheres[i][0]
494     Записывает в center[1] значение mNodeBoundingSpheres[i][1]
495     Записывает в center[2] значение mNodeBoundingSpheres[i][2]
496     Объявляет — const auto radiusSqr = mNodeBoundingSpheres[i][3];
498     Записывает в distToNode значение float(std::max(0.0, (pos - center).lengthSqr() - radiusSqr))
500     Если (distToNode < minDist)
501       Записывает в minDist значение distToNode
502       Записывает в minDistIdx значение i
506   Вызывает evalNode(n, minDistIdx)
508   Цикл — for (size_t i = 0, I = mNodeDistances.size(); i < I; ++i)
509     Если (mNodeDistances[i] < mInstanceDistances[n] && i != minDistIdx)
510       Вызывает evalNode(n, i)
514   Записывает в mInstanceDistances[n] значение std::sqrt(mInstanceDistances[n])
516   Если (mTransformPoints)
516     Записывает в mInstancePoints[n] значение mSurfacePointList[mClosestPointIndex]
```

<a id="sym-1874300"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::UpdatePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 524 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::UpdatePoints(const Vec4s & sphere,const std::vector<Vec3R> & points,std::vector<float> & distances,std::vector<unsigned char> & mask,bool overlapping)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874307)

<a id="sym-1874301"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::radius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 531 · function

```
float openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::radius() const
```

AST · строки 531–531

```
531 Возвращает mRadius
```

<a id="sym-1874302"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::index

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 532 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::index() const
```

AST · строки 532–532

```
532 Возвращает mIndex
```

<a id="sym-1874303"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 534 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::run(bool threaded=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874309)

<a id="sym-1874304"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::UpdatePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 537 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::UpdatePoints(UpdatePoints &,tbb::split)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874308)

<a id="sym-1874305"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 538 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::operator ()(const tbb::blocked_range<size_t> & range)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874310)

<a id="sym-1874306"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 539 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::join(const UpdatePoints & rhs)
```

AST · строки 539–545

```
541 Если (rhs.mRadius > mRadius)
542   Записывает в mRadius значение rhs.mRadius
543   Записывает в mIndex значение rhs.mIndex
```

<a id="sym-1874307"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::UpdatePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 558 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::UpdatePoints(const Vec4s & sphere,const std::vector<Vec3R> & points,std::vector<float> & distances,std::vector<unsigned char> & mask,bool overlapping)
```

AST · строки 558–572

```
564 Инициализирует — : mSphere(sphere) , mPoints(points) , mDistances(distances) , mMask(mask) , mOverlapping(overlapping) , mRadius(0.0) , mIndex(0)
571 Пустое тело функции.
```

<a id="sym-1874308"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::UpdatePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 575 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::UpdatePoints(UpdatePoints & rhs,tbb::split)
```

AST · строки 575–584

```
576 Инициализирует — : mSphere(rhs.mSphere) , mPoints(rhs.mPoints) , mDistances(rhs.mDistances) , mMask(rhs.mMask) , mOverlapping(rhs.mOverlapping) , mRadius(0.0) , mIndex(0)
583 Пустое тело функции.
```

<a id="sym-1874309"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 587 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::run(bool threaded)
```

AST · строки 587–594

```
589 Если (threaded)
590   Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, mPoints.size()), *this)
591 Иначе
592   Вызывает (*this)(tbb::blocked_range<size_t>(0, mPoints.size()))
```

<a id="sym-1874310"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 597 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::v2s_internal::UpdatePoints::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 597–623

```
599 Объявляет — Vec3s pos;
600 Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
601   Если (mMask[n])
601     Переходит к следующей итерации — continue;
603   Записывает в pos.x() значение float(mPoints[n].x()) - mSphere[0]
604   Записывает в pos.y() значение float(mPoints[n].y()) - mSphere[1]
605   Записывает в pos.z() значение float(mPoints[n].z()) - mSphere[2]
607   Объявляет — float dist = pos.length();
609   Если (dist < mSphere[3])
610     Записывает в mMask[n] значение 1
611     Переходит к следующей итерации — continue;
614   Если (!mOverlapping)
615     Записывает в mDistances[n] значение std::min(mDistances[n], (dist - mSphere[3]))
618   Если (mDistances[n] > mRadius)
619     Записывает в mRadius значение mDistances[n]
620     Записывает в mIndex значение int(n)
```

<a id="sym-1874311"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::fillWithSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 635 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::fillWithSpheres(const GridT & grid,std::vector<openvdb::Vec4s> & spheres,const Vec2i & sphereCount,bool overlapping,float minRadius,float maxRadius,float isovalue,int instanceCount,InterrupterT * interrupter)
```

AST с фрагментами · строки 635–819

```
646 Вызывает spheres.clear()
648 Если (grid.empty())
648   Завершает вызов без значения
650 Объявляет — const int minSphereCount = sphereCount[0], maxSphereCount = sphereCount[1];
653 Если ((minSphereCount > maxSphereCount) || (maxSphereCount < 1))
654   Вызывает OPENVDB_LOG_WARN("fillWithSpheres: minimum sphere count (" << minSphereCount << ") exceeds maximum count (" << maxSphereCount << ")")
656   Завершает вызов без значения
658 Вызывает spheres.reserve(maxSphereCount)
660 Объявляет — auto gridPtr = grid.copy();
662 Если (gridPtr->getGridClass() == GRID_LEVEL_SET)
668   Записывает в isovalue значение std::min(isovalue, static_cast<float>(gridPtr->background() - math::Tolerance<float>::value()))
670 Иначе
670   Если (gridPtr->getGridClass() == GRID_FOG_VOLUME)
674     Записывает в isovalue значение math::Clamp(isovalue, math::Tolerance<float>::value(), 1.f)
679 Объявляет — auto numVoxels = gridPtr->activeVoxelCount();
680 Если (numVoxels < 10000)
681   Объявляет — const auto scale = 1.0 / math::Cbrt(2.0 * 10000.0 / double(numVoxels));
682   Объявляет — auto scaledXform = gridPtr->transform().copy();
683   Вызывает scaledXform->preScale(scale)
685   Объявляет — auto newGridPtr = levelSetRebuild(*gridPtr, isovalue, LEVEL_SET_HALF_WIDTH, LEVEL_SET_HALF_WIDTH, scaledXform.get(), interrupter);
688   Объявляет — const auto newNumVoxels = newGridPtr->activeVoxelCount();
689   Если (newNumVoxels > numVoxels)
690     Вызывает OPENVDB_LOG_DEBUG_RUNTIME("fillWithSpheres: resampled input grid from " << numVoxels << " voxel" << (numVoxels == 1 ? "" : "s") << " to " << newNumVoxels << " voxel" << (newNumVoxels == 1 ? "" : "s"))
693     Записывает в gridPtr значение newGridPtr
694     Записывает в numVoxels значение newNumVoxels
698 Объявляет — const bool addNarrowBandPoints = (numVoxels < 10000);
699 Объявляет — int instances = std::max(instanceCount, maxSphereCount);
701 Операция — using TreeT = typename GridT::TreeType;
702 Операция — using BoolTreeT = typename TreeT::template ValueConverter<bool>::Type;
703 Операция — using Int16TreeT = typename TreeT::template ValueConverter<Int16>::Type;
705 Операция — using RandGen = std::mersenne_twister_engine<uint32_t, 32, 351, 175, 19, 0xccab8ee7, 11, 0xffffffff, 7, 0x31b6ab00, 15, 0xffe50000, 17, 1812433253>;
707 Объявляет — RandGen mtRand(/*seed=*/0);
709 Объявляет — const TreeT& tree = gridPtr->tree();
710 Объявляет — math::Transform transform = gridPtr->transform();
712 Объявляет — std::vector<Vec3R> instancePoints;
715 Объявляет — typename Grid<BoolTreeT>::Ptr interiorMaskPtr;
716 Если (gridPtr->getGridClass() == GRID_LEVEL_SET)
717   Записывает в interiorMaskPtr значение sdfInteriorMask(*gridPtr, isovalue)
718 Иначе
720   Записывает в interiorMaskPtr значение typename Grid<BoolTreeT>::Ptr(Grid<BoolTreeT>::create(false))
721   Вызывает interiorMaskPtr->setTransform(transform.copy())
722   Вызывает interiorMaskPtr->tree().topologyUnion(tree)
725 Если (interrupter && interrupter->wasInterrupted())
725   Завершает вызов без значения
730 Если (!addNarrowBandPoints || (minSphereCount <= 0))
731   Вызывает tools::erodeActiveValues(interiorMaskPtr->tree(), /*iterations=*/1, tools::NN_FACE, tools::IGNORE_TILES)
732   Вызывает tools::pruneInactive(interiorMaskPtr->tree())
733 Иначе
734   Объявляет — auto& maskTree = interiorMaskPtr->tree();
735   Объявляет — auto copyOfTree = StaticPtrCast<BoolTreeT>(maskTree.copy());
736   Вызывает tools::erodeActiveValues(maskTree, /*iterations=*/1, tools::NN_FACE, tools::IGNORE_TILES)
737   Вызывает tools::pruneInactive(maskTree)
738   Если (maskTree.empty())
738     Вызывает interiorMaskPtr->setTree(copyOfTree)
742 Вызывает instancePoints.reserve(instances)
743 Объявляет — v2s_internal::PointAccessor ptnAcc(instancePoints);
745 Объявляет — const auto scatterCount = Index64(addNarrowBandPoints ? (instances / 2) : instances);
747 Объявляет — UniformPointScatter<v2s_internal::PointAccessor, RandGen, InterrupterT> scatter( ptnAcc, scatterCount, mtRand, 1.0, interrupter);
749 Вызывает scatter(*interiorMaskPtr)
752 Если (interrupter && interrupter->wasInterrupted())
752   Завершает вызов без значения
754 Объявляет — auto csp = ClosestSurfacePoint<GridT>::create(*gridPtr, isovalue, interrupter);
755 Если (!csp)
755   Завершает вызов без значения
758 Если (instancePoints.size() < size_t(instances))
759   Объявляет — const Int16TreeT& signTree = csp->signTree();
760   Цикл — for (auto leafIt = signTree.cbeginLeaf(); leafIt; ++leafIt)
761     Цикл — for (auto it = leafIt->cbeginValueOn(); it; ++it)
762       Объявляет — const int flags = int(it.getValue());
763       Если (!(volume_to_mesh_internal::EDGES & flags) && (volume_to_mesh_internal::INSIDE & flags))
766         Вызывает instancePoints.push_back(transform.indexToWorld(it.getCoord()))
768       Если (instancePoints.size() == size_t(instances))
768         Выходит из ближайшего цикла или switch — break;
770     Если (instancePoints.size() == size_t(instances))
770       Выходит из ближайшего цикла или switch — break;
774 Если (interrupter && interrupter->wasInterrupted())
774   Завершает вызов без значения
778 Объявляет — std::vector<float> instanceRadius;
779 Если (!csp->search(instancePoints, instanceRadius))
779   Завершает вызов без значения
781 Объявляет — float largestRadius = 0.0;
782 Объявляет — int largestRadiusIdx = 0;
783 Цикл — for (size_t n = 0, N = instancePoints.size(); n < N; ++n)
784   Если (instanceRadius[n] > largestRadius)
785     Записывает в largestRadius значение instanceRadius[n]
786     Записывает в largestRadiusIdx значение int(n)
790 Объявляет — std::vector<unsigned char> instanceMask(instancePoints.size(), 0);
792 Записывает в minRadius значение float(minRadius * transform.voxelSize()[0])
793 Записывает в maxRadius значение float(maxRadius * transform.voxelSize()[0])
795 Цикл — for (size_t s = 0, S = std::min(size_t(maxSphereCount), instancePoints.size()); s < S; ++s)
797   Если (interrupter && interrupter->wasInterrupted())
797     Завершает вызов без значения
799   Записывает в largestRadius значение std::min(maxRadius, largestRadius)
801   Если ((int(s) >= minSphereCount) && (largestRadius < minRadius))
801     Выходит из ближайшего цикла или switch — break;
803   Объявляет — const Vec4s sphere( float(instancePoints[largestRadiusIdx].x()), float(instancePoints[largestRadiusIdx].y()), float(instancePoints[largestRadiusIdx].z()), largestRadius);
809   Вызывает spheres.push_back(sphere)
810   Записывает в instanceMask[largestRadiusIdx] значение 1
812   Объявляет — v2s_internal::UpdatePoints op( sphere, instancePoints, instanceRadius, instanceMask, overlapping);
814   Вызывает op.run()
816   Записывает в largestRadius значение op.radius()
817   Записывает в largestRadiusIdx значение op.index()
```

<a id="sym-1874312"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 828 · function

```
ClosestSurfacePoint<GridT>::Ptr openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::create(const GridT & grid,float isovalue,InterrupterT * interrupter)
```

AST · строки 828–833

```
830 Объявляет — auto csp = Ptr{new ClosestSurfacePoint};
831 Если (!csp->initialize(grid, isovalue, interrupter))
831   Вызывает csp.reset()
832 Возвращает csp
```

<a id="sym-1874313"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 839 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::initialize(const GridT & grid,float isovalue,InterrupterT * interrupter)
```

AST · строки 839–958

```
842 Операция — using Index32LeafManagerT = tree::LeafManager<Index32TreeT>;
843 Операция — using ValueT = typename GridT::ValueType;
845 Объявляет — const TreeT& tree = grid.tree();
846 Объявляет — const math::Transform& transform = grid.transform();
850 Объявляет — BoolTreeT mask(false);
851 Вызывает volume_to_mesh_internal::identifySurfaceIntersectingVoxels(mask, tree, ValueT(isovalue))
853 Вызывает mSignTreePt.reset(new Int16TreeT(0))
854 Вызывает mIdxTreePt.reset(new Index32TreeT(std::numeric_limits<Index32>::max()))
857 Вызывает volume_to_mesh_internal::computeAuxiliaryData( *mSignTreePt, *mIdxTreePt, mask, tree, ValueT(isovalue))
860 Если (interrupter && interrupter->wasInterrupted())
860   Возвращает false
864 Операция — using Int16LeafNodeType = typename Int16TreeT::LeafNodeType;
865 Операция — using Index32LeafNodeType = typename Index32TreeT::LeafNodeType;
867 Объявляет — std::vector<Int16LeafNodeType*> signFlagsLeafNodes;
868 Вызывает mSignTreePt->getNodes(signFlagsLeafNodes)
870 Объявляет — const tbb::blocked_range<size_t> auxiliaryLeafNodeRange(0, signFlagsLeafNodes.size());
872 Объявляет — std::unique_ptr<Index32[]> leafNodeOffsets(new Index32[signFlagsLeafNodes.size()]);
874 Вызывает tbb::parallel_for(auxiliaryLeafNodeRange, volume_to_mesh_internal::LeafNodePointCount<Int16LeafNodeType::LOG2DIM> (signFlagsLeafNodes, leafNodeOffsets))
879 Объявляет — Index32 pointCount = 0;
880 Цикл — for (size_t n = 0, N = signFlagsLeafNodes.size(); n < N; ++n)
881   Объявляет — const Index32 tmp = leafNodeOffsets[n];
882   Записывает в leafNodeOffsets[n] значение pointCount
883   Обновляет pointCount операцией += с tmp
886 Записывает в mPointListSize значение size_t(pointCount)
887 Вызывает mSurfacePointList.reset(new Vec3s[mPointListSize])
891 Объявляет — std::vector<Index32LeafNodeType*> pointIndexLeafNodes;
892 Вызывает mIdxTreePt->getNodes(pointIndexLeafNodes)
894 Вызывает tbb::parallel_for(auxiliaryLeafNodeRange, volume_to_mesh_internal::ComputePoints<TreeT>( mSurfacePointList.get(), tree, pointIndexLeafNodes, signFlagsLeafNodes, leafNodeOffsets, transform, ValueT(isovalue)))
899 Если (interrupter && interrupter->wasInterrupted())
899   Возвращает false
901 Объявляет — Index32LeafManagerT idxLeafs(*mIdxTreePt);
903 Операция — using Index32RootNodeT = typename Index32TreeT::RootNodeType;
904 Операция — using Index32NodeChainT = typename Index32RootNodeT::NodeChainType;
905 Операция — static_assert(Index32NodeChainT::Size > 1, "expected tree depth greater than one");
907 Операция — using Index32InternalNodeT = typename Index32NodeChainT::template Get<1>;
909 Объявляет — typename Index32TreeT::NodeCIter nIt = mIdxTreePt->cbeginNode();
910 Вызывает nIt.setMinDepth(Index32TreeT::NodeCIter::LEAF_DEPTH - 1)
911 Вызывает nIt.setMaxDepth(Index32TreeT::NodeCIter::LEAF_DEPTH - 1)
913 Объявляет — std::vector<const Index32InternalNodeT*> internalNodes;
915 Объявляет — const Index32InternalNodeT* node = nullptr;
916 Цикл — for (; nIt; ++nIt)
917   Вызывает nIt.getNode(node)
918   Если (node)
918     Вызывает internalNodes.push_back(node)
921 Вызывает std::vector<IndexRange>().swap(mLeafRanges)
922 Вызывает mLeafRanges.resize(internalNodes.size())
924 Вызывает std::vector<const Index32LeafT*>().swap(mLeafNodes)
925 Вызывает mLeafNodes.reserve(idxLeafs.leafCount())
927 Объявляет — typename Index32InternalNodeT::ChildOnCIter leafIt;
928 Записывает в mMaxNodeLeafs значение 0
929 Цикл — for (size_t n = 0, N = internalNodes.size(); n < N; ++n)
931   Записывает в mLeafRanges[n].first значение mLeafNodes.size()
933   Объявляет — size_t leafCount = 0;
934   Цикл — for (leafIt = internalNodes[n]->cbeginChildOn(); leafIt; ++leafIt)
935     Вызывает mLeafNodes.push_back(&(*leafIt))
936     Операция — ++leafCount
939   Записывает в mMaxNodeLeafs значение std::max(leafCount, mMaxNodeLeafs)
941   Записывает в mLeafRanges[n].second значение mLeafNodes.size()
944 Вызывает std::vector<Vec4R>().swap(mLeafBoundingSpheres)
945 Вызывает mLeafBoundingSpheres.resize(mLeafNodes.size())
947 Объявляет — v2s_internal::LeafOp<Index32LeafT> leafBS( mLeafBoundingSpheres, mLeafNodes, transform, mSurfacePointList);
949 Вызывает leafBS.run()
952 Вызывает std::vector<Vec4R>().swap(mNodeBoundingSpheres)
953 Вызывает mNodeBoundingSpheres.resize(internalNodes.size())
955 Объявляет — v2s_internal::NodeOp nodeBS(mNodeBoundingSpheres, mLeafRanges, mLeafBoundingSpheres);
956 Вызывает nodeBS.run()
957 Возвращает true
```

<a id="sym-1874314"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::search

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 963 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::search(std::vector<Vec3R> & points,std::vector<float> & distances,bool transformPoints)
```

AST · строки 963–976

```
966 Вызывает distances.clear()
967 Вызывает distances.resize(points.size(), std::numeric_limits<float>::infinity())
969 Объявляет — v2s_internal::ClosestPointDist<Index32LeafT> cpd(points, distances, mSurfacePointList, mLeafNodes, mLeafRanges, mLeafBoundingSpheres, mNodeBoundingSpheres, mMaxNodeLeafs, transformPoints);
973 Вызывает cpd.run()
975 Возвращает true
```

<a id="sym-1874315"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::search

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 981 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::search(const std::vector<Vec3R> & points,std::vector<float> & distances)
```

AST · строки 981–984

```
983 Возвращает search(const_cast<std::vector<Vec3R>& >(points), distances, false)
```

<a id="sym-1874316"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::searchAndReplace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/VolumeToSpheres.h, строка 989 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ClosestSurfacePoint::searchAndReplace(std::vector<Vec3R> & points,std::vector<float> & distances)
```

Возвращает результат search с аргументами points, distances, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–993

```
992 Возвращает search(points, distances, true)
```

<a id="sym-1874317"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::PointArray::PointArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 45 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::PointArray::PointArray()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1874318"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::PointArray::PointArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 47 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::PointArray::PointArray(const std::vector<VectorType> & vec)
```

AST · строки 47–50

```
48 Инициализирует — : mVec(vec)
49 Пустое тело функции.
```

<a id="sym-1874319"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::PointArray::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 52 · function

```
const VectorType & openvdb::OPENVDB_VERSION_NAME::tools::lvlset::PointArray::operator [](const Index & i)
```

Возвращает результат индексирования mVec значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mVec.

Границы Ctags · строки 52–52

```
52 Возвращает mVec[i]
```

<a id="sym-1874320"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::PointArray::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 54 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::lvlset::PointArray::size() const
```

Возвращает результат mVec.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает mVec.size()
```

<a id="sym-1874321"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::PointArray::getPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 56 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::PointArray::getPos(size_t n,VectorType & xyz) const
```

AST · строки 56–56

```
56 Записывает в xyz значение mVec[n]
```

<a id="sym-1874322"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::ConvexVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 201 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::ConvexVoxelizer(GridPtr & grid,const bool & threaded=false,InterruptType * interrupter=nullptr)
```

AST · строки 201–210

```
202 Инициализирует — : mGrid(grid) , mVox(ValueT((grid->voxelSize())[0])) , mHw(ValueT(grid->background()/(grid->voxelSize())[0])) , mBg(grid->background()) , mNegBg(-(grid->background())) , mSerial(!threaded) , mInterrupter(interrupter)
209 Пустое тело функции.
```

<a id="sym-1874323"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::~ConvexVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 212 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::~ConvexVoxelizer()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1874324"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 215 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::voxelSize() const
```

AST · строки 215–215

```
215 Возвращает mVox
```

<a id="sym-1874325"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::halfWidth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 218 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::halfWidth() const
```

AST · строки 218–218

```
218 Возвращает mHw
```

<a id="sym-1874326"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 236 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterate()
```

AST · строки 236–261

```
238 Объявляет — static const Index LEAFDIM = LeafT::DIM;
241 Если (!invokeTileCanFit(LEAFDIM))
242   Вызывает thinIterate()
243   Завершает вызов без значения
247 Операция — using ChainT = typename NodeChainT::PopBack;
251 Если (mSerial)
252   Вызывает iterateTile<ChainT>()
254 Вызывает iterateLeaf()
256 Если (!checkInterrupter())
257   Завершает вызов без значения
259 Если (!mSerial)
260   Вызывает tools::signedFloodFill(getTree())
```

<a id="sym-1874327"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::setXYRangeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 272 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::setXYRangeData(const Index &)
```

AST · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-1874328"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileCanFit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 284 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileCanFit(const Index &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 284–284

```
284 Возвращает true
```

<a id="sym-1874329"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::signedDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 290 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::signedDistance(const Vec3T &) const
```

Возвращает результат ValueT с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает ValueT(0)
```

<a id="sym-1874330"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tilePointSignedDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 303 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tilePointSignedDistance(const Vec3T & p) const
```

AST · строки 303–306

```
305 Возвращает static_cast<const Derived*>(this)->signedDistance(p)
```

<a id="sym-1874331"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::__anone47b73840102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 318 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::__anone47b73840102(ValueT&, ValueT&, const ValueT&, const ValueT&)
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — []
318 Возвращает false
```

<a id="sym-1874332"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileCeil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 327 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileCeil(const ValueT & x,const ValueT & step)
```

AST · строки 327–334

```
329 Объявляет — const ValueT offset = ValueT(0.5) * (step - ValueT(1));
331 Возвращает step == ValueT(1) ? static_cast<ValueT>(math::Ceil(perturbDown(x))) : step * static_cast<ValueT>(math::Ceil(perturbDown((x - offset)/step))) + offset
```

<a id="sym-1874333"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileCeil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 343 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileCeil(const ValueT & x,const T & step)
```

AST · строки 343–350

```
345 Операция — static_assert(std::is_integral<T>::value, "Index must be an integral type");
347 Объявляет — const ValueT s = static_cast<ValueT>(step);
349 Возвращает tileCeil(x, s)
```

<a id="sym-1874334"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileFloor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 357 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileFloor(const ValueT & x,const ValueT & step)
```

AST · строки 357–364

```
359 Объявляет — const ValueT offset = ValueT(0.5) * (step - ValueT(1));
361 Возвращает step == ValueT(1) ? static_cast<ValueT>(math::Floor(perturbUp(x))) : step * static_cast<ValueT>(math::Floor(perturbUp((x - offset)/step))) + offset
```

<a id="sym-1874335"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileFloor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 373 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileFloor(const ValueT & x,const T & step)
```

AST · строки 373–380

```
375 Операция — static_assert(std::is_integral<T>::value, "Index must be an integral type");
377 Объявляет — const ValueT s = static_cast<ValueT>(step);
379 Возвращает tileFloor(x, s)
```

<a id="sym-1874336"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::circleBottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 389 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::circleBottom(const ValueT & x0,const ValueT & y0,const ValueT & r,const ValueT & x)
```

AST · строки 389–393

```
392 Возвращает y0 - math::Sqrt(math::Pow2(r) - math::Pow2(x-x0))
```

<a id="sym-1874337"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::circleTop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 402 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::circleTop(const ValueT & x0,const ValueT & y0,const ValueT & r,const ValueT & x)
```

AST · строки 402–406

```
405 Возвращает y0 + math::Sqrt(math::Pow2(r) - math::Pow2(x-x0))
```

<a id="sym-1874338"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::sphereBottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 417 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::sphereBottom(const ValueT & x0,const ValueT & y0,const ValueT & z0,const ValueT & r,const ValueT & x,const ValueT & y)
```

AST · строки 417–421

```
420 Возвращает z0 - math::Sqrt(math::Pow2(r) - math::Pow2(x-x0) - math::Pow2(y-y0))
```

<a id="sym-1874339"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::sphereTop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 432 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::sphereTop(const ValueT & x0,const ValueT & y0,const ValueT & z0,const ValueT & r,const ValueT & x,const ValueT & y)
```

AST · строки 432–436

```
435 Возвращает z0 + math::Sqrt(math::Pow2(r) - math::Pow2(x-x0) - math::Pow2(y-y0))
```

<a id="sym-1874340"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::XYRangeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 450 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::XYRangeData()
```

Явное объявление · строки 450–450

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1874341"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::XYRangeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 457 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::XYRangeData(const ValueT & xmin,const ValueT & xmax,const Index & step=1)
```

Передаёт управление reset с аргументами xmin, xmax, step. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает reset(xmin, xmax, step)
```

<a id="sym-1874342"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::expandYRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 470 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::expandYRange(const ValueT & x,const ValueT & ymin,const ValueT & ymax)
```

AST · строки 470–474

```
472 Вызывает expandYMin(x, ymin)
473 Вызывает expandYMax(x, ymax)
```

<a id="sym-1874343"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::expandYMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 481 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::expandYMin(const ValueT & x,const ValueT & ymin)
```

AST · строки 481–487

```
483 Объявляет — const Index i = worldToIndex(x);
485 Если (std::isfinite(ymin) && ymin < mYMins[i])
486   Записывает в mYMins[i] значение ymin
```

<a id="sym-1874344"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::expandYMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 494 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::expandYMax(const ValueT & x,const ValueT & ymax)
```

AST · строки 494–500

```
496 Объявляет — const Index i = worldToIndex(x);
498 Если (std::isfinite(ymax) && ymax > mYMaxs[i])
499   Записывает в mYMaxs[i] значение ymax
```

<a id="sym-1874345"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::expandYRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 507 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::expandYRange(const ValueT & x,const ValueT & y)
```

AST · строки 507–518

```
509 Если (std::isfinite(y))
510   Объявляет — const Index i = worldToIndex(x);
512   Если (y < mYMins[i])
513     Записывает в mYMins[i] значение y
515   Если (y > mYMaxs[i])
516     Записывает в mYMaxs[i] значение y
```

<a id="sym-1874346"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::setYMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 525 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::setYMin(const ValueT & x,const ValueT & ymin)
```

AST · строки 525–530

```
527 Объявляет — const Index i = worldToIndex(x);
529 Записывает в mYMins[i] значение ymin
```

<a id="sym-1874347"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::setYMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 537 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::setYMax(const ValueT & x,const ValueT & ymax)
```

AST · строки 537–542

```
539 Объявляет — const Index i = worldToIndex(x);
541 Записывает в mYMaxs[i] значение ymax
```

<a id="sym-1874348"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::clearYRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 547 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::clearYRange(const ValueT & x)
```

AST · строки 547–553

```
549 Объявляет — const Index i = worldToIndex(x);
551 Записывает в mYMins[i] значение MAXVALUE
552 Записывает в mYMaxs[i] значение MINVALUE
```

<a id="sym-1874349"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 557 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::clear()
```

AST · строки 557–569

```
559 Записывает в mStep значение 1
560 Записывает в mStepInv значение ValueT(1)
562 Записывает в mXStart значение MAXVALUE
563 Записывает в mXEnd значение MINVALUE
565 Записывает в mSize значение 0
567 Вызывает mYMins.assign(mSize, MAXVALUE)
568 Вызывает mYMaxs.assign(mSize, MINVALUE)
```

<a id="sym-1874350"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 577 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::reset(const ValueT & xmin,const ValueT & xmax,const Index & step=1)
```

AST · строки 577–591

```
579 Вызывает assert(step != 0)
581 Записывает в mStep значение step
582 Записывает в mStepInv значение ValueT(1)/static_cast<ValueT>(mStep)
584 Записывает в mXStart значение tileCeil(xmin, mStep)
585 Записывает в mXEnd значение tileFloor(xmax, mStep)
587 Записывает в mSize значение 1 + indexDistance(mXEnd, mXStart)
589 Вызывает mYMins.assign(mSize, MAXVALUE)
590 Вызывает mYMaxs.assign(mSize, MINVALUE)
```

<a id="sym-1874351"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::step

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 595 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::step() const
```

AST · строки 595–595

```
595 Возвращает mStep
```

<a id="sym-1874352"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 599 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::size() const
```

AST · строки 599–599

```
599 Возвращает mSize
```

<a id="sym-1874353"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::start

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 603 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::start() const
```

AST · строки 603–603

```
603 Возвращает mXStart
```

<a id="sym-1874354"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 607 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::end() const
```

AST · строки 607–607

```
607 Возвращает mXEnd
```

<a id="sym-1874355"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::getX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 612 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::getX(const Index & i) const
```

Возвращает результат indexToWorld с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–612

```
612 Возвращает indexToWorld(i)
```

<a id="sym-1874356"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::getYMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 617 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::getYMin(const Index & i) const
```

AST · строки 617–617

```
617 Вызывает assert(i < mSize)
617 Возвращает mYMins[i]
```

<a id="sym-1874357"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::getYMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 622 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::getYMax(const Index & i) const
```

AST · строки 622–622

```
622 Вызывает assert(i < mSize)
622 Возвращает mYMaxs[i]
```

<a id="sym-1874358"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::getYMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 628 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::getYMin(const ValueT & x) const
```

AST · строки 628–628

```
628 Возвращает mYMins[worldToIndex(x)]
```

<a id="sym-1874359"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::getYMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 634 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::getYMax(const ValueT & x) const
```

AST · строки 634–634

```
634 Возвращает mYMaxs[worldToIndex(x)]
```

<a id="sym-1874360"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::XYData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 642 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::XYData(ValueT & x,ValueT & ymin,ValueT & ymax,const Index & i) const
```

AST · строки 642–647

```
644 Записывает в x значение indexToWorld(i)
645 Записывает в ymin значение mYMins[i]
646 Записывает в ymax значение mYMaxs[i]
```

<a id="sym-1874361"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::isEmpty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 650 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::isEmpty() const
```

AST · строки 650–661

```
652 Если (mSize == 0)
653   Возвращает true
655 Цикл — for (Index i = 0; i < mSize; ++i)
656   Если (mYMins[i] <= mYMaxs[i])
657     Возвращает false
660 Возвращает true
```

<a id="sym-1874362"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 667 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::merge(const XYRangeData & xydata)
```

AST · строки 667–697

```
669 Вызывает assert(mStep == xydata.step())
671 Объявляет — const ValueT start = xydata.start(), end = xydata.end();
673 Объявляет — const std::vector<ValueT>& ymins = xydata.mYMins;
674 Объявляет — const std::vector<ValueT>& ymaxs = xydata.mYMaxs;
676 Если (start < mXStart)
677   Объявляет — const Index n = indexDistance(mXStart, start);
678   Вызывает mYMins.insert(mYMins.begin(), n, MAXVALUE)
679   Вызывает mYMaxs.insert(mYMaxs.begin(), n, MINVALUE)
680   Записывает в mXStart значение start
683 Если (mXEnd < end)
684   Объявляет — const Index m = indexDistance(end, mXEnd);
685   Вызывает mYMins.insert(mYMins.end(), m, MAXVALUE)
686   Вызывает mYMaxs.insert(mYMaxs.end(), m, MINVALUE)
687   Записывает в mXEnd значение end
690 Записывает в mSize значение 1 + indexDistance(mXEnd, mXStart)
692 Объявляет — const Index offset = start < mXStart ? 0 : indexDistance(start, mXStart);
693 Цикл — for (Index i = 0, j = offset; i < ymins.size(); ++i, ++j)
694   Если (mYMins[j] > ymins[i])
694     Записывает в mYMins[j] значение ymins[i]
695   Если (mYMaxs[j] < ymaxs[i])
695     Записывает в mYMaxs[j] значение ymaxs[i]
```

<a id="sym-1874363"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::trim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 702 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::trim()
```

AST · строки 702–739

```
704 Объявляет — Index i = 0;
705 Цикл с условием — while(i < mSize)
706   Если (mYMins[i] > mYMaxs[i])
706     Операция — i++
707   Иначе
707     Выходит из ближайшего цикла или switch — break;
710 Если (i == mSize)
711   Записывает в mSize значение 0
711   Записывает в mXStart значение ValueT(0)
711   Записывает в mXEnd значение ValueT(0)
712   Вызывает mYMins.clear()
712   Вызывает mYMaxs.clear()
713   Завершает вызов без значения
716 Объявляет — Index j = 0;
717 Цикл с условием — while(j < mSize)
718   Объявляет — const Index k = mSize - (j + 1);
719   Если (mYMins[k] > mYMaxs[k])
719     Операция — j++
720   Иначе
720     Выходит из ближайшего цикла или switch — break;
723 Если (i == 0 && j == 0)
724   Завершает вызов без значения
726 Обновляет mSize операцией -= с i + j
727 Обновляет mXStart операцией += с ValueT(i * mStep)
728 Обновляет mXEnd операцией -= с ValueT(j * mStep)
730 Если (i > 0)
731   Вызывает mYMins.erase(mYMins.begin(), mYMins.begin() + i)
732   Вызывает mYMaxs.erase(mYMaxs.begin(), mYMaxs.begin() + i)
735 Если (j > 0)
736   Вызывает mYMins.erase(mYMins.end() - j, mYMins.end())
737   Вызывает mYMaxs.erase(mYMaxs.end() - j, mYMaxs.end())
```

<a id="sym-1874364"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::indexDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 748 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::indexDistance(const ValueT & a,const ValueT & b)
```

AST · строки 748–751

```
750 Возвращает Index(math::Round(mStepInv*math::Abs(a - b)))
```

<a id="sym-1874365"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::worldToIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 754 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::worldToIndex(const ValueT & x) const
```

AST · строки 754–760

```
756 Объявляет — const Index i = Index(math::Round(mStepInv*(x - mXStart)));
757 Вызывает assert(i < mSize)
759 Возвращает i
```

<a id="sym-1874366"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::indexToWorld

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 763 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::XYRangeData::indexToWorld(const Index i) const
```

AST · строки 763–768

```
765 Вызывает assert(i < mSize)
767 Возвращает mXStart + ValueT(i * mStep)
```

<a id="sym-1874367"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::perturbDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 785 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::perturbDown(const ValueT & x)
```

AST · строки 785–785

```
785 Возвращает x - ValueT(EPS)
```

<a id="sym-1874368"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::perturbUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 786 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::perturbUp(const ValueT & x)
```

AST · строки 786–786

```
786 Возвращает x + ValueT(EPS)
```

<a id="sym-1874369"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::voxelCeil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 790 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::voxelCeil(const ValueT & x)
```

AST · строки 790–793

```
792 Возвращает static_cast<ValueT>(math::Ceil(perturbDown(x)))
```

<a id="sym-1874370"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::voxelFloor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 796 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::voxelFloor(const ValueT & x)
```

AST · строки 796–799

```
798 Возвращает static_cast<ValueT>(math::Floor(perturbUp(x)))
```

<a id="sym-1874371"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::thinIterate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 802 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::thinIterate()
```

AST · строки 802–808

```
804 Вызывает invokeSetXYRangeData()
807 Вызывает iterateXYZ<false>()
```

<a id="sym-1874372"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 811 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateTile()
```

AST · строки 811–828

```
813 Операция — using NodeT = typename ChainT::Back;
814 Операция — using PoppedChainT = typename ChainT::PopBack;
816 Объявляет — static const Index DIM = NodeT::DIM;
819 Если (invokeTileCanFit(DIM))
820   Вызывает invokeSetXYRangeData(DIM)
822   Вызывает tileIterateXYZ<NodeT>()
825 Если (!std::is_same_v<PoppedChainT, openvdb::TypeList<>>)
826   Вызывает iterateTile<PoppedChainT>()
```

<a id="sym-1874373"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 831 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateLeaf()
```

AST · строки 831–837

```
833 Вызывает invokeSetXYRangeData()
836 Вызывает iterateXYZ<true>()
```

<a id="sym-1874374"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 841 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ()
```

AST · строки 841–890

```
843 Если (mXYData.isEmpty())
844   Завершает вызов без значения
848 Объявляет — const Index n = mXYData.size();
850 Если (mSerial)
851   Объявляет — CacheLastLeafAccessor acc(getTree());
852   Цикл — for (Index i = 0; i < n; ++i)
853     Если (mInterrupter && !(i & ((1 << 7) - 1)) && !checkInterrupter())
854       Завершает вызов без значения
856     Вызывает iterateYZ<LeapFrog>(i, acc)
858 Иначе
859   Объявляет — tbb::enumerable_thread_specific<TreeT> pool(getTree());
861   Объявляет — auto kernel = [&](const tbb::blocked_range<Index>& rng) { TreeT &tree = pool.local(); CacheLastLeafAccessor acc(tree); if (!checkInterrupter()) return; for (Index i = rng.begin(); i != rng.end(); ++i) { if constexpr (LeapFrog) iterateNoTilesYZ(i, acc); else iterateYZ<false>(i, acc); } };
876   Вызывает tbb::parallel_for(tbb::blocked_range<Index>(Index(0), n, Index(128)), kernel)
877   Операция — using RangeT = tbb::blocked_range<typename tbb::enumerable_thread_specific<TreeT>::iterator>;
878   Объявляет — struct Op { const bool mDelete; TreeT *mTree; Op(TreeT &tree) : mDelete(false), mTree(&tree) {} Op(const Op& other, tbb::split) : mDelete(true), mTree(new TreeT(other.mTree->background())) {} ~Op() { if (mDelete) delete mTree; } void operator()(const RangeT &r) { for (auto i=r.begin(); i!=r.end(); ++i) this->merge(*i);} void join(Op &other) { this->merge(*(other.mTree)); } void merge(TreeT &tree) { mTree->merge(tree, MERGE_ACTIVE_STATES); } } op( getTree() );
888   Вызывает tbb::parallel_reduce(RangeT(pool.begin(), pool.end(), 4), op)
```

<a id="sym-1874375"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::__anone47b73840202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 861 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::__anone47b73840202(const tbb::blocked_range<Index>& rng)
```

Лямбда AST · строки 861–874

```
861 Захват лямбды — [&]
862 Объявляет — TreeT &tree = pool.local();
863 Объявляет — CacheLastLeafAccessor acc(tree);
865 Если (!checkInterrupter())
866   Завершает вызов без значения
868 Цикл — for (Index i = rng.begin(); i != rng.end(); ++i)
869   Если (LeapFrog)
870     Вызывает iterateNoTilesYZ(i, acc)
871   Иначе
872     Вызывает iterateYZ<false>(i, acc)
```

<a id="sym-1874376"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::Op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 881 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::Op(TreeT & tree)
```

AST · строки 881–881

```
881 Инициализирует — : mDelete(false), mTree(&tree)
881 Пустое тело функции.
```

<a id="sym-1874377"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::Op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 882 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::Op(const Op & other,tbb::split)
```

AST · строки 882–882

```
882 Инициализирует — : mDelete(true), mTree(new TreeT(other.mTree->background()))
882 Пустое тело функции.
```

<a id="sym-1874378"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::~Op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 883 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::~Op()
```

AST · строки 883–883

```
883 Если (mDelete)
883   Операция — delete mTree
```

<a id="sym-1874379"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 884 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::operator ()(const RangeT & r)
```

AST · строки 884–884

```
884 Цикл — for (auto i=r.begin(); i!=r.end(); ++i)
884   Вызывает this->merge(*i)
```

<a id="sym-1874380"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 885 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::join(Op & other)
```

AST · строки 885–885

```
885 Вызывает this->merge(*(other.mTree))
```

<a id="sym-1874381"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 886 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateXYZ::Op::merge(TreeT & tree)
```

Передаёт управление mTree->merge с аргументами tree, MERGE_ACTIVE_STATES. Сам вызов записан как отдельная инструкция.

AST · строки 886–886

```
886 Вызывает mTree->merge(tree, MERGE_ACTIVE_STATES)
```

<a id="sym-1874382"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateYZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 900 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateYZ(const Index & i,CacheLastLeafAccessor & acc)
```

AST · строки 900–942

```
903 Объявляет — ValueT x, yb, yt;
904 Вызывает mXYData.XYData(x, yb, yt, i)
906 Если (!std::isfinite(yb) || !std::isfinite(yt))
907   Завершает вызов без значения
909 Объявляет — ValueT zb, zt;
911 Цикл — for (ValueT y = voxelCeil(yb); y <= perturbUp(yt); ++y)
912   Если (!bottomTop(zb, zt, x, y))
913     Переходит к следующей итерации — continue;
915   Объявляет — Coord ijk(Int32(x), Int32(y), Int32(0));
916   Объявляет — Vec3T p(x, y, ValueT(0));
918   Записывает в ijk[2] значение Int32(voxelCeil(zb))-1
919   Вызывает acc.reset(ijk)
921   Цикл — for (ValueT z = voxelCeil(zb); z <= perturbUp(zt); ++z)
922     Записывает в ijk[2] значение Int32(z)
923     Объявляет — const ValueT val = acc.template getValue<1>(ijk);
925     Если (val == mNegBg)
926       Если (LeapFrog)
926         Вызывает acc.template leapUp<false>(ijk, z)
927       Переходит к следующей итерации — continue;
930     Записывает в p[2] значение z
931     Объявляет — const ValueT dist = mVox * invokeSignedDistance(p);
933     Если (dist <= mNegBg)
934       Вызывает acc.template setValueOff<1,false>(ijk, mNegBg)
935     Иначе
935       Если (dist < val)
936         Вызывает acc.template setValueOn<1,false>(ijk, dist)
937       Иначе
938         Вызывает acc.template checkReset<1>(ijk)
```

<a id="sym-1874383"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateNoTilesYZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 948 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::iterateNoTilesYZ(const Index & i,CacheLastLeafAccessor & acc)
```

AST · строки 948–1004

```
951 Объявляет — ValueT x, yb, yt;
952 Вызывает mXYData.XYData(x, yb, yt, i)
954 Если (!std::isfinite(yb) || !std::isfinite(yt))
955   Завершает вызов без значения
957 Объявляет — ValueT zb, zt;
959 Цикл — for (ValueT y = voxelCeil(yb); y <= perturbUp(yt); ++y)
960   Если (!bottomTop(zb, zt, x, y))
961     Переходит к следующей итерации — continue;
963   Объявляет — Coord ijk(Int32(x), Int32(y), Int32(0));
964   Объявляет — Vec3T p(x, y, ValueT(0));
966   Объявляет — bool early_break = false;
967   Объявляет — ValueT z_stop;
969   Записывает в ijk[2] значение Int32(voxelCeil(zb))-1
970   Вызывает acc.reset(ijk)
971   Цикл — for (ValueT z = voxelCeil(zb); z <= perturbUp(zt); ++z)
972     Записывает в ijk[2] значение Int32(z)
973     Записывает в p[2] значение z
974     Объявляет — const ValueT dist = mVox * invokeSignedDistance(p);
976     Если (dist <= mNegBg)
977       Записывает в early_break значение true
978       Записывает в z_stop значение z
979       Выходит из ближайшего цикла или switch — break;
980     Иначе
980       Если (dist < mBg)
981         Вызывает acc.template setValueOn<1>(ijk, dist)
982       Иначе
983         Вызывает acc.template checkReset<1>(ijk)
986   Если (early_break)
987     Записывает в ijk[2] значение Int32(voxelFloor(zt))+1
988     Вызывает acc.reset(ijk)
989     Цикл — for (ValueT z = voxelFloor(zt); z > z_stop; --z)
990       Записывает в ijk[2] значение Int32(z)
991       Записывает в p[2] значение z
992       Объявляет — const ValueT dist = mVox * invokeSignedDistance(p);
994       Если (dist <= mNegBg)
995         Выходит из ближайшего цикла или switch — break;
996       Иначе
996         Если (dist < mBg)
997           Вызывает acc.template setValueOn<-1>(ijk, dist)
998         Иначе
999           Вызывает acc.template checkReset<-1>(ijk)
```

<a id="sym-1874384"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileIterateXYZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1008 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileIterateXYZ()
```

AST · строки 1008–1020

```
1010 Если (mXYData.isEmpty())
1011   Завершает вызов без значения
1013 Объявляет — AccessorT acc(getTree());
1014 Цикл — for (Index i = 0; i < mXYData.size(); ++i)
1015   Если (mInterrupter && !(i & ((1 << 7) - 1)) && !checkInterrupter())
1016     Завершает вызов без значения
1018   Вызывает tileIterateYZ<NodeT>(i, acc)
```

<a id="sym-1874385"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileIterateYZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1024 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileIterateYZ(const Index & i,AccessorT & acc)
```

AST · строки 1024–1057

```
1027 Объявляет — ValueT x, yb, yt;
1028 Вызывает mXYData.XYData(x, yb, yt, i)
1030 Если (!std::isfinite(yb) || !std::isfinite(yt))
1031   Завершает вызов без значения
1033 Объявляет — static const Index TILESIZE = NodeT::DIM;
1035 Объявляет — ValueT zb, zt;
1037 Цикл — for (ValueT y = tileCeil(yb, TILESIZE); y <= perturbUp(yt); y += TILESIZE)
1038   Если (!bottomTop(zb, zt, x, y))
1039     Переходит к следующей итерации — continue;
1041   Объявляет — Coord ijk(Int32(x), Int32(y), Int32(0));
1042   Объявляет — Vec3T p(x, y, ValueT(0));
1044   Объявляет — bool tiles_added = false;
1045   Объявляет — ValueT z = tileCeil(zb, TILESIZE) - 2*TILESIZE;
1046   Цикл с условием — while (z <= tileFloor(zt, TILESIZE) + TILESIZE)
1047     Записывает в ijk[2] значение Int32(z)
1048     Записывает в p[2] значение z
1050     Если (leapFrogToNextTile<NodeT, 1>(ijk, z, acc))
1051       Переходит к следующей итерации — continue;
1053     Если (addTile<NodeT>(p, ijk, acc))
1053       Записывает в tiles_added значение true
1054     Иначе
1054       Если (tiles_added)
1054         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1874386"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::leapFrogToNextTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1061 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::leapFrogToNextTile(const Coord & ijk,ValueT & z,AccessorT & acc) const
```

AST · строки 1061–1087

```
1063 Объявляет — static const int offset = NodeT::DIM;
1064 Объявляет — static const int nodeDepth = int(TreeT::DEPTH - NodeT::LEVEL - 1);
1067 Если (acc.getValue(ijk) != mNegBg)
1068   Обновляет z операцией += с dir*offset
1069   Возвращает false
1072 Объявляет — const int depth = acc.getValueDepth(ijk);
1075 Если (depth >= nodeDepth)
1076   Обновляет z операцией += с dir*offset
1077   Возвращает false
1080 Объявляет — const ValueT sz = ValueT(mTileSizes[depth]);
1082 Записывает в z значение dir > 0 ? sz * ValueT(math::Ceil(z/sz)) + ValueT(0.5)*(offset-1) : sz * ValueT(math::Floor(z/sz)) - ValueT(0.5)*(offset+1)
1086 Возвращает true
```

<a id="sym-1874387"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1092 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::addTile(const Vec3T & p,const Coord & ijk,AccessorT & acc)
```

AST · строки 1092–1102

```
1094 Объявляет — static const Index LEVEL = NodeT::LEVEL + 1;
1096 Если (tileFits<NodeT>(p))
1097   Вызывает acc.addTile(LEVEL, ijk, mNegBg, false)
1098   Возвращает true
1099 Иначе
1100   Возвращает false
```

<a id="sym-1874388"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileFits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1106 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::tileFits(const Vec3T & p) const
```

AST · строки 1106–1132

```
1108 Объявляет — static const Index TILESIZE = NodeT::DIM;
1110 Объявляет — static const ValueT R1 = ValueT(0.500)*(TILESIZE-1), R2 = ValueT(0.866)*(TILESIZE-1);
1113 Объявляет — const ValueT dist = invokeTilePointSignedDistance(p);
1116 Если (dist <= -R2-mHw)
1117   Возвращает true
1120 Иначе
1120   Если (dist >= -R1-mHw)
1121     Возвращает false
1124 Возвращает invokeTilePointSignedDistance(p + Vec3T(-R1, -R1, -R1)) < -mHw && invokeTilePointSignedDistance(p + Vec3T(-R1, -R1, R1)) < -mHw && invokeTilePointSignedDistance(p + Vec3T(-R1, R1, -R1)) < -mHw && invokeTilePointSignedDistance(p + Vec3T(-R1, R1, R1)) < -mHw && invokeTilePointSignedDistance(p + Vec3T(R1, -R1, -R1)) < -mHw && invokeTilePointSignedDistance(p + Vec3T(R1, -R1, R1)) < -mHw && invokeTilePointSignedDistance(p + Vec3T(R1, R1, -R1)) < -mHw && invokeTilePointSignedDistance(p + Vec3T(R1, R1, R1)) < -mHw
```

<a id="sym-1874389"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::invokeSetXYRangeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1135 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::invokeSetXYRangeData(const Index & step=1)
```

AST · строки 1135–1139

```
1137 Вызывает mXYData.clear()
1138 Вызывает static_cast<Derived*>(this)->setXYRangeData(step)
```

<a id="sym-1874390"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::invokeTileCanFit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1142 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::invokeTileCanFit(const Index & dim) const
```

AST · строки 1142–1145

```
1144 Возвращает static_cast<const Derived*>(this)->tileCanFit(dim)
```

<a id="sym-1874391"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::invokeSignedDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1148 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::invokeSignedDistance(const Vec3T & p) const
```

AST · строки 1148–1151

```
1150 Возвращает static_cast<const Derived*>(this)->signedDistance(p)
```

<a id="sym-1874392"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::invokeTilePointSignedDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1154 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::invokeTilePointSignedDistance(const Vec3T & p) const
```

AST · строки 1154–1157

```
1156 Возвращает static_cast<const Derived*>(this)->tilePointSignedDistance(p)
```

<a id="sym-1874393"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::treeTileSizes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1162 · function

```
std::vector<int> openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::treeTileSizes()
```

AST · строки 1162–1171

```
1165 Операция — using ChainT = typename NodeChainT::PopBack;
1167 Объявляет — std::vector<int> sizes;
1168 Вызывает doTreeTileSizes<ChainT>(sizes)
1170 Возвращает sizes
```

<a id="sym-1874394"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::doTreeTileSizes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1175 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::doTreeTileSizes(std::vector<int> & sizes)
```

AST · строки 1175–1185

```
1177 Операция — using NodeT = typename ChainT::Back;
1178 Операция — using PoppedChainT = typename ChainT::PopBack;
1180 Вызывает sizes.push_back(NodeT::DIM)
1182 Если (!std::is_same_v<PoppedChainT, openvdb::TypeList<>>)
1183   Вызывает doTreeTileSizes<PoppedChainT>(sizes)
```

<a id="sym-1874395"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::checkInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1188 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::checkInterrupter()
```

AST · строки 1188–1195

```
1190 Если (util::wasInterrupted(mInterrupter))
1191   Вызывает openvdb::thread::cancelGroupExecution()
1192   Возвращает false
1194 Возвращает true
```

<a id="sym-1874396"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::getTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1197 · function

```
TreeT & openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::getTree()
```

Возвращает результат mGrid->tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1197–1197

```
1197 Возвращает mGrid->tree()
```

<a id="sym-1874397"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::CacheLastLeafAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1214 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::CacheLastLeafAccessor(TreeT & tree)
```

AST · строки 1214–1217

```
1215 Инициализирует — : mAcc(tree), mTileSizes(treeTileSizes())
1216 Пустое тело функции.
```

<a id="sym-1874398"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1221 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::reset(const Coord & ijk)
```

Передаёт управление cacheNewLeafData с аргументами ijk. Сам вызов записан как отдельная инструкция.

AST · строки 1221–1221

```
1221 Вызывает cacheNewLeafData(ijk)
```

<a id="sym-1874399"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::checkReset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1228 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::checkReset(const Coord & ijk)
```

AST · строки 1228–1232

```
1230 Если (atNewLeafPos<ZDir>(ijk))
1231   Вызывает cacheNewLeafData(ijk)
```

<a id="sym-1874400"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1241 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::getValue(const Coord & ijk)
```

AST · строки 1241–1249

```
1243 Если (Check && atNewLeafPos<ZDir>(ijk))
1244   Вызывает cacheNewLeafData(ijk)
1246 Возвращает mLeaf ? mLeafData[coordToOffset(ijk)] : mAcc.getValue(ijk)
```

<a id="sym-1874401"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1258 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::setValueOn(const Coord & ijk,const ValueT & val)
```

AST · строки 1258–1271

```
1260 Если (Check && atNewLeafPos<ZDir>(ijk))
1261   Вызывает cacheNewLeafData(ijk)
1263 Если (mLeaf)
1264   Объявляет — const Index n = coordToOffset(ijk);
1265   Записывает в mLeafData[n] значение val
1266   Вызывает mValueMask->setOn(n)
1267 Иначе
1268   Вызывает mAcc.setValueOn(ijk, val)
1269   Вызывает cacheNewLeafData(ijk)
```

<a id="sym-1874402"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1280 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::setValueOff(const Coord & ijk,const ValueT & val)
```

AST · строки 1280–1293

```
1282 Если (Check && atNewLeafPos<ZDir>(ijk))
1283   Вызывает cacheNewLeafData(ijk)
1285 Если (mLeaf)
1286   Объявляет — const Index n = coordToOffset(ijk);
1287   Записывает в mLeafData[n] значение val
1288   Вызывает mValueMask->setOff(n)
1289 Иначе
1290   Вызывает mAcc.setValueOff(ijk, val)
1291   Вызывает cacheNewLeafData(ijk)
```

<a id="sym-1874403"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::isVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1302 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::isVoxel(const Coord & ijk)
```

AST · строки 1302–1305

```
1304 Возвращает Check && atNewLeafPos<ZDir>(ijk) ? mLeaf != nullptr : mAcc.isVoxel(ijk)
```

<a id="sym-1874404"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::leapUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1313 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::leapUp(const Coord & ijk,ValueT & z)
```

AST · строки 1313–1322

```
1315 Если (isVoxel<1,Check>(ijk))
1316   Завершает вызов без значения
1318 Объявляет — const int depth = mAcc.getValueDepth(ijk);
1319 Объявляет — const ValueT sz = ValueT(mTileSizes[depth]);
1321 Записывает в z значение sz * ValueT(math::Ceil((z+ValueT(1))/sz)) - ValueT(1)
```

<a id="sym-1874405"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::atNewLeafPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1331 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::atNewLeafPos(const Coord & ijk) const
```

AST · строки 1331–1343

```
1333 Если (ZDir == -1)
1335   Возвращает (ijk[2] & (DIM-1u)) == DIM-1u
1336 Иначе
1336   Если (ZDir == 1)
1338     Возвращает (ijk[2] & (DIM-1u)) == 0
1339   Иначе
1340     Возвращает Coord::lessThan(ijk, mOrigin) || Coord::lessThan(mOrigin.offsetBy(DIM-1u), ijk)
```

<a id="sym-1874406"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::cacheNewLeafData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1345 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::cacheNewLeafData(const Coord & ijk)
```

AST · строки 1345–1356

```
1347 Записывает в mLeaf значение mAcc.probeLeaf(ijk)
1348 Записывает в mOrigin значение ijk & (~(DIM - 1))
1350 Если (mLeaf)
1351   Записывает в mLeafData значение mLeaf->buffer().data()
1352   Записывает в mValueMask значение &(mLeaf->getValueMask())
1353 Иначе
1354   Записывает в mLeafData значение nullptr
```

<a id="sym-1874407"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/ConvexVoxelizer.h, строка 1358 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tools::ConvexVoxelizer::CacheLastLeafAccessor::coordToOffset(const Coord & ijk)
```

AST · строки 1358–1363

```
1360 Возвращает ((ijk[0] & (DIM-1u)) << 2*LOG2DIM) + ((ijk[1] & (DIM-1u)) << LOG2DIM) + (ijk[2] & (DIM-1u))
```

<a id="sym-1874408"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::OpenTriangularPrismVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 85 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::OpenTriangularPrismVoxelizer(GridPtr & grid,const bool & threaded=false,InterruptT * interrupter=nullptr)
```

AST · строки 85–90

```
88 Инициализирует — : BaseT(grid, threaded, interrupter)
89 Пустое тело функции.
```

<a id="sym-1874409"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 100 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::operator ()(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,const math::Vec3<ScalarType> & pt3,const ScalarType & radius)
```

AST · строки 100–107

```
103 Операция — static_assert(std::is_floating_point<ScalarType>::value);
105 Если (initialize(pt1, pt2, pt3, radius))
106   Вызывает BaseT::iterate()
```

<a id="sym-1874410"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::setXYRangeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 112 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::setXYRangeData(const Index & step=1)
```

AST · строки 112–135

```
114 Объявляет — const ValueT &x1 = mPts[0].x(), &x2 = mPts[1].x(), &x3 = mPts[2].x(), &x4 = mPts[3].x(), &x5 = mPts[4].x(), &x6 = mPts[5].x();
117 Объявляет — const ValueT xmin = math::Min(x1, x2, x3, x4, x5, x6);
118 Объявляет — const ValueT xmax = math::Max(x1, x2, x3, x4, x5, x6);
119 Вызывает mXYData.reset(xmin, xmax, step)
124 Вызывает setXYSegmentRangeData<0,1,0>(step)
125 Вызывает setXYSegmentRangeData<1,2,0>(step)
126 Вызывает setXYSegmentRangeData<2,0,0>(step)
128 Вызывает setXYSegmentRangeData<3,4,0>(step)
129 Вызывает setXYSegmentRangeData<4,5,0>(step)
130 Вызывает setXYSegmentRangeData<5,3,0>(step)
132 Вызывает setXYSegmentRangeData<0,3,0>(step)
133 Вызывает setXYSegmentRangeData<1,4,0>(step)
134 Вызывает setXYSegmentRangeData<2,5,0>(step)
```

<a id="sym-1874411"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::setXYSegmentRangeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 139 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::setXYSegmentRangeData(const Index & step=1)
```

AST · строки 139–158

```
141 Объявляет — const ValueT &x1 = mPts[i].x(), &x2 = mPts[j].x();
145 Если (tileCeil(x1, step) == tileCeil(x2, step))
146   Завершает вызов без значения
148 Объявляет — const ValueT x_start = tileCeil(math::Min(x1, x2), step), x_end = math::Max(x1, x2), stepv = ValueT(step);
152 Цикл — for (ValueT x = x_start; x <= x_end; x += stepv)
153   Если (MinMax <= 0)
154     Вызывает mXYData.expandYMin(x, line2D<i,j>(x))
155   Если (MinMax >= 0)
156     Вызывает mXYData.expandYMax(x, line2D<i,j>(x))
```

<a id="sym-1874412"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::signedDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 162 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::signedDistance(const Vec3T & p) const
```

AST · строки 162–165

```
164 Возвращает math::Abs(mTriNrml.dot(p - mA)) - mRad
```

<a id="sym-1874413"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::tilePointSignedDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 170 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::tilePointSignedDistance(const Vec3T & p) const
```

AST · строки 170–190

```
172 Объявляет — const Vec3T pa = p - mA, pb = p - mB, pc = p - mC;
176 Объявляет — const ValueT udist = math::Sign(mBAXNrml.dot(pa)) + math::Sign(mCBXNrml.dot(pb)) + math::Sign(mACXNrml.dot(pc)) < 2 ? math::Sqrt(math::Min( (mBA * math::Clamp01(mBANorm2.dot(pa)) - pa).lengthSqr(), (mCB * math::Clamp01(mCBNorm2.dot(pb)) - pb).lengthSqr(), (mAC * math::Clamp01(mACNorm2.dot(pc)) - pc).lengthSqr() )) : math::Abs(mTriNrml.dot(p - mA));
189 Возвращает udist - mRad
```

<a id="sym-1874414"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::tileCanFit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 193 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::tileCanFit(const Index & dim) const
```

AST · строки 193–196

```
195 Возвращает mRad >= BaseT::halfWidth() + ValueT(0.5) * (ValueT(dim)-ValueT(1))
```

<a id="sym-1874415"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::__anon0fdb5d430102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 200 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::__anon0fdb5d430102(ValueT& zb, ValueT& zt, const ValueT& x, const ValueT& y)
```

Лямбда AST · строки 200–213

```
199 Захват лямбды — [this]
201 Записывает в zb значение std::numeric_limits<ValueT>::lowest()
202 Записывает в zt значение std::numeric_limits<ValueT>::max()
206 Вызывает setPlaneBottomTop<0>(zb, zt, x, y)
207 Вызывает setPlaneBottomTop<1>(zb, zt, x, y)
208 Вызывает setPlaneBottomTop<2>(zb, zt, x, y)
209 Вызывает setPlaneBottomTop<3>(zb, zt, x, y)
210 Вызывает setPlaneBottomTop<4>(zb, zt, x, y)
212 Возвращает true
```

<a id="sym-1874416"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::setPlaneBottomTop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 217 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::setPlaneBottomTop(ValueT & zb,ValueT & zt,const ValueT & x,const ValueT & y) const
```

AST · строки 217–231

```
219 Если (math::isApproxZero(mFaceNrmls[i].z()))
220   Завершает вызов без значения
222 Объявляет — const ValueT z = mPlaneXCoeffs[i]*x + mPlaneYCoeffs[i]*y + mPlaneOffsets[i];
224 Если (mFaceNrmls[i].z() < 0)
225   Если (zb < z)
226     Записывает в zb значение z
227 Иначе
228   Если (zt > z)
229     Записывает в zt значение z
```

<a id="sym-1874417"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 237 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::initialize(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,const math::Vec3<ScalarType> & pt3,const ScalarType & r)
```

AST · строки 237–310

```
240 Объявляет — const ValueT vx = BaseT::voxelSize(), hw = BaseT::halfWidth();
243 Записывает в mA значение Vec3T(pt1)/vx
244 Записывает в mB значение Vec3T(pt2)/vx
245 Записывает в mC значение Vec3T(pt3)/vx
247 Записывает в mRad значение ValueT(r)/vx
249 Записывает в mBA значение mB-mA
250 Записывает в mCB значение mC-mB
251 Записывает в mAC значение mA-mC
253 Записывает в mTriNrml значение mBA.cross(mC-mA)
255 Записывает в mBAXNrml значение mTriNrml.cross(mBA)
256 Записывает в mCBXNrml значение mTriNrml.cross(mCB)
257 Записывает в mACXNrml значение mTriNrml.cross(mAC)
259 Записывает в mBANorm2 значение math::isApproxZero(mBA.lengthSqr()) ? mBA : mBA/mBA.lengthSqr()
260 Записывает в mCBNorm2 значение math::isApproxZero(mCB.lengthSqr()) ? mCB : mCB/mCB.lengthSqr()
261 Записывает в mACNorm2 значение math::isApproxZero(mAC.lengthSqr()) ? mAC : mAC/mAC.lengthSqr()
263 Объявляет — const ValueT len = mTriNrml.length();
264 Если (math::isApproxZero(len))
265   Возвращает false
266 Иначе
267   Обновляет mTriNrml операцией /= с len
270 Объявляет — const ValueT hwRad = mRad + hw;
271 Если (math::isApproxZero(hwRad) || hwRad < 0)
272   Возвращает false
274 Записывает в mPts значение { mA + hwRad * mTriNrml, mB + hwRad * mTriNrml, mC + hwRad * mTriNrml, mA - hwRad * mTriNrml, mB - hwRad * mTriNrml, mC - hwRad * mTriNrml }
280 Записывает в mFaceNrmls значение { mTriNrml, -mTriNrml, mTriNrml.cross(mA-mB).unitSafe(), mTriNrml.cross(mB-mC).unitSafe(), mTriNrml.cross(mC-mA).unitSafe() }
289 Объявляет — static const std::vector<Index> p_ind = {0, 3, 0, 1, 2};
291 Вызывает mPlaneXCoeffs.assign(5, ValueT(0))
292 Вызывает mPlaneYCoeffs.assign(5, ValueT(0))
293 Вызывает mPlaneOffsets.assign(5, ValueT(0))
295 Цикл — for (Index i = 0; i < 5; ++i)
296   Если (!math::isApproxZero(mFaceNrmls[i].z()))
297     Объявляет — const ValueT cx = mFaceNrmls[i].x()/mFaceNrmls[i].z(), cy = mFaceNrmls[i].y()/mFaceNrmls[i].z();
299     Объявляет — const Vec3T p = mPts[p_ind[i]];
300     Записывает в mPlaneXCoeffs[i] значение -cx
301     Записывает в mPlaneYCoeffs[i] значение -cy
302     Записывает в mPlaneOffsets[i] значение p.x()*cx + p.y()*cy + p.z()
307 Записывает в BaseT::bottomTop значение prismBottomTop
309 Возвращает true
```

<a id="sym-1874418"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::line2D

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 316 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenTriangularPrismVoxelizer::line2D(const ValueT & x) const
```

AST · строки 316–324

```
318 Объявляет — const ValueT &x1 = mPts[i].x(), &y1 = mPts[i].y(), &x2 = mPts[j].x(), &y2 = mPts[j].y();
321 Объявляет — const ValueT m = (y2-y1)/(x2-x1);
323 Возвращает y1 + m * (x-x1)
```

<a id="sym-1874419"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::OpenCapsuleWedgeVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 391 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::OpenCapsuleWedgeVoxelizer(GridPtr & grid,const bool & threaded=false,InterruptT * interrupter=nullptr)
```

AST · строки 391–395

```
393 Инициализирует — : BaseT(grid, threaded, interrupter)
394 Пустое тело функции.
```

<a id="sym-1874420"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 409 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::operator ()(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,const ScalarType & radius,const math::Vec3<ScalarType> & nrml1,const math::Vec3<ScalarType> & nrml2)
```

AST · строки 409–417

```
413 Операция — static_assert(std::is_floating_point<ScalarType>::value);
415 Если (initialize(pt1, pt2, radius, nrml1, nrml2))
416   Вызывает BaseT::iterate()
```

<a id="sym-1874421"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::setXYRangeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 423 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::setXYRangeData(const Index & step=1)
```

AST · строки 423–502

```
425 Объявляет — const ValueT stepv = ValueT(step);
428 Если (mX1 - mORad > mX2 + mORad)
429   Вызывает mXYData.clear()
430   Завершает вызов без значения
434 Если (mIsVertical)
435   Вызывает mXYData.reset(mX1 - mORad, mX1 + mORad, step)
437   Цикл — for (ValueT x = tileCeil(mX1 - mORad, step); x <= mX1 + mORad; x += stepv)
438     Вызывает mXYData.expandYRange(x, circle1Bottom(x), circle1Top(x))
440   Вызывает intersectWithXYWedgeLines()
441   Завершает вызов без значения
444 Объявляет — const ValueT v = math::Min(mORad, mORad * math::Abs(mYdiff)/mXYNorm);
446 Объявляет — const ValueT a0 = mX1 - mORad, a1 = mX1 - v, a2 = mX1 + v, a3 = mX2 - v, a4 = mX2 + v, a5 = mX2 + mORad;
453 Объявляет — const ValueT tc0 = tileCeil(a0, step), tc1 = tileCeil(a1, step), tc2 = tileCeil(a2, step), tc3 = tileCeil(a3, step), tc4 = tileCeil(a4, step);
459 Вызывает mXYData.reset(a0, a5, step)
461 Цикл — for (ValueT x = tc0; x <= a1; x += stepv)
462   Вызывает mXYData.expandYRange(x, circle1Bottom(x), circle1Top(x))
464 Если (!math::isApproxZero(mXdiff))
465   Если (mY1 > mY2)
466     Цикл — for (ValueT x = tc1; x <= math::Min(a2, a3); x += stepv)
467       Вызывает mXYData.expandYRange(x, lineBottom(x), circle1Top(x))
468   Иначе
469     Цикл — for (ValueT x = tc1; x <= math::Min(a2, a3); x += stepv)
470       Вызывает mXYData.expandYRange(x, circle1Bottom(x), lineTop(x))
474 Если (a2 < a3)
475   Цикл — for (ValueT x = tc2; x <= a3; x += stepv)
476     Вызывает mXYData.expandYRange(x, lineBottom(x), lineTop(x))
477 Иначе
478   Если (mY2 <= mY1)
479     Цикл — for (ValueT x = tc3; x <= a2; x += stepv)
480       Вызывает mXYData.expandYRange(x, circle2Bottom(x), circle1Top(x))
481   Иначе
482     Цикл — for (ValueT x = tc3; x <= a2; x += stepv)
483       Вызывает mXYData.expandYRange(x, circle1Bottom(x), circle2Top(x))
487 Если (!math::isApproxZero(mXdiff))
488   Если (mY1 > mY2)
489     Цикл — for (ValueT x = math::Max(tc2, tc3); x <= a4; x += stepv)
490       Вызывает mXYData.expandYRange(x, circle2Bottom(x), lineTop(x))
491   Иначе
492     Цикл — for (ValueT x = math::Max(tc2, tc3); x <= a4; x += stepv)
493       Вызывает mXYData.expandYRange(x, lineBottom(x), circle2Top(x))
497 Цикл — for (ValueT x = tc4; x <= a5; x += stepv)
498   Вызывает mXYData.expandYRange(x, circle2Bottom(x), circle2Top(x))
500 Вызывает intersectWithXYStrip()
501 Вызывает intersectWithXYWedgeLines()
```

<a id="sym-1874422"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::intersectWithXYStrip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 505 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::intersectWithXYStrip()
```

AST · строки 505–548

```
508 Если (mIsVertical)
509   Завершает вызов без значения
511 Объявляет — const Vec3T &pp1 = mPlanePts[0], &pp2 = mPlanePts[1];
512 Объявляет — const ValueT &vx = mV.x(), &vy = mV.y();
514 Объявляет — Vec2T n = Vec2T(-vy, vx).unitSafe();
515 Объявляет — Vec3T cvec = mORad * Vec3T(-vy, vx, ValueT(0)).unitSafe();
517 Если (math::isApproxZero(vy))
518   Записывает в cvec.y() значение math::Abs(cvec.y())
519 Иначе
519   Если (vy > 0)
520     Обновляет cvec операцией *= с ValueT(-1)
522 Объявляет — const Vec3T cpmin(mPt1 - cvec), cpmax(mPt1 + cvec);
524 Если (math::isApproxZero(mXdiff))
525   Объявляет — const ValueT px = mPt1.x(), xmin = math::Min(px, pp1.x(), pp2.x()), xmax = math::Max(px, pp1.x(), pp2.x());
529   Если (!inWedge(cpmin))
530     Вызывает intersectWithXYHalfSpace(n.x() < 0 ? n : -n, Vec2T(xmin, ValueT(0)))
532   Если (!inWedge(cpmax))
533     Вызывает intersectWithXYHalfSpace(n.x() > 0 ? n : -n, Vec2T(xmax, ValueT(0)))
534 Иначе
535   Объявляет — const ValueT m = mYdiff/mXdiff;
536   Объявляет — const ValueT y1 = mPt1.y() - m * mPt1.x(), y2 = pp1.y() - m * pp1.x(), y3 = pp2.y() - m * pp2.x();
539   Объявляет — const ValueT ymin = math::Min(y1, y2, y3), ymax = math::Max(y1, y2, y3);
542   Если (!inWedge(vy <= 0 ? cpmin : cpmax))
543     Вызывает intersectWithXYHalfSpace(n.y() < 0 ? n : -n, Vec2T(ValueT(0), ymin))
545   Если (!inWedge(vy > 0 ? cpmin : cpmax))
546     Вызывает intersectWithXYHalfSpace(n.y() > 0 ? n : -n, Vec2T(ValueT(0), ymax))
```

<a id="sym-1874423"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::intersectWithXYWedgeLines

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 551 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::intersectWithXYWedgeLines()
```

AST · строки 551–575

```
553 Объявляет — const Vec3T v(mORad * mV.unitSafe()), p1(mPt1 - v), p2(mPt2 + v);
557 Объявляет — const Vec2T p1_2d(p1.x(), p1.y()), p2_2d(p2.x(), p2.y());
559 Объявляет — Vec2T d(-mPlaneNrmls[0].x() - mPlaneNrmls[1].x(), -mPlaneNrmls[0].y() - mPlaneNrmls[1].y());
562 Объявляет — Vec2T n0(-mDirVectors[0].y(), mDirVectors[0].x()), n1(-mDirVectors[1].y(), mDirVectors[1].x());
565 Если (n0.dot(d) > 0)
566   Обновляет n0 операцией *= с ValueT(-1)
567 Если (n1.dot(d) > 0)
568   Обновляет n1 операцией *= с ValueT(-1)
570 Если (!math::isApproxZero(n0.lengthSqr()))
571   Вызывает intersectWithXYHalfSpace(n0, n0.dot(p2_2d - p1_2d) < 0 ? p1_2d : p2_2d)
573 Если (!math::isApproxZero(n1.lengthSqr()))
574   Вызывает intersectWithXYHalfSpace(n1, n1.dot(p2_2d - p1_2d) < 0 ? p1_2d : p2_2d)
```

<a id="sym-1874424"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::intersectWithXYHalfSpace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 578 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::intersectWithXYHalfSpace(const Vec2T & n,const Vec2T & p)
```

AST · строки 578–628

```
580 Если (mXYData.size() == 0)
581   Завершает вызов без значения
583 Если (math::isApproxZero(n.y()))
584   Объявляет — const ValueT &px = p.x();
585   Если (n.x() < 0)
586     Объявляет — const Index m = mXYData.size();
587     Цикл — for (Index i = 0; i < m; ++i)
588       Объявляет — const ValueT x = mXYData.getX(i);
590       Если (x < px)
590         Вызывает mXYData.clearYRange(x)
591       Иначе
591         Выходит из ближайшего цикла или switch — break;
593   Иначе
594     Объявляет — Index i = mXYData.size()-1;
595     Цикл с условием — while (true)
596       Объявляет — const ValueT x = mXYData.getX(i);
598       Если (x > px)
598         Вызывает mXYData.clearYRange(x)
599       Иначе
599         Выходит из ближайшего цикла или switch — break;
601       Если (i != 0)
601         Операция — --i
602       Иначе
602         Выходит из ближайшего цикла или switch — break;
605 Иначе
606   Объявляет — const bool set_min = n.y() < 0;
607   Объявляет — const Index m = mXYData.size();
609   Объявляет — const ValueT b = -n.x()/n.y();
610   Объявляет — const ValueT a = p.y() - b * p.x();
612   Объявляет — ValueT x, ymin, ymax;
613   Цикл — for (Index i = 0; i < m; ++i)
614     Вызывает mXYData.XYData(x, ymin, ymax, i)
615     Объявляет — const ValueT yint = a + b * x;
617     Если (ymin <= yint && yint <= ymax)
618       Если (set_min)
618         Вызывает mXYData.setYMin(x, yint)
619       Иначе
619         Вызывает mXYData.setYMax(x, yint)
620     Иначе
621       Если (set_min ? yint > ymax : yint < ymin)
622         Вызывает mXYData.clearYRange(x)
627 Вызывает mXYData.trim()
```

<a id="sym-1874425"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::signedDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 632 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::signedDistance(const Vec3T & p) const
```

AST · строки 632–647

```
634 Объявляет — const Vec3T w = p - mPt1;
635 Объявляет — const ValueT dot = w.dot(mV);
638 Если (dot <= math::Tolerance<ValueT>::value())
639   Возвращает w.length() - mRad
641 Если (dot >= mVLenSqr)
642   Возвращает (p - mPt2).length() - mRad
644 Объявляет — const ValueT t = w.dot(mV)/mVLenSqr;
646 Возвращает (w - t * mV).length() - mRad
```

<a id="sym-1874426"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::tileCanFit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 650 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::tileCanFit(const Index & dim) const
```

AST · строки 650–653

```
652 Возвращает mRad >= BaseT::halfWidth() + ValueT(0.5) * (ValueT(dim)-ValueT(1))
```

<a id="sym-1874427"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::__anon0fdb5d430202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 657 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::__anon0fdb5d430202(ValueT& zb, ValueT& zt, const ValueT& x, const ValueT& y)
```

Лямбда AST · строки 657–662

```
656 Захват лямбды — [this]
658 Записывает в zb значение BaseT::sphereBottom(mX1, mY1, math::Min(mZ1, mZ2), mORad, x, y)
659 Записывает в zt значение BaseT::sphereTop(mX2, mY2, math::Max(mZ1, mZ2), mORad, x, y)
661 Возвращает std::isfinite(zb) && std::isfinite(zt)
```

<a id="sym-1874428"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::__anon0fdb5d430302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 666 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::__anon0fdb5d430302(ValueT& zb, ValueT& zt, const ValueT& x, const ValueT& y)
```

Лямбда AST · строки 666–695

```
665 Захват лямбды — [this]
667 Объявляет — ValueT cylptb, cylptt;
668 Если (!infiniteCylinderBottomTop(cylptb, cylptt, x, y))
669   Возвращает false
671 Объявляет — const ValueT dotb = (Vec3T(x, y, cylptb) - mPt1).dot(mV);
672 Объявляет — const ValueT dott = (Vec3T(x, y, cylptt) - mPt1).dot(mV);
674 Если (dotb < 0)
675   Записывает в zb значение sphere1Bottom(x, y)
676 Иначе
676   Если (dotb > mVLenSqr)
677     Записывает в zb значение sphere2Bottom(x, y)
678   Иначе
679     Записывает в zb значение cylptb
681 Если (dott < 0)
682   Записывает в zt значение sphere1Top(x, y)
683 Иначе
683   Если (dott > mVLenSqr)
684     Записывает в zt значение sphere2Top(x, y)
685   Иначе
686     Записывает в zt значение cylptt
688 Если (!std::isfinite(zb) || !std::isfinite(zt))
689   Возвращает false
691 Вызывает intersectWedge<0,1>(zb, zt, x, y)
692 Вызывает intersectWedge<1,0>(zb, zt, x, y)
694 Возвращает inWedge(x, y, ValueT(0.5)*(zb+zt))
```

<a id="sym-1874429"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::intersectWedge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 699 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::intersectWedge(ValueT & zb,ValueT & zt,const ValueT & x,const ValueT & y)
```

AST · строки 699–714

```
701 Объявляет — const Vec3T& n0 = mPlaneNrmls[i];
703 Если (math::isApproxZero(n0.z()))
704   Завершает вызов без значения
706 Объявляет — const ValueT zp = mPlaneXCoeffs[i]*x + mPlaneYCoeffs[i]*y + mPlaneOffsets[i];
708 Если (zb <= zp && zp <= zt && inHalfSpace<j>(Vec3T(x, y, zp)))
709   Если (n0.z() < 0)
710     Записывает в zb значение zp
711   Иначе
712     Записывает в zt значение zp
```

<a id="sym-1874430"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::inWedge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 717 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::inWedge(const ValueT & x,const ValueT & y,const ValueT & z)
```

AST · строки 717–720

```
719 Возвращает inWedge(Vec3T(x, y, z))
```

<a id="sym-1874431"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::inWedge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 723 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::inWedge(const Vec3T & pt)
```

AST · строки 723–726

```
725 Возвращает inHalfSpace<0>(pt) && inHalfSpace<1>(pt)
```

<a id="sym-1874432"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::inHalfSpace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 730 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::inHalfSpace(const Vec3T & pt)
```

AST · строки 730–738

```
735 Объявляет — static const ValueT VOXFRAC = 0.125;
737 Возвращает mPlaneNrmls[i].dot(pt-mPt1) <= VOXFRAC
```

<a id="sym-1874433"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::infiniteCylinderBottomTop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 742 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::infiniteCylinderBottomTop(ValueT & cylptb,ValueT & cylptt,const ValueT & x,const ValueT & y) const
```

AST · строки 742–765

```
745 Объявляет — const Vec2T q(x, y);
747 Объявляет — const Vec2T qproj = mPt12d + mV2d*((q - mPt12d).dot(mV2d))/mXYNorm2;
749 Объявляет — const ValueT t = mX1 != mX2 ? (qproj[0] - mX1)/mXdiff : (qproj[1] - mY1)/mYdiff;
751 Объявляет — const Vec3T qproj3D = mPt1 + t * mV;
753 Объявляет — const ValueT d2 = (q - qproj).lengthSqr();
756 Если (mORad2 < d2)
757   Возвращает false
759 Объявляет — const ValueT h = math::Sqrt((mORad2 - d2) * mVLenSqr/mXYNorm2);
761 Записывает в cylptb значение qproj3D[2] - h
762 Записывает в cylptt значение qproj3D[2] + h
764 Возвращает true
```

<a id="sym-1874434"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::lineBottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 768 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::lineBottom(const ValueT & x) const
```

AST · строки 768–771

```
770 Возвращает mY1 + (mYdiff*(x-mX1) - mORad * mXYNorm)/mXdiff
```

<a id="sym-1874435"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::lineTop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 774 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::lineTop(const ValueT & x) const
```

AST · строки 774–777

```
776 Возвращает mY1 + (mYdiff*(x-mX1) + mORad * mXYNorm)/mXdiff
```

<a id="sym-1874436"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::circle1Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 780 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::circle1Bottom(const ValueT & x) const
```

Возвращает результат BaseT::circleBottom с аргументами mX1, mY1, mORad, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–783

```
782 Возвращает BaseT::circleBottom(mX1, mY1, mORad, x)
```

<a id="sym-1874437"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::circle1Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 786 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::circle1Top(const ValueT & x) const
```

Возвращает результат BaseT::circleTop с аргументами mX1, mY1, mORad, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–789

```
788 Возвращает BaseT::circleTop(mX1, mY1, mORad, x)
```

<a id="sym-1874438"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::circle2Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 792 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::circle2Bottom(const ValueT & x) const
```

Возвращает результат BaseT::circleBottom с аргументами mX2, mY2, mORad, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–795

```
794 Возвращает BaseT::circleBottom(mX2, mY2, mORad, x)
```

<a id="sym-1874439"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::circle2Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 798 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::circle2Top(const ValueT & x) const
```

Возвращает результат BaseT::circleTop с аргументами mX2, mY2, mORad, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает BaseT::circleTop(mX2, mY2, mORad, x)
```

<a id="sym-1874440"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::sphere1Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 804 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::sphere1Bottom(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereBottom с аргументами mX1, mY1, mZ1, mORad, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–807

```
806 Возвращает BaseT::sphereBottom(mX1, mY1, mZ1, mORad, x, y)
```

<a id="sym-1874441"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::sphere1Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 810 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::sphere1Top(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereTop с аргументами mX1, mY1, mZ1, mORad, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–813

```
812 Возвращает BaseT::sphereTop(mX1, mY1, mZ1, mORad, x, y)
```

<a id="sym-1874442"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::sphere2Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 816 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::sphere2Bottom(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereBottom с аргументами mX2, mY2, mZ2, mORad, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–819

```
818 Возвращает BaseT::sphereBottom(mX2, mY2, mZ2, mORad, x, y)
```

<a id="sym-1874443"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::sphere2Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 822 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::sphere2Top(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereTop с аргументами mX2, mY2, mZ2, mORad, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–825

```
824 Возвращает BaseT::sphereTop(mX2, mY2, mZ2, mORad, x, y)
```

<a id="sym-1874444"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 831 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::initialize(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,const ScalarType & r,const math::Vec3<ScalarType> & nrml1,const math::Vec3<ScalarType> & nrml2)
```

AST · строки 831–929

```
835 Объявляет — const ValueT vx = BaseT::voxelSize(), hw = BaseT::halfWidth();
839 Если (pt1[0] <= pt2[0])
840   Записывает в mPt1 значение Vec3T(pt1)/vx
841   Записывает в mPt2 значение Vec3T(pt2)/vx
842 Иначе
843   Записывает в mPt1 значение Vec3T(pt2)/vx
844   Записывает в mPt2 значение Vec3T(pt1)/vx
847 Записывает в mRad значение ValueT(r)/vx
850 Записывает в mORad значение mRad + hw
851 Записывает в mORad2 значение mORad * mORad
854 Если (math::isApproxZero(mORad) || mORad < 0)
855   Возвращает false
857 Записывает в mV значение mPt2 - mPt1
858 Записывает в mVLenSqr значение mV.lengthSqr()
861 Если (math::isApproxZero(mVLenSqr))
862   Возвращает false
864 Записывает в mX1 значение mPt1[0]
864 Записывает в mY1 значение mPt1[1]
864 Записывает в mZ1 значение mPt1[2]
865 Записывает в mX2 значение mPt2[0]
865 Записывает в mY2 значение mPt2[1]
865 Записывает в mZ2 значение mPt2[2]
867 Записывает в mXdiff значение mX2 - mX1
868 Записывает в mYdiff значение mY2 - mY1
869 Записывает в mZdiff значение mZ2 - mZ1
871 Записывает в mPt12d значение Vec2T(mX1, mY1)
872 Записывает в mPt22d значение Vec2T(mX2, mY2)
873 Записывает в mV2d значение mPt22d - mPt12d
875 Записывает в mXYNorm2 значение math::Pow2(mXdiff) + math::Pow2(mYdiff)
876 Записывает в mXYNorm значение math::Sqrt(mXYNorm2)
877 Записывает в mIsVertical значение math::isApproxZero(mXYNorm)
880 Объявляет — const Vec3T n1 = Vec3T(nrml1), n2 = Vec3T(nrml2);
883 Если (math::isApproxZero(n1.lengthSqr()) || math::isApproxZero(n2.lengthSqr()))
884   Возвращает false
886 Записывает в mPlaneNrmls[0] значение (n1 - n1.projection(mV)).unitSafe()
887 Записывает в mPlaneNrmls[1] значение (n2 - n2.projection(mV)).unitSafe()
890 Если (approxAntiParallel(mPlaneNrmls[0], mPlaneNrmls[1]))
891   Возвращает false
893 Записывает в mDirVectors[0] значение mORad * mV.cross(mPlaneNrmls[0]).unitSafe()
894 Записывает в mDirVectors[1] значение mORad * mV.cross(mPlaneNrmls[1]).unitSafe()
896 Если (approxParallel(mPlaneNrmls[0], mPlaneNrmls[1]))
897   Записывает в mDirVectors[1] значение -mDirVectors[0]
898 Иначе
899   Если (mPlaneNrmls[1].dot(mDirVectors[0]) > 0)
900     Обновляет mDirVectors[0] операцией *= с ValueT(-1)
901   Если (mPlaneNrmls[0].dot(mDirVectors[1]) > 0)
902     Обновляет mDirVectors[1] операцией *= с ValueT(-1)
905 Записывает в mPlanePts[0] значение mPt1 + mDirVectors[0] + ValueT(0.025) * mPlaneNrmls[0]
906 Записывает в mPlanePts[1] значение mPt1 + mDirVectors[1] + ValueT(0.025) * mPlaneNrmls[1]
910 Вызывает mPlaneXCoeffs.assign(2, ValueT(0))
911 Вызывает mPlaneYCoeffs.assign(2, ValueT(0))
912 Вызывает mPlaneOffsets.assign(2, ValueT(0))
914 Цикл — for (Index i = 0; i < 2; ++i)
915   Если (!math::isApproxZero(mPlaneNrmls[i].z()))
916     Объявляет — const ValueT cx = mPlaneNrmls[i].x()/mPlaneNrmls[i].z(), cy = mPlaneNrmls[i].y()/mPlaneNrmls[i].z();
918     Объявляет — const Vec3T p = mPlanePts[i];
919     Записывает в mPlaneXCoeffs[i] значение -cx
920     Записывает в mPlaneYCoeffs[i] значение -cy
921     Записывает в mPlaneOffsets[i] значение p.x()*cx + p.y()*cy + p.z()
926 Записывает в BaseT::bottomTop значение mIsVertical ? capsuleBottomTopVertical : capsuleBottomTop
928 Возвращает true
```

<a id="sym-1874445"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::approxAntiParallel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 932 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::approxAntiParallel(const Vec3T & n1,const Vec3T & n2)
```

Возвращает результат approxParallel с аргументами n1, -n2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–935

```
934 Возвращает approxParallel(n1, -n2)
```

<a id="sym-1874446"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::approxParallel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 938 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::OpenCapsuleWedgeVoxelizer::approxParallel(const Vec3T & n1,const Vec3T & n2)
```

AST · строки 938–941

```
940 Возвращает n1.unitSafe().eq(n2.unitSafe())
```

<a id="sym-1874447"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::TriangleMeshEdgeConnectivity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 986 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::TriangleMeshEdgeConnectivity(const std::vector<Vec3T> & coords,const std::vector<Vec3I> & cells)
```

AST · строки 986–1019

```
988 Инициализирует — : mCoords(coords), mCells(cells)
990 Объявляет — const Index n = Index(coords.size());
992 Вызывает mNormals.resize(cells.size())
994 Цикл — for (Index i = 0; i < cells.size(); ++i)
995   Объявляет — const Vec3I& cell = mCells[i];
997   Объявляет — Edge edges[3] = { Edge(cell[0], cell[1]), Edge(cell[1], cell[2]), Edge(cell[2], cell[0]) };
1003   Перебор — for (const Edge& edge : edges)
1004     Вызывает mEdgeMap[edge].push_back(i)
1007   Если (cell[0] >= n || cell[1] >= n || cell[2] >= n)
1008     Вызывает OPENVDB_THROW(ValueError, "out of bounds index")
1010   Объявляет — const Vec3T &p1 = mCoords[cell[0]], &p2 = mCoords[cell[1]], &p3 = mCoords[cell[2]];
1014   Записывает в mNormals[i] значение (p2 - p1).cross(p3 - p1).unitSafe()
1017 Перебор — for (auto& [edge, cells] : mEdgeMap)
1018   Вызывает sortAdjacentCells(edge, cells)
```

<a id="sym-1874448"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::getAdjacentCells

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1028 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::getAdjacentCells(const Index & v1,const Index & v2,std::vector<Index> & cellIds) const
```

AST · строки 1028–1037

```
1030 Объявляет — Edge edge(v1, v2);
1031 Объявляет — auto it = mEdgeMap.find(edge);
1032 Если (it != mEdgeMap.end())
1033   Записывает в cellIds значение it->second
1034   Возвращает true
1036 Возвращает false
```

<a id="sym-1874449"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1045 · function

```
const Vec3T & openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::getCoord(const T & i) const
```

AST · строки 1045–1050

```
1047 Операция — static_assert(std::is_integral<T>::value, "Index must be an integral type");
1049 Возвращает mCoords[i]
```

<a id="sym-1874450"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::getCell

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1058 · function

```
const Vec3I & openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::getCell(const T & i) const
```

AST · строки 1058–1063

```
1060 Операция — static_assert(std::is_integral<T>::value, "Index must be an integral type");
1062 Возвращает mCells[i]
```

<a id="sym-1874451"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::getPrimitive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1072 · function

```
std::vector<Vec3T> openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::getPrimitive(const T & i) const
```

AST · строки 1072–1079

```
1074 Операция — static_assert(std::is_integral<T>::value, "Index must be an integral type");
1076 Объявляет — const Vec3I cell = mCells[i];
1078 Возвращает {mCoords[cell[0]], mCoords[cell[1]], mCoords[cell[2]]}
```

<a id="sym-1874452"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::getNormal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1087 · function

```
Vec3T openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::getNormal(const T & i) const
```

AST · строки 1087–1092

```
1089 Операция — static_assert(std::is_integral<T>::value, "Index must be an integral type");
1091 Возвращает mNormals[i]
```

<a id="sym-1874453"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::coordCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1098 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::coordCount() const
```

Возвращает результат mCoords.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1101

```
1100 Возвращает mCoords.size()
```

<a id="sym-1874454"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::cellCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1107 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::cellCount() const
```

Возвращает результат mCells.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1110

```
1109 Возвращает mCells.size()
```

<a id="sym-1874455"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::Edge::Edge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1116 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::Edge::Edge(Index v1,Index v2)
```

AST · строки 1116–1119

```
1117 Инициализирует — : mV1(std::min(v1, v2)), mV2(std::max(v1, v2))
1118 Пустое тело функции.
```

<a id="sym-1874456"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::Edge::operator <

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1121 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::Edge::operator <(const Edge & e) const
```

AST · строки 1121–1124

```
1123 Возвращает mV1 < e.mV1 || (mV1 == e.mV1 && mV2 < e.mV2)
```

<a id="sym-1874457"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::centroid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1128 · function

```
Vec3T openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::centroid(Index cellIdx) const
```

AST · строки 1128–1132

```
1130 Объявляет — const Vec3I cell = mCells[cellIdx];
1131 Возвращает (mCoords[cell[0]] + mCoords[cell[1]] + mCoords[cell[2]]) / 3.0
```

<a id="sym-1874458"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::onSameHalfPlane

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1135 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::onSameHalfPlane(const Vec3T & n,const Vec3T & p0,const Vec3T & p1,const Vec3T & p2)
```

AST · строки 1135–1138

```
1137 Возвращает math::Abs(math::Sign(n.dot(p1-p0)) - math::Sign(n.dot(p2-p0))) != 2
```

<a id="sym-1874459"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::sortAdjacentCells

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1141 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::sortAdjacentCells(const Edge & edge,std::vector<Index> & cells)
```

AST · строки 1141–1184

```
1143 Если (cells.size() <= 2)
1143   Завершает вызов без значения
1145 Объявляет — const Vec3I &base_cell = mCells[cells[0]];
1146 Объявляет — const Index offset = edge.mV1 + edge.mV2;
1148 Объявляет — const Index p1Ind = base_cell[0] + base_cell[1] + base_cell[2] - offset;
1150 Объявляет — const Vec3T &p1 = mCoords[p1Ind], &n1 = mNormals[cells[0]];
1153 Объявляет — const Vec3T p0 = mCoords[edge.mV1];
1155 Объявляет — Vec3T bi_nrml = n1.cross(p0 - mCoords[edge.mV2]);
1156 Если (bi_nrml.dot(p1 - p0) > 0)
1157   Обновляет bi_nrml операцией *= с ValueT(-1)
1159 Объявляет — auto windingamount = [&](Index cellIdx) { if (cellIdx == 0) return 0.0f; const Vec3I &cell = mCells[cellIdx]; const Index p2Ind = cell[0] + cell[1] + cell[2] - offset; const Vec3T &p2 = mCoords[p2Ind], &n2 = mNormals[cellIdx]; const ValueT cos_theta = math::Abs(n1.dot(n2)); const int sgn = math::Sign(n1.dot(p2 - p1)), sgn2 = math::Sign(bi_nrml.dot(p2 - p0)); return sgn != 0 ? (sgn == 1 ? ValueT(1) + ValueT(sgn2) * cos_theta : ValueT(3) - ValueT(sgn2) * cos_theta ) : (onSameHalfPlane(bi_nrml, p0, p1, p2) ? ValueT(0) : ValueT(2)); };
1181 Вызывает std::sort(cells.begin(), cells.end(), [&](const Index& t1, const Index& t2) { return windingamount(t1) < windingamount(t2); })
```

<a id="sym-1874460"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::sortAdjacentCells::__anon0fdb5d430402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1160 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::sortAdjacentCells::__anon0fdb5d430402(Index cellIdx)
```

Лямбда AST · строки 1160–1179

```
1159 Захват лямбды — [&]
1161 Если (cellIdx == 0)
1161   Возвращает 0.0f
1163 Объявляет — const Vec3I &cell = mCells[cellIdx];
1164 Объявляет — const Index p2Ind = cell[0] + cell[1] + cell[2] - offset;
1166 Объявляет — const Vec3T &p2 = mCoords[p2Ind], &n2 = mNormals[cellIdx];
1169 Объявляет — const ValueT cos_theta = math::Abs(n1.dot(n2));
1170 Объявляет — const int sgn = math::Sign(n1.dot(p2 - p1)), sgn2 = math::Sign(bi_nrml.dot(p2 - p0));
1173 Возвращает sgn != 0 ? (sgn == 1 ? ValueT(1) + ValueT(sgn2) * cos_theta : ValueT(3) - ValueT(sgn2) * cos_theta ) : (onSameHalfPlane(bi_nrml, p0, p1, p2) ? ValueT(0) : ValueT(2))
```

<a id="sym-1874461"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::sortAdjacentCells::__anon0fdb5d430502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1181 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TriangleMeshEdgeConnectivity::sortAdjacentCells::__anon0fdb5d430502(const Index& t1, const Index& t2)
```

Лямбда AST · строки 1181–1183

```
1181 Захват лямбды — [&]
1182 Возвращает windingamount(t1) < windingamount(t2)
```

<a id="sym-1874462"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::DilatedMeshVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1234 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::DilatedMeshVoxelizer(const std::vector<Vec3T> & vertices,const std::vector<Vec3I> & triangles,ScalarType radius,float voxelSize,float halfWidth,InterruptT * interrupter)
```

AST · строки 1234–1247

```
1236 Инициализирует — : mMesh(std::make_shared<const MeshConnectivity>(MeshConnectivity(vertices, triangles))) , mVox(voxelSize), mHw(halfWidth), mRad(radius) , mInterrupter(interrupter)
1240 Вызывает initializeGrid()
1242 Если (PtPartition)
1243   Вызывает initializePartitioner()
1245 Записывает в mPVoxelizer значение std::make_shared<PrismVoxelizer>(mGrid, false)
1246 Записывает в mWVoxelizer значение std::make_shared<WedgeVoxelizer>(mGrid, false)
```

<a id="sym-1874463"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::DilatedMeshVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1249 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::DilatedMeshVoxelizer(DilatedMeshVoxelizer & other,tbb::split)
```

AST · строки 1249–1258

```
1250 Инициализирует — : mMesh(other.mMesh), mVox(other.mVox), mHw(other.mHw) , mRad(other.mRad), mInterrupter(other.mInterrupter) , mPtPartitioner(other.mPtPartitioner)
1254 Вызывает initializeGrid()
1256 Записывает в mPVoxelizer значение std::make_shared<PrismVoxelizer>(mGrid, false)
1257 Записывает в mWVoxelizer значение std::make_shared<WedgeVoxelizer>(mGrid, false)
```

<a id="sym-1874464"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1260 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::operator ()(const tbb::blocked_range<size_t> & rng)
```

AST · строки 1260–1273

```
1262 Если (!checkInterrupter())
1263   Завершает вызов без значения
1265 Если (PtPartition)
1266   Цикл — for (size_t i = rng.begin(); i < rng.end(); ++i)
1267     Цикл — for (auto it = mPtPartitioner->indices(i); it; ++it)
1268       Вызывает voxelizeTriangle(*it)
1269 Иначе
1270   Цикл — for (size_t i = rng.begin(); i < rng.end(); ++i)
1271     Вызывает voxelizeTriangle(i)
```

<a id="sym-1874465"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1275 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::join(DilatedMeshVoxelizer & other)
```

AST · строки 1275–1282

```
1277 Объявляет — tools::CsgUnionOp<TreeT> op(other.mGrid->tree(), Steal());
1278 Объявляет — tree::DynamicNodeManager<TreeT> nodeManager(mGrid->tree());
1279 Вызывает nodeManager.foreachTopDown(op, true)
1281 Записывает в other.mGrid значение nullptr
```

<a id="sym-1874466"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::bucketSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1284 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::bucketSize() const
```

Возвращает результат mPtPartitioner->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1284–1284

```
1284 Возвращает mPtPartitioner->size()
```

<a id="sym-1874467"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::cellSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1286 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::cellSize() const
```

Возвращает результат mMesh->cellCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1286–1286

```
1286 Возвращает mMesh->cellCount()
```

<a id="sym-1874468"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::getGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1288 · function

```
GridPtr openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::getGrid() const
```

AST · строки 1288–1288

```
1288 Возвращает mGrid
```

<a id="sym-1874469"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::affinelyIndependent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1293 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::affinelyIndependent(const Vec3T & p1,const Vec3T & p2,const Vec3T & p3) const
```

AST · строки 1293–1299

```
1295 Объявляет — const Vec3T n = (p2-p1).cross(p3-p1);
1296 Возвращает !math::isApproxZero(n.x()) || !math::isApproxZero(n.y()) || !math::isApproxZero(n.z())
```

<a id="sym-1874470"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::voxelizeTriangle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1302 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::voxelizeTriangle(const size_t & i)
```

AST · строки 1302–1327

```
1304 Объявляет — const Vec3I &cell = mMesh->getCell(i);
1305 Объявляет — const std::vector<Vec3T> pts = mMesh->getPrimitive(i);
1308 Если (!affinelyIndependent(pts[0], pts[1], pts[2]))
1309   Вызывает voxelizeCapsule(pts[0], pts[1], pts[2])
1310   Завершает вызов без значения
1314 Вызывает (*mPVoxelizer)(pts[0], pts[1], pts[2], mRad)
1316 Объявляет — std::vector<Index> cellIds;
1317 Объявляет — Vec3T n1, n2;
1320 Цикл — for (Index j = 0; j < 3; ++j)
1321   Объявляет — const bool success = mMesh->getAdjacentCells(cell[j], cell[(j+1) % 3], cellIds);
1322   Если (success && cellIds[0] == i)
1323     Если (findWedgeNormals(Index(i), j, cellIds, n1, n2))
1324       Вызывает (*mWVoxelizer)(pts[j], pts[(j+1) % 3], mRad, n1, n2)
```

<a id="sym-1874471"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::voxelizeCapsule

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1330 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::voxelizeCapsule(const Vec3T & p1,const Vec3T & p2,const Vec3T & p3)
```

AST · строки 1330–1346

```
1332 Объявляет — lvlset::CapsuleVoxelizer<GridType, InterruptT> voxelizer(mGrid, false);
1334 Объявляет — ScalarType d1 = (p2-p1).lengthSqr(), d2 = (p3-p2).lengthSqr(), d3 = (p1-p3).lengthSqr();
1338 Объявляет — ScalarType maxd = math::Max(d1, d2, d3);
1340 Если (maxd == d1)
1341   Вызывает voxelizer(p1, p2, mRad)
1342 Иначе
1342   Если (maxd == d2)
1343     Вызывает voxelizer(p2, p3, mRad)
1344   Иначе
1345     Вызывает voxelizer(p3, p1, mRad)
```

<a id="sym-1874472"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::findWedgeNormals

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1349 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::findWedgeNormals(const Index & cellIdx,const Index & vIdx,const std::vector<Index> & cellIds,Vec3T & n1,Vec3T & n2) const
```

AST · строки 1349–1360

```
1352 Если (cellIds.size() == 1)
1353   Возвращает findWedgeNormals1(cellIdx, vIdx, n1, n2)
1354 Иначе
1354   Если (cellIds.size() == 2)
1355     Возвращает findWedgeNormals2(cellIdx, vIdx, cellIds[1], n1, n2)
1356   Иначе
1356     Если (cellIds.size() > 2)
1357       Возвращает findWedgeNormals3(cellIdx, vIdx, cellIds, n1, n2)
1359 Возвращает false
```

<a id="sym-1874473"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::findWedgeNormals1

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1363 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::findWedgeNormals1(const Index & cellIdx,const Index & vIdx,Vec3T & n1,Vec3T & n2) const
```

AST · строки 1363–1379

```
1366 Объявляет — const Vec3I &cell = mMesh->getCell(cellIdx);
1367 Объявляет — const Vec3T &p1 = mMesh->getCoord(cell[vIdx]), &p2 = mMesh->getCoord(cell[(vIdx+1) % 3]), &p3 = mMesh->getCoord(cell[(vIdx+2) % 3]);
1371 Объявляет — const Vec3T &n = mMesh->getNormal(cellIdx);
1373 Записывает в n1 значение n.cross(p2-p1).unitSafe()
1374 Если (n1.dot(p3-p1) < 0)
1374   Обновляет n1 операцией *= с -1.0f
1376 Записывает в n2 значение n1
1378 Возвращает true
```

<a id="sym-1874474"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::findWedgeNormals2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1382 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::findWedgeNormals2(const Index & cellIdx,const Index & vIdx,const Index & cellIdx2,Vec3T & n1,Vec3T & n2) const
```

AST · строки 1382–1405

```
1385 Объявляет — const Vec3I &cell = mMesh->getCell(cellIdx), &cell2 = mMesh->getCell(cellIdx2);
1388 Объявляет — const Index cIdx2 = cell2[0] + cell2[1] + cell2[2] - cell[vIdx] - cell[(vIdx+1) % 3];
1390 Объявляет — const Vec3T &p1 = mMesh->getCoord(cell[vIdx]), &p2 = mMesh->getCoord(cell[(vIdx+1) % 3]), &p3 = mMesh->getCoord(cell[(vIdx+2) % 3]), &p4 = mMesh->getCoord(cIdx2);
1395 Объявляет — const Vec3T &nrml1 = mMesh->getNormal(cellIdx), &nrml2 = mMesh->getNormal(cellIdx2);
1398 Операция — n1 = nrml1.cross(p2-p1).unitSafe(), n2 = nrml2.cross(p2-p1).unitSafe()
1401 Если (n1.dot(p3-p1) < 0)
1401   Обновляет n1 операцией *= с -1.0f
1402 Если (n2.dot(p4-p1) < 0)
1402   Обновляет n2 операцией *= с -1.0f
1404 Возвращает true
```

<a id="sym-1874475"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::findWedgeNormals3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1408 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::findWedgeNormals3(const Index & cellIdx,const Index & vIdx,const std::vector<Index> & cellIds,Vec3T & n1,Vec3T & n2) const
```

AST · строки 1408–1450

```
1411 Объявляет — const Vec3I &cell = mMesh->getCell(cellIdx);
1413 Объявляет — const Index64 n = cellIds.size();
1414 Объявляет — const Index offset = cell[vIdx] + cell[(vIdx+1) % 3];
1416 Цикл — for (Index64 i = 0; i < n; ++i)
1417   Объявляет — const Vec3I &cell0 = mMesh->getCell(cellIds[i]), &cell1 = mMesh->getCell(cellIds[(i+1) % n]), &cell2 = mMesh->getCell(cellIds[(i+2) % n]);
1421   Объявляет — const Index cIdx0 = cell0[0] + cell0[1] + cell0[2] - offset, cIdx1 = cell1[0] + cell1[1] + cell1[2] - offset, cIdx2 = cell2[0] + cell2[1] + cell2[2] - offset;
1425   Объявляет — const Vec3T &p0 = mMesh->getCoord(cIdx0), &p1 = mMesh->getCoord(cIdx1), &p2 = mMesh->getCoord(cIdx2);
1429   Объявляет — Vec3T nrml0 = mMesh->getNormal(cellIds[i]), nrml1 = mMesh->getNormal(cellIds[(i+1) % n]);
1432   Если (nrml0.dot(p1-p0) > 0)
1432     Обновляет nrml0 операцией *= с ScalarType(-1)
1433   Если (nrml1.dot(p0-p1) > 0)
1433     Обновляет nrml1 операцией *= с ScalarType(-1)
1435   Если (nrml0.dot(p2-p0) > 0 || nrml1.dot(p2-p1) > 0)
1436     Переходит к следующей итерации — continue;
1438   Объявляет — Index vIdxi;
1439   Если (cell0[0] == cell[vIdx])
1440     Записывает в vIdxi значение cell0[1] == cell[(vIdx+1) % 3] ? 0 : 2
1441   Иначе
1441     Если (cell0[1] == cell[vIdx])
1442       Записывает в vIdxi значение cell0[2] == cell[(vIdx+1) % 3] ? 1 : 0
1443     Иначе
1444       Записывает в vIdxi значение cell0[0] == cell[(vIdx+1) % 3] ? 2 : 1
1446   Возвращает findWedgeNormals2(cellIds[i], vIdxi, cellIds[(i+1) % n], n1, n2)
1449 Возвращает false
```

<a id="sym-1874476"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::computeCentroids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1453 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::computeCentroids(std::vector<Vec3T> & centroids)
```

AST · строки 1453–1464

```
1455 Вызывает centroids.resize(mMesh->cellCount())
1457 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, centroids.size()), [&](const tbb::blocked_range<size_t>& r) { for (size_t i = r.begin(); i != r.end(); ++i) { const std::vector<Vec3T> prim = mMesh->getPrimitive(i); centroids[i] = (prim[0] + prim[1] + prim[2]) / ScalarType(3); } })
```

<a id="sym-1874477"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::computeCentroids::__anon0fdb5d430602

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1458 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::computeCentroids::__anon0fdb5d430602(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 1458–1463

```
1458 Захват лямбды — [&]
1459 Цикл — for (size_t i = r.begin(); i != r.end(); ++i)
1460   Объявляет — const std::vector<Vec3T> prim = mMesh->getPrimitive(i);
1461   Записывает в centroids[i] значение (prim[0] + prim[1] + prim[2]) / ScalarType(3)
```

<a id="sym-1874478"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::initializeGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1467 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::initializeGrid()
```

AST · строки 1467–1470

```
1469 Записывает в mGrid значение createLevelSet<GridType>(mVox, mHw)
```

<a id="sym-1874479"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::initializePartitioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1473 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::initializePartitioner()
```

AST · строки 1473–1482

```
1475 Объявляет — std::vector<Vec3T> centroids;
1476 Вызывает computeCentroids(centroids)
1478 Объявляет — lvlset::PointArray<Vec3T> points(centroids);
1480 Записывает в mPtPartitioner значение std::make_shared<PartitionerT>()
1481 Вызывает mPtPartitioner->construct(points, mGrid->transform())
```

<a id="sym-1874480"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::checkInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1485 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::DilatedMeshVoxelizer::checkInterrupter()
```

AST · строки 1485–1492

```
1487 Если (util::wasInterrupted(mInterrupter))
1488   Вызывает openvdb::thread::cancelGroupExecution()
1489   Возвращает false
1491 Возвращает true
```

<a id="sym-1874481"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1520 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh(const std::vector<math::Vec3<ScalarType>> & vertices,const std::vector<Vec3I> & triangles,ScalarType radius,float voxelSize,float halfWidth,InterruptT * interrupter)
```

AST · строки 1520–1546

```
1524 Операция — static_assert(std::is_floating_point<ScalarType>::value);
1526 Операция — using GridPtr = typename GridType::Ptr;
1527 Операция — using ValueT = typename GridType::ValueType;
1529 Операция — using Voxelizer = typename lvlset::DilatedMeshVoxelizer<GridType, ScalarType, InterruptT>;
1531 Операция — static_assert(std::is_floating_point<ValueT>::value, "createLevelSetDilatedMesh must return a scalar grid");
1534 Если (voxelSize <= 0)
1534   Вызывает OPENVDB_THROW(ValueError, "voxel size must be positive")
1535 Если (halfWidth <= 0)
1535   Вызывает OPENVDB_THROW(ValueError, "half-width must be positive")
1537 Объявляет — Voxelizer op(vertices, triangles, radius, voxelSize, halfWidth, interrupter);
1539 Объявляет — const tbb::blocked_range<size_t> triangleRange(0, op.bucketSize());
1540 Вызывает tbb::parallel_reduce(triangleRange, op)
1542 Объявляет — GridPtr grid = op.getGrid();
1543 Вызывает tools::pruneLevelSet(grid->tree())
1545 Возвращает grid
```

<a id="sym-1874482"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1550 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh(const std::vector<math::Vec3<ScalarType>> & vertices,const std::vector<Vec4I> & quads,ScalarType radius,float voxelSize,float halfWidth,InterruptT * interrupter)
```

AST · строки 1550–1578

```
1554 Операция — static_assert(std::is_floating_point<ScalarType>::value);
1556 Операция — using ValueT = typename GridType::ValueType;
1558 Операция — static_assert(std::is_floating_point<ValueT>::value, "createLevelSetDilatedMesh must return a scalar grid");
1561 Если (voxelSize <= 0)
1561   Вызывает OPENVDB_THROW(ValueError, "voxel size must be positive")
1562 Если (halfWidth <= 0)
1562   Вызывает OPENVDB_THROW(ValueError, "half-width must be positive")
1564 Объявляет — const Index64 n = quads.size();
1565 Объявляет — std::vector<Vec3I> triangles(2*n);
1567 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, n), [&](const tbb::blocked_range<size_t>& r) { for (Index64 i = r.begin(); i != r.end(); ++i) { const Vec4I& q = quads[i]; triangles[i] = Vec3I(q.x(), q.y(), q.z()); triangles[i + n] = Vec3I(q.x(), q.z(), q.w()); } })
1576 Возвращает createLevelSetDilatedMesh<GridType, ScalarType, InterruptT>( vertices, triangles, radius, voxelSize, halfWidth, interrupter)
```

<a id="sym-1874483"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh::__anon0fdb5d430702

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1568 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh::__anon0fdb5d430702(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 1568–1574

```
1568 Захват лямбды — [&]
1569 Цикл — for (Index64 i = r.begin(); i != r.end(); ++i)
1570   Объявляет — const Vec4I& q = quads[i];
1571   Записывает в triangles[i] значение Vec3I(q.x(), q.y(), q.z())
1572   Записывает в triangles[i + n] значение Vec3I(q.x(), q.z(), q.w())
```

<a id="sym-1874484"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1582 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh(const std::vector<math::Vec3<ScalarType>> & vertices,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,ScalarType radius,float voxelSize,float halfWidth,InterruptT * interrupter)
```

AST · строки 1582–1622

```
1586 Операция — static_assert(std::is_floating_point<ScalarType>::value);
1588 Операция — using ValueT = typename GridType::ValueType;
1590 Операция — static_assert(std::is_floating_point<ValueT>::value, "createLevelSetDilatedMesh must return a scalar grid");
1593 Если (voxelSize <= 0)
1593   Вызывает OPENVDB_THROW(ValueError, "voxel size must be positive")
1594 Если (halfWidth <= 0)
1594   Вызывает OPENVDB_THROW(ValueError, "half-width must be positive")
1596 Если (quads.empty())
1597   Возвращает createLevelSetDilatedMesh<GridType, ScalarType, InterruptT>( vertices, triangles, radius, voxelSize, halfWidth, interrupter)
1600 Объявляет — const Index64 tn = triangles.size(), qn = quads.size();
1601 Объявляет — const Index64 qn2 = tn + qn;
1602 Объявляет — std::vector<Vec3I> tris(tn + 2*qn);
1604 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, tn), [&](const tbb::blocked_range<size_t>& r) { for (Index64 i = r.begin(); i != r.end(); ++i) { tris[i] = triangles[i]; } })
1611 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, qn), [&](const tbb::blocked_range<size_t>& r) { for (Index64 i = r.begin(); i != r.end(); ++i) { const Vec4I& q = quads[i]; tris[i + tn] = Vec3I(q.x(), q.y(), q.z()); tris[i + qn2] = Vec3I(q.x(), q.z(), q.w()); } })
1620 Возвращает createLevelSetDilatedMesh<GridType, ScalarType, InterruptT>( vertices, tris, radius, voxelSize, halfWidth, interrupter)
```

<a id="sym-1874485"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh::__anon0fdb5d430802

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1605 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh::__anon0fdb5d430802(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 1605–1609

```
1605 Захват лямбды — [&]
1606 Цикл — for (Index64 i = r.begin(); i != r.end(); ++i)
1607   Записывает в tris[i] значение triangles[i]
```

<a id="sym-1874486"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh::__anon0fdb5d430902

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetDilatedMeshImpl.h, строка 1612 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh::__anon0fdb5d430902(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 1612–1618

```
1612 Захват лямбды — [&]
1613 Цикл — for (Index64 i = r.begin(); i != r.end(); ++i)
1614   Объявляет — const Vec4I& q = quads[i];
1615   Записывает в tris[i + tn] значение Vec3I(q.x(), q.y(), q.z())
1616   Записывает в tris[i + qn2] значение Vec3I(q.x(), q.z(), q.w())
```

<a id="sym-1874487"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::CapsuleVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 86 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::CapsuleVoxelizer(GridPtr & grid,const bool & threaded=true,InterruptT * interrupter=nullptr)
```

AST · строки 86–90

```
88 Инициализирует — : BaseT(grid, threaded, interrupter)
89 Пустое тело функции.
```

<a id="sym-1874488"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 99 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::operator ()(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,const ScalarType & r)
```

AST · строки 99–107

```
102 Операция — static_assert(std::is_floating_point<ScalarType>::value);
104 Вызывает initialize(pt1, pt2, r)
106 Вызывает BaseT::iterate()
```

<a id="sym-1874489"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::setXYRangeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 171 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::setXYRangeData(const Index & step=1)
```

AST · строки 171–247

```
173 Объявляет — const ValueT stepv = ValueT(step);
176 Если (mX1 - mORad > mX2 + mORad)
177   Вызывает mXYData.clear()
178   Завершает вызов без значения
182 Если (mIsVertical)
183   Вызывает mXYData.reset(mX1 - mORad, mX1 + mORad, step)
185   Цикл — for (ValueT x = tileCeil(mX1 - mORad, step); x <= mX1 + mORad; x += stepv)
186     Вызывает mXYData.expandYRange(x, circle1Bottom(x), circle1Top(x))
187   Завершает вызов без значения
190 Объявляет — const ValueT v = math::Min(mORad, mORad * math::Abs(mYdiff)/mXYNorm);
192 Объявляет — const ValueT a0 = mX1 - mORad, a1 = mX1 - v, a2 = mX1 + v, a3 = mX2 - v, a4 = mX2 + v, a5 = mX2 + mORad;
199 Объявляет — const ValueT tc0 = tileCeil(a0, step), tc1 = tileCeil(a1, step), tc2 = tileCeil(a2, step), tc3 = tileCeil(a3, step), tc4 = tileCeil(a4, step);
205 Вызывает mXYData.reset(a0, a5, step)
207 Цикл — for (ValueT x = tc0; x <= a1; x += stepv)
208   Вызывает mXYData.expandYRange(x, circle1Bottom(x), circle1Top(x))
210 Если (!math::isApproxZero(mXdiff))
211   Если (mY1 > mY2)
212     Цикл — for (ValueT x = tc1; x <= math::Min(a2, a3); x += stepv)
213       Вызывает mXYData.expandYRange(x, lineBottom(x), circle1Top(x))
214   Иначе
215     Цикл — for (ValueT x = tc1; x <= math::Min(a2, a3); x += stepv)
216       Вызывает mXYData.expandYRange(x, circle1Bottom(x), lineTop(x))
220 Если (a2 < a3)
221   Цикл — for (ValueT x = tc2; x <= a3; x += stepv)
222     Вызывает mXYData.expandYRange(x, lineBottom(x), lineTop(x))
223 Иначе
224   Если (mY2 <= mY1)
225     Цикл — for (ValueT x = tc3; x <= a2; x += stepv)
226       Вызывает mXYData.expandYRange(x, circle2Bottom(x), circle1Top(x))
227   Иначе
228     Цикл — for (ValueT x = tc3; x <= a2; x += stepv)
229       Вызывает mXYData.expandYRange(x, circle1Bottom(x), circle2Top(x))
233 Если (!math::isApproxZero(mXdiff))
234   Если (mY1 > mY2)
235     Цикл — for (ValueT x = math::Max(tc2, tc3); x <= a4; x += stepv)
236       Вызывает mXYData.expandYRange(x, circle2Bottom(x), lineTop(x))
237   Иначе
238     Цикл — for (ValueT x = math::Max(tc2, tc3); x <= a4; x += stepv)
239       Вызывает mXYData.expandYRange(x, lineBottom(x), circle2Top(x))
243 Цикл — for (ValueT x = tc4; x <= a5; x += stepv)
244   Вызывает mXYData.expandYRange(x, circle2Bottom(x), circle2Top(x))
246 Вызывает mXYData.trim()
```

<a id="sym-1874490"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::signedDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 251 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::signedDistance(const Vec3T & p) const
```

AST · строки 251–266

```
253 Объявляет — const Vec3T w = p - mPt1;
254 Объявляет — const ValueT dot = w.dot(mV);
257 Если (dot <= math::Tolerance<ValueT>::value())
258   Возвращает w.length() - mRad
260 Если (dot >= mVLenSqr)
261   Возвращает (p - mPt2).length() - mRad
263 Объявляет — const ValueT t = w.dot(mV)/mVLenSqr;
265 Возвращает (w - t * mV).length() - mRad
```

<a id="sym-1874491"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::tileCanFit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 269 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::tileCanFit(const Index & dim) const
```

AST · строки 269–272

```
271 Возвращает mRad >= BaseT::halfWidth() + ValueT(0.70711) * (ValueT(dim)-ValueT(1))
```

<a id="sym-1874492"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::__anon0a99cb620102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 279 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::__anon0a99cb620102(ValueT& zb, ValueT& zt, const ValueT& x, const ValueT& y)
```

Лямбда AST · строки 279–284

```
278 Захват лямбды — [this]
280 Записывает в zb значение BaseT::sphereBottom(mX1, mY1, math::Min(mZ1, mZ2), mORad, x, y)
281 Записывает в zt значение BaseT::sphereTop(mX2, mY2, math::Max(mZ1, mZ2), mORad, x, y)
283 Возвращает std::isfinite(zb) && std::isfinite(zt)
```

<a id="sym-1874493"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::__anon0a99cb620202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 292 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::__anon0a99cb620202(ValueT& zb, ValueT& zt, const ValueT& x, const ValueT& y)
```

Лямбда AST · строки 292–315

```
291 Захват лямбды — [this]
293 Объявляет — ValueT cylptb, cylptt;
294 Если (!infiniteCylinderBottomTop(cylptb, cylptt, x, y))
295   Возвращает false
297 Объявляет — const ValueT dotb = (Vec3T(x, y, cylptb) - mPt1).dot(mV);
298 Объявляет — const ValueT dott = (Vec3T(x, y, cylptt) - mPt1).dot(mV);
300 Если (dotb < 0)
301   Записывает в zb значение sphere1Bottom(x, y)
302 Иначе
302   Если (dotb > mVLenSqr)
303     Записывает в zb значение sphere2Bottom(x, y)
304   Иначе
305     Записывает в zb значение cylptb
307 Если (dott < 0)
308   Записывает в zt значение sphere1Top(x, y)
309 Иначе
309   Если (dott > mVLenSqr)
310     Записывает в zt значение sphere2Top(x, y)
311   Иначе
312     Записывает в zt значение cylptt
314 Возвращает std::isfinite(zb) && std::isfinite(zt)
```

<a id="sym-1874494"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::infiniteCylinderBottomTop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 319 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::infiniteCylinderBottomTop(ValueT & cylptb,ValueT & cylptt,const ValueT & x,const ValueT & y) const
```

AST · строки 319–341

```
321 Объявляет — const Vec2T q(x, y);
323 Объявляет — const Vec2T qproj = mPt12d + mV2d*((q - mPt12d).dot(mV2d))/mXYNorm2;
325 Объявляет — const ValueT t = mX1 != mX2 ? (qproj[0] - mX1)/mXdiff : (qproj[1] - mY1)/mYdiff;
327 Объявляет — const Vec3T qproj3D = mPt1 + t * mV;
329 Объявляет — const ValueT d2 = (q - qproj).lengthSqr();
332 Если (mORad2 < d2)
333   Возвращает false
335 Объявляет — const ValueT h = math::Sqrt((mORad2 - d2) * mVLenSqr/mXYNorm2);
337 Записывает в cylptb значение qproj3D[2] - h
338 Записывает в cylptt значение qproj3D[2] + h
340 Возвращает true
```

<a id="sym-1874495"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::lineBottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 344 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::lineBottom(const ValueT & x) const
```

AST · строки 344–347

```
346 Возвращает mY1 + (mYdiff*(x-mX1) - mORad * mXYNorm)/mXdiff
```

<a id="sym-1874496"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::lineTop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 350 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::lineTop(const ValueT & x) const
```

AST · строки 350–353

```
352 Возвращает mY1 + (mYdiff*(x-mX1) + mORad * mXYNorm)/mXdiff
```

<a id="sym-1874497"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::circle1Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 356 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::circle1Bottom(const ValueT & x) const
```

Возвращает результат BaseT::circleBottom с аргументами mX1, mY1, mORad, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает BaseT::circleBottom(mX1, mY1, mORad, x)
```

<a id="sym-1874498"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::circle1Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 362 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::circle1Top(const ValueT & x) const
```

Возвращает результат BaseT::circleTop с аргументами mX1, mY1, mORad, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает BaseT::circleTop(mX1, mY1, mORad, x)
```

<a id="sym-1874499"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::circle2Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 368 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::circle2Bottom(const ValueT & x) const
```

Возвращает результат BaseT::circleBottom с аргументами mX2, mY2, mORad, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает BaseT::circleBottom(mX2, mY2, mORad, x)
```

<a id="sym-1874500"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::circle2Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 374 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::circle2Top(const ValueT & x) const
```

Возвращает результат BaseT::circleTop с аргументами mX2, mY2, mORad, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает BaseT::circleTop(mX2, mY2, mORad, x)
```

<a id="sym-1874501"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::sphere1Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 380 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::sphere1Bottom(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereBottom с аргументами mX1, mY1, mZ1, mORad, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает BaseT::sphereBottom(mX1, mY1, mZ1, mORad, x, y)
```

<a id="sym-1874502"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::sphere1Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 386 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::sphere1Top(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereTop с аргументами mX1, mY1, mZ1, mORad, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает BaseT::sphereTop(mX1, mY1, mZ1, mORad, x, y)
```

<a id="sym-1874503"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::sphere2Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 392 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::sphere2Bottom(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereBottom с аргументами mX2, mY2, mZ2, mORad, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает BaseT::sphereBottom(mX2, mY2, mZ2, mORad, x, y)
```

<a id="sym-1874504"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::sphere2Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 398 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::sphere2Top(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereTop с аргументами mX2, mY2, mZ2, mORad, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает BaseT::sphereTop(mX2, mY2, mZ2, mORad, x, y)
```

<a id="sym-1874505"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 407 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::CapsuleVoxelizer::initialize(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,const ScalarType & r)
```

AST · строки 407–446

```
410 Объявляет — const ValueT vx = BaseT::voxelSize(), hw = BaseT::halfWidth();
413 Если (pt1[0] <= pt2[0])
414   Записывает в mPt1 значение Vec3T(pt1)/vx
415   Записывает в mPt2 значение Vec3T(pt2)/vx
416 Иначе
417   Записывает в mPt1 значение Vec3T(pt2)/vx
418   Записывает в mPt2 значение Vec3T(pt1)/vx
421 Записывает в mRad значение ValueT(r)/vx
424 Записывает в mORad значение mRad + hw
425 Записывает в mORad2 значение mORad * mORad
427 Записывает в mV значение mPt2 - mPt1
428 Записывает в mVLenSqr значение mV.lengthSqr()
430 Записывает в mX1 значение mPt1[0]
430 Записывает в mY1 значение mPt1[1]
430 Записывает в mZ1 значение mPt1[2]
431 Записывает в mX2 значение mPt2[0]
431 Записывает в mY2 значение mPt2[1]
431 Записывает в mZ2 значение mPt2[2]
433 Записывает в mXdiff значение mX2 - mX1
434 Записывает в mYdiff значение mY2 - mY1
435 Записывает в mZdiff значение mZ2 - mZ1
437 Записывает в mPt12d значение Vec2T(mX1, mY1)
438 Записывает в mPt22d значение Vec2T(mX2, mY2)
439 Записывает в mV2d значение mPt22d - mPt12d
441 Записывает в mXYNorm2 значение math::Pow2(mXdiff) + math::Pow2(mYdiff)
442 Записывает в mXYNorm значение math::Sqrt(mXYNorm2)
443 Записывает в mIsVertical значение math::isApproxZero(mXYNorm)
445 Записывает в BaseT::bottomTop значение mIsVertical ? capsuleBottomTopVertical : capsuleBottomTop
```

<a id="sym-1874506"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::TaperedCapsuleVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 508 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::TaperedCapsuleVoxelizer(GridPtr & grid,const bool & threaded=true,InterruptT * interrupter=nullptr)
```

AST · строки 508–512

```
510 Инициализирует — : BaseT(grid, threaded, interrupter)
511 Пустое тело функции.
```

<a id="sym-1874507"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 522 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::operator ()(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,const ScalarType & radius1,const ScalarType & radius2)
```

AST · строки 522–543

```
525 Операция — static_assert(std::is_floating_point<ScalarType>::value);
530 Если ((pt1 - pt2).lengthSqr() <= math::Pow2(radius1 - radius2))
531   Вызывает OPENVDB_THROW(RuntimeError, "The tapered capsule is degenerate, in this case it is a ball. Consider using the CapsuleVoxelizer class instead.")
536 Если (math::Abs(radius1 - radius2) < 0.001f*BaseT::voxelSize())
537   Вызывает OPENVDB_THROW(RuntimeError, "The tapered capsule is degenerate, in this case it is a capsule. Consider using the CapsuleVoxelizer class instead.")
541 Если (initialize(pt1, pt2, radius1, radius2))
542   Вызывает BaseT::iterate()
```

<a id="sym-1874508"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::setXYRangeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 548 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::setXYRangeData(const Index & step=1)
```

AST · строки 548–584

```
550 Объявляет — const ValueT stepv = ValueT(step);
553 Если (mXYNorm2 <= mRdiff2)
554   Если (mX1 - mORad1 <= mX2 - mORad2)
555     Вызывает mXYData.reset(mX1 - mORad1, mX1 + mORad1, step)
556     Цикл — for (ValueT x = tileCeil(mX1 - mORad1, step); x <= mX1 + mORad1; x += stepv)
557       Вызывает mXYData.expandYRange(x, circle1Bottom(x), circle1Top(x))
558   Иначе
559     Вызывает mXYData.reset(mX2 - mORad2, mX2 + mORad2, step)
560     Цикл — for (ValueT x = tileCeil(mX2 - mORad2, step); x <= mX2 + mORad2; x += stepv)
561       Вызывает mXYData.expandYRange(x, circle2Bottom(x), circle2Top(x))
563   Завершает вызов без значения
566 Вызывает mXYData.reset( math::Min(mX1 - mORad1, mX2 - mORad2), math::Max(mX1 + mORad1, mX2 + mORad2), step )
572 Объявляет — Vec2T p1t, p2t, p1b, p2b;
573 Объявляет — const bool success = pullyPoints(p1t, p2t, p1b, p2b);
575 Если (success)
576   Вызывает setLineXYData(p1t, p2t, stepv)
577   Вызывает setLineXYData(p1b, p2b, stepv)
579   Вызывает setCircleXYData(p1t, p1b, stepv, true)
580   Вызывает setCircleXYData(p2t, p2b, stepv, false)
583 Вызывает mXYData.trim()
```

<a id="sym-1874509"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::pullyPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 588 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::pullyPoints(Vec2T & p1t,Vec2T & p2t,Vec2T & p1b,Vec2T & p2b) const
```

AST · строки 588–606

```
590 Объявляет — const ValueT diff = mXYNorm2 - mRdiff2;
591 Если (diff < 0)
592   Возвращает false
594 Объявляет — const ValueT alpha = std::atan2(mYdiff, mXdiff), theta = std::atan2(math::Sqrt(diff), mRdiff);
597 Объявляет — const ValueT sin1 = math::Sin(theta + alpha), sin2 = math::Sin(theta - alpha), cos1 = math::Cos(theta + alpha), cos2 = math::Cos(theta - alpha);
600 Записывает в p1t.x() значение mX1 + mORad1*cos1
600 Записывает в p1t.y() значение mY1 + mORad1*sin1
601 Записывает в p2t.x() значение mX2 + mORad2*cos1
601 Записывает в p2t.y() значение mY2 + mORad2*sin1
602 Записывает в p2b.x() значение mX2 + mORad2*cos2
602 Записывает в p2b.y() значение mY2 - mORad2*sin2
603 Записывает в p1b.x() значение mX1 + mORad1*cos2
603 Записывает в p1b.y() значение mY1 - mORad1*sin2
605 Возвращает true
```

<a id="sym-1874510"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::setLineXYData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 609 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::setLineXYData(const Vec2T & q1,const Vec2T & q2,const ValueT & step)
```

AST · строки 609–631

```
611 Если (math::Abs(q1.x() - q2.x()) < math::Tolerance<ValueT>::value())
612   Объявляет — ValueT x = tileCeil(q1.x(), step);
613   Если (q1.x() == x)
614     Вызывает mXYData.expandYRange(x, q1.y())
615     Вызывает mXYData.expandYRange(x, q2.y())
617 Иначе
618   Объявляет — const bool q1_left = q1.x() < q2.x();
619   Объявляет — const ValueT &x1 = q1_left ? q1.x() : q2.x(), &y1 = q1_left ? q1.y() : q2.y(), &x2 = q1_left ? q2.x() : q1.x(), &y2 = q1_left ? q2.y() : q1.y();
624   Объявляет — ValueT m = (y2 - y1)/(x2 - x1), x = tileCeil(x1, step), y = y1 + m * (x-x1), delta = m * step;
628   Цикл — for (; x <= x2; x += step, y += delta)
629     Вызывает mXYData.expandYRange(x, y)
```

<a id="sym-1874511"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::setCircleXYData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 634 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::setCircleXYData(const Vec2T & q1,const Vec2T & q2,const ValueT & step,const bool is_pt1)
```

AST · строки 634–651

```
637 Объявляет — const Vec3T &p1 = is_pt1 ? mPt1 : mPt2;
638 Объявляет — const ValueT &r1 = is_pt1 ? mORad1 : mORad2;
640 Объявляет — const std::vector<ValueT> xs = { tileCeil(p1.x() - r1, step), tileCeil(math::Min(q1.x(), q2.x()), step), tileCeil(math::Max(q1.x(), q2.x()), step), tileCeil(p1.x() + r1, step) };
647 Цикл — for (int i = 0; i < int(xs.size()-1); ++i)
648   Вызывает setCircleHiXYData(xs[i], xs[i+1], step, is_pt1)
649   Вызывает setCircleLoXYData(xs[i], xs[i+1], step, is_pt1)
```

<a id="sym-1874512"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::setCircleHiXYData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 654 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::setCircleHiXYData(const ValueT & x1,const ValueT & x2,const ValueT & step,const bool & is_pt1)
```

AST · строки 654–671

```
657 Объявляет — const ValueT x_test = static_cast<ValueT>(math::Floor(ValueT(0.5)*(x1+x2)));
659 Если (is_pt1)
661   Если (math::Abs(x2-x1) < 5 || mXYData.getYMax(x_test) <= circle1Top(x_test))
662     Цикл — for (ValueT x = x1; x < x2; x += step)
663       Вызывает mXYData.expandYMax(x, circle1Top(x))
665 Иначе
666   Если (math::Abs(x2-x1) < 5 || mXYData.getYMax(x_test) <= circle2Top(x_test))
667     Цикл — for (ValueT x = x1; x < x2; x += step)
668       Вызывает mXYData.expandYMax(x, circle2Top(x))
```

<a id="sym-1874513"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::setCircleLoXYData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 674 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::setCircleLoXYData(const ValueT & x1,const ValueT & x2,const ValueT & step,const bool & is_pt1)
```

AST · строки 674–691

```
677 Объявляет — const ValueT x_test = static_cast<ValueT>(math::Floor(ValueT(0.5)*(x1+x2)));
679 Если (is_pt1)
681   Если (math::Abs(x2-x1) < 5 || mXYData.getYMin(x_test) >= circle1Bottom(x_test))
682     Цикл — for (ValueT x = x1; x < x2; x += step)
683       Вызывает mXYData.expandYMin(x, circle1Bottom(x))
685 Иначе
686   Если (math::Abs(x2-x1) < 5 || mXYData.getYMin(x_test) >= circle2Bottom(x_test))
687     Цикл — for (ValueT x = x1; x < x2; x += step)
688       Вызывает mXYData.expandYMin(x, circle2Bottom(x))
```

<a id="sym-1874514"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::signedDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 696 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::signedDistance(const Vec3T & p) const
```

AST · строки 696–713

```
698 Объявляет — const Vec3T w = p - mPt1;
699 Объявляет — const ValueT y = w.dot(mV), z = y - mVLenSqr, x2 = (w*mVLenSqr - mV*y).lengthSqr(), y2 = y*y*mVLenSqr, z2 = z*z*mVLenSqr, k = mRdiff2*x2;
706 Если (ValueT(math::Sign(z))*mA2*z2 >= k)
707   Возвращает math::Sqrt(x2 + z2)*mInvVLenSqr - mRad2
709 Если (ValueT(math::Sign(y))*mA2*y2 <= k)
710   Возвращает math::Sqrt(x2 + y2)*mInvVLenSqr - mRad1
712 Возвращает (math::Sqrt(x2*mA2*mInvVLenSqr) + y*mRdiff)*mInvVLenSqr - mRad1
```

<a id="sym-1874515"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::tileCanFit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 716 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::tileCanFit(const Index & dim) const
```

AST · строки 716–720

```
719 Возвращает mRad1 >= BaseT::halfWidth() + ValueT(0.70711) * (ValueT(dim)-ValueT(1))
```

<a id="sym-1874516"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::__anon0a99cb620302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 724 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::__anon0a99cb620302(ValueT& zb, ValueT& zt, const ValueT& x, const ValueT& y)
```

Лямбда AST · строки 724–794

```
723 Захват лямбды — [this]
725 Объявляет — const Vec2T q(x, y);
727 Объявляет — const bool in_ball1 = (q - mPt12d).lengthSqr() <= mORad1Sqr, in_ball2 = (q - mPt22d).lengthSqr() <= mORad2Sqr;
730 Если (in_ball1)
731   Записывает в zt значение sphere1Top(x, y)
732   Записывает в zb значение 2.0f*mZ1 - zt
735 Если (in_ball2)
736   Если (in_ball1)
737     Объявляет — const ValueT zt2 = sphere2Top(x, y), zb2 = 2.0f*mZ2 - zt2;
740     Записывает в zt значение math::Max(zt, zt2)
741     Записывает в zb значение math::Min(zb, zb2)
742   Иначе
743     Записывает в zt значение sphere2Top(x, y)
744     Записывает в zb значение 2.0f*mZ2 - zt
749 Если (in_ball1 || in_ball2)
750   Объявляет — const double ht = mConeD.dot(Vec3d(x,y,zt) - mConeV);
752   Если (mH1 > ht || ht > mH2)
753     Объявляет — const double hb = mConeD.dot(Vec3d(x,y,zb) - mConeV);
755     Если (mH1 > hb || hb > mH2)
756       Возвращает true
760 Объявляет — ValueT conezb = 0.0f, conezt = 0.0f;
761 Объявляет — int cint_cnt;
762 Вызывает openConeFrustumBottomTop(conezb, conezt, cint_cnt, x, y)
764 Если (in_ball1 && in_ball2)
765   Если (cint_cnt == 2)
766     Записывает в zb значение math::Min(zb, conezb)
767     Записывает в zt значение math::Max(zt, conezt)
768   Иначе
768     Если (cint_cnt == 1)
769       Записывает в zb значение math::Min(zb, conezb)
770       Записывает в zt значение math::Max(zt, conezb)
774   Возвращает true
777 Если (cint_cnt == 2 || (!in_ball1 && !in_ball2))
778   Записывает в zb значение conezb
778   Записывает в zt значение conezt
779   Возвращает cint_cnt == 2
785 Если (cint_cnt == 0)
786   Возвращает true
790 Записывает в zt значение math::Max(zt, conezb)
791 Записывает в zb значение math::Min(zb, conezb)
793 Возвращает true
```

<a id="sym-1874517"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::openConeFrustumBottomTop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 799 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::openConeFrustumBottomTop(ValueT & conezb,ValueT & conezt,int & cint_cnt,const ValueT & x,const ValueT & y) const
```

AST · строки 799–840

```
802 Записывает в cint_cnt значение 0
803 Объявляет — const Vec3d p(double(x), double(y), mRayZ);
804 Объявляет — const Vec3d diff = p - mConeV;
806 Объявляет — const double ddotdiff = mConeD.dot(diff);
808 Объявляет — const double c1 = mGamma * diff.z() - mConeD.z() * ddotdiff;
809 Объявляет — const double c0 = ddotdiff * ddotdiff - mGamma * diff.lengthSqr();
811 Если (mC2 != 0.0f)
812   Объявляет — const double delta = c1*c1 - c0*mC2;
813   Если (delta >= 0.0f)
814     Объявляет — const double sqrt = math::Sqrt(delta);
815     Объявляет — const double t1 = mC2Inv*(-c1 + sqrt);
816     Если (validFrustumRange(t1, ddotdiff))
817       Операция — cint_cnt++
818       Записывает в conezb значение ValueT(mRayZ - t1)
820     Объявляет — const double t2 = mC2Inv*(-c1 - sqrt);
821     Если (validFrustumRange(t2, ddotdiff))
822       Операция — cint_cnt++
823       Если (cint_cnt == 2 && t1 > t2)
824         Записывает в conezt значение ValueT(mRayZ - t2)
825       Иначе
826         Записывает в conezt значение conezb
827         Записывает в conezb значение ValueT(mRayZ - t2)
831 Иначе
831   Если (c1 != 0.0f)
832     Объявляет — const double t = -c0/(2.0f*c1);
833     Если (validFrustumRange(t, ddotdiff))
834       Записывает в cint_cnt значение 1
835       Записывает в conezb значение ValueT(mRayZ - t)
```

<a id="sym-1874518"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::validFrustumRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 843 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::validFrustumRange(const double & t,const double & ddotdiff) const
```

AST · строки 843–848

```
845 Объявляет — const double h = ddotdiff - t * mConeD.z();
847 Возвращает mH1 <= h && h <= mH2
```

<a id="sym-1874519"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::circle1Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 851 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::circle1Bottom(const ValueT & x) const
```

Возвращает результат BaseT::circleBottom с аргументами mX1, mY1, mORad1, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–854

```
853 Возвращает BaseT::circleBottom(mX1, mY1, mORad1, x)
```

<a id="sym-1874520"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::circle1Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 857 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::circle1Top(const ValueT & x) const
```

Возвращает результат BaseT::circleTop с аргументами mX1, mY1, mORad1, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–860

```
859 Возвращает BaseT::circleTop(mX1, mY1, mORad1, x)
```

<a id="sym-1874521"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::circle2Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 863 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::circle2Bottom(const ValueT & x) const
```

Возвращает результат BaseT::circleBottom с аргументами mX2, mY2, mORad2, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает BaseT::circleBottom(mX2, mY2, mORad2, x)
```

<a id="sym-1874522"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::circle2Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 869 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::circle2Top(const ValueT & x) const
```

Возвращает результат BaseT::circleTop с аргументами mX2, mY2, mORad2, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–872

```
871 Возвращает BaseT::circleTop(mX2, mY2, mORad2, x)
```

<a id="sym-1874523"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::sphere1Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 875 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::sphere1Bottom(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereBottom с аргументами mX1, mY1, mZ1, mORad1, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 875–878

```
877 Возвращает BaseT::sphereBottom(mX1, mY1, mZ1, mORad1, x, y)
```

<a id="sym-1874524"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::sphere1Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 881 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::sphere1Top(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereTop с аргументами mX1, mY1, mZ1, mORad1, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–884

```
883 Возвращает BaseT::sphereTop(mX1, mY1, mZ1, mORad1, x, y)
```

<a id="sym-1874525"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::sphere2Bottom

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 887 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::sphere2Bottom(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereBottom с аргументами mX2, mY2, mZ2, mORad2, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–890

```
889 Возвращает BaseT::sphereBottom(mX2, mY2, mZ2, mORad2, x, y)
```

<a id="sym-1874526"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::sphere2Top

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 893 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::sphere2Top(const ValueT & x,const ValueT & y) const
```

Возвращает результат BaseT::sphereTop с аргументами mX2, mY2, mZ2, mORad2, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает BaseT::sphereTop(mX2, mY2, mZ2, mORad2, x, y)
```

<a id="sym-1874527"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 902 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TaperedCapsuleVoxelizer::initialize(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,const ScalarType & r1,const ScalarType & r2)
```

AST · строки 902–992

```
905 Объявляет — const ValueT vx = BaseT::voxelSize(), hw = BaseT::halfWidth();
909 Если (r2 <= r1)
910   Записывает в mPt1 значение Vec3T(pt1)/vx
911   Записывает в mPt2 значение Vec3T(pt2)/vx
912   Записывает в mRad1 значение ValueT(r1)/vx
913   Записывает в mRad2 значение ValueT(r2)/vx
914 Иначе
915   Записывает в mPt1 значение Vec3T(pt2)/vx
916   Записывает в mPt2 значение Vec3T(pt1)/vx
917   Записывает в mRad1 значение ValueT(r2)/vx
918   Записывает в mRad2 значение ValueT(r1)/vx
922 Записывает в mORad1 значение mRad1 + hw
923 Записывает в mORad2 значение mRad2 + hw
924 Записывает в mORad1Sqr значение mORad1 * mORad1
925 Записывает в mORad2Sqr значение mORad2 * mORad2
928 Если (mORad1 <= ScalarType(0))
929   Возвращает false
934 Если (mORad2 < ScalarType(0))
935   Объявляет — const ScalarType t = (r2 <= r1 ? r2/(r2 - r1) : r1/(r1 - r2));
937   Объявляет — const math::Vec3<ScalarType> pt_0 = r2 <= r1 ? pt1 : pt2;
938   Объявляет — const ScalarType r_0 = r2 <= r1 ? r1 : r2;
940   Объявляет — const math::Vec3<ScalarType> pt_mid = t*pt1 + (ScalarType(1)-t)*pt2;
941   Объявляет — const ScalarType r_mid = ScalarType(0);
943   Возвращает initialize(pt_0, pt_mid, r_0, r_mid)
946 Записывает в mV значение mPt2 - mPt1
947 Записывает в mVLenSqr значение mV.lengthSqr()
948 Записывает в mInvVLenSqr значение mVLenSqr != ValueT(0) ? ValueT(1)/mVLenSqr : ValueT(1)
950 Записывает в mX1 значение mPt1[0]
950 Записывает в mY1 значение mPt1[1]
950 Записывает в mZ1 значение mPt1[2]
951 Записывает в mX2 значение mPt2[0]
951 Записывает в mY2 значение mPt2[1]
951 Записывает в mZ2 значение mPt2[2]
953 Записывает в mXdiff значение mX2 - mX1
954 Записывает в mYdiff значение mY2 - mY1
955 Записывает в mZdiff значение mZ2 - mZ1
957 Записывает в mPt12d значение Vec2T(mX1, mY1)
958 Записывает в mPt22d значение Vec2T(mX2, mY2)
959 Записывает в mV2d значение mPt22d - mPt12d
961 Записывает в mXYNorm2 значение math::Pow2(mXdiff) + math::Pow2(mYdiff)
962 Записывает в mXYNorm значение math::Sqrt(mXYNorm2)
963 Записывает в mIXYNorm2 значение mXYNorm2 != ValueT(0) ? ValueT(1)/mXYNorm2 : ValueT(1)
966 Записывает в mRdiff значение mRad1 - mRad2
967 Записывает в mRdiff2 значение mRdiff * mRdiff
968 Записывает в mA2 значение mVLenSqr - mRdiff2
975 Объявляет — const double P = mV.length(), csc = P/mRdiff, // csc(alpha/2) sin = mRdiff/P;
978 Записывает в mGamma значение 1.0 - mRdiff2/(P*P)
979 Записывает в mH1 значение mORad2*(csc-sin)
980 Записывает в mH2 значение mORad1*(csc-sin)
982 Записывает в mConeD значение -((Vec3d)mV).unitSafe()
983 Записывает в mConeV значение (Vec3d)mPt1 - (double)mORad1 * csc * mConeD
985 Записывает в mRayZ значение math::Max(mZ1 + mORad1, mZ2 + mORad2) + 2.0
986 Записывает в mC2 значение math::Pow2(mConeD.z()) - mGamma
987 Записывает в mC2Inv значение mC2 != 0.0 ? 1.0/mC2 : 1.0
989 Записывает в BaseT::bottomTop значение taperedCapsuleBottomTop
991 Возвращает true
```

<a id="sym-1874528"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::TubeComplexVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1049 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::TubeComplexVoxelizer(const std::vector<Vec3T> & vertices,const std::vector<Vec2I> & segments,ScalarType radius,float voxelSize,float halfWidth,InterruptT * interrupter)
```

AST · строки 1049–1057

```
1051 Инициализирует — : mVox(voxelSize), mHw(halfWidth), mRad(radius) , mCoords(vertices), mCells(segments), mRadii(getEmptyVector()) , mInterrupter(interrupter)
1055 Вызывает initializeGrid()
1056 Вызывает initializePartitioner()
```

<a id="sym-1874529"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::TubeComplexVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1072 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::TubeComplexVoxelizer(const std::vector<Vec3T> & vertices,const std::vector<Vec2I> & segments,const std::vector<ScalarType> & radii,float voxelSize,float halfWidth,InterruptT * interrupter)
```

AST · строки 1072–1091

```
1075 Инициализирует — : mVox(voxelSize), mHw(halfWidth), mRad(0.0) , mCoords(vertices), mCells(segments), mRadii(radii) , mInterrupter(interrupter)
1079 Если (PerSegmentRadii)
1080   Если (mCells.size() != mRadii.size())
1081     Вызывает OPENVDB_THROW(RuntimeError, "TubeComplexVoxelizer needs the same number of segments and radii")
1083 Иначе
1084   Если (mCoords.size() != mRadii.size())
1085     Вызывает OPENVDB_THROW(RuntimeError, "TubeComplexVoxelizer needs the same number of coordinates and radii")
1089 Вызывает initializeGrid()
1090 Вызывает initializePartitioner()
```

<a id="sym-1874530"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::TubeComplexVoxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1093 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::TubeComplexVoxelizer(TubeComplexVoxelizer & other,tbb::split)
```

AST · строки 1093–1099

```
1094 Инициализирует — : mVox(other.mVox), mHw(other.mHw), mRad(other.mRad) , mCoords(other.mCoords), mCells(other.mCells), mRadii(other.mRadii) , mPtPartitioner(other.mPtPartitioner), mInterrupter(other.mInterrupter)
1098 Вызывает initializeGrid()
```

<a id="sym-1874531"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1103 · function

```
std::enable_if_t<PSR,void> openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::operator ()(const tbb::blocked_range<size_t> & rng)
```

AST · строки 1103–1112

```
1105 Если (!checkInterrupter())
1106   Завершает вызов без значения
1108 Если (mRadii.size() == 0)
1109   Вызывает constantRadiusVoxelize(rng)
1110 Иначе
1111   Вызывает perSegmentRadiusVoxelize(rng)
```

<a id="sym-1874532"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1116 · function

```
std::enable_if_t<!PSR,void> openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::operator ()(const tbb::blocked_range<size_t> & rng)
```

AST · строки 1116–1125

```
1118 Если (!checkInterrupter())
1119   Завершает вызов без значения
1121 Если (mRadii.size() == 0)
1122   Вызывает constantRadiusVoxelize(rng)
1123 Иначе
1124   Вызывает perVertexRadiusVoxelize(rng)
```

<a id="sym-1874533"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1127 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::join(TubeComplexVoxelizer & other)
```

AST · строки 1127–1134

```
1129 Объявляет — tools::CsgUnionOp<TreeT> op(other.mGrid->tree(), Steal());
1130 Объявляет — tree::DynamicNodeManager<TreeT> nodeManager(mGrid->tree());
1131 Вызывает nodeManager.foreachTopDown(op, true)
1133 Записывает в other.mGrid значение nullptr
```

<a id="sym-1874534"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::bucketSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1136 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::bucketSize() const
```

Возвращает результат mPtPartitioner->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1136–1136

```
1136 Возвращает mPtPartitioner->size()
```

<a id="sym-1874535"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::getGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1138 · function

```
GridPtr openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::getGrid() const
```

AST · строки 1138–1138

```
1138 Возвращает mGrid
```

<a id="sym-1874536"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::constantRadiusVoxelize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1155 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::constantRadiusVoxelize(const tbb::blocked_range<size_t> & rng)
```

AST · строки 1155–1166

```
1157 Объявляет — CapsuleVoxelizer<GridType, InterruptT> voxelizer(mGrid, false);
1159 Цикл — for (size_t i = rng.begin(); i < rng.end(); ++i)
1160   Цикл — for (auto it = mPtPartitioner->indices(i); it; ++it)
1161     Объявляет — const Index k = *it;
1162     Объявляет — const Vec2I& cell = mCells[k];
1163     Вызывает voxelizer(mCoords[cell[0]], mCoords[cell[1]], mRad)
```

<a id="sym-1874537"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::perSegmentRadiusVoxelize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1169 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::perSegmentRadiusVoxelize(const tbb::blocked_range<size_t> & rng)
```

AST · строки 1169–1180

```
1171 Объявляет — CapsuleVoxelizer<GridType, InterruptT> voxelizer(mGrid, false);
1173 Цикл — for (size_t i = rng.begin(); i < rng.end(); ++i)
1174   Цикл — for (auto it = mPtPartitioner->indices(i); it; ++it)
1175     Объявляет — const Index k = *it;
1176     Объявляет — const Vec2I& cell = mCells[k];
1177     Вызывает voxelizer(mCoords[cell[0]], mCoords[cell[1]], mRadii[k])
```

<a id="sym-1874538"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::perVertexRadiusVoxelize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1183 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::perVertexRadiusVoxelize(const tbb::blocked_range<size_t> & rng)
```

AST · строки 1183–1210

```
1185 Объявляет — TaperedCapsuleVoxelizer<GridType, InterruptT> tc_voxelizer(mGrid, false);
1187 Объявляет — CapsuleVoxelizer<GridType, InterruptT> c_voxelizer(mGrid, false);
1189 Цикл — for (size_t i = rng.begin(); i < rng.end(); ++i)
1190   Цикл — for (auto it = mPtPartitioner->indices(i); it; ++it)
1191     Объявляет — const Index k = *it;
1192     Объявляет — const Vec2I& cell = mCells[k];
1193     Объявляет — const Index32 &i = cell.x(), &j = cell.y();
1195     Объявляет — const Vec3T &pt1 = mCoords[i], &pt2 = mCoords[j];
1196     Объявляет — const ScalarType &r1 = mRadii[i], &r2 = mRadii[j];
1198     Если ((pt1 - pt2).lengthSqr() <= math::Pow2(r1-r2))
1199       Если (r1 >= r2)
1200         Вызывает c_voxelizer(pt1, pt1, r1)
1201       Иначе
1202         Вызывает c_voxelizer(pt2, pt2, r2)
1203     Иначе
1203       Если (math::Abs(r1-r2) < 0.001*mVox)
1204         Вызывает c_voxelizer(pt1, pt2, r1)
1205       Иначе
1206         Вызывает tc_voxelizer(pt1, pt2, r1, r2)
```

<a id="sym-1874539"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::computeCentroids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1213 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::computeCentroids(std::vector<Vec3T> & centroids)
```

AST · строки 1213–1230

```
1215 Объявляет — const Index n = Index(mCoords.size());
1217 Вызывает centroids.resize(mCells.size())
1219 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, centroids.size()), [&](const tbb::blocked_range<size_t>& r) { for (size_t i = r.begin(); i != r.end(); ++i) { const Vec2I &cell = mCells[i]; if (cell[0] >= n || cell[1] >= n) OPENVDB_THROW(ValueError, "out of bounds index"); centroids[i] = ScalarType(0.5) * (mCoords[cell[0]] + mCoords[cell[1]]); } })
```

<a id="sym-1874540"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::computeCentroids::__anon0a99cb620402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1220 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::computeCentroids::__anon0a99cb620402(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 1220–1229

```
1220 Захват лямбды — [&]
1221 Цикл — for (size_t i = r.begin(); i != r.end(); ++i)
1222   Объявляет — const Vec2I &cell = mCells[i];
1224   Если (cell[0] >= n || cell[1] >= n)
1225     Вызывает OPENVDB_THROW(ValueError, "out of bounds index")
1227   Записывает в centroids[i] значение ScalarType(0.5) * (mCoords[cell[0]] + mCoords[cell[1]])
```

<a id="sym-1874541"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::initializeGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1233 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::initializeGrid()
```

AST · строки 1233–1236

```
1235 Записывает в mGrid значение createLevelSet<GridType>(mVox, mHw)
```

<a id="sym-1874542"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::initializePartitioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1239 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::initializePartitioner()
```

AST · строки 1239–1248

```
1241 Объявляет — std::vector<Vec3T> centroids;
1242 Вызывает computeCentroids(centroids)
1244 Объявляет — lvlset::PointArray<Vec3T> points(centroids);
1246 Записывает в mPtPartitioner значение std::make_shared<PartitionerT>()
1247 Вызывает mPtPartitioner->construct(points, mGrid->transform())
```

<a id="sym-1874543"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::checkInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1251 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::checkInterrupter()
```

AST · строки 1251–1258

```
1253 Если (util::wasInterrupted(mInterrupter))
1254   Вызывает openvdb::thread::cancelGroupExecution()
1255   Возвращает false
1257 Возвращает true
```

<a id="sym-1874544"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::getEmptyVector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1261 · function

```
const std::vector<ScalarType> & openvdb::OPENVDB_VERSION_NAME::tools::lvlset::TubeComplexVoxelizer::getEmptyVector()
```

AST · строки 1261–1264

```
1262 Объявляет — static const std::vector<ScalarType> empty;
1263 Возвращает empty
```

<a id="sym-1874545"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTubeComplex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1293 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTubeComplex(const std::vector<math::Vec3<ScalarType>> & vertices,const std::vector<Vec2I> & segments,ScalarType radius,float voxelSize,float halfWidth,InterruptT * interrupter)
```

AST · строки 1293–1319

```
1297 Операция — static_assert(std::is_floating_point<ScalarType>::value);
1299 Операция — using GridPtr = typename GridType::Ptr;
1300 Операция — using ValueT = typename GridType::ValueType;
1302 Операция — using ComplexVoxelizer = typename lvlset::TubeComplexVoxelizer<GridType, ScalarType, InterruptT>;
1304 Операция — static_assert(std::is_floating_point<ValueT>::value, "createLevelSetTubeComplex must return a scalar grid");
1307 Если (voxelSize <= 0)
1307   Вызывает OPENVDB_THROW(ValueError, "voxel size must be positive")
1308 Если (halfWidth <= 0)
1308   Вызывает OPENVDB_THROW(ValueError, "half-width must be positive")
1310 Объявляет — ComplexVoxelizer op(vertices, segments, radius, voxelSize, halfWidth, interrupter);
1312 Объявляет — const tbb::blocked_range<size_t> segmentRange(0, op.bucketSize());
1313 Вызывает tbb::parallel_reduce(segmentRange, op)
1315 Объявляет — GridPtr tubegrid = op.getGrid();
1316 Вызывает tools::pruneLevelSet(tubegrid->tree())
1318 Возвращает tubegrid
```

<a id="sym-1874546"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTubeComplex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1325 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTubeComplex(const std::vector<math::Vec3<ScalarType>> & vertices,const std::vector<Vec2I> & segments,const std::vector<ScalarType> & radii,float voxelSize,float halfWidth,TubeRadiiPolicy radii_policy,InterruptT * interrupter)
```

AST · строки 1325–1391

```
1329 Операция — static_assert(std::is_floating_point<ScalarType>::value);
1331 Операция — using GridPtr = typename GridType::Ptr;
1332 Операция — using ValueT = typename GridType::ValueType;
1334 Операция — using CapsuleComplexVoxelizer = typename lvlset::TubeComplexVoxelizer<GridType, ScalarType, InterruptT, true>;
1335 Операция — using TaperedCapsuleComplexVoxelizer = typename lvlset::TubeComplexVoxelizer<GridType, ScalarType, InterruptT, false>;
1337 Операция — static_assert(std::is_floating_point<ValueT>::value, "createLevelSetTubeComplex must return a scalar grid");
1340 Если (voxelSize <= 0)
1340   Вызывает OPENVDB_THROW(ValueError, "voxel size must be positive")
1341 Если (halfWidth <= 0)
1341   Вызывает OPENVDB_THROW(ValueError, "half-width must be positive")
1343 Если (radii_policy == TUBE_AUTOMATIC)
1344   Если (vertices.size() != radii.size() && segments.size() != radii.size())
1345     Вызывает OPENVDB_THROW(ValueError, "createLevelSetTubeComplex requires equal number of vertices and radii, or segments and radii, with automatic radii policy.")
1349 Объявляет — TubeRadiiPolicy resolved_radii_policy = radii_policy == TUBE_AUTOMATIC ? (vertices.size() == radii.size() ? TUBE_VERTEX_RADII : TUBE_SEGMENT_RADII) : radii_policy;
1353 Объявляет — GridPtr tubegrid;
1355 Выбор ветви — switch(resolved_radii_policy)
1356   Ветка TUBE_VERTEX_RADII
1357     Если (vertices.size() != radii.size())
1358       Вызывает OPENVDB_THROW(ValueError, "createLevelSetTubeComplex requires equal number of vertices and radii with per-vertex radii policy.")
1361     Объявляет — TaperedCapsuleComplexVoxelizer op(vertices, segments, radii, voxelSize, halfWidth, interrupter);
1364     Объявляет — const tbb::blocked_range<size_t> segmentRange(0, op.bucketSize());
1365     Вызывает tbb::parallel_reduce(segmentRange, op)
1367     Записывает в tubegrid значение op.getGrid()
1368     Выходит из ближайшего цикла или switch — break;
1370   Ветка TUBE_SEGMENT_RADII
1371     Если (segments.size() != radii.size())
1372       Вызывает OPENVDB_THROW(ValueError, "createLevelSetTubeComplex requires equal number of segments and radii with per-segment radii policy.")
1375     Объявляет — CapsuleComplexVoxelizer op(vertices, segments, radii, voxelSize, halfWidth, interrupter);
1378     Объявляет — const tbb::blocked_range<size_t> segmentRange(0, op.bucketSize());
1379     Вызывает tbb::parallel_reduce(segmentRange, op)
1381     Записывает в tubegrid значение op.getGrid()
1382     Выходит из ближайшего цикла или switch — break;
1384   Ветка default
1385     Вызывает OPENVDB_THROW(ValueError, "Invalid tube radii policy.")
1388 Вызывает tools::pruneLevelSet(tubegrid->tree())
1390 Возвращает tubegrid
```

<a id="sym-1874547"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCapsule

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1398 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCapsule(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,ScalarType radius,float voxelSize,float halfWidth,InterruptT * interrupter,bool threaded)
```

AST · строки 1398–1421

```
1402 Операция — static_assert(std::is_floating_point<ScalarType>::value);
1404 Операция — using GridPtr = typename GridType::Ptr;
1405 Операция — using ValueT = typename GridType::ValueType;
1407 Операция — using CapsuleVoxelizer = typename lvlset::CapsuleVoxelizer<GridType, InterruptT>;
1409 Операция — static_assert(std::is_floating_point<ValueT>::value, "createLevelSetCapsule must return a scalar grid");
1412 Если (voxelSize <= 0)
1412   Вызывает OPENVDB_THROW(ValueError, "voxel size must be positive")
1413 Если (halfWidth <= 0)
1413   Вызывает OPENVDB_THROW(ValueError, "half-width must be positive")
1415 Объявляет — GridPtr grid = createLevelSet<GridType>(voxelSize, halfWidth);
1417 Объявляет — CapsuleVoxelizer voxelizer(grid, threaded, interrupter);
1418 Вызывает voxelizer(pt1, pt2, radius)
1420 Возвращает grid
```

<a id="sym-1874548"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCapsule

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1425 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCapsule(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,ScalarType radius,float voxelSize,float halfWidth,bool threaded)
```

AST · строки 1425–1430

```
1428 Возвращает createLevelSetCapsule<GridType, ScalarType, util::NullInterrupter>( pt1, pt2, radius, voxelSize, halfWidth, nullptr, threaded)
```

<a id="sym-1874549"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTaperedCapsule

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1437 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTaperedCapsule(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,ScalarType radius1,ScalarType radius2,float voxelSize,float halfWidth,InterruptT * interrupter,bool threaded)
```

AST · строки 1437–1477

```
1441 Операция — static_assert(std::is_floating_point<ScalarType>::value);
1443 Операция — using GridPtr = typename GridType::Ptr;
1444 Операция — using ValueT = typename GridType::ValueType;
1446 Операция — using CapsuleVoxelizer = typename lvlset::CapsuleVoxelizer<GridType, InterruptT>;
1447 Операция — using TaperedCapsuleVoxelizer = typename lvlset::TaperedCapsuleVoxelizer<GridType, InterruptT>;
1449 Операция — static_assert(std::is_floating_point<ValueT>::value, "createLevelSetTaperedCapsule must return a scalar grid");
1452 Если (voxelSize <= 0)
1452   Вызывает OPENVDB_THROW(ValueError, "voxel size must be positive")
1453 Если (halfWidth <= 0)
1453   Вызывает OPENVDB_THROW(ValueError, "half-width must be positive")
1455 Объявляет — GridPtr grid = createLevelSet<GridType>(voxelSize, halfWidth);
1457 Если ((pt1 - pt2).lengthSqr() <= math::Pow2(radius1 - radius2))
1459   Объявляет — CapsuleVoxelizer voxelizer(grid, threaded, interrupter);
1460   Если (radius1 >= radius2)
1461     Вызывает voxelizer(pt1, pt1, radius1)
1462   Иначе
1463     Вызывает voxelizer(pt2, pt2, radius2)
1465 Иначе
1465   Если (math::Abs(radius1 - radius2) < 0.001*voxelSize)
1467     Объявляет — CapsuleVoxelizer voxelizer(grid, threaded, interrupter);
1468     Вызывает voxelizer(pt1, pt2, radius1)
1470   Иначе
1472     Объявляет — TaperedCapsuleVoxelizer voxelizer(grid, threaded, interrupter);
1473     Вызывает voxelizer(pt1, pt2, radius1, radius2)
1476 Возвращает grid
```

<a id="sym-1874550"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTaperedCapsule

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/impl/LevelSetTubesImpl.h, строка 1481 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTaperedCapsule(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,ScalarType radius1,ScalarType radius2,float voxelSize,float halfWidth,bool threaded)
```

AST · строки 1481–1486

```
1484 Возвращает createLevelSetTaperedCapsule<GridType, ScalarType, util::NullInterrupter>( pt1, pt2, radius1, radius2, voxelSize, halfWidth, nullptr, threaded)
```

<a id="sym-1874551"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 73 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1874552"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 77 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const ValueType & offValue)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874742)

Комментарий исходника

```
@brief Constructor of an InternalNode with dense inactive tiles of the specified value.
@param offValue Background value used for inactive values
```

<a id="sym-1874553"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 83 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const Coord & origin,const ValueType & fillValue,bool active=false)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874743)

Комментарий исходника

```
@brief Constructs an InternalNode with dense tiles
@param origin    The location in index space of the fist tile value
@param fillValue Value assigned to all the tiles
@param active    State assigned to all the tiles
```

<a id="sym-1874554"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 85 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(PartialCreate,const Coord &,const ValueType & fillValue,bool active=false)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874744)

<a id="sym-1874555"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 90 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const InternalNode &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874747)

Комментарий исходника

```
@brief Deep copy constructor

@note This method is multi-threaded!
```

<a id="sym-1874556"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 96 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const InternalNode<OtherChildNodeType,Log2Dim> & other)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874748)

Комментарий исходника

```
@brief Value conversion copy constructor

@note This method is multi-threaded!
```

<a id="sym-1874557"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 102 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const InternalNode<OtherChildNodeType,Log2Dim> & other,const ValueType & background,TopologyCopy)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874751)

Комментарий исходника

```
@brief Topology copy constructor

@note This method is multi-threaded!
```

<a id="sym-1874558"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 109 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const InternalNode<OtherChildNodeType,Log2Dim> & other,const ValueType & offValue,const ValueType & onValue,TopologyCopy)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874754)

Комментарий исходника

```
@brief Topology copy constructor

@note This method is multi-threaded!
```

<a id="sym-1874559"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::~InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 112 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::~InternalNode()
```

[Разбор связанной реализации](symbols-1875.md#sym-1874755)

<a id="sym-1874560"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ChildIter::ChildIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 131 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ChildIter::ChildIter()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1874561"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ChildIter::ChildIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 132 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ChildIter::ChildIter(const MaskIterT & iter,NodeT * parent)
```

AST · строки 132–133

```
132 Инициализирует — : SparseIteratorBase< MaskIterT, ChildIter<NodeT, ChildT, MaskIterT, TagT>, NodeT, ChildT>(iter, parent)
133 Пустое тело функции.
```

<a id="sym-1874562"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ChildIter::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 135 · function

```
ChildT & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ChildIter::getItem(Index pos) const
```

Границы Ctags · строки 135–139

```
137 Вызывает OPENVDB_ASSERT(this->parent().isChildMaskOn(pos))
138 Возвращает *(this->parent().getChildNode(pos))
```

<a id="sym-1874563"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ChildIter::setItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 142 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ChildIter::setItem(Index pos,const ChildT & c) const
```

AST · строки 142–142

```
142 Вызывает this->parent().resetChildNode(pos, &c)
```

<a id="sym-1874564"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ValueIter::ValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 152 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ValueIter::ValueIter()
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1874565"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ValueIter::ValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 153 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ValueIter::ValueIter(const MaskIterT & iter,NodeT * parent)
```

AST · строки 153–154

```
153 Инициализирует — : SparseIteratorBase< MaskIterT, ValueIter<NodeT, ValueT, MaskIterT, TagT>, NodeT, ValueT>(iter, parent)
154 Пустое тело функции.
```

<a id="sym-1874566"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ValueIter::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 156 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ValueIter::getItem(Index pos) const
```

Границы Ctags · строки 156–156

```
156 Возвращает this->parent().mNodes[pos].getValue()
```

<a id="sym-1874567"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ValueIter::setItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 159 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ValueIter::setItem(Index pos,const ValueT & v) const
```

AST · строки 159–159

```
159 Вызывает this->parent().mNodes[pos].setValue(v)
```

<a id="sym-1874568"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ValueIter::modifyItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 163 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::ValueIter::modifyItem(Index pos,const ModifyOp & op) const
```

AST · строки 163–166

```
165 Вызывает op(this->parent().mNodes[pos].getValue())
```

<a id="sym-1874569"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DenseIter::DenseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 177 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DenseIter::DenseIter()
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-1874570"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DenseIter::DenseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 178 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DenseIter::DenseIter(const MaskDenseIterator & iter,NodeT * parent)
```

AST · строки 178–179

```
178 Инициализирует — : DenseIteratorBase<MaskDenseIterator, DenseIter, NodeT, ChildT, ValueT>(iter, parent)
179 Пустое тело функции.
```

<a id="sym-1874571"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DenseIter::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 181 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DenseIter::getItem(Index pos,ChildT * & child,NonConstValueT & value) const
```

AST · строки 181–190

```
183 Если (this->parent().isChildMaskOn(pos))
184   Записывает в child значение this->parent().getChildNode(pos)
185   Возвращает true
187 Записывает в child значение nullptr
188 Записывает в value значение this->parent().mNodes[pos].getValue()
189 Возвращает false
```

<a id="sym-1874572"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DenseIter::setItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 193 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DenseIter::setItem(Index pos,ChildT * child) const
```

AST · строки 193–196

```
195 Вызывает this->parent().resetChildNode(pos, child)
```

<a id="sym-1874573"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DenseIter::unsetItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 199 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DenseIter::unsetItem(Index pos,const ValueT & value) const
```

AST · строки 199–202

```
201 Вызывает this->parent().unsetChildNode(pos, value)
```

<a id="sym-1874574"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 221 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginChildOn() const
```

AST · строки 221–221

```
221 Возвращает ChildOnCIter(mChildMask.beginOn(), this)
```

<a id="sym-1874575"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 222 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginChildOff() const
```

AST · строки 222–222

```
222 Возвращает ChildOffCIter(mChildMask.beginOff(), this)
```

<a id="sym-1874576"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 223 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginChildAll() const
```

AST · строки 223–223

```
223 Возвращает ChildAllCIter(mChildMask.beginDense(), this)
```

<a id="sym-1874577"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 224 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildOn() const
```

Возвращает результат cbeginChildOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает cbeginChildOn()
```

<a id="sym-1874578"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 225 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildOff() const
```

Возвращает результат cbeginChildOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает cbeginChildOff()
```

<a id="sym-1874579"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 226 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildAll() const
```

Возвращает результат cbeginChildAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает cbeginChildAll()
```

<a id="sym-1874580"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 227 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildOn()
```

AST · строки 227–227

```
227 Возвращает ChildOnIter(mChildMask.beginOn(), this)
```

<a id="sym-1874581"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 228 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildOff()
```

AST · строки 228–228

```
228 Возвращает ChildOffIter(mChildMask.beginOff(), this)
```

<a id="sym-1874582"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 229 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginChildAll()
```

AST · строки 229–229

```
229 Возвращает ChildAllIter(mChildMask.beginDense(), this)
```

<a id="sym-1874583"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 231 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginValueOn() const
```

AST · строки 231–231

```
231 Возвращает ValueOnCIter(mValueMask.beginOn(), this)
```

<a id="sym-1874584"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 233 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginValueOff() const
```

AST · строки 233–233

```
233 Возвращает ValueOffCIter(mValueMask.beginOff(), this)
```

<a id="sym-1874585"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 234 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::cbeginValueAll() const
```

AST · строки 234–234

```
234 Возвращает ValueAllCIter(mChildMask.beginOff(), this)
```

<a id="sym-1874586"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 235 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueOn() const
```

Возвращает результат cbeginValueOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает cbeginValueOn()
```

<a id="sym-1874587"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 237 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueOff() const
```

Возвращает результат cbeginValueOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает cbeginValueOff()
```

<a id="sym-1874588"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 238 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueAll() const
```

Возвращает результат cbeginValueAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает cbeginValueAll()
```

<a id="sym-1874589"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 239 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueOn()
```

AST · строки 239–239

```
239 Возвращает ValueOnIter(mValueMask.beginOn(), this)
```

<a id="sym-1874590"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 241 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueOff()
```

AST · строки 241–241

```
241 Возвращает ValueOffIter(mValueMask.beginOff(), this)
```

<a id="sym-1874591"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 242 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::beginValueAll()
```

AST · строки 242–242

```
242 Возвращает ValueAllIter(mChildMask.beginOff(), this)
```

<a id="sym-1874592"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::dim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 247 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::dim()
```

AST · строки 247–247

```
247 Возвращает DIM
```

<a id="sym-1874593"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 250 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getLevel()
```

AST · строки 250–250

```
250 Возвращает LEVEL
```

<a id="sym-1874594"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodeLog2Dims

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 253 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodeLog2Dims(std::vector<Index> & dims)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874873)

Комментарий исходника

```
@brief Populated an std::vector with the dimension of all the
nodes in the branch starting with this node.
```

<a id="sym-1874595"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 257 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildDim()
```

AST · строки 257–257

```
257 Возвращает ChildNodeType::DIM
```

<a id="sym-1874596"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 260 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::coordToOffset(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874875)

Комментарий исходника

```
Return the linear table offset of the given global or local coordinates.
```

<a id="sym-1874597"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offsetToLocalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 263 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offsetToLocalCoord(Index n,Coord & xyz)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874874)

Комментарий исходника

```
@brief Return the local coordinates for a linear table offset,
where offset 0 has coordinates (0, 0, 0).
```

<a id="sym-1874598"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offsetToGlobalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 265 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offsetToGlobalCoord(Index n) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874876)

Комментарий исходника

```
Return the global coordinates for a linear table offset.
```

<a id="sym-1874599"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::origin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 268 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::origin() const
```

Границы Ctags · строки 268–268

```
268 Возвращает mOrigin
```

<a id="sym-1874600"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 270 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setOrigin(const Coord & origin)
```

Выполняет присваивание mOrigin из origin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 270–270

```
270 Записывает в mOrigin значение origin
```

<a id="sym-1874601"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::transientData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 273 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::transientData() const
```

AST · строки 273–273

```
273 Возвращает mTransientData
```

<a id="sym-1874602"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setTransientData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 275 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setTransientData(Index32 transientData)
```

Выполняет присваивание mTransientData из transientData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 275–275

```
275 Записывает в mTransientData значение transientData
```

<a id="sym-1874603"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 277 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::leafCount() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874756)

<a id="sym-1874604"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 278 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nonLeafCount() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874759)

<a id="sym-1874605"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 279 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nodeCount(std::vector<Index64> & vec) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874757)

<a id="sym-1874606"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 281 · prototype

```
OPENVDB_DEPRECATED_MESSAGE ("Use input type std::vector<Index64> for nodeCount.")void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nodeCount(std::vector<Index32> & vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1874607"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::childCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 282 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::childCount() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874760)

<a id="sym-1874608"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 283 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onVoxelCount() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874761)

<a id="sym-1874609"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 284 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offVoxelCount() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874762)

<a id="sym-1874610"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 285 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onLeafVoxelCount() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874763)

<a id="sym-1874611"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 286 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offLeafVoxelCount() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874764)

<a id="sym-1874612"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 287 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onTileCount() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874765)

<a id="sym-1874613"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 290 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::memUsage() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874766)

Комментарий исходника

```
Return the total amount of memory in bytes occupied by this node and its children.
```

<a id="sym-1874614"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 296 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels=true) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874767)

Комментарий исходника

```
@brief Expand the specified bounding box so that it includes the active tiles
of this internal node as well as all the active values in its child nodes.
If visitVoxels is false LeafNodes will be approximated as dense, i.e. with all
voxels active. Else the individual active voxels are visited to produce a tight bbox.
```

<a id="sym-1874615"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodeBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 300 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodeBoundingBox() const
```

Возвращает результат CoordBBox::createCube с аргументами mOrigin, DIM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает CoordBBox::createCube(mOrigin, DIM)
```

<a id="sym-1874616"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isEmpty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 303 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isEmpty() const
```

Возвращает результат mChildMask.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает mChildMask.isOff()
```

<a id="sym-1874617"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 310 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isConstant(ValueType & firstValue,bool & state,const ValueType & tolerance=zeroVal<ValueType> ()) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874795)

Комментарий исходника

```
Return @c true if all of this node's table entries have the same active state
and the same constant value to within the given tolerance,
and return that value in @a firstValue and the active state in @a state.

@note This method also returns @c false if this node contains any child nodes.
```

<a id="sym-1874618"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 327 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isConstant(ValueType & minValue,ValueType & maxValue,bool & state,const ValueType & tolerance=zeroVal<ValueType> ()) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874796)

Комментарий исходника

```
Return @c true if all of this node's tables entries have
the same active @a state and the range of its values satisfy
(@a maxValue - @a minValue) <= @a tolerance.

@param minValue  Is updated with the minimum of all values IF method
returns @c true. Else the value is undefined!
@param maxValue  Is updated with the maximum of all values IF method
returns @c true. Else the value is undefined!
@param state     Is updated with the state of all values IF method
returns @c true. Else the value is undefined!
@param tolerance The tolerance used to determine if values are
approximately constant.

@note This method also returns @c false if this node contains any child nodes.
```

<a id="sym-1874619"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isInactive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 331 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isInactive() const
```

AST · строки 331–331

```
331 Возвращает this->isChildMaskOff() && this->isValueMaskOff()
```

<a id="sym-1874620"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 334 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOn(const Coord & xyz) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874798)

Комментарий исходника

```
Return @c true if the voxel at the given coordinates is active.
```

<a id="sym-1874621"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 336 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOn(Index offset) const
```

AST · строки 336–336

```
336 Вызывает OPENVDB_ASSERT(offset < NUM_VALUES)
336 Возвращает mValueMask.isOn(offset)
```

<a id="sym-1874622"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 338 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOff(const Coord & xyz) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874799)

Комментарий исходника

```
Return @c true if the voxel at the given coordinates is inactive.
```

<a id="sym-1874623"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 340 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOff(Index offset) const
```

AST · строки 340–340

```
340 Вызывает OPENVDB_ASSERT(offset < NUM_VALUES)
340 Возвращает mValueMask.isOff(offset)
```

<a id="sym-1874624"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::hasActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 343 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::hasActiveTiles() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874797)

Комментарий исходника

```
Return @c true if this node or any of its child nodes have any active tiles.
```

<a id="sym-1874625"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 345 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValue(const Coord & xyz) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1874626"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 346 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeValue(const Coord & xyz,ValueType & value) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874805)

<a id="sym-1874627"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 350 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueLevel(const Coord & xyz) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874803)

Комментарий исходника

```
@brief Return the level of the tree (0 = leaf) at which the value
at the given coordinates resides.
```

<a id="sym-1874628"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getFirstValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 354 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getFirstValue() const
```

Комментарий исходника

```
@brief If the first entry in this node's table is a tile, return the tile's value.
Otherwise, return the result of calling getFirstValue() on the child.
```

<a id="sym-1874629"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getLastValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 357 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getLastValue() const
```

Комментарий исходника

```
@brief If the last entry in this node's table is a tile, return the tile's value.
Otherwise, return the result of calling getLastValue() on the child.
```

<a id="sym-1874630"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 360 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveState(const Coord & xyz,bool on)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874815)

Комментарий исходника

```
Set the active state of the voxel at the given coordinates but don't change its value.
```

<a id="sym-1874631"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 362 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnly(const Coord & xyz,const ValueType & value)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874813)

Комментарий исходника

```
Set the value of the voxel at the given coordinates but don't change its active state.
```

<a id="sym-1874632"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 364 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOn(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874808)

Комментарий исходника

```
Mark the voxel at the given coordinates as active but don't change its value.
```

<a id="sym-1874633"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 366 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOn(const Coord & xyz,const ValueType & value)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874811)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as active.
```

<a id="sym-1874634"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 368 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOff(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874807)

Комментарий исходника

```
Mark the voxel at the given coordinates as inactive but don't change its value.
```

<a id="sym-1874635"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 370 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOff(const Coord & xyz,const ValueType & value)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874809)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as inactive.
```

<a id="sym-1874636"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 375 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValue(const Coord & xyz,const ModifyOp & op)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874818)

Комментарий исходника

```
@brief Apply a functor to the value of the voxel at the given coordinates
and mark the voxel as active.
```

<a id="sym-1874637"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 378 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874820)

Комментарий исходника

```
Apply a functor to the voxel at the given coordinates.
```

<a id="sym-1874638"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 385 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueAndCache(const Coord & xyz,AccessorT &) const
```

Комментарий исходника

```
Return the value of the voxel at the given coordinates and, if necessary, update
the accessor with pointers to the nodes along the path from the root node to
the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1874639"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOnAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 392 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOnAndCache(const Coord & xyz,AccessorT &) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874800)

Комментарий исходника

```
Return @c true if the voxel at the given coordinates is active and, if necessary,
update the accessor with pointers to the nodes along the path from the root node
to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1874640"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 399 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueAndCache(const Coord & xyz,const ValueType & value,AccessorT &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874812)

Комментарий исходника

```
Change the value of the voxel at the given coordinates and mark it as active.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1874641"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnlyAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 406 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnlyAndCache(const Coord & xyz,const ValueType & value,AccessorT &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874814)

Комментарий исходника

```
Set the value of the voxel at the given coordinate but preserves its active state.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1874642"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 414 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndCache(const Coord & xyz,const ModifyOp & op,AccessorT &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874819)

Комментарий исходника

```
@brief Apply a functor to the value of the voxel at the given coordinates
and mark the voxel as active.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1874643"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 421 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndActiveStateAndCache(const Coord & xyz,const ModifyOp & op,AccessorT &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874821)

Комментарий исходника

```
Apply a functor to the voxel at the given coordinates.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1874644"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 428 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffAndCache(const Coord & xyz,const ValueType & value,AccessorT &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874810)

Комментарий исходника

```
Change the value of the voxel at the given coordinates and mark it as inactive.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1874645"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 435 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveStateAndCache(const Coord & xyz,bool on,AccessorT &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874816)

Комментарий исходника

```
Set the active state of the voxel at the given coordinates without changing its value.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1874646"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 443 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeValueAndCache(const Coord & xyz,ValueType & value,AccessorT &) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874806)

Комментарий исходника

```
Return, in @a value, the value of the voxel at the given coordinates and,
if necessary, update the accessor with pointers to the nodes along
the path from the root node to the node containing the voxel.
@return @c true if the voxel at the given coordinates is active
@note Used internally by ValueAccessor.
```

<a id="sym-1874647"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueLevelAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 452 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueLevelAndCache(const Coord & xyz,AccessorT &) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874804)

Комментарий исходника

```
@brief Return the level of the tree (0 = leaf) at which the value
at the given coordinates resides.

If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1874648"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValuesOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 455 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValuesOn()
```

[Разбор связанной реализации](symbols-1875.md#sym-1874817)

Комментарий исходника

```
Mark all values (both tiles and voxels) as active.
```

<a id="sym-1874649"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 460 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::writeTopology(std::ostream &,bool toHalf=false) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874826)

Комментарий исходника

```

I/O
```

<a id="sym-1874650"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 461 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readTopology(std::istream &,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874827)

<a id="sym-1874651"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 462 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::writeBuffers(std::ostream &,bool toHalf=false) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874870)

<a id="sym-1874652"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 463 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readBuffers(std::istream &,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874871)

<a id="sym-1874653"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 464 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readBuffers(std::istream &,const CoordBBox &,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874872)

<a id="sym-1874654"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 479 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueUnsafe(Index offset) const
```

Комментарий исходника

```
@brief Return the tile value at offset.
@note Use getValue(const Coord&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874655"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 483 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueUnsafe(Index offset,ValueType & value) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874831)

Комментарий исходника

```
@brief Return the tile value and active state at offset.
@note Use probeValue(const Coord&, ValueType&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874656"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 488 · prototype

```
ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildUnsafe(Index offset)
```

Комментарий исходника

```
@brief Return the child node at offset.
@note Use probeChild(const Coord&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874657"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getConstChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 492 · prototype

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getConstChildUnsafe(Index offset) const
```

Комментарий исходника

```
@brief Return the child node at offset.
@note Use probeConstChild(const Coord&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874658"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 496 · prototype

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildUnsafe(Index offset) const
```

Комментарий исходника

```
@brief Return the child node at offset.
@note Use probeChild(const Coord&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874659"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveStateUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 501 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveStateUnsafe(Index offset,bool on)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874835)

Комментарий исходника

```
@brief Set the tile active state at offset but don't change its value.
@note Use setActiveState(const Coord&, bool) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874660"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnlyUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 505 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnlyUnsafe(Index offset,const ValueType & value)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874836)

Комментарий исходника

```
@brief Set the tile value at offset but don't change its value.
@note Use setValueOnly(const Coord&, const ValueType&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874661"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 509 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnUnsafe(Index offset)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874837)

Комментарий исходника

```
@brief Mark the tile active at offset but don't change its value.
@note Use setValueOn(const Coord&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874662"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 513 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnUnsafe(Index offset,const ValueType & value)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874838)

Комментарий исходника

```
@brief Set the tile value at offset and mark the voxel as active.
@note Use setValueOn(const Coord&, const ValueType&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874663"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 517 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffUnsafe(Index offset)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874839)

Комментарий исходника

```
@brief Mark the tile inactive at offset but don't change its value.
@note Use setValueOff(const Coord&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874664"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 521 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffUnsafe(Index offset,const ValueType & value)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874840)

Комментарий исходника

```
@brief Set the tile value at offset and mark the voxel as inactive.
@note Use setValueOff(const Coord&, const ValueType&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874665"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueMaskUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 526 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueMaskUnsafe(const NodeMaskType & mask)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874841)

Комментарий исходника

```
@brief Set the active/inactive value mask.
@note Use setValueOn(const Coord&)/setValueOff(const Coord&) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874666"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 531 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setChildUnsafe(Index offset,ChildNodeType * child)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874842)

Комментарий исходника

```
@brief Replace a tile at offset with the given child node.
@note Use addChild(ChildNodeType*) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874667"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 535 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetChildUnsafe(Index offset,ChildNodeType * child)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874843)

Комментарий исходника

```
@brief Replace a child node at offset with the given child node.
@note Use addChild(ChildNodeType*) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874668"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 539 · prototype

```
ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealChildUnsafe(Index offset,const ValueType & value,bool active)
```

Комментарий исходника

```
@brief Replace a child node at offset with the given value and active state.
@note Use addChild(ChildNodeType*) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874669"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::deleteChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 543 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::deleteChildUnsafe(Index offset,const ValueType & value,bool active)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874845)

Комментарий исходника

```
@brief Delete a child node at offset and replace with the given value and active state.
@note Use addTile(Index, const ValueType&, bool) for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874670"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::negate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 550 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::negate()
```

[Разбор связанной реализации](symbols-1875.md#sym-1874846)

Комментарий исходника

```
Change the sign of all the values represented in this node and its child nodes.
```

<a id="sym-1874671"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 560 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::fill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874823)

Комментарий исходника

```
@brief Set all voxels within a given axis-aligned box to a constant value.
@param bbox    inclusive coordinates of opposite corners of an axis-aligned box
@param value   the value to which to set voxels within the box
@param active  if true, mark voxels within the box as active,
otherwise mark them as inactive
@note This operation generates a sparse, but not always optimally sparse,
representation of the filled box. Follow fill operations with a prune()
operation for optimal sparseness.
```

<a id="sym-1874672"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 569 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::denseFill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874824)

Комментарий исходника

```
@brief Set all voxels within a given axis-aligned box to a constant value
and ensure that those voxels are all represented at the leaf level.
@param bbox    inclusive coordinates of opposite corners of an axis-aligned box.
@param value   the value to which to set voxels within the box.
@param active  if true, mark voxels within the box as active,
otherwise mark them as inactive.
@sa voxelizeActiveTiles()
```

<a id="sym-1874673"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::voxelizeActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 574 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::voxelizeActiveTiles(bool threaded=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874849)

Комментарий исходника

```
@brief Densify active tiles, i.e., replace them with leaf-level active voxels.
@param threaded if true, this operation is multi-threaded (over the internal nodes).
@sa denseFill()
```

<a id="sym-1874674"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 584 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::copyToDense(const CoordBBox & bbox,DenseT & dense) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874825)

Комментарий исходника

```
@brief Copy into a dense grid the values of the voxels that lie within
a given bounding box.
@param bbox   inclusive bounding box of the voxels to be copied into the dense grid
@param dense  dense grid with a stride in @e z of one (see tools::Dense
in tools/Dense.h for the required API)
@note @a bbox is assumed to be identical to or contained in the coordinate domains
of both the dense grid and this node, i.e., no bounds checking is performed.
```

<a id="sym-1874675"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 589 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::merge(InternalNode & other,const ValueType & background,const ValueType & otherBackground)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874850)

Комментарий исходника

```
@brief Efficiently merge another tree into this tree using one of several schemes.
@warning This operation cannibalizes the other tree.
```

<a id="sym-1874676"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 593 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::merge(const ValueType & tileValue,bool tileActive)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874851)

Комментарий исходника

```
@brief Merge, using one of several schemes, this node (and its descendants)
with a tile of the same dimensions and the given value and active state.
```

<a id="sym-1874677"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 608 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyUnion(const InternalNode<OtherChildNodeType,Log2Dim> & other,const bool preserveTiles=false)
```

Комментарий исходника

```
@brief Union this branch's set of active values with the other branch's
active values.  The value type of the other branch can be different.
@details The resulting state of a value is active if the corresponding value
was already active OR if it is active in the other tree.  Also, a resulting
value maps to a voxel if the corresponding value already mapped to a voxel
OR if it is a voxel in the other tree.  Thus, a resulting value can only
map to a tile if the corresponding value already mapped to a tile
AND if it is a tile value in other tree.

Specifically, active tiles and voxels in this branch are not changed, and
tiles or voxels that were inactive in this branch but active in the other branch
are marked as active in this branch but left with their original values.
```

<a id="sym-1874678"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 624 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyIntersection(const InternalNode<OtherChildNodeType,Log2Dim> & other,const ValueType & background)
```

Комментарий исходника

```
@brief Intersects this tree's set of active values with the active values
of the other tree, whose @c ValueType may be different.
@details The resulting state of a value is active only if the corresponding
value was already active AND if it is active in the other tree. Also, a
resulting value maps to a voxel if the corresponding value
already mapped to an active voxel in either of the two grids
and it maps to an active tile or voxel in the other grid.

@note This operation can delete branches in this grid if they
overlap with inactive tiles in the other grid. Likewise active
voxels can be turned into inactive voxels resulting in leaf
nodes with no active values. Thus, it is recommended to
subsequently call prune.
```

<a id="sym-1874679"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 639 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyDifference(const InternalNode<OtherChildNodeType,Log2Dim> & other,const ValueType & background)
```

Комментарий исходника

```
@brief Difference this node's set of active values with the active values
of the other node, whose @c ValueType may be different. So a
resulting voxel will be active only if the original voxel is
active in this node and inactive in the other node.

@details The last dummy argument is required to match the signature
for InternalNode::topologyDifference.

@note This operation modifies only active states, not
values. Also note that this operation can result in all voxels
being inactive so consider subsequently calling prune.
```

<a id="sym-1874680"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 643 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine(InternalNode & other,CombineOp &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874865)

<a id="sym-1874681"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 645 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine(const ValueType & value,bool valueIsActive,CombineOp &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874866)

<a id="sym-1874682"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 648 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2(const InternalNode & other0,const OtherNodeType & other1,CombineOp &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874867)

<a id="sym-1874683"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 650 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2(const ValueType & value,const OtherNodeType & other,bool valIsActive,CombineOp &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874868)

<a id="sym-1874684"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 652 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2(const InternalNode & other,const OtherValueType &,bool valIsActive,CombineOp &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874869)

<a id="sym-1874685"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 655 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::clip(const CoordBBox &,const ValueType & background)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874822)

Комментарий исходника

```
Set all voxels that lie outside the given axis-aligned box to the background.
```

<a id="sym-1874686"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 660 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::prune(const ValueType & tolerance=zeroVal<ValueType> ())
```

[Разбор связанной реализации](symbols-1875.md#sym-1874768)

Комментарий исходника

```
@brief Reduce the memory footprint of this tree by replacing with tiles
any nodes whose values are all the same (optionally to within a tolerance)
and have the same active state.
```

<a id="sym-1874687"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 664 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addLeaf(LeafNodeType * leaf)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874787)

Комментарий исходника

```
@brief Add the specified leaf to this node, possibly creating a child branch
in the process.  If the leaf node already exists, replace it.
```

<a id="sym-1874688"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 669 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addLeafAndCache(LeafNodeType * leaf,AccessorT &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874788)

Комментарий исходника

```
@brief Same as addLeaf() except, if necessary, update the accessor with pointers
to the nodes along the path from the root node to the node containing the coordinate.
```

<a id="sym-1874689"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 680 · prototype

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealNode(const Coord & xyz,const ValueType & value,bool state)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874769)

Комментарий исходника

```
@brief Return a pointer to the node of type @c NodeT that contains voxel (x, y, z)
and replace it with a tile of the specified value and state.
If no such node exists, leave the tree unchanged and return @c nullptr.

@note The caller takes ownership of the node and is responsible for deleting it.

@warning Since this method potentially removes nodes and branches of the tree,
it is important to clear the caches of all ValueAccessors associated with this tree.
```

<a id="sym-1874690"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 688 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addChild(ChildNodeType * child)
```

Комментарий исходника

```
@brief Add the given child node at this level deducing the offset from it's origin.
If a child node with this offset already exists, delete the old node and add the
new node in its place (i.e. ownership of the new child node is transferred to
this InternalNode)
@return @c true if inserting the child has been successful, otherwise the caller
retains ownership of the node and is responsible for deleting it.
```

<a id="sym-1874691"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 692 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTile(Index level,const Coord & xyz,const ValueType & value,bool state)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874791)

Комментарий исходника

```
@brief Add a tile at the specified tree level that contains voxel (x, y, z),
possibly creating a parent branch or deleting a child branch in the process.
```

<a id="sym-1874692"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 695 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTile(Index offset,const ValueType & value,bool state)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874790)

Комментарий исходника

```
@brief Delete any existing child branch at the specified offset and add a tile.
```

<a id="sym-1874693"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTileAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 700 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTileAndCache(Index level,const Coord & xyz,const ValueType &,bool state,AccessorT &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874792)

Комментарий исходника

```
@brief Same as addTile() except, if necessary, update the accessor with pointers
to the nodes along the path from the root node to the node containing (x, y, z).
```

<a id="sym-1874694"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 705 · prototype

```
NodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeNode(const Coord & xyz)
```

Комментарий исходника

```
@{
@brief Return a pointer to the node that contains voxel (x, y, z).
If no such node exists, return nullptr.
```

<a id="sym-1874695"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 706 · prototype

```
const NodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstNode(const Coord & xyz) const
```

Комментарий исходника

```
@{
@brief Return a pointer to the node that contains voxel (x, y, z).
If no such node exists, return nullptr.
```

<a id="sym-1874696"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 707 · function

```
const NodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeNode(const Coord & xyz) const
```

AST · строки 707–707

```
707 Возвращает this->probeConstNode<NodeType>(xyz)
```

<a id="sym-1874697"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 713 · prototype

```
ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild(const Coord & xyz)
```

Комментарий исходника

```
@{
@brief Return a pointer to the child node that contains voxel (x, y, z).
If no such node exists, return nullptr.
```

<a id="sym-1874698"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 714 · prototype

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChild(const Coord & xyz) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 715](symbols-1875.md#sym-1874699) · [строка 723](symbols-1875.md#sym-1874702)

<a id="sym-1874699"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 715 · function

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild(const Coord & xyz) const
```

Возвращает результат this->probeConstChild с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–715

```
715 Возвращает this->probeConstChild(xyz)
```

<a id="sym-1874700"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 721 · prototype

```
ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild(const Coord & xyz,ValueType & value,bool & active)
```

Комментарий исходника

```
@{
@brief Return a pointer to the child node that contains voxel (x, y, z).
If no such node exists, return nullptr.
```

<a id="sym-1874701"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 722 · prototype

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChild(const Coord & xyz,ValueType & value,bool & active) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 715](symbols-1875.md#sym-1874699) · [строка 723](symbols-1875.md#sym-1874702)

<a id="sym-1874702"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 723 · function

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild(const Coord & xyz,ValueType & value,bool & active) const
```

Возвращает результат this->probeConstChild с аргументами xyz, value, active. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–723

```
723 Возвращает this->probeConstChild(xyz, value, active)
```

<a id="sym-1874703"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 731 · prototype

```
ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe(Index offset)
```

Комментарий исходника

```
@{
@brief Return a pointer to the child node for a specific offset.
If no such node exists, return nullptr.
@warning This method should only be used by experts seeking low-level optimizations.
@note Out-of-bounds memory access attempts will wrap around using modulo indexing.
```

<a id="sym-1874704"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 732 · prototype

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChildUnsafe(Index offset) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 733](symbols-1875.md#sym-1874705) · [строка 743](symbols-1875.md#sym-1874708) · [строка 1401](symbols-1875.md#sym-1874775) · [строка 1417](symbols-1875.md#sym-1874777)

<a id="sym-1874705"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 733 · function

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe(Index offset) const
```

Возвращает результат this->probeConstChildUnsafe с аргументами offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–733

```
733 Возвращает this->probeConstChildUnsafe(offset)
```

<a id="sym-1874706"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 741 · prototype

```
ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe(Index offset,ValueType & value,bool & active)
```

Комментарий исходника

```
@{
@brief Return a pointer to the child node for a specific offset.
If no such node exists, return nullptr.
@warning This method should only be used by experts seeking low-level optimizations.
@note Out-of-bounds memory access attempts will wrap around using modulo indexing.
```

<a id="sym-1874707"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 742 · prototype

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChildUnsafe(Index offset,ValueType & value,bool & active) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 733](symbols-1875.md#sym-1874705) · [строка 743](symbols-1875.md#sym-1874708) · [строка 1401](symbols-1875.md#sym-1874775) · [строка 1417](symbols-1875.md#sym-1874777)

<a id="sym-1874708"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 743 · function

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe(Index offset,ValueType & value,bool & active) const
```

Возвращает результат this->probeConstChildUnsafe с аргументами offset, value, active. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–743

```
743 Возвращает this->probeConstChildUnsafe(offset, value, active)
```

<a id="sym-1874709"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 750 · prototype

```
NodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeNodeAndCache(const Coord & xyz,AccessorT &)
```

Комментарий исходника

```
@{
@brief Same as probeNode() except, if necessary, update the accessor with pointers
to the nodes along the path from the root node to the node containing (x, y, z).
```

<a id="sym-1874710"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 752 · prototype

```
const NodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstNodeAndCache(const Coord & xyz,AccessorT &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1874711"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 758 · prototype

```
LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeaf(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874782)

Комментарий исходника

```
@{
@brief Return a pointer to the leaf node that contains voxel (x, y, z).
If no such node exists, return @c nullptr.
```

<a id="sym-1874712"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 759 · prototype

```
const LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstLeaf(const Coord & xyz) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1874713"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 760 · prototype

```
const LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeaf(const Coord & xyz) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1874714"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 767 · prototype

```
LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeafAndCache(const Coord & xyz,AccessorT & acc)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874783)

Комментарий исходника

```
@{
@brief Same as probeLeaf() except, if necessary, update the accessor with pointers
to the nodes along the path from the root node to the node containing (x, y, z).
```

<a id="sym-1874715"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 769 · prototype

```
const LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstLeafAndCache(const Coord & xyz,AccessorT & acc) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1486](symbols-1875.md#sym-1874784)

<a id="sym-1874716"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 771 · prototype

```
const LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeafAndCache(const Coord & xyz,AccessorT & acc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1874717"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 780 · prototype

```
LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::touchLeaf(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874793)

Комментарий исходника

```
@brief Return the leaf node that contains voxel (x, y, z).
If no such node exists, create one, but preserve the values and
active states of all voxels.

@details Use this method to preallocate a static tree topology
over which to safely perform multithreaded processing.
```

<a id="sym-1874718"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::touchLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 785 · prototype

```
LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::touchLeafAndCache(const Coord & xyz,AccessorT &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874794)

Комментарий исходника

```
@brief Same as touchLeaf() except, if necessary, update the accessor with pointers
to the nodes along the path from the root node to the node containing the coordinate.
```

<a id="sym-1874719"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 811 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodes(ArrayT & array)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874877)

Комментарий исходника

```
@{
@brief Adds all nodes of a certain type to a container with the following API:
@code
struct ArrayT {
using value_type = ...;// defines the type of nodes to be added to the array
void push_back(value_type nodePtr);// method that add nodes to the array
};
@endcode
@details An example of a wrapper around a c-style array is:
@code
struct MyArray {
using value_type = LeafType*;
value_type* ptr;
MyArray(value_type* array) : ptr(array) {}
void push_back(value_type leaf) { *ptr++ = leaf; }
};
@endcode
@details An example that constructs a list of pointer to all leaf nodes is:
@code
std::vector<const LeafNodeType*> array;//most std contains have the required API
array.reserve(tree.leafCount());//this is a fast preallocation.
tree.getNodes(array);
@endcode
```

<a id="sym-1874720"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 813 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodes(ArrayT & array) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874878)

<a id="sym-1874721"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 840 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealNodes(ArrayT & array,const ValueType & value,bool state)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874879)

Комментарий исходника

```
@brief Steals all nodes of a certain type from the tree and
adds them to a container with the following API:
@code
struct ArrayT {
using value_type = ...;// defines the type of nodes to be added to the array
void push_back(value_type nodePtr);// method that add nodes to the array
};
@endcode
@details An example of a wrapper around a c-style array is:
@code
struct MyArray {
using value_type = LeafType*;
value_type* ptr;
MyArray(value_type* array) : ptr(array) {}
void push_back(value_type leaf) { *ptr++ = leaf; }
};
@endcode
@details An example that constructs a list of pointer to all leaf nodes is:
@code
std::vector<const LeafNodeType*> array;//most std contains have the required API
array.reserve(tree.leafCount());//this is a fast preallocation.
tree.stealNodes(array);
@endcode
```

<a id="sym-1874722"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 844 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetBackground(const ValueType & oldBackground,const ValueType & newBackground)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874880)

Комментарий исходника

```
@brief Change inactive tiles or voxels with value oldBackground to newBackground
or -oldBackground to -newBackground. Active values are unchanged.
```

<a id="sym-1874723"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 849 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::hasSameTopology(const InternalNode<OtherChildNodeType,OtherLog2Dim> * other) const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874881)

Комментарий исходника

```
@brief Return @c true if the given tree branch has the same node and active value
topology as this tree branch (but possibly a different @c ValueType).
```

<a id="sym-1874724"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 866 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueMaskOn(Index n) const
```

Возвращает результат mValueMask.isOn с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 866–866

```
866 Возвращает mValueMask.isOn(n)
```

<a id="sym-1874725"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 867 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueMaskOn() const
```

Возвращает результат mValueMask.isOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–867

```
867 Возвращает mValueMask.isOn()
```

<a id="sym-1874726"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 868 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueMaskOff(Index n) const
```

Возвращает результат mValueMask.isOff с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 868–868

```
868 Возвращает mValueMask.isOff(n)
```

<a id="sym-1874727"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 869 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueMaskOff() const
```

Возвращает результат mValueMask.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–869

```
869 Возвращает mValueMask.isOff()
```

<a id="sym-1874728"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isChildMaskOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 870 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isChildMaskOn(Index n) const
```

Возвращает результат mChildMask.isOn с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–870

```
870 Возвращает mChildMask.isOn(n)
```

<a id="sym-1874729"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isChildMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 871 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isChildMaskOff(Index n) const
```

Возвращает результат mChildMask.isOff с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–871

```
871 Возвращает mChildMask.isOff(n)
```

<a id="sym-1874730"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isChildMaskOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 872 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isChildMaskOff() const
```

Возвращает результат mChildMask.isOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 872–872

```
872 Возвращает mChildMask.isOff()
```

<a id="sym-1874731"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 873 · function

```
const NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueMask() const
```

Границы Ctags · строки 873–873

```
873 Возвращает mValueMask
```

<a id="sym-1874732"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 874 · function

```
const NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildMask() const
```

Границы Ctags · строки 874–874

```
874 Возвращает mChildMask
```

<a id="sym-1874733"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueOffMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 875 · function

```
NodeMaskType openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueOffMask() const
```

AST · строки 875–881

```
877 Объявляет — NodeMaskType mask = mValueMask;
878 Обновляет mask операцией |= с mChildMask
879 Вызывает mask.toggle()
880 Возвращает mask
```

<a id="sym-1874734"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getTable

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 882 · function

```
const UnionType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getTable() const
```

AST · строки 882–882

```
882 Возвращает mNodes
```

<a id="sym-1874735"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 887 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueMask(Index n,bool on)
```

AST · строки 887–887

```
887 Вызывает mValueMask.set(n, mChildMask.isOn(n) ? false : on)
```

<a id="sym-1874736"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::makeChildNodeEmpty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 890 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::makeChildNodeEmpty(Index n,const ValueType & value)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874885)

<a id="sym-1874737"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 891 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setChildNode(Index i,ChildNodeType * child)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874883)

<a id="sym-1874738"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 892 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetChildNode(Index i,ChildNodeType * child)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874882)

<a id="sym-1874739"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::unsetChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 893 · prototype

```
ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::unsetChildNode(Index i,const ValueType & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1874740"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 899 · prototype

```
ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildNode(Index n)
```

Комментарий исходника

```
@{
@brief Returns a pointer to the child node at the linear offset n.
@warning This protected method assumes that a child node exists at
the specified linear offset!
```

<a id="sym-1874741"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 900 · prototype

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildNode(Index n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1874742"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 946 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const ValueType & background)
```

AST · строки 946–949

```
948 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
948   Вызывает mNodes[i].setValue(background)
```

<a id="sym-1874743"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 954 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const Coord & origin,const ValueType & val,bool active)
```

AST · строки 954–961

```
954 Инициализирует — : mOrigin(origin[0] & ~(DIM - 1), // zero out the low-order bits origin[1] & ~(DIM - 1), origin[2] & ~(DIM - 1))
959 Если (active)
959   Вызывает mValueMask.setOn()
960 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
960   Вызывает mNodes[i].setValue(val)
```

<a id="sym-1874744"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 968 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(PartialCreate,const Coord & origin,const ValueType & val,bool active)
```

AST · строки 968–974

```
970 Инициализирует — : mOrigin(origin[0] & ~(DIM-1), origin[1] & ~(DIM-1), origin[2] & ~(DIM-1))
972 Если (active)
972   Вызывает mValueMask.setOn()
973 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
973   Вызывает mNodes[i].setValue(val)
```

<a id="sym-1874745"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DeepCopy::DeepCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 980 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DeepCopy::DeepCopy(const OtherInternalNode * source,InternalNode * target)
```

AST · строки 980–983

```
980 Инициализирует — : s(source), t(target)
981 Вызывает tbb::parallel_for(tbb::blocked_range<Index>(0, NUM_VALUES), *this)
```

<a id="sym-1874746"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DeepCopy::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 984 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::DeepCopy::operator ()(const tbb::blocked_range<Index> & r) const
```

AST · строки 984–992

```
985 Цикл — for (Index i = r.begin(), end=r.end(); i!=end; ++i)
986   Если (s->mChildMask.isOff(i))
987     Вызывает t->mNodes[i].setValue(ValueType(s->mNodes[i].getValue()))
988   Иначе
989     Вызывает t->mNodes[i].setChild(new ChildNodeType(*(s->mNodes[i].getChild())))
```

<a id="sym-1874747"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 999 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const InternalNode & other)
```

AST · строки 999–1006

```
1000 Инициализирует — : mChildMask(other.mChildMask) , mValueMask(other.mValueMask) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
1005 Объявляет — DeepCopy<InternalNode<ChildT, Log2Dim> > tmp(&other, this);
```

<a id="sym-1874748"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1013 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const InternalNode<OtherChildNodeType,Log2Dim> & other)
```

AST · строки 1013–1020

```
1014 Инициализирует — : mChildMask(other.mChildMask) , mValueMask(other.mValueMask) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
1019 Объявляет — DeepCopy<InternalNode<OtherChildNodeType, Log2Dim> > tmp(&other, this);
```

<a id="sym-1874749"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyCopy1::TopologyCopy1

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1026 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyCopy1::TopologyCopy1(const OtherInternalNode * source,InternalNode * target,const ValueType & background)
```

AST · строки 1026–1030

```
1027 Инициализирует — : s(source), t(target), b(background)
1028 Вызывает tbb::parallel_for(tbb::blocked_range<Index>(0, NUM_VALUES), *this)
```

<a id="sym-1874750"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyCopy1::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1031 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyCopy1::operator ()(const tbb::blocked_range<Index> & r) const
```

AST · строки 1031–1040

```
1032 Цикл — for (Index i = r.begin(), end=r.end(); i!=end; ++i)
1033   Если (s->isChildMaskOn(i))
1034     Вызывает t->mNodes[i].setChild(new ChildNodeType(*(s->mNodes[i].getChild()), b, TopologyCopy()))
1036   Иначе
1037     Вызывает t->mNodes[i].setValue(b)
```

<a id="sym-1874751"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1049 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const InternalNode<OtherChildNodeType,Log2Dim> & other,const ValueType & background,TopologyCopy)
```

AST · строки 1049–1057

```
1051 Инициализирует — : mChildMask(other.mChildMask) , mValueMask(other.mValueMask) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
1056 Объявляет — TopologyCopy1<InternalNode<OtherChildNodeType, Log2Dim> > tmp(&other, this, background);
```

<a id="sym-1874752"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyCopy2::TopologyCopy2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1063 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyCopy2::TopologyCopy2(const OtherInternalNode * source,InternalNode * target,const ValueType & offValue,const ValueType & onValue)
```

AST · строки 1063–1067

```
1065 Инициализирует — : s(source), t(target), offV(offValue), onV(onValue)
1066 Вызывает tbb::parallel_for(tbb::blocked_range<Index>(0, NUM_VALUES), *this)
```

<a id="sym-1874753"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyCopy2::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1068 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyCopy2::operator ()(const tbb::blocked_range<Index> & r) const
```

AST · строки 1068–1077

```
1069 Цикл — for (Index i = r.begin(), end=r.end(); i!=end; ++i)
1070   Если (s->isChildMaskOn(i))
1071     Вызывает t->mNodes[i].setChild(new ChildNodeType(*(s->mNodes[i].getChild()), offV, onV, TopologyCopy()))
1073   Иначе
1074     Вызывает t->mNodes[i].setValue(s->isValueMaskOn(i) ? onV : offV)
```

<a id="sym-1874754"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1086 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::InternalNode(const InternalNode<OtherChildNodeType,Log2Dim> & other,const ValueType & offValue,const ValueType & onValue,TopologyCopy)
```

AST · строки 1086–1095

```
1089 Инициализирует — : mChildMask(other.mChildMask) , mValueMask(other.mValueMask) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
1094 Объявляет — TopologyCopy2<InternalNode<OtherChildNodeType, Log2Dim> > tmp(&other, this, offValue, onValue);
```

<a id="sym-1874755"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::~InternalNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1100 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::~InternalNode()
```

AST · строки 1100–1105

```
1102 Цикл — for (ChildOnIter iter = this->beginChildOn(); iter; ++iter)
1103   Операция — delete mNodes[iter.pos()].getChild()
```

<a id="sym-1874756"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1113 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::leafCount() const
```

AST · строки 1113–1121

```
1115 Если (ChildNodeType::getLevel() == 0)
1115   Возвращает mChildMask.countOn()
1116 Объявляет — Index64 sum = 0;
1117 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); iter; ++iter)
1118   Обновляет sum операцией += с iter->leafCount()
1120 Возвращает sum
```

<a id="sym-1874757"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1125 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nodeCount(std::vector<Index64> & vec) const
```

AST · строки 1125–1133

```
1127 Вызывает OPENVDB_ASSERT(vec.size() > ChildNodeType::LEVEL)
1128 Объявляет — const auto count = mChildMask.countOn();
1129 Если (ChildNodeType::LEVEL > 0 && count > 0)
1130   Цикл — for (auto iter = this->cbeginChildOn(); iter; ++iter)
1130     Вызывает iter->nodeCount(vec)
1132 Обновляет vec[ChildNodeType::LEVEL] операцией += с count
```

<a id="sym-1874758"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1137 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nodeCount(std::vector<Index32> & vec) const
```

AST с фрагментами · строки 1137–1149

```
1139 Вызывает OPENVDB_ASSERT(vec.size() > ChildNodeType::LEVEL)
1140 Объявляет — const auto count = mChildMask.countOn();
1141 Если (ChildNodeType::LEVEL > 0 && count > 0)
1142   Цикл — for (auto iter = this->cbeginChildOn(); iter; ++iter)
1143     Объявляет — OPENVDB_NO_DEPRECATION_WARNING_BEGIN iter->nodeCount(vec);
1145     Операция — OPENVDB_NO_DEPRECATION_WARNING_END
1148 Обновляет vec[ChildNodeType::LEVEL] операцией += с count
```

<a id="sym-1874759"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1154 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::nonLeafCount() const
```

AST · строки 1154–1162

```
1156 Объявляет — Index64 sum = 1;
1157 Если (ChildNodeType::getLevel() == 0)
1157   Возвращает sum
1158 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); iter; ++iter)
1159   Обновляет sum операцией += с iter->nonLeafCount()
1161 Возвращает sum
```

<a id="sym-1874760"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::childCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1167 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::childCount() const
```

AST · строки 1167–1170

```
1169 Возвращает this->getChildMask().countOn()
```

<a id="sym-1874761"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1175 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onVoxelCount() const
```

AST · строки 1175–1182

```
1177 Объявляет — Index64 sum = ChildT::NUM_VOXELS * mValueMask.countOn();
1178 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); iter; ++iter)
1179   Обновляет sum операцией += с iter->onVoxelCount()
1181 Возвращает sum
```

<a id="sym-1874762"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1187 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offVoxelCount() const
```

AST · строки 1187–1194

```
1189 Объявляет — Index64 sum = ChildT::NUM_VOXELS * (NUM_VALUES-mValueMask.countOn()-mChildMask.countOn());
1190 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); iter; ++iter)
1191   Обновляет sum операцией += с iter->offVoxelCount()
1193 Возвращает sum
```

<a id="sym-1874763"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1199 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onLeafVoxelCount() const
```

AST · строки 1199–1206

```
1201 Объявляет — Index64 sum = 0;
1202 Цикл — for (ChildOnCIter iter = this->beginChildOn(); iter; ++iter)
1203   Обновляет sum операцией += с mNodes[iter.pos()].getChild()->onLeafVoxelCount()
1205 Возвращает sum
```

<a id="sym-1874764"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1211 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offLeafVoxelCount() const
```

AST · строки 1211–1218

```
1213 Объявляет — Index64 sum = 0;
1214 Цикл — for (ChildOnCIter iter = this->beginChildOn(); iter; ++iter)
1215   Обновляет sum операцией += с mNodes[iter.pos()].getChild()->offLeafVoxelCount()
1217 Возвращает sum
```

<a id="sym-1874765"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1222 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::onTileCount() const
```

AST · строки 1222–1229

```
1224 Объявляет — Index64 sum = mValueMask.countOn();
1225 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); LEVEL>1 && iter; ++iter)
1226   Обновляет sum операцией += с iter->onTileCount()
1228 Возвращает sum
```

<a id="sym-1874766"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1233 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::memUsage() const
```

AST · строки 1233–1241

```
1235 Объявляет — Index64 sum = NUM_VALUES * sizeof(UnionType) + mChildMask.memUsage() + mValueMask.memUsage() + sizeof(mOrigin);
1237 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); iter; ++iter)
1238   Обновляет sum операцией += с iter->memUsage()
1240 Возвращает sum
```

<a id="sym-1874767"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1246 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels) const
```

AST · строки 1246–1256

```
1248 Если (bbox.isInside(this->getNodeBoundingBox()))
1248   Завершает вызов без значения
1250 Цикл — for (ValueOnCIter i = this->cbeginValueOn(); i; ++i)
1251   Вызывает bbox.expand(i.getCoord(), ChildT::DIM)
1253 Цикл — for (ChildOnCIter i = this->cbeginChildOn(); i; ++i)
1254   Вызывает i->evalActiveBoundingBox(bbox, visitVoxels)
```

<a id="sym-1874768"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1264 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::prune(const ValueType & tolerance)
```

AST · строки 1264–1279

```
1266 Объявляет — bool state = false;
1267 Объявляет — ValueType value = zeroVal<ValueType>();
1268 Цикл — for (ChildOnIter iter = this->beginChildOn(); iter; ++iter)
1269   Объявляет — const Index i = iter.pos();
1270   Объявляет — ChildT* child = mNodes[i].getChild();
1271   Вызывает child->prune(tolerance)
1272   Если (child->isConstant(value, state, tolerance))
1273     Операция — delete child
1274     Вызывает mChildMask.setOff(i)
1275     Вызывает mValueMask.set(i, state)
1276     Вызывает mNodes[i].setValue(value)
```

<a id="sym-1874769"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1288 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealNode(const Coord & xyz,const ValueType & value,bool state)
```

AST с фрагментами · строки 1288–1305

```
1290 Если ((NodeT::LEVEL == ChildT::LEVEL && !(std::is_same<NodeT, ChildT>::value)) || NodeT::LEVEL > ChildT::LEVEL)
1291   Возвращает nullptr
1292 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN const Index n = this->coordToOffset(xyz);
1294 Если (mChildMask.isOff(n))
1294   Возвращает nullptr
1295 Объявляет — ChildT* child = mNodes[n].getChild();
1296 Если (std::is_same<NodeT, ChildT>::value)
1297   Вызывает mChildMask.setOff(n)
1298   Вызывает mValueMask.set(n, state)
1299   Вызывает mNodes[n].setValue(value)
1301 Возвращает (std::is_same<NodeT, ChildT>::value) ? reinterpret_cast<NodeT*>(child) : child->template stealNode<NodeT>(xyz, value, state)
1304 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1874770"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1314 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeNode(const Coord & xyz)
```

AST с фрагментами · строки 1314–1326

```
1316 Если ((NodeT::LEVEL == ChildT::LEVEL && !(std::is_same<NodeT, ChildT>::value)) || NodeT::LEVEL > ChildT::LEVEL)
1317   Возвращает nullptr
1318 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN const Index n = this->coordToOffset(xyz);
1320 Если (mChildMask.isOff(n))
1320   Возвращает nullptr
1321 Объявляет — ChildT* child = mNodes[n].getChild();
1322 Возвращает (std::is_same<NodeT, ChildT>::value) ? reinterpret_cast<NodeT*>(child) : child->template probeNode<NodeT>(xyz)
1325 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1874771"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1332 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeNodeAndCache(const Coord & xyz,AccessorT & acc)
```

AST с фрагментами · строки 1332–1345

```
1334 Если ((NodeT::LEVEL == ChildT::LEVEL && !(std::is_same<NodeT, ChildT>::value)) || NodeT::LEVEL > ChildT::LEVEL)
1335   Возвращает nullptr
1336 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN const Index n = this->coordToOffset(xyz);
1338 Если (mChildMask.isOff(n))
1338   Возвращает nullptr
1339 Объявляет — ChildT* child = mNodes[n].getChild();
1340 Вызывает acc.insert(xyz, child)
1341 Возвращает (std::is_same<NodeT, ChildT>::value) ? reinterpret_cast<NodeT*>(child) : child->template probeNodeAndCache<NodeT>(xyz, acc)
1344 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1874772"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1351 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstNode(const Coord & xyz) const
```

AST с фрагментами · строки 1351–1363

```
1353 Если ((NodeT::LEVEL == ChildT::LEVEL && !(std::is_same<NodeT, ChildT>::value)) || NodeT::LEVEL > ChildT::LEVEL)
1354   Возвращает nullptr
1355 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN const Index n = this->coordToOffset(xyz);
1357 Если (mChildMask.isOff(n))
1357   Возвращает nullptr
1358 Объявляет — const ChildT* child = mNodes[n].getChild();
1359 Возвращает (std::is_same<NodeT, ChildT>::value) ? reinterpret_cast<const NodeT*>(child) : child->template probeConstNode<NodeT>(xyz)
1362 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1874773"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1369 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstNodeAndCache(const Coord & xyz,AccessorT & acc) const
```

AST с фрагментами · строки 1369–1382

```
1371 Если ((NodeT::LEVEL == ChildT::LEVEL && !(std::is_same<NodeT, ChildT>::value)) || NodeT::LEVEL > ChildT::LEVEL)
1372   Возвращает nullptr
1373 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN const Index n = this->coordToOffset(xyz);
1375 Если (mChildMask.isOff(n))
1375   Возвращает nullptr
1376 Объявляет — const ChildT* child = mNodes[n].getChild();
1377 Вызывает acc.insert(xyz, child)
1378 Возвращает (std::is_same<NodeT, ChildT>::value) ? reinterpret_cast<const NodeT*>(child) : child->template probeConstNodeAndCache<NodeT>(xyz, acc)
1381 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1874774"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1390 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild(const Coord & xyz)
```

AST · строки 1390–1394

```
1392 Объявляет — const Index n = this->coordToOffset(xyz);
1393 Возвращает this->probeChildUnsafe(n)
```

<a id="sym-1874775"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1398 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChild(const Coord & xyz) const
```

AST · строки 1398–1402

```
1400 Объявляет — const Index n = this->coordToOffset(xyz);
1401 Возвращает this->probeConstChildUnsafe(n)
```

<a id="sym-1874776"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1406 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChild(const Coord & xyz,ValueType & value,bool & active)
```

AST · строки 1406–1410

```
1408 Объявляет — const Index n = this->coordToOffset(xyz);
1409 Возвращает this->probeChildUnsafe(n, value, active)
```

<a id="sym-1874777"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1414 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChild(const Coord & xyz,ValueType & value,bool & active) const
```

AST · строки 1414–1418

```
1416 Объявляет — const Index n = this->coordToOffset(xyz);
1417 Возвращает this->probeConstChildUnsafe(n, value, active)
```

<a id="sym-1874778"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1422 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe(Index offset)
```

AST · строки 1422–1427

```
1424 Вызывает OPENVDB_ASSERT(offset < NUM_VALUES)
1425 Если (mChildMask.isOn(offset))
1425   Возвращает mNodes[offset].getChild()
1426 Возвращает nullptr
```

<a id="sym-1874779"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1431 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChildUnsafe(Index offset) const
```

AST · строки 1431–1436

```
1433 Вызывает OPENVDB_ASSERT(offset < NUM_VALUES)
1434 Если (mChildMask.isOn(offset))
1434   Возвращает mNodes[offset].getChild()
1435 Возвращает nullptr
```

<a id="sym-1874780"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1440 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeChildUnsafe(Index offset,ValueType & value,bool & active)
```

AST · строки 1440–1447

```
1442 Вызывает OPENVDB_ASSERT(offset < NUM_VALUES)
1443 Если (mChildMask.isOn(offset))
1443   Возвращает mNodes[offset].getChild()
1444 Записывает в value значение mNodes[offset].getValue()
1445 Записывает в active значение mValueMask.isOn(offset)
1446 Возвращает nullptr
```

<a id="sym-1874781"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1451 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstChildUnsafe(Index offset,ValueType & value,bool & active) const
```

AST · строки 1451–1458

```
1453 Вызывает OPENVDB_ASSERT(offset < NUM_VALUES)
1454 Если (mChildMask.isOn(offset))
1454   Возвращает mNodes[offset].getChild()
1455 Записывает в value значение mNodes[offset].getValue()
1456 Записывает в active значение mValueMask.isOn(offset)
1457 Возвращает nullptr
```

<a id="sym-1874782"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1466 · function

```
ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeaf(const Coord & xyz)
```

AST · строки 1466–1469

```
1468 Возвращает this->template probeNode<LeafNodeType>(xyz)
```

<a id="sym-1874783"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1475 · function

```
ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeafAndCache(const Coord & xyz,AccessorT & acc)
```

AST · строки 1475–1478

```
1477 Возвращает this->template probeNodeAndCache<LeafNodeType>(xyz, acc)
```

<a id="sym-1874784"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1484 · function

```
const typename ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeLeafAndCache(const Coord & xyz,AccessorT & acc) const
```

Возвращает результат this->probeConstLeafAndCache с аргументами xyz, acc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1484–1487

```
1486 Возвращает this->probeConstLeafAndCache(xyz, acc)
```

<a id="sym-1874785"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1492 · function

```
const typename ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstLeaf(const Coord & xyz) const
```

AST · строки 1492–1495

```
1494 Возвращает this->template probeConstNode<LeafNodeType>(xyz)
```

<a id="sym-1874786"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1501 · function

```
const typename ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeConstLeafAndCache(const Coord & xyz,AccessorT & acc) const
```

AST · строки 1501–1504

```
1503 Возвращает this->template probeConstNodeAndCache<LeafNodeType>(xyz, acc)
```

<a id="sym-1874787"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1512 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addLeaf(LeafNodeType * leaf)
```

AST · строки 1512–1535

```
1514 Вызывает OPENVDB_ASSERT(leaf != nullptr)
1515 Объявляет — const Coord& xyz = leaf->origin();
1516 Объявляет — const Index n = this->coordToOffset(xyz);
1517 Объявляет — ChildT* child = nullptr;
1518 Если (mChildMask.isOff(n))
1519   Если (ChildT::LEVEL>0)
1520     Записывает в child значение new ChildT(xyz, mNodes[n].getValue(), mValueMask.isOn(n))
1521   Иначе
1522     Записывает в child значение reinterpret_cast<ChildT*>(leaf)
1524   Вызывает this->setChildNode(n, child)
1525 Иначе
1526   Если (ChildT::LEVEL>0)
1527     Записывает в child значение mNodes[n].getChild()
1528   Иначе
1529     Операция — delete mNodes[n].getChild()
1530     Записывает в child значение reinterpret_cast<ChildT*>(leaf)
1531     Вызывает mNodes[n].setChild(child)
1534 Вызывает child->addLeaf(leaf)
```

<a id="sym-1874788"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1541 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addLeafAndCache(LeafNodeType * leaf,AccessorT & acc)
```

AST · строки 1541–1566

```
1543 Вызывает OPENVDB_ASSERT(leaf != nullptr)
1544 Объявляет — const Coord& xyz = leaf->origin();
1545 Объявляет — const Index n = this->coordToOffset(xyz);
1546 Объявляет — ChildT* child = nullptr;
1547 Если (mChildMask.isOff(n))
1548   Если (ChildT::LEVEL>0)
1549     Записывает в child значение new ChildT(xyz, mNodes[n].getValue(), mValueMask.isOn(n))
1550     Вызывает acc.insert(xyz, child)
1551   Иначе
1552     Записывает в child значение reinterpret_cast<ChildT*>(leaf)
1554   Вызывает this->setChildNode(n, child)
1555 Иначе
1556   Если (ChildT::LEVEL>0)
1557     Записывает в child значение mNodes[n].getChild()
1558     Вызывает acc.insert(xyz, child)
1559   Иначе
1560     Операция — delete mNodes[n].getChild()
1561     Записывает в child значение reinterpret_cast<ChildT*>(leaf)
1562     Вызывает mNodes[n].setChild(child)
1565 Вызывает child->addLeafAndCache(leaf, acc)
```

<a id="sym-1874789"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1574 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addChild(ChildT * child)
```

AST · строки 1574–1585

```
1576 Вызывает OPENVDB_ASSERT(child)
1577 Объявляет — const Coord& xyz = child->origin();
1579 Если (Coord((xyz & ~(DIM-1))) != this->origin())
1579   Возвращает false
1581 Объявляет — const Index n = this->coordToOffset(xyz);
1583 Вызывает this->resetChildNode(n, child)
1584 Возвращает true
```

<a id="sym-1874790"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1590 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTile(Index n,const ValueType & value,bool state)
```

AST · строки 1590–1595

```
1592 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
1593 Вызывает this->makeChildNodeEmpty(n, value)
1594 Вызывает mValueMask.set(n, state)
```

<a id="sym-1874791"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1600 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTile(Index level,const Coord & xyz,const ValueType & value,bool state)
```

AST · строки 1600–1626

```
1603 Если (LEVEL >= level)
1604   Объявляет — const Index n = this->coordToOffset(xyz);
1605   Если (mChildMask.isOff(n))
1606     Если (LEVEL > level)
1607       Объявляет — ChildT* child = new ChildT(xyz, mNodes[n].getValue(), mValueMask.isOn(n));
1608       Вызывает this->setChildNode(n, child)
1609       Вызывает child->addTile(level, xyz, value, state)
1610     Иначе
1611       Вызывает mValueMask.set(n, state)
1612       Вызывает mNodes[n].setValue(value)
1614   Иначе
1615     Объявляет — ChildT* child = mNodes[n].getChild();
1616     Если (LEVEL > level)
1617       Вызывает child->addTile(level, xyz, value, state)
1618     Иначе
1619       Операция — delete child
1620       Вызывает mChildMask.setOff(n)
1621       Вызывает mValueMask.set(n, state)
1622       Вызывает mNodes[n].setValue(value)
```

<a id="sym-1874792"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTileAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1632 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::addTileAndCache(Index level,const Coord & xyz,const ValueType & value,bool state,AccessorT & acc)
```

AST · строки 1632–1660

```
1635 Если (LEVEL >= level)
1636   Объявляет — const Index n = this->coordToOffset(xyz);
1637   Если (mChildMask.isOff(n))
1638     Если (LEVEL > level)
1639       Объявляет — ChildT* child = new ChildT(xyz, mNodes[n].getValue(), mValueMask.isOn(n));
1640       Вызывает this->setChildNode(n, child)
1641       Вызывает acc.insert(xyz, child)
1642       Вызывает child->addTileAndCache(level, xyz, value, state, acc)
1643     Иначе
1644       Вызывает mValueMask.set(n, state)
1645       Вызывает mNodes[n].setValue(value)
1647   Иначе
1648     Объявляет — ChildT* child = mNodes[n].getChild();
1649     Если (LEVEL > level)
1650       Вызывает acc.insert(xyz, child)
1651       Вызывает child->addTileAndCache(level, xyz, value, state, acc)
1652     Иначе
1653       Операция — delete child
1654       Вызывает mChildMask.setOff(n)
1655       Вызывает mValueMask.set(n, state)
1656       Вызывает mNodes[n].setValue(value)
```

<a id="sym-1874793"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1668 · function

```
ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::touchLeaf(const Coord & xyz)
```

AST · строки 1668–1679

```
1670 Объявляет — const Index n = this->coordToOffset(xyz);
1671 Объявляет — ChildT* child = nullptr;
1672 Если (mChildMask.isOff(n))
1673   Записывает в child значение new ChildT(xyz, mNodes[n].getValue(), mValueMask.isOn(n))
1674   Вызывает this->setChildNode(n, child)
1675 Иначе
1676   Записывает в child значение mNodes[n].getChild()
1678 Возвращает child->touchLeaf(xyz)
```

<a id="sym-1874794"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::touchLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1685 · function

```
ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::touchLeafAndCache(const Coord & xyz,AccessorT & acc)
```

AST · строки 1685–1693

```
1687 Объявляет — const Index n = this->coordToOffset(xyz);
1688 Если (mChildMask.isOff(n))
1689   Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), mValueMask.isOn(n)))
1691 Вызывает acc.insert(xyz, mNodes[n].getChild())
1692 Возвращает mNodes[n].getChild()->touchLeafAndCache(xyz, acc)
```

<a id="sym-1874795"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1701 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isConstant(ValueType & firstValue,bool & state,const ValueType & tolerance) const
```

AST · строки 1701–1713

```
1704 Если (!mChildMask.isOff() || !mValueMask.isConstant(state))
1704   Возвращает false
1706 Записывает в firstValue значение mNodes[0].getValue()
1707 Цикл — for (Index i = 1; i < NUM_VALUES; ++i)
1708   Если (!math::isApproxEqual(mNodes[i].getValue(), firstValue, tolerance))
1709     Возвращает false
1712 Возвращает true
```

<a id="sym-1874796"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1721 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isConstant(ValueType & minValue,ValueType & maxValue,bool & state,const ValueType & tolerance) const
```

AST · строки 1721–1740

```
1727 Если (!mChildMask.isOff() || !mValueMask.isConstant(state))
1727   Возвращает false
1728 Записывает в minValue значение maxValue = mNodes[0].getValue()
1729 Цикл — for (Index i = 1; i < NUM_VALUES; ++i)
1730   Объявляет — const ValueType& v = mNodes[i].getValue();
1731   Если (v < minValue)
1732     Если ((maxValue - v) > tolerance)
1732       Возвращает false
1733     Записывает в minValue значение v
1734   Иначе
1734     Если (v > maxValue)
1735       Если ((v - minValue) > tolerance)
1735         Возвращает false
1736       Записывает в maxValue значение v
1739 Возвращает true
```

<a id="sym-1874797"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::hasActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1748 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::hasActiveTiles() const
```

AST с фрагментами · строки 1748–1758

```
1750 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN const bool anyActiveTiles = !mValueMask.isOff();
1752 Если (LEVEL==1 || anyActiveTiles)
1752   Возвращает anyActiveTiles
1753 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); iter; ++iter)
1754   Если (iter->hasActiveTiles())
1754     Возвращает true
1756 Возвращает false
1757 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1874798"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1763 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOn(const Coord & xyz) const
```

AST · строки 1763–1768

```
1765 Объявляет — const Index n = this->coordToOffset(xyz);
1766 Возвращает this->isChildMaskOff(n) ? this->isValueMaskOn(n) : mNodes[n].getChild()->isValueOn(xyz)
```

<a id="sym-1874799"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1772 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOff(const Coord & xyz) const
```

AST · строки 1772–1777

```
1774 Объявляет — const Index n = this->coordToOffset(xyz);
1775 Возвращает this->isChildMaskOff(n) ? this->isValueMaskOn(n) : mNodes[n].getChild()->isValueOff(xyz)
```

<a id="sym-1874800"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOnAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1782 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::isValueOnAndCache(const Coord & xyz,AccessorT & acc) const
```

AST · строки 1782–1788

```
1784 Объявляет — const Index n = this->coordToOffset(xyz);
1785 Если (this->isChildMaskOff(n))
1785   Возвращает this->isValueMaskOn(n)
1786 Вызывает acc.insert(xyz, mNodes[n].getChild())
1787 Возвращает mNodes[n].getChild()->isValueOnAndCache(xyz, acc)
```

<a id="sym-1874801"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1793 · function

```
const typename ChildT::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValue(const Coord & xyz) const
```

AST · строки 1793–1798

```
1795 Объявляет — const Index n = this->coordToOffset(xyz);
1796 Возвращает this->isChildMaskOff(n) ? mNodes[n].getValue() : mNodes[n].getChild()->getValue(xyz)
```

<a id="sym-1874802"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1803 · function

```
const typename ChildT::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueAndCache(const Coord & xyz,AccessorT & acc) const
```

AST · строки 1803–1811

```
1805 Объявляет — const Index n = this->coordToOffset(xyz);
1806 Если (this->isChildMaskOn(n))
1807   Вызывает acc.insert(xyz, mNodes[n].getChild())
1808   Возвращает mNodes[n].getChild()->getValueAndCache(xyz, acc)
1810 Возвращает mNodes[n].getValue()
```

<a id="sym-1874803"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1816 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueLevel(const Coord & xyz) const
```

AST · строки 1816–1820

```
1818 Объявляет — const Index n = this->coordToOffset(xyz);
1819 Возвращает this->isChildMaskOff(n) ? LEVEL : mNodes[n].getChild()->getValueLevel(xyz)
```

<a id="sym-1874804"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueLevelAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1825 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueLevelAndCache(const Coord & xyz,AccessorT & acc) const
```

AST · строки 1825–1833

```
1827 Объявляет — const Index n = this->coordToOffset(xyz);
1828 Если (this->isChildMaskOn(n))
1829   Вызывает acc.insert(xyz, mNodes[n].getChild())
1830   Возвращает mNodes[n].getChild()->getValueLevelAndCache(xyz, acc)
1832 Возвращает LEVEL
```

<a id="sym-1874805"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1838 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeValue(const Coord & xyz,ValueType & value) const
```

AST · строки 1838–1846

```
1840 Объявляет — const Index n = this->coordToOffset(xyz);
1841 Если (this->isChildMaskOff(n))
1842   Записывает в value значение mNodes[n].getValue()
1843   Возвращает this->isValueMaskOn(n)
1845 Возвращает mNodes[n].getChild()->probeValue(xyz, value)
```

<a id="sym-1874806"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1851 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::probeValueAndCache(const Coord & xyz,ValueType & value,AccessorT & acc) const
```

AST · строки 1851–1861

```
1854 Объявляет — const Index n = this->coordToOffset(xyz);
1855 Если (this->isChildMaskOn(n))
1856   Вызывает acc.insert(xyz, mNodes[n].getChild())
1857   Возвращает mNodes[n].getChild()->probeValueAndCache(xyz, value, acc)
1859 Записывает в value значение mNodes[n].getValue()
1860 Возвращает this->isValueMaskOn(n)
```

<a id="sym-1874807"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1866 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOff(const Coord & xyz)
```

AST · строки 1866–1877

```
1868 Объявляет — const Index n = this->coordToOffset(xyz);
1869 Объявляет — bool hasChild = this->isChildMaskOn(n);
1870 Если (!hasChild && this->isValueMaskOn(n))
1873   Записывает в hasChild значение true
1874   Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), /*active=*/true))
1876 Если (hasChild)
1876   Вызывает mNodes[n].getChild()->setValueOff(xyz)
```

<a id="sym-1874808"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1882 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOn(const Coord & xyz)
```

AST · строки 1882–1893

```
1884 Объявляет — const Index n = this->coordToOffset(xyz);
1885 Объявляет — bool hasChild = this->isChildMaskOn(n);
1886 Если (!hasChild && !this->isValueMaskOn(n))
1889   Записывает в hasChild значение true
1890   Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), /*active=*/false))
1892 Если (hasChild)
1892   Вызывает mNodes[n].getChild()->setValueOn(xyz)
```

<a id="sym-1874809"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1898 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOff(const Coord & xyz,const ValueType & value)
```

AST · строки 1898–1913

```
1900 Объявляет — const Index n = InternalNode::coordToOffset(xyz);
1901 Объявляет — bool hasChild = this->isChildMaskOn(n);
1902 Если (!hasChild)
1903   Объявляет — const bool active = this->isValueMaskOn(n);
1904   Если (active || !math::isExactlyEqual(mNodes[n].getValue(), value))
1908     Записывает в hasChild значение true
1909     Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), active))
1912 Если (hasChild)
1912   Вызывает mNodes[n].getChild()->setValueOff(xyz, value)
```

<a id="sym-1874810"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1918 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffAndCache(const Coord & xyz,const ValueType & value,AccessorT & acc)
```

AST · строки 1918–1938

```
1921 Объявляет — const Index n = InternalNode::coordToOffset(xyz);
1922 Объявляет — bool hasChild = this->isChildMaskOn(n);
1923 Если (!hasChild)
1924   Объявляет — const bool active = this->isValueMaskOn(n);
1925   Если (active || !math::isExactlyEqual(mNodes[n].getValue(), value))
1929     Записывает в hasChild значение true
1930     Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), active))
1933 Если (hasChild)
1934   Объявляет — ChildT* child = mNodes[n].getChild();
1935   Вызывает acc.insert(xyz, child)
1936   Вызывает child->setValueOffAndCache(xyz, value, acc)
```

<a id="sym-1874811"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1943 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOn(const Coord & xyz,const ValueType & value)
```

AST · строки 1943–1958

```
1945 Объявляет — const Index n = this->coordToOffset(xyz);
1946 Объявляет — bool hasChild = this->isChildMaskOn(n);
1947 Если (!hasChild)
1948   Объявляет — const bool active = this->isValueMaskOn(n);
1949   Если (!active || !math::isExactlyEqual(mNodes[n].getValue(), value))
1953     Записывает в hasChild значение true
1954     Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), active))
1957 Если (hasChild)
1957   Вызывает mNodes[n].getChild()->setValueOn(xyz, value)
```

<a id="sym-1874812"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1963 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueAndCache(const Coord & xyz,const ValueType & value,AccessorT & acc)
```

AST · строки 1963–1982

```
1966 Объявляет — const Index n = this->coordToOffset(xyz);
1967 Объявляет — bool hasChild = this->isChildMaskOn(n);
1968 Если (!hasChild)
1969   Объявляет — const bool active = this->isValueMaskOn(n);
1970   Если (!active || !math::isExactlyEqual(mNodes[n].getValue(), value))
1974     Записывает в hasChild значение true
1975     Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), active))
1978 Если (hasChild)
1979   Вызывает acc.insert(xyz, mNodes[n].getChild())
1980   Вызывает mNodes[n].getChild()->setValueAndCache(xyz, value, acc)
```

<a id="sym-1874813"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 1987 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnly(const Coord & xyz,const ValueType & value)
```

AST · строки 1987–1999

```
1989 Объявляет — const Index n = this->coordToOffset(xyz);
1990 Объявляет — bool hasChild = this->isChildMaskOn(n);
1991 Если (!hasChild && !math::isExactlyEqual(mNodes[n].getValue(), value))
1994   Объявляет — const bool active = this->isValueMaskOn(n);
1995   Записывает в hasChild значение true
1996   Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), active))
1998 Если (hasChild)
1998   Вызывает mNodes[n].getChild()->setValueOnly(xyz, value)
```

<a id="sym-1874814"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnlyAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2004 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnlyAndCache(const Coord & xyz,const ValueType & value,AccessorT & acc)
```

AST · строки 2004–2020

```
2007 Объявляет — const Index n = this->coordToOffset(xyz);
2008 Объявляет — bool hasChild = this->isChildMaskOn(n);
2009 Если (!hasChild && !math::isExactlyEqual(mNodes[n].getValue(), value))
2012   Объявляет — const bool active = this->isValueMaskOn(n);
2013   Записывает в hasChild значение true
2014   Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), active))
2016 Если (hasChild)
2017   Вызывает acc.insert(xyz, mNodes[n].getChild())
2018   Вызывает mNodes[n].getChild()->setValueOnlyAndCache(xyz, value, acc)
```

<a id="sym-1874815"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2025 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveState(const Coord & xyz,bool on)
```

AST · строки 2025–2039

```
2027 Объявляет — const Index n = this->coordToOffset(xyz);
2028 Объявляет — bool hasChild = this->isChildMaskOn(n);
2029 Если (!hasChild)
2030   Если (on != this->isValueMaskOn(n))
2034     Записывает в hasChild значение true
2035     Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), !on))
2038 Если (hasChild)
2038   Вызывает mNodes[n].getChild()->setActiveState(xyz, on)
```

<a id="sym-1874816"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2044 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveStateAndCache(const Coord & xyz,bool on,AccessorT & acc)
```

AST · строки 2044–2062

```
2046 Объявляет — const Index n = this->coordToOffset(xyz);
2047 Объявляет — bool hasChild = this->isChildMaskOn(n);
2048 Если (!hasChild)
2049   Если (on != this->isValueMaskOn(n))
2053     Записывает в hasChild значение true
2054     Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), !on))
2057 Если (hasChild)
2058   Объявляет — ChildT* child = mNodes[n].getChild();
2059   Вызывает acc.insert(xyz, child)
2060   Вызывает child->setActiveStateAndCache(xyz, on, acc)
```

<a id="sym-1874817"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValuesOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2067 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValuesOn()
```

AST · строки 2067–2073

```
2069 Записывает в mValueMask значение !mChildMask
2070 Цикл — for (ChildOnIter iter = this->beginChildOn(); iter; ++iter)
2071   Вызывает mNodes[iter.pos()].getChild()->setValuesOn()
```

<a id="sym-1874818"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2079 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValue(const Coord & xyz,const ModifyOp & op)
```

AST · строки 2079–2102

```
2081 Объявляет — const Index n = InternalNode::coordToOffset(xyz);
2082 Объявляет — bool hasChild = this->isChildMaskOn(n);
2083 Если (!hasChild)
2086   Объявляет — const bool active = this->isValueMaskOn(n);
2087   Объявляет — bool createChild = !active;
2088   Если (!createChild)
2091     Объявляет — const ValueType& tileVal = mNodes[n].getValue();
2092     Объявляет — ValueType modifiedVal = tileVal;
2093     Вызывает op(modifiedVal)
2094     Записывает в createChild значение !math::isExactlyEqual(tileVal, modifiedVal)
2096   Если (createChild)
2097     Записывает в hasChild значение true
2098     Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), active))
2101 Если (hasChild)
2101   Вызывает mNodes[n].getChild()->modifyValue(xyz, op)
```

<a id="sym-1874819"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2107 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndCache(const Coord & xyz,const ModifyOp & op,AccessorT & acc)
```

AST · строки 2107–2135

```
2110 Объявляет — const Index n = InternalNode::coordToOffset(xyz);
2111 Объявляет — bool hasChild = this->isChildMaskOn(n);
2112 Если (!hasChild)
2115   Объявляет — const bool active = this->isValueMaskOn(n);
2116   Объявляет — bool createChild = !active;
2117   Если (!createChild)
2120     Объявляет — const ValueType& tileVal = mNodes[n].getValue();
2121     Объявляет — ValueType modifiedVal = tileVal;
2122     Вызывает op(modifiedVal)
2123     Записывает в createChild значение !math::isExactlyEqual(tileVal, modifiedVal)
2125   Если (createChild)
2126     Записывает в hasChild значение true
2127     Вызывает this->setChildNode(n, new ChildNodeType(xyz, mNodes[n].getValue(), active))
2130 Если (hasChild)
2131   Объявляет — ChildNodeType* child = mNodes[n].getChild();
2132   Вызывает acc.insert(xyz, child)
2133   Вызывает child->modifyValueAndCache(xyz, op, acc)
```

<a id="sym-1874820"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2141 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

AST · строки 2141–2159

```
2143 Объявляет — const Index n = InternalNode::coordToOffset(xyz);
2144 Объявляет — bool hasChild = this->isChildMaskOn(n);
2145 Если (!hasChild)
2146   Объявляет — const bool tileState = this->isValueMaskOn(n);
2147   Объявляет — const ValueType& tileVal = mNodes[n].getValue();
2148   Объявляет — bool modifiedState = !tileState;
2149   Объявляет — ValueType modifiedVal = tileVal;
2150   Вызывает op(modifiedVal, modifiedState)
2153   Если (modifiedState != tileState || !math::isExactlyEqual(modifiedVal, tileVal))
2154     Записывает в hasChild значение true
2155     Вызывает this->setChildNode(n, new ChildNodeType(xyz, tileVal, tileState))
2158 Если (hasChild)
2158   Вызывает mNodes[n].getChild()->modifyValueAndActiveState(xyz, op)
```

<a id="sym-1874821"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2164 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::modifyValueAndActiveStateAndCache(const Coord & xyz,const ModifyOp & op,AccessorT & acc)
```

AST · строки 2164–2187

```
2167 Объявляет — const Index n = InternalNode::coordToOffset(xyz);
2168 Объявляет — bool hasChild = this->isChildMaskOn(n);
2169 Если (!hasChild)
2170   Объявляет — const bool tileState = this->isValueMaskOn(n);
2171   Объявляет — const ValueType& tileVal = mNodes[n].getValue();
2172   Объявляет — bool modifiedState = !tileState;
2173   Объявляет — ValueType modifiedVal = tileVal;
2174   Вызывает op(modifiedVal, modifiedState)
2177   Если (modifiedState != tileState || !math::isExactlyEqual(modifiedVal, tileVal))
2178     Записывает в hasChild значение true
2179     Вызывает this->setChildNode(n, new ChildNodeType(xyz, tileVal, tileState))
2182 Если (hasChild)
2183   Объявляет — ChildNodeType* child = mNodes[n].getChild();
2184   Вызывает acc.insert(xyz, child)
2185   Вызывает child->modifyValueAndActiveStateAndCache(xyz, op, acc)
```

<a id="sym-1874822"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2195 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::clip(const CoordBBox & clipBBox,const ValueType & background)
```

AST · строки 2195–2237

```
2197 Объявляет — CoordBBox nodeBBox = this->getNodeBoundingBox();
2198 Если (!clipBBox.hasOverlap(nodeBBox))
2200   Вызывает this->fill(nodeBBox, background, /*active=*/false)
2201 Иначе
2201   Если (clipBBox.isInside(nodeBBox))
2203     Завершает вызов без значения
2210 Цикл — for (Index pos = 0; pos < NUM_VALUES; ++pos)
2211   Объявляет — const Coord xyz = this->offsetToGlobalCoord(pos);
2212   Объявляет — CoordBBox tileBBox(xyz, xyz.offsetBy(ChildT::DIM - 1));
2213   Если (!clipBBox.hasOverlap(tileBBox))
2216     Вызывает this->makeChildNodeEmpty(pos, background)
2217     Вызывает mValueMask.setOff(pos)
2218   Иначе
2218     Если (!clipBBox.isInside(tileBBox))
2221       Если (this->isChildMaskOn(pos))
2222         Вызывает mNodes[pos].getChild()->clip(clipBBox, background)
2223       Иначе
2226         Вызывает tileBBox.intersect(clipBBox)
2227         Объявляет — const ValueType val = mNodes[pos].getValue();
2228         Объявляет — const bool on = this->isValueMaskOn(pos);
2229         Вызывает mNodes[pos].setValue(background)
2230         Вызывает mValueMask.setOff(pos)
2231         Вызывает this->fill(tileBBox, val, on)
2233     Иначе
```

<a id="sym-1874823"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2245 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::fill(const CoordBBox & bbox,const ValueType & value,bool active)
```

AST · строки 2245–2296

```
2247 Объявляет — auto clippedBBox = this->getNodeBoundingBox();
2248 Вызывает clippedBBox.intersect(bbox)
2249 Если (!clippedBBox)
2249   Завершает вызов без значения
2253 Объявляет — Coord xyz, tileMin, tileMax;
2254 Цикл — for (int x = clippedBBox.min().x(); x <= clippedBBox.max().x(); x = tileMax.x() + 1)
2255   Вызывает xyz.setX(x)
2256   Цикл — for (int y = clippedBBox.min().y(); y <= clippedBBox.max().y(); y = tileMax.y() + 1)
2257     Вызывает xyz.setY(y)
2258     Цикл — for (int z = clippedBBox.min().z(); z <= clippedBBox.max().z(); z = tileMax.z() + 1)
2259       Вызывает xyz.setZ(z)
2262       Объявляет — const Index n = this->coordToOffset(xyz);
2263       Записывает в tileMin значение this->offsetToGlobalCoord(n)
2264       Записывает в tileMax значение tileMin.offsetBy(ChildT::DIM - 1)
2266       Если (xyz != tileMin || Coord::lessThan(clippedBBox.max(), tileMax))
2270         Объявляет — ChildT* child = nullptr;
2271         Если (this->isChildMaskOff(n))
2274           Записывает в child значение new ChildT{xyz, mNodes[n].getValue(), this->isValueMaskOn(n)}
2275           Вызывает this->setChildNode(n, child)
2276         Иначе
2277           Записывает в child значение mNodes[n].getChild()
2281         Если (child)
2282           Объявляет — const Coord tmp = Coord::minComponent(clippedBBox.max(), tileMax);
2283           Вызывает child->fill(CoordBBox(xyz, tmp), value, active)
2286       Иначе
2290         Вызывает this->makeChildNodeEmpty(n, value)
2291         Вызывает mValueMask.set(n, active)
```

<a id="sym-1874824"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2301 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::denseFill(const CoordBBox & bbox,const ValueType & value,bool active)
```

AST · строки 2301–2340

```
2303 Объявляет — auto clippedBBox = this->getNodeBoundingBox();
2304 Вызывает clippedBBox.intersect(bbox)
2305 Если (!clippedBBox)
2305   Завершает вызов без значения
2309 Объявляет — Coord xyz, tileMin, tileMax;
2310 Цикл — for (int x = clippedBBox.min().x(); x <= clippedBBox.max().x(); x = tileMax.x() + 1)
2311   Вызывает xyz.setX(x)
2312   Цикл — for (int y = clippedBBox.min().y(); y <= clippedBBox.max().y(); y = tileMax.y() + 1)
2313     Вызывает xyz.setY(y)
2314     Цикл — for (int z = clippedBBox.min().z(); z <= clippedBBox.max().z(); z = tileMax.z() + 1)
2315       Вызывает xyz.setZ(z)
2318       Объявляет — const auto n = this->coordToOffset(xyz);
2321       Объявляет — ChildT* child = nullptr;
2322       Если (this->isChildMaskOn(n))
2323         Записывает в child значение mNodes[n].getChild()
2324       Иначе
2327         Записывает в child значение new ChildT{xyz, mNodes[n].getValue(), this->isValueMaskOn(n)}
2328         Вызывает this->setChildNode(n, child)
2332       Записывает в tileMin значение this->offsetToGlobalCoord(n)
2333       Записывает в tileMax значение tileMin.offsetBy(ChildT::DIM - 1)
2336       Вызывает child->denseFill(CoordBBox{xyz, clippedBBox.max()}, value, active)
```

<a id="sym-1874825"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2349 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::copyToDense(const CoordBBox & bbox,DenseT & dense) const
```

AST · строки 2349–2386

```
2351 Операция — using DenseValueType = typename DenseT::ValueType;
2353 Объявляет — const size_t xStride = dense.xStride(), yStride = dense.yStride(), zStride = dense.zStride();
2354 Объявляет — const Coord& min = dense.bbox().min();
2355 Цикл — for (Coord xyz = bbox.min(), max; xyz[0] <= bbox.max()[0]; xyz[0] = max[0] + 1)
2356   Цикл — for (xyz[1] = bbox.min()[1]; xyz[1] <= bbox.max()[1]; xyz[1] = max[1] + 1)
2357     Цикл — for (xyz[2] = bbox.min()[2]; xyz[2] <= bbox.max()[2]; xyz[2] = max[2] + 1)
2358       Объявляет — const Index n = this->coordToOffset(xyz);
2360       Записывает в max значение this->offsetToGlobalCoord(n).offsetBy(ChildT::DIM-1)
2363       Объявляет — CoordBBox sub(xyz, Coord::minComponent(bbox.max(), max));
2365       Если (this->isChildMaskOn(n))
2366         Вызывает mNodes[n].getChild()->copyToDense(sub, dense)
2367       Иначе
2368         Объявляет — const ValueType value = mNodes[n].getValue();
2369         Вызывает sub.translate(-min)
2370         Объявляет — DenseValueType* a0 = dense.data() + zStride*sub.min()[2];
2371         Цикл — for (Int32 x=sub.min()[0], ex=sub.max()[0]+1; x<ex; ++x)
2372           Объявляет — DenseValueType* a1 = a0 + x*xStride;
2373           Цикл — for (Int32 y=sub.min()[1], ey=sub.max()[1]+1; y<ey; ++y)
2374             Объявляет — DenseValueType* a2 = a1 + y*yStride;
2375             Цикл — for (Int32 z = sub.min()[2], ez = sub.max()[2]+1; z < ez; ++z, a2 += zStride)
2378               Записывает в *a2 значение DenseValueType(value)
```

<a id="sym-1874826"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2394 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::writeTopology(std::ostream & os,bool toHalf) const
```

AST · строки 2394–2414

```
2396 Вызывает mChildMask.save(os)
2397 Вызывает mValueMask.save(os)
2401 Объявляет — std::unique_ptr<ValueType[]> valuePtr(new ValueType[NUM_VALUES]);
2402 Объявляет — ValueType* values = valuePtr.get();
2403 Объявляет — const ValueType zero = zeroVal<ValueType>();
2404 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
2405   Записывает в values[i] значение (mChildMask.isOff(i) ? mNodes[i].getValue() : zero)
2408 Вызывает io::writeCompressedValues(os, values, NUM_VALUES, mValueMask, mChildMask, toHalf)
2411 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); iter; ++iter)
2412   Вызывает iter->writeTopology(os, toHalf)
```

<a id="sym-1874827"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2419 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readTopology(std::istream & is,bool fromHalf)
```

AST · строки 2419–2449

```
2421 Вызывает io::checkFormatVersion(is)
2423 Объявляет — const ValueType background = (!io::getGridBackgroundValuePtr(is) ? zeroVal<ValueType>() : *static_cast<const ValueType*>(io::getGridBackgroundValuePtr(is)));
2426 Вызывает mChildMask.load(is)
2427 Вызывает mValueMask.load(is)
2429 Объявляет — const Index numValues = NUM_VALUES;
2433 Объявляет — std::unique_ptr<ValueType[]> valuePtr(new ValueType[numValues]);
2434 Объявляет — ValueType* values = valuePtr.get();
2435 Вызывает io::readCompressedValues(is, values, numValues, mValueMask, fromHalf)
2438 Цикл — for (ValueAllIter iter = this->beginValueAll(); iter; ++iter)
2439   Вызывает mNodes[iter.pos()].setValue(values[iter.pos()])
2444 Цикл — for (ChildOnIter iter = this->beginChildOn(); iter; ++iter)
2445   Объявляет — ChildNodeType* child = new ChildNodeType(PartialCreate(), iter.getCoord(), background);
2446   Вызывает mNodes[iter.pos()].setChild(child)
2447   Вызывает child->readTopology(is, fromHalf)
```

<a id="sym-1874828"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getFirstValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2457 · function

```
const typename ChildT::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getFirstValue() const
```

AST · строки 2457–2460

```
2459 Возвращает (this->isChildMaskOn(0) ? mNodes[0].getChild()->getFirstValue() : mNodes[0].getValue())
```

<a id="sym-1874829"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getLastValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2465 · function

```
const typename ChildT::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getLastValue() const
```

AST · строки 2465–2469

```
2467 Объявляет — const Index n = NUM_VALUES - 1;
2468 Возвращает (this->isChildMaskOn(n) ? mNodes[n].getChild()->getLastValue() : mNodes[n].getValue())
```

<a id="sym-1874830"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2477 · function

```
const typename ChildT::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueUnsafe(Index n) const
```

AST · строки 2477–2482

```
2479 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2480 Вызывает OPENVDB_ASSERT(mChildMask.isOff(n))
2481 Возвращает mNodes[n].getValue()
```

<a id="sym-1874831"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2486 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getValueUnsafe(Index n,ValueType & value) const
```

AST · строки 2486–2492

```
2488 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2489 Вызывает OPENVDB_ASSERT(mChildMask.isOff(n))
2490 Записывает в value значение mNodes[n].getValue()
2491 Возвращает mValueMask.isOn(n)
```

<a id="sym-1874832"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2496 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildUnsafe(Index n)
```

AST · строки 2496–2501

```
2498 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2499 Вызывает OPENVDB_ASSERT(mChildMask.isOn(n))
2500 Возвращает mNodes[n].getChild()
```

<a id="sym-1874833"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getConstChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2505 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getConstChildUnsafe(Index n) const
```

AST · строки 2505–2510

```
2507 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2508 Вызывает OPENVDB_ASSERT(mChildMask.isOn(n))
2509 Возвращает mNodes[n].getChild()
```

<a id="sym-1874834"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2514 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildUnsafe(Index n) const
```

Возвращает результат this->getConstChildUnsafe с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2514–2517

```
2516 Возвращает this->getConstChildUnsafe(n)
```

<a id="sym-1874835"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveStateUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2521 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setActiveStateUnsafe(Index n,bool on)
```

AST · строки 2521–2526

```
2523 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2524 Вызывает OPENVDB_ASSERT(mChildMask.isOff(n))
2525 Вызывает mValueMask.set(n, on)
```

<a id="sym-1874836"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnlyUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2530 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnlyUnsafe(Index n,const ValueType & value)
```

AST · строки 2530–2535

```
2532 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2533 Вызывает OPENVDB_ASSERT(mChildMask.isOff(n))
2534 Вызывает mNodes[n].setValue(value)
```

<a id="sym-1874837"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2539 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnUnsafe(Index n)
```

AST · строки 2539–2544

```
2541 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2542 Вызывает OPENVDB_ASSERT(mChildMask.isOff(n))
2543 Вызывает mValueMask.setOn(n)
```

<a id="sym-1874838"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2548 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOnUnsafe(Index n,const ValueType & value)
```

AST · строки 2548–2554

```
2550 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2551 Вызывает OPENVDB_ASSERT(mChildMask.isOff(n))
2552 Вызывает mNodes[n].setValue(value)
2553 Вызывает mValueMask.setOn(n)
```

<a id="sym-1874839"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2558 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffUnsafe(Index n)
```

AST · строки 2558–2563

```
2560 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2561 Вызывает OPENVDB_ASSERT(mChildMask.isOff(n))
2562 Вызывает mValueMask.setOff(n)
```

<a id="sym-1874840"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2567 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueOffUnsafe(Index n,const ValueType & value)
```

AST · строки 2567–2573

```
2569 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2570 Вызывает OPENVDB_ASSERT(mChildMask.isOff(n))
2571 Вызывает mNodes[n].setValue(value)
2572 Вызывает mValueMask.setOff(n)
```

<a id="sym-1874841"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueMaskUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2577 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setValueMaskUnsafe(const NodeMaskType & mask)
```

AST · строки 2577–2581

```
2579 Вызывает OPENVDB_ASSERT(mChildMask.isOff())
2580 Записывает в mValueMask значение mask
```

<a id="sym-1874842"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2585 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setChildUnsafe(Index n,ChildNodeType * child)
```

AST · строки 2585–2593

```
2588 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2589 Вызывает OPENVDB_ASSERT(mChildMask.isOff(n))
2590 Вызывает mNodes[n].setChild(child)
2591 Вызывает mChildMask.setOn(n)
2592 Вызывает mValueMask.setOff(n)
```

<a id="sym-1874843"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2597 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetChildUnsafe(Index n,ChildNodeType * child)
```

AST · строки 2597–2605

```
2600 Вызывает OPENVDB_ASSERT(child)
2601 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2602 Вызывает OPENVDB_ASSERT(mChildMask.isOn(n))
2603 Операция — delete mNodes[n].getChild()
2604 Вызывает mNodes[n].setChild(child)
```

<a id="sym-1874844"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2609 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealChildUnsafe(Index n,const ValueType & value,bool active)
```

AST · строки 2609–2619

```
2612 Вызывает OPENVDB_ASSERT(n < NUM_VALUES)
2613 Вызывает OPENVDB_ASSERT(mChildMask.isOn(n))
2614 Объявляет — auto* child = mNodes[n].getChild();
2615 Вызывает mChildMask.setOff(n)
2616 Вызывает mValueMask.set(n, active)
2617 Вызывает mNodes[n].setValue(value)
2618 Возвращает child
```

<a id="sym-1874845"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::deleteChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2623 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::deleteChildUnsafe(Index n,const ValueType & value,bool active)
```

AST · строки 2623–2627

```
2626 Операция — delete this->stealChildUnsafe(n, value, active)
```

<a id="sym-1874846"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::negate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2635 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::negate()
```

AST · строки 2635–2645

```
2637 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
2638   Если (this->isChildMaskOn(i))
2639     Вызывает mNodes[i].getChild()->negate()
2640   Иначе
2641     Вызывает mNodes[i].setValue(math::negative(mNodes[i].getValue()))
```

<a id="sym-1874847"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::VoxelizeActiveTiles::VoxelizeActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2654 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::VoxelizeActiveTiles::VoxelizeActiveTiles(InternalNode & node)
```

AST · строки 2654–2660

```
2654 Инициализирует — : mNode(&node)
2656 Вызывает tbb::parallel_for(tbb::blocked_range<Index>(0, NUM_VALUES), *this)
2658 Обновляет node.mChildMask операцией |= с node.mValueMask
2659 Вызывает node.mValueMask.setOff()
```

<a id="sym-1874848"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::VoxelizeActiveTiles::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2661 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::VoxelizeActiveTiles::operator ()(const tbb::blocked_range<Index> & r) const
```

AST · строки 2661–2673

```
2663 Цикл — for (Index i = r.begin(), end=r.end(); i!=end; ++i)
2664   Если (mNode->mChildMask.isOn(i))
2665     Вызывает mNode->mNodes[i].getChild()->voxelizeActiveTiles(true)
2666   Иначе
2666     Если (mNode->mValueMask.isOn(i))
2667       Объявляет — const Coord &ijk = mNode->offsetToGlobalCoord(i);
2668       Объявляет — ChildNodeType *child = new ChildNodeType(ijk, mNode->mNodes[i].getValue(), true);
2669       Вызывает child->voxelizeActiveTiles(true)
2670       Вызывает mNode->mNodes[i].setChild(child)
```

<a id="sym-1874849"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::voxelizeActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2679 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::voxelizeActiveTiles(bool threaded)
```

AST · строки 2679–2691

```
2681 Если (threaded)
2682   Объявляет — VoxelizeActiveTiles tmp(*this);
2683 Иначе
2684   Цикл — for (ValueOnIter iter = this->beginValueOn(); iter; ++iter)
2685     Вызывает this->setChildNode(iter.pos(), new ChildNodeType(iter.getCoord(), iter.getValue(), true))
2688   Цикл — for (ChildOnIter iter = this->beginChildOn(); iter; ++iter)
2689     Вызывает iter->voxelizeActiveTiles(false)
```

<a id="sym-1874850"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2700 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::merge(InternalNode & other,const ValueType & background,const ValueType & otherBackground)
```

AST с фрагментами · строки 2700–2803

```
2703 Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN
2802 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1874851"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2809 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::merge(const ValueType & tileValue,bool tileActive)
```

AST с фрагментами · строки 2809–2831

```
2811 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (Policy != MERGE_ACTIVE_STATES_AND_NODES) return;
2816 Если (!tileActive)
2816   Завершает вызов без значения
2819 Цикл — for (ValueOffIter iter = this->beginValueOff(); iter; ++iter)
2820   Объявляет — const Index n = iter.pos();
2821   Если (mChildMask.isOn(n))
2823     Вызывает mNodes[n].getChild()->template merge<Policy>(tileValue, /*on=*/true)
2824   Иначе
2826     Вызывает iter.setValue(tileValue)
2827     Вызывает mValueMask.setOn(n)
2830 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1874852"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyUnion::A::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2842 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyUnion::A::operator ()(W & tV,const W & sV,const W & tC) const
```

AST · строки 2842–2843

```
2843 Записывает в tV значение (tV | sV) & ~tC
```

<a id="sym-1874853"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyUnion::TopologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2845 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyUnion::TopologyUnion(const OtherInternalNode * source,InternalNode * target,const bool preserveTiles)
```

AST · строки 2845–2857

```
2846 Инициализирует — : s(source), t(target), mPreserveTiles(preserveTiles)
2848 Вызывает tbb::parallel_for(tbb::blocked_range<Index>(0, NUM_VALUES), *this)
2851 Если (!mPreserveTiles)
2851   Обновляет t->mChildMask операцией |= с s->mChildMask
2852 Иначе
2852   Обновляет t->mChildMask операцией |= с (s->mChildMask & !t->mValueMask)
2854 Объявляет — A op;
2855 Вызывает t->mValueMask.foreach(s->mValueMask, t->mChildMask, op)
2856 Вызывает OPENVDB_ASSERT((t->mValueMask & t->mChildMask).isOff())
```

<a id="sym-1874854"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyUnion::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2858 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyUnion::operator ()(const tbb::blocked_range<Index> & r) const
```

AST · строки 2858–2875

```
2859 Цикл — for (Index i = r.begin(), end=r.end(); i!=end; ++i)
2860   Если (s->mChildMask.isOn(i))
2861     Объявляет — const typename OtherInternalNode::ChildNodeType& other = *(s->mNodes[i].getChild());
2862     Если (t->mChildMask.isOn(i))
2863       Вызывает t->mNodes[i].getChild()->topologyUnion(other, mPreserveTiles)
2864     Иначе
2865       Если (!mPreserveTiles || t->mValueMask.isOff(i))
2866         Объявляет — ChildT* child = new ChildT(other, t->mNodes[i].getValue(), TopologyCopy());
2867         Если (t->mValueMask.isOn(i))
2867           Вызывает child->setValuesOn()
2868         Вызывает t->mNodes[i].setChild(child)
2871   Иначе
2871     Если (s->mValueMask.isOn(i) && t->mChildMask.isOn(i))
2872       Вызывает t->mNodes[i].getChild()->setValuesOn()
```

<a id="sym-1874855"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2884 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyUnion(const InternalNode<OtherChildT,Log2Dim> & other,const bool preserveTiles)
```

AST · строки 2884–2887

```
2886 Объявляет — TopologyUnion<InternalNode<OtherChildT, Log2Dim> > tmp(&other, this, preserveTiles);
```

<a id="sym-1874856"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyIntersection::A::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2894 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyIntersection::A::operator ()(W & tC,const W & sC,const W & sV,const W & tV) const
```

AST · строки 2894–2895

```
2895 Записывает в tC значение (tC & (sC | sV)) | (tV & sC)
```

<a id="sym-1874857"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyIntersection::TopologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2897 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyIntersection::TopologyIntersection(const OtherInternalNode * source,InternalNode * target,const ValueType & background)
```

AST · строки 2897–2908

```
2898 Инициализирует — : s(source), t(target), b(background)
2900 Вызывает tbb::parallel_for(tbb::blocked_range<Index>(0, NUM_VALUES), *this)
2903 Объявляет — A op;
2904 Вызывает t->mChildMask.foreach(s->mChildMask, s->mValueMask, t->mValueMask, op)
2906 Обновляет t->mValueMask операцией &= с s->mValueMask
2907 Вызывает OPENVDB_ASSERT((t->mValueMask & t->mChildMask).isOff())
```

<a id="sym-1874858"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyIntersection::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2909 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyIntersection::operator ()(const tbb::blocked_range<Index> & r) const
```

AST · строки 2909–2924

```
2910 Цикл — for (Index i = r.begin(), end=r.end(); i!=end; ++i)
2911   Если (t->mChildMask.isOn(i))
2912     Объявляет — ChildT* child = t->mNodes[i].getChild();
2913     Если (s->mChildMask.isOn(i))
2914       Вызывает child->topologyIntersection(*(s->mNodes[i].getChild()), b)
2915     Иначе
2915       Если (s->mValueMask.isOff(i))
2916         Операция — delete child
2917         Вызывает t->mNodes[i].setValue(b)
2919   Иначе
2919     Если (t->mValueMask.isOn(i) && s->mChildMask.isOn(i))
2920       Вызывает t->mNodes[i].setChild(new ChildT(*(s->mNodes[i].getChild()), t->mNodes[i].getValue(), TopologyCopy()))
```

<a id="sym-1874859"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2933 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyIntersection(const InternalNode<OtherChildT,Log2Dim> & other,const ValueType & background)
```

AST · строки 2933–2937

```
2936 Объявляет — TopologyIntersection<InternalNode<OtherChildT, Log2Dim> > tmp(&other, this, background);
```

<a id="sym-1874860"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyDifference::A::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2944 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyDifference::A::operator ()(W & tC,const W & sC,const W & sV,const W & tV) const
```

AST · строки 2944–2945

```
2945 Записывает в tC значение (tC & (sC | ~sV)) | (tV & sC)
```

<a id="sym-1874861"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyDifference::B::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2947 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyDifference::B::operator ()(W & tV,const W & sC,const W & sV,const W & tC) const
```

AST · строки 2947–2948

```
2948 Обновляет tV операцией &= с ~((tC & sV) | (sC | sV))
```

<a id="sym-1874862"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyDifference::TopologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2950 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyDifference::TopologyDifference(const OtherInternalNode * source,InternalNode * target,const ValueType & background)
```

AST · строки 2950–2963

```
2951 Инициализирует — : s(source), t(target), b(background)
2953 Вызывает tbb::parallel_for(tbb::blocked_range<Index>(0, NUM_VALUES), *this)
2956 Объявляет — const NodeMaskType oldChildMask(t->mChildMask);
2957 Объявляет — A op1;
2958 Вызывает t->mChildMask.foreach(s->mChildMask, s->mValueMask, t->mValueMask, op1)
2960 Объявляет — B op2;
2961 Вызывает t->mValueMask.foreach(t->mChildMask, s->mValueMask, oldChildMask, op2)
2962 Вызывает OPENVDB_ASSERT((t->mValueMask & t->mChildMask).isOff())
```

<a id="sym-1874863"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyDifference::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2964 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::TopologyDifference::operator ()(const tbb::blocked_range<Index> & r) const
```

AST · строки 2964–2984

```
2965 Цикл — for (Index i = r.begin(), end=r.end(); i!=end; ++i)
2966   Если (t->mChildMask.isOn(i))
2967     Объявляет — ChildT* child = t->mNodes[i].getChild();
2968     Если (s->mChildMask.isOn(i))
2969       Вызывает child->topologyDifference(*(s->mNodes[i].getChild()), b)
2970     Иначе
2970       Если (s->mValueMask.isOn(i))
2971         Операция — delete child
2972         Вызывает t->mNodes[i].setValue(b)
2974   Иначе
2974     Если (t->mValueMask.isOn(i))
2975       Если (s->mChildMask.isOn(i))
2976         Объявляет — const typename OtherInternalNode::ChildNodeType& other = *(s->mNodes[i].getChild());
2978         Объявляет — ChildT* child = new ChildT(other.origin(), t->mNodes[i].getValue(), true);
2979         Вызывает child->topologyDifference(other, b)
2980         Вызывает t->mNodes[i].setChild(child)
```

<a id="sym-1874864"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 2993 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::topologyDifference(const InternalNode<OtherChildT,Log2Dim> & other,const ValueType & background)
```

AST · строки 2993–2997

```
2996 Объявляет — TopologyDifference<InternalNode<OtherChildT, Log2Dim> > tmp(&other, this, background);
```

<a id="sym-1874865"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3006 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine(InternalNode & other,CombineOp & op)
```

AST · строки 3006–3058

```
3008 Объявляет — const ValueType zero = zeroVal<ValueType>();
3010 Объявляет — CombineArgs<ValueType> args;
3012 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
3013   Если (this->isChildMaskOff(i) && other.isChildMaskOff(i))
3016     Вызывает op(args.setARef(mNodes[i].getValue()) .setAIsActive(isValueMaskOn(i)) .setBRef(other.mNodes[i].getValue()) .setBIsActive(other.isValueMaskOn(i)))
3020     Вызывает mNodes[i].setValue(args.result())
3021     Вызывает mValueMask.set(i, args.resultIsActive())
3022   Иначе
3022     Если (this->isChildMaskOn(i) && other.isChildMaskOff(i))
3024       Объявляет — ChildNodeType* child = mNodes[i].getChild();
3025       Вызывает OPENVDB_ASSERT(child)
3026       Если (child)
3027         Вызывает child->combine(other.mNodes[i].getValue(), other.isValueMaskOn(i), op)
3029     Иначе
3029       Если (this->isChildMaskOff(i) && other.isChildMaskOn(i))
3031         Объявляет — ChildNodeType* child = other.mNodes[i].getChild();
3032         Вызывает OPENVDB_ASSERT(child)
3033         Если (child)
3037           Объявляет — SwappedCombineOp<ValueType, CombineOp> swappedOp(op);
3038           Вызывает child->combine(mNodes[i].getValue(), isValueMaskOn(i), swappedOp)
3041           Вызывает other.mChildMask.setOff(i)
3042           Вызывает other.mNodes[i].setValue(zero)
3043           Вызывает this->setChildNode(i, child)
3046       Иначе
3048         Объявляет — ChildNodeType *child = mNodes[i].getChild(), *otherChild = other.mNodes[i].getChild();
3051         Вызывает OPENVDB_ASSERT(child)
3052         Вызывает OPENVDB_ASSERT(otherChild)
3053         Если (child && otherChild)
3054           Вызывает child->combine(*otherChild, op)
```

<a id="sym-1874866"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3064 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine(const ValueType & value,bool valueIsActive,CombineOp & op)
```

AST · строки 3064–3084

```
3066 Объявляет — CombineArgs<ValueType> args;
3068 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
3069   Если (this->isChildMaskOff(i))
3071     Вызывает op(args.setARef(mNodes[i].getValue()) .setAIsActive(isValueMaskOn(i)) .setBRef(value) .setBIsActive(valueIsActive))
3075     Вызывает mNodes[i].setValue(args.result())
3076     Вызывает mValueMask.set(i, args.resultIsActive())
3077   Иначе
3079     Объявляет — ChildNodeType* child = mNodes[i].getChild();
3080     Вызывает OPENVDB_ASSERT(child)
3081     Если (child)
3081       Вызывает child->combine(value, valueIsActive, op)
```

<a id="sym-1874867"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3093 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2(const InternalNode & other0,const OtherNodeType & other1,CombineOp & op)
```

AST · строки 3093–3134

```
3096 Объявляет — CombineArgs<ValueType, typename OtherNodeType::ValueType> args;
3098 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
3099   Если (other0.isChildMaskOff(i) && other1.isChildMaskOff(i))
3100     Вызывает op(args.setARef(other0.mNodes[i].getValue()) .setAIsActive(other0.isValueMaskOn(i)) .setBRef(other1.mNodes[i].getValue()) .setBIsActive(other1.isValueMaskOn(i)))
3105     Вызывает this->makeChildNodeEmpty(i, args.result())
3106     Вызывает mValueMask.set(i, args.resultIsActive())
3107   Иначе
3108     Если (this->isChildMaskOff(i))
3110       Объявляет — const Coord& childOrigin = other0.isChildMaskOn(i) ? other0.mNodes[i].getChild()->origin() : other1.mNodes[i].getChild()->origin();
3113       Вызывает this->setChildNode(i, new ChildNodeType(childOrigin, mNodes[i].getValue()))
3116     Если (other0.isChildMaskOff(i))
3119       Вызывает mNodes[i].getChild()->combine2(other0.mNodes[i].getValue(), *other1.mNodes[i].getChild(), other0.isValueMaskOn(i), op)
3121     Иначе
3121       Если (other1.isChildMaskOff(i))
3124         Вызывает mNodes[i].getChild()->combine2(*other0.mNodes[i].getChild(), other1.mNodes[i].getValue(), other1.isValueMaskOn(i), op)
3126       Иначе
3129         Вызывает mNodes[i].getChild()->combine2(*other0.mNodes[i].getChild(), *other1.mNodes[i].getChild(), op)
```

<a id="sym-1874868"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3140 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2(const ValueType & value,const OtherNodeType & other,bool valueIsActive,CombineOp & op)
```

AST · строки 3140–3167

```
3143 Объявляет — CombineArgs<ValueType, typename OtherNodeType::ValueType> args;
3145 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
3146   Если (other.isChildMaskOff(i))
3147     Вызывает op(args.setARef(value) .setAIsActive(valueIsActive) .setBRef(other.mNodes[i].getValue()) .setBIsActive(other.isValueMaskOn(i)))
3152     Вызывает this->makeChildNodeEmpty(i, args.result())
3153     Вызывает mValueMask.set(i, args.resultIsActive())
3154   Иначе
3155     Объявляет — typename OtherNodeType::ChildNodeType* otherChild = other.mNodes[i].getChild();
3156     Вызывает OPENVDB_ASSERT(otherChild)
3157     Если (this->isChildMaskOff(i))
3160       Вызывает this->setChildNode(i, new ChildNodeType(*otherChild))
3164     Вызывает mNodes[i].getChild()->combine2(value, *otherChild, valueIsActive, op)
```

<a id="sym-1874869"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3173 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::combine2(const InternalNode & other,const OtherValueType & value,bool valueIsActive,CombineOp & op)
```

AST · строки 3173–3200

```
3176 Объявляет — CombineArgs<ValueType, OtherValueType> args;
3178 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
3179   Если (other.isChildMaskOff(i))
3180     Вызывает op(args.setARef(other.mNodes[i].getValue()) .setAIsActive(other.isValueMaskOn(i)) .setBRef(value) .setBIsActive(valueIsActive))
3185     Вызывает this->makeChildNodeEmpty(i, args.result())
3186     Вызывает mValueMask.set(i, args.resultIsActive())
3187   Иначе
3188     Объявляет — ChildNodeType* otherChild = other.mNodes[i].getChild();
3189     Вызывает OPENVDB_ASSERT(otherChild)
3190     Если (this->isChildMaskOff(i))
3192       Вызывает this->setChildNode(i, new ChildNodeType(otherChild->origin(), mNodes[i].getValue()))
3197     Вызывает mNodes[i].getChild()->combine2(*otherChild, value, valueIsActive, op)
```

<a id="sym-1874870"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3208 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::writeBuffers(std::ostream & os,bool toHalf) const
```

AST · строки 3208–3213

```
3210 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); iter; ++iter)
3211   Вызывает iter->writeBuffers(os, toHalf)
```

<a id="sym-1874871"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3218 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readBuffers(std::istream & is,bool fromHalf)
```

AST · строки 3218–3223

```
3220 Цикл — for (ChildOnIter iter = this->beginChildOn(); iter; ++iter)
3221   Вызывает iter->readBuffers(is, fromHalf)
```

<a id="sym-1874872"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3228 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::readBuffers(std::istream & is,const CoordBBox & clipBBox,bool fromHalf)
```

AST · строки 3228–3245

```
3231 Цикл — for (ChildOnIter iter = this->beginChildOn(); iter; ++iter)
3236   Вызывает iter->readBuffers(is, clipBBox, fromHalf)
3240 Объявляет — ValueType background = zeroVal<ValueType>();
3241 Если (const void* bgPtr = io::getGridBackgroundValuePtr(is))
3242   Записывает в background значение *static_cast<const ValueType*>(bgPtr)
3244 Вызывает this->clip(clipBBox, background)
```

<a id="sym-1874873"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodeLog2Dims

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3253 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodeLog2Dims(std::vector<Index> & dims)
```

AST · строки 3253–3257

```
3255 Вызывает dims.push_back(Log2Dim)
3256 Вызывает ChildNodeType::getNodeLog2Dims(dims)
```

<a id="sym-1874874"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offsetToLocalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3262 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offsetToLocalCoord(Index n,Coord & xyz)
```

AST · строки 3262–3269

```
3264 Вызывает OPENVDB_ASSERT(n<(1<<3*Log2Dim))
3265 Вызывает xyz.setX(n >> 2*Log2Dim)
3266 Обновляет n операцией &= с ((1<<2*Log2Dim)-1)
3267 Вызывает xyz.setY(n >> Log2Dim)
3268 Вызывает xyz.setZ(n & ((1<<Log2Dim)-1))
```

<a id="sym-1874875"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3274 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::coordToOffset(const Coord & xyz)
```

AST · строки 3274–3279

```
3276 Возвращает (((xyz[0] & (DIM-1u)) >> ChildNodeType::TOTAL) << 2*Log2Dim) + (((xyz[1] & (DIM-1u)) >> ChildNodeType::TOTAL) << Log2Dim) + ((xyz[2] & (DIM-1u)) >> ChildNodeType::TOTAL)
```

<a id="sym-1874876"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offsetToGlobalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3284 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::offsetToGlobalCoord(Index n) const
```

AST · строки 3284–3290

```
3286 Объявляет — Coord local;
3287 Вызывает this->offsetToLocalCoord(n, local)
3288 Обновляет local операцией <<= с ChildT::TOTAL
3289 Возвращает local + this->origin()
```

<a id="sym-1874877"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3299 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodes(ArrayT & array)
```

AST с фрагментами · строки 3299–3314

```
3301 Операция — using T = typename ArrayT::value_type;
3302 Операция — static_assert(std::is_pointer<T>::value, "argument to getNodes() must be a pointer array");
3303 Операция — using ArrayChildT = typename std::conditional< std::is_const<typename std::remove_pointer<T>::type>::value, const ChildT, ChildT>::type;
3305 Цикл — for (ChildOnIter iter = this->beginChildOn(); iter; ++iter)
3306   Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN
3309   Операция — else { iter->getNodes(array)
3312 Фрагмент с неоднозначным синтаксисом — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END }
```

<a id="sym-1874878"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3319 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getNodes(ArrayT & array) const
```

AST с фрагментами · строки 3319–3334

```
3321 Операция — using T = typename ArrayT::value_type;
3322 Операция — static_assert(std::is_pointer<T>::value, "argument to getNodes() must be a pointer array");
3323 Операция — static_assert(std::is_const<typename std::remove_pointer<T>::type>::value, "argument to getNodes() must be an array of const node pointers");
3325 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); iter; ++iter)
3326   Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN
3329   Операция — else { iter->getNodes(array)
3332 Фрагмент с неоднозначным синтаксисом — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END }
```

<a id="sym-1874879"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3343 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::stealNodes(ArrayT & array,const ValueType & value,bool state)
```

AST с фрагментами · строки 3343–3362

```
3345 Операция — using T = typename ArrayT::value_type;
3346 Операция — static_assert(std::is_pointer<T>::value, "argument to stealNodes() must be a pointer array");
3347 Операция — using ArrayChildT = typename std::conditional< std::is_const<typename std::remove_pointer<T>::type>::value, const ChildT, ChildT>::type;
3349 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN for (ChildOnIter iter = this->beginChildOn();
3350 Операция — iter
3350 Фрагмент с неоднозначным синтаксисом — ++iter)
3351 Объявляет — const Index n = iter.pos();
3352 Если (std::is_same<T, ArrayChildT*>::value)
3353   Вызывает array.push_back(reinterpret_cast<T>(mNodes[n].getChild()))
3354   Вызывает mValueMask.set(n, state)
3355   Вызывает mNodes[n].setValue(value)
3356 Иначе
3357   Вызывает iter->stealNodes(array, value, state)
3360 Если (std::is_same<T, ArrayChildT*>::value)
3360   Вызывает mChildMask.setOff()
3361 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1874880"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3370 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetBackground(const ValueType & oldBackground,const ValueType & newBackground)
```

AST · строки 3370–3385

```
3373 Если (math::isExactlyEqual(oldBackground, newBackground))
3373   Завершает вызов без значения
3374 Цикл — for (Index i = 0; i < NUM_VALUES; ++i)
3375   Если (this->isChildMaskOn(i))
3376     Вызывает mNodes[i].getChild()->resetBackground(oldBackground, newBackground)
3377   Иначе
3377     Если (this->isValueMaskOff(i))
3378       Если (math::isApproxEqual(mNodes[i].getValue(), oldBackground))
3379         Вызывает mNodes[i].setValue(newBackground)
3380       Иначе
3380         Если (math::isApproxEqual(mNodes[i].getValue(), math::negative(oldBackground)))
3381           Вызывает mNodes[i].setValue(math::negative(newBackground))
```

<a id="sym-1874881"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3390 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::hasSameTopology(const InternalNode<OtherChildNodeType,OtherLog2Dim> * other) const
```

AST · строки 3390–3399

```
3393 Если (Log2Dim != OtherLog2Dim || mChildMask != other->mChildMask || mValueMask != other->mValueMask)
3394   Возвращает false
3395 Цикл — for (ChildOnCIter iter = this->cbeginChildOn(); iter; ++iter)
3396   Если (!iter->hasSameTopology(other->mNodes[iter.pos()].getChild()))
3396     Возвращает false
3398 Возвращает true
```

<a id="sym-1874882"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3404 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::resetChildNode(Index i,ChildNodeType * child)
```

AST · строки 3404–3414

```
3406 Вызывает OPENVDB_ASSERT(child)
3407 Если (this->isChildMaskOn(i))
3408   Операция — delete mNodes[i].getChild()
3409 Иначе
3410   Вызывает mChildMask.setOn(i)
3411   Вызывает mValueMask.setOff(i)
3413 Вызывает mNodes[i].setChild(child)
```

<a id="sym-1874883"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3418 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::setChildNode(Index i,ChildNodeType * child)
```

AST · строки 3418–3425

```
3420 Вызывает OPENVDB_ASSERT(child)
3421 Вызывает OPENVDB_ASSERT(mChildMask.isOff(i))
3422 Вызывает mChildMask.setOn(i)
3423 Вызывает mValueMask.setOff(i)
3424 Вызывает mNodes[i].setChild(child)
```

<a id="sym-1874884"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::unsetChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3430 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::unsetChildNode(Index i,const ValueType & value)
```

AST · строки 3430–3440

```
3432 Если (this->isChildMaskOff(i))
3433   Вызывает mNodes[i].setValue(value)
3434   Возвращает nullptr
3436 Объявляет — ChildNodeType* child = mNodes[i].getChild();
3437 Вызывает mChildMask.setOff(i)
3438 Вызывает mNodes[i].setValue(value)
3439 Возвращает child
```

<a id="sym-1874885"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::makeChildNodeEmpty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3445 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::makeChildNodeEmpty(Index n,const ValueType & value)
```

AST · строки 3445–3448

```
3447 Операция — delete this->unsetChildNode(n, value)
```

<a id="sym-1874886"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3452 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildNode(Index n)
```

AST · строки 3452–3456

```
3454 Вызывает OPENVDB_ASSERT(this->isChildMaskOn(n))
3455 Возвращает mNodes[n].getChild()
```

<a id="sym-1874887"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/InternalNode.h, строка 3461 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::InternalNode::getChildNode(Index n) const
```

AST · строки 3461–3465

```
3463 Вызывает OPENVDB_ASSERT(this->isChildMaskOn(n))
3464 Возвращает mNodes[n].getChild()
```

<a id="sym-1874888"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::IteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 32 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::IteratorBase()
```

AST · строки 32–32

```
32 Инициализирует — : mParentNode(nullptr)
32 Пустое тело функции.
```

<a id="sym-1874889"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::IteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 33 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::IteratorBase(const MaskIterT & iter,NodeT * parent)
```

AST · строки 33–33

```
33 Инициализирует — : mParentNode(parent), mMaskIter(iter)
33 Пустое тело функции.
```

<a id="sym-1874890"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::IteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 34 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::IteratorBase(const IteratorBase &)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1874891"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 35 · prototype

```
IteratorBase & openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::operator =(const IteratorBase &)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1874892"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 37 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::operator ==(const IteratorBase & other) const
```

AST · строки 37–40

```
39 Возвращает (mParentNode == other.mParentNode) && (mMaskIter == other.mMaskIter)
```

<a id="sym-1874893"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 41 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::operator !=(const IteratorBase & other) const
```

AST · строки 41–44

```
43 Возвращает !(*this == other)
```

<a id="sym-1874894"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::getParentNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 47 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::getParentNode() const
```

AST · строки 47–47

```
47 Возвращает mParentNode
```

<a id="sym-1874895"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::parent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 50 · function

```
NodeT & openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::parent() const
```

Границы Ctags · строки 50–54

```
52 Если (!mParentNode)
52   Вызывает OPENVDB_THROW(ValueError, "iterator references a null node")
53 Возвращает *mParentNode
```

<a id="sym-1874896"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::offset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 57 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::offset() const
```

Возвращает результат mMaskIter.offset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает mMaskIter.offset()
```

<a id="sym-1874897"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 60 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::pos() const
```

Возвращает результат mMaskIter.offset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает mMaskIter.offset()
```

<a id="sym-1874898"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 63 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::test() const
```

Возвращает результат mMaskIter.test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает mMaskIter.test()
```

<a id="sym-1874899"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 65 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::operator bool() const
```

Возвращает результат this->test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–65

```
65 Возвращает this->test()
```

<a id="sym-1874900"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 68 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::next()
```

Возвращает результат mMaskIter.next без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает mMaskIter.next()
```

<a id="sym-1874901"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 70 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::increment()
```

Передаёт управление mMaskIter.increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает mMaskIter.increment()
```

<a id="sym-1874902"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 72 · function

```
IteratorBase & openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::operator ++()
```

Границы Ctags · строки 72–72

```
72 Вызывает this->increment()
72 Возвращает *this
```

<a id="sym-1874903"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 74 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::increment(Index n)
```

Передаёт управление mMaskIter.increment с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает mMaskIter.increment(n)
```

<a id="sym-1874904"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 78 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::isValueOn() const
```

AST · строки 78–78

```
78 Возвращает parent().isValueMaskOn(this->pos())
```

<a id="sym-1874905"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 81 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::setValueOn(bool on=true) const
```

AST · строки 81–81

```
81 Вызывает parent().setValueMask(this->pos(), on)
```

<a id="sym-1874906"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 86 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::setValueOff() const
```

AST · строки 86–86

```
86 Вызывает parent().mValueMask.setOff(this->pos())
```

<a id="sym-1874907"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 89 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::getCoord() const
```

AST · строки 89–89

```
89 Возвращает parent().offsetToGlobalCoord(this->pos())
```

<a id="sym-1874908"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 91 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IteratorBase::getCoord(Coord & xyz) const
```

AST · строки 91–91

```
91 Записывает в xyz значение this->getCoord()
```

<a id="sym-1874909"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::SparseIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 122 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::SparseIteratorBase()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1874910"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::SparseIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 123 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::SparseIteratorBase(const MaskIterT & iter,NodeT * parent)
```

AST · строки 123–124

```
123 Инициализирует — : IteratorBase<MaskIterT, NodeT>(iter, parent)
124 Пустое тело функции.
```

<a id="sym-1874911"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 128 · prototype

```
ItemT & openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::getItem(Index) const
```

Комментарий исходника

```
@brief Return the item at the given index in the parent node's table.
@note All subclasses must implement this accessor.
```

<a id="sym-1874912"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::setItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 131 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::setItem(Index,const ItemT &) const
```

Комментарий исходника

```
@brief Set the value of the item at the given index in the parent node's table.
@note All non-const iterator subclasses must implement this accessor.
```

<a id="sym-1874913"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 134 · function

```
ItemT & openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::operator *() const
```

Возвращает результат this->getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–134

```
134 Возвращает this->getValue()
```

<a id="sym-1874914"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::operator ->

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 136 · function

```
ItemT * openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::operator ->() const
```

AST с фрагментами · строки 136–136

```
136 Возвращает &(this->operator*())
```

<a id="sym-1874915"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 139 · function

```
ItemT & openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::getValue() const
```

Границы Ctags · строки 139–142

```
141 Возвращает static_cast<const IterT*>(this)->getItem(this->pos())
```

<a id="sym-1874916"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 145 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::setValue(const ItemT & value) const
```

AST · строки 145–149

```
147 Операция — static_assert(!std::is_const<NodeT>::value, "setValue() not allowed for const iterators");
148 Вызывает static_cast<const IterT*>(this)->setItem(this->pos(), value)
```

<a id="sym-1874917"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 156 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::SparseIteratorBase::modifyValue(const ModifyOp & op) const
```

AST · строки 156–161

```
158 Операция — static_assert(!std::is_const<NodeT>::value, "modifyValue() not allowed for const iterators");
160 Вызывает static_cast<const IterT*>(this)->modifyItem(this->pos(), op)
```

<a id="sym-1874918"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::DenseIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 188 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::DenseIteratorBase()
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1874919"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::DenseIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 189 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::DenseIteratorBase(const MaskIterT & iter,NodeT * parent)
```

AST · строки 189–190

```
189 Инициализирует — : IteratorBase<MaskIterT, NodeT>(iter, parent)
190 Пустое тело функции.
```

<a id="sym-1874920"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::getItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 196 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::getItem(Index,SetItemT * & child,NonConstValueType & value) const
```

Комментарий исходника

```
@brief Return @c true if the item at the given index in the parent node's table
is a set value and return either the set value in @a child or the unset value
in @a value.
@note All subclasses must implement this accessor.
```

<a id="sym-1874921"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::setItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 199 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::setItem(Index,SetItemT *) const
```

Комментарий исходника

```
@brief Set the value of the item at the given index in the parent node's table.
@note All non-const iterator subclasses must implement this accessor.
```

<a id="sym-1874922"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::unsetItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 202 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::unsetItem(Index,const UnsetItemT &) const
```

Комментарий исходника

```
@brief "Unset" the value of the item at the given index in the parent node's table.
@note All non-const iterator subclasses must implement this accessor.
```

<a id="sym-1874923"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::isChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 205 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::isChildNode() const
```

AST · строки 205–205

```
205 Возвращает this->parent().isChildMaskOn(this->pos())
```

<a id="sym-1874924"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 209 · function

```
SetItemT * openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::probeChild(NonConstValueType & value) const
```

AST · строки 209–214

```
211 Объявляет — SetItemT* child = nullptr;
212 Вызывает static_cast<const IterT*>(this)->getItem(this->pos(), child, value)
213 Возвращает child
```

<a id="sym-1874925"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 218 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::probeChild(SetItemT * & child,NonConstValueType & value) const
```

AST · строки 218–222

```
220 Записывает в child значение probeChild(value)
221 Возвращает (child != nullptr)
```

<a id="sym-1874926"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 226 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::probeValue(NonConstValueType & value) const
```

AST · строки 226–232

```
228 Объявляет — SetItemT* child = nullptr;
229 Объявляет — const bool isChild = static_cast<const IterT*>(this)-> // static polymorphism getItem(this->pos(), child, value);
231 Возвращает !isChild
```

<a id="sym-1874927"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::setChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 236 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::setChild(SetItemT * child) const
```

AST · строки 236–239

```
238 Вызывает static_cast<const IterT*>(this)->setItem(this->pos(), child)
```

<a id="sym-1874928"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Iterator.h, строка 243 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DenseIteratorBase::setValue(const UnsetItemT & value) const
```

AST · строки 243–246

```
245 Вызывает static_cast<const IterT*>(this)->unsetItem(this->pos(), value)
```

<a id="sym-1874929"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::FileInfo::FileInfo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 42 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::FileInfo::FileInfo()
```

AST · строки 42–42

```
42 Инициализирует — : bufpos(0) , maskpos(0)
42 Пустое тело функции.
```

<a id="sym-1874930"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 51 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer()
```

AST · строки 51–56

```
51 Инициализирует — : mData(new ValueType[SIZE])
53 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
54   Записывает в mOutOfCore значение 0
```

<a id="sym-1874931"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 58 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer(const ValueType &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874959)

Комментарий исходника

```
Construct a buffer populated with the specified value.
```

<a id="sym-1874932"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 60 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer(const LeafBuffer &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1875.md#sym-1874961) · [вариант 2](symbols-1875.md#sym-1874979)

Комментарий исходника

```
Copy constructor
```

<a id="sym-1874933"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 62 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer(PartialCreate,const ValueType &)
```

AST · строки 62–67

```
62 Инициализирует — : mData(nullptr)
64 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
65   Записывает в mOutOfCore значение 0
```

<a id="sym-1874934"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::~LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 69 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::~LeafBuffer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1875.md#sym-1874960) · [вариант 2](symbols-1875.md#sym-1874980)

Комментарий исходника

```
Destructor
```

<a id="sym-1874935"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::isOutOfCore

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 72 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::isOutOfCore() const
```

AST · строки 72–79

```
74 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
75   Возвращает bool(mOutOfCore)
76   Ветка препроцессора — #else
77     Возвращает false
```

<a id="sym-1874936"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 81 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::empty() const
```

AST · строки 81–81

```
81 Возвращает !mData || this->isOutOfCore()
```

<a id="sym-1874937"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::allocate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 83 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::allocate()
```

AST · строки 83–83

```
83 Если (mData == nullptr)
83   Записывает в mData значение new ValueType[SIZE]
83 Возвращает true
```

<a id="sym-1874938"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::enableOutOfCore

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 87 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::enableOutOfCore(SharedPtr<io::StreamMetadata> & meta,const std::streamoff & bufpos,io::MappedFile::Ptr & mappedFile,const std::streamoff & maskpos)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874964)

Комментарий исходника

```
Enable out-of-core in the LeafBuffer.
```

<a id="sym-1874939"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 92 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::fill(const ValueType &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874965)

Комментарий исходника

```
Populate this buffer with a constant value.
```

<a id="sym-1874940"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 95 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::getValue(Index i) const
```

Возвращает результат this->at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–95

```
95 Возвращает this->at(i)
```

<a id="sym-1874941"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 97 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator [](Index i) const
```

Возвращает результат this->at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает this->at(i)
```

<a id="sym-1874942"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 99 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::setValue(Index i,const ValueType &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874962)

Комментарий исходника

```
Set the i'th value of this buffer to the specified value.
```

<a id="sym-1874943"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 102 · prototype

```
LeafBuffer & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator =(const LeafBuffer &)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874982)

Комментарий исходника

```
Copy the other buffer's values into this buffer.
```

<a id="sym-1874944"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 106 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator ==(const LeafBuffer &) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1875.md#sym-1874966) · [вариант 2](symbols-1875.md#sym-1874985)

Комментарий исходника

```
@brief Return @c true if the contents of the other buffer
exactly equal the contents of this buffer.
```

<a id="sym-1874945"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 109 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator !=(const LeafBuffer & other) const
```

AST · строки 109–109

```
109 Возвращает !(other == *this)
```

<a id="sym-1874946"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::swap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 112 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::swap(LeafBuffer &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1875.md#sym-1874967) · [вариант 2](symbols-1875.md#sym-1874988)

Комментарий исходника

```
Exchange this buffer's values with the other buffer's values.
```

<a id="sym-1874947"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 115 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsage() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1875.md#sym-1874968) · [вариант 2](symbols-1875.md#sym-1874989)

Комментарий исходника

```
Return the memory footprint of this buffer in bytes.
```

<a id="sym-1874948"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 116 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsageIfLoaded() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1875.md#sym-1874969) · [вариант 2](symbols-1875.md#sym-1874990)

<a id="sym-1874949"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 118 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::size()
```

AST · строки 118–118

```
118 Возвращает SIZE
```

<a id="sym-1874950"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 123 · prototype

```
const ValueType * openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data() const
```

Комментарий исходника

```
@brief Return a const pointer to the array of voxel values.
@details This method guarantees that the buffer is allocated and loaded.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874951"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 127 · prototype

```
ValueType * openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data()
```

[Разбор связанной реализации](symbols-1875.md#sym-1874971)

Комментарий исходника

```
@brief Return a pointer to the array of voxel values.
@details This method guarantees that the buffer is allocated and loaded.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1874952"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::at

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 131 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::at(Index i) const
```

Комментарий исходника

```
If this buffer is empty, return zero, otherwise return the value at index @ i.
```

<a id="sym-1874953"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 138 · function

```
ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator [](Index i)
```

Границы Ctags · строки 138–138

```
138 Возвращает const_cast<ValueType&>(this->at(i))
```

<a id="sym-1874954"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::deallocate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 140 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::deallocate()
```

[Разбор связанной реализации](symbols-1875.md#sym-1874973)

<a id="sym-1874955"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::setOutOfCore

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 142 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::setOutOfCore(bool b)
```

AST · строки 142–148

```
144 Операция — (void) b
145 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
146   Записывает в mOutOfCore значение b
```

<a id="sym-1874956"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::loadValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 151 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::loadValues() const
```

AST · строки 151–156

```
153 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
154   Если (this->isOutOfCore())
154     Вызывает this->doLoad()
```

<a id="sym-1874957"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::doLoad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 157 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::doLoad() const
```

[Разбор связанной реализации](symbols-1875.md#sym-1874974)

<a id="sym-1874958"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::detachFromFile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 158 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::detachFromFile()
```

[Разбор связанной реализации](symbols-1875.md#sym-1874975)

<a id="sym-1874959"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 185 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer(const ValueType & val)
```

AST · строки 185–192

```
186 Инициализирует — : mData(new ValueType[SIZE])
188 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
189   Записывает в mOutOfCore значение 0
191 Вызывает this->fill(val)
```

<a id="sym-1874960"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::~LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 197 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::~LeafBuffer()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

AST · строки 197–208

```
199 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
200   Если (this->isOutOfCore())
201     Вызывает this->detachFromFile()
202   Иначе
203     Вызывает this->deallocate()
205   Ветка препроцессора — #else
206     Вызывает this->deallocate()
```

<a id="sym-1874961"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 213 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer(const LeafBuffer & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

AST с фрагментами · строки 213–234

```
214 Инициализирует — : mData(nullptr) #ifdef OPENVDB_USE_DELAYED_LOADING , mOutOfCore(other.mOutOfCore.load())
219 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
220   Если (other.isOutOfCore())
221     Записывает в mFileInfo значение new FileInfo(*other.mFileInfo)
222   Иначе
223     Операция — #endif
224     Если (other.mData != nullptr)
225       Вызывает this->allocate()
226       Объявляет — ValueType* target = mData;
227       Объявляет — const ValueType* source = other.mData;
228       Объявляет — Index n = SIZE;
229       Цикл с условием — while (n--)
229         Записывает в *target++ значение *source++
231     Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
```

<a id="sym-1874962"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 239 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::setValue(Index i,const ValueType & val)
```

AST · строки 239–244

```
241 Вызывает OPENVDB_ASSERT(i < SIZE)
242 Вызывает this->loadValues()
243 Если (mData)
243   Записывает в mData[i] значение val
```

<a id="sym-1874963"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 249 · function

```
LeafBuffer<T,Log2Dim> & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator =(const LeafBuffer & other)
```

AST с фрагментами · строки 249–276

```
251 Если (&other != this)
252   Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
253     Если (this->isOutOfCore())
254       Вызывает this->detachFromFile()
255     Иначе
256       Если (other.isOutOfCore())
256         Вызывает this->deallocate()
258     Если (other.isOutOfCore())
259       Вызывает mOutOfCore.store(other.mOutOfCore.load(std::memory_order_acquire), std::memory_order_release)
261       Записывает в mFileInfo значение new FileInfo(*other.mFileInfo)
262     Иначе
263       Операция — #endif
264       Если (other.mData != nullptr)
265         Вызывает this->allocate()
266         Объявляет — ValueType* target = mData;
267         Объявляет — const ValueType* source = other.mData;
268         Объявляет — Index n = SIZE;
269         Цикл с условием — while (n--)
269           Записывает в *target++ значение *source++
271       Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
275 Возвращает *this
```

<a id="sym-1874964"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::enableOutOfCore

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 280 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::enableOutOfCore(SharedPtr<io::StreamMetadata> & meta,const std::streamoff & bufpos,io::MappedFile::Ptr & mappedFile,const std::streamoff & maskpos)
```

AST · строки 280–290

```
284 Вызывает this->setOutOfCore(true)
285 Записывает в mFileInfo значение new FileInfo
286 Записывает в mFileInfo->meta значение meta
287 Записывает в mFileInfo->bufpos значение bufpos
288 Записывает в mFileInfo->mapping значение mappedFile
289 Записывает в mFileInfo->maskpos значение maskpos
```

<a id="sym-1874965"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 295 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::fill(const ValueType & val)
```

AST · строки 295–303

```
297 Вызывает this->detachFromFile()
298 Если (mData != nullptr)
299   Объявляет — ValueType* target = mData;
300   Объявляет — Index n = SIZE;
301   Цикл с условием — while (n--)
301     Записывает в *target++ значение val
```

<a id="sym-1874966"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 308 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator ==(const LeafBuffer & other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

AST · строки 308–318

```
310 Вызывает this->loadValues()
311 Вызывает other.loadValues()
312 Объявляет — const ValueType *target = mData, *source = other.mData;
313 Если (!target && !source)
313   Возвращает true
314 Если (!target || !source)
314   Возвращает false
315 Объявляет — Index n = SIZE;
316 Цикл с условием — while (n && math::isExactlyEqual(*target++, *source++))
316   Операция — --n
317 Возвращает n == 0
```

<a id="sym-1874967"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::swap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 323 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::swap(LeafBuffer & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

AST · строки 323–335

```
325 Вызывает std::swap(mData, other.mData)
326 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
331   Объявляет — auto tmp = other.mOutOfCore.load(std::memory_order_acquire);
332   Записывает в tmp значение mOutOfCore.exchange(std::move(tmp))
333   Вызывает other.mOutOfCore.store(std::move(tmp), std::memory_order_release)
```

<a id="sym-1874968"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 340 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsage() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

AST с фрагментами · строки 340–352

```
342 Объявляет — size_t n = sizeof(*this);
343 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
344   Если (this->isOutOfCore())
344     Обновляет n операцией += с sizeof(FileInfo)
345   Иначе
346     Операция — #endif
347     Если (mData)
347       Обновляет n операцией += с SIZE * sizeof(ValueType)
348     Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
351 Возвращает static_cast<Index>(n)
```

<a id="sym-1874969"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 357 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsageIfLoaded() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

AST · строки 357–362

```
359 Объявляет — size_t n = sizeof(*this);
360 Обновляет n операцией += с SIZE * sizeof(ValueType)
361 Возвращает static_cast<Index>(n)
```

<a id="sym-1874970"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 367 · function

```
const typename LeafBuffer<T,Log2Dim>::ValueType * openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data() const
```

AST · строки 367–379

```
369 Вызывает this->loadValues()
370 Если (mData == nullptr)
371   Объявляет — LeafBuffer* self = const_cast<LeafBuffer*>(this);
372   Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
374     Объявляет — tbb::spin_mutex::scoped_lock lock(self->mMutex);
376   Если (mData == nullptr)
376     Записывает в self->mData значение new ValueType[SIZE]
378 Возвращает mData
```

<a id="sym-1874971"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 383 · function

```
LeafBuffer<T,Log2Dim>::ValueType * openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data()
```

AST · строки 383–394

```
385 Вызывает this->loadValues()
386 Если (mData == nullptr)
387   Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
389     Объявляет — tbb::spin_mutex::scoped_lock lock(mMutex);
391   Если (mData == nullptr)
391     Записывает в mData значение new ValueType[SIZE]
393 Возвращает mData
```

<a id="sym-1874972"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::at

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 399 · function

```
const typename LeafBuffer<T,Log2Dim>::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::at(Index i) const
```

AST · строки 399–407

```
401 Объявляет — static const ValueType sZero = zeroVal<T>();
402 Вызывает OPENVDB_ASSERT(i < SIZE)
403 Вызывает this->loadValues()
406 Если (mData)
406   Возвращает mData[i]
406 Иначе
406   Возвращает sZero
```

<a id="sym-1874973"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::deallocate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 412 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::deallocate()
```

AST · строки 412–424

```
415 Если (mData != nullptr)
416   Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
417     Если (this->isOutOfCore())
417       Возвращает false
419   Операция — delete[] mData
420   Записывает в mData значение nullptr
421   Возвращает true
423 Возвращает false
```

<a id="sym-1874974"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::doLoad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 429 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::doLoad() const
```

AST · строки 429–464

```
431 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
432   Если (!this->isOutOfCore())
432     Завершает вызов без значения
434   Объявляет — LeafBuffer<T, Log2Dim>* self = const_cast<LeafBuffer<T, Log2Dim>*>(this);
438   Объявляет — tbb::spin_mutex::scoped_lock lock(self->mMutex);
439   Если (!this->isOutOfCore())
439     Завершает вызов без значения
441   Объявляет — std::unique_ptr<FileInfo> info(self->mFileInfo);
442   Вызывает OPENVDB_ASSERT(info.get() != nullptr)
443   Вызывает OPENVDB_ASSERT(info->mapping.get() != nullptr)
444   Вызывает OPENVDB_ASSERT(info->meta.get() != nullptr)
447   Записывает в self->mData значение nullptr
448   Вызывает self->allocate()
450   Объявляет — SharedPtr<std::streambuf> buf = info->mapping->createBuffer();
451   Объявляет — std::istream is(buf.get());
453   Вызывает io::setStreamMetadataPtr(is, info->meta, /*transfer=*/true)
455   Объявляет — NodeMaskType mask;
456   Вызывает is.seekg(info->maskpos)
457   Вызывает mask.load(is)
459   Вызывает is.seekg(info->bufpos)
460   Вызывает io::readCompressedValues(is, self->mData, SIZE, mask, io::getHalfFloat(is))
462   Вызывает self->setOutOfCore(false)
```

<a id="sym-1874975"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::detachFromFile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 469 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::detachFromFile()
```

AST · строки 469–480

```
471 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
472   Если (this->isOutOfCore())
473     Операция — delete mFileInfo
474     Записывает в mFileInfo значение nullptr
475     Вызывает this->setOutOfCore(false)
476     Возвращает true
479 Возвращает false
```

<a id="sym-1874976"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 502 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer()
```

AST · строки 502–502

```
502 Пустое тело функции.
```

<a id="sym-1874977"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 503 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer(bool on)
```

AST · строки 503–503

```
503 Инициализирует — : mData(on)
503 Пустое тело функции.
```

<a id="sym-1874978"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 504 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer(const NodeMaskType & other)
```

AST · строки 504–504

```
504 Инициализирует — : mData(other)
504 Пустое тело функции.
```

<a id="sym-1874979"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 505 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::LeafBuffer(const LeafBuffer & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

AST · строки 505–505

```
505 Инициализирует — : mData(other.mData)
505 Пустое тело функции.
```

<a id="sym-1874980"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::~LeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 506 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::~LeafBuffer()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

AST · строки 506–506

```
506 Пустое тело функции.
```

<a id="sym-1874981"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 507 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::fill(bool val)
```

Передаёт управление mData.set с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 507–507

```
507 Вызывает mData.set(val)
```

<a id="sym-1874982"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 508 · function

```
LeafBuffer & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator =(const LeafBuffer & b)
```

Границы Ctags · строки 508–508

```
508 Если (&b != this)
508   Записывает в mData значение b.mData
508 Возвращает *this
```

<a id="sym-1874983"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 510 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::getValue(Index i) const
```

Границы Ctags · строки 510–516

```
512 Вызывает OPENVDB_ASSERT(i < SIZE)
515 Если (mData.isOn(i))
515   Возвращает sOn
515 Иначе
515   Возвращает sOff
```

<a id="sym-1874984"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 517 · function

```
const bool & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator [](Index i) const
```

Возвращает результат this->getValue с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 517–517

```
517 Возвращает this->getValue(i)
```

<a id="sym-1874985"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 519 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator ==(const LeafBuffer & other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

Результат определяет оператор == для левого операнда mData и правого операнда other.mData.

AST · строки 519–519

```
519 Возвращает mData == other.mData
```

<a id="sym-1874986"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 520 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::operator !=(const LeafBuffer & other) const
```

Результат определяет оператор != для левого операнда mData и правого операнда other.mData.

AST · строки 520–520

```
520 Возвращает mData != other.mData
```

<a id="sym-1874987"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 522 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::setValue(Index i,bool val)
```

AST · строки 522–522

```
522 Вызывает OPENVDB_ASSERT(i < SIZE)
522 Вызывает mData.set(i, val)
```

<a id="sym-1874988"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::swap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 524 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::swap(LeafBuffer & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

AST · строки 524–524

```
524 Если (&other != this)
524   Вызывает std::swap(mData, other.mData)
```

<a id="sym-1874989"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 526 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsage() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–526

```
526 Возвращает sizeof(*this)
```

<a id="sym-1874990"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 527 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::memUsageIfLoaded() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_TREE_LEAFBUFFER_HAS_BEEN_INCLUDED
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает sizeof(*this)
```

<a id="sym-1874991"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 528 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::size()
```

AST · строки 528–528

```
528 Возвращает SIZE
```

<a id="sym-1874992"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 532 · function

```
WordType * openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data()
```

AST · строки 532–532

```
532 Возвращает &(mData.template getWord<WordType>(0))
```

<a id="sym-1874993"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 535 · function

```
const WordType * openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::data() const
```

AST · строки 535–535

```
535 Возвращает const_cast<LeafBuffer*>(this)->data()
```

<a id="sym-1874994"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::storage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafBuffer.h, строка 538 · function

```
const NodeMaskType & openvdb::OPENVDB_VERSION_NAME::tree::LeafBuffer::storage() const
```

Границы Ctags · строки 538–538

```
538 Возвращает mData
```

<a id="sym-1874995"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManagerImpl::doSwapLeafBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 60 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafManagerImpl::doSwapLeafBuffer(const RangeT & r,size_t auxBufferIdx,LeafT ** leafs,BufT * bufs,size_t bufsPerLeaf)
```

AST · строки 60–66

```
63 Цикл — for (size_t n = r.begin(), m = r.end(), N = bufsPerLeaf; n != m; ++n)
64   Вызывает leafs[n]->swap(bufs[n * N + auxBufferIdx])
```

<a id="sym-1874996"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 108 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::Iterator(const LeafRange & range,size_t pos)
```

AST · строки 108–111

```
108 Инициализирует — : mRange(range), mPos(pos)
110 Вызывает OPENVDB_ASSERT(this->isValid())
```

<a id="sym-1874997"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 112 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::Iterator(const Iterator &)
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1874998"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 113 · prototype

```
Iterator & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator =(const Iterator &)
```

Явное объявление · строки 113–113

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1874999"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 115 · function

```
Iterator & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator ++()
```

Границы Ctags · строки 115–115

```
115 Операция — ++mPos
115 Возвращает *this
```

<a id="sym-1875000"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/LeafManager.h, строка 117 · function

```
LeafType & openvdb::OPENVDB_VERSION_NAME::tree::LeafManager::LeafRange::Iterator::operator *() const
```

Возвращает результат mRange.mLeafManager.leaf с аргументами mPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 117–117

```
117 Возвращает mRange.mLeafManager.leaf(mPos)
```

