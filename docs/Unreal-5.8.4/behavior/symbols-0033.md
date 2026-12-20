# Записи 32001–33000

[По модулям](README.md) · [Предыдущий том](symbols-0032.md) · [Следующий том](symbols-0034.md)

<a id="sym-32001"></a>

## acl::acl_impl::track_bit_rate::track_bit_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 65 · function

```
acl::acl_impl::track_bit_rate::track_bit_rate()
```

AST · строки 65–65

```
65 Инициализирует — : qvv{k_invalid_bit_rate, k_invalid_bit_rate, k_invalid_bit_rate}
65 Пустое тело функции.
```

<a id="sym-32002"></a>

## acl::acl_impl::track_list_context::track_list_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 88 · prototype

```
acl::acl_impl::track_list_context::track_list_context()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32003"></a>

## acl::acl_impl::track_list_context::~track_list_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 90 · function

```
acl::acl_impl::track_list_context::~track_list_context()
```

AST · строки 90–103

```
92 Если (allocator != nullptr)
94   Вызывает deallocate_type_array(*allocator, range_list, num_tracks)
96   Объявляет — const bitset_description bitset_desc = bitset_description::make_from_num_bits(num_tracks);
97   Вызывает deallocate_type_array(*allocator, constant_tracks_bitset, bitset_desc.get_size())
99   Вызывает deallocate_type_array(*allocator, bit_rate_list, num_tracks)
101   Вызывает deallocate_type_array(*allocator, track_output_indices, num_output_tracks)
```

<a id="sym-32004"></a>

## acl::acl_impl::track_list_context::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 105 · function

```
bool acl::acl_impl::track_list_context::is_valid() const
```

Результат определяет оператор != для левого операнда allocator и правого операнда nullptr.

AST · строки 105–105

```
105 Возвращает allocator != nullptr
```

<a id="sym-32005"></a>

## acl::acl_impl::track_list_context::is_constant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 106 · function

```
bool acl::acl_impl::track_list_context::is_constant(uint32_t track_index) const
```

AST · строки 106–106

```
106 Возвращает bitset_test(constant_tracks_bitset, bitset_description::make_from_num_bits(num_tracks), track_index)
```

<a id="sym-32006"></a>

## acl::acl_impl::track_list_context::track_list_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 108 · prototype

```
acl::acl_impl::track_list_context::track_list_context(const track_list_context &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32007"></a>

## acl::acl_impl::track_list_context::track_list_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 109 · prototype

```
acl::acl_impl::track_list_context::track_list_context(track_list_context &&)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32008"></a>

## acl::acl_impl::track_list_context::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 110 · prototype

```
track_list_context & acl::acl_impl::track_list_context::operator =(const track_list_context &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32009"></a>

## acl::acl_impl::track_list_context::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 111 · prototype

```
track_list_context & acl::acl_impl::track_list_context::operator =(track_list_context &&)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32010"></a>

## acl::acl_impl::copy_and_promote_track_list

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 115 · function

```
track_array acl::acl_impl::copy_and_promote_track_list(iallocator & allocator,const track_array & ref_track_list,bool & out_are_samples_valid)
```

AST · строки 115–208

```
117 Объявляет — using namespace rtm;
119 Объявляет — const uint32_t num_tracks = ref_track_list.get_num_tracks();
120 Объявляет — const uint32_t num_samples = ref_track_list.get_num_samples_per_track();
121 Объявляет — const float sample_rate = ref_track_list.get_sample_rate();
122 Объявляет — bool are_samples_valid = true;
124 Объявляет — track_array out_track_list(allocator, num_tracks);
126 Цикл — for (uint32_t track_index = 0; track_index < num_tracks; ++track_index)
128   Объявляет — const track& ref_track = ref_track_list[track_index];
129   Объявляет — track& out_track = out_track_list[track_index];
131   Выбор ветви — switch (ref_track.get_type())
133     Ветка track_type8::float1f
135       Объявляет — const track_float1f& typed_ref_track = track_cast<const track_float1f>(ref_track);
136       Объявляет — track_vector4f track = track_vector4f::make_reserve(ref_track.get_description<track_desc_scalarf>(), allocator, num_samples, sample_rate);
137       Цикл — for (uint32_t sample_index = 0; sample_index < num_samples; ++sample_index)
139         Объявляет — const vector4f sample = vector_load1(&typed_ref_track[sample_index]);
140         Обновляет are_samples_valid операцией &= с scalar_is_finite(scalarf(vector_get_x(sample)))
141         Записывает в track[sample_index] значение sample
143       Записывает в out_track значение std::move(track)
144       Выходит из ближайшего цикла или switch — break;
146     Ветка track_type8::float2f
148       Объявляет — const track_float2f& typed_ref_track = track_cast<const track_float2f>(ref_track);
149       Объявляет — track_vector4f track = track_vector4f::make_reserve(ref_track.get_description<track_desc_scalarf>(), allocator, num_samples, sample_rate);
150       Цикл — for (uint32_t sample_index = 0; sample_index < num_samples; ++sample_index)
152         Объявляет — const vector4f sample = vector_load2(&typed_ref_track[sample_index]);
153         Обновляет are_samples_valid операцией &= с vector_is_finite2(sample)
154         Записывает в track[sample_index] значение sample
156       Записывает в out_track значение std::move(track)
157       Выходит из ближайшего цикла или switch — break;
159     Ветка track_type8::float3f
161       Объявляет — const track_float3f& typed_ref_track = track_cast<const track_float3f>(ref_track);
162       Объявляет — track_vector4f track = track_vector4f::make_reserve(ref_track.get_description<track_desc_scalarf>(), allocator, num_samples, sample_rate);
163       Цикл — for (uint32_t sample_index = 0; sample_index < num_samples; ++sample_index)
165         Объявляет — const vector4f sample = vector_load3(&typed_ref_track[sample_index]);
166         Обновляет are_samples_valid операцией &= с vector_is_finite3(sample)
167         Записывает в track[sample_index] значение sample
169       Записывает в out_track значение std::move(track)
170       Выходит из ближайшего цикла или switch — break;
172     Ветка track_type8::float4f
174       Объявляет — const track_float4f& typed_ref_track = track_cast<const track_float4f>(ref_track);
175       Объявляет — track_vector4f track = track_vector4f::make_reserve(ref_track.get_description<track_desc_scalarf>(), allocator, num_samples, sample_rate);
176       Цикл — for (uint32_t sample_index = 0; sample_index < num_samples; ++sample_index)
178         Объявляет — const vector4f sample = vector_load(&typed_ref_track[sample_index]);
179         Обновляет are_samples_valid операцией &= с vector_is_finite(sample)
180         Записывает в track[sample_index] значение sample
182       Записывает в out_track значение std::move(track)
183       Выходит из ближайшего цикла или switch — break;
185     Ветка track_type8::vector4f
187       Объявляет — const track_vector4f& typed_ref_track = track_cast<const track_vector4f>(ref_track);
188       Объявляет — track_vector4f track = track_vector4f::make_reserve(ref_track.get_description<track_desc_scalarf>(), allocator, num_samples, sample_rate);
189       Цикл — for (uint32_t sample_index = 0; sample_index < num_samples; ++sample_index)
191         Объявляет — const vector4f sample = typed_ref_track[sample_index];
192         Обновляет are_samples_valid операцией &= с vector_is_finite(sample)
193         Записывает в track[sample_index] значение sample
195       Записывает в out_track значение std::move(track)
196       Выходит из ближайшего цикла или switch — break;
198     Ветка track_type8::qvvf
199     Ветка default
200       Вызывает ACL_ASSERT(false, "Unexpected track type")
201       Записывает в are_samples_valid значение false
202       Выходит из ближайшего цикла или switch — break;
206 Записывает в out_are_samples_valid значение are_samples_valid
207 Возвращает out_track_list
```

<a id="sym-32011"></a>

## acl::acl_impl::create_output_track_mapping

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 210 · function

```
uint32_t * acl::acl_impl::create_output_track_mapping(iallocator & allocator,const track_array & track_list,uint32_t & out_num_output_tracks)
```

AST · строки 210–231

```
212 Объявляет — const uint32_t num_tracks = track_list.get_num_tracks();
213 Объявляет — uint32_t num_output_tracks = num_tracks;
214 Цикл — for (uint32_t track_index = 0; track_index < num_tracks; ++track_index)
216   Объявляет — const uint32_t output_index = track_list[track_index].get_output_index();
217   Если (output_index == k_invalid_track_index)
218     Операция — num_output_tracks--
221 Объявляет — uint32_t* output_indices = allocate_type_array<uint32_t>(allocator, num_output_tracks);
222 Цикл — for (uint32_t track_index = 0; track_index < num_tracks; ++track_index)
224   Объявляет — const uint32_t output_index = track_list[track_index].get_output_index();
225   Если (output_index != k_invalid_track_index)
226     Записывает в output_indices[output_index] значение track_index
229 Записывает в out_num_output_tracks значение num_output_tracks
230 Возвращает output_indices
```

<a id="sym-32012"></a>

## acl::acl_impl::initialize_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_list_context.h, строка 233 · function

```
bool acl::acl_impl::initialize_context(iallocator & allocator,const track_array & track_list,track_list_context & context)
```

AST · строки 233–256

```
235 Вызывает ACL_ASSERT(track_list.is_valid().empty(), "Invalid track list")
236 Вызывает ACL_ASSERT(!context.is_valid(), "Context already initialized")
238 Объявляет — bool are_samples_valid = true;
240 Записывает в context.allocator значение &allocator
241 Записывает в context.reference_list значение &track_list
242 Записывает в context.track_list значение copy_and_promote_track_list(allocator, track_list, are_samples_valid)
243 Записывает в context.range_list значение nullptr
244 Записывает в context.constant_tracks_bitset значение nullptr
245 Записывает в context.track_output_indices значение nullptr
246 Записывает в context.num_tracks значение track_list.get_num_tracks()
247 Записывает в context.num_output_tracks значение 0
248 Записывает в context.num_samples значение track_list.get_num_samples_per_track()
249 Записывает в context.sample_rate значение track_list.get_sample_rate()
250 Записывает в context.duration значение track_list.get_finite_duration()
251 Записывает в context.looping_policy значение track_list.get_looping_policy()
253 Записывает в context.track_output_indices значение create_output_track_mapping(allocator, track_list, context.num_output_tracks)
255 Возвращает are_samples_valid
```

<a id="sym-32013"></a>

## acl::acl_impl::scalarf_range::scalarf_range

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 56 · function

```
acl::acl_impl::scalarf_range::scalarf_range()
```

AST · строки 56–56

```
56 Инициализирует — : m_min(), m_extent()
56 Пустое тело функции.
```

<a id="sym-32014"></a>

## acl::acl_impl::scalarf_range::scalarf_range

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 57 · function

```
acl::acl_impl::scalarf_range::scalarf_range(rtm::vector4f_arg0 min,rtm::vector4f_arg1 extent)
```

AST · строки 57–57

```
57 Инициализирует — : m_min(min), m_extent(extent)
57 Пустое тело функции.
```

<a id="sym-32015"></a>

## acl::acl_impl::scalarf_range::from_min_max

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 59 · function

```
scalarf_range RTM_SIMD_CALL acl::acl_impl::scalarf_range::from_min_max(rtm::vector4f_arg0 min,rtm::vector4f_arg1 max)
```

AST · строки 59–59

```
59 Возвращает scalarf_range(min, rtm::vector_sub(max, min))
```

<a id="sym-32016"></a>

## acl::acl_impl::scalarf_range::from_min_extent

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 60 · function

```
scalarf_range RTM_SIMD_CALL acl::acl_impl::scalarf_range::from_min_extent(rtm::vector4f_arg0 min,rtm::vector4f_arg1 extent)
```

Возвращает результат scalarf_range с аргументами min, extent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает scalarf_range(min, extent)
```

<a id="sym-32017"></a>

## acl::acl_impl::scalarf_range::get_min

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 62 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::scalarf_range::get_min() const
```

AST · строки 62–62

```
62 Возвращает m_min
```

<a id="sym-32018"></a>

## acl::acl_impl::scalarf_range::get_max

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 63 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::scalarf_range::get_max() const
```

Возвращает результат rtm::vector_add с аргументами m_min, m_extent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает rtm::vector_add(m_min, m_extent)
```

<a id="sym-32019"></a>

## acl::acl_impl::scalarf_range::get_center

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 65 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::scalarf_range::get_center() const
```

AST · строки 65–65

```
65 Возвращает rtm::vector_add(m_min, rtm::vector_mul(m_extent, 0.5F))
```

<a id="sym-32020"></a>

## acl::acl_impl::scalarf_range::get_extent

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 66 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::scalarf_range::get_extent() const
```

AST · строки 66–66

```
66 Возвращает m_extent
```

<a id="sym-32021"></a>

## acl::acl_impl::scalarf_range::is_constant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 68 · function

```
bool acl::acl_impl::scalarf_range::is_constant(float threshold) const
```

AST · строки 68–68

```
68 Возвращает rtm::vector_all_less_than(rtm::vector_abs(m_extent), rtm::vector_set(threshold))
```

<a id="sym-32022"></a>

## acl::acl_impl::track_range::track_range

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 77 · function

```
acl::acl_impl::track_range::track_range()
```

AST · строки 77–77

```
77 Инициализирует — : range(), category(track_category8::scalarf)
77 Пустое тело функции.
```

<a id="sym-32023"></a>

## acl::acl_impl::track_range::track_range

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 78 · function

```
acl::acl_impl::track_range::track_range(const scalarf_range & range_)
```

AST · строки 78–78

```
78 Инициализирует — : range(range_), category(track_category8::scalarf)
78 Пустое тело функции.
```

<a id="sym-32024"></a>

## acl::acl_impl::track_range::is_constant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 80 · function

```
bool acl::acl_impl::track_range::is_constant(float threshold) const
```

AST · строки 80–92

```
82 Выбор ветви — switch (category)
84   Ветка track_category8::scalarf
84     Возвращает range.scalarf.is_constant(threshold)
85   Ветка track_category8::scalard
86   Ветка track_category8::transformf
87   Ветка track_category8::transformd
88   Ветка default
89     Вызывает ACL_ASSERT(false, "Invalid track category")
90     Возвращает false
```

<a id="sym-32025"></a>

## acl::acl_impl::track_range::range_union::range_union

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 99 · function

```
acl::acl_impl::track_range::range_union::range_union()
```

AST · строки 99–99

```
99 Инициализирует — : scalarf(scalarf_range::from_min_extent(rtm::vector_zero(), rtm::vector_zero()))
99 Пустое тело функции.
```

<a id="sym-32026"></a>

## acl::acl_impl::track_range::range_union::range_union

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range.h, строка 100 · function

```
acl::acl_impl::track_range::range_union::range_union(const scalarf_range & range)
```

AST · строки 100–100

```
100 Инициализирует — : scalarf(range)
100 Пустое тело функции.
```

<a id="sym-32027"></a>

## acl::acl_impl::extract_scalarf_range

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range_impl.h, строка 44 · function

```
scalarf_range acl::acl_impl::extract_scalarf_range(const track & track)
```

AST · строки 44–63

```
46 Объявляет — using namespace rtm;
48 Объявляет — vector4f min = rtm::vector_set(1e10F);
49 Объявляет — vector4f max = rtm::vector_set(-1e10F);
51 Объявляет — const uint32_t num_samples = track.get_num_samples();
52 Объявляет — const track_vector4f& typed_track = track_cast<const track_vector4f>(track);
54 Цикл — for (uint32_t sample_index = 0; sample_index < num_samples; ++sample_index)
56   Объявляет — const vector4f sample = typed_track[sample_index];
58   Записывает в min значение vector_min(min, sample)
59   Записывает в max значение vector_max(max, sample)
62 Возвращает scalarf_range::from_min_max(min, max)
```

<a id="sym-32028"></a>

## acl::acl_impl::extract_track_ranges

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_range_impl.h, строка 65 · function

```
void acl::acl_impl::extract_track_ranges(track_list_context & context)
```

AST · строки 65–88

```
67 Вызывает ACL_ASSERT(context.is_valid(), "Invalid context")
69 Записывает в context.range_list значение allocate_type_array<track_range>(*context.allocator, context.num_tracks)
71 Цикл — for (uint32_t track_index = 0; track_index < context.num_tracks; ++track_index)
73   Объявляет — const track& track = context.track_list[track_index];
75   Выбор ветви — switch (track.get_category())
77     Ветка track_category8::scalarf
78       Записывает в context.range_list[track_index] значение track_range(extract_scalarf_range(track))
79       Выходит из ближайшего цикла или switch — break;
80     Ветка track_category8::scalard
81     Ветка track_category8::transformf
82     Ветка track_category8::transformd
83     Ветка default
84       Вызывает ACL_ASSERT(false, "Invalid track category")
85       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-32029"></a>

## acl::acl_impl::track_stream::get_raw_sample_ptr

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 56 · function

```
uint8_t * acl::acl_impl::track_stream::get_raw_sample_ptr(uint32_t sample_index)
```

AST · строки 56–61

```
58 Вызывает ACL_ASSERT(sample_index < m_num_samples, "Invalid sample index. %u >= %u", sample_index, m_num_samples)
59 Объявляет — uint32_t offset = sample_index * m_sample_size;
60 Возвращает m_samples + offset
```

<a id="sym-32030"></a>

## acl::acl_impl::track_stream::get_raw_sample_ptr

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 63 · function

```
const uint8_t * acl::acl_impl::track_stream::get_raw_sample_ptr(uint32_t sample_index) const
```

AST · строки 63–68

```
65 Вызывает ACL_ASSERT(sample_index < m_num_samples, "Invalid sample index. %u >= %u", sample_index, m_num_samples)
66 Объявляет — uint32_t offset = sample_index * m_sample_size;
67 Возвращает m_samples + offset
```

<a id="sym-32031"></a>

## acl::acl_impl::track_stream::get_raw_sample

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 71 · function

```
sample_type RTM_SIMD_CALL acl::acl_impl::track_stream::get_raw_sample(uint32_t sample_index) const
```

AST · строки 71–75

```
73 Объявляет — const uint8_t* ptr = get_raw_sample_ptr(sample_index);
74 Возвращает *safe_ptr_cast<const sample_type>(ptr)
```

<a id="sym-32032"></a>

## acl::acl_impl::track_stream::set_raw_sample

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 79 · function

```
void RTM_SIMD_CALL acl::acl_impl::track_stream::set_raw_sample(uint32_t sample_index,const sample_type & sample)
```

AST · строки 79–88

```
85 Вызывает ACL_ASSERT(m_sample_size == sizeof(sample_type), "Unexpected sample size. %u != %zu", m_sample_size, sizeof(sample_type))
86 Объявляет — uint8_t* ptr = get_raw_sample_ptr(sample_index);
87 Записывает в *safe_ptr_cast<sample_type>(ptr) значение sample
```

<a id="sym-32033"></a>

## acl::acl_impl::track_stream::get_num_samples_allocated

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 90 · function

```
uint32_t acl::acl_impl::track_stream::get_num_samples_allocated() const
```

AST · строки 90–90

```
90 Возвращает m_num_samples_allocated
```

<a id="sym-32034"></a>

## acl::acl_impl::track_stream::get_num_samples

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 91 · function

```
uint32_t acl::acl_impl::track_stream::get_num_samples() const
```

AST · строки 91–91

```
91 Возвращает m_num_samples
```

<a id="sym-32035"></a>

## acl::acl_impl::track_stream::get_sample_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 92 · function

```
uint32_t acl::acl_impl::track_stream::get_sample_size() const
```

AST · строки 92–92

```
92 Возвращает m_sample_size
```

<a id="sym-32036"></a>

## acl::acl_impl::track_stream::get_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 93 · function

```
float acl::acl_impl::track_stream::get_sample_rate() const
```

AST · строки 93–93

```
93 Возвращает m_sample_rate
```

<a id="sym-32037"></a>

## acl::acl_impl::track_stream::get_track_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 94 · function

```
animation_track_type8 acl::acl_impl::track_stream::get_track_type() const
```

AST · строки 94–94

```
94 Возвращает m_type
```

<a id="sym-32038"></a>

## acl::acl_impl::track_stream::get_bit_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 95 · function

```
uint8_t acl::acl_impl::track_stream::get_bit_rate() const
```

AST · строки 95–95

```
95 Возвращает m_bit_rate
```

<a id="sym-32039"></a>

## acl::acl_impl::track_stream::is_bit_rate_variable

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 96 · function

```
bool acl::acl_impl::track_stream::is_bit_rate_variable() const
```

Результат определяет оператор != для левого операнда m_bit_rate и правого операнда k_invalid_bit_rate.

AST · строки 96–96

```
96 Возвращает m_bit_rate != k_invalid_bit_rate
```

<a id="sym-32040"></a>

## acl::acl_impl::track_stream::get_finite_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 97 · function

```
float acl::acl_impl::track_stream::get_finite_duration() const
```

Возвращает результат calculate_finite_duration с аргументами m_num_samples, m_sample_rate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает calculate_finite_duration(m_num_samples, m_sample_rate)
```

<a id="sym-32041"></a>

## acl::acl_impl::track_stream::get_packed_sample_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 99 · function

```
uint32_t acl::acl_impl::track_stream::get_packed_sample_size() const
```

AST · строки 99–105

```
101 Если (m_type == animation_track_type8::rotation)
102   Возвращает get_packed_rotation_size(m_format.rotation)
103 Иначе
104   Возвращает get_packed_vector_size(m_format.vector)
```

<a id="sym-32042"></a>

## acl::acl_impl::track_stream::strip_last_sample

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 108 · function

```
void acl::acl_impl::track_stream::strip_last_sample()
```

AST · строки 108–115

```
110 Вызывает ACL_ASSERT(m_num_samples_allocated > 1, "Too few samples to strip")
111 Если (m_num_samples_allocated <= 1)
112   Завершает вызов без значения
114 Записывает в m_num_samples значение m_num_samples_allocated - 1
```

<a id="sym-32043"></a>

## acl::acl_impl::track_stream::track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 118 · function

```
acl::acl_impl::track_stream::track_stream(animation_track_type8 type,track_format8 format)
```

AST · строки 118–128

```
119 Инициализирует — : m_allocator(nullptr) , m_samples(nullptr) , m_num_samples_allocated(0) , m_num_samples(0) , m_sample_size(0) , m_sample_rate(0.0F) , m_type(type) , m_format(format) , m_bit_rate(0)
128 Пустое тело функции.
```

<a id="sym-32044"></a>

## acl::acl_impl::track_stream::track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 130 · function

```
acl::acl_impl::track_stream::track_stream(iallocator & allocator,uint32_t num_samples,uint32_t sample_size,float sample_rate,animation_track_type8 type,track_format8 format,uint8_t bit_rate)
```

AST · строки 130–140

```
131 Инициализирует — : m_allocator(&allocator) , m_samples(bit_cast<uint8_t*>(allocator.allocate(sample_size * size_t(num_samples) + k_padding, 16))) , m_num_samples_allocated(num_samples) , m_num_samples(num_samples) , m_sample_size(sample_size) , m_sample_rate(sample_rate) , m_type(type) , m_format(format) , m_bit_rate(bit_rate)
140 Пустое тело функции.
```

<a id="sym-32045"></a>

## acl::acl_impl::track_stream::track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 142 · prototype

```
acl::acl_impl::track_stream::track_stream(const track_stream &)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32046"></a>

## acl::acl_impl::track_stream::track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 143 · function

```
acl::acl_impl::track_stream::track_stream(track_stream && other)
```

AST · строки 143–155

```
144 Инициализирует — : m_allocator(other.m_allocator) , m_samples(other.m_samples) , m_num_samples_allocated(other.m_num_samples_allocated) , m_num_samples(other.m_num_samples) , m_sample_size(other.m_sample_size) , m_sample_rate(other.m_sample_rate) , m_type(other.m_type) , m_format(other.m_format) , m_bit_rate(other.m_bit_rate)
154 Операция — new(&other) track_stream(other.m_type, other.m_format)
```

<a id="sym-32047"></a>

## acl::acl_impl::track_stream::~track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 157 · function

```
acl::acl_impl::track_stream::~track_stream()
```

AST · строки 157–161

```
159 Если (m_allocator != nullptr)
160   Вызывает m_allocator->deallocate(m_samples, m_sample_size * size_t(m_num_samples_allocated) + k_padding)
```

<a id="sym-32048"></a>

## acl::acl_impl::track_stream::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 163 · prototype

```
track_stream & acl::acl_impl::track_stream::operator =(const track_stream &)
```

Явное объявление · строки 163–163

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32049"></a>

## acl::acl_impl::track_stream::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 164 · function

```
track_stream & acl::acl_impl::track_stream::operator =(track_stream && rhs)
```

Границы Ctags · строки 164–176

```
166 Вызывает std::swap(m_allocator, rhs.m_allocator)
167 Вызывает std::swap(m_samples, rhs.m_samples)
168 Вызывает std::swap(m_num_samples_allocated, rhs.m_num_samples_allocated)
169 Вызывает std::swap(m_num_samples, rhs.m_num_samples)
170 Вызывает std::swap(m_sample_size, rhs.m_sample_size)
171 Вызывает std::swap(m_sample_rate, rhs.m_sample_rate)
172 Вызывает std::swap(m_type, rhs.m_type)
173 Вызывает std::swap(m_format, rhs.m_format)
174 Вызывает std::swap(m_bit_rate, rhs.m_bit_rate)
175 Возвращает *this
```

<a id="sym-32050"></a>

## acl::acl_impl::track_stream::duplicate_impl

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 178 · function

```
void acl::acl_impl::track_stream::duplicate_impl(track_stream & copy) const
```

AST · строки 178–194

```
180 Вызывает ACL_ASSERT(copy.m_type == m_type, "Attempting to duplicate streams with incompatible types!")
181 Если (m_allocator != nullptr)
183   Записывает в copy.m_allocator значение m_allocator
184   Записывает в copy.m_samples значение bit_cast<uint8_t*>(m_allocator->allocate(m_sample_size * size_t(m_num_samples) + k_padding, 16))
185   Записывает в copy.m_num_samples_allocated значение m_num_samples
186   Записывает в copy.m_num_samples значение m_num_samples
187   Записывает в copy.m_sample_size значение m_sample_size
188   Записывает в copy.m_sample_rate значение m_sample_rate
189   Записывает в copy.m_format значение m_format
190   Записывает в copy.m_bit_rate значение m_bit_rate
192   Вызывает std::memcpy(copy.m_samples, m_samples, (size_t)m_sample_size * m_num_samples)
```

<a id="sym-32051"></a>

## acl::acl_impl::rotation_track_stream::rotation_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 214 · function

```
acl::acl_impl::rotation_track_stream::rotation_track_stream()
```

AST · строки 214–214

```
214 Инициализирует — : track_stream(animation_track_type8::rotation, track_format8(rotation_format8::quatf_full))
214 Пустое тело функции.
```

<a id="sym-32052"></a>

## acl::acl_impl::rotation_track_stream::rotation_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 215 · function

```
acl::acl_impl::rotation_track_stream::rotation_track_stream(iallocator & allocator,uint32_t num_samples,uint32_t sample_size,float sample_rate,rotation_format8 format,uint8_t bit_rate=k_invalid_bit_rate)
```

AST · строки 215–217

```
216 Инициализирует — : track_stream(allocator, num_samples, sample_size, sample_rate, animation_track_type8::rotation, track_format8(format), bit_rate)
217 Пустое тело функции.
```

<a id="sym-32053"></a>

## acl::acl_impl::rotation_track_stream::rotation_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 218 · prototype

```
acl::acl_impl::rotation_track_stream::rotation_track_stream(const rotation_track_stream &)
```

Явное объявление · строки 218–218

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32054"></a>

## acl::acl_impl::rotation_track_stream::rotation_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 219 · function

```
acl::acl_impl::rotation_track_stream::rotation_track_stream(rotation_track_stream && other)
```

AST · строки 219–221

```
220 Инициализирует — : track_stream(static_cast<track_stream&&>(other))
221 Пустое тело функции.
```

<a id="sym-32055"></a>

## acl::acl_impl::rotation_track_stream::~rotation_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 222 · prototype

```
acl::acl_impl::rotation_track_stream::~rotation_track_stream()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32056"></a>

## acl::acl_impl::rotation_track_stream::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 224 · prototype

```
rotation_track_stream & acl::acl_impl::rotation_track_stream::operator =(const rotation_track_stream &)
```

Явное объявление · строки 224–224

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32057"></a>

## acl::acl_impl::rotation_track_stream::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 225 · function

```
rotation_track_stream & acl::acl_impl::rotation_track_stream::operator =(rotation_track_stream && rhs)
```

Границы Ctags · строки 225–229

```
227 Вызывает track_stream::operator=(static_cast<track_stream&&>(rhs))
228 Возвращает *this
```

<a id="sym-32058"></a>

## acl::acl_impl::rotation_track_stream::duplicate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 231 · function

```
rotation_track_stream acl::acl_impl::rotation_track_stream::duplicate() const
```

AST · строки 231–236

```
233 Объявляет — rotation_track_stream copy;
234 Вызывает duplicate_impl(copy)
235 Возвращает copy
```

<a id="sym-32059"></a>

## acl::acl_impl::rotation_track_stream::get_rotation_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 238 · function

```
rotation_format8 acl::acl_impl::rotation_track_stream::get_rotation_format() const
```

AST · строки 238–238

```
238 Возвращает m_format.rotation
```

<a id="sym-32060"></a>

## acl::acl_impl::rotation_track_stream::get_sample

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 240 · function

```
rtm::quatf RTM_SIMD_CALL acl::acl_impl::rotation_track_stream::get_sample(uint32_t sample_index) const
```

AST с фрагментами · строки 240–257

```
242 Объявляет — const rtm::vector4f rotation = get_raw_sample<rtm::vector4f>(sample_index);
244 Выбор ветви — switch (m_format.rotation)
246   Ветка rotation_format8::quatf_full
247     Возвращает rtm::vector_to_quat(rotation)
248   Ветка rotation_format8::quatf_drop_w_full
249   Ветка rotation_format8::quatf_drop_w_variable
252     Возвращает rtm::quat_normalize(rtm::quat_from_positive_w(rotation))
253   Ветка default
254     Вызывает ACL_ASSERT(false, "Invalid or unsupported rotation format: " ACL_ASSERT_STRING_FORMAT_SPECIFIER, get_rotation_format_name(m_format.rotation))
255     Возвращает rtm::vector_to_quat(rotation)
```

<a id="sym-32061"></a>

## acl::acl_impl::rotation_track_stream::get_sample_clamped

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 259 · function

```
rtm::quatf RTM_SIMD_CALL acl::acl_impl::rotation_track_stream::get_sample_clamped(uint32_t sample_index) const
```

AST · строки 259–262

```
261 Возвращает get_sample((std::min)(sample_index, m_num_samples - 1))
```

<a id="sym-32062"></a>

## acl::acl_impl::translation_track_stream::translation_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 268 · function

```
acl::acl_impl::translation_track_stream::translation_track_stream()
```

AST · строки 268–268

```
268 Инициализирует — : track_stream(animation_track_type8::translation, track_format8(vector_format8::vector3f_full))
268 Пустое тело функции.
```

<a id="sym-32063"></a>

## acl::acl_impl::translation_track_stream::translation_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 269 · function

```
acl::acl_impl::translation_track_stream::translation_track_stream(iallocator & allocator,uint32_t num_samples,uint32_t sample_size,float sample_rate,vector_format8 format,uint8_t bit_rate=k_invalid_bit_rate)
```

AST · строки 269–271

```
270 Инициализирует — : track_stream(allocator, num_samples, sample_size, sample_rate, animation_track_type8::translation, track_format8(format), bit_rate)
271 Пустое тело функции.
```

<a id="sym-32064"></a>

## acl::acl_impl::translation_track_stream::translation_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 272 · prototype

```
acl::acl_impl::translation_track_stream::translation_track_stream(const translation_track_stream &)
```

Явное объявление · строки 272–272

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32065"></a>

## acl::acl_impl::translation_track_stream::translation_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 273 · function

```
acl::acl_impl::translation_track_stream::translation_track_stream(translation_track_stream && other)
```

AST · строки 273–275

```
274 Инициализирует — : track_stream(static_cast<track_stream&&>(other))
275 Пустое тело функции.
```

<a id="sym-32066"></a>

## acl::acl_impl::translation_track_stream::~translation_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 276 · prototype

```
acl::acl_impl::translation_track_stream::~translation_track_stream()
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32067"></a>

## acl::acl_impl::translation_track_stream::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 278 · prototype

```
translation_track_stream & acl::acl_impl::translation_track_stream::operator =(const translation_track_stream &)
```

Явное объявление · строки 278–278

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32068"></a>

## acl::acl_impl::translation_track_stream::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 279 · function

```
translation_track_stream & acl::acl_impl::translation_track_stream::operator =(translation_track_stream && rhs)
```

Границы Ctags · строки 279–283

```
281 Вызывает track_stream::operator=(static_cast<track_stream&&>(rhs))
282 Возвращает *this
```

<a id="sym-32069"></a>

## acl::acl_impl::translation_track_stream::duplicate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 285 · function

```
translation_track_stream acl::acl_impl::translation_track_stream::duplicate() const
```

AST · строки 285–290

```
287 Объявляет — translation_track_stream copy;
288 Вызывает duplicate_impl(copy)
289 Возвращает copy
```

<a id="sym-32070"></a>

## acl::acl_impl::translation_track_stream::get_vector_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 292 · function

```
vector_format8 acl::acl_impl::translation_track_stream::get_vector_format() const
```

AST · строки 292–292

```
292 Возвращает m_format.vector
```

<a id="sym-32071"></a>

## acl::acl_impl::translation_track_stream::get_sample

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 294 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::translation_track_stream::get_sample(uint32_t sample_index) const
```

AST · строки 294–297

```
296 Возвращает get_raw_sample<rtm::vector4f>(sample_index)
```

<a id="sym-32072"></a>

## acl::acl_impl::translation_track_stream::get_sample_clamped

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 299 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::translation_track_stream::get_sample_clamped(uint32_t sample_index) const
```

AST · строки 299–302

```
301 Возвращает get_sample((std::min)(sample_index, m_num_samples - 1))
```

<a id="sym-32073"></a>

## acl::acl_impl::scale_track_stream::scale_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 308 · function

```
acl::acl_impl::scale_track_stream::scale_track_stream()
```

AST · строки 308–308

```
308 Инициализирует — : track_stream(animation_track_type8::scale, track_format8(vector_format8::vector3f_full))
308 Пустое тело функции.
```

<a id="sym-32074"></a>

## acl::acl_impl::scale_track_stream::scale_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 309 · function

```
acl::acl_impl::scale_track_stream::scale_track_stream(iallocator & allocator,uint32_t num_samples,uint32_t sample_size,float sample_rate,vector_format8 format,uint8_t bit_rate=k_invalid_bit_rate)
```

AST · строки 309–311

```
310 Инициализирует — : track_stream(allocator, num_samples, sample_size, sample_rate, animation_track_type8::scale, track_format8(format), bit_rate)
311 Пустое тело функции.
```

<a id="sym-32075"></a>

## acl::acl_impl::scale_track_stream::scale_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 312 · prototype

```
acl::acl_impl::scale_track_stream::scale_track_stream(const scale_track_stream &)
```

Явное объявление · строки 312–312

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32076"></a>

## acl::acl_impl::scale_track_stream::scale_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 313 · function

```
acl::acl_impl::scale_track_stream::scale_track_stream(scale_track_stream && other)
```

AST · строки 313–315

```
314 Инициализирует — : track_stream(static_cast<track_stream&&>(other))
315 Пустое тело функции.
```

<a id="sym-32077"></a>

## acl::acl_impl::scale_track_stream::~scale_track_stream

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 316 · prototype

```
acl::acl_impl::scale_track_stream::~scale_track_stream()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32078"></a>

## acl::acl_impl::scale_track_stream::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 318 · prototype

```
scale_track_stream & acl::acl_impl::scale_track_stream::operator =(const scale_track_stream &)
```

Явное объявление · строки 318–318

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32079"></a>

## acl::acl_impl::scale_track_stream::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 319 · function

```
scale_track_stream & acl::acl_impl::scale_track_stream::operator =(scale_track_stream && rhs)
```

Границы Ctags · строки 319–323

```
321 Вызывает track_stream::operator=(static_cast<track_stream&&>(rhs))
322 Возвращает *this
```

<a id="sym-32080"></a>

## acl::acl_impl::scale_track_stream::duplicate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 325 · function

```
scale_track_stream acl::acl_impl::scale_track_stream::duplicate() const
```

AST · строки 325–330

```
327 Объявляет — scale_track_stream copy;
328 Вызывает duplicate_impl(copy)
329 Возвращает copy
```

<a id="sym-32081"></a>

## acl::acl_impl::scale_track_stream::get_vector_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 332 · function

```
vector_format8 acl::acl_impl::scale_track_stream::get_vector_format() const
```

AST · строки 332–332

```
332 Возвращает m_format.vector
```

<a id="sym-32082"></a>

## acl::acl_impl::scale_track_stream::get_sample

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 334 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::scale_track_stream::get_sample(uint32_t sample_index) const
```

AST · строки 334–337

```
336 Возвращает get_raw_sample<rtm::vector4f>(sample_index)
```

<a id="sym-32083"></a>

## acl::acl_impl::scale_track_stream::get_sample_clamped

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 339 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::scale_track_stream::get_sample_clamped(uint32_t sample_index) const
```

AST · строки 339–342

```
341 Возвращает get_sample((std::min)(sample_index, m_num_samples - 1))
```

<a id="sym-32084"></a>

## acl::acl_impl::track_stream_range::from_min_max

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 351 · function

```
track_stream_range RTM_SIMD_CALL acl::acl_impl::track_stream_range::from_min_max(rtm::vector4f_arg0 min,rtm::vector4f_arg1 max)
```

AST · строки 351–354

```
353 Возвращает track_stream_range(min, max, rtm::vector_sub(max, min))
```

<a id="sym-32085"></a>

## acl::acl_impl::track_stream_range::from_min_extent

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 356 · function

```
track_stream_range RTM_SIMD_CALL acl::acl_impl::track_stream_range::from_min_extent(rtm::vector4f_arg0 min,rtm::vector4f_arg1 extent)
```

AST · строки 356–359

```
358 Возвращает track_stream_range(min, rtm::vector_add(min, extent), extent)
```

<a id="sym-32086"></a>

## acl::acl_impl::track_stream_range::track_stream_range

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 361 · function

```
acl::acl_impl::track_stream_range::track_stream_range()
```

AST · строки 361–365

```
362 Инициализирует — : m_min(rtm::vector_zero()) , m_max(rtm::vector_zero()) , m_extent(rtm::vector_zero())
365 Пустое тело функции.
```

<a id="sym-32087"></a>

## acl::acl_impl::track_stream_range::get_min

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 367 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::track_stream_range::get_min() const
```

AST · строки 367–367

```
367 Возвращает m_min
```

<a id="sym-32088"></a>

## acl::acl_impl::track_stream_range::get_max

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 368 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::track_stream_range::get_max() const
```

AST · строки 368–368

```
368 Возвращает m_max
```

<a id="sym-32089"></a>

## acl::acl_impl::track_stream_range::get_center

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 370 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::track_stream_range::get_center() const
```

Возвращает результат rtm::vector_mul_add с аргументами m_extent, 0.5F, m_min. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–370

```
370 Возвращает rtm::vector_mul_add(m_extent, 0.5F, m_min)
```

<a id="sym-32090"></a>

## acl::acl_impl::track_stream_range::get_extent

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 371 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::track_stream_range::get_extent() const
```

AST · строки 371–371

```
371 Возвращает m_extent
```

<a id="sym-32091"></a>

## acl::acl_impl::track_stream_range::is_constant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 373 · function

```
bool acl::acl_impl::track_stream_range::is_constant(float threshold) const
```

AST · строки 373–381

```
377 Если (threshold == 0.0F)
378   Возвращает rtm::vector_all_equal(m_min, m_max)
379 Иначе
380   Возвращает rtm::vector_all_less_equal(m_extent, rtm::vector_set(threshold))
```

<a id="sym-32092"></a>

## acl::acl_impl::track_stream_range::track_stream_range

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 384 · function

```
acl::acl_impl::track_stream_range::track_stream_range(rtm::vector4f_arg0 min,rtm::vector4f_arg1 max,rtm::vector4f_arg2 extent)
```

AST · строки 384–391

```
385 Инициализирует — : m_min(min) , m_max(max) , m_extent(extent)
389 Вызывает ACL_ASSERT(rtm::vector_all_greater_equal(max, min), "Max must be greater or equal to min")
390 Вызывает ACL_ASSERT(rtm::vector_all_greater_equal(extent, rtm::vector_zero()) && rtm::vector_is_finite(extent), "Extent must be positive and finite")
```

<a id="sym-32093"></a>

## acl::acl_impl::transform_streams::transform_streams

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 409 · prototype

```
acl::acl_impl::transform_streams::transform_streams()
```

Явное объявление · строки 409–409

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32094"></a>

## acl::acl_impl::transform_streams::transform_streams

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 412 · prototype

```
acl::acl_impl::transform_streams::transform_streams(const transform_streams &)
```

Явное объявление · строки 412–412

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32095"></a>

## acl::acl_impl::transform_streams::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 413 · prototype

```
transform_streams & acl::acl_impl::transform_streams::operator =(const transform_streams &)
```

Явное объявление · строки 413–413

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32096"></a>

## acl::acl_impl::transform_streams::transform_streams

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 416 · prototype

```
acl::acl_impl::transform_streams::transform_streams(transform_streams &&)
```

Явное объявление · строки 416–416

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32097"></a>

## acl::acl_impl::transform_streams::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 417 · prototype

```
transform_streams & acl::acl_impl::transform_streams::operator =(transform_streams &&)
```

Явное объявление · строки 417–417

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-32098"></a>

## acl::acl_impl::transform_streams::is_stripped_from_output

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 446 · function

```
bool acl::acl_impl::transform_streams::is_stripped_from_output() const
```

Результат определяет оператор == для левого операнда output_index и правого операнда k_invalid_track_index.

AST · строки 446–446

```
446 Возвращает output_index == k_invalid_track_index
```

<a id="sym-32099"></a>

## acl::acl_impl::transform_streams::duplicate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/track_stream.h, строка 448 · function

```
transform_streams acl::acl_impl::transform_streams::duplicate() const
```

AST · строки 448–469

```
450 Объявляет — transform_streams copy;
451 Записывает в copy.default_value значение default_value
452 Записывает в copy.constant_rotation значение constant_rotation
453 Записывает в copy.constant_translation значение constant_translation
454 Записывает в copy.constant_scale значение constant_scale
455 Записывает в copy.segment значение segment
456 Записывает в copy.bone_index значение bone_index
457 Записывает в copy.parent_bone_index значение parent_bone_index
458 Записывает в copy.output_index значение output_index
459 Записывает в copy.rotations значение rotations.duplicate()
460 Записывает в copy.translations значение translations.duplicate()
461 Записывает в copy.scales значение scales.duplicate()
462 Записывает в copy.is_rotation_constant значение is_rotation_constant
463 Записывает в copy.is_rotation_default значение is_rotation_default
464 Записывает в copy.is_translation_constant значение is_translation_constant
465 Записывает в copy.is_translation_default значение is_translation_default
466 Записывает в copy.is_scale_constant значение is_scale_constant
467 Записывает в copy.is_scale_default значение is_scale_default
468 Возвращает copy
```

<a id="sym-32100"></a>

## acl::acl_impl::transform_clip_adapter_t::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 50 · function

```
bool acl::acl_impl::transform_clip_adapter_t::is_valid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-32101"></a>

## acl::acl_impl::transform_clip_adapter_t::get_num_transforms

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 53 · function

```
uint32_t acl::acl_impl::transform_clip_adapter_t::get_num_transforms() const
```

AST · строки 53–53

```
53 Возвращает 0
```

<a id="sym-32102"></a>

## acl::acl_impl::transform_clip_adapter_t::get_num_samples

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 54 · function

```
uint32_t acl::acl_impl::transform_clip_adapter_t::get_num_samples() const
```

AST · строки 54–54

```
54 Возвращает 0
```

<a id="sym-32103"></a>

## acl::acl_impl::transform_clip_adapter_t::get_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 55 · function

```
float acl::acl_impl::transform_clip_adapter_t::get_sample_rate() const
```

AST · строки 55–55

```
55 Возвращает 0.0F
```

<a id="sym-32104"></a>

## acl::acl_impl::transform_clip_adapter_t::get_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 56 · function

```
float acl::acl_impl::transform_clip_adapter_t::get_duration() const
```

AST · строки 56–56

```
56 Возвращает 0.0F
```

<a id="sym-32105"></a>

## acl::acl_impl::transform_clip_adapter_t::has_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 57 · function

```
bool acl::acl_impl::transform_clip_adapter_t::has_scale() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-32106"></a>

## acl::acl_impl::transform_clip_adapter_t::has_additive_base

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 58 · function

```
bool acl::acl_impl::transform_clip_adapter_t::has_additive_base() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-32107"></a>

## acl::acl_impl::transform_clip_adapter_t::get_additive_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 59 · function

```
additive_clip_format8 acl::acl_impl::transform_clip_adapter_t::get_additive_format() const
```

AST · строки 59–59

```
59 Возвращает additive_clip_format8::none
```

<a id="sym-32108"></a>

## acl::acl_impl::transform_clip_adapter_t::get_sorted_transforms_parent_first

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 60 · function

```
const uint32_t * acl::acl_impl::transform_clip_adapter_t::get_sorted_transforms_parent_first() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 60–60

```
60 Возвращает nullptr
```

<a id="sym-32109"></a>

## acl::acl_impl::transform_clip_adapter_t::get_transform_shell_distance

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 63 · function

```
float acl::acl_impl::transform_clip_adapter_t::get_transform_shell_distance(uint32_t transform_index) const
```

AST · строки 63–63

```
63 Операция — (void)transform_index
63 Возвращает 0.0F
```

<a id="sym-32110"></a>

## acl::acl_impl::transform_clip_adapter_t::get_transform_precision

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 64 · function

```
float acl::acl_impl::transform_clip_adapter_t::get_transform_precision(uint32_t transform_index) const
```

AST · строки 64–64

```
64 Операция — (void)transform_index
64 Возвращает 0.0F
```

<a id="sym-32111"></a>

## acl::acl_impl::transform_clip_adapter_t::get_transform_parent_index

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 65 · function

```
uint32_t acl::acl_impl::transform_clip_adapter_t::get_transform_parent_index(uint32_t transform_index) const
```

AST · строки 65–65

```
65 Операция — (void)transform_index
65 Возвращает k_invalid_track_index
```

<a id="sym-32112"></a>

## acl::acl_impl::transform_clip_adapter_t::get_transform_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 68 · function

```
rtm::quatf RTM_SIMD_CALL acl::acl_impl::transform_clip_adapter_t::get_transform_rotation(uint32_t transform_index,uint32_t sample_index) const
```

AST · строки 68–68

```
68 Операция — (void)transform_index
68 Операция — (void)sample_index
68 Возвращает rtm::quat_identity()
```

<a id="sym-32113"></a>

## acl::acl_impl::transform_clip_adapter_t::get_transform_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 69 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::transform_clip_adapter_t::get_transform_translation(uint32_t transform_index,uint32_t sample_index) const
```

AST · строки 69–69

```
69 Операция — (void)transform_index
69 Операция — (void)sample_index
69 Возвращает rtm::vector_zero()
```

<a id="sym-32114"></a>

## acl::acl_impl::transform_clip_adapter_t::get_transform_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 70 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::transform_clip_adapter_t::get_transform_scale(uint32_t transform_index,uint32_t sample_index) const
```

AST · строки 70–70

```
70 Операция — (void)transform_index
70 Операция — (void)sample_index
70 Возвращает rtm::vector_zero()
```

<a id="sym-32115"></a>

## acl::acl_impl::transform_segment_adapter_t::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 78 · function

```
bool acl::acl_impl::transform_segment_adapter_t::is_valid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-32116"></a>

## acl::acl_impl::transform_segment_adapter_t::get_num_transforms

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 81 · function

```
uint32_t acl::acl_impl::transform_segment_adapter_t::get_num_transforms() const
```

AST · строки 81–81

```
81 Возвращает 0
```

<a id="sym-32117"></a>

## acl::acl_impl::transform_segment_adapter_t::get_num_samples

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 82 · function

```
uint32_t acl::acl_impl::transform_segment_adapter_t::get_num_samples() const
```

AST · строки 82–82

```
82 Возвращает 0
```

<a id="sym-32118"></a>

## acl::acl_impl::transform_segment_adapter_t::get_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 83 · function

```
float acl::acl_impl::transform_segment_adapter_t::get_sample_rate() const
```

AST · строки 83–83

```
83 Возвращает 0.0F
```

<a id="sym-32119"></a>

## acl::acl_impl::transform_segment_adapter_t::get_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 84 · function

```
float acl::acl_impl::transform_segment_adapter_t::get_duration() const
```

AST · строки 84–84

```
84 Возвращает 0.0F
```

<a id="sym-32120"></a>

## acl::acl_impl::transform_segment_adapter_t::get_start_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 85 · function

```
uint32_t acl::acl_impl::transform_segment_adapter_t::get_start_offset() const
```

AST · строки 85–85

```
85 Возвращает 0
```

<a id="sym-32121"></a>

## acl::acl_impl::transform_clip_context_adapter_t::transform_clip_context_adapter_t

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 92 · function

```
acl::acl_impl::transform_clip_context_adapter_t::transform_clip_context_adapter_t(const clip_context & context_)
```

AST · строки 92–95

```
93 Инициализирует — : context(context_)
94 Пустое тело функции.
```

<a id="sym-32122"></a>

## acl::acl_impl::transform_clip_context_adapter_t::transform_clip_context_adapter_t

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 98 · prototype

```
acl::acl_impl::transform_clip_context_adapter_t::transform_clip_context_adapter_t(const transform_clip_context_adapter_t &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32123"></a>

## acl::acl_impl::transform_clip_context_adapter_t::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 99 · prototype

```
transform_clip_context_adapter_t & acl::acl_impl::transform_clip_context_adapter_t::operator =(const transform_clip_context_adapter_t &)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32124"></a>

## acl::acl_impl::transform_clip_context_adapter_t::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 101 · function

```
bool acl::acl_impl::transform_clip_context_adapter_t::is_valid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-32125"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_num_transforms

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 104 · function

```
uint32_t acl::acl_impl::transform_clip_context_adapter_t::get_num_transforms() const
```

AST · строки 104–104

```
104 Возвращает context.num_bones
```

<a id="sym-32126"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_num_samples

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 105 · function

```
uint32_t acl::acl_impl::transform_clip_context_adapter_t::get_num_samples() const
```

AST · строки 105–105

```
105 Возвращает context.num_samples
```

<a id="sym-32127"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 106 · function

```
float acl::acl_impl::transform_clip_context_adapter_t::get_sample_rate() const
```

AST · строки 106–106

```
106 Возвращает context.sample_rate
```

<a id="sym-32128"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 107 · function

```
float acl::acl_impl::transform_clip_context_adapter_t::get_duration() const
```

AST · строки 107–107

```
107 Возвращает context.duration
```

<a id="sym-32129"></a>

## acl::acl_impl::transform_clip_context_adapter_t::has_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 108 · function

```
bool acl::acl_impl::transform_clip_context_adapter_t::has_scale() const
```

AST · строки 108–108

```
108 Возвращает context.has_scale
```

<a id="sym-32130"></a>

## acl::acl_impl::transform_clip_context_adapter_t::has_additive_base

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 109 · function

```
bool acl::acl_impl::transform_clip_context_adapter_t::has_additive_base() const
```

AST · строки 109–109

```
109 Возвращает context.has_additive_base
```

<a id="sym-32131"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_additive_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 110 · function

```
additive_clip_format8 acl::acl_impl::transform_clip_context_adapter_t::get_additive_format() const
```

AST · строки 110–110

```
110 Возвращает context.additive_format
```

<a id="sym-32132"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_sorted_transforms_parent_first

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 111 · function

```
const uint32_t * acl::acl_impl::transform_clip_context_adapter_t::get_sorted_transforms_parent_first() const
```

AST · строки 111–111

```
111 Возвращает context.sorted_transforms_parent_first
```

<a id="sym-32133"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_rigid_shell_metadata

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 112 · function

```
const rigid_shell_metadata_t * acl::acl_impl::transform_clip_context_adapter_t::get_rigid_shell_metadata() const
```

AST · строки 112–112

```
112 Возвращает context.clip_shell_metadata
```

<a id="sym-32134"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_transform_shell_distance

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 115 · function

```
float acl::acl_impl::transform_clip_context_adapter_t::get_transform_shell_distance(uint32_t transform_index) const
```

AST · строки 115–118

```
117 Возвращает context.metadata[transform_index].shell_distance
```

<a id="sym-32135"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_transform_precision

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 120 · function

```
float acl::acl_impl::transform_clip_context_adapter_t::get_transform_precision(uint32_t transform_index) const
```

AST · строки 120–123

```
122 Возвращает context.metadata[transform_index].precision
```

<a id="sym-32136"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_transform_parent_index

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 125 · function

```
uint32_t acl::acl_impl::transform_clip_context_adapter_t::get_transform_parent_index(uint32_t transform_index) const
```

AST · строки 125–128

```
127 Возвращает context.metadata[transform_index].parent_index
```

<a id="sym-32137"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_transform_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 131 · function

```
rtm::quatf RTM_SIMD_CALL acl::acl_impl::transform_clip_context_adapter_t::get_transform_rotation(uint32_t transform_index,uint32_t sample_index) const
```

AST · строки 131–136

```
133 Объявляет — const segment_context& segment = context.segments[0];
134 Объявляет — const transform_streams& bone_stream = segment.bone_streams[transform_index];
135 Возвращает bone_stream.rotations.get_sample_clamped(sample_index)
```

<a id="sym-32138"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_transform_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 138 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::transform_clip_context_adapter_t::get_transform_translation(uint32_t transform_index,uint32_t sample_index) const
```

AST · строки 138–143

```
140 Объявляет — const segment_context& segment = context.segments[0];
141 Объявляет — const transform_streams& bone_stream = segment.bone_streams[transform_index];
142 Возвращает bone_stream.translations.get_sample_clamped(sample_index)
```

<a id="sym-32139"></a>

## acl::acl_impl::transform_clip_context_adapter_t::get_transform_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 145 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::transform_clip_context_adapter_t::get_transform_scale(uint32_t transform_index,uint32_t sample_index) const
```

AST · строки 145–150

```
147 Объявляет — const segment_context& segment = context.segments[0];
148 Объявляет — const transform_streams& bone_stream = segment.bone_streams[transform_index];
149 Возвращает bone_stream.scales.get_sample_clamped(sample_index)
```

<a id="sym-32140"></a>

## acl::acl_impl::transform_segment_context_adapter_t::transform_segment_context_adapter_t

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 157 · prototype

```
acl::acl_impl::transform_segment_context_adapter_t::transform_segment_context_adapter_t()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32141"></a>

## acl::acl_impl::transform_segment_context_adapter_t::transform_segment_context_adapter_t

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 158 · function

```
acl::acl_impl::transform_segment_context_adapter_t::transform_segment_context_adapter_t(const segment_context & segment_)
```

AST · строки 158–161

```
159 Инициализирует — : segment(&segment_)
160 Пустое тело функции.
```

<a id="sym-32142"></a>

## acl::acl_impl::transform_segment_context_adapter_t::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 163 · function

```
bool acl::acl_impl::transform_segment_context_adapter_t::is_valid() const
```

Результат определяет оператор != для левого операнда segment и правого операнда nullptr.

AST · строки 163–163

```
163 Возвращает segment != nullptr
```

<a id="sym-32143"></a>

## acl::acl_impl::transform_segment_context_adapter_t::get_num_transforms

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 166 · function

```
uint32_t acl::acl_impl::transform_segment_context_adapter_t::get_num_transforms() const
```

AST · строки 166–166

```
166 Возвращает segment->num_bones
```

<a id="sym-32144"></a>

## acl::acl_impl::transform_segment_context_adapter_t::get_num_samples

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 167 · function

```
uint32_t acl::acl_impl::transform_segment_context_adapter_t::get_num_samples() const
```

AST · строки 167–167

```
167 Возвращает segment->num_samples
```

<a id="sym-32145"></a>

## acl::acl_impl::transform_segment_context_adapter_t::get_start_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 168 · function

```
uint32_t acl::acl_impl::transform_segment_context_adapter_t::get_start_offset() const
```

AST · строки 168–168

```
168 Возвращает segment->clip_sample_offset
```

<a id="sym-32146"></a>

## acl::acl_impl::transform_track_array_adapter_t::transform_track_array_adapter_t

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 181 · function

```
acl::acl_impl::transform_track_array_adapter_t::transform_track_array_adapter_t(const track_array_qvvf & track_list_)
```

AST · строки 181–184

```
182 Инициализирует — : track_list(&track_list_)
183 Пустое тело функции.
```

<a id="sym-32147"></a>

## acl::acl_impl::transform_track_array_adapter_t::transform_track_array_adapter_t

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 186 · function

```
acl::acl_impl::transform_track_array_adapter_t::transform_track_array_adapter_t(const track_array_qvvf * track_list_,additive_clip_format8 additive_format_)
```

AST · строки 186–190

```
187 Инициализирует — : track_list(track_list_) , additive_format(additive_format_)
189 Пустое тело функции.
```

<a id="sym-32148"></a>

## acl::acl_impl::transform_track_array_adapter_t::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 192 · function

```
bool acl::acl_impl::transform_track_array_adapter_t::is_valid() const
```

Результат определяет оператор != для левого операнда track_list и правого операнда nullptr.

AST · строки 192–192

```
192 Возвращает track_list != nullptr
```

<a id="sym-32149"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_num_transforms

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 195 · function

```
uint32_t acl::acl_impl::transform_track_array_adapter_t::get_num_transforms() const
```

Возвращает результат track_list->get_num_tracks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает track_list->get_num_tracks()
```

<a id="sym-32150"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_num_samples

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 196 · function

```
uint32_t acl::acl_impl::transform_track_array_adapter_t::get_num_samples() const
```

Возвращает результат track_list->get_num_samples_per_track без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает track_list->get_num_samples_per_track()
```

<a id="sym-32151"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 197 · function

```
float acl::acl_impl::transform_track_array_adapter_t::get_sample_rate() const
```

Возвращает результат track_list->get_sample_rate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает track_list->get_sample_rate()
```

<a id="sym-32152"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 198 · function

```
float acl::acl_impl::transform_track_array_adapter_t::get_duration() const
```

Возвращает результат track_list->get_finite_duration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает track_list->get_finite_duration()
```

<a id="sym-32153"></a>

## acl::acl_impl::transform_track_array_adapter_t::has_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 199 · function

```
bool acl::acl_impl::transform_track_array_adapter_t::has_scale() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 199–199

```
199 Возвращает true
```

<a id="sym-32154"></a>

## acl::acl_impl::transform_track_array_adapter_t::has_additive_base

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 200 · function

```
bool acl::acl_impl::transform_track_array_adapter_t::has_additive_base() const
```

Результат определяет оператор != для левого операнда additive_format и правого операнда additive_clip_format8::none.

AST · строки 200–200

```
200 Возвращает additive_format != additive_clip_format8::none
```

<a id="sym-32155"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_additive_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 201 · function

```
additive_clip_format8 acl::acl_impl::transform_track_array_adapter_t::get_additive_format() const
```

AST · строки 201–201

```
201 Возвращает additive_format
```

<a id="sym-32156"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_sorted_transforms_parent_first

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 202 · function

```
const uint32_t * acl::acl_impl::transform_track_array_adapter_t::get_sorted_transforms_parent_first() const
```

AST · строки 202–202

```
202 Возвращает sorted_transforms_parent_first
```

<a id="sym-32157"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_rigid_shell_metadata

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 203 · function

```
const rigid_shell_metadata_t * acl::acl_impl::transform_track_array_adapter_t::get_rigid_shell_metadata() const
```

AST · строки 203–203

```
203 Возвращает rigid_shell_metadata
```

<a id="sym-32158"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_transform_shell_distance

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 206 · function

```
float acl::acl_impl::transform_track_array_adapter_t::get_transform_shell_distance(uint32_t transform_index) const
```

AST · строки 206–210

```
208 Объявляет — const track_desc_transformf& desc = (*track_list)[transform_index].get_description();
209 Возвращает desc.shell_distance
```

<a id="sym-32159"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_transform_precision

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 212 · function

```
float acl::acl_impl::transform_track_array_adapter_t::get_transform_precision(uint32_t transform_index) const
```

AST · строки 212–216

```
214 Объявляет — const track_desc_transformf& desc = (*track_list)[transform_index].get_description();
215 Возвращает desc.precision
```

<a id="sym-32160"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_transform_parent_index

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 218 · function

```
uint32_t acl::acl_impl::transform_track_array_adapter_t::get_transform_parent_index(uint32_t transform_index) const
```

AST · строки 218–222

```
220 Объявляет — const track_desc_transformf& desc = (*track_list)[transform_index].get_description();
221 Возвращает desc.parent_index
```

<a id="sym-32161"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_transform_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 225 · function

```
rtm::quatf RTM_SIMD_CALL acl::acl_impl::transform_track_array_adapter_t::get_transform_rotation(uint32_t transform_index,uint32_t sample_index) const
```

AST · строки 225–229

```
227 Записывает в sample_index значение std::min<uint32_t>(sample_index, track_list->get_num_samples_per_track() - 1)
228 Возвращает (*track_list)[transform_index][sample_index].rotation
```

<a id="sym-32162"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_transform_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 231 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::transform_track_array_adapter_t::get_transform_translation(uint32_t transform_index,uint32_t sample_index) const
```

AST · строки 231–235

```
233 Записывает в sample_index значение std::min<uint32_t>(sample_index, track_list->get_num_samples_per_track() - 1)
234 Возвращает (*track_list)[transform_index][sample_index].translation
```

<a id="sym-32163"></a>

## acl::acl_impl::transform_track_array_adapter_t::get_transform_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/transform_clip_adapters.h, строка 237 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::transform_track_array_adapter_t::get_transform_scale(uint32_t transform_index,uint32_t sample_index) const
```

AST · строки 237–241

```
239 Записывает в sample_index значение std::min<uint32_t>(sample_index, track_list->get_num_samples_per_track() - 1)
240 Возвращает (*track_list)[transform_index][sample_index].scale
```

<a id="sym-32164"></a>

## acl::acl_impl::write_compression_stats

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_compression_stats_impl.h, строка 48 · function

```
void acl::acl_impl::write_compression_stats(const track_list_context & context,const compressed_tracks & tracks,const scope_profiler & compression_time,output_stats & stats)
```

AST · строки 48–70

```
50 Вызывает ACL_ASSERT(stats.writer != nullptr, "Attempted to log stats without a writer")
51 Если (stats.writer == nullptr)
52   Завершает вызов без значения
54 Объявляет — const uint32_t raw_size = context.reference_list->get_raw_size();
55 Объявляет — const uint32_t compressed_size = tracks.get_size();
56 Объявляет — const double compression_ratio = double(raw_size) / double(compressed_size);
58 Объявляет — sjson::ObjectWriter& writer = *stats.writer;
59 Записывает в writer["algorithm_name"] значение get_algorithm_name(algorithm_type8::uniformly_sampled)
61 Записывает в writer["clip_name"] значение context.reference_list->get_name().c_str()
62 Записывает в writer["raw_size"] значение raw_size
63 Записывает в writer["compressed_size"] значение compressed_size
64 Записывает в writer["compression_ratio"] значение compression_ratio
65 Записывает в writer["compression_time"] значение compression_time.get_elapsed_seconds()
66 Записывает в writer["duration"] значение context.duration
67 Записывает в writer["num_samples"] значение context.num_samples
68 Записывает в writer["num_tracks"] значение context.num_tracks
69 Записывает в writer["looping"] значение tracks.get_looping_policy() == sample_looping_policy::wrap
```

<a id="sym-32165"></a>

## acl::acl_impl::get_clip_range_data_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_range_data.h, строка 55 · function

```
uint32_t acl::acl_impl::get_clip_range_data_size(const clip_context & clip,range_reduction_flags8 range_reduction,rotation_format8 rotation_format)
```

AST · строки 55–77

```
57 Объявляет — const uint32_t rotation_size = are_any_enum_flags_set(range_reduction, range_reduction_flags8::rotations) ? get_range_reduction_rotation_size(rotation_format) : 0;
58 Объявляет — const uint32_t translation_size = are_any_enum_flags_set(range_reduction, range_reduction_flags8::translations) ? k_clip_range_reduction_vector3_range_size : 0;
59 Объявляет — const uint32_t scale_size = are_any_enum_flags_set(range_reduction, range_reduction_flags8::scales) ? k_clip_range_reduction_vector3_range_size : 0;
60 Объявляет — uint32_t range_data_size = 0;
63 Объявляет — const segment_context& segment = clip.segments[0];
64 Перебор — for (const transform_streams& bone_stream : segment.const_bone_iterator())
66   Если (!bone_stream.is_rotation_constant)
67     Обновляет range_data_size операцией += с rotation_size
69   Если (!bone_stream.is_translation_constant)
70     Обновляет range_data_size операцией += с translation_size
72   Если (!bone_stream.is_scale_constant)
73     Обновляет range_data_size операцией += с scale_size
76 Возвращает range_data_size
```

<a id="sym-32166"></a>

## acl::acl_impl::write_clip_range_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_range_data.h, строка 79 · function

```
uint32_t acl::acl_impl::write_clip_range_data(const clip_context & clip,range_reduction_flags8 range_reduction,uint8_t * range_data,uint32_t range_data_size,const uint32_t * output_bone_mapping,uint32_t num_output_bones)
```

AST · строки 79–207

```
82 Объявляет — const segment_context& segment = clip.segments[0];
84 Операция — (void)range_reduction
85 Операция — (void)range_data_size
91 Объявляет — const uint8_t* range_data_start = range_data;
92 Объявляет — const uint8_t* range_data_end = add_offset_to_ptr<uint8_t>(range_data, range_data_size);
94 Объявляет — const rotation_format8 rotation_format = segment.bone_streams[0].rotations.get_rotation_format();
97 Объявляет — rtm::vector4f range_group_min[4];
98 Объявляет — rtm::vector4f range_group_extent[4];
100 Объявляет — auto group_filter_action = [range_reduction](animation_track_type8 group_type, uint32_t bone_index) { (void)bone_index; if (group_type == animation_track_type8::rotation) return are_any_enum_flags_set(range_reduction, range_reduction_flags8::rotations); else if (group_type == animation_track_type8::translation) return are_any_enum_flags_set(range_reduction, range_reduction_flags8::translations); else return are_any_enum_flags_set(range_reduction, range_reduction_flags8::scales); };
112 Объявляет — auto group_entry_action = [&clip, &range_group_min, &range_group_extent](animation_track_type8 group_type, uint32_t group_size, uint32_t bone_index) { if (group_type == animation_track_type8::rotation) { const transform_range& bone_range = clip.ranges[bone_index]; const rtm::vector4f range_min = bone_range.rotation.get_min(); const rtm::vector4f range_extent = bone_range.rotation.get_extent(); range_group_min[group_size] = range_min; range_group_extent[group_size] = range_extent; } else if (group_type == animation_track_type8::translation) { const transform_range& bone_range = clip.ranges[bone_index]; const rtm::vector4f range_min = bone_range.translation.get_min(); const rtm::vector4f range_extent = bone_range.translation.get_extent(); range_group_min[group_size] = range_min; range_group_extent[group_size] = range_extent; } else { const transform_range& bone_range = clip.ranges[bone_index]; const rtm::vector4f range_min = bone_range.scale.get_min(); const rtm::vector4f range_extent = bone_range.scale.get_extent(); range_group_min[group_size] = range_min; range_group_extent[group_size] = range_extent; } };
146 Объявляет — auto group_flush_action = [rotation_format, &range_data, range_data_end, &range_group_min, &range_group_extent](animation_track_type8 group_type, uint32_t group_size) { if (group_type == animation_track_type8::rotation) { // 2x float3f or float4f, we swizzle into SOA form RTM_MATRIXF_TRANSPOSE_4X4(range_group_min[0], range_group_min[1], range_group_min[2], range_group_min[3], range_group_min[0], range_group_min[1], range_group_min[2], range_group_min[3]); RTM_MATRIXF_TRANSPOSE_4X4(range_group_extent[0], range_group_extent[1], range_group_extent[2], range_group_extent[3], range_group_extent[0], range_group_extent[1], range_group_extent[2], range_group_extent[3]); if (rotation_format == rotation_format8::quatf_full) { // min std::memcpy(range_data + group_size * sizeof(float) * 0, &range_group_min[0], group_size * sizeof(float)); // xxxx std::memcpy(range_data + group_size * sizeof(float) * 1, &range_group_min[1], group_size * sizeof(float)); // yyyy std::memcpy(range_data + group_size * sizeof(float) * 2, &range_group_min[2], group_size * sizeof(float)); // zzzz std::memcpy(range_data + group_size * sizeof(float) * 3, &range_group_min[3], group_size * sizeof(float)); // wwww // extent std::memcpy(range_data + group_size * sizeof(float) * 4, &range_group_extent[0], group_size * sizeof(float)); // xxxx std::memcpy(range_data + group_size * sizeof(float) * 5, &range_group_extent[1], group_size * sizeof(float)); // yyyy std::memcpy(range_data + group_size * sizeof(float) * 6, &range_group_extent[2], group_size * sizeof(float)); // zzzz std::memcpy(range_data + group_size * sizeof(float) * 7, &range_group_extent[3], group_size * sizeof(float)); // wwww range_data += group_size * sizeof(float) * 8; } else { // min std::memcpy(range_data + group_size * sizeof(float) * 0, &range_group_min[0], group_size * sizeof(float)); // xxxx std::memcpy(range_data + group_size * sizeof(float) * 1, &range_group_min[1], group_size * sizeof(float)); // yyyy std::memcpy(range_data + group_size * sizeof(float) * 2, &range_group_min[2], group_size * sizeof(float)); // zzzz // extent std::memcpy(range_data + group_size * sizeof(float) * 3, &range_group_extent[0], group_size * sizeof(float)); // xxxx std::memcpy(range_data + group_size * sizeof(float) * 4, &range_group_extent[1], group_size * sizeof(float)); // yyyy std::memcpy(range_data + group_size * sizeof(float) * 5, &range_group_extent[2], group_size * sizeof(float)); // zzzz range_data += group_size * sizeof(float) * 6; } } else { // 2x float3f for (uint32_t group_index = 0; group_index < group_size; ++group_index) { std::memcpy(range_data, &range_group_min[group_index], sizeof(rtm::float3f)); std::memcpy(range_data + sizeof(rtm::float3f), &range_group_extent[group_index], sizeof(rtm::float3f)); range_data += sizeof(rtm::float3f) * 2; } } ACL_ASSERT(range_data <= range_data_end, "Invalid range data offset. Wrote too little data."); (void)range_data_end; };
202 Вызывает animated_group_writer(segment, output_bone_mapping, num_output_bones, group_filter_action, group_entry_action, group_flush_action)
204 Вызывает ACL_ASSERT(range_data == range_data_end, "Invalid range data offset. Wrote too little data.")
206 Возвращает safe_static_cast<uint32_t>(range_data - range_data_start)
```

<a id="sym-32167"></a>

## acl::acl_impl::write_clip_range_data::__anon7f915c590102

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_range_data.h, строка 101 · function

```
acl::acl_impl::write_clip_range_data::__anon7f915c590102(animation_track_type8 group_type, uint32_t bone_index)
```

Лямбда AST · строки 101–110

```
100 Захват лямбды — [range_reduction]
102 Операция — (void)bone_index
104 Если (group_type == animation_track_type8::rotation)
105   Возвращает are_any_enum_flags_set(range_reduction, range_reduction_flags8::rotations)
106 Иначе
106   Если (group_type == animation_track_type8::translation)
107     Возвращает are_any_enum_flags_set(range_reduction, range_reduction_flags8::translations)
108   Иначе
109     Возвращает are_any_enum_flags_set(range_reduction, range_reduction_flags8::scales)
```

<a id="sym-32168"></a>

## acl::acl_impl::write_clip_range_data::__anon7f915c590202

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_range_data.h, строка 113 · function

```
acl::acl_impl::write_clip_range_data::__anon7f915c590202(animation_track_type8 group_type, uint32_t group_size, uint32_t bone_index)
```

Лямбда AST · строки 113–144

```
112 Захват лямбды — [&clip, &range_group_min, &range_group_extent]
114 Если (group_type == animation_track_type8::rotation)
116   Объявляет — const transform_range& bone_range = clip.ranges[bone_index];
118   Объявляет — const rtm::vector4f range_min = bone_range.rotation.get_min();
119   Объявляет — const rtm::vector4f range_extent = bone_range.rotation.get_extent();
121   Записывает в range_group_min[group_size] значение range_min
122   Записывает в range_group_extent[group_size] значение range_extent
124 Иначе
124   Если (group_type == animation_track_type8::translation)
126     Объявляет — const transform_range& bone_range = clip.ranges[bone_index];
128     Объявляет — const rtm::vector4f range_min = bone_range.translation.get_min();
129     Объявляет — const rtm::vector4f range_extent = bone_range.translation.get_extent();
131     Записывает в range_group_min[group_size] значение range_min
132     Записывает в range_group_extent[group_size] значение range_extent
134   Иначе
136     Объявляет — const transform_range& bone_range = clip.ranges[bone_index];
138     Объявляет — const rtm::vector4f range_min = bone_range.scale.get_min();
139     Объявляет — const rtm::vector4f range_extent = bone_range.scale.get_extent();
141     Записывает в range_group_min[group_size] значение range_min
142     Записывает в range_group_extent[group_size] значение range_extent
```

<a id="sym-32169"></a>

## acl::acl_impl::write_clip_range_data::__anon7f915c590302

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_range_data.h, строка 147 · function

```
acl::acl_impl::write_clip_range_data::__anon7f915c590302(animation_track_type8 group_type, uint32_t group_size)
```

Лямбда AST · строки 147–200

```
146 Захват лямбды — [rotation_format, &range_data, range_data_end, &range_group_min, &range_group_extent]
148 Если (group_type == animation_track_type8::rotation)
151   Вызывает RTM_MATRIXF_TRANSPOSE_4X4(range_group_min[0], range_group_min[1], range_group_min[2], range_group_min[3], range_group_min[0], range_group_min[1], range_group_min[2], range_group_min[3])
154   Вызывает RTM_MATRIXF_TRANSPOSE_4X4(range_group_extent[0], range_group_extent[1], range_group_extent[2], range_group_extent[3], range_group_extent[0], range_group_extent[1], range_group_extent[2], range_group_extent[3])
157   Если (rotation_format == rotation_format8::quatf_full)
160     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 0, &range_group_min[0], group_size * sizeof(float))
161     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 1, &range_group_min[1], group_size * sizeof(float))
162     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 2, &range_group_min[2], group_size * sizeof(float))
163     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 3, &range_group_min[3], group_size * sizeof(float))
166     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 4, &range_group_extent[0], group_size * sizeof(float))
167     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 5, &range_group_extent[1], group_size * sizeof(float))
168     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 6, &range_group_extent[2], group_size * sizeof(float))
169     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 7, &range_group_extent[3], group_size * sizeof(float))
171     Обновляет range_data операцией += с group_size * sizeof(float) * 8
173   Иначе
176     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 0, &range_group_min[0], group_size * sizeof(float))
177     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 1, &range_group_min[1], group_size * sizeof(float))
178     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 2, &range_group_min[2], group_size * sizeof(float))
181     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 3, &range_group_extent[0], group_size * sizeof(float))
182     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 4, &range_group_extent[1], group_size * sizeof(float))
183     Вызывает std::memcpy(range_data + group_size * sizeof(float) * 5, &range_group_extent[2], group_size * sizeof(float))
185     Обновляет range_data операцией += с group_size * sizeof(float) * 6
188 Иначе
191   Цикл — for (uint32_t group_index = 0; group_index < group_size; ++group_index)
193     Вызывает std::memcpy(range_data, &range_group_min[group_index], sizeof(rtm::float3f))
194     Вызывает std::memcpy(range_data + sizeof(rtm::float3f), &range_group_extent[group_index], sizeof(rtm::float3f))
195     Обновляет range_data операцией += с sizeof(rtm::float3f) * 2
199 Вызывает ACL_ASSERT(range_data <= range_data_end, "Invalid range data offset. Wrote too little data.")
199 Операция — (void)range_data_end
```

<a id="sym-32170"></a>

## acl::acl_impl::write_segment_range_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_range_data.h, строка 209 · function

```
uint32_t acl::acl_impl::write_segment_range_data(const segment_context & segment,range_reduction_flags8 range_reduction,uint8_t * range_data,uint32_t range_data_size,const uint32_t * output_bone_mapping,uint32_t num_output_bones)
```

AST · строки 209–341

```
211 Вызывает ACL_ASSERT(range_data != nullptr, "'range_data' cannot be null!")
212 Операция — (void)range_reduction
213 Операция — (void)range_data_size
223 Объявляет — const uint8_t* range_data_start = range_data;
224 Объявляет — const uint8_t* range_data_end = add_offset_to_ptr<uint8_t>(range_data, range_data_size);
229 Объявляет — alignas(16) uint8_t range_data_group[6 * 4] = { 0 };
231 Объявляет — auto group_filter_action = [range_reduction](animation_track_type8 group_type, uint32_t bone_index) { (void)bone_index; if (group_type == animation_track_type8::rotation) return are_any_enum_flags_set(range_reduction, range_reduction_flags8::rotations); else if (group_type == animation_track_type8::translation) return are_any_enum_flags_set(range_reduction, range_reduction_flags8::translations); else return are_any_enum_flags_set(range_reduction, range_reduction_flags8::scales); };
243 Объявляет — auto group_entry_action = [&segment, &range_data_group](animation_track_type8 group_type, uint32_t group_size, uint32_t bone_index) { const transform_streams& bone_stream = segment.bone_streams[bone_index]; if (group_type == animation_track_type8::rotation) { if (is_constant_bit_rate(bone_stream.rotations.get_bit_rate())) { const uint8_t* sample = bone_stream.rotations.get_raw_sample_ptr(0); // Swizzle into SOA form range_data_group[group_size + 0] = sample[1]; // sample.x top 8 bits range_data_group[group_size + 4] = sample[0]; // sample.x bottom 8 bits range_data_group[group_size + 8] = sample[3]; // sample.y top 8 bits range_data_group[group_size + 12] = sample[2]; // sample.y bottom 8 bits range_data_group[group_size + 16] = sample[5]; // sample.z top 8 bits range_data_group[group_size + 20] = sample[4]; // sample.z bottom 8 bits } else { const transform_range& bone_range = segment.ranges[bone_index]; const rtm::vector4f range_min = bone_range.rotation.get_min(); const rtm::vector4f range_extent = bone_range.rotation.get_extent(); // Swizzle into SOA form alignas(16) uint8_t range_min_buffer[16]; alignas(16) uint8_t range_extent_buffer[16]; pack_vector3_u24_unsafe(range_min, range_min_buffer); pack_vector3_u24_unsafe(range_extent, range_extent_buffer); range_data_group[group_size + 0] = range_min_buffer[0]; range_data_group[group_size + 4] = range_min_buffer[1]; range_data_group[group_size + 8] = range_min_buffer[2]; range_data_group[group_size + 12] = range_extent_buffer[0]; range_data_group[group_size + 16] = range_extent_buffer[1]; range_data_group[group_size + 20] = range_extent_buffer[2]; } } else if (group_type == animation_track_type8::translation) { if (is_constant_bit_rate(bone_stream.translations.get_bit_rate())) { const uint8_t* sample = bone_stream.translations.get_raw_sample_ptr(0); uint8_t* sub_track_range_data = &range_data_group[group_size * 6]; std::memcpy(sub_track_range_data, sample, 6); } else { const transform_range& bone_range = segment.ranges[bone_index]; const rtm::vector4f range_min = bone_range.translation.get_min(); const rtm::vector4f range_extent = bone_range.translation.get_extent(); uint8_t* sub_track_range_data = &range_data_group[group_size * 6]; pack_vector3_u24_unsafe(range_min, sub_track_range_data); pack_vector3_u24_unsafe(range_extent, sub_track_range_data + 3); } } else { if (is_constant_bit_rate(bone_stream.scales.get_bit_rate())) { const uint8_t* sample = bone_stream.scales.get_raw_sample_ptr(0); uint8_t* sub_track_range_data = &range_data_group[group_size * 6]; std::memcpy(sub_track_range_data, sample, 6); } else { const transform_range& bone_range = segment.ranges[bone_index]; const rtm::vector4f range_min = bone_range.scale.get_min(); const rtm::vector4f range_extent = bone_range.scale.get_extent(); uint8_t* sub_track_range_data = &range_data_group[group_size * 6]; pack_vector3_u24_unsafe(range_min, sub_track_range_data); pack_vector3_u24_unsafe(range_extent, sub_track_range_data + 3); } } };
324 Объявляет — auto group_flush_action = [&range_data, range_data_end, &range_data_group](animation_track_type8 group_type, uint32_t group_size) { const size_t copy_size = group_type == animation_track_type8::rotation ? 4 : group_size; std::memcpy(range_data, &range_data_group[0], copy_size * 6); range_data += copy_size * 6; // Zero out the temporary buffer for the final group to not contain partial garbage std::memset(&range_data_group[0], 0, sizeof(range_data_group)); ACL_ASSERT(range_data <= range_data_end, "Invalid range data offset. Wrote too little data."); (void)range_data_end; };
336 Вызывает animated_group_writer(segment, output_bone_mapping, num_output_bones, group_filter_action, group_entry_action, group_flush_action)
338 Вызывает ACL_ASSERT(range_data == range_data_end, "Invalid range data offset. Wrote too little data.")
340 Возвращает safe_static_cast<uint32_t>(range_data - range_data_start)
```

<a id="sym-32171"></a>

## acl::acl_impl::write_segment_range_data::__anon7f915c590402

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_range_data.h, строка 232 · function

```
acl::acl_impl::write_segment_range_data::__anon7f915c590402(animation_track_type8 group_type, uint32_t bone_index)
```

Лямбда AST · строки 232–241

```
231 Захват лямбды — [range_reduction]
233 Операция — (void)bone_index
235 Если (group_type == animation_track_type8::rotation)
236   Возвращает are_any_enum_flags_set(range_reduction, range_reduction_flags8::rotations)
237 Иначе
237   Если (group_type == animation_track_type8::translation)
238     Возвращает are_any_enum_flags_set(range_reduction, range_reduction_flags8::translations)
239   Иначе
240     Возвращает are_any_enum_flags_set(range_reduction, range_reduction_flags8::scales)
```

<a id="sym-32172"></a>

## acl::acl_impl::write_segment_range_data::__anon7f915c590502

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_range_data.h, строка 244 · function

```
acl::acl_impl::write_segment_range_data::__anon7f915c590502(animation_track_type8 group_type, uint32_t group_size, uint32_t bone_index)
```

Лямбда AST · строки 244–322

```
243 Захват лямбды — [&segment, &range_data_group]
245 Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
246 Если (group_type == animation_track_type8::rotation)
248   Если (is_constant_bit_rate(bone_stream.rotations.get_bit_rate()))
250     Объявляет — const uint8_t* sample = bone_stream.rotations.get_raw_sample_ptr(0);
253     Записывает в range_data_group[group_size + 0] значение sample[1]
254     Записывает в range_data_group[group_size + 4] значение sample[0]
255     Записывает в range_data_group[group_size + 8] значение sample[3]
256     Записывает в range_data_group[group_size + 12] значение sample[2]
257     Записывает в range_data_group[group_size + 16] значение sample[5]
258     Записывает в range_data_group[group_size + 20] значение sample[4]
260   Иначе
262     Объявляет — const transform_range& bone_range = segment.ranges[bone_index];
264     Объявляет — const rtm::vector4f range_min = bone_range.rotation.get_min();
265     Объявляет — const rtm::vector4f range_extent = bone_range.rotation.get_extent();
268     Объявляет — alignas(16) uint8_t range_min_buffer[16];
269     Объявляет — alignas(16) uint8_t range_extent_buffer[16];
270     Вызывает pack_vector3_u24_unsafe(range_min, range_min_buffer)
271     Вызывает pack_vector3_u24_unsafe(range_extent, range_extent_buffer)
273     Записывает в range_data_group[group_size + 0] значение range_min_buffer[0]
274     Записывает в range_data_group[group_size + 4] значение range_min_buffer[1]
275     Записывает в range_data_group[group_size + 8] значение range_min_buffer[2]
277     Записывает в range_data_group[group_size + 12] значение range_extent_buffer[0]
278     Записывает в range_data_group[group_size + 16] значение range_extent_buffer[1]
279     Записывает в range_data_group[group_size + 20] значение range_extent_buffer[2]
282 Иначе
282   Если (group_type == animation_track_type8::translation)
284     Если (is_constant_bit_rate(bone_stream.translations.get_bit_rate()))
286       Объявляет — const uint8_t* sample = bone_stream.translations.get_raw_sample_ptr(0);
287       Объявляет — uint8_t* sub_track_range_data = &range_data_group[group_size * 6];
288       Вызывает std::memcpy(sub_track_range_data, sample, 6)
290     Иначе
292       Объявляет — const transform_range& bone_range = segment.ranges[bone_index];
294       Объявляет — const rtm::vector4f range_min = bone_range.translation.get_min();
295       Объявляет — const rtm::vector4f range_extent = bone_range.translation.get_extent();
297       Объявляет — uint8_t* sub_track_range_data = &range_data_group[group_size * 6];
298       Вызывает pack_vector3_u24_unsafe(range_min, sub_track_range_data)
299       Вызывает pack_vector3_u24_unsafe(range_extent, sub_track_range_data + 3)
302   Иначе
304     Если (is_constant_bit_rate(bone_stream.scales.get_bit_rate()))
306       Объявляет — const uint8_t* sample = bone_stream.scales.get_raw_sample_ptr(0);
307       Объявляет — uint8_t* sub_track_range_data = &range_data_group[group_size * 6];
308       Вызывает std::memcpy(sub_track_range_data, sample, 6)
310     Иначе
312       Объявляет — const transform_range& bone_range = segment.ranges[bone_index];
314       Объявляет — const rtm::vector4f range_min = bone_range.scale.get_min();
315       Объявляет — const rtm::vector4f range_extent = bone_range.scale.get_extent();
317       Объявляет — uint8_t* sub_track_range_data = &range_data_group[group_size * 6];
318       Вызывает pack_vector3_u24_unsafe(range_min, sub_track_range_data)
319       Вызывает pack_vector3_u24_unsafe(range_extent, sub_track_range_data + 3)
```

<a id="sym-32173"></a>

## acl::acl_impl::write_segment_range_data::__anon7f915c590602

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_range_data.h, строка 325 · function

```
acl::acl_impl::write_segment_range_data::__anon7f915c590602(animation_track_type8 group_type, uint32_t group_size)
```

Лямбда AST · строки 325–334

```
324 Захват лямбды — [&range_data, range_data_end, &range_data_group]
326 Объявляет — const size_t copy_size = group_type == animation_track_type8::rotation ? 4 : group_size;
327 Вызывает std::memcpy(range_data, &range_data_group[0], copy_size * 6)
328 Обновляет range_data операцией += с copy_size * 6
331 Вызывает std::memset(&range_data_group[0], 0, sizeof(range_data_group))
333 Вызывает ACL_ASSERT(range_data <= range_data_end, "Invalid range data offset. Wrote too little data.")
333 Операция — (void)range_data_end
```

<a id="sym-32174"></a>

## acl::acl_impl::write_segment_start_indices

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_segment_data.h, строка 48 · function

```
uint32_t acl::acl_impl::write_segment_start_indices(const clip_context & clip,uint32_t * segment_start_indices)
```

AST · строки 48–65

```
50 Объявляет — uint32_t size_written = 0;
52 Объявляет — const uint32_t num_segments = clip.num_segments;
53 Цикл — for (uint32_t segment_index = 0; segment_index < num_segments; ++segment_index)
55   Объявляет — const segment_context& segment = clip.segments[segment_index];
56   Записывает в segment_start_indices[segment_index] значение segment.clip_sample_offset
57   Обновляет size_written операцией += с sizeof(uint32_t)
61 Записывает в segment_start_indices[clip.num_segments] значение 0xFFFFFFFFU
62 Обновляет size_written операцией += с sizeof(uint32_t)
64 Возвращает size_written
```

<a id="sym-32175"></a>

## acl::acl_impl::write_segment_headers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_segment_data.h, строка 67 · function

```
uint32_t acl::acl_impl::write_segment_headers(const clip_context & clip,const compression_settings & settings,segment_header * segment_headers,uint32_t segment_data_start_offset)
```

AST · строки 67–122

```
69 Объявляет — uint32_t size_written = 0;
71 Объявляет — const uint32_t format_per_track_data_size = get_format_per_track_data_size(clip, settings.rotation_format, settings.translation_format, settings.scale_format);
72 Объявляет — const bool has_stripped_keyframes = clip.has_stripped_keyframes;
73 Объявляет — stripped_segment_header_t* stripped_segment_headers = static_cast<stripped_segment_header_t*>(segment_headers);
75 Объявляет — uint32_t segment_data_offset = segment_data_start_offset;
76 Цикл — for (uint32_t segment_index = 0; segment_index < clip.num_segments; ++segment_index)
78   Объявляет — const segment_context& segment = clip.segments[segment_index];
80   Если (has_stripped_keyframes)
82     Объявляет — stripped_segment_header_t& header = stripped_segment_headers[segment_index];
84     Вызывает ACL_ASSERT(header.animated_pose_bit_size == 0, "Buffer overrun detected")
86     Записывает в header.animated_pose_bit_size значение segment.animated_pose_bit_size
87     Записывает в header.animated_rotation_bit_size значение segment.animated_rotation_bit_size
88     Записывает в header.animated_translation_bit_size значение segment.animated_translation_bit_size
89     Записывает в header.segment_data значение segment_data_offset
90     Записывает в header.sample_indices значение segment.hard_keyframes
92     Записывает в segment_data_offset значение align_to(segment_data_offset + format_per_track_data_size, 2)
93     Записывает в segment_data_offset значение align_to(segment_data_offset + segment.range_data_size, 4)
94     Записывает в segment_data_offset значение segment_data_offset + segment.animated_data_size
96     Обновляет size_written операцией += с sizeof(stripped_segment_header_t)
98     Вызывает ACL_ASSERT((segment_data_offset - (uint32_t)header.segment_data) == segment.segment_data_size, "Unexpected segment size")
100   Иначе
102     Объявляет — segment_header& header = segment_headers[segment_index];
104     Вызывает ACL_ASSERT(header.animated_pose_bit_size == 0, "Buffer overrun detected")
106     Записывает в header.animated_pose_bit_size значение segment.animated_pose_bit_size
107     Записывает в header.animated_rotation_bit_size значение segment.animated_rotation_bit_size
108     Записывает в header.animated_translation_bit_size значение segment.animated_translation_bit_size
109     Записывает в header.segment_data значение segment_data_offset
111     Записывает в segment_data_offset значение align_to(segment_data_offset + format_per_track_data_size, 2)
112     Записывает в segment_data_offset значение align_to(segment_data_offset + segment.range_data_size, 4)
113     Записывает в segment_data_offset значение segment_data_offset + segment.animated_data_size
115     Обновляет size_written операцией += с sizeof(segment_header)
117     Вызывает ACL_ASSERT((segment_data_offset - (uint32_t)header.segment_data) == segment.segment_data_size, "Unexpected segment size")
121 Возвращает size_written
```

<a id="sym-32176"></a>

## acl::acl_impl::write_segment_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_segment_data.h, строка 124 · function

```
uint32_t acl::acl_impl::write_segment_data(const clip_context & clip,const compression_settings & settings,range_reduction_flags8 range_reduction,segment_header * segment_headers,transform_tracks_header & header,const uint32_t * output_bone_mapping,uint32_t num_output_bones)
```

AST · строки 124–178

```
126 Объявляет — const uint32_t format_per_track_data_size = get_format_per_track_data_size(clip, settings.rotation_format, settings.translation_format, settings.scale_format);
127 Объявляет — const bool has_stripped_keyframes = clip.has_stripped_keyframes;
128 Объявляет — stripped_segment_header_t* stripped_segment_headers = static_cast<stripped_segment_header_t*>(segment_headers);
130 Объявляет — uint32_t size_written = 0;
132 Объявляет — const uint32_t num_segments = clip.num_segments;
133 Цикл — for (uint32_t segment_index = 0; segment_index < num_segments; ++segment_index)
135   Объявляет — const segment_context& segment = clip.segments[segment_index];
137   Объявляет — uint8_t* format_per_track_data = nullptr;
138   Объявляет — uint8_t* range_data = nullptr;
139   Объявляет — uint8_t* animated_data = nullptr;
141   Если (has_stripped_keyframes)
143     Объявляет — stripped_segment_header_t& segment_header_ = stripped_segment_headers[segment_index];
144     Вызывает header.get_segment_data(segment_header_, format_per_track_data, range_data, animated_data)
146   Иначе
148     Объявляет — segment_header& segment_header_ = segment_headers[segment_index];
149     Вызывает header.get_segment_data(segment_header_, format_per_track_data, range_data, animated_data)
152   Вызывает ACL_ASSERT(format_per_track_data[0] == 0, "Buffer overrun detected")
153   Вызывает ACL_ASSERT(range_data[0] == 0, "Buffer overrun detected")
154   Вызывает ACL_ASSERT(animated_data[0] == 0, "Buffer overrun detected")
156   Если (format_per_track_data_size != 0)
158     Объявляет — const uint32_t size = write_format_per_track_data(segment, format_per_track_data, format_per_track_data_size, output_bone_mapping, num_output_bones);
159     Вызывает ACL_ASSERT(size == format_per_track_data_size, "Unexpected format per track data size")
159     Операция — (void)size
162   Если (segment.range_data_size != 0)
164     Объявляет — const uint32_t size = write_segment_range_data(segment, range_reduction, range_data, segment.range_data_size, output_bone_mapping, num_output_bones);
165     Вызывает ACL_ASSERT(size == segment.range_data_size, "Unexpected range data size")
165     Операция — (void)size
168   Если (segment.animated_data_size != 0)
170     Объявляет — const uint32_t size = write_animated_track_data(segment, animated_data, segment.animated_data_size, output_bone_mapping, num_output_bones);
171     Вызывает ACL_ASSERT(size == segment.animated_data_size, "Unexpected animated data size")
171     Операция — (void)size
174   Обновляет size_written операцией += с segment.segment_data_size
177 Возвращает size_written
```

<a id="sym-32177"></a>

## acl::acl_impl::write_summary_segment_stats

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 53 · function

```
void acl::acl_impl::write_summary_segment_stats(const segment_context & segment,rotation_format8 rotation_format,vector_format8 translation_format,vector_format8 scale_format,sjson::ObjectWriter & writer)
```

AST · строки 53–86

```
55 Записывает в writer["segment_index"] значение segment.segment_index
56 Записывает в writer["num_samples"] значение segment.num_samples
58 Объявляет — const uint32_t format_per_track_data_size = get_format_per_track_data_size(*segment.clip, rotation_format, translation_format, scale_format);
60 Объявляет — uint32_t segment_size = 0;
61 Обновляет segment_size операцией += с format_per_track_data_size
62 Записывает в segment_size значение align_to(segment_size, 2)
63 Обновляет segment_size операцией += с segment.range_data_size
64 Записывает в segment_size значение align_to(segment_size, 4)
65 Обновляет segment_size операцией += с segment.animated_data_size
67 Записывает в writer["segment_size"] значение segment_size
68 Записывает в writer["animated_frame_size"] значение double(segment.animated_pose_bit_size) / 8.0
70 Если (segment.clip->has_stripped_keyframes)
72   Объявляет — const bitset_description hard_keyframes_desc = bitset_description::make_from_num_bits<32>();
73   Объявляет — const uint32_t num_retained_keyframes = bitset_count_set_bits(&segment.hard_keyframes, hard_keyframes_desc);
74   Объявляет — const uint32_t num_stripped_keyframes = segment.num_samples - num_retained_keyframes;
75   Записывает в writer["num_stripped_keyframes"] значение num_stripped_keyframes
78 Если (segment.contributing_error != nullptr)
80   Записывает в writer["num_trivial_keyframes"] значение (uint32_t)std::count_if(segment.contributing_error, segment.contributing_error + segment.num_samples, [](const keyframe_stripping_metadata_t& keyframe_metadata) { return keyframe_metadata.is_keyframe_trivial; })
```

<a id="sym-32178"></a>

## acl::acl_impl::write_summary_segment_stats::__anon1ee5e0c20102

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 82 · function

```
acl::acl_impl::write_summary_segment_stats::__anon1ee5e0c20102(const keyframe_stripping_metadata_t& keyframe_metadata)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — []
83 Возвращает keyframe_metadata.is_keyframe_trivial
```

<a id="sym-32179"></a>

## acl::acl_impl::write_detailed_segment_stats

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 88 · function

```
void acl::acl_impl::write_detailed_segment_stats(const segment_context & segment,sjson::ObjectWriter & writer)
```

AST · строки 88–121

```
90 Объявляет — uint32_t bit_rate_counts[k_num_bit_rates] = { 0 };
92 Перебор — for (const transform_streams& bone_stream : segment.const_bone_iterator())
94   Объявляет — const uint8_t rotation_bit_rate = bone_stream.rotations.get_bit_rate();
95   Если (rotation_bit_rate != k_invalid_bit_rate)
96     Операция — bit_rate_counts[rotation_bit_rate]++
98   Объявляет — const uint8_t translation_bit_rate = bone_stream.translations.get_bit_rate();
99   Если (translation_bit_rate != k_invalid_bit_rate)
100     Операция — bit_rate_counts[translation_bit_rate]++
102   Объявляет — const uint8_t scale_bit_rate = bone_stream.scales.get_bit_rate();
103   Если (scale_bit_rate != k_invalid_bit_rate)
104     Операция — bit_rate_counts[scale_bit_rate]++
107 Записывает в writer["bit_rate_counts"] значение [&](sjson::ArrayWriter& bitrate_writer) { for (uint32_t bit_rate = 0; bit_rate < k_num_bit_rates; ++bit_rate) bitrate_writer.push(bit_rate_counts[bit_rate]); }
114 Объявляет — const uint32_t animated_pose_byte_size = align_to(segment.animated_pose_bit_size * 2, 8) / 8;
115 Объявляет — constexpr uint32_t k_cache_line_byte_size = 64;
117 Объявляет — const uint32_t num_segment_header_cache_lines = align_to(segment.total_header_size, k_cache_line_byte_size) / k_cache_line_byte_size;
118 Объявляет — const uint32_t num_animated_pose_cache_lines = align_to(animated_pose_byte_size, k_cache_line_byte_size) / k_cache_line_byte_size;
119 Записывает в writer["decomp_touched_bytes"] значение segment.clip->decomp_touched_bytes + segment.total_header_size + animated_pose_byte_size
120 Записывает в writer["decomp_touched_cache_lines"] значение segment.clip->decomp_touched_cache_lines + num_segment_header_cache_lines + num_animated_pose_cache_lines
```

<a id="sym-32180"></a>

## acl::acl_impl::write_detailed_segment_stats::__anon1ee5e0c20202

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 108 · function

```
acl::acl_impl::write_detailed_segment_stats::__anon1ee5e0c20202(sjson::ArrayWriter& bitrate_writer)
```

Лямбда AST · строки 108–111

```
107 Захват лямбды — [&]
109 Цикл — for (uint32_t bit_rate = 0; bit_rate < k_num_bit_rates; ++bit_rate)
110   Вызывает bitrate_writer.push(bit_rate_counts[bit_rate])
```

<a id="sym-32181"></a>

## acl::acl_impl::write_exhaustive_segment_stats

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 123 · function

```
void acl::acl_impl::write_exhaustive_segment_stats(iallocator & allocator,const segment_context & segment,const clip_context & raw_clip_context,const clip_context & additive_base_clip_context,const compression_settings & settings,const track_array_qvvf & track_list,sjson::ObjectWriter & writer)
```

AST · строки 123–241

```
125 Объявляет — const uint32_t num_bones = raw_clip_context.num_bones;
126 Объявляет — const bool has_scale = segment_context_has_scale(segment);
128 Вызывает ACL_ASSERT(!settings.error_metric->needs_conversion(has_scale), "Error metric conversion not supported")
130 Объявляет — const auto local_to_object_space_impl = std::mem_fn(has_scale ? &itransform_error_metric::local_to_object_space : &itransform_error_metric::local_to_object_space_no_scale);
131 Объявляет — const auto calculate_error_impl = std::mem_fn(has_scale ? &itransform_error_metric::calculate_error : &itransform_error_metric::calculate_error_no_scale);
132 Объявляет — const auto apply_additive_to_base_impl = std::mem_fn(has_scale ? &itransform_error_metric::apply_additive_to_base : &itransform_error_metric::apply_additive_to_base_no_scale);
134 Объявляет — rtm::qvvf* raw_local_pose = allocate_type_array<rtm::qvvf>(allocator, num_bones);
135 Объявляет — rtm::qvvf* base_local_pose = allocate_type_array<rtm::qvvf>(allocator, num_bones);
136 Объявляет — rtm::qvvf* lossy_local_pose = allocate_type_array<rtm::qvvf>(allocator, num_bones);
138 Объявляет — rtm::qvvf* raw_object_pose = allocate_type_array<rtm::qvvf>(allocator, num_bones);
139 Объявляет — rtm::qvvf* lossy_object_pose = allocate_type_array<rtm::qvvf>(allocator, num_bones);
141 Объявляет — uint32_t* parent_transform_indices = allocate_type_array<uint32_t>(allocator, num_bones);
142 Объявляет — uint32_t* self_transform_indices = allocate_type_array<uint32_t>(allocator, num_bones);
144 Цикл — for (uint32_t transform_index = 0; transform_index < num_bones; ++transform_index)
146   Объявляет — const track_qvvf& track = track_list[transform_index];
147   Объявляет — const track_desc_transformf& desc = track.get_description();
149   Записывает в parent_transform_indices[transform_index] значение desc.parent_index
150   Записывает в self_transform_indices[transform_index] значение transform_index
153 Объявляет — const float sample_rate = raw_clip_context.sample_rate;
154 Объявляет — const float ref_duration = calculate_finite_duration(raw_clip_context.num_samples, sample_rate);
156 Объявляет — itransform_error_metric::apply_additive_to_base_args apply_additive_to_base_args_raw;
157 Записывает в apply_additive_to_base_args_raw.dirty_transform_indices значение self_transform_indices
158 Записывает в apply_additive_to_base_args_raw.num_dirty_transforms значение num_bones
159 Записывает в apply_additive_to_base_args_raw.local_transforms значение raw_local_pose
160 Записывает в apply_additive_to_base_args_raw.base_transforms значение base_local_pose
161 Записывает в apply_additive_to_base_args_raw.num_transforms значение num_bones
163 Объявляет — itransform_error_metric::apply_additive_to_base_args apply_additive_to_base_args_lossy = apply_additive_to_base_args_raw;
164 Записывает в apply_additive_to_base_args_lossy.local_transforms значение lossy_local_pose
166 Объявляет — itransform_error_metric::local_to_object_space_args local_to_object_space_args_raw;
167 Записывает в local_to_object_space_args_raw.dirty_transform_indices значение self_transform_indices
168 Записывает в local_to_object_space_args_raw.num_dirty_transforms значение num_bones
169 Записывает в local_to_object_space_args_raw.parent_transform_indices значение parent_transform_indices
170 Записывает в local_to_object_space_args_raw.local_transforms значение raw_local_pose
171 Записывает в local_to_object_space_args_raw.num_transforms значение num_bones
173 Объявляет — itransform_error_metric::local_to_object_space_args local_to_object_space_args_lossy = local_to_object_space_args_raw;
174 Записывает в local_to_object_space_args_lossy.local_transforms значение lossy_local_pose
176 Объявляет — track_error worst_bone_error;
178 Записывает в writer["error_per_frame_and_bone"] значение [&](sjson::ArrayWriter& frames_writer) { for (uint32_t sample_index = 0; sample_index < segment.num_samples; ++sample_index) { const float sample_time = rtm::scalar_min(float(segment.clip_sample_offset + sample_index) / sample_rate, ref_duration); sample_streams(raw_clip_context.segments[0].bone_streams, num_bones, sample_time, raw_local_pose); sample_streams(segment.bone_streams, num_bones, sample_time, lossy_local_pose); if (raw_clip_context.has_additive_base) { const float normalized_sample_time = additive_base_clip_context.num_samples > 1 ? (sample_time / ref_duration) : 0.0F; const float additive_sample_time = additive_base_clip_context.num_samples > 1 ? (normalized_sample_time * additive_base_clip_context.duration) : 0.0F; sample_streams(additive_base_clip_context.segments[0].bone_streams, num_bones, additive_sample_time, base_local_pose); apply_additive_to_base_impl(settings.error_metric, apply_additive_to_base_args_raw, raw_local_pose); apply_additive_to_base_impl(settings.error_metric, apply_additive_to_base_args_lossy, lossy_local_pose); } local_to_object_space_impl(settings.error_metric, local_to_object_space_args_raw, raw_object_pose); local_to_object_space_impl(settings.error_metric, local_to_object_space_args_lossy, lossy_object_pose); frames_writer.push_newline(); frames_writer.push([&](sjson::ArrayWriter& frame_writer) { for (uint32_t bone_index = 0; bone_index < num_bones; ++bone_index) { const track_qvvf& track = track_list[bone_index]; const track_desc_transformf& desc = track.get_description(); itransform_error_metric::calculate_error_args calculate_error_args; calculate_error_args.transform0 = raw_object_pose + bone_index; calculate_error_args.transform1 = lossy_object_pose + bone_index; calculate_error_args.construct_sphere_shell(desc.shell_distance); const float error = rtm::scalar_cast(calculate_error_impl(settings.error_metric, calculate_error_args)); frame_writer.push(error); if (error > worst_bone_error.error) { worst_bone_error.error = error; worst_bone_error.index = bone_index; worst_bone_error.sample_time = sample_time; } } }); } }
228 Записывает в writer["max_error"] значение worst_bone_error.error
229 Записывает в writer["worst_bone"] значение worst_bone_error.index
230 Записывает в writer["worst_time"] значение worst_bone_error.sample_time
232 Вызывает deallocate_type_array(allocator, raw_local_pose, num_bones)
233 Вызывает deallocate_type_array(allocator, base_local_pose, num_bones)
234 Вызывает deallocate_type_array(allocator, lossy_local_pose, num_bones)
236 Вызывает deallocate_type_array(allocator, raw_object_pose, num_bones)
237 Вызывает deallocate_type_array(allocator, lossy_object_pose, num_bones)
239 Вызывает deallocate_type_array(allocator, parent_transform_indices, num_bones)
240 Вызывает deallocate_type_array(allocator, self_transform_indices, num_bones)
```

<a id="sym-32182"></a>

## acl::acl_impl::write_exhaustive_segment_stats::__anon1ee5e0c20302

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 179 · function

```
acl::acl_impl::write_exhaustive_segment_stats::__anon1ee5e0c20302(sjson::ArrayWriter& frames_writer)
```

Лямбда AST · строки 179–226

```
178 Захват лямбды — [&]
180 Цикл — for (uint32_t sample_index = 0; sample_index < segment.num_samples; ++sample_index)
182   Объявляет — const float sample_time = rtm::scalar_min(float(segment.clip_sample_offset + sample_index) / sample_rate, ref_duration);
184   Вызывает sample_streams(raw_clip_context.segments[0].bone_streams, num_bones, sample_time, raw_local_pose)
185   Вызывает sample_streams(segment.bone_streams, num_bones, sample_time, lossy_local_pose)
187   Если (raw_clip_context.has_additive_base)
189     Объявляет — const float normalized_sample_time = additive_base_clip_context.num_samples > 1 ? (sample_time / ref_duration) : 0.0F;
190     Объявляет — const float additive_sample_time = additive_base_clip_context.num_samples > 1 ? (normalized_sample_time * additive_base_clip_context.duration) : 0.0F;
191     Вызывает sample_streams(additive_base_clip_context.segments[0].bone_streams, num_bones, additive_sample_time, base_local_pose)
193     Вызывает apply_additive_to_base_impl(settings.error_metric, apply_additive_to_base_args_raw, raw_local_pose)
194     Вызывает apply_additive_to_base_impl(settings.error_metric, apply_additive_to_base_args_lossy, lossy_local_pose)
197   Вызывает local_to_object_space_impl(settings.error_metric, local_to_object_space_args_raw, raw_object_pose)
198   Вызывает local_to_object_space_impl(settings.error_metric, local_to_object_space_args_lossy, lossy_object_pose)
200   Вызывает frames_writer.push_newline()
201   Вызывает frames_writer.push([&](sjson::ArrayWriter& frame_writer) { for (uint32_t bone_index = 0; bone_index < num_bones; ++bone_index) { const track_qvvf& track = track_list[bone_index]; const track_desc_transformf& desc = track.get_description(); itransform_error_metric::calculate_error_args calculate_error_args; calculate_error_args.transform0 = raw_object_pose + bone_index; calculate_error_args.transform1 = lossy_object_pose + bone_index; calculate_error_args.construct_sphere_shell(desc.shell_distance); const float error = rtm::scalar_cast(calculate_error_impl(settings.error_metric, calculate_error_args)); frame_writer.push(error); if (error > worst_bone_error.error) { worst_bone_error.error = error; worst_bone_error.index = bone_index; worst_bone_error.sample_time = sample_time; } } })
```

<a id="sym-32183"></a>

## acl::acl_impl::write_exhaustive_segment_stats::__anon1ee5e0c20302::__anon1ee5e0c20402

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 202 · function

```
acl::acl_impl::write_exhaustive_segment_stats::__anon1ee5e0c20302::__anon1ee5e0c20402(sjson::ArrayWriter& frame_writer)
```

Лямбда AST · строки 202–224

```
201 Захват лямбды — [&]
203 Цикл — for (uint32_t bone_index = 0; bone_index < num_bones; ++bone_index)
205   Объявляет — const track_qvvf& track = track_list[bone_index];
206   Объявляет — const track_desc_transformf& desc = track.get_description();
208   Объявляет — itransform_error_metric::calculate_error_args calculate_error_args;
209   Записывает в calculate_error_args.transform0 значение raw_object_pose + bone_index
210   Записывает в calculate_error_args.transform1 значение lossy_object_pose + bone_index
211   Вызывает calculate_error_args.construct_sphere_shell(desc.shell_distance)
213   Объявляет — const float error = rtm::scalar_cast(calculate_error_impl(settings.error_metric, calculate_error_args));
215   Вызывает frame_writer.push(error)
217   Если (error > worst_bone_error.error)
219     Записывает в worst_bone_error.error значение error
220     Записывает в worst_bone_error.index значение bone_index
221     Записывает в worst_bone_error.sample_time значение sample_time
```

<a id="sym-32184"></a>

## acl::acl_impl::calculate_clip_metadata_common_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 243 · function

```
uint32_t acl::acl_impl::calculate_clip_metadata_common_size(const clip_context & clip,const compressed_tracks & compressed_clip)
```

AST · строки 243–259

```
245 Объявляет — const uint32_t segment_header_size = compressed_clip.has_database() || compressed_clip.has_stripped_keyframes() ? sizeof(stripped_segment_header_t) : sizeof(segment_header);
247 Объявляет — uint32_t result = 0;
250 Обновляет result операцией += с clip.num_segments > 1 ? (uint32_t(sizeof(uint32_t)) * (clip.num_segments + 1)) : 0
251 Обновляет result операцией += с segment_header_size * clip.num_segments
254 Объявляет — const bitset_description bitset_desc = bitset_description::make_from_num_bits(compressed_clip.get_num_tracks());
255 Обновляет result операцией += с bitset_desc.get_num_bytes()
256 Обновляет result операцией += с bitset_desc.get_num_bytes()
258 Возвращает result
```

<a id="sym-32185"></a>

## acl::acl_impl::calculate_segment_metadata_common_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 261 · function

```
uint32_t acl::acl_impl::calculate_segment_metadata_common_size(const clip_context & clip,const compression_settings & settings)
```

AST · строки 261–289

```
263 Объявляет — const bool is_rotation_variable = is_rotation_format_variable(settings.rotation_format);
264 Объявляет — const bool is_translation_variable = is_vector_format_variable(settings.translation_format);
265 Объявляет — const bool is_scale_variable = is_vector_format_variable(settings.scale_format);
268 Объявляет — const segment_context& segment = clip.segments[0];
270 Объявляет — uint32_t result = 0;
272 Перебор — for (const transform_streams& bone_stream : segment.const_bone_iterator())
274   Если (bone_stream.is_stripped_from_output())
275     Переходит к следующей итерации — continue;
278   Если (!bone_stream.is_rotation_constant && is_rotation_variable)
279     Операция — result++
281   Если (!bone_stream.is_translation_constant && is_translation_variable)
282     Операция — result++
284   Если (!bone_stream.is_scale_constant && is_scale_variable)
285     Операция — result++
288 Возвращает result * clip.num_segments
```

<a id="sym-32186"></a>

## acl::acl_impl::calculate_segment_metadata_rotation_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 291 · function

```
uint32_t acl::acl_impl::calculate_segment_metadata_rotation_size(const clip_context & clip,range_reduction_flags8 range_reduction)
```

AST · строки 291–315

```
293 Если (clip.num_segments == 1)
294   Возвращает 0
297 Объявляет — const segment_context& segment = clip.segments[0];
299 Объявляет — uint32_t result = 0;
301 Перебор — for (const transform_streams& bone_stream : segment.const_bone_iterator())
303   Если (bone_stream.is_stripped_from_output())
304     Переходит к следующей итерации — continue;
307   Если (are_any_enum_flags_set(range_reduction, range_reduction_flags8::rotations) && !bone_stream.is_rotation_constant)
309     Объявляет — const uint32_t num_components = bone_stream.rotations.get_rotation_format() == rotation_format8::quatf_full ? 8U : 6U;
310     Обновляет result операцией += с num_components * k_segment_range_reduction_num_bytes_per_component
314 Возвращает result * clip.num_segments
```

<a id="sym-32187"></a>

## acl::acl_impl::calculate_segment_metadata_translation_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 317 · function

```
uint32_t acl::acl_impl::calculate_segment_metadata_translation_size(const clip_context & clip,range_reduction_flags8 range_reduction)
```

AST · строки 317–338

```
319 Если (clip.num_segments == 1)
320   Возвращает 0
323 Объявляет — const segment_context& segment = clip.segments[0];
325 Объявляет — uint32_t result = 0;
327 Перебор — for (const transform_streams& bone_stream : segment.const_bone_iterator())
329   Если (bone_stream.is_stripped_from_output())
330     Переходит к следующей итерации — continue;
333   Если (are_any_enum_flags_set(range_reduction, range_reduction_flags8::translations) && !bone_stream.is_translation_constant)
334     Обновляет result операцией += с k_segment_range_reduction_num_bytes_per_component * 6
337 Возвращает result * clip.num_segments
```

<a id="sym-32188"></a>

## acl::acl_impl::calculate_segment_metadata_scale_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 340 · function

```
uint32_t acl::acl_impl::calculate_segment_metadata_scale_size(const clip_context & clip,range_reduction_flags8 range_reduction)
```

AST · строки 340–361

```
342 Если (clip.num_segments == 1)
343   Возвращает 0
346 Объявляет — const segment_context& segment = clip.segments[0];
348 Объявляет — uint32_t result = 0;
350 Перебор — for (const transform_streams& bone_stream : segment.const_bone_iterator())
352   Если (bone_stream.is_stripped_from_output())
353     Переходит к следующей итерации — continue;
356   Если (are_any_enum_flags_set(range_reduction, range_reduction_flags8::scales) && !bone_stream.is_scale_constant)
357     Обновляет result операцией += с k_segment_range_reduction_num_bytes_per_component * 6
360 Возвращает result * clip.num_segments
```

<a id="sym-32189"></a>

## acl::acl_impl::calculate_segment_animated_rotation_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 363 · function

```
uint32_t acl::acl_impl::calculate_segment_animated_rotation_size(const clip_context & clip)
```

AST · строки 363–371

```
365 Объявляет — uint32_t result = 0;
367 Перебор — for (const segment_context& segment : clip.segment_iterator())
368   Обновляет result операцией += с align_to(segment.animated_rotation_bit_size * segment.num_samples, 8) / 8
370 Возвращает result
```

<a id="sym-32190"></a>

## acl::acl_impl::calculate_segment_animated_translation_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 373 · function

```
uint32_t acl::acl_impl::calculate_segment_animated_translation_size(const clip_context & clip)
```

AST · строки 373–381

```
375 Объявляет — uint32_t result = 0;
377 Перебор — for (const segment_context& segment : clip.segment_iterator())
378   Обновляет result операцией += с align_to(segment.animated_translation_bit_size * segment.num_samples, 8) / 8
380 Возвращает result
```

<a id="sym-32191"></a>

## acl::acl_impl::calculate_segment_animated_scale_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 383 · function

```
uint32_t acl::acl_impl::calculate_segment_animated_scale_size(const clip_context & clip)
```

AST · строки 383–391

```
385 Объявляет — uint32_t result = 0;
387 Перебор — for (const segment_context& segment : clip.segment_iterator())
388   Обновляет result операцией += с align_to(segment.animated_scale_bit_size * segment.num_samples, 8) / 8
390 Возвращает result
```

<a id="sym-32192"></a>

## acl::acl_impl::calculate_segment_animated_data_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 393 · function

```
uint32_t acl::acl_impl::calculate_segment_animated_data_size(const clip_context & clip)
```

AST · строки 393–401

```
395 Объявляет — uint32_t result = 0;
397 Перебор — for (const segment_context& segment : clip.segment_iterator())
398   Обновляет result операцией += с segment.animated_data_size
400 Возвращает result
```

<a id="sym-32193"></a>

## acl::acl_impl::write_stats

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 403 · function

```
void acl::acl_impl::write_stats(iallocator & allocator,const track_array_qvvf & track_list,const clip_context & clip,const compressed_tracks & compressed_clip,const compression_settings & settings,const compression_segmenting_settings & segmenting_settings,range_reduction_flags8 range_reduction,const clip_context & raw_clip,const clip_context & additive_base_clip_context,const scope_profiler & compression_time,output_stats & stats)
```

AST · строки 403–611

```
409 Вызывает ACL_ASSERT(stats.writer != nullptr, "Attempted to log stats without a writer")
410 Если (stats.writer == nullptr)
411   Завершает вызов без значения
413 Объявляет — const uint32_t raw_size = track_list.get_raw_size();
414 Объявляет — const uint32_t compressed_size = compressed_clip.get_size();
415 Объявляет — const double compression_ratio = double(raw_size) / double(compressed_size);
417 Объявляет — const bitset_description hard_keyframes_desc = bitset_description::make_from_num_bits<32>();
418 Объявляет — uint32_t total_num_stripped_keyframes = 0;
419 Если (clip.has_stripped_keyframes)
421   Перебор — for (const segment_context& segment : clip.segment_iterator())
423     Объявляет — const uint32_t num_retained_keyframes = bitset_count_set_bits(&segment.hard_keyframes, hard_keyframes_desc);
424     Объявляет — const uint32_t num_stripped_keyframes = segment.num_samples - num_retained_keyframes;
425     Обновляет total_num_stripped_keyframes операцией += с num_stripped_keyframes
429 Объявляет — uint32_t num_trivial_keyframes = 0;
430 Перебор — for (const segment_context& segment : clip.segment_iterator())
432   Если (segment.contributing_error != nullptr)
434     Обновляет num_trivial_keyframes операцией += с static_cast<uint32_t>(std::count_if(segment.contributing_error, segment.contributing_error + segment.num_samples, [](const keyframe_stripping_metadata_t& keyframe_metadata) { return keyframe_metadata.is_keyframe_trivial; }))
442 Объявляет — uint32_t longest_chain_length = 0;
443 Объявляет — const bitset_description transform_bitset_desc = bitset_description::make_from_num_bits(clip.num_bones);
444 Цикл — for (uint32_t leaf_index = 0; leaf_index < clip.num_leaf_transforms; ++leaf_index)
446   Объявляет — const uint32_t* transform_chain = clip.leaf_transform_chains + (leaf_index * transform_bitset_desc.get_size());
447   Объявляет — const uint32_t num_chain_transforms = bitset_count_set_bits(transform_chain, transform_bitset_desc);
448   Записывает в longest_chain_length значение std::max<uint32_t>(longest_chain_length, num_chain_transforms)
451 Объявляет — sjson::ObjectWriter& writer = *stats.writer;
452 Записывает в writer["algorithm_name"] значение get_algorithm_name(algorithm_type8::uniformly_sampled)
453 Записывает в writer["algorithm_uid"] значение settings.get_hash()
454 Записывает в writer["clip_name"] значение track_list.get_name().c_str()
455 Записывает в writer["raw_size"] значение raw_size
456 Записывает в writer["compressed_size"] значение compressed_size
457 Записывает в writer["compression_ratio"] значение compression_ratio
458 Записывает в writer["compression_time"] значение compression_time.get_elapsed_seconds()
459 Записывает в writer["duration"] значение compressed_clip.get_duration()
460 Записывает в writer["num_samples"] значение compressed_clip.get_num_samples_per_track()
461 Записывает в writer["num_bones"] значение compressed_clip.get_num_tracks()
462 Записывает в writer["rotation_format"] значение get_rotation_format_name(settings.rotation_format)
463 Записывает в writer["translation_format"] значение get_vector_format_name(settings.translation_format)
464 Записывает в writer["scale_format"] значение get_vector_format_name(settings.scale_format)
465 Записывает в writer["has_scale"] значение clip.has_scale
466 Записывает в writer["looping"] значение compressed_clip.get_looping_policy() == sample_looping_policy::wrap
467 Записывает в writer["num_stripped_keyframes"] значение total_num_stripped_keyframes
468 Записывает в writer["num_trivial_keyframes"] значение num_trivial_keyframes
469 Записывает в writer["longest_chain_length"] значение longest_chain_length
470 Записывает в writer["error_metric"] значение settings.error_metric->get_name()
472 Если (are_all_enum_flags_set(stats.logging, stat_logging::detailed) || are_all_enum_flags_set(stats.logging, stat_logging::exhaustive))
474   Объявляет — uint32_t num_default_rotation_tracks = 0;
475   Объявляет — uint32_t num_default_translation_tracks = 0;
476   Объявляет — uint32_t num_default_scale_tracks = 0;
477   Объявляет — uint32_t num_constant_rotation_tracks = 0;
478   Объявляет — uint32_t num_constant_translation_tracks = 0;
479   Объявляет — uint32_t num_constant_scale_tracks = 0;
480   Объявляет — uint32_t num_animated_rotation_tracks = 0;
481   Объявляет — uint32_t num_animated_translation_tracks = 0;
482   Объявляет — uint32_t num_animated_scale_tracks = 0;
484   Перебор — for (const transform_streams& bone_stream : clip.segments[0].bone_iterator())
486     Если (bone_stream.is_stripped_from_output())
487       Переходит к следующей итерации — continue;
489     Если (bone_stream.is_rotation_default)
490       Операция — num_default_rotation_tracks++
491     Иначе
491       Если (bone_stream.is_rotation_constant)
492         Операция — num_constant_rotation_tracks++
493       Иначе
494         Операция — num_animated_rotation_tracks++
496     Если (bone_stream.is_translation_default)
497       Операция — num_default_translation_tracks++
498     Иначе
498       Если (bone_stream.is_translation_constant)
499         Операция — num_constant_translation_tracks++
500       Иначе
501         Операция — num_animated_translation_tracks++
503     Если (bone_stream.is_scale_default)
504       Операция — num_default_scale_tracks++
505     Иначе
505       Если (bone_stream.is_scale_constant)
506         Операция — num_constant_scale_tracks++
507       Иначе
508         Операция — num_animated_scale_tracks++
511   Объявляет — const uint32_t num_default_tracks = num_default_rotation_tracks + num_default_translation_tracks + num_default_scale_tracks;
512   Объявляет — const uint32_t num_constant_tracks = num_constant_rotation_tracks + num_constant_translation_tracks + num_constant_scale_tracks;
513   Объявляет — const uint32_t num_animated_tracks = num_animated_rotation_tracks + num_animated_translation_tracks + num_animated_scale_tracks;
515   Записывает в writer["num_default_rotation_tracks"] значение num_default_rotation_tracks
516   Записывает в writer["num_default_translation_tracks"] значение num_default_translation_tracks
517   Записывает в writer["num_default_scale_tracks"] значение num_default_scale_tracks
519   Записывает в writer["num_constant_rotation_tracks"] значение num_constant_rotation_tracks
520   Записывает в writer["num_constant_translation_tracks"] значение num_constant_translation_tracks
521   Записывает в writer["num_constant_scale_tracks"] значение num_constant_scale_tracks
523   Записывает в writer["num_animated_rotation_tracks"] значение num_animated_rotation_tracks
524   Записывает в writer["num_animated_translation_tracks"] значение num_animated_translation_tracks
525   Записывает в writer["num_animated_scale_tracks"] значение num_animated_scale_tracks
527   Записывает в writer["num_default_tracks"] значение num_default_tracks
528   Записывает в writer["num_constant_tracks"] значение num_constant_tracks
529   Записывает в writer["num_animated_tracks"] значение num_animated_tracks
531   Объявляет — const uint32_t clip_header_size = sizeof(raw_buffer_header) + sizeof(tracks_header) + sizeof(transform_tracks_header);
532   Объявляет — const uint32_t clip_metadata_common_size = calculate_clip_metadata_common_size(clip, compressed_clip);
533   Объявляет — const uint32_t clip_metadata_rotation_constant_size = get_packed_rotation_size(get_highest_variant_precision(get_rotation_variant(settings.rotation_format))) * num_constant_rotation_tracks;
534   Объявляет — const uint32_t clip_metadata_translation_constant_size = get_packed_vector_size(vector_format8::vector3f_full) * num_constant_translation_tracks;
535   Объявляет — const uint32_t clip_metadata_scale_constant_size = get_packed_vector_size(vector_format8::vector3f_full) * num_constant_scale_tracks;
536   Записывает в writer["clip_header_size"] значение clip_header_size
537   Записывает в writer["clip_metadata_common_size"] значение clip_metadata_common_size
538   Записывает в writer["clip_metadata_rotation_constant_size"] значение clip_metadata_rotation_constant_size
539   Записывает в writer["clip_metadata_translation_constant_size"] значение clip_metadata_translation_constant_size
540   Записывает в writer["clip_metadata_scale_constant_size"] значение clip_metadata_scale_constant_size
542   Объявляет — const uint32_t range_rotation_size = are_any_enum_flags_set(range_reduction, range_reduction_flags8::rotations) ? get_range_reduction_rotation_size(settings.rotation_format) : 0;
543   Объявляет — const uint32_t range_translation_size = are_any_enum_flags_set(range_reduction, range_reduction_flags8::translations) ? k_clip_range_reduction_vector3_range_size : 0;
544   Объявляет — const uint32_t range_scale_size = are_any_enum_flags_set(range_reduction, range_reduction_flags8::scales) ? k_clip_range_reduction_vector3_range_size : 0;
545   Объявляет — const uint32_t clip_metadata_rotation_animated_size = range_rotation_size * num_animated_rotation_tracks;
546   Объявляет — const uint32_t clip_metadata_translation_animated_size = range_translation_size * num_animated_translation_tracks;
547   Объявляет — const uint32_t clip_metadata_scale_animated_size = range_scale_size * num_animated_scale_tracks;
548   Записывает в writer["clip_metadata_rotation_animated_size"] значение clip_metadata_rotation_animated_size
549   Записывает в writer["clip_metadata_translation_animated_size"] значение clip_metadata_translation_animated_size
550   Записывает в writer["clip_metadata_scale_animated_size"] значение clip_metadata_scale_animated_size
552   Объявляет — const uint32_t segment_metadata_common_size = calculate_segment_metadata_common_size(clip, settings);
553   Объявляет — const uint32_t segment_metadata_rotation_size = calculate_segment_metadata_rotation_size(clip, range_reduction);
554   Объявляет — const uint32_t segment_metadata_translation_size = calculate_segment_metadata_translation_size(clip, range_reduction);
555   Объявляет — const uint32_t segment_metadata_scale_size = calculate_segment_metadata_scale_size(clip, range_reduction);
556   Объявляет — const uint32_t segment_animated_rotation_size = calculate_segment_animated_rotation_size(clip);
557   Объявляет — const uint32_t segment_animated_translation_size = calculate_segment_animated_translation_size(clip);
558   Объявляет — const uint32_t segment_animated_scale_size = calculate_segment_animated_scale_size(clip);
559   Записывает в writer["segment_metadata_common_size"] значение segment_metadata_common_size
560   Записывает в writer["segment_metadata_rotation_size"] значение segment_metadata_rotation_size
561   Записывает в writer["segment_metadata_translation_size"] значение segment_metadata_translation_size
562   Записывает в writer["segment_metadata_scale_size"] значение segment_metadata_scale_size
563   Записывает в writer["segment_animated_rotation_size"] значение segment_animated_rotation_size
564   Записывает в writer["segment_animated_translation_size"] значение segment_animated_translation_size
565   Записывает в writer["segment_animated_scale_size"] значение segment_animated_scale_size
567   Объявляет — uint32_t known_data_size = 0;
568   Обновляет known_data_size операцией += с clip_header_size
569   Обновляет known_data_size операцией += с clip_metadata_common_size
570   Обновляет known_data_size операцией += с clip_metadata_rotation_constant_size
571   Обновляет known_data_size операцией += с clip_metadata_translation_constant_size
572   Обновляет known_data_size операцией += с clip_metadata_scale_constant_size
573   Обновляет known_data_size операцией += с clip_metadata_rotation_animated_size
574   Обновляет known_data_size операцией += с clip_metadata_translation_animated_size
575   Обновляет known_data_size операцией += с clip_metadata_scale_animated_size
576   Обновляет known_data_size операцией += с segment_metadata_common_size
577   Обновляет known_data_size операцией += с segment_metadata_rotation_size
578   Обновляет known_data_size операцией += с segment_metadata_translation_size
579   Обновляет known_data_size операцией += с segment_metadata_scale_size
580   Объявляет — const uint32_t segment_animated_data_size = calculate_segment_animated_data_size(clip);
581   Обновляет known_data_size операцией += с segment_animated_data_size
583   Объявляет — const int32_t unknown_overhead_size = static_cast<int32_t>(compressed_size) - static_cast<int32_t>(known_data_size);
584   Вызывает ACL_ASSERT(unknown_overhead_size >= 0, "Overhead size should be positive")
585   Записывает в writer["unknown_overhead_size"] значение unknown_overhead_size
588 Записывает в writer["segmenting"] значение [&](sjson::ObjectWriter& segmenting_writer) { segmenting_writer["num_segments"] = clip.num_segments; segmenting_writer["ideal_num_samples"] = segmenting_settings.ideal_num_samples; segmenting_writer["max_num_samples"] = segmenting_settings.max_num_samples; }
595 Записывает в writer["segments"] значение [&](sjson::ArrayWriter& segments_writer) { for (const segment_context& segment : clip.segment_iterator()) { segments_writer.push([&](sjson::ObjectWriter& segment_writer) { write_summary_segment_stats(segment, settings.rotation_format, settings.translation_format, settings.scale_format, segment_writer); if (are_all_enum_flags_set(stats.logging, stat_logging::detailed)) write_detailed_segment_stats(segment, segment_writer); if (are_all_enum_flags_set(stats.logging, stat_logging::exhaustive)) write_exhaustive_segment_stats(allocator, segment, raw_clip, additive_base_clip_context, settings, track_list, segment_writer); }); } }
```

<a id="sym-32194"></a>

## acl::acl_impl::write_stats::__anon1ee5e0c20502

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 436 · function

```
acl::acl_impl::write_stats::__anon1ee5e0c20502(const keyframe_stripping_metadata_t& keyframe_metadata)
```

Лямбда AST · строки 436–438

```
435 Захват лямбды — []
437 Возвращает keyframe_metadata.is_keyframe_trivial
```

<a id="sym-32195"></a>

## acl::acl_impl::write_stats::__anon1ee5e0c20602

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 589 · function

```
acl::acl_impl::write_stats::__anon1ee5e0c20602(sjson::ObjectWriter& segmenting_writer)
```

Лямбда AST · строки 589–593

```
588 Захват лямбды — [&]
590 Записывает в segmenting_writer["num_segments"] значение clip.num_segments
591 Записывает в segmenting_writer["ideal_num_samples"] значение segmenting_settings.ideal_num_samples
592 Записывает в segmenting_writer["max_num_samples"] значение segmenting_settings.max_num_samples
```

<a id="sym-32196"></a>

## acl::acl_impl::write_stats::__anon1ee5e0c20702

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 596 · function

```
acl::acl_impl::write_stats::__anon1ee5e0c20702(sjson::ArrayWriter& segments_writer)
```

Лямбда AST · строки 596–610

```
595 Захват лямбды — [&]
597 Перебор — for (const segment_context& segment : clip.segment_iterator())
599   Вызывает segments_writer.push([&](sjson::ObjectWriter& segment_writer) { write_summary_segment_stats(segment, settings.rotation_format, settings.translation_format, settings.scale_format, segment_writer); if (are_all_enum_flags_set(stats.logging, stat_logging::detailed)) write_detailed_segment_stats(segment, segment_writer); if (are_all_enum_flags_set(stats.logging, stat_logging::exhaustive)) write_exhaustive_segment_stats(allocator, segment, raw_clip, additive_base_clip_context, settings, track_list, segment_writer); })
```

<a id="sym-32197"></a>

## acl::acl_impl::write_stats::__anon1ee5e0c20702::__anon1ee5e0c20802

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stats.h, строка 600 · function

```
acl::acl_impl::write_stats::__anon1ee5e0c20702::__anon1ee5e0c20802(sjson::ObjectWriter& segment_writer)
```

Лямбда AST · строки 600–608

```
599 Захват лямбды — [&]
601 Вызывает write_summary_segment_stats(segment, settings.rotation_format, settings.translation_format, settings.scale_format, segment_writer)
603 Если (are_all_enum_flags_set(stats.logging, stat_logging::detailed))
604   Вызывает write_detailed_segment_stats(segment, segment_writer)
606 Если (are_all_enum_flags_set(stats.logging, stat_logging::exhaustive))
607   Вызывает write_exhaustive_segment_stats(allocator, segment, raw_clip, additive_base_clip_context, settings, track_list, segment_writer)
```

<a id="sym-32198"></a>

## acl::acl_impl::get_constant_data_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 48 · function

```
uint32_t acl::acl_impl::get_constant_data_size(const clip_context & clip)
```

AST · строки 48–72

```
51 Объявляет — const segment_context& segment = clip.segments[0];
53 Объявляет — uint32_t constant_data_size = 0;
55 Цикл — for (uint32_t bone_index = 0; bone_index < clip.num_bones; ++bone_index)
57   Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
58   Если (bone_stream.output_index == k_invalid_track_index)
59     Переходит к следующей итерации — continue;
61   Если (!bone_stream.is_rotation_default && bone_stream.is_rotation_constant)
62     Обновляет constant_data_size операцией += с bone_stream.rotations.get_packed_sample_size()
64   Если (!bone_stream.is_translation_default && bone_stream.is_translation_constant)
65     Обновляет constant_data_size операцией += с bone_stream.translations.get_packed_sample_size()
67   Если (clip.has_scale && !bone_stream.is_scale_default && bone_stream.is_scale_constant)
68     Обновляет constant_data_size операцией += с bone_stream.scales.get_packed_sample_size()
71 Возвращает constant_data_size
```

<a id="sym-32199"></a>

## acl::acl_impl::get_num_constant_samples

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 74 · function

```
void acl::acl_impl::get_num_constant_samples(const clip_context & clip,uint32_t & out_num_constant_rotation_samples,uint32_t & out_num_constant_translation_samples,uint32_t & out_num_constant_scale_samples)
```

AST · строки 74–102

```
76 Объявляет — uint32_t num_constant_rotation_samples = 0;
77 Объявляет — uint32_t num_constant_translation_samples = 0;
78 Объявляет — uint32_t num_constant_scale_samples = 0;
81 Объявляет — const segment_context& segment = clip.segments[0];
83 Цикл — for (uint32_t bone_index = 0; bone_index < clip.num_bones; ++bone_index)
85   Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
86   Если (bone_stream.output_index == k_invalid_track_index)
87     Переходит к следующей итерации — continue;
89   Если (!bone_stream.is_rotation_default && bone_stream.is_rotation_constant)
90     Операция — num_constant_rotation_samples++
92   Если (!bone_stream.is_translation_default && bone_stream.is_translation_constant)
93     Операция — num_constant_translation_samples++
95   Если (clip.has_scale && !bone_stream.is_scale_default && bone_stream.is_scale_constant)
96     Операция — num_constant_scale_samples++
99 Записывает в out_num_constant_rotation_samples значение num_constant_rotation_samples
100 Записывает в out_num_constant_translation_samples значение num_constant_translation_samples
101 Записывает в out_num_constant_scale_samples значение num_constant_scale_samples
```

<a id="sym-32200"></a>

## acl::acl_impl::get_animated_variable_bit_rate_data_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 104 · function

```
void acl::acl_impl::get_animated_variable_bit_rate_data_size(const track_stream & track_stream,uint32_t & out_num_animated_pose_bits)
```

AST · строки 104–109

```
106 Объявляет — const uint8_t bit_rate = track_stream.get_bit_rate();
107 Объявляет — const uint32_t num_bits_at_bit_rate = get_num_bits_at_bit_rate(bit_rate) * 3;
108 Обновляет out_num_animated_pose_bits операцией += с num_bits_at_bit_rate
```

<a id="sym-32201"></a>

## acl::acl_impl::calculate_animated_data_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 111 · function

```
void acl::acl_impl::calculate_animated_data_size(const track_stream & track_stream,uint32_t & num_animated_pose_bits)
```

AST · строки 111–122

```
113 Если (track_stream.is_bit_rate_variable())
115   Вызывает get_animated_variable_bit_rate_data_size(track_stream, num_animated_pose_bits)
117 Иначе
119   Объявляет — const uint32_t sample_size = track_stream.get_packed_sample_size();
120   Обновляет num_animated_pose_bits операцией += с sample_size * 8
```

<a id="sym-32202"></a>

## acl::acl_impl::calculate_animated_data_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 124 · function

```
void acl::acl_impl::calculate_animated_data_size(clip_context & clip,const uint32_t * output_bone_mapping,uint32_t num_output_bones)
```

AST · строки 124–156

```
126 Перебор — for (segment_context& segment : clip.segment_iterator())
128   Объявляет — uint32_t num_animated_pose_rotation_data_bits = 0;
129   Объявляет — uint32_t num_animated_pose_translation_data_bits = 0;
130   Объявляет — uint32_t num_animated_pose_scale_data_bits = 0;
132   Цикл — for (uint32_t output_index = 0; output_index < num_output_bones; ++output_index)
134     Объявляет — const uint32_t bone_index = output_bone_mapping[output_index];
135     Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
137     Если (!bone_stream.is_rotation_constant)
138       Вызывает calculate_animated_data_size(bone_stream.rotations, num_animated_pose_rotation_data_bits)
140     Если (!bone_stream.is_translation_constant)
141       Вызывает calculate_animated_data_size(bone_stream.translations, num_animated_pose_translation_data_bits)
143     Если (!bone_stream.is_scale_constant)
144       Вызывает calculate_animated_data_size(bone_stream.scales, num_animated_pose_scale_data_bits)
147   Объявляет — const uint32_t num_animated_pose_bits = num_animated_pose_rotation_data_bits + num_animated_pose_translation_data_bits + num_animated_pose_scale_data_bits;
148   Объявляет — const uint32_t num_animated_data_bits = num_animated_pose_bits * segment.num_samples;
150   Записывает в segment.animated_rotation_bit_size значение num_animated_pose_rotation_data_bits
151   Записывает в segment.animated_translation_bit_size значение num_animated_pose_translation_data_bits
152   Записывает в segment.animated_scale_bit_size значение num_animated_pose_scale_data_bits
153   Записывает в segment.animated_data_size значение align_to(num_animated_data_bits, 8) / 8
154   Записывает в segment.animated_pose_bit_size значение num_animated_pose_bits
```

<a id="sym-32203"></a>

## acl::acl_impl::get_format_per_track_data_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 158 · function

```
uint32_t acl::acl_impl::get_format_per_track_data_size(const clip_context & clip,rotation_format8 rotation_format,vector_format8 translation_format,vector_format8 scale_format,uint32_t * out_num_animated_variable_sub_tracks_padded=nullptr)
```

AST · строки 158–197

```
160 Объявляет — const bool is_rotation_variable = is_rotation_format_variable(rotation_format);
161 Объявляет — const bool is_translation_variable = is_vector_format_variable(translation_format);
162 Объявляет — const bool is_scale_variable = is_vector_format_variable(scale_format);
165 Объявляет — const segment_context& segment = clip.segments[0];
167 Объявляет — uint32_t format_per_track_data_size = 0;
168 Объявляет — uint32_t num_animated_variable_rotations = 0;
170 Перебор — for (const transform_streams& bone_stream : segment.const_bone_iterator())
172   Если (bone_stream.is_stripped_from_output())
173     Переходит к следующей итерации — continue;
175   Если (!bone_stream.is_rotation_constant && is_rotation_variable)
177     Операция — format_per_track_data_size++
178     Операция — num_animated_variable_rotations++
181   Если (!bone_stream.is_translation_constant && is_translation_variable)
182     Операция — format_per_track_data_size++
184   Если (!bone_stream.is_scale_constant && is_scale_variable)
185     Операция — format_per_track_data_size++
189 Объявляет — const uint32_t num_partial_rotations = num_animated_variable_rotations % 4;
190 Если (num_partial_rotations != 0)
191   Обновляет format_per_track_data_size операцией += с 4 - num_partial_rotations
193 Если (out_num_animated_variable_sub_tracks_padded != nullptr)
194   Записывает в *out_num_animated_variable_sub_tracks_padded значение format_per_track_data_size
196 Возвращает format_per_track_data_size
```

<a id="sym-32204"></a>

## acl::acl_impl::write_constant_track_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 199 · function

```
uint32_t acl::acl_impl::write_constant_track_data(const clip_context & clip,rotation_format8 rotation_format,uint8_t * constant_data,uint32_t constant_data_size,const uint32_t * output_bone_mapping,uint32_t num_output_bones)
```

AST · строки 199–310

```
201 Вызывает ACL_ASSERT(constant_data != nullptr, "'constant_data' cannot be null!")
202 Операция — (void)constant_data_size
205 Объявляет — const segment_context& segment = clip.segments[0];
207 Ветка препроцессора — #if defined(ACL_HAS_ASSERT_CHECKS)
208   Объявляет — const uint8_t* constant_data_end = add_offset_to_ptr<uint8_t>(constant_data, constant_data_size);
211 Объявляет — const uint8_t* constant_data_start = constant_data;
214 Объявляет — const bool swizzle_rotations = get_rotation_variant(rotation_format) == rotation_variant8::quat_drop_w;
215 Объявляет — float xxxx[4];
216 Объявляет — float yyyy[4];
217 Объявляет — float zzzz[4];
218 Объявляет — uint32_t num_swizzle_written = 0;
221 Цикл — for (uint32_t output_index = 0; output_index < num_output_bones; ++output_index)
223   Объявляет — const uint32_t bone_index = output_bone_mapping[output_index];
224   Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
226   Если (!bone_stream.is_rotation_default && bone_stream.is_rotation_constant)
228     Если (swizzle_rotations)
230       Объявляет — const rtm::vector4f rotation = bone_stream.rotations.get_raw_sample<rtm::vector4f>(0);
231       Записывает в xxxx[num_swizzle_written] значение rtm::vector_get_x(rotation)
232       Записывает в yyyy[num_swizzle_written] значение rtm::vector_get_y(rotation)
233       Записывает в zzzz[num_swizzle_written] значение rtm::vector_get_z(rotation)
234       Операция — num_swizzle_written++
236       Если (num_swizzle_written >= 4)
238         Вызывает std::memcpy(constant_data, &xxxx[0], sizeof(xxxx))
239         Обновляет constant_data операцией += с sizeof(xxxx)
240         Вызывает std::memcpy(constant_data, &yyyy[0], sizeof(yyyy))
241         Обновляет constant_data операцией += с sizeof(yyyy)
242         Вызывает std::memcpy(constant_data, &zzzz[0], sizeof(zzzz))
243         Обновляет constant_data операцией += с sizeof(zzzz)
244         Записывает в num_swizzle_written значение 0
247     Иначе
249       Объявляет — const uint8_t* rotation_ptr = bone_stream.rotations.get_raw_sample_ptr(0);
250       Объявляет — uint32_t sample_size = bone_stream.rotations.get_sample_size();
251       Вызывает std::memcpy(constant_data, rotation_ptr, sample_size)
252       Обновляет constant_data операцией += с sample_size
255     Вызывает ACL_ASSERT(constant_data <= constant_data_end, "Invalid constant data offset. Wrote too much data.")
259 Если (swizzle_rotations && num_swizzle_written != 0)
261   Вызывает std::memcpy(constant_data, &xxxx[0], num_swizzle_written * sizeof(float))
262   Обновляет constant_data операцией += с num_swizzle_written * sizeof(float)
263   Вызывает std::memcpy(constant_data, &yyyy[0], num_swizzle_written * sizeof(float))
264   Обновляет constant_data операцией += с num_swizzle_written * sizeof(float)
265   Вызывает std::memcpy(constant_data, &zzzz[0], num_swizzle_written * sizeof(float))
266   Обновляет constant_data операцией += с num_swizzle_written * sizeof(float)
268   Вызывает ACL_ASSERT(constant_data <= constant_data_end, "Invalid constant data offset. Wrote too much data.")
272 Цикл — for (uint32_t output_index = 0; output_index < num_output_bones; ++output_index)
274   Объявляет — const uint32_t bone_index = output_bone_mapping[output_index];
275   Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
277   Если (!bone_stream.is_translation_default && bone_stream.is_translation_constant)
279     Объявляет — const uint8_t* translation_ptr = bone_stream.translations.get_raw_sample_ptr(0);
280     Объявляет — uint32_t sample_size = bone_stream.translations.get_sample_size();
281     Вызывает std::memcpy(constant_data, translation_ptr, sample_size)
282     Обновляет constant_data операцией += с sample_size
284     Вызывает ACL_ASSERT(constant_data <= constant_data_end, "Invalid constant data offset. Wrote too much data.")
289 Если (clip.has_scale)
291   Цикл — for (uint32_t output_index = 0; output_index < num_output_bones; ++output_index)
293     Объявляет — const uint32_t bone_index = output_bone_mapping[output_index];
294     Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
296     Если (!bone_stream.is_scale_default && bone_stream.is_scale_constant)
298       Объявляет — const uint8_t* scale_ptr = bone_stream.scales.get_raw_sample_ptr(0);
299       Объявляет — uint32_t sample_size = bone_stream.scales.get_sample_size();
300       Вызывает std::memcpy(constant_data, scale_ptr, sample_size)
301       Обновляет constant_data операцией += с sample_size
303       Вызывает ACL_ASSERT(constant_data <= constant_data_end, "Invalid constant data offset. Wrote too much data.")
308 Вызывает ACL_ASSERT(constant_data == constant_data_end, "Invalid constant data offset. Wrote too little data.")
309 Возвращает safe_static_cast<uint32_t>(constant_data - constant_data_start)
```

<a id="sym-32205"></a>

## acl::acl_impl::write_animated_sample

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 312 · function

```
void acl::acl_impl::write_animated_sample(const track_stream & track_stream,uint32_t sample_index,uint8_t * animated_track_data_begin,uint64_t & out_bit_offset)
```

AST · строки 312–364

```
314 Объявляет — const uint8_t* raw_sample_ptr = track_stream.get_raw_sample_ptr(sample_index);
316 Если (track_stream.is_bit_rate_variable())
318   Объявляет — const uint8_t bit_rate = track_stream.get_bit_rate();
319   Объявляет — const uint32_t num_bits_at_bit_rate = get_num_bits_at_bit_rate(bit_rate) * 3;
322   Вызывает ACL_ASSERT(!is_constant_bit_rate(bit_rate), "Cannot write constant variable track data")
324   Если (is_raw_bit_rate(bit_rate))
326     Объявляет — const uint32_t* raw_sample_u32 = safe_ptr_cast<const uint32_t>(raw_sample_ptr);
328     Объявляет — const uint32_t x = byte_swap(raw_sample_u32[0]);
329     Вызывает memcpy_bits(animated_track_data_begin, out_bit_offset + 0, &x, 0, 32)
330     Объявляет — const uint32_t y = byte_swap(raw_sample_u32[1]);
331     Вызывает memcpy_bits(animated_track_data_begin, out_bit_offset + 32, &y, 0, 32)
332     Объявляет — const uint32_t z = byte_swap(raw_sample_u32[2]);
333     Вызывает memcpy_bits(animated_track_data_begin, out_bit_offset + 64, &z, 0, 32)
335   Иначе
337     Объявляет — const uint64_t* raw_sample_u64 = safe_ptr_cast<const uint64_t>(raw_sample_ptr);
338     Вызывает memcpy_bits(animated_track_data_begin, out_bit_offset, raw_sample_u64, 0, num_bits_at_bit_rate)
341   Обновляет out_bit_offset операцией += с num_bits_at_bit_rate
343 Иначе
345   Объявляет — const uint32_t* raw_sample_u32 = safe_ptr_cast<const uint32_t>(raw_sample_ptr);
347   Объявляет — const uint32_t x = byte_swap(raw_sample_u32[0]);
348   Вызывает memcpy_bits(animated_track_data_begin, out_bit_offset + 0, &x, 0, 32)
349   Объявляет — const uint32_t y = byte_swap(raw_sample_u32[1]);
350   Вызывает memcpy_bits(animated_track_data_begin, out_bit_offset + 32, &y, 0, 32)
351   Объявляет — const uint32_t z = byte_swap(raw_sample_u32[2]);
352   Вызывает memcpy_bits(animated_track_data_begin, out_bit_offset + 64, &z, 0, 32)
354   Объявляет — const uint32_t sample_size = track_stream.get_packed_sample_size();
355   Объявляет — const bool has_w_component = sample_size == (sizeof(float) * 4);
356   Если (has_w_component)
358     Объявляет — const uint32_t w = byte_swap(raw_sample_u32[3]);
359     Вызывает memcpy_bits(animated_track_data_begin, out_bit_offset + 96, &w, 0, 32)
362   Обновляет out_bit_offset операцией += с has_w_component ? 128 : 96
```

<a id="sym-32206"></a>

## acl::acl_impl::write_animated_track_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 366 · function

```
uint32_t acl::acl_impl::write_animated_track_data(const segment_context & segment,uint8_t * animated_track_data,uint32_t animated_data_size,const uint32_t * output_bone_mapping,uint32_t num_output_bones)
```

AST · строки 366–458

```
368 Вызывает ACL_ASSERT(animated_track_data != nullptr, "'animated_track_data' cannot be null!")
369 Операция — (void)animated_data_size
371 Объявляет — uint8_t* animated_track_data_begin = animated_track_data;
373 Объявляет — const uint8_t* animated_track_data_start = animated_track_data;
374 Объявляет — const uint8_t* animated_track_data_end = add_offset_to_ptr<uint8_t>(animated_track_data, animated_data_size);
375 Объявляет — const bool has_stripped_keyframes = segment.clip->has_stripped_keyframes;
376 Объявляет — const bitset_description hard_keyframes_desc = bitset_description::make_from_num_bits<32>();
378 Объявляет — uint64_t bit_offset = 0;
390 Объявляет — alignas(16) uint8_t group_animated_track_data[sizeof(rtm::vector4f) * 4];
391 Объявляет — uint64_t group_bit_offset = 0;
393 Объявляет — auto group_filter_action = [](animation_track_type8 group_type, uint32_t bone_index) { (void)group_type; (void)bone_index; // We want a group of every animated track // If a track is variable with a constant bit rate (bit rate 0), the group will have fewer entries return true; };
403 Объявляет — auto group_flush_action = [animated_track_data_begin, &bit_offset, &group_animated_track_data, &group_bit_offset, &animated_track_data, animated_track_data_end](animation_track_type8 group_type, uint32_t group_size) { (void)group_type; (void)group_size; memcpy_bits(animated_track_data_begin, bit_offset, &group_animated_track_data[0], 0, group_bit_offset); bit_offset += group_bit_offset; group_bit_offset = 0; animated_track_data = animated_track_data_begin + (bit_offset / 8); ACL_ASSERT(animated_track_data <= animated_track_data_end, "Invalid animated track data offset. Wrote too much data."); (void)animated_track_data_end; };
418 Цикл — for (uint32_t sample_index = 0; sample_index < segment.num_samples; ++sample_index)
420   Если (has_stripped_keyframes && !bitset_test(&segment.hard_keyframes, hard_keyframes_desc, sample_index))
421     Переходит к следующей итерации — continue;
423   Объявляет — auto group_entry_action = [&segment, sample_index, &group_animated_track_data, &group_bit_offset](animation_track_type8 group_type, uint32_t group_size, uint32_t bone_index) { (void)group_size; const transform_streams& bone_stream = segment.bone_streams[bone_index]; if (group_type == animation_track_type8::rotation) { if (!is_constant_bit_rate(bone_stream.rotations.get_bit_rate())) write_animated_sample(bone_stream.rotations, sample_index, group_animated_track_data, group_bit_offset); } else if (group_type == animation_track_type8::translation) { if (!is_constant_bit_rate(bone_stream.translations.get_bit_rate())) write_animated_sample(bone_stream.translations, sample_index, group_animated_track_data, group_bit_offset); } else { if (!is_constant_bit_rate(bone_stream.scales.get_bit_rate())) write_animated_sample(bone_stream.scales, sample_index, group_animated_track_data, group_bit_offset); } };
445   Вызывает animated_group_writer(segment, output_bone_mapping, num_output_bones, group_filter_action, group_entry_action, group_flush_action)
448 Если (bit_offset != 0)
449   Записывает в animated_track_data значение animated_track_data_begin + ((bit_offset + 7) / 8)
451 Ветка препроцессора — #if defined(ACL_HAS_ASSERT_CHECKS)
452   Объявляет — const uint32_t num_stored_samples = has_stripped_keyframes ? bitset_count_set_bits(&segment.hard_keyframes, hard_keyframes_desc) : segment.num_samples;
453   Вызывает ACL_ASSERT((bit_offset == 0 && segment.num_samples == 0) || ((bit_offset / num_stored_samples) == segment.animated_pose_bit_size), "Unexpected number of bits written")
454   Вызывает ACL_ASSERT(animated_track_data == animated_track_data_end, "Invalid animated track data offset. Wrote too little data.")
457 Возвращает safe_static_cast<uint32_t>(animated_track_data - animated_track_data_start)
```

<a id="sym-32207"></a>

## acl::acl_impl::write_animated_track_data::__anon0f0127d80102

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 394 · function

```
acl::acl_impl::write_animated_track_data::__anon0f0127d80102(animation_track_type8 group_type, uint32_t bone_index)
```

Лямбда AST · строки 394–401

```
393 Захват лямбды — []
395 Операция — (void)group_type
396 Операция — (void)bone_index
400 Возвращает true
```

<a id="sym-32208"></a>

## acl::acl_impl::write_animated_track_data::__anon0f0127d80202

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 404 · function

```
acl::acl_impl::write_animated_track_data::__anon0f0127d80202(animation_track_type8 group_type, uint32_t group_size)
```

Лямбда AST · строки 404–416

```
403 Захват лямбды — [animated_track_data_begin, &bit_offset, &group_animated_track_data, &group_bit_offset, &animated_track_data, animated_track_data_end]
405 Операция — (void)group_type
406 Операция — (void)group_size
408 Вызывает memcpy_bits(animated_track_data_begin, bit_offset, &group_animated_track_data[0], 0, group_bit_offset)
410 Обновляет bit_offset операцией += с group_bit_offset
411 Записывает в group_bit_offset значение 0
413 Записывает в animated_track_data значение animated_track_data_begin + (bit_offset / 8)
415 Вызывает ACL_ASSERT(animated_track_data <= animated_track_data_end, "Invalid animated track data offset. Wrote too much data.")
415 Операция — (void)animated_track_data_end
```

<a id="sym-32209"></a>

## acl::acl_impl::write_animated_track_data::__anon0f0127d80302

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 424 · function

```
acl::acl_impl::write_animated_track_data::__anon0f0127d80302(animation_track_type8 group_type, uint32_t group_size, uint32_t bone_index)
```

Лямбда AST · строки 424–443

```
423 Захват лямбды — [&segment, sample_index, &group_animated_track_data, &group_bit_offset]
425 Операция — (void)group_size
427 Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
428 Если (group_type == animation_track_type8::rotation)
430   Если (!is_constant_bit_rate(bone_stream.rotations.get_bit_rate()))
431     Вызывает write_animated_sample(bone_stream.rotations, sample_index, group_animated_track_data, group_bit_offset)
433 Иначе
433   Если (group_type == animation_track_type8::translation)
435     Если (!is_constant_bit_rate(bone_stream.translations.get_bit_rate()))
436       Вызывает write_animated_sample(bone_stream.translations, sample_index, group_animated_track_data, group_bit_offset)
438   Иначе
440     Если (!is_constant_bit_rate(bone_stream.scales.get_bit_rate()))
441       Вызывает write_animated_sample(bone_stream.scales, sample_index, group_animated_track_data, group_bit_offset)
```

<a id="sym-32210"></a>

## acl::acl_impl::write_format_per_track_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 460 · function

```
uint32_t acl::acl_impl::write_format_per_track_data(const segment_context & segment,uint8_t * format_per_track_data,uint32_t format_per_track_data_size,const uint32_t * output_bone_mapping,uint32_t num_output_bones)
```

AST · строки 460–531

```
462 Вызывает ACL_ASSERT(format_per_track_data != nullptr, "'format_per_track_data' cannot be null!")
463 Операция — (void)format_per_track_data_size
465 Объявляет — const uint8_t* format_per_track_data_start = format_per_track_data;
466 Объявляет — const uint8_t* format_per_track_data_end = add_offset_to_ptr<uint8_t>(format_per_track_data, format_per_track_data_size);
473 Объявляет — uint8_t format_per_track_group[4] = { 0 };
475 Объявляет — auto group_filter_action = [&segment](animation_track_type8 group_type, uint32_t bone_index) { const transform_streams& bone_stream = segment.bone_streams[bone_index]; if (group_type == animation_track_type8::rotation) return bone_stream.rotations.is_bit_rate_variable(); else if (group_type == animation_track_type8::translation) return bone_stream.translations.is_bit_rate_variable(); else return bone_stream.scales.is_bit_rate_variable(); };
486 Объявляет — auto group_entry_action = [&segment, &format_per_track_group](animation_track_type8 group_type, uint32_t group_size, uint32_t bone_index) { const transform_streams& bone_stream = segment.bone_streams[bone_index]; uint32_t bit_rate; if (group_type == animation_track_type8::rotation) bit_rate = bone_stream.rotations.get_bit_rate(); else if (group_type == animation_track_type8::translation) bit_rate = bone_stream.translations.get_bit_rate(); else bit_rate = bone_stream.scales.get_bit_rate(); const uint32_t num_bits = get_num_bits_at_bit_rate(bit_rate); ACL_ASSERT(num_bits <= 32, "Expected 32 bits or less"); // We only have 25 bit rates and the largest number of bits is 32 (highest bit rate). // This would require 6 bits to store in the per sub-track metadata but it would leave // most of the entries unused. // Instead, we store the number of bits on 5 bits which has a max value of 31. // To do so, we remap 32 to 31 since that value is unused. // This leaves 3 unused bits in our per sub-track metadata. // These will later be needed: // - 1 bit to dictate if rotations contain 3 or 4 components (to allow mixing full quats in with packed quats) // - 2 bits to dictate which rotation component is dropped (to allow the largest component to be dropped over our segment) format_per_track_group[group_size] = (bit_rate == k_highest_bit_rate) ? static_cast<uint8_t>(31) : (uint8_t)num_bits; };
514 Объявляет — auto group_flush_action = [&format_per_track_data, format_per_track_data_end, &format_per_track_group](animation_track_type8 group_type, uint32_t group_size) { const uint32_t copy_size = group_type == animation_track_type8::rotation ? 4 : group_size; std::memcpy(format_per_track_data, &format_per_track_group[0], copy_size); format_per_track_data += copy_size; // Zero out the temporary buffer for the final group to not contain partial garbage std::memset(&format_per_track_group[0], 0, sizeof(format_per_track_group)); ACL_ASSERT(format_per_track_data <= format_per_track_data_end, "Invalid format per track data offset. Wrote too much data."); (void)format_per_track_data_end; };
526 Вызывает animated_group_writer(segment, output_bone_mapping, num_output_bones, group_filter_action, group_entry_action, group_flush_action)
528 Вызывает ACL_ASSERT(format_per_track_data == format_per_track_data_end, "Invalid format per track data offset. Wrote too little data.")
530 Возвращает safe_static_cast<uint32_t>(format_per_track_data - format_per_track_data_start)
```

<a id="sym-32211"></a>

## acl::acl_impl::write_format_per_track_data::__anon0f0127d80402

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 476 · function

```
acl::acl_impl::write_format_per_track_data::__anon0f0127d80402(animation_track_type8 group_type, uint32_t bone_index)
```

Лямбда AST · строки 476–484

```
475 Захват лямбды — [&segment]
477 Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
478 Если (group_type == animation_track_type8::rotation)
479   Возвращает bone_stream.rotations.is_bit_rate_variable()
480 Иначе
480   Если (group_type == animation_track_type8::translation)
481     Возвращает bone_stream.translations.is_bit_rate_variable()
482   Иначе
483     Возвращает bone_stream.scales.is_bit_rate_variable()
```

<a id="sym-32212"></a>

## acl::acl_impl::write_format_per_track_data::__anon0f0127d80502

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 487 · function

```
acl::acl_impl::write_format_per_track_data::__anon0f0127d80502(animation_track_type8 group_type, uint32_t group_size, uint32_t bone_index)
```

Лямбда AST · строки 487–512

```
486 Захват лямбды — [&segment, &format_per_track_group]
488 Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
490 Объявляет — uint32_t bit_rate;
491 Если (group_type == animation_track_type8::rotation)
492   Записывает в bit_rate значение bone_stream.rotations.get_bit_rate()
493 Иначе
493   Если (group_type == animation_track_type8::translation)
494     Записывает в bit_rate значение bone_stream.translations.get_bit_rate()
495   Иначе
496     Записывает в bit_rate значение bone_stream.scales.get_bit_rate()
498 Объявляет — const uint32_t num_bits = get_num_bits_at_bit_rate(bit_rate);
499 Вызывает ACL_ASSERT(num_bits <= 32, "Expected 32 bits or less")
511 Записывает в format_per_track_group[group_size] значение (bit_rate == k_highest_bit_rate) ? static_cast<uint8_t>(31) : (uint8_t)num_bits
```

<a id="sym-32213"></a>

## acl::acl_impl::write_format_per_track_data::__anon0f0127d80602

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_stream_data.h, строка 515 · function

```
acl::acl_impl::write_format_per_track_data::__anon0f0127d80602(animation_track_type8 group_type, uint32_t group_size)
```

Лямбда AST · строки 515–524

```
514 Захват лямбды — [&format_per_track_data, format_per_track_data_end, &format_per_track_group]
516 Объявляет — const uint32_t copy_size = group_type == animation_track_type8::rotation ? 4 : group_size;
517 Вызывает std::memcpy(format_per_track_data, &format_per_track_group[0], copy_size)
518 Обновляет format_per_track_data операцией += с copy_size
521 Вызывает std::memset(&format_per_track_group[0], 0, sizeof(format_per_track_group))
523 Вызывает ACL_ASSERT(format_per_track_data <= format_per_track_data_end, "Invalid format per track data offset. Wrote too much data.")
523 Операция — (void)format_per_track_data_end
```

<a id="sym-32214"></a>

## acl::acl_impl::write_packed_sub_track_types

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_sub_track_types.h, строка 43 · function

```
uint32_t acl::acl_impl::write_packed_sub_track_types(const clip_context & clip,packed_sub_track_types * out_packed_types,const uint32_t * output_bone_mapping,uint32_t num_output_bones)
```

AST · строки 43–163

```
45 Вызывает ACL_ASSERT(out_packed_types != nullptr, "'out_packed_types' cannot be null!")
48 Объявляет — const segment_context& segment = clip.segments[0];
50 Объявляет — uint32_t packed_entry_index = 0;
51 Объявляет — uint32_t packed_entry_size = 0;
52 Объявляет — uint32_t packed_entry = 0;
55 Цикл — for (uint32_t output_index = 0; output_index < num_output_bones; ++output_index)
57   Если (packed_entry_size == 16)
60     Записывает в out_packed_types[packed_entry_index++] значение packed_sub_track_types{ packed_entry }
61     Записывает в packed_entry_size значение 0
62     Записывает в packed_entry значение 0
65   Объявляет — const uint32_t bone_index = output_bone_mapping[output_index];
66   Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
68   Объявляет — uint32_t packed_type;
69   Если (bone_stream.is_rotation_default)
70     Записывает в packed_type значение 0
71   Иначе
71     Если (bone_stream.is_rotation_constant)
72       Записывает в packed_type значение 1
73     Иначе
74       Записывает в packed_type значение 2
76   Объявляет — const uint32_t packed_index = output_index % 16;
77   Обновляет packed_entry операцией |= с packed_type << ((15 - packed_index) * 2)
78   Операция — packed_entry_size++
81 Если (packed_entry_size != 0)
84   Записывает в out_packed_types[packed_entry_index++] значение packed_sub_track_types{ packed_entry }
85   Записывает в packed_entry_size значение 0
86   Записывает в packed_entry значение 0
90 Цикл — for (uint32_t output_index = 0; output_index < num_output_bones; ++output_index)
92   Если (packed_entry_size == 16)
95     Записывает в out_packed_types[packed_entry_index++] значение packed_sub_track_types{ packed_entry }
96     Записывает в packed_entry_size значение 0
97     Записывает в packed_entry значение 0
100   Объявляет — const uint32_t bone_index = output_bone_mapping[output_index];
101   Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
103   Объявляет — uint32_t packed_type;
104   Если (bone_stream.is_translation_default)
105     Записывает в packed_type значение 0
106   Иначе
106     Если (bone_stream.is_translation_constant)
107       Записывает в packed_type значение 1
108     Иначе
109       Записывает в packed_type значение 2
111   Объявляет — const uint32_t packed_index = output_index % 16;
112   Обновляет packed_entry операцией |= с packed_type << ((15 - packed_index) * 2)
113   Операция — packed_entry_size++
116 Если (packed_entry_size != 0)
119   Записывает в out_packed_types[packed_entry_index++] значение packed_sub_track_types{ packed_entry }
120   Записывает в packed_entry_size значение 0
121   Записывает в packed_entry значение 0
124 Если (clip.has_scale)
127   Цикл — for (uint32_t output_index = 0; output_index < num_output_bones; ++output_index)
129     Если (packed_entry_size == 16)
132       Записывает в out_packed_types[packed_entry_index++] значение packed_sub_track_types{ packed_entry }
133       Записывает в packed_entry_size значение 0
134       Записывает в packed_entry значение 0
137     Объявляет — const uint32_t bone_index = output_bone_mapping[output_index];
138     Объявляет — const transform_streams& bone_stream = segment.bone_streams[bone_index];
140     Объявляет — uint32_t packed_type;
141     Если (bone_stream.is_scale_default)
142       Записывает в packed_type значение 0
143     Иначе
143       Если (bone_stream.is_scale_constant)
144         Записывает в packed_type значение 1
145       Иначе
146         Записывает в packed_type значение 2
148     Объявляет — const uint32_t packed_index = output_index % 16;
149     Обновляет packed_entry операцией |= с packed_type << ((15 - packed_index) * 2)
150     Операция — packed_entry_size++
153   Если (packed_entry_size != 0)
156     Записывает в out_packed_types[packed_entry_index++] значение packed_sub_track_types{ packed_entry }
157     Записывает в packed_entry_size значение 0
158     Записывает в packed_entry значение 0
162 Возвращает packed_entry_index * sizeof(packed_sub_track_types)
```

<a id="sym-32215"></a>

## acl::acl_impl::write_track_metadata

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_track_data_impl.h, строка 46 · function

```
uint32_t acl::acl_impl::write_track_metadata(const track_list_context & context,track_metadata * per_track_metadata)
```

AST · строки 46–64

```
48 Вызывает ACL_ASSERT(context.is_valid(), "Invalid context")
50 Объявляет — const uint8_t* output_buffer = bit_cast<uint8_t*>(per_track_metadata);
51 Объявляет — const uint8_t* output_buffer_start = output_buffer;
53 Цикл — for (uint32_t output_index = 0; output_index < context.num_output_tracks; ++output_index)
55   Объявляет — const uint32_t track_index = context.track_output_indices[output_index];
57   Если (per_track_metadata != nullptr)
58     Записывает в per_track_metadata[output_index].bit_rate значение context.is_constant(track_index) ? static_cast<uint8_t>(0) : context.bit_rate_list[track_index].scalar.value
60   Обновляет output_buffer операцией += с sizeof(track_metadata)
63 Возвращает safe_static_cast<uint32_t>(output_buffer - output_buffer_start)
```

<a id="sym-32216"></a>

## acl::acl_impl::write_track_constant_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_track_data_impl.h, строка 66 · function

```
uint32_t acl::acl_impl::write_track_constant_values(const track_list_context & context,float * constant_values)
```

AST · строки 66–90

```
68 Вызывает ACL_ASSERT(context.is_valid(), "Invalid context")
70 Объявляет — uint8_t* output_buffer = bit_cast<uint8_t*>(constant_values);
71 Объявляет — const uint8_t* output_buffer_start = output_buffer;
73 Цикл — for (uint32_t output_index = 0; output_index < context.num_output_tracks; ++output_index)
75   Объявляет — const uint32_t track_index = context.track_output_indices[output_index];
77   Если (!context.is_constant(track_index))
78     Переходит к следующей итерации — continue;
80   Объявляет — const track& ref_track = (*context.reference_list)[track_index];
81   Объявляет — const uint32_t element_size = ref_track.get_sample_size();
83   Если (constant_values != nullptr)
84     Вызывает std::memcpy(output_buffer, ref_track[0], element_size)
86   Обновляет output_buffer операцией += с element_size
89 Возвращает safe_static_cast<uint32_t>(output_buffer - output_buffer_start)
```

<a id="sym-32217"></a>

## acl::acl_impl::write_track_range_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_track_data_impl.h, строка 92 · function

```
uint32_t acl::acl_impl::write_track_range_values(const track_list_context & context,float * range_values)
```

AST · строки 92–130

```
94 Вызывает ACL_ASSERT(context.is_valid(), "Invalid context")
96 Объявляет — uint8_t* output_buffer = bit_cast<uint8_t*>(range_values);
97 Объявляет — const uint8_t* output_buffer_start = output_buffer;
99 Цикл — for (uint32_t output_index = 0; output_index < context.num_output_tracks; ++output_index)
101   Объявляет — const uint32_t track_index = context.track_output_indices[output_index];
103   Если (context.is_constant(track_index))
104     Переходит к следующей итерации — continue;
106   Объявляет — const uint8_t bit_rate = context.bit_rate_list[track_index].scalar.value;
107   Если (is_raw_bit_rate(bit_rate))
108     Переходит к следующей итерации — continue;
110   Объявляет — const track& ref_track = (*context.reference_list)[track_index];
111   Объявляет — const track_range& range = context.range_list[track_index];
113   Объявляет — const uint32_t element_size = ref_track.get_sample_size();
115   Если (range_values != nullptr)
118     Вызывает ACL_ASSERT(range.category == track_category8::scalarf, "Unsupported category")
119     Объявляет — const rtm::vector4f range_min = range.range.scalarf.get_min();
120     Объявляет — const rtm::vector4f range_extent = range.range.scalarf.get_extent();
121     Вызывает std::memcpy(output_buffer, &range_min, element_size)
122     Вызывает std::memcpy(output_buffer + element_size, &range_extent, element_size)
125   Обновляет output_buffer операцией += с element_size
126   Обновляет output_buffer операцией += с element_size
129 Возвращает safe_static_cast<uint32_t>(output_buffer - output_buffer_start)
```

<a id="sym-32218"></a>

## acl::acl_impl::write_track_animated_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_track_data_impl.h, строка 132 · function

```
uint32_t acl::acl_impl::write_track_animated_values(const track_list_context & context,uint8_t * animated_values)
```

AST · строки 132–189

```
134 Вызывает ACL_ASSERT(context.is_valid(), "Invalid context")
136 Объявляет — uint8_t* output_buffer = animated_values;
137 Объявляет — uint64_t output_bit_offset = 0;
139 Объявляет — const uint32_t num_components = get_track_num_sample_elements(context.reference_list->get_track_type());
140 Вызывает ACL_ASSERT(num_components <= 4, "Unexpected number of elements")
142 Цикл — for (uint32_t sample_index = 0; sample_index < context.num_samples; ++sample_index)
144   Цикл — for (uint32_t output_index = 0; output_index < context.num_output_tracks; ++output_index)
146     Объявляет — const uint32_t track_index = context.track_output_indices[output_index];
148     Если (context.is_constant(track_index))
149       Переходит к следующей итерации — continue;
151     Объявляет — const track& ref_track = (*context.reference_list)[track_index];
152     Объявляет — const track& mut_track = context.track_list[track_index];
155     Вызывает ACL_ASSERT(ref_track.get_category() == track_category8::scalarf, "Unsupported category")
157     Объявляет — const scalar_bit_rate bit_rate = context.bit_rate_list[track_index].scalar;
158     Объявляет — const uint64_t num_bits_per_component = get_num_bits_at_bit_rate(bit_rate.value);
160     Объявляет — const track& src_track = is_raw_bit_rate(bit_rate.value) ? ref_track : mut_track;
162     Объявляет — const uint32_t* sample_u32 = safe_ptr_cast<const uint32_t>(src_track[sample_index]);
163     Объявляет — const float* sample_f32 = safe_ptr_cast<const float>(src_track[sample_index]);
164     Цикл — for (uint32_t component_index = 0; component_index < num_components; ++component_index)
166       Если (animated_values != nullptr)
168         Объявляет — uint32_t value;
169         Если (is_raw_bit_rate(bit_rate.value))
170           Записывает в value значение byte_swap(sample_u32[component_index])
171         Иначе
175           Записывает в value значение safe_static_cast<uint32_t>(sample_f32[component_index])
176           Записывает в value значение value << (32 - num_bits_per_component)
177           Записывает в value значение byte_swap(value)
180         Вызывает memcpy_bits(output_buffer, output_bit_offset, &value, 0, num_bits_per_component)
183       Обновляет output_bit_offset операцией += с num_bits_per_component
188 Возвращает safe_static_cast<uint32_t>(output_bit_offset)
```

<a id="sym-32219"></a>

## acl::acl_impl::write_track_list_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_track_metadata.h, строка 46 · function

```
uint32_t acl::acl_impl::write_track_list_name(const track_array & tracks,char * out_track_list_name)
```

AST · строки 46–62

```
48 Вызывает ACL_ASSERT(out_track_list_name == nullptr || out_track_list_name[0] == 0, "Buffer overrun detected")
50 Объявляет — const uint8_t* output_buffer = bit_cast<uint8_t*>(out_track_list_name);
51 Объявляет — const uint8_t* output_buffer_start = output_buffer;
53 Объявляет — const string& name = tracks.get_name();
54 Объявляет — const uint32_t name_size = uint32_t(name.size() + 1);
56 Если (out_track_list_name != nullptr)
57   Вызывает std::memcpy(out_track_list_name, name.c_str(), name_size)
59 Обновляет output_buffer операцией += с name_size
61 Возвращает safe_static_cast<uint32_t>(output_buffer - output_buffer_start)
```

<a id="sym-32220"></a>

## acl::acl_impl::write_track_names

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_track_metadata.h, строка 64 · function

```
uint32_t acl::acl_impl::write_track_names(const track_array & tracks,const uint32_t * track_output_indices,uint32_t num_output_tracks,uint32_t * out_track_names)
```

AST · строки 64–104

```
66 Вызывает ACL_ASSERT(out_track_names == nullptr || out_track_names[0] == 0 || num_output_tracks == 0, "Buffer overrun detected")
68 Объявляет — uint8_t* output_buffer = bit_cast<uint8_t*>(out_track_names);
69 Объявляет — const uint8_t* output_buffer_start = output_buffer;
72 Объявляет — uint32_t* track_name_offsets = out_track_names;
73 Объявляет — uint32_t offset = sizeof(uint32_t) * num_output_tracks;
74 Цикл — for (uint32_t output_index = 0; output_index < num_output_tracks; ++output_index)
76   Объявляет — const uint32_t track_index = track_output_indices[output_index];
77   Объявляет — const string& name = tracks[track_index].get_name();
78   Объявляет — const uint32_t name_size = uint32_t(name.size() + 1);
80   Если (out_track_names != nullptr)
81     Записывает в *track_name_offsets значение offset
83   Операция — track_name_offsets++
84   Обновляет output_buffer операцией += с sizeof(uint32_t)
85   Обновляет offset операцией += с name_size
89 Объявляет — char* track_names = safe_ptr_cast<char>(output_buffer);
90 Цикл — for (uint32_t output_index = 0; output_index < num_output_tracks; ++output_index)
92   Объявляет — const uint32_t track_index = track_output_indices[output_index];
93   Объявляет — const string& name = tracks[track_index].get_name();
94   Объявляет — const uint32_t name_size = uint32_t(name.size() + 1);
96   Если (out_track_names != nullptr)
97     Вызывает std::memcpy(track_names, name.c_str(), name_size)
99   Обновляет track_names операцией += с name_size
100   Обновляет output_buffer операцией += с name_size
103 Возвращает safe_static_cast<uint32_t>(output_buffer - output_buffer_start)
```

<a id="sym-32221"></a>

## acl::acl_impl::write_parent_track_indices

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_track_metadata.h, строка 106 · function

```
uint32_t acl::acl_impl::write_parent_track_indices(const track_array_qvvf & tracks,const uint32_t * track_output_indices,uint32_t num_output_tracks,uint32_t * out_parent_track_indices)
```

AST · строки 106–142

```
108 Вызывает ACL_ASSERT(out_parent_track_indices == nullptr || out_parent_track_indices[0] == 0 || num_output_tracks == 0, "Buffer overrun detected")
110 Объявляет — auto find_output_index = [track_output_indices, num_output_tracks](uint32_t track_index) { if (track_index == k_invalid_track_index) return k_invalid_track_index; for (uint32_t output_index = 0; output_index < num_output_tracks; ++output_index) { if (track_output_indices[output_index] == track_index) return output_index; } return k_invalid_track_index; };
124 Объявляет — const uint8_t* output_buffer = bit_cast<uint8_t*>(out_parent_track_indices);
125 Объявляет — const uint8_t* output_buffer_start = output_buffer;
127 Цикл — for (uint32_t output_index = 0; output_index < num_output_tracks; ++output_index)
129   Объявляет — const uint32_t track_index = track_output_indices[output_index];
130   Объявляет — const track_qvvf& track = tracks[track_index];
131   Объявляет — const track_desc_transformf& desc = track.get_description();
132   Объявляет — const uint32_t parent_track_index = desc.parent_index;
134   Объявляет — const uint32_t parent_output_index = find_output_index(parent_track_index);
135   Если (out_parent_track_indices != nullptr)
136     Записывает в out_parent_track_indices[output_index] значение parent_output_index
138   Обновляет output_buffer операцией += с sizeof(uint32_t)
141 Возвращает safe_static_cast<uint32_t>(output_buffer - output_buffer_start)
```

<a id="sym-32222"></a>

## acl::acl_impl::write_parent_track_indices::__anonb15197080102

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_track_metadata.h, строка 111 · function

```
acl::acl_impl::write_parent_track_indices::__anonb15197080102(uint32_t track_index)
```

Лямбда AST · строки 111–122

```
110 Захват лямбды — [track_output_indices, num_output_tracks]
112 Если (track_index == k_invalid_track_index)
113   Возвращает k_invalid_track_index
115 Цикл — for (uint32_t output_index = 0; output_index < num_output_tracks; ++output_index)
117   Если (track_output_indices[output_index] == track_index)
118     Возвращает output_index
121 Возвращает k_invalid_track_index
```

<a id="sym-32223"></a>

## acl::acl_impl::write_track_descriptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_track_metadata.h, строка 144 · function

```
uint32_t acl::acl_impl::write_track_descriptions(const track_array & tracks,const uint32_t * track_output_indices,uint32_t num_output_tracks,uint8_t * out_track_descriptions)
```

AST · строки 144–194

```
146 Вызывает ACL_ASSERT(out_track_descriptions == nullptr || out_track_descriptions[0] == 0 || num_output_tracks == 0, "Buffer overrun detected")
148 Объявляет — uint8_t* output_buffer = out_track_descriptions;
149 Объявляет — const uint8_t* output_buffer_start = output_buffer;
151 Объявляет — const bool is_scalar = tracks.get_track_type() != track_type8::qvvf;
153 Цикл — for (uint32_t output_index = 0; output_index < num_output_tracks; ++output_index)
155   Объявляет — const uint32_t track_index = track_output_indices[output_index];
157   Если (is_scalar)
159     Объявляет — const track_desc_scalarf& desc = tracks[track_index].get_description<track_desc_scalarf>();
161     Если (out_track_descriptions != nullptr)
165       Объявляет — float* data = bit_cast<float*>(output_buffer);
166       Записывает в data[0] значение desc.precision
169     Обновляет output_buffer операцией += с sizeof(float) * 1
171   Иначе
173     Объявляет — const track_desc_transformf& desc = tracks[track_index].get_description<track_desc_transformf>();
175     Если (out_track_descriptions != nullptr)
180       Объявляет — float* data = bit_cast<float*>(output_buffer);
181       Записывает в data[0] значение desc.precision
182       Записывает в data[1] значение desc.shell_distance
184       Вызывает rtm::quat_store(desc.default_value.rotation, data + 2)
185       Вызывает rtm::vector_store3(desc.default_value.translation, data + 6)
186       Вызывает rtm::vector_store3(desc.default_value.scale, data + 9)
189     Обновляет output_buffer операцией += с sizeof(float) * 12
193 Возвращает safe_static_cast<uint32_t>(output_buffer - output_buffer_start)
```

<a id="sym-32224"></a>

## acl::acl_impl::write_contributing_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/impl/write_track_metadata.h, строка 196 · function

```
uint32_t acl::acl_impl::write_contributing_error(const clip_context & clip,uint8_t * out_contributing_error)
```

AST · строки 196–214

```
198 Вызывает ACL_ASSERT(out_contributing_error == nullptr || clip.num_samples == 0 || out_contributing_error[0] == 0, "Buffer overrun detected")
200 Объявляет — const uint8_t* output_buffer = out_contributing_error;
201 Объявляет — const uint8_t* output_buffer_start = output_buffer;
202 Объявляет — keyframe_stripping_metadata_t* contributing_error = bit_cast<keyframe_stripping_metadata_t*>(out_contributing_error);
204 Цикл — for (uint32_t frame_index = 0; frame_index < clip.num_samples; ++frame_index)
206   Если (out_contributing_error != nullptr)
207     Записывает в *contributing_error значение clip.contributing_error[frame_index]
209   Операция — contributing_error++
210   Обновляет output_buffer операцией += с sizeof(keyframe_stripping_metadata_t)
213 Возвращает safe_static_cast<uint32_t>(output_buffer - output_buffer_start)
```

<a id="sym-32225"></a>

## acl::pre_process_track_list

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/pre_process.h, строка 141 · prototype

```
error_result acl::pre_process_track_list(iallocator & allocator,const pre_process_settings_t & settings,track_array & track_list)
```

Комментарий исходника

```

Pre-processes a track array by performing various operations to improve
compression.

ACL avoids modifying the raw data during compression to ensure that the caller
can still measure the same error that the internal algorithm sees. However,
this can lead to sub-optimal compression in certain cases. Rotation format
conversion and constant/default sub-track collapsing can yield values that
the optimizing algorithm can never fully reach, leading it to try too hard
for little to no gain. To avoid this issue, the raw data can be pre-processed.
This allows the caller to control everything. Raw data can be pre-processed
once following import (e.g. from FBX).

allocator:				The allocator instance to use for intermediary allocations
settings:					The settings to use during pre-processing.
track_list:				The track list to pre-process.

This function returns an error result. If an error occurred, the raw data
may have mutated partially.
```

<a id="sym-32226"></a>

## acl::track::track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 69 · prototype

```
acl::track::track()
```

Комментарий исходника

```

Creates an empty, untyped track.
```

<a id="sym-32227"></a>

## acl::track::track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 73 · prototype

```
acl::track::track(track && other)
```

Комментарий исходника

```

Move constructor for a track.
```

<a id="sym-32228"></a>

## acl::track::~track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 77 · prototype

```
acl::track::~track()
```

Комментарий исходника

```

Destroys the track. If it owns the memory referenced, it will be freed.
```

<a id="sym-32229"></a>

## acl::track::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 81 · prototype

```
track & acl::track::operator =(track && other)
```

Комментарий исходника

```

Move assignment for a track.
```

<a id="sym-32230"></a>

## acl::track::operator []

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 85 · prototype

```
void * acl::track::operator [](uint32_t index)
```

Комментарий исходника

```

Returns a pointer to an untyped sample at the specified index.
```

<a id="sym-32231"></a>

## acl::track::operator []

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 89 · prototype

```
const void * acl::track::operator [](uint32_t index) const
```

Комментарий исходника

```

Returns a pointer to an untyped sample at the specified index.
```

<a id="sym-32232"></a>

## acl::track::is_owner

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 93 · function

```
bool acl::track::is_owner() const
```

Результат определяет оператор != для левого операнда m_allocator и правого операнда nullptr.

AST · строки 93–93

```
93 Возвращает m_allocator != nullptr
```

<a id="sym-32233"></a>

## acl::track::is_ref

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 97 · function

```
bool acl::track::is_ref() const
```

Результат определяет оператор == для левого операнда m_allocator и правого операнда nullptr.

AST · строки 97–97

```
97 Возвращает m_allocator == nullptr
```

<a id="sym-32234"></a>

## acl::track::is_empty

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 101 · function

```
bool acl::track::is_empty() const
```

Результат определяет оператор == для левого операнда m_num_samples и правого операнда 0.

AST · строки 101–101

```
101 Возвращает m_num_samples == 0
```

<a id="sym-32235"></a>

## acl::track::get_allocator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 105 · function

```
iallocator * acl::track::get_allocator() const
```

AST · строки 105–105

```
105 Возвращает m_allocator
```

<a id="sym-32236"></a>

## acl::track::get_num_samples

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 112 · function

```
uint32_t acl::track::get_num_samples() const
```

AST · строки 112–112

```
112 Возвращает m_num_samples
```

<a id="sym-32237"></a>

## acl::track::get_stride

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 117 · function

```
uint32_t acl::track::get_stride() const
```

AST · строки 117–117

```
117 Возвращает m_stride
```

<a id="sym-32238"></a>

## acl::track::get_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 121 · function

```
track_type8 acl::track::get_type() const
```

AST · строки 121–121

```
121 Возвращает m_type
```

<a id="sym-32239"></a>

## acl::track::get_category

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 125 · function

```
track_category8 acl::track::get_category() const
```

AST · строки 125–125

```
125 Возвращает m_category
```

<a id="sym-32240"></a>

## acl::track::get_sample_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 129 · function

```
uint32_t acl::track::get_sample_size() const
```

AST · строки 129–129

```
129 Возвращает m_sample_size
```

<a id="sym-32241"></a>

## acl::track::get_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 134 · function

```
float acl::track::get_sample_rate() const
```

AST · строки 134–134

```
134 Возвращает m_sample_rate
```

<a id="sym-32242"></a>

## acl::track::get_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 138 · function

```
const string & acl::track::get_name() const
```

Границы Ctags · строки 138–138

```
138 Возвращает m_name
```

<a id="sym-32243"></a>

## acl::track::set_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 142 · function

```
void acl::track::set_name(const string & name)
```

AST · строки 142–142

```
142 Записывает в m_name значение name.get_copy()
```

<a id="sym-32244"></a>

## acl::track::get_output_index

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 149 · prototype

```
uint32_t acl::track::get_output_index() const
```

Комментарий исходника

```

Returns the track output index.
When compressing, it is often desirable to strip or re-order the tracks we output.
This can be used to sort by LOD or to strip stale tracks. Tracks with an invalid
track index are stripped in the output.
```

<a id="sym-32245"></a>

## acl::track::get_description

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 154 · prototype

```
desc_type & acl::track::get_description()
```

Комментарий исходника

```

Returns the track description.
```

<a id="sym-32246"></a>

## acl::track::get_description

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 159 · prototype

```
const desc_type & acl::track::get_description() const
```

Комментарий исходника

```

Returns the track description.
```

<a id="sym-32247"></a>

## acl::track::get_copy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 163 · prototype

```
track acl::track::get_copy(iallocator & allocator) const
```

Комментарий исходника

```

Returns a copy of the track where the memory will be owned by the copy.
```

<a id="sym-32248"></a>

## acl::track::get_ref

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 167 · prototype

```
track acl::track::get_ref() const
```

Комментарий исходника

```

Returns a reference to the track where the memory isn't owned.
```

<a id="sym-32249"></a>

## acl::track::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 175 · prototype

```
error_result acl::track::is_valid() const
```

Комментарий исходника

```

Returns whether a track is valid or not.
A track is valid if:
- It is empty
- It has a positive and finite sample rate
- A valid description
```

<a id="sym-32250"></a>

## acl::track::track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 180 · prototype

```
acl::track::track(const track &)
```

Явное объявление · строки 180–180

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32251"></a>

## acl::track::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 181 · prototype

```
track & acl::track::operator =(const track &)
```

Явное объявление · строки 181–181

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32252"></a>

## acl::track::track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 186 · prototype

```
acl::track::track(track_type8 type,track_category8 category)
```

Комментарий исходника

```

Internal constructor.
Creates an empty, untyped track.
```

<a id="sym-32253"></a>

## acl::track::track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 190 · prototype

```
acl::track::track(iallocator * allocator,uint8_t * data,uint32_t num_samples,uint32_t stride,size_t data_size,float sample_rate,track_type8 type,track_category8 category,uint8_t sample_size)
```

Комментарий исходника

```

Internal constructor.
```

<a id="sym-32254"></a>

## acl::track::get_copy_impl

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 194 · prototype

```
void acl::track::get_copy_impl(iallocator & allocator,track & out_track) const
```

Комментарий исходника

```

Internal helper.
```

<a id="sym-32255"></a>

## acl::track::get_ref_impl

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 198 · prototype

```
void acl::track::get_ref_impl(track & out_track) const
```

Комментарий исходника

```

Internal helper.
```

<a id="sym-32256"></a>

## acl::track::track_desc_untyped::track_desc_untyped

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 221 · function

```
acl::track::track_desc_untyped::track_desc_untyped()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-32257"></a>

## acl::track::track_desc_untyped::track_desc_untyped

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 222 · function

```
acl::track::track_desc_untyped::track_desc_untyped(const track_desc_scalarf & desc)
```

AST · строки 222–222

```
222 Инициализирует — : scalar(desc)
222 Пустое тело функции.
```

<a id="sym-32258"></a>

## acl::track::track_desc_untyped::track_desc_untyped

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 223 · function

```
acl::track::track_desc_untyped::track_desc_untyped(const track_desc_transformf & desc)
```

AST · строки 223–223

```
223 Инициализирует — : transform(desc)
223 Пустое тело функции.
```

<a id="sym-32259"></a>

## acl::track_typed::track_typed

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 256 · function

```
acl::track_typed::track_typed()
```

AST · строки 256–256

```
256 Инициализирует — : track(type, category)
256 Операция — static_assert(sizeof(track_typed) == sizeof(track), "You cannot add member variables to this class");
```

<a id="sym-32260"></a>

## acl::track_typed::~track_typed

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 260 · prototype

```
acl::track_typed::~track_typed()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32261"></a>

## acl::track_typed::track_typed

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 264 · function

```
acl::track_typed::track_typed(track_typed && other)
```

AST · строки 264–264

```
264 Инициализирует — : track(static_cast<track&&>(other))
264 Пустое тело функции.
```

<a id="sym-32262"></a>

## acl::track_typed::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 268 · function

```
track_typed & acl::track_typed::operator =(track_typed && other)
```

Границы Ctags · строки 268–268

```
268 Возвращает static_cast<track_typed&>(track::operator=(static_cast<track&&>(other)))
```

<a id="sym-32263"></a>

## acl::track_typed::operator []

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 274 · prototype

```
sample_type & acl::track_typed::operator [](uint32_t index)
```

Комментарий исходника

```

Returns the sample at the specified index.
If this track does not own the memory, mutable references aren't allowed and an
invalid reference will be returned, leading to a crash.
```

<a id="sym-32264"></a>

## acl::track_typed::operator []

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 278 · prototype

```
const sample_type & acl::track_typed::operator [](uint32_t index) const
```

Комментарий исходника

```

Returns the sample at the specified index.
```

<a id="sym-32265"></a>

## acl::track_typed::get_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 284 · prototype

```
sample_type * acl::track_typed::get_data()
```

Комментарий исходника

```

Returns a pointer to the sample data.
Note that if the sample stride is not sizeof(sample_type) then samples
are not contiguous in memory!
```

<a id="sym-32266"></a>

## acl::track_typed::get_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 289 · prototype

```
const sample_type * acl::track_typed::get_data() const
```

Комментарий исходника

```

Note that if the sample stride is not sizeof(sample_type) then samples
are not contiguous in memory!
```

<a id="sym-32267"></a>

## acl::track_typed::get_description

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 293 · prototype

```
desc_type & acl::track_typed::get_description()
```

Комментарий исходника

```

Returns the track description.
```

<a id="sym-32268"></a>

## acl::track_typed::get_description

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 297 · prototype

```
const desc_type & acl::track_typed::get_description() const
```

Комментарий исходника

```

Returns the track description.
```

<a id="sym-32269"></a>

## acl::track_typed::get_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 301 · function

```
track_type8 acl::track_typed::get_type() const
```

AST · строки 301–301

```
301 Возвращает type
```

<a id="sym-32270"></a>

## acl::track_typed::get_category

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 305 · function

```
track_category8 acl::track_typed::get_category() const
```

AST · строки 305–305

```
305 Возвращает category
```

<a id="sym-32271"></a>

## acl::track_typed::get_copy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 309 · prototype

```
track_typed acl::track_typed::get_copy(iallocator & allocator) const
```

Комментарий исходника

```

Returns a copy of the track where the memory will be owned by the copy.
```

<a id="sym-32272"></a>

## acl::track_typed::get_ref

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 313 · prototype

```
track_typed acl::track_typed::get_ref() const
```

Комментарий исходника

```

Returns a reference to the track where the memory isn't owned.
```

<a id="sym-32273"></a>

## acl::track_typed::make_copy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 317 · prototype

```
track_typed<track_type_> acl::track_typed::make_copy(const desc_type & desc,iallocator & allocator,const sample_type * data,uint32_t num_samples,float sample_rate,uint32_t stride=sizeof (sample_type))
```

Комментарий исходника

```

Creates a track that copies the data and owns the memory.
```

<a id="sym-32274"></a>

## acl::track_typed::make_reserve

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 321 · prototype

```
track_typed<track_type_> acl::track_typed::make_reserve(const desc_type & desc,iallocator & allocator,uint32_t num_samples,float sample_rate)
```

Комментарий исходника

```

Creates a track and preallocates but does not initialize the memory that it owns.
```

<a id="sym-32275"></a>

## acl::track_typed::make_owner

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 325 · prototype

```
track_typed<track_type_> acl::track_typed::make_owner(const desc_type & desc,iallocator & allocator,sample_type * data,uint32_t num_samples,float sample_rate,uint32_t stride=sizeof (sample_type))
```

Комментарий исходника

```

Creates a track and takes ownership of the already allocated memory.
```

<a id="sym-32276"></a>

## acl::track_typed::make_ref

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 329 · prototype

```
track_typed<track_type_> acl::track_typed::make_ref(const desc_type & desc,sample_type * data,uint32_t num_samples,float sample_rate,uint32_t stride=sizeof (sample_type))
```

Комментарий исходника

```

Creates a track that just references the data without owning it.
```

<a id="sym-32277"></a>

## acl::track_typed::track_typed

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 334 · prototype

```
acl::track_typed::track_typed(const track_typed &)
```

Явное объявление · строки 334–334

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32278"></a>

## acl::track_typed::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 335 · prototype

```
track_typed & acl::track_typed::operator =(const track_typed &)
```

Явное объявление · строки 335–335

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32279"></a>

## acl::track_typed::track_typed

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 339 · prototype

```
acl::track_typed::track_typed(iallocator * allocator,uint8_t * data,uint32_t num_samples,uint32_t stride,size_t data_size,float sample_rate,const desc_type & desc)
```

Комментарий исходника

```

Internal constructor.
```

<a id="sym-32280"></a>

## acl::track_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 345 · prototype

```
track_type & acl::track_cast(track & track_)
```

Комментарий исходника

```

Casts an untyped track into the desired track type while asserting for safety.
```

<a id="sym-32281"></a>

## acl::track_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 350 · prototype

```
const track_type & acl::track_cast(const track & track_)
```

Комментарий исходника

```

Casts an untyped track into the desired track type while asserting for safety.
```

<a id="sym-32282"></a>

## acl::track_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 356 · prototype

```
track_type * acl::track_cast(track * track_)
```

Комментарий исходника

```

Casts an untyped track into the desired track type. Returns nullptr if the types
are not compatible or if the input is nullptr.
```

<a id="sym-32283"></a>

## acl::track_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track.h, строка 362 · prototype

```
const track_type * acl::track_cast(const track * track_)
```

Комментарий исходника

```

Casts an untyped track into the desired track type. Returns nullptr if the types
are not compatible or if the input is nullptr.
```

<a id="sym-32284"></a>

## acl::track_array::track_array

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 59 · prototype

```
acl::track_array::track_array()
```

Комментарий исходника

```

Constructs an empty track array.
```

<a id="sym-32285"></a>

## acl::track_array::track_array

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 64 · prototype

```
acl::track_array::track_array(iallocator & allocator,uint32_t num_tracks)
```

Комментарий исходника

```

Constructs an array with the specified number of tracks.
Tracks will be empty and untyped by default.
```

<a id="sym-32286"></a>

## acl::track_array::track_array

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 68 · prototype

```
acl::track_array::track_array(track_array && other)
```

Комментарий исходника

```

Move constructor for a track array.
```

<a id="sym-32287"></a>

## acl::track_array::~track_array

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 72 · prototype

```
acl::track_array::~track_array()
```

Комментарий исходника

```

Destroys a track array.
```

<a id="sym-32288"></a>

## acl::track_array::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 76 · prototype

```
track_array & acl::track_array::operator =(track_array && other)
```

Комментарий исходника

```

Move assignment for a track array.
```

<a id="sym-32289"></a>

## acl::track_array::get_allocator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 80 · function

```
iallocator * acl::track_array::get_allocator() const
```

AST · строки 80–80

```
80 Возвращает m_allocator
```

<a id="sym-32290"></a>

## acl::track_array::get_num_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 84 · function

```
uint32_t acl::track_array::get_num_tracks() const
```

AST · строки 84–84

```
84 Возвращает m_num_tracks
```

<a id="sym-32291"></a>

## acl::track_array::get_num_samples_per_track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 91 · function

```
uint32_t acl::track_array::get_num_samples_per_track() const
```

AST · строки 91–91

```
91 Возвращает m_allocator != nullptr && m_num_tracks != 0 ? m_tracks->get_num_samples() : 0
```

<a id="sym-32292"></a>

## acl::track_array::get_track_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 95 · function

```
track_type8 acl::track_array::get_track_type() const
```

AST · строки 95–95

```
95 Возвращает m_allocator != nullptr && m_num_tracks != 0 ? m_tracks->get_type() : track_type8::float1f
```

<a id="sym-32293"></a>

## acl::track_array::get_track_category

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 99 · function

```
track_category8 acl::track_array::get_track_category() const
```

AST · строки 99–99

```
99 Возвращает m_allocator != nullptr && m_num_tracks != 0 ? m_tracks->get_category() : track_category8::scalarf
```

<a id="sym-32294"></a>

## acl::track_array::get_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 103 · function

```
float acl::track_array::get_sample_rate() const
```

AST · строки 103–103

```
103 Возвращает m_allocator != nullptr && m_num_tracks != 0 ? m_tracks->get_sample_rate() : 0.0F
```

<a id="sym-32295"></a>

## acl::track_array::get_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 109 · prototype

```
float acl::track_array::get_duration() const
```

Комментарий исходника

```

Returns the duration for tracks in this array.
Note that the duration depends on the looping policy.
See `sample_looping_policy` for details.
```

<a id="sym-32296"></a>

## acl::track_array::get_finite_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 115 · prototype

```
float acl::track_array::get_finite_duration() const
```

Комментарий исходника

```

Returns the finite duration for tracks in this array.
Note that the duration depends on the looping policy.
See `sample_looping_policy` for details.
```

<a id="sym-32297"></a>

## acl::track_array::get_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 119 · function

```
const string & acl::track_array::get_name() const
```

Границы Ctags · строки 119–119

```
119 Возвращает m_name
```

<a id="sym-32298"></a>

## acl::track_array::set_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 123 · function

```
void acl::track_array::set_name(const string & name)
```

AST · строки 123–123

```
123 Записывает в m_name значение name.get_copy()
```

<a id="sym-32299"></a>

## acl::track_array::set_looping_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 134 · prototype

```
void acl::track_array::set_looping_policy(sample_looping_policy policy)
```

Комментарий исходника

```

Sets the looping policy.
Note that when wrap policy is used, an extra repeating
first sample is artificially inserted at the end of the clip.
This artificial sample maps to the first sample, it only lives once in memory.
This allows us to interpolate from the last sample back to the first
sample when looping and wrapping during playback.
See `sample_looping_policy` for details.
The `sample_looping_policy::as_compressed` value isn't allowed here.
```

<a id="sym-32300"></a>

## acl::track_array::get_looping_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 138 · function

```
sample_looping_policy acl::track_array::get_looping_policy() const
```

AST · строки 138–138

```
138 Возвращает m_looping_policy
```

<a id="sym-32301"></a>

## acl::track_array::operator []

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 142 · prototype

```
track & acl::track_array::operator [](uint32_t index)
```

Комментарий исходника

```

Returns the track at the specified index.
```

<a id="sym-32302"></a>

## acl::track_array::operator []

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 146 · prototype

```
const track & acl::track_array::operator [](uint32_t index) const
```

Комментарий исходника

```

Returns the track at the specified index.
```

<a id="sym-32303"></a>

## acl::track_array::begin

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 150 · function

```
track * acl::track_array::begin()
```

AST · строки 150–150

```
150 Возвращает m_tracks
```

<a id="sym-32304"></a>

## acl::track_array::begin

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 151 · function

```
const track * acl::track_array::begin() const
```

AST · строки 151–151

```
151 Возвращает m_tracks
```

<a id="sym-32305"></a>

## acl::track_array::end

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 152 · function

```
track * acl::track_array::end()
```

AST · строки 152–152

```
152 Возвращает m_tracks + m_num_tracks
```

<a id="sym-32306"></a>

## acl::track_array::end

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 153 · function

```
const track * acl::track_array::end() const
```

AST · строки 153–153

```
153 Возвращает m_tracks + m_num_tracks
```

<a id="sym-32307"></a>

## acl::track_array::is_empty

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 157 · function

```
bool acl::track_array::is_empty() const
```

Результат определяет оператор == для левого операнда m_num_tracks и правого операнда 0.

AST · строки 157–157

```
157 Возвращает m_num_tracks == 0
```

<a id="sym-32308"></a>

## acl::track_array::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 167 · prototype

```
error_result acl::track_array::is_valid() const
```

Комментарий исходника

```

Returns whether a track array is valid or not.
An array is valid if:
- It is empty
- All tracks have the same type
- All tracks have the same number of samples
- All tracks have the same sample rate
- All tracks are valid
```

<a id="sym-32309"></a>

## acl::track_array::sample_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 174 · prototype

```
void acl::track_array::sample_tracks(float sample_time,sample_rounding_policy rounding_policy,track_writer_type & writer) const
```

Комментарий исходника

```

Sample all tracks within this array at the specified sample time and
desired rounding policy. Track samples are written out using the `track_writer` provided.
The sample_time value must be within [0, clip duration] inclusive otherwise it will be clamped.
```

<a id="sym-32310"></a>

## acl::track_array::sample_track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 181 · prototype

```
void acl::track_array::sample_track(uint32_t track_index,float sample_time,sample_rounding_policy rounding_policy,track_writer_type & writer) const
```

Комментарий исходника

```

Sample a single track within this array at the specified sample time and
desired rounding policy. The track sample is written out using the `track_writer` provided.
The sample_time value must be within [0, clip duration] inclusive otherwise it will be clamped.
```

<a id="sym-32311"></a>

## acl::track_array::get_raw_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 187 · prototype

```
uint32_t acl::track_array::get_raw_size() const
```

Комментарий исходника

```

Returns the raw size for this track array. Note that this differs from the actual
memory used by an instance of this class. It is meant for comparison against
the compressed size.
```

<a id="sym-32312"></a>

## acl::track_array::track_array

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 192 · prototype

```
acl::track_array::track_array(const track_array &)
```

Явное объявление · строки 192–192

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32313"></a>

## acl::track_array::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 193 · prototype

```
track_array & acl::track_array::operator =(const track_array &)
```

Явное объявление · строки 193–193

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32314"></a>

## acl::track_array_typed::track_array_typed

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 224 · function

```
acl::track_array_typed::track_array_typed()
```

AST · строки 224–224

```
224 Инициализирует — : track_array()
224 Операция — static_assert(sizeof(track_array_typed) == sizeof(track_array), "You cannot add member variables to this class");
```

<a id="sym-32315"></a>

## acl::track_array_typed::track_array_typed

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 229 · function

```
acl::track_array_typed::track_array_typed(iallocator & allocator,uint32_t num_tracks)
```

AST · строки 229–229

```
229 Инициализирует — : track_array(allocator, num_tracks)
229 Пустое тело функции.
```

<a id="sym-32316"></a>

## acl::track_array_typed::track_array_typed

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 233 · prototype

```
acl::track_array_typed::track_array_typed(const track_array_typed &)
```

Явное объявление · строки 233–233

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32317"></a>

## acl::track_array_typed::track_array_typed

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 237 · function

```
acl::track_array_typed::track_array_typed(track_array_typed && other)
```

AST · строки 237–237

```
237 Инициализирует — : track_array(static_cast<track_array&&>(other))
237 Пустое тело функции.
```

<a id="sym-32318"></a>

## acl::track_array_typed::~track_array_typed

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 241 · prototype

```
acl::track_array_typed::~track_array_typed()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32319"></a>

## acl::track_array_typed::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 245 · prototype

```
track_array_typed & acl::track_array_typed::operator =(const track_array_typed &)
```

Явное объявление · строки 245–245

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32320"></a>

## acl::track_array_typed::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 249 · function

```
track_array_typed & acl::track_array_typed::operator =(track_array_typed && other)
```

Границы Ctags · строки 249–249

```
249 Возвращает static_cast<track_array_typed&>(track_array::operator=(static_cast<track_array&&>(other)))
```

<a id="sym-32321"></a>

## acl::track_array_typed::get_track_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 253 · function

```
track_type8 acl::track_array_typed::get_track_type() const
```

AST · строки 253–253

```
253 Возвращает type
```

<a id="sym-32322"></a>

## acl::track_array_typed::get_track_category

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 257 · function

```
track_category8 acl::track_array_typed::get_track_category() const
```

AST · строки 257–257

```
257 Возвращает category
```

<a id="sym-32323"></a>

## acl::track_array_typed::operator []

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 261 · prototype

```
track_member_type & acl::track_array_typed::operator [](uint32_t index)
```

Комментарий исходника

```

Returns the track at the specified index.
```

<a id="sym-32324"></a>

## acl::track_array_typed::operator []

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 265 · prototype

```
const track_member_type & acl::track_array_typed::operator [](uint32_t index) const
```

Комментарий исходника

```

Returns the track at the specified index.
```

<a id="sym-32325"></a>

## acl::track_array_typed::begin

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 269 · function

```
track_member_type * acl::track_array_typed::begin()
```

AST · строки 269–269

```
269 Возвращает track_cast<track_member_type>(m_tracks)
```

<a id="sym-32326"></a>

## acl::track_array_typed::begin

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 270 · function

```
const track_member_type * acl::track_array_typed::begin() const
```

AST · строки 270–270

```
270 Возвращает track_cast<track_member_type>(m_tracks)
```

<a id="sym-32327"></a>

## acl::track_array_typed::end

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 271 · function

```
track_member_type * acl::track_array_typed::end()
```

AST · строки 271–271

```
271 Возвращает track_cast<track_member_type>(m_tracks) + m_num_tracks
```

<a id="sym-32328"></a>

## acl::track_array_typed::end

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 272 · function

```
const track_member_type * acl::track_array_typed::end() const
```

AST · строки 272–272

```
272 Возвращает track_cast<track_member_type>(m_tracks) + m_num_tracks
```

<a id="sym-32329"></a>

## acl::track_array_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 278 · prototype

```
track_array_type & acl::track_array_cast(track_array & track_array_)
```

Комментарий исходника

```

Casts an untyped track array into the desired track array type while asserting for safety.
```

<a id="sym-32330"></a>

## acl::track_array_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 283 · prototype

```
const track_array_type & acl::track_array_cast(const track_array & track_array_)
```

Комментарий исходника

```

Casts an untyped track array into the desired track array type while asserting for safety.
```

<a id="sym-32331"></a>

## acl::track_array_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 289 · prototype

```
track_array_type * acl::track_array_cast(track_array * track_array_)
```

Комментарий исходника

```

Casts an untyped track array into the desired track array type. Returns nullptr if the types
are not compatible or if the input is nullptr.
```

<a id="sym-32332"></a>

## acl::track_array_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_array.h, строка 295 · prototype

```
const track_array_type * acl::track_array_cast(const track_array * track_array_)
```

Комментарий исходника

```

Casts an untyped track array into the desired track array type. Returns nullptr if the types
are not compatible or if the input is nullptr.
```

<a id="sym-32333"></a>

## acl::calculate_compression_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_error.h, строка 70 · prototype

```
track_error acl::calculate_compression_error(iallocator & allocator,const track_array & raw_tracks,decompression_context_type & context)
```

Комментарий исходника

```

Calculates the worst compression error between a raw track array and its
compressed tracks.
Supports scalar tracks only.

Note: This function uses SFINAE to prevent it from matching when it shouldn't.
```

<a id="sym-32334"></a>

## acl::calculate_compression_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_error.h, строка 79 · prototype

```
track_error acl::calculate_compression_error(iallocator & allocator,const track_array & raw_tracks,decompression_context_type & context,const itransform_error_metric & error_metric)
```

Комментарий исходника

```

Calculates the worst compression error between a raw track array and its
compressed tracks.
Supports scalar and transform tracks.

Note: This function uses SFINAE to prevent it from matching when it shouldn't.
```

<a id="sym-32335"></a>

## acl::calculate_compression_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_error.h, строка 88 · prototype

```
track_error acl::calculate_compression_error(iallocator & allocator,const track_array_qvvf & raw_tracks,decompression_context_type & context,const itransform_error_metric & error_metric,const track_array_qvvf & additive_base_tracks)
```

Комментарий исходника

```

Calculates the worst compression error between a raw track array and its
compressed tracks.
Supports transform tracks with an additive base.

Note: This function uses SFINAE to prevent it from matching when it shouldn't.
```

<a id="sym-32336"></a>

## acl::calculate_compression_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_error.h, строка 96 · prototype

```
track_error acl::calculate_compression_error(iallocator & allocator,decompression_context_type0 & context0,decompression_context_type1 & context1)
```

Комментарий исходника

```

Calculates the worst compression error between two compressed tracks instances.
Supports scalar tracks only.

Note: This function uses SFINAE to prevent it from matching when it shouldn't.
```

<a id="sym-32337"></a>

## acl::calculate_compression_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_error.h, строка 101 · prototype

```
track_error acl::calculate_compression_error(iallocator & allocator,const track_array & raw_tracks0,const track_array & raw_tracks1)
```

Комментарий исходника

```

Calculates the worst compression error between two raw track arrays.
Supports scalar tracks only.
```

<a id="sym-32338"></a>

## acl::calculate_compression_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/track_error.h, строка 106 · prototype

```
track_error acl::calculate_compression_error(iallocator & allocator,const track_array & raw_tracks0,const track_array & raw_tracks1,const itransform_error_metric & error_metric)
```

Комментарий исходника

```

Calculates the worst compression error between two raw track arrays.
Supports scalar and transform tracks.
```

<a id="sym-32339"></a>

## acl::itransform_error_metric::~itransform_error_metric

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 56 · prototype

```
acl::itransform_error_metric::~itransform_error_metric()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32340"></a>

## acl::itransform_error_metric::get_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 60 · prototype

```
const char * acl::itransform_error_metric::get_name() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-32341"></a>

## acl::itransform_error_metric::get_hash

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 64 · function

```
uint32_t acl::itransform_error_metric::get_hash() const
```

AST · строки 64–64

```
64 Возвращает hash32(get_name())
```

<a id="sym-32342"></a>

## acl::itransform_error_metric::get_transform_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 68 · prototype

```
size_t acl::itransform_error_metric::get_transform_size(bool has_scale) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-32343"></a>

## acl::itransform_error_metric::needs_conversion

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 74 · function

```
bool acl::itransform_error_metric::needs_conversion(bool has_scale) const
```

AST · строки 74–74

```
74 Операция — (void)has_scale
74 Возвращает false
```

<a id="sym-32344"></a>

## acl::itransform_error_metric::convert_transforms

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 116 · function

```
void acl::itransform_error_metric::convert_transforms(const convert_transforms_args & args,void * out_transforms) const
```

AST · строки 116–121

```
118 Операция — (void)args
119 Операция — (void)out_transforms
120 Вызывает ACL_ASSERT(false, "Not implemented")
```

<a id="sym-32345"></a>

## acl::itransform_error_metric::convert_transforms_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 126 · function

```
void acl::itransform_error_metric::convert_transforms_no_scale(const convert_transforms_args & args,void * out_transforms) const
```

AST · строки 126–131

```
128 Операция — (void)args
129 Операция — (void)out_transforms
130 Вызывает ACL_ASSERT(false, "Not implemented")
```

<a id="sym-32346"></a>

## acl::itransform_error_metric::local_to_object_space

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 162 · function

```
void acl::itransform_error_metric::local_to_object_space(const local_to_object_space_args & args,void * out_object_transforms) const
```

AST · строки 162–167

```
164 Операция — (void)args
165 Операция — (void)out_object_transforms
166 Вызывает ACL_ASSERT(false, "Not implemented")
```

<a id="sym-32347"></a>

## acl::itransform_error_metric::local_to_object_space_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 171 · function

```
void acl::itransform_error_metric::local_to_object_space_no_scale(const local_to_object_space_args & args,void * out_object_transforms) const
```

AST · строки 171–176

```
173 Операция — (void)args
174 Операция — (void)out_object_transforms
175 Вызывает ACL_ASSERT(false, "Not implemented")
```

<a id="sym-32348"></a>

## acl::itransform_error_metric::apply_additive_to_base

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 207 · function

```
void acl::itransform_error_metric::apply_additive_to_base(const apply_additive_to_base_args & args,void * out_transforms) const
```

AST · строки 207–212

```
209 Операция — (void)args
210 Операция — (void)out_transforms
211 Вызывает ACL_ASSERT(false, "Not implemented")
```

<a id="sym-32349"></a>

## acl::itransform_error_metric::apply_additive_to_base_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 217 · function

```
void acl::itransform_error_metric::apply_additive_to_base_no_scale(const apply_additive_to_base_args & args,void * out_transforms) const
```

AST · строки 217–222

```
219 Операция — (void)args
220 Операция — (void)out_transforms
221 Вызывает ACL_ASSERT(false, "Not implemented")
```

<a id="sym-32350"></a>

## acl::itransform_error_metric::calculate_error_args::construct_sphere_shell

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 259 · function

```
void acl::itransform_error_metric::calculate_error_args::construct_sphere_shell(float shell_distance)
```

AST · строки 259–264

```
261 Записывает в shell_point_x значение rtm::vector_set(shell_distance, 0.0F, 0.0F, 0.0F)
262 Записывает в shell_point_y значение rtm::vector_set(0.0F, shell_distance, 0.0F, 0.0F)
263 Записывает в shell_point_z значение rtm::vector_set(0.0F, 0.0F, shell_distance, 0.0F)
```

<a id="sym-32351"></a>

## acl::itransform_error_metric::calculate_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 269 · prototype

```
rtm::scalarf RTM_SIMD_CALL acl::itransform_error_metric::calculate_error(const calculate_error_args & args) const
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-32352"></a>

## acl::itransform_error_metric::calculate_error_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 273 · prototype

```
rtm::scalarf RTM_SIMD_CALL acl::itransform_error_metric::calculate_error_no_scale(const calculate_error_args & args) const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-32353"></a>

## acl::qvvf_transform_error_metric::get_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 283 · function

```
const char * acl::qvvf_transform_error_metric::get_name() const
```

AST · строки 283–283

```
283 Возвращает "qvvf_transform_error_metric"
```

<a id="sym-32354"></a>

## acl::qvvf_transform_error_metric::get_transform_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 285 · function

```
size_t acl::qvvf_transform_error_metric::get_transform_size(bool has_scale) const
```

AST · строки 285–285

```
285 Операция — (void)has_scale
285 Возвращает sizeof(rtm::qvvf)
```

<a id="sym-32355"></a>

## acl::qvvf_transform_error_metric::needs_conversion

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 286 · function

```
bool acl::qvvf_transform_error_metric::needs_conversion(bool has_scale) const
```

AST · строки 286–286

```
286 Операция — (void)has_scale
286 Возвращает false
```

<a id="sym-32356"></a>

## acl::qvvf_transform_error_metric::local_to_object_space

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 288 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void acl::qvvf_transform_error_metric::local_to_object_space(const local_to_object_space_args & args,void * out_object_transforms) const
```

AST · строки 288–309

```
290 Объявляет — const uint32_t* dirty_transform_indices = args.dirty_transform_indices;
291 Объявляет — const uint32_t* parent_transform_indices = args.parent_transform_indices;
292 Объявляет — const rtm::qvvf* local_transforms_ = static_cast<const rtm::qvvf*>(args.local_transforms);
293 Объявляет — rtm::qvvf* out_object_transforms_ = static_cast<rtm::qvvf*>(out_object_transforms);
295 Объявляет — const uint32_t num_dirty_transforms = args.num_dirty_transforms;
296 Цикл — for (uint32_t dirty_transform_index = 0; dirty_transform_index < num_dirty_transforms; ++dirty_transform_index)
298   Объявляет — const uint32_t transform_index = dirty_transform_indices[dirty_transform_index];
299   Объявляет — const uint32_t parent_transform_index = parent_transform_indices[transform_index];
301   Объявляет — rtm::qvvf obj_transform;
302   Если (parent_transform_index == k_invalid_track_index)
303     Записывает в obj_transform значение local_transforms_[transform_index]
304   Иначе
305     Записывает в obj_transform значение rtm::qvv_normalize(rtm::qvv_mul(local_transforms_[transform_index], out_object_transforms_[parent_transform_index]))
307   Записывает в out_object_transforms_[transform_index] значение obj_transform
```

<a id="sym-32357"></a>

## acl::qvvf_transform_error_metric::local_to_object_space_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 311 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void acl::qvvf_transform_error_metric::local_to_object_space_no_scale(const local_to_object_space_args & args,void * out_object_transforms) const
```

AST · строки 311–332

```
313 Объявляет — const uint32_t* dirty_transform_indices = args.dirty_transform_indices;
314 Объявляет — const uint32_t* parent_transform_indices = args.parent_transform_indices;
315 Объявляет — const rtm::qvvf* local_transforms_ = static_cast<const rtm::qvvf*>(args.local_transforms);
316 Объявляет — rtm::qvvf* out_object_transforms_ = static_cast<rtm::qvvf*>(out_object_transforms);
318 Объявляет — const uint32_t num_dirty_transforms = args.num_dirty_transforms;
319 Цикл — for (uint32_t dirty_transform_index = 0; dirty_transform_index < num_dirty_transforms; ++dirty_transform_index)
321   Объявляет — const uint32_t transform_index = dirty_transform_indices[dirty_transform_index];
322   Объявляет — const uint32_t parent_transform_index = parent_transform_indices[transform_index];
324   Объявляет — rtm::qvvf obj_transform;
325   Если (parent_transform_index == k_invalid_track_index)
326     Записывает в obj_transform значение local_transforms_[transform_index]
327   Иначе
328     Записывает в obj_transform значение rtm::qvv_normalize(rtm::qvv_mul_no_scale(local_transforms_[transform_index], out_object_transforms_[parent_transform_index]))
330   Записывает в out_object_transforms_[transform_index] значение obj_transform
```

<a id="sym-32358"></a>

## acl::qvvf_transform_error_metric::calculate_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 334 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK rtm::scalarf RTM_SIMD_CALL acl::qvvf_transform_error_metric::calculate_error(const calculate_error_args & args) const
```

AST · строки 334–357

```
336 Объявляет — const rtm::qvvf& raw_transform_ = *static_cast<const rtm::qvvf*>(args.transform0);
337 Объявляет — const rtm::qvvf& lossy_transform_ = *static_cast<const rtm::qvvf*>(args.transform1);
340 Объявляет — const rtm::vector4f vtx0 = args.shell_point_x;
341 Объявляет — const rtm::vector4f vtx1 = args.shell_point_y;
342 Объявляет — const rtm::vector4f vtx2 = args.shell_point_z;
344 Объявляет — const rtm::vector4f raw_vtx0 = rtm::qvv_mul_point3(vtx0, raw_transform_);
345 Объявляет — const rtm::vector4f raw_vtx1 = rtm::qvv_mul_point3(vtx1, raw_transform_);
346 Объявляет — const rtm::vector4f raw_vtx2 = rtm::qvv_mul_point3(vtx2, raw_transform_);
348 Объявляет — const rtm::vector4f lossy_vtx0 = rtm::qvv_mul_point3(vtx0, lossy_transform_);
349 Объявляет — const rtm::vector4f lossy_vtx1 = rtm::qvv_mul_point3(vtx1, lossy_transform_);
350 Объявляет — const rtm::vector4f lossy_vtx2 = rtm::qvv_mul_point3(vtx2, lossy_transform_);
352 Объявляет — const rtm::scalarf vtx0_error = rtm::vector_distance3(raw_vtx0, lossy_vtx0);
353 Объявляет — const rtm::scalarf vtx1_error = rtm::vector_distance3(raw_vtx1, lossy_vtx1);
354 Объявляет — const rtm::scalarf vtx2_error = rtm::vector_distance3(raw_vtx2, lossy_vtx2);
356 Возвращает rtm::scalar_max(rtm::scalar_max(vtx0_error, vtx1_error), vtx2_error)
```

<a id="sym-32359"></a>

## acl::qvvf_transform_error_metric::calculate_error_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 359 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK rtm::scalarf RTM_SIMD_CALL acl::qvvf_transform_error_metric::calculate_error_no_scale(const calculate_error_args & args) const
```

AST · строки 359–377

```
361 Объявляет — const rtm::qvvf& raw_transform_ = *static_cast<const rtm::qvvf*>(args.transform0);
362 Объявляет — const rtm::qvvf& lossy_transform_ = *static_cast<const rtm::qvvf*>(args.transform1);
364 Объявляет — const rtm::vector4f vtx0 = args.shell_point_x;
365 Объявляет — const rtm::vector4f vtx1 = args.shell_point_y;
367 Объявляет — const rtm::vector4f raw_vtx0 = rtm::qvv_mul_point3_no_scale(vtx0, raw_transform_);
368 Объявляет — const rtm::vector4f raw_vtx1 = rtm::qvv_mul_point3_no_scale(vtx1, raw_transform_);
370 Объявляет — const rtm::vector4f lossy_vtx0 = rtm::qvv_mul_point3_no_scale(vtx0, lossy_transform_);
371 Объявляет — const rtm::vector4f lossy_vtx1 = rtm::qvv_mul_point3_no_scale(vtx1, lossy_transform_);
373 Объявляет — const rtm::scalarf vtx0_error = rtm::vector_distance3(raw_vtx0, lossy_vtx0);
374 Объявляет — const rtm::scalarf vtx1_error = rtm::vector_distance3(raw_vtx1, lossy_vtx1);
376 Возвращает rtm::scalar_max(vtx0_error, vtx1_error)
```

<a id="sym-32360"></a>

## acl::qvvf_matrix3x4f_transform_error_metric::get_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 391 · function

```
const char * acl::qvvf_matrix3x4f_transform_error_metric::get_name() const
```

AST · строки 391–391

```
391 Возвращает "qvvf_matrix3x4f_transform_error_metric"
```

<a id="sym-32361"></a>

## acl::qvvf_matrix3x4f_transform_error_metric::get_transform_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 393 · function

```
size_t acl::qvvf_matrix3x4f_transform_error_metric::get_transform_size(bool has_scale) const
```

AST · строки 393–393

```
393 Возвращает has_scale ? sizeof(rtm::matrix3x4f) : sizeof(rtm::qvvf)
```

<a id="sym-32362"></a>

## acl::qvvf_matrix3x4f_transform_error_metric::needs_conversion

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 394 · function

```
bool acl::qvvf_matrix3x4f_transform_error_metric::needs_conversion(bool has_scale) const
```

AST · строки 394–394

```
394 Возвращает has_scale
```

<a id="sym-32363"></a>

## acl::qvvf_matrix3x4f_transform_error_metric::convert_transforms

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 396 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void acl::qvvf_matrix3x4f_transform_error_metric::convert_transforms(const convert_transforms_args & args,void * out_transforms) const
```

AST · строки 396–412

```
398 Объявляет — const uint32_t* dirty_transform_indices = args.dirty_transform_indices;
399 Объявляет — const rtm::qvvf* transforms_ = args.transforms;
400 Объявляет — rtm::matrix3x4f* out_transforms_ = static_cast<rtm::matrix3x4f*>(out_transforms);
402 Объявляет — const uint32_t num_dirty_transforms = args.num_dirty_transforms;
403 Цикл — for (uint32_t dirty_transform_index = 0; dirty_transform_index < num_dirty_transforms; ++dirty_transform_index)
405   Объявляет — const uint32_t transform_index = dirty_transform_indices[dirty_transform_index];
407   Объявляет — const rtm::qvvf& transform_qvv = transforms_[transform_index];
408   Объявляет — rtm::matrix3x4f transform_mtx = rtm::matrix_from_qvv(transform_qvv);
410   Записывает в out_transforms_[transform_index] значение transform_mtx
```

<a id="sym-32364"></a>

## acl::qvvf_matrix3x4f_transform_error_metric::local_to_object_space

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 414 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void acl::qvvf_matrix3x4f_transform_error_metric::local_to_object_space(const local_to_object_space_args & args,void * out_object_transforms) const
```

AST · строки 414–435

```
416 Объявляет — const uint32_t* dirty_transform_indices = args.dirty_transform_indices;
417 Объявляет — const uint32_t* parent_transform_indices = args.parent_transform_indices;
418 Объявляет — const rtm::matrix3x4f* local_transforms_ = static_cast<const rtm::matrix3x4f*>(args.local_transforms);
419 Объявляет — rtm::matrix3x4f* out_object_transforms_ = static_cast<rtm::matrix3x4f*>(out_object_transforms);
421 Объявляет — const uint32_t num_dirty_transforms = args.num_dirty_transforms;
422 Цикл — for (uint32_t dirty_transform_index = 0; dirty_transform_index < num_dirty_transforms; ++dirty_transform_index)
424   Объявляет — const uint32_t transform_index = dirty_transform_indices[dirty_transform_index];
425   Объявляет — const uint32_t parent_transform_index = parent_transform_indices[transform_index];
427   Объявляет — rtm::matrix3x4f obj_transform;
428   Если (parent_transform_index == k_invalid_track_index)
429     Записывает в obj_transform значение local_transforms_[transform_index]
430   Иначе
431     Записывает в obj_transform значение rtm::matrix_mul(local_transforms_[transform_index], out_object_transforms_[parent_transform_index])
433   Записывает в out_object_transforms_[transform_index] значение obj_transform
```

<a id="sym-32365"></a>

## acl::qvvf_matrix3x4f_transform_error_metric::calculate_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 437 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK rtm::scalarf RTM_SIMD_CALL acl::qvvf_matrix3x4f_transform_error_metric::calculate_error(const calculate_error_args & args) const
```

AST · строки 437–460

```
439 Объявляет — const rtm::matrix3x4f& raw_transform_ = *static_cast<const rtm::matrix3x4f*>(args.transform0);
440 Объявляет — const rtm::matrix3x4f& lossy_transform_ = *static_cast<const rtm::matrix3x4f*>(args.transform1);
443 Объявляет — const rtm::vector4f vtx0 = args.shell_point_x;
444 Объявляет — const rtm::vector4f vtx1 = args.shell_point_y;
445 Объявляет — const rtm::vector4f vtx2 = args.shell_point_z;
447 Объявляет — const rtm::vector4f raw_vtx0 = rtm::matrix_mul_point3(vtx0, raw_transform_);
448 Объявляет — const rtm::vector4f raw_vtx1 = rtm::matrix_mul_point3(vtx1, raw_transform_);
449 Объявляет — const rtm::vector4f raw_vtx2 = rtm::matrix_mul_point3(vtx2, raw_transform_);
451 Объявляет — const rtm::vector4f lossy_vtx0 = rtm::matrix_mul_point3(vtx0, lossy_transform_);
452 Объявляет — const rtm::vector4f lossy_vtx1 = rtm::matrix_mul_point3(vtx1, lossy_transform_);
453 Объявляет — const rtm::vector4f lossy_vtx2 = rtm::matrix_mul_point3(vtx2, lossy_transform_);
455 Объявляет — const rtm::scalarf vtx0_error = rtm::vector_distance3(raw_vtx0, lossy_vtx0);
456 Объявляет — const rtm::scalarf vtx1_error = rtm::vector_distance3(raw_vtx1, lossy_vtx1);
457 Объявляет — const rtm::scalarf vtx2_error = rtm::vector_distance3(raw_vtx2, lossy_vtx2);
459 Возвращает rtm::scalar_max(rtm::scalar_max(vtx0_error, vtx1_error), vtx2_error)
```

<a id="sym-32366"></a>

## acl::additive_qvvf_transform_error_metric::get_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 472 · function

```
const char * acl::additive_qvvf_transform_error_metric::get_name() const
```

AST · строки 472–482

```
474 Выбор ветви — switch (additive_format)
476   Ветка default
477   Ветка additive_clip_format8::none
477     Возвращает "additive_qvvf_transform_error_metric<none>"
478   Ветка additive_clip_format8::relative
478     Возвращает "additive_qvvf_transform_error_metric<relative>"
479   Ветка additive_clip_format8::additive0
479     Возвращает "additive_qvvf_transform_error_metric<additive0>"
480   Ветка additive_clip_format8::additive1
480     Возвращает "additive_qvvf_transform_error_metric<additive1>"
```

<a id="sym-32367"></a>

## acl::additive_qvvf_transform_error_metric::apply_additive_to_base

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 484 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void acl::additive_qvvf_transform_error_metric::apply_additive_to_base(const apply_additive_to_base_args & args,void * out_transforms) const
```

AST · строки 484–502

```
486 Объявляет — const uint32_t* dirty_transform_indices = args.dirty_transform_indices;
487 Объявляет — const rtm::qvvf* local_transforms_ = static_cast<const rtm::qvvf*>(args.local_transforms);
488 Объявляет — const rtm::qvvf* base_transforms_ = static_cast<const rtm::qvvf*>(args.base_transforms);
489 Объявляет — rtm::qvvf* out_transforms_ = static_cast<rtm::qvvf*>(out_transforms);
491 Объявляет — const uint32_t num_dirty_transforms = args.num_dirty_transforms;
492 Цикл — for (uint32_t dirty_transform_index = 0; dirty_transform_index < num_dirty_transforms; ++dirty_transform_index)
494   Объявляет — const uint32_t transform_index = dirty_transform_indices[dirty_transform_index];
496   Объявляет — const rtm::qvvf& local_transform = local_transforms_[transform_index];
497   Объявляет — const rtm::qvvf& base_transform = base_transforms_[transform_index];
498   Объявляет — const rtm::qvvf transform = acl::apply_additive_to_base(additive_format, base_transform, local_transform);
500   Записывает в out_transforms_[transform_index] значение transform
```

<a id="sym-32368"></a>

## acl::additive_qvvf_transform_error_metric::apply_additive_to_base_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_error_metrics.h, строка 504 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void acl::additive_qvvf_transform_error_metric::apply_additive_to_base_no_scale(const apply_additive_to_base_args & args,void * out_transforms) const
```

AST · строки 504–522

```
506 Объявляет — const uint32_t* dirty_transform_indices = args.dirty_transform_indices;
507 Объявляет — const rtm::qvvf* local_transforms_ = static_cast<const rtm::qvvf*>(args.local_transforms);
508 Объявляет — const rtm::qvvf* base_transforms_ = static_cast<const rtm::qvvf*>(args.base_transforms);
509 Объявляет — rtm::qvvf* out_transforms_ = static_cast<rtm::qvvf*>(out_transforms);
511 Объявляет — const uint32_t num_dirty_transforms = args.num_dirty_transforms;
512 Цикл — for (uint32_t dirty_transform_index = 0; dirty_transform_index < num_dirty_transforms; ++dirty_transform_index)
514   Объявляет — const uint32_t transform_index = dirty_transform_indices[dirty_transform_index];
516   Объявляет — const rtm::qvvf& local_transform = local_transforms_[transform_index];
517   Объявляет — const rtm::qvvf& base_transform = base_transforms_[transform_index];
518   Объявляет — const rtm::qvvf transform = acl::apply_additive_to_base_no_scale(additive_format, base_transform, local_transform);
520   Записывает в out_transforms_[transform_index] значение transform
```

<a id="sym-32369"></a>

## acl::local_to_object_space

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_pose_utils.h, строка 42 · function

```
ACL_IMPL_VERSION_NAMESPACE_BEGIN void acl::local_to_object_space(const uint32_t * parent_indices,const rtm::qvvf * local_pose,uint32_t num_transforms,rtm::qvvf * out_object_pose)
```

AST · строки 42–56

```
44 Если (num_transforms == 0)
45   Завершает вызов без значения
47 Записывает в out_object_pose[0] значение local_pose[0]
49 Цикл — for (uint32_t bone_index = 1; bone_index < num_transforms; ++bone_index)
51   Объявляет — const uint32_t parent_bone_index = parent_indices[bone_index];
52   Вызывает ACL_ASSERT(parent_bone_index < num_transforms, "Invalid parent bone index: %u >= %u", parent_bone_index, num_transforms)
54   Записывает в out_object_pose[bone_index] значение rtm::qvv_normalize(rtm::qvv_mul(local_pose[bone_index], out_object_pose[parent_bone_index]))
```

<a id="sym-32370"></a>

## acl::object_to_local_space

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/compression/transform_pose_utils.h, строка 59 · function

```
void acl::object_to_local_space(const uint32_t * parent_indices,const rtm::qvvf * object_pose,uint32_t num_transforms,rtm::qvvf * out_local_pose)
```

AST · строки 59–74

```
61 Если (num_transforms == 0)
62   Завершает вызов без значения
64 Записывает в out_local_pose[0] значение object_pose[0]
66 Цикл — for (uint32_t bone_index = 1; bone_index < num_transforms; ++bone_index)
68   Объявляет — const uint32_t parent_bone_index = parent_indices[bone_index];
69   Вызывает ACL_ASSERT(parent_bone_index < num_transforms, "Invalid parent bone index: %u >= %u", parent_bone_index, num_transforms)
71   Объявляет — const rtm::qvvf inv_parent_transform = rtm::qvv_inverse(object_pose[parent_bone_index]);
72   Записывает в out_local_pose[bone_index] значение rtm::qvv_normalize(rtm::qvv_mul(inv_parent_transform, object_pose[bone_index]))
```

<a id="sym-32371"></a>

## acl::get_additive_clip_format_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/additive_utils.h, строка 72 · function

```
const char * acl::get_additive_clip_format_name(additive_clip_format8 format)
```

AST · строки 72–82

```
74 Выбор ветви — switch (format)
76   Ветка additive_clip_format8::none
76     Возвращает "none"
77   Ветка additive_clip_format8::relative
77     Возвращает "relative"
78   Ветка additive_clip_format8::additive0
78     Возвращает "additive0"
79   Ветка additive_clip_format8::additive1
79     Возвращает "additive1"
80   Ветка default
80     Возвращает "<Invalid>"
```

<a id="sym-32372"></a>

## acl::get_additive_clip_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/additive_utils.h, строка 84 · function

```
bool acl::get_additive_clip_format(const char * format,additive_clip_format8 & out_format)
```

AST · строки 84–127

```
86 Вызывает ACL_ASSERT(format != nullptr, "Format name cannot be null")
87 Если (format == nullptr)
88   Возвращает false
90 Объявляет — const char* none_format = "None";
91 Объявляет — const char* none_format_new = "none";
92 Если (std::strncmp(format, none_format, std::strlen(none_format)) == 0 || std::strncmp(format, none_format_new, std::strlen(none_format_new)) == 0)
95   Записывает в out_format значение additive_clip_format8::none
96   Возвращает true
99 Объявляет — const char* relative_format = "Relative";
100 Объявляет — const char* relative_format_new = "relative";
101 Если (std::strncmp(format, relative_format, std::strlen(relative_format)) == 0 || std::strncmp(format, relative_format_new, std::strlen(relative_format_new)) == 0)
104   Записывает в out_format значение additive_clip_format8::relative
105   Возвращает true
108 Объявляет — const char* additive0_format = "Additive0";
109 Объявляет — const char* additive0_format_new = "additive0";
110 Если (std::strncmp(format, additive0_format, std::strlen(additive0_format)) == 0 || std::strncmp(format, additive0_format_new, std::strlen(additive0_format_new)) == 0)
113   Записывает в out_format значение additive_clip_format8::additive0
114   Возвращает true
117 Объявляет — const char* additive1_format = "Additive1";
118 Объявляет — const char* additive1_format_new = "additive1";
119 Если (std::strncmp(format, additive1_format, std::strlen(additive1_format)) == 0 || std::strncmp(format, additive1_format_new, std::strlen(additive1_format_new)) == 0)
122   Записывает в out_format значение additive_clip_format8::additive1
123   Возвращает true
126 Возвращает false
```

<a id="sym-32373"></a>

## acl::transform_add0

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/additive_utils.h, строка 129 · function

```
rtm::qvvf RTM_SIMD_CALL acl::transform_add0(rtm::qvvf_arg0 base,rtm::qvvf_arg1 additive)
```

AST · строки 129–135

```
131 Объявляет — const rtm::quatf rotation = rtm::quat_mul(additive.rotation, base.rotation);
132 Объявляет — const rtm::vector4f translation = rtm::vector_add(additive.translation, base.translation);
133 Объявляет — const rtm::vector4f scale = rtm::vector_mul(additive.scale, base.scale);
134 Возвращает rtm::qvv_set(rotation, translation, scale)
```

<a id="sym-32374"></a>

## acl::transform_add1

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/additive_utils.h, строка 137 · function

```
rtm::qvvf RTM_SIMD_CALL acl::transform_add1(rtm::qvvf_arg0 base,rtm::qvvf_arg1 additive)
```

AST · строки 137–143

```
139 Объявляет — const rtm::quatf rotation = rtm::quat_mul(additive.rotation, base.rotation);
140 Объявляет — const rtm::vector4f translation = rtm::vector_add(additive.translation, base.translation);
141 Объявляет — const rtm::vector4f scale = rtm::vector_mul(rtm::vector_add(rtm::vector_set(1.0F), additive.scale), base.scale);
142 Возвращает rtm::qvv_set(rotation, translation, scale)
```

<a id="sym-32375"></a>

## acl::transform_add_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/additive_utils.h, строка 145 · function

```
rtm::qvvf RTM_SIMD_CALL acl::transform_add_no_scale(rtm::qvvf_arg0 base,rtm::qvvf_arg1 additive)
```

AST · строки 145–150

```
147 Объявляет — const rtm::quatf rotation = rtm::quat_mul(additive.rotation, base.rotation);
148 Объявляет — const rtm::vector4f translation = rtm::vector_add(additive.translation, base.translation);
149 Возвращает rtm::qvv_set(rotation, translation, rtm::vector_set(1.0F))
```

<a id="sym-32376"></a>

## acl::apply_additive_to_base

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/additive_utils.h, строка 152 · function

```
rtm::qvvf RTM_SIMD_CALL acl::apply_additive_to_base(additive_clip_format8 additive_format,rtm::qvvf_arg0 base,rtm::qvvf_arg1 additive)
```

AST · строки 152–162

```
154 Выбор ветви — switch (additive_format)
156   Ветка default
157   Ветка additive_clip_format8::none
157     Возвращает additive
158   Ветка additive_clip_format8::relative
158     Возвращает rtm::qvv_mul(additive, base)
159   Ветка additive_clip_format8::additive0
159     Возвращает transform_add0(base, additive)
160   Ветка additive_clip_format8::additive1
160     Возвращает transform_add1(base, additive)
```

<a id="sym-32377"></a>

## acl::apply_additive_to_base_no_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/additive_utils.h, строка 164 · function

```
rtm::qvvf RTM_SIMD_CALL acl::apply_additive_to_base_no_scale(additive_clip_format8 additive_format,rtm::qvvf_arg0 base,rtm::qvvf_arg1 additive)
```

AST · строки 164–174

```
166 Выбор ветви — switch (additive_format)
168   Ветка default
169   Ветка additive_clip_format8::none
169     Возвращает additive
170   Ветка additive_clip_format8::relative
170     Возвращает rtm::qvv_mul_no_scale(additive, base)
171   Ветка additive_clip_format8::additive0
171     Возвращает transform_add_no_scale(base, additive)
172   Ветка additive_clip_format8::additive1
172     Возвращает transform_add_no_scale(base, additive)
```

<a id="sym-32378"></a>

## acl::convert_to_relative

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/additive_utils.h, строка 176 · function

```
rtm::qvvf RTM_SIMD_CALL acl::convert_to_relative(rtm::qvvf_arg0 base,rtm::qvvf_arg1 transform)
```

AST · строки 176–179

```
178 Возвращает rtm::qvv_mul(transform, rtm::qvv_inverse(base))
```

<a id="sym-32379"></a>

## acl::convert_to_additive0

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/additive_utils.h, строка 181 · function

```
rtm::qvvf RTM_SIMD_CALL acl::convert_to_additive0(rtm::qvvf_arg0 base,rtm::qvvf_arg1 transform)
```

AST · строки 181–187

```
183 Объявляет — const rtm::quatf rotation = rtm::quat_mul(transform.rotation, rtm::quat_conjugate(base.rotation));
184 Объявляет — const rtm::vector4f translation = rtm::vector_sub(transform.translation, base.translation);
185 Объявляет — const rtm::vector4f scale = rtm::vector_div(transform.scale, base.scale);
186 Возвращает rtm::qvv_set(rotation, translation, scale)
```

<a id="sym-32380"></a>

## acl::convert_to_additive1

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/additive_utils.h, строка 189 · function

```
rtm::qvvf RTM_SIMD_CALL acl::convert_to_additive1(rtm::qvvf_arg0 base,rtm::qvvf_arg1 transform)
```

AST · строки 189–195

```
191 Объявляет — const rtm::quatf rotation = rtm::quat_mul(transform.rotation, rtm::quat_conjugate(base.rotation));
192 Объявляет — const rtm::vector4f translation = rtm::vector_sub(transform.translation, base.translation);
193 Объявляет — const rtm::vector4f scale = rtm::vector_sub(rtm::vector_mul(transform.scale, rtm::vector_reciprocal(base.scale)), rtm::vector_set(1.0F));
194 Возвращает rtm::qvv_set(rotation, translation, scale)
```

<a id="sym-32381"></a>

## acl::is_valid_algorithm_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/algorithm_types.h, строка 59 · function

```
bool acl::is_valid_algorithm_type(algorithm_type8 type)
```

AST · строки 59–70

```
61 Выбор ветви — switch (type)
63   Ветка algorithm_type8::uniformly_sampled
66     Возвращает true
67   Ветка default
68     Возвращает false
```

<a id="sym-32382"></a>

## acl::get_algorithm_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/algorithm_types.h, строка 75 · function

```
const char * acl::get_algorithm_name(algorithm_type8 type)
```

AST · строки 75–84

```
77 Выбор ветви — switch (type)
79   Ветка algorithm_type8::uniformly_sampled
79     Возвращает "uniformly_sampled"
82   Ветка default
82     Возвращает "<Invalid>"
```

<a id="sym-32383"></a>

## acl::get_algorithm_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/algorithm_types.h, строка 91 · function

```
bool acl::get_algorithm_type(const char * type,algorithm_type8 & out_type)
```

AST · строки 91–107

```
93 Вызывает ACL_ASSERT(type != nullptr, "Algorithm type name cannot be null")
94 Если (type == nullptr)
95   Возвращает false
97 Объявляет — const char* uniformly_sampled_name = "UniformlySampled";
98 Объявляет — const char* uniformly_sampled_name_new = "uniformly_sampled";
99 Если (std::strncmp(type, uniformly_sampled_name, std::strlen(uniformly_sampled_name)) == 0 || std::strncmp(type, uniformly_sampled_name_new, std::strlen(uniformly_sampled_name_new)) == 0)
102   Записывает в out_type значение algorithm_type8::uniformly_sampled
103   Возвращает true
106 Возвращает false
```

<a id="sym-32384"></a>

## acl::ansi_allocator::ansi_allocator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ansi_allocator.h, строка 81 · function

```
acl::ansi_allocator::ansi_allocator()
```

Границы Ctags · строки 81–89

```
89 Пустое тело функции.
```

<a id="sym-32385"></a>

## acl::ansi_allocator::~ansi_allocator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ansi_allocator.h, строка 91 · function

```
acl::ansi_allocator::~ansi_allocator()
```

AST · строки 91–106

```
93 Ветка препроцессора — #if defined(ACL_ALLOCATOR_TRACK_ALL_ALLOCATIONS)
94   Если (!m_debug_allocations.empty())
96     Перебор — for (const auto& pair : m_debug_allocations)
98       Вызывает printf("Live allocation at the allocator destruction: 0x%p (%zu)\n", pair.second.ptr, pair.second.size)
103 Ветка препроцессора — #if defined(ACL_ALLOCATOR_TRACK_NUM_ALLOCATIONS)
104   Вызывает ACL_ASSERT(m_allocation_count == 0, "The number of allocations and deallocations does not match")
```

<a id="sym-32386"></a>

## acl::ansi_allocator::ansi_allocator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ansi_allocator.h, строка 108 · prototype

```
acl::ansi_allocator::ansi_allocator(const ansi_allocator &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32387"></a>

## acl::ansi_allocator::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ansi_allocator.h, строка 109 · prototype

```
ansi_allocator & acl::ansi_allocator::operator =(const ansi_allocator &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32388"></a>

## acl::ansi_allocator::allocate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ansi_allocator.h, строка 111 · function

```
void * acl::ansi_allocator::allocate(size_t size,size_t alignment=k_default_alignment)
```

AST · строки 111–166

```
118 Вызывает ACL_ASSERT(is_power_of_two(alignment), "The alignment must be power of two.")
124 Объявляет — size_t aligned_size = align_to(size, alignment);
125 Ветка препроцессора — #if defined(ACL_ALLOCATOR_TRACK_NUM_ALLOCATIONS)
126   Вызывает m_allocation_count.fetch_add(1, std::memory_order_relaxed)
129 Объявляет — void* ptr;
131 Ветка препроцессора — #if defined(_WIN32)
132   Записывает в ptr значение _aligned_malloc(aligned_size, alignment)
133   Ветка препроцессора — #elif defined(__APPLE__) || defined(__EMSCRIPTEN__)
134     Записывает в ptr значение nullptr
135     Вызывает posix_memalign(&ptr, std::max<size_t>(alignment, sizeof(void*)), aligned_size)
136     Ветка препроцессора — #elif defined(__ANDROID__)
138       Операция — (void)aligned_size
139       Записывает в alignment значение std::max<size_t>(std::max<size_t>(alignment, sizeof(void*)), sizeof(size_t))
140       Объявляет — const size_t padded_size = size + alignment + sizeof(size_t);
141       Записывает в ptr значение malloc(padded_size)
142       Если (ptr != nullptr)
144         Объявляет — const void* allocated_ptr = ptr;
145         Записывает в ptr значение align_to(add_offset_to_ptr<void>(ptr, sizeof(size_t)), alignment)
147         Объявляет — const size_t padding_size = safe_static_cast<size_t>(acl_impl::bit_cast<uintptr_t>(ptr) - acl_impl::bit_cast<uintptr_t>(allocated_ptr));
148         Объявляет — size_t* padding_size_ptr = add_offset_to_ptr<size_t>(ptr, -sizeof(size_t));
149         Записывает в *padding_size_ptr значение padding_size
151       Ветка препроцессора — #else
152         Записывает в ptr значение aligned_alloc(alignment, aligned_size)
155 Ветка препроцессора — #if defined(ACL_ALLOCATOR_SANITIZE_ALLOCATIONS)
156   Если (ptr != nullptr)
157     Вызывает std::memset(ptr, 0xCD, size)
160 Ветка препроцессора — #if defined(ACL_ALLOCATOR_TRACK_ALL_ALLOCATIONS)
161   Если (ptr != nullptr)
162     Вызывает m_debug_allocations.insert({ {ptr, AllocationEntry{ptr, size}} })
165 Возвращает ptr
```

<a id="sym-32389"></a>

## acl::ansi_allocator::deallocate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ansi_allocator.h, строка 168 · function

```
void acl::ansi_allocator::deallocate(void * ptr,size_t size)
```

AST · строки 168–200

```
170 Если (ptr == nullptr)
171   Завершает вызов без значения
173 Ветка препроцессора — #if defined(ACL_ALLOCATOR_SANITIZE_ALLOCATIONS)
174   Вызывает std::memset(ptr, 0xFE, size)
175   Ветка препроцессора — #else
176     Операция — (void)size
179 Ветка препроцессора — #if defined(ACL_ALLOCATOR_TRACK_ALL_ALLOCATIONS)
180   Объявляет — const auto it = m_debug_allocations.find(ptr);
181   Вызывает ACL_ASSERT(it != m_debug_allocations.end(), "Attempting to deallocate a pointer that isn't allocated")
182   Вызывает ACL_ASSERT(it->second.size == size, "Allocation and deallocation size do not match")
183   Вызывает m_debug_allocations.erase(ptr)
186 Ветка препроцессора — #if defined(ACL_ALLOCATOR_TRACK_NUM_ALLOCATIONS)
187   Объявляет — const int32_t old_value = m_allocation_count.fetch_sub(1, std::memory_order_relaxed);
188   Вызывает ACL_ASSERT(old_value > 0, "The number of allocations and deallocations does not match")
191 Ветка препроцессора — #if defined(_WIN32)
192   Вызывает _aligned_free(ptr)
193   Ветка препроцессора — #elif defined(__ANDROID__)
194     Объявляет — const size_t* padding_size_ptr = add_offset_to_ptr<size_t>(ptr, -sizeof(size_t));
195     Объявляет — void* allocated_ptr = add_offset_to_ptr<void>(ptr, -*padding_size_ptr);
196     Вызывает free(allocated_ptr)
197     Ветка препроцессора — #else
198       Вызывает free(ptr)
```

<a id="sym-32390"></a>

## acl::ansi_allocator::get_allocation_count

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ansi_allocator.h, строка 203 · function

```
int32_t acl::ansi_allocator::get_allocation_count() const
```

Возвращает результат m_allocation_count.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает m_allocation_count.load(std::memory_order_relaxed)
```

<a id="sym-32391"></a>

## acl::count_set_bits

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bit_manip_utils.h, строка 86 · function

```
ACL_IMPL_VERSION_NAMESPACE_BEGIN uint64_t acl::count_set_bits(uint64_t value)
```

AST · строки 86–97

```
88 Ветка препроцессора — #if defined(ACL_USE_POPCOUNT)
89   Возвращает _mm_popcnt_u64(value)
90   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
91     Возвращает vget_lane_u64(vpaddl_u32(vpaddl_u16(vpaddl_u8(vcnt_u8(vcreate_u8(value))))), 0)
92     Ветка препроцессора — #else
93       Записывает в value значение value - ((value >> 1) & 0x5555555555555555ULL)
94       Записывает в value значение (value & 0x3333333333333333ULL) + ((value >> 2) & 0x3333333333333333ULL)
95       Возвращает (((value + (value >> 4)) & 0x0F0F0F0F0F0F0F0FULL) * 0x0101010101010101ULL) >> 56
```

<a id="sym-32392"></a>

## acl::count_set_bits

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bit_manip_utils.h, строка 101 · function

```
uint32_t acl::count_set_bits(uint32_t value)
```

AST · строки 101–112

```
103 Ветка препроцессора — #if defined(ACL_USE_POPCOUNT)
104   Возвращает _mm_popcnt_u32(value)
105   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
106     Возвращает static_cast<uint32_t>(vget_lane_u32(vpaddl_u16(vpaddl_u8(vcnt_u8(vcreate_u8(value)))), 0))
107     Ветка препроцессора — #else
108       Записывает в value значение value - ((value >> 1) & 0x55555555U)
109       Записывает в value значение (value & 0x33333333U) + ((value >> 2) & 0x33333333U)
110       Возвращает (((value + (value >> 4)) & 0x0F0F0F0FU) * 0x01010101U) >> 24
```

<a id="sym-32393"></a>

## acl::count_set_bits

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bit_manip_utils.h, строка 116 · function

```
uint16_t acl::count_set_bits(uint16_t value)
```

AST · строки 116–125

```
118 Ветка препроцессора — #if defined(ACL_USE_POPCOUNT)
119   Возвращает static_cast<uint16_t>(_mm_popcnt_u32(value))
120   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
121     Возвращает static_cast<uint16_t>(vget_lane_u16(vpaddl_u8(vcnt_u8(vcreate_u8(value))), 0))
122     Ветка препроцессора — #else
123       Возвращает static_cast<uint16_t>(count_set_bits(static_cast<uint32_t>(value)))
```

<a id="sym-32394"></a>

## acl::count_set_bits

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bit_manip_utils.h, строка 129 · function

```
uint8_t acl::count_set_bits(uint8_t value)
```

AST · строки 129–138

```
131 Ветка препроцессора — #if defined(ACL_USE_POPCOUNT)
132   Возвращает static_cast<uint8_t>(_mm_popcnt_u32(value))
133   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
134     Возвращает static_cast<uint8_t>(vget_lane_u8(vcnt_u8(vcreate_u8(value)), 0))
135     Ветка препроцессора — #else
136       Возвращает static_cast<uint8_t>(count_set_bits(static_cast<uint32_t>(value)))
```

<a id="sym-32395"></a>

## acl::count_leading_zeros

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bit_manip_utils.h, строка 142 · function

```
uint32_t acl::count_leading_zeros(uint32_t value)
```

AST · строки 142–159

```
144 Ветка препроцессора — #if defined(ACL_USE_POPCOUNT)
145   Возвращает _lzcnt_u32(value)
146   Ветка препроцессора — #elif defined(RTM_COMPILER_MSVC)
147     Объявляет — unsigned long first_set_bit_index;
148     Возвращает _BitScanReverse(&first_set_bit_index, value) ? (31 - first_set_bit_index) : 32
149     Ветка препроцессора — #elif defined(RTM_COMPILER_GCC) || defined(RTM_COMPILER_CLANG)
150       Возвращает value != 0 ? __builtin_clz(value) : 32
151       Ветка препроцессора — #else
152         Записывает в value значение value | (value >> 1)
153         Записывает в value значение value | (value >> 2)
154         Записывает в value значение value | (value >> 4)
155         Записывает в value значение value | (value >> 8)
156         Записывает в value значение value | (value >> 16)
157         Возвращает count_set_bits(~value)
```

<a id="sym-32396"></a>

## acl::count_trailing_zeros

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bit_manip_utils.h, строка 163 · function

```
uint32_t acl::count_trailing_zeros(uint32_t value)
```

AST · строки 163–175

```
165 Ветка препроцессора — #if defined(ACL_BMI_INTRINSICS)
166   Возвращает _tzcnt_u32(value)
167   Ветка препроцессора — #elif defined(RTM_COMPILER_MSVC)
168     Объявляет — unsigned long first_set_bit_index;
169     Возвращает _BitScanForward(&first_set_bit_index, value) ? first_set_bit_index : 32
170     Ветка препроцессора — #elif defined(RTM_COMPILER_GCC) || defined(RTM_COMPILER_CLANG)
171       Возвращает value != 0 ? __builtin_ctz(value) : 32
172       Ветка препроцессора — #else
173         Возвращает value != 0 ? (31 - count_leading_zeros(value & -value)) : 32
```

<a id="sym-32397"></a>

## acl::rotate_bits_left

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bit_manip_utils.h, строка 179 · function

```
uint32_t acl::rotate_bits_left(uint32_t value,int32_t num_bits)
```

AST · строки 179–186

```
181 Вызывает ACL_ASSERT(num_bits >= 0, "Attempting to rotate by negative bits")
182 Вызывает ACL_ASSERT(num_bits < 32, "Attempting to rotate by too many bits")
183 Объявляет — const uint32_t mask = 32 - 1;
184 Обновляет num_bits операцией &= с mask
185 Возвращает (value << num_bits) | (value >> ((-num_bits) & mask))
```

<a id="sym-32398"></a>

## acl::and_not

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bit_manip_utils.h, строка 190 · function

```
uint32_t acl::and_not(uint32_t not_value,uint32_t and_value)
```

AST · строки 190–202

```
192 Ветка препроцессора — #if defined(ACL_BMI_INTRINSICS)
194   Ветка препроцессора — #if defined(RTM_COMPILER_GCC) && !defined(_andn_u32)
195     Возвращает __andn_u32(not_value, and_value)
196     Ветка препроцессора — #else
197       Возвращает _andn_u32(not_value, and_value)
199   Ветка препроцессора — #else
200     Возвращает ~not_value & and_value
```

<a id="sym-32399"></a>

## acl::bitset_description::bitset_description

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 50 · function

```
acl::bitset_description::bitset_description()
```

AST · строки 50–50

```
50 Инициализирует — : m_size(0)
50 Пустое тело функции.
```

<a id="sym-32400"></a>

## acl::bitset_description::make_from_num_bits

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 55 · function

```
bitset_description acl::bitset_description::make_from_num_bits()
```

AST · строки 55–59

```
57 Операция — static_assert(num_bits <= (std::numeric_limits<uint32_t>::max)() - 31, "Number of bits exceeds the maximum number allowed");
58 Возвращает bitset_description((uint32_t(num_bits) + 32 - 1) / 32)
```

<a id="sym-32401"></a>

## acl::bitset_description::make_from_num_bits

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 63 · function

```
bitset_description acl::bitset_description::make_from_num_bits(uint32_t num_bits)
```

AST · строки 63–67

```
65 Вызывает ACL_ASSERT(num_bits <= (std::numeric_limits<uint32_t>::max)() - 31, "Number of bits exceeds the maximum number allowed")
66 Возвращает bitset_description((num_bits + 32 - 1) / 32)
```

<a id="sym-32402"></a>

## acl::bitset_description::get_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 72 · function

```
uint32_t acl::bitset_description::get_size() const
```

AST · строки 72–72

```
72 Возвращает m_size
```

<a id="sym-32403"></a>

## acl::bitset_description::get_num_bits

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 76 · function

```
uint32_t acl::bitset_description::get_num_bits() const
```

AST · строки 76–76

```
76 Возвращает m_size * 32
```

<a id="sym-32404"></a>

## acl::bitset_description::get_num_bytes

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 80 · function

```
uint32_t acl::bitset_description::get_num_bytes() const
```

AST · строки 80–80

```
80 Возвращает m_size * sizeof(uint32_t)
```

<a id="sym-32405"></a>

## acl::bitset_description::is_bit_index_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 84 · function

```
bool acl::bitset_description::is_bit_index_valid(uint32_t index) const
```

AST · строки 84–84

```
84 Возвращает index < get_num_bits()
```

<a id="sym-32406"></a>

## acl::bitset_description::bitset_description

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 89 · function

```
acl::bitset_description::bitset_description(uint32_t size)
```

AST · строки 89–89

```
89 Инициализирует — : m_size(size)
89 Пустое тело функции.
```

<a id="sym-32407"></a>

## acl::bitset_index_ref::bitset_index_ref

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 103 · function

```
acl::bitset_index_ref::bitset_index_ref()
```

AST · строки 103–107

```
104 Инициализирует — : desc() , offset(0) , mask(0)
107 Пустое тело функции.
```

<a id="sym-32408"></a>

## acl::bitset_index_ref::bitset_index_ref

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 109 · function

```
acl::bitset_index_ref::bitset_index_ref(bitset_description desc_,uint32_t bit_index)
```

AST · строки 109–115

```
110 Инициализирует — : desc(desc_) , offset(bit_index / 32) , mask(1U << (31 - (bit_index % 32)))
114 Вызывает ACL_ASSERT(desc_.is_bit_index_valid(bit_index), "Invalid bit index: %d", bit_index)
```

<a id="sym-32409"></a>

## acl::bitset_reset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 124 · function

```
void acl::bitset_reset(uint32_t * bitset,bitset_description desc,bool value)
```

AST · строки 124–131

```
126 Объявляет — const uint32_t mask = value ? 0xFFFFFFFF : 0x00000000;
127 Объявляет — const uint32_t size = desc.get_size();
129 Цикл — for (uint32_t offset = 0; offset < size; ++offset)
130   Записывает в bitset[offset] значение mask
```

<a id="sym-32410"></a>

## acl::bitset_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 135 · function

```
void acl::bitset_set(uint32_t * bitset,bitset_description desc,uint32_t bit_index,bool value)
```

AST · строки 135–147

```
137 Вызывает ACL_ASSERT(desc.is_bit_index_valid(bit_index), "Invalid bit index: %d", bit_index)
138 Операция — (void)desc
140 Объявляет — const uint32_t offset = bit_index / 32;
141 Объявляет — const uint32_t mask = 1U << (31 - (bit_index % 32));
143 Если (value)
144   Обновляет bitset[offset] операцией |= с mask
145 Иначе
146   Обновляет bitset[offset] операцией &= с ~mask
```

<a id="sym-32411"></a>

## acl::bitset_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 151 · function

```
void acl::bitset_set(uint32_t * bitset,const bitset_index_ref & ref,bool value)
```

AST · строки 151–157

```
153 Если (value)
154   Обновляет bitset[ref.offset] операцией |= с ref.mask
155 Иначе
156   Обновляет bitset[ref.offset] операцией &= с ~ref.mask
```

<a id="sym-32412"></a>

## acl::bitset_set_range

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 161 · function

```
void acl::bitset_set_range(uint32_t * bitset,bitset_description desc,uint32_t start_bit_index,uint32_t num_bits,bool value)
```

AST · строки 161–169

```
163 Вызывает ACL_ASSERT(desc.is_bit_index_valid(start_bit_index), "Invalid start bit index: %d", start_bit_index)
164 Вызывает ACL_ASSERT(start_bit_index + num_bits <= desc.get_num_bits(), "Invalid num bits: %d > %d", start_bit_index + num_bits, desc.get_num_bits())
166 Объявляет — const uint32_t end_bit_offset = start_bit_index + num_bits;
167 Цикл — for (uint32_t offset = start_bit_index; offset < end_bit_offset; ++offset)
168   Вызывает bitset_set(bitset, desc, offset, value)
```

<a id="sym-32413"></a>

## acl::bitset_test

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 173 · function

```
bool acl::bitset_test(const uint32_t * bitset,bitset_description desc,uint32_t bit_index)
```

AST · строки 173–182

```
175 Вызывает ACL_ASSERT(desc.is_bit_index_valid(bit_index), "Invalid bit index: %d", bit_index)
176 Операция — (void)desc
178 Объявляет — const uint32_t offset = bit_index / 32;
179 Объявляет — const uint32_t mask = 1U << (31 - (bit_index % 32));
181 Возвращает (bitset[offset] & mask) != 0
```

<a id="sym-32414"></a>

## acl::bitset_test

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 186 · function

```
bool acl::bitset_test(const uint32_t * bitset,const bitset_index_ref & ref)
```

AST · строки 186–189

```
188 Возвращает (bitset[ref.offset] & ref.mask) != 0
```

<a id="sym-32415"></a>

## acl::bitset_count_set_bits

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 193 · function

```
uint32_t acl::bitset_count_set_bits(const uint32_t * bitset,bitset_description desc)
```

AST · строки 193–204

```
195 Объявляет — const uint32_t size = desc.get_size();
199 Объявляет — uint32_t num_set_bits = 0;
200 Цикл — for (uint32_t offset = 0; offset < size; ++offset)
201   Обновляет num_set_bits операцией += с count_set_bits(bitset[offset])
203 Возвращает num_set_bits
```

<a id="sym-32416"></a>

## acl::bitset_and_not

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/bitset.h, строка 210 · function

```
void acl::bitset_and_not(uint32_t * bitset_result,const uint32_t * bitset_not_value,const uint32_t * bitset_and_value,bitset_description desc)
```

AST · строки 210–216

```
212 Объявляет — const uint32_t size = desc.get_size();
214 Цикл — for (uint32_t offset = 0; offset < size; ++offset)
215   Записывает в bitset_result[offset] значение and_not(bitset_not_value[offset], bitset_and_value[offset])
```

<a id="sym-32417"></a>

## acl::compressed_database::get_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 58 · function

```
uint32_t acl::compressed_database::get_size() const
```

AST · строки 58–58

```
58 Возвращает m_buffer_header.size
```

<a id="sym-32418"></a>

## acl::compressed_database::get_total_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 63 · prototype

```
uint32_t acl::compressed_database::get_total_size() const
```

Комментарий исходника

```

Returns the total size in bytes of the compressed database.
Includes non-inline bulk data.
```

<a id="sym-32419"></a>

## acl::compressed_database::get_bulk_data_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 67 · prototype

```
uint32_t acl::compressed_database::get_bulk_data_size(quality_tier tier) const
```

Комментарий исходника

```

Returns the size in bytes of the bulk data for the specified tier (medium or low).
```

<a id="sym-32420"></a>

## acl::compressed_database::has_bulk_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 71 · prototype

```
bool acl::compressed_database::has_bulk_data(quality_tier tier) const
```

Комментарий исходника

```

Returns whether or not the specified quality tier contains bulk data.
```

<a id="sym-32421"></a>

## acl::compressed_database::get_hash

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 76 · function

```
uint32_t acl::compressed_database::get_hash() const
```

AST · строки 76–76

```
76 Возвращает m_buffer_header.hash
```

<a id="sym-32422"></a>

## acl::compressed_database::get_bulk_data_hash

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 81 · prototype

```
uint32_t acl::compressed_database::get_bulk_data_hash(quality_tier tier) const
```

Комментарий исходника

```

Returns the hash of the bulk data for the specified tier (medium or low).
This is only used for sanity checking in case of memory corruption.
```

<a id="sym-32423"></a>

## acl::compressed_database::get_tag

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 86 · prototype

```
buffer_tag32 acl::compressed_database::get_tag() const
```

Комментарий исходника

```

Returns the binary tag for the compressed database.
This uniquely identifies the buffer as a proper 'compressed_database' object.
```

<a id="sym-32424"></a>

## acl::compressed_database::get_version

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 90 · prototype

```
compressed_tracks_version16 acl::compressed_database::get_version() const
```

Комментарий исходника

```

Returns the binary format version.
```

<a id="sym-32425"></a>

## acl::compressed_database::get_num_chunks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 94 · prototype

```
uint32_t acl::compressed_database::get_num_chunks(quality_tier tier) const
```

Комментарий исходника

```

Returns the number of chunks contained in this database for the specified tier (medium or low).
```

<a id="sym-32426"></a>

## acl::compressed_database::get_max_chunk_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 98 · prototype

```
uint32_t acl::compressed_database::get_max_chunk_size() const
```

Комментарий исходника

```

Returns the maximum size in bytes of each chunk.
```

<a id="sym-32427"></a>

## acl::compressed_database::get_num_clips

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 102 · prototype

```
uint32_t acl::compressed_database::get_num_clips() const
```

Комментарий исходника

```

Returns the number of clips contained in this database.
```

<a id="sym-32428"></a>

## acl::compressed_database::get_num_segments

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 106 · prototype

```
uint32_t acl::compressed_database::get_num_segments() const
```

Комментарий исходника

```

Returns the number of segments contained in this database (for all clips).
```

<a id="sym-32429"></a>

## acl::compressed_database::is_bulk_data_inline

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 110 · prototype

```
bool acl::compressed_database::is_bulk_data_inline() const
```

Комментарий исходника

```

Returns whether or not the bulk data is stored inline in this compressed database.
```

<a id="sym-32430"></a>

## acl::compressed_database::get_bulk_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 114 · prototype

```
const uint8_t * acl::compressed_database::get_bulk_data(quality_tier tier) const
```

Комментарий исходника

```

Returns a pointer to the bulk data for the specified tier (medium or low) when it is inline, nullptr otherwise.
```

<a id="sym-32431"></a>

## acl::compressed_database::contains

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 118 · prototype

```
bool acl::compressed_database::contains(const compressed_tracks & tracks) const
```

Комментарий исходника

```

Returns true if the compressed database contains the provided compressed tracks instance.
```

<a id="sym-32432"></a>

## acl::compressed_database::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 126 · prototype

```
error_result acl::compressed_database::is_valid(bool check_hash) const
```

Комментарий исходника

```

Returns true if the compressed database is valid and usable.
This mainly validates some invariants as well as ensuring that the
memory has not been corrupted.

check_hash: If true, the compressed tracks hash will also be compared.
```

<a id="sym-32433"></a>

## acl::compressed_database::compressed_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 131 · prototype

```
acl::compressed_database::compressed_database()
```

Явное объявление · строки 131–131

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32434"></a>

## acl::compressed_database::compressed_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 132 · prototype

```
acl::compressed_database::compressed_database(const compressed_database &)
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32435"></a>

## acl::compressed_database::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 133 · prototype

```
compressed_database * acl::compressed_database::operator =(const compressed_database &)
```

Явное объявление · строки 133–133

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32436"></a>

## acl::compressed_database::~compressed_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 140 · prototype

```
acl::compressed_database::~compressed_database()
```

Явное объявление · строки 140–140

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32437"></a>

## acl::make_compressed_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 167 · prototype

```
const compressed_database * acl::make_compressed_database(const void * buffer,error_result * out_error_result=nullptr)
```

Комментарий исходника

```

Create a compressed_database instance in place from a raw memory buffer.
If the buffer does not contain a valid compressed_database instance, nullptr is returned
along with an optional error result.
```

<a id="sym-32438"></a>

## acl::make_compressed_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_database.h, строка 168 · prototype

```
compressed_database * acl::make_compressed_database(void * buffer,error_result * out_error_result=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-32439"></a>

## acl::compressed_tracks::get_algorithm_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 58 · prototype

```
algorithm_type8 acl::compressed_tracks::get_algorithm_type() const
```

Комментарий исходника

```

Returns the algorithm type used to compress the tracks.
```

<a id="sym-32440"></a>

## acl::compressed_tracks::get_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 63 · function

```
uint32_t acl::compressed_tracks::get_size() const
```

AST · строки 63–63

```
63 Возвращает m_buffer_header.size
```

<a id="sym-32441"></a>

## acl::compressed_tracks::get_hash

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 68 · function

```
uint32_t acl::compressed_tracks::get_hash() const
```

AST · строки 68–68

```
68 Возвращает m_buffer_header.hash
```

<a id="sym-32442"></a>

## acl::compressed_tracks::get_tag

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 73 · prototype

```
buffer_tag32 acl::compressed_tracks::get_tag() const
```

Комментарий исходника

```

Returns the binary tag for the compressed tracks.
This uniquely identifies the buffer as a proper 'compressed_tracks' object.
```

<a id="sym-32443"></a>

## acl::compressed_tracks::get_version

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 77 · prototype

```
compressed_tracks_version16 acl::compressed_tracks::get_version() const
```

Комментарий исходника

```

Returns the binary format version.
```

<a id="sym-32444"></a>

## acl::compressed_tracks::get_num_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 81 · prototype

```
uint32_t acl::compressed_tracks::get_num_tracks() const
```

Комментарий исходника

```

Returns the number of tracks contained.
```

<a id="sym-32445"></a>

## acl::compressed_tracks::get_num_samples_per_track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 88 · prototype

```
uint32_t acl::compressed_tracks::get_num_samples_per_track() const
```

Комментарий исходника

```

Returns the number of samples each track contains.
This does not account for the repeating first sample when the wrap
looping policy is used.
See `sample_looping_policy` for details.
```

<a id="sym-32446"></a>

## acl::compressed_tracks::get_track_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 92 · prototype

```
track_type8 acl::compressed_tracks::get_track_type() const
```

Комментарий исходника

```

Returns the type of the compressed tracks.
```

<a id="sym-32447"></a>

## acl::compressed_tracks::get_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 102 · prototype

```
float acl::compressed_tracks::get_duration(sample_looping_policy looping_policy=sample_looping_policy::as_compressed) const
```

Комментарий исходника

```

Returns the duration of each track.
Note that when wrap policy is used, an extra repeating
first sample is artificially inserted at the end of the clip.
This artificial sample maps to the first sample, it only lives once in memory.
This allows us to interpolate from the last sample back to the first
sample when looping and wrapping during playback.
See `sample_looping_policy` for details.
```

<a id="sym-32448"></a>

## acl::compressed_tracks::get_finite_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 112 · prototype

```
float acl::compressed_tracks::get_finite_duration(sample_looping_policy looping_policy=sample_looping_policy::as_compressed) const
```

Комментарий исходника

```

Returns the finite duration of each track.
Note that when wrap policy is used, an extra repeating
first sample is artificially inserted at the end of the clip.
This artificial sample maps to the first sample, it only lives once in memory.
This allows us to interpolate from the last sample back to the first
sample when looping and wrapping during playback.
See `sample_looping_policy` for details.
```

<a id="sym-32449"></a>

## acl::compressed_tracks::get_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 116 · prototype

```
float acl::compressed_tracks::get_sample_rate() const
```

Комментарий исходника

```

Returns the sample rate used by each track.
```

<a id="sym-32450"></a>

## acl::compressed_tracks::has_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 121 · prototype

```
bool acl::compressed_tracks::has_database() const
```

Комментарий исходника

```

Returns whether or not this clip is split into a compressed database instance.
Only supported with qvv transform tracks.
```

<a id="sym-32451"></a>

## acl::compressed_tracks::has_trivial_default_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 127 · prototype

```
bool acl::compressed_tracks::has_trivial_default_values() const
```

Комментарий исходника

```

Returns whether or not every sub-track's default value is trivial (aka the identity).
Non-trivial default values indicate that extra data beyond the clip will be needed at decompression (e.g. bind pose)
Only supported with qvv transform tracks.
```

<a id="sym-32452"></a>

## acl::compressed_tracks::has_stripped_keyframes

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 132 · prototype

```
bool acl::compressed_tracks::has_stripped_keyframes() const
```

Комментарий исходника

```

Returns whether or not this clip has had keyframes stripped.
Only supported with qvv transform tracks.
```

<a id="sym-32453"></a>

## acl::compressed_tracks::get_default_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 138 · prototype

```
int32_t acl::compressed_tracks::get_default_scale() const
```

Комментарий исходника

```

Returns the default scale value used during compression.
Depending on the additive type, this value will either be 0 or 1.
Only supported with qvv transform tracks.
```

<a id="sym-32454"></a>

## acl::compressed_tracks::get_looping_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 142 · prototype

```
sample_looping_policy acl::compressed_tracks::get_looping_policy() const
```

Комментарий исходника

```

Returns the looping policy used during compression.
```

<a id="sym-32455"></a>

## acl::compressed_tracks::get_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 146 · prototype

```
const char * acl::compressed_tracks::get_name() const
```

Комментарий исходника

```

Returns the track list name if metadata is present, nullptr otherwise.
```

<a id="sym-32456"></a>

## acl::compressed_tracks::get_track_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 150 · prototype

```
const char * acl::compressed_tracks::get_track_name(uint32_t track_index) const
```

Комментарий исходника

```

Returns the track name for the specified track index if metadata is present, k_invalid_track_index otherwise.
```

<a id="sym-32457"></a>

## acl::compressed_tracks::get_parent_track_index

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 155 · prototype

```
uint32_t acl::compressed_tracks::get_parent_track_index(uint32_t track_index) const
```

Комментарий исходника

```

Returns the parent track index for the specified track index if metadata is present, nullptr otherwise.
Only supported with qvv transform tracks.
```

<a id="sym-32458"></a>

## acl::compressed_tracks::get_track_description

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 160 · prototype

```
bool acl::compressed_tracks::get_track_description(uint32_t track_index,track_desc_scalarf & out_description) const
```

Комментарий исходника

```

Returns the track description for the specified track index if metadata is present.
Returns true on success, false otherwise.
```

<a id="sym-32459"></a>

## acl::compressed_tracks::get_track_description

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 161 · prototype

```
bool acl::compressed_tracks::get_track_description(uint32_t track_index,track_desc_transformf & out_description) const
```

Реализация для этой записи пока не установлена.

<a id="sym-32460"></a>

## acl::compressed_tracks::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 169 · prototype

```
error_result acl::compressed_tracks::is_valid(bool check_hash) const
```

Комментарий исходника

```

Returns true if the compressed tracks are valid and usable.
This mainly validates some invariants as well as ensuring that the
memory has not been corrupted.

check_hash: If true, the compressed tracks hash will also be compared.
```

<a id="sym-32461"></a>

## acl::compressed_tracks::compressed_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 174 · prototype

```
acl::compressed_tracks::compressed_tracks()
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32462"></a>

## acl::compressed_tracks::compressed_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 175 · prototype

```
acl::compressed_tracks::compressed_tracks(const compressed_tracks &)
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32463"></a>

## acl::compressed_tracks::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 176 · prototype

```
compressed_tracks * acl::compressed_tracks::operator =(const compressed_tracks &)
```

Явное объявление · строки 176–176

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32464"></a>

## acl::compressed_tracks::~compressed_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 183 · prototype

```
acl::compressed_tracks::~compressed_tracks()
```

Явное объявление · строки 183–183

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32465"></a>

## acl::make_compressed_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 210 · prototype

```
const compressed_tracks * acl::make_compressed_tracks(const void * buffer,error_result * out_error_result=nullptr)
```

Комментарий исходника

```

Create a compressed_tracks instance in place from a raw memory buffer.
If the buffer does not contain a valid compressed_tracks instance, nullptr is returned
along with an optional error result.
```

<a id="sym-32466"></a>

## acl::make_compressed_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/compressed_tracks.h, строка 217 · prototype

```
compressed_tracks * acl::make_compressed_tracks(void * buffer,error_result * out_error_result=nullptr)
```

Комментарий исходника

```

Create a compressed_tracks instance in place from a raw memory buffer.
If the buffer does not contain a valid compressed_tracks instance, nullptr is returned
along with an optional error result.
```

<a id="sym-32467"></a>

## acl::are_any_enum_flags_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/enum_utils.h, строка 87 · function

```
ACL_IMPL_VERSION_NAMESPACE_BEGIN bool acl::are_any_enum_flags_set(enum_type flags,enum_type flags_to_test)
```

AST · строки 87–91

```
89 Операция — using IntegralType = typename std::underlying_type<enum_type>::type;
90 Возвращает static_cast<IntegralType>(flags & flags_to_test) != 0
```

<a id="sym-32468"></a>

## acl::are_all_enum_flags_set

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/enum_utils.h, строка 96 · function

```
bool acl::are_all_enum_flags_set(enum_type flags,enum_type flags_to_test)
```

AST · строки 96–100

```
98 Операция — using IntegralType = typename std::underlying_type<enum_type>::type;
99 Возвращает static_cast<IntegralType>(flags & flags_to_test) == static_cast<IntegralType>(flags_to_test)
```

<a id="sym-32469"></a>

## acl::error_impl::on_assert_abort

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/error.h, строка 95 · function

```
void acl::error_impl::on_assert_abort(const char * expression,int line,const char * file,const char * format,...)
```

AST · строки 95–110

```
97 Операция — (void)expression
98 Операция — (void)line
99 Операция — (void)file
101 Объявляет — va_list args;
102 Вызывает va_start(args, format)
104 Вызывает std::vfprintf(stderr, format, args)
105 Вызывает std::fprintf(stderr, "\n")
107 Вызывает va_end(args)
109 Вызывает std::abort()
```

<a id="sym-32470"></a>

## acl::error_result::error_result

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/error_result.h, строка 44 · function

```
acl::error_result::error_result()
```

AST · строки 44–44

```
44 Инициализирует — : m_error(nullptr)
44 Пустое тело функции.
```

<a id="sym-32471"></a>

## acl::error_result::error_result

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/error_result.h, строка 45 · function

```
acl::error_result::error_result(const char * error)
```

AST · строки 45–45

```
45 Инициализирует — : m_error(error)
45 Пустое тело функции.
```

<a id="sym-32472"></a>

## acl::error_result::empty

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/error_result.h, строка 47 · function

```
bool acl::error_result::empty() const
```

Результат определяет оператор == для левого операнда m_error и правого операнда nullptr.

AST · строки 47–47

```
47 Возвращает m_error == nullptr
```

<a id="sym-32473"></a>

## acl::error_result::any

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/error_result.h, строка 48 · function

```
bool acl::error_result::any() const
```

Результат определяет оператор != для левого операнда m_error и правого операнда nullptr.

AST · строки 48–48

```
48 Возвращает m_error != nullptr
```

<a id="sym-32474"></a>

## acl::error_result::c_str

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/error_result.h, строка 50 · function

```
const char * acl::error_result::c_str() const
```

AST · строки 50–50

```
50 Возвращает m_error != nullptr ? m_error : ""
```

<a id="sym-32475"></a>

## acl::error_result::reset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/error_result.h, строка 52 · function

```
void acl::error_result::reset()
```

Выполняет присваивание m_error из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в m_error значение nullptr
```

<a id="sym-32476"></a>

## acl::enable_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 54 · function

```
void acl::enable_fp_exceptions(fp_environment & out_old_env)
```

AST · строки 54–68

```
56 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
59   Вызывает _MM_SET_EXCEPTION_STATE(0)
61   Записывает в out_old_env.exception_mask значение _MM_GET_EXCEPTION_MASK()
63   Объявляет — const unsigned int exception_flags = _MM_MASK_INVALID | _MM_MASK_DIV_ZERO | _MM_MASK_OVERFLOW;
64   Вызывает _MM_SET_EXCEPTION_MASK(~exception_flags & _MM_MASK_MASK)
65   Ветка препроцессора — #else
66     Операция — (void)out_old_env
```

<a id="sym-32477"></a>

## acl::disable_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 73 · function

```
void acl::disable_fp_exceptions(fp_environment & out_old_env)
```

AST · строки 73–84

```
75 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
78   Записывает в out_old_env.exception_mask значение _MM_GET_EXCEPTION_MASK()
80   Вызывает _MM_SET_EXCEPTION_MASK(_MM_MASK_MASK)
81   Ветка препроцессора — #else
82     Операция — (void)out_old_env
```

<a id="sym-32478"></a>

## acl::restore_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 89 · function

```
void acl::restore_fp_exceptions(const fp_environment & env)
```

AST · строки 89–100

```
91 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
94   Вызывает _MM_SET_EXCEPTION_STATE(0)
96   Вызывает _MM_SET_EXCEPTION_MASK(env.exception_mask)
97   Ветка препроцессора — #else
98     Операция — (void)env
```

<a id="sym-32479"></a>

## acl::scope_enable_fp_exceptions::scope_enable_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 108 · function

```
acl::scope_enable_fp_exceptions::scope_enable_fp_exceptions()
```

Передаёт управление enable_fp_exceptions с аргументами env. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает enable_fp_exceptions(env)
```

<a id="sym-32480"></a>

## acl::scope_enable_fp_exceptions::~scope_enable_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 113 · function

```
acl::scope_enable_fp_exceptions::~scope_enable_fp_exceptions()
```

Передаёт управление restore_fp_exceptions с аргументами env. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает restore_fp_exceptions(env)
```

<a id="sym-32481"></a>

## acl::scope_enable_fp_exceptions::scope_enable_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 120 · prototype

```
acl::scope_enable_fp_exceptions::scope_enable_fp_exceptions(const scope_enable_fp_exceptions &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32482"></a>

## acl::scope_enable_fp_exceptions::scope_enable_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 121 · prototype

```
acl::scope_enable_fp_exceptions::scope_enable_fp_exceptions(scope_enable_fp_exceptions &&)
```

Явное объявление · строки 121–121

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32483"></a>

## acl::scope_enable_fp_exceptions::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 122 · prototype

```
scope_enable_fp_exceptions & acl::scope_enable_fp_exceptions::operator =(const scope_enable_fp_exceptions &)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32484"></a>

## acl::scope_enable_fp_exceptions::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 123 · prototype

```
scope_enable_fp_exceptions & acl::scope_enable_fp_exceptions::operator =(scope_enable_fp_exceptions &&)
```

Явное объявление · строки 123–123

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32485"></a>

## acl::scope_disable_fp_exceptions::scope_disable_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 134 · function

```
acl::scope_disable_fp_exceptions::scope_disable_fp_exceptions()
```

Передаёт управление disable_fp_exceptions с аргументами env. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает disable_fp_exceptions(env)
```

<a id="sym-32486"></a>

## acl::scope_disable_fp_exceptions::~scope_disable_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 139 · function

```
acl::scope_disable_fp_exceptions::~scope_disable_fp_exceptions()
```

Передаёт управление restore_fp_exceptions с аргументами env. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает restore_fp_exceptions(env)
```

<a id="sym-32487"></a>

## acl::scope_disable_fp_exceptions::scope_disable_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 146 · prototype

```
acl::scope_disable_fp_exceptions::scope_disable_fp_exceptions(const scope_disable_fp_exceptions &)
```

Явное объявление · строки 146–146

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32488"></a>

## acl::scope_disable_fp_exceptions::scope_disable_fp_exceptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 147 · prototype

```
acl::scope_disable_fp_exceptions::scope_disable_fp_exceptions(scope_disable_fp_exceptions &&)
```

Явное объявление · строки 147–147

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32489"></a>

## acl::scope_disable_fp_exceptions::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 148 · prototype

```
scope_disable_fp_exceptions & acl::scope_disable_fp_exceptions::operator =(const scope_disable_fp_exceptions &)
```

Явное объявление · строки 148–148

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32490"></a>

## acl::scope_disable_fp_exceptions::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/floating_point_exceptions.h, строка 149 · prototype

```
scope_disable_fp_exceptions & acl::scope_disable_fp_exceptions::operator =(scope_disable_fp_exceptions &&)
```

Явное объявление · строки 149–149

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32491"></a>

## acl::hash_impl::fnv1a_impl::fnv1a_impl

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 51 · function

```
acl::hash_impl::fnv1a_impl::fnv1a_impl()
```

AST · строки 51–53

```
52 Инициализирует — : m_state(OffsetBasis)
53 Пустое тело функции.
```

<a id="sym-32492"></a>

## acl::hash_impl::fnv1a_impl::update

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 60 · function

```
void acl::hash_impl::fnv1a_impl::update(const void * data,size_t size)
```

AST · строки 60–70

```
62 Объявляет — const uint8_t* cdata = static_cast<const uint8_t*>(data);
63 Объявляет — ResultType acc = m_state;
64 Цикл — for (size_t i = 0; i < size; ++i)
66   Объявляет — const ResultType next = cdata[i];
67   Записывает в acc значение (acc ^ next) * Prime
69 Записывает в m_state значение acc
```

<a id="sym-32493"></a>

## acl::hash_impl::fnv1a_impl::digest

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 74 · function

```
ResultType acl::hash_impl::fnv1a_impl::digest() const
```

AST · строки 74–74

```
74 Возвращает m_state
```

<a id="sym-32494"></a>

## acl::hash32

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 94 · function

```
uint32_t acl::hash32(const void * buffer,size_t buffer_size)
```

AST · строки 94–99

```
96 Объявляет — fnv1a_32 hashfn = fnv1a_32();
97 Вызывает hashfn.update(buffer, buffer_size)
98 Возвращает hashfn.digest()
```

<a id="sym-32495"></a>

## acl::hash32

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 104 · function

```
uint32_t acl::hash32(const ElementType & element)
```

AST · строки 104–104

```
104 Возвращает hash32(&element, sizeof(ElementType))
```

<a id="sym-32496"></a>

## acl::hash32

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 109 · function

```
uint32_t acl::hash32(const char * str)
```

AST · строки 109–113

```
111 Объявляет — const size_t buffer_size = str != nullptr ? std::strlen(str) : 0;
112 Возвращает hash32(str, buffer_size)
```

<a id="sym-32497"></a>

## acl::hash64

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 117 · function

```
uint64_t acl::hash64(const void * buffer,size_t buffer_size)
```

AST · строки 117–122

```
119 Объявляет — fnv1a_64 hashfn = fnv1a_64();
120 Вызывает hashfn.update(buffer, buffer_size)
121 Возвращает hashfn.digest()
```

<a id="sym-32498"></a>

## acl::hash64

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 127 · function

```
uint64_t acl::hash64(const ElementType & element)
```

AST · строки 127–127

```
127 Возвращает hash64(&element, sizeof(ElementType))
```

<a id="sym-32499"></a>

## acl::hash64

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 132 · function

```
uint64_t acl::hash64(const char * str)
```

AST · строки 132–136

```
134 Объявляет — const size_t buffer_size = str != nullptr ? std::strlen(str) : 0;
135 Возвращает hash64(str, buffer_size)
```

<a id="sym-32500"></a>

## acl::hash_combine

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 140 · function

```
uint32_t acl::hash_combine(uint32_t hash_a,uint32_t hash_b)
```

AST · строки 140–140

```
140 Возвращает (hash_a ^ hash_b) * 16777619U
```

<a id="sym-32501"></a>

## acl::hash_combine

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/hash.h, строка 141 · function

```
uint64_t acl::hash_combine(uint64_t hash_a,uint64_t hash_b)
```

AST · строки 141–141

```
141 Возвращает (hash_a ^ hash_b) * 1099511628211ULL
```

<a id="sym-32502"></a>

## acl::iallocator::iallocator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iallocator.h, строка 57 · prototype

```
acl::iallocator::iallocator()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32503"></a>

## acl::iallocator::~iallocator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iallocator.h, строка 58 · prototype

```
acl::iallocator::~iallocator()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32504"></a>

## acl::iallocator::allocate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iallocator.h, строка 65 · prototype

```
void * acl::iallocator::allocate(size_t size,size_t alignment=k_default_alignment)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-32505"></a>

## acl::iallocator::deallocate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iallocator.h, строка 72 · prototype

```
void acl::iallocator::deallocate(void * ptr,size_t size)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-32506"></a>

## acl::allocate_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iallocator.h, строка 78 · function

```
allocated_type * acl::allocate_type(iallocator & allocator,args &&...arguments)
```

AST · строки 78–84

```
80 Объявляет — allocated_type* ptr = acl_impl::bit_cast<allocated_type*>(allocator.allocate(sizeof(allocated_type), alignof(allocated_type)));
81 Если (acl_impl::is_trivially_default_constructible<allocated_type>::value)
82   Возвращает ptr
83 Возвращает new(ptr) allocated_type(std::forward<args>(arguments)...)
```

<a id="sym-32507"></a>

## acl::allocate_type_aligned

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iallocator.h, строка 87 · function

```
allocated_type * acl::allocate_type_aligned(iallocator & allocator,size_t alignment,args &&...arguments)
```

AST · строки 87–94

```
89 Вызывает ACL_ASSERT(is_alignment_valid<allocated_type>(alignment), "Invalid alignment: %u. Expected a power of two at least equal to %u", alignment, alignof(allocated_type))
90 Объявляет — allocated_type* ptr = acl_impl::bit_cast<allocated_type*>(allocator.allocate(sizeof(allocated_type), alignment));
91 Если (acl_impl::is_trivially_default_constructible<allocated_type>::value)
92   Возвращает ptr
93 Возвращает new(ptr) allocated_type(std::forward<args>(arguments)...)
```

<a id="sym-32508"></a>

## acl::deallocate_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iallocator.h, строка 97 · function

```
void acl::deallocate_type(iallocator & allocator,allocated_type * ptr)
```

AST · строки 97–106

```
99 Если (ptr == nullptr)
100   Завершает вызов без значения
102 Если (!std::is_trivially_destructible<allocated_type>::value)
103   Вызывает ptr->~allocated_type()
105 Вызывает allocator.deallocate(ptr, sizeof(allocated_type))
```

<a id="sym-32509"></a>

## acl::allocate_type_array

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iallocator.h, строка 109 · function

```
allocated_type * acl::allocate_type_array(iallocator & allocator,size_t num_elements,args &&...arguments)
```

AST · строки 109–117

```
111 Объявляет — allocated_type* ptr = acl_impl::bit_cast<allocated_type*>(allocator.allocate(sizeof(allocated_type) * num_elements, alignof(allocated_type)));
112 Если (acl_impl::is_trivially_default_constructible<allocated_type>::value)
113   Возвращает ptr
114 Цикл — for (size_t element_index = 0; element_index < num_elements; ++element_index)
115   Операция — new(&ptr[element_index]) allocated_type(std::forward<args>(arguments)...)
116 Возвращает ptr
```

<a id="sym-32510"></a>

## acl::allocate_type_array_aligned

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iallocator.h, строка 120 · function

```
allocated_type * acl::allocate_type_array_aligned(iallocator & allocator,size_t num_elements,size_t alignment,args &&...arguments)
```

AST · строки 120–129

```
122 Вызывает ACL_ASSERT(is_alignment_valid<allocated_type>(alignment), "Invalid alignment: %zu. Expected a power of two at least equal to %zu", alignment, alignof(allocated_type))
123 Объявляет — allocated_type* ptr = acl_impl::bit_cast<allocated_type*>(allocator.allocate(sizeof(allocated_type) * num_elements, alignment));
124 Если (acl_impl::is_trivially_default_constructible<allocated_type>::value)
125   Возвращает ptr
126 Цикл — for (size_t element_index = 0; element_index < num_elements; ++element_index)
127   Операция — new(&ptr[element_index]) allocated_type(std::forward<args>(arguments)...)
128 Возвращает ptr
```

<a id="sym-32511"></a>

## acl::deallocate_type_array

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iallocator.h, строка 132 · function

```
void acl::deallocate_type_array(iallocator & allocator,allocated_type * elements,size_t num_elements)
```

AST · строки 132–144

```
134 Если (elements == nullptr)
135   Завершает вызов без значения
137 Если (!std::is_trivially_destructible<allocated_type>::value)
139   Цикл — for (size_t element_index = 0; element_index < num_elements; ++element_index)
140     Вызывает elements[element_index].~allocated_type()
143 Вызывает allocator.deallocate(elements, sizeof(allocated_type) * num_elements)
```

<a id="sym-32512"></a>

## acl::acl_impl::get_database_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 41 · function

```
const database_header & acl::acl_impl::get_database_header(const compressed_database & db)
```

Границы Ctags · строки 41–44

```
43 Возвращает *bit_cast<const database_header*>(bit_cast<const uint8_t*>(&db) + sizeof(raw_buffer_header))
```

<a id="sym-32513"></a>

## acl::compressed_database::get_total_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 47 · function

```
uint32_t acl::compressed_database::get_total_size() const
```

AST · строки 47–54

```
49 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(*this);
50 Если (header.get_is_bulk_data_inline())
51   Возвращает m_buffer_header.size
52 Иначе
53   Возвращает m_buffer_header.size + header.bulk_data_size[0] + header.bulk_data_size[1]
```

<a id="sym-32514"></a>

## acl::compressed_database::get_bulk_data_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 56 · function

```
uint32_t acl::compressed_database::get_bulk_data_size(quality_tier tier) const
```

AST · строки 56–65

```
58 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "The database does not contain data for the high importance tier, it lives inside compressed_tracks")
59 Если (tier == quality_tier::highest_importance)
60   Возвращает 0
62 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(*this);
63 Объявляет — const uint32_t tier_index = uint32_t(tier) - 1;
64 Возвращает header.bulk_data_size[tier_index]
```

<a id="sym-32515"></a>

## acl::compressed_database::has_bulk_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 67 · function

```
bool acl::compressed_database::has_bulk_data(quality_tier tier) const
```

AST · строки 67–76

```
69 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "The database does not contain data for the high importance tier, it lives inside compressed_tracks")
70 Если (tier == quality_tier::highest_importance)
71   Возвращает false
73 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(*this);
74 Объявляет — const uint32_t tier_index = uint32_t(tier) - 1;
75 Возвращает header.bulk_data_size[tier_index] != 0
```

<a id="sym-32516"></a>

## acl::compressed_database::get_bulk_data_hash

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 78 · function

```
uint32_t acl::compressed_database::get_bulk_data_hash(quality_tier tier) const
```

AST · строки 78–87

```
80 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "The database does not contain data for the high importance tier, it lives inside compressed_tracks")
81 Если (tier == quality_tier::highest_importance)
82   Возвращает 0
84 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(*this);
85 Объявляет — const uint32_t tier_index = uint32_t(tier) - 1;
86 Возвращает header.bulk_data_hash[tier_index]
```

<a id="sym-32517"></a>

## acl::compressed_database::get_tag

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 89 · function

```
buffer_tag32 acl::compressed_database::get_tag() const
```

AST · строки 89–89

```
89 Возвращает static_cast<buffer_tag32>(acl_impl::get_database_header(*this).tag)
```

<a id="sym-32518"></a>

## acl::compressed_database::get_version

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 91 · function

```
compressed_tracks_version16 acl::compressed_database::get_version() const
```

AST · строки 91–91

```
91 Возвращает acl_impl::get_database_header(*this).version
```

<a id="sym-32519"></a>

## acl::compressed_database::get_num_chunks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 93 · function

```
uint32_t acl::compressed_database::get_num_chunks(quality_tier tier) const
```

AST · строки 93–102

```
95 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "The database does not contain data for the high importance tier, it lives inside compressed_tracks")
96 Если (tier == quality_tier::highest_importance)
97   Возвращает 0
99 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(*this);
100 Объявляет — const uint32_t tier_index = uint32_t(tier) - 1;
101 Возвращает header.num_chunks[tier_index]
```

<a id="sym-32520"></a>

## acl::compressed_database::get_max_chunk_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 104 · function

```
uint32_t acl::compressed_database::get_max_chunk_size() const
```

AST · строки 104–104

```
104 Возвращает acl_impl::get_database_header(*this).max_chunk_size
```

<a id="sym-32521"></a>

## acl::compressed_database::get_num_clips

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 106 · function

```
uint32_t acl::compressed_database::get_num_clips() const
```

AST · строки 106–106

```
106 Возвращает acl_impl::get_database_header(*this).num_clips
```

<a id="sym-32522"></a>

## acl::compressed_database::get_num_segments

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 108 · function

```
uint32_t acl::compressed_database::get_num_segments() const
```

AST · строки 108–108

```
108 Возвращает acl_impl::get_database_header(*this).num_segments
```

<a id="sym-32523"></a>

## acl::compressed_database::is_bulk_data_inline

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 110 · function

```
bool acl::compressed_database::is_bulk_data_inline() const
```

AST · строки 110–110

```
110 Возвращает acl_impl::get_database_header(*this).get_is_bulk_data_inline()
```

<a id="sym-32524"></a>

## acl::compressed_database::get_bulk_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 112 · function

```
const uint8_t * acl::compressed_database::get_bulk_data(quality_tier tier) const
```

AST · строки 112–121

```
114 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "The database does not contain data for the high importance tier, it lives inside compressed_tracks")
115 Если (tier == quality_tier::highest_importance)
116   Возвращает nullptr
118 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(*this);
119 Объявляет — const uint32_t tier_index = uint32_t(tier) - 1;
120 Возвращает header.bulk_data_offset[tier_index].safe_add_to(&header)
```

<a id="sym-32525"></a>

## acl::compressed_database::contains

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 123 · function

```
bool acl::compressed_database::contains(const compressed_tracks & tracks) const
```

AST · строки 123–140

```
125 Если (!tracks.has_database())
126   Возвращает false
128 Объявляет — const acl_impl::database_header& db_header = acl_impl::get_database_header(*this);
129 Объявляет — const acl_impl::database_clip_metadata* clips = db_header.get_clip_metadatas();
130 Объявляет — const uint32_t clip_hash = tracks.get_hash();
131 Объявляет — const uint32_t num_clips = db_header.num_clips;
132 Цикл — for (uint32_t clip_index = 0; clip_index < num_clips; ++clip_index)
134   Если (clips[clip_index].clip_hash == clip_hash)
135     Возвращает true
139 Возвращает false
```

<a id="sym-32526"></a>

## acl::compressed_database::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 142 · function

```
error_result acl::compressed_database::is_valid(bool check_hash) const
```

AST · строки 142–162

```
144 Если (!is_aligned_to(this, alignof(compressed_database)))
145   Возвращает error_result("Invalid alignment")
147 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(*this);
148 Если (header.tag != static_cast<uint32_t>(buffer_tag32::compressed_database))
149   Возвращает error_result("Invalid tag")
151 Если (header.version < compressed_tracks_version16::first || header.version > compressed_tracks_version16::latest)
152   Возвращает error_result("Invalid database version")
154 Если (check_hash)
156   Объявляет — const uint32_t hash = hash32(safe_ptr_cast<const uint8_t>(&m_padding[0]), m_buffer_header.size - sizeof(acl_impl::raw_buffer_header));
157   Если (hash != m_buffer_header.hash)
158     Возвращает error_result("Invalid hash")
161 Возвращает error_result()
```

<a id="sym-32527"></a>

## acl::acl_impl::make_compressed_database_impl

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 166 · function

```
const compressed_database * acl::acl_impl::make_compressed_database_impl(const void * buffer,error_result * out_error_result)
```

AST · строки 166–187

```
168 Если (buffer == nullptr)
170   Если (out_error_result != nullptr)
171     Записывает в *out_error_result значение error_result("Buffer is not a valid pointer")
173   Возвращает nullptr
176 Объявляет — const compressed_database* db = static_cast<const compressed_database*>(buffer);
177 Если (out_error_result != nullptr)
179   Объявляет — const error_result result = db->is_valid(false);
180   Записывает в *out_error_result значение result
182   Если (result.any())
183     Возвращает nullptr
186 Возвращает db
```

<a id="sym-32528"></a>

## acl::make_compressed_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 190 · function

```
const compressed_database * acl::make_compressed_database(const void * buffer,error_result * out_error_result)
```

Возвращает результат acl_impl::make_compressed_database_impl с аргументами buffer, out_error_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает acl_impl::make_compressed_database_impl(buffer, out_error_result)
```

<a id="sym-32529"></a>

## acl::make_compressed_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_database.impl.h, строка 195 · function

```
compressed_database * acl::make_compressed_database(void * buffer,error_result * out_error_result)
```

AST · строки 195–198

```
197 Возвращает const_cast<compressed_database*>(acl_impl::make_compressed_database_impl(buffer, out_error_result))
```

<a id="sym-32530"></a>

## acl::acl_impl::tracks_header::get_has_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 109 · function

```
bool acl::acl_impl::tracks_header::get_has_scale() const
```

AST · строки 109–109

```
109 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
109 Возвращает (misc_packed & 1) != 0
```

<a id="sym-32531"></a>

## acl::acl_impl::tracks_header::set_has_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 110 · function

```
void acl::acl_impl::tracks_header::set_has_scale(bool has_scale)
```

AST · строки 110–110

```
110 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
110 Записывает в misc_packed значение (misc_packed & ~1) | static_cast<uint32_t>(has_scale)
```

<a id="sym-32532"></a>

## acl::acl_impl::tracks_header::get_default_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 111 · function

```
int32_t acl::acl_impl::tracks_header::get_default_scale() const
```

AST · строки 111–111

```
111 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
111 Возвращает static_cast<int32_t>((misc_packed >> 1) & 1)
```

<a id="sym-32533"></a>

## acl::acl_impl::tracks_header::set_default_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 112 · function

```
void acl::acl_impl::tracks_header::set_default_scale(uint32_t scale)
```

AST · строки 112–112

```
112 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
112 Вызывает ACL_ASSERT(scale == 0 || scale == 1, "Invalid default scale")
112 Записывает в misc_packed значение (misc_packed & ~(1 << 1)) | (scale << 1)
```

<a id="sym-32534"></a>

## acl::acl_impl::tracks_header::get_scale_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 113 · function

```
vector_format8 acl::acl_impl::tracks_header::get_scale_format() const
```

AST · строки 113–113

```
113 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
113 Возвращает static_cast<vector_format8>((misc_packed >> 2) & 1)
```

<a id="sym-32535"></a>

## acl::acl_impl::tracks_header::set_scale_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 114 · function

```
void acl::acl_impl::tracks_header::set_scale_format(vector_format8 format)
```

AST · строки 114–114

```
114 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
114 Записывает в misc_packed значение (misc_packed & ~(1 << 2)) | (static_cast<uint32_t>(format) << 2)
```

<a id="sym-32536"></a>

## acl::acl_impl::tracks_header::get_translation_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 115 · function

```
vector_format8 acl::acl_impl::tracks_header::get_translation_format() const
```

AST · строки 115–115

```
115 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
115 Возвращает static_cast<vector_format8>((misc_packed >> 3) & 1)
```

<a id="sym-32537"></a>

## acl::acl_impl::tracks_header::set_translation_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 116 · function

```
void acl::acl_impl::tracks_header::set_translation_format(vector_format8 format)
```

AST · строки 116–116

```
116 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
116 Записывает в misc_packed значение (misc_packed & ~(1 << 3)) | (static_cast<uint32_t>(format) << 3)
```

<a id="sym-32538"></a>

## acl::acl_impl::tracks_header::get_rotation_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 117 · function

```
rotation_format8 acl::acl_impl::tracks_header::get_rotation_format() const
```

AST · строки 117–117

```
117 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
117 Возвращает static_cast<rotation_format8>((misc_packed >> 4) & 15)
```

<a id="sym-32539"></a>

## acl::acl_impl::tracks_header::set_rotation_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 118 · function

```
void acl::acl_impl::tracks_header::set_rotation_format(rotation_format8 format)
```

AST · строки 118–118

```
118 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
118 Записывает в misc_packed значение (misc_packed & ~(15 << 4)) | (static_cast<uint32_t>(format) << 4)
```

<a id="sym-32540"></a>

## acl::acl_impl::tracks_header::get_has_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 119 · function

```
bool acl::acl_impl::tracks_header::get_has_database() const
```

AST · строки 119–119

```
119 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
119 Возвращает (misc_packed & (1 << 8)) != 0
```

<a id="sym-32541"></a>

## acl::acl_impl::tracks_header::set_has_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 120 · function

```
void acl::acl_impl::tracks_header::set_has_database(bool has_database)
```

AST · строки 120–120

```
120 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
120 Записывает в misc_packed значение (misc_packed & ~(1 << 8)) | (static_cast<uint32_t>(has_database) << 8)
```

<a id="sym-32542"></a>

## acl::acl_impl::tracks_header::get_has_trivial_default_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 121 · function

```
bool acl::acl_impl::tracks_header::get_has_trivial_default_values() const
```

AST · строки 121–121

```
121 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
121 Возвращает (misc_packed & (1 << 9)) != 0
```

<a id="sym-32543"></a>

## acl::acl_impl::tracks_header::set_has_trivial_default_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 122 · function

```
void acl::acl_impl::tracks_header::set_has_trivial_default_values(bool has_trivial_default_values)
```

AST · строки 122–122

```
122 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
122 Записывает в misc_packed значение (misc_packed & ~(1 << 9)) | (static_cast<uint32_t>(has_trivial_default_values) << 9)
```

<a id="sym-32544"></a>

## acl::acl_impl::tracks_header::get_has_stripped_keyframes

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 123 · function

```
bool acl::acl_impl::tracks_header::get_has_stripped_keyframes() const
```

AST · строки 123–123

```
123 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
123 Возвращает (misc_packed & (1 << 10)) != 0
```

<a id="sym-32545"></a>

## acl::acl_impl::tracks_header::set_has_stripped_keyframes

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 124 · function

```
void acl::acl_impl::tracks_header::set_has_stripped_keyframes(bool has_stripped_keyframes)
```

AST · строки 124–124

```
124 Вызывает ACL_ASSERT(track_type == track_type8::qvvf, "Transform tracks only")
124 Записывает в misc_packed значение (misc_packed & ~(1 << 10)) | (static_cast<uint32_t>(has_stripped_keyframes) << 10)
```

<a id="sym-32546"></a>

## acl::acl_impl::tracks_header::get_is_wrap_optimized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 127 · function

```
bool acl::acl_impl::tracks_header::get_is_wrap_optimized() const
```

AST · строки 127–127

```
127 Возвращает (misc_packed & (1 << 30)) != 0
```

<a id="sym-32547"></a>

## acl::acl_impl::tracks_header::set_is_wrap_optimized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 128 · function

```
void acl::acl_impl::tracks_header::set_is_wrap_optimized(bool is_wrap_optimized)
```

AST · строки 128–128

```
128 Записывает в misc_packed значение (misc_packed & ~(1 << 30)) | (static_cast<uint32_t>(is_wrap_optimized) << 30)
```

<a id="sym-32548"></a>

## acl::acl_impl::tracks_header::get_has_metadata

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 129 · function

```
bool acl::acl_impl::tracks_header::get_has_metadata() const
```

AST · строки 129–129

```
129 Возвращает (misc_packed >> 31) != 0
```

<a id="sym-32549"></a>

## acl::acl_impl::tracks_header::set_has_metadata

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 130 · function

```
void acl::acl_impl::tracks_header::set_has_metadata(bool has_metadata)
```

AST · строки 130–130

```
130 Записывает в misc_packed значение (misc_packed & ~(1 << 31)) | (static_cast<uint32_t>(has_metadata) << 31)
```

<a id="sym-32550"></a>

## acl::acl_impl::scalar_tracks_header::get_track_metadata

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 154 · function

```
track_metadata * acl::acl_impl::scalar_tracks_header::get_track_metadata()
```

Возвращает результат metadata_per_track.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает metadata_per_track.add_to(this)
```

<a id="sym-32551"></a>

## acl::acl_impl::scalar_tracks_header::get_track_metadata

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 155 · function

```
const track_metadata * acl::acl_impl::scalar_tracks_header::get_track_metadata() const
```

Возвращает результат metadata_per_track.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает metadata_per_track.add_to(this)
```

<a id="sym-32552"></a>

## acl::acl_impl::scalar_tracks_header::get_track_constant_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 157 · function

```
float * acl::acl_impl::scalar_tracks_header::get_track_constant_values()
```

Возвращает результат track_constant_values.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает track_constant_values.add_to(this)
```

<a id="sym-32553"></a>

## acl::acl_impl::scalar_tracks_header::get_track_constant_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 158 · function

```
const float * acl::acl_impl::scalar_tracks_header::get_track_constant_values() const
```

Возвращает результат track_constant_values.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает track_constant_values.add_to(this)
```

<a id="sym-32554"></a>

## acl::acl_impl::scalar_tracks_header::get_track_range_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 160 · function

```
float * acl::acl_impl::scalar_tracks_header::get_track_range_values()
```

Возвращает результат track_range_values.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает track_range_values.add_to(this)
```

<a id="sym-32555"></a>

## acl::acl_impl::scalar_tracks_header::get_track_range_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 161 · function

```
const float * acl::acl_impl::scalar_tracks_header::get_track_range_values() const
```

Возвращает результат track_range_values.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает track_range_values.add_to(this)
```

<a id="sym-32556"></a>

## acl::acl_impl::scalar_tracks_header::get_track_animated_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 163 · function

```
uint8_t * acl::acl_impl::scalar_tracks_header::get_track_animated_values()
```

Возвращает результат track_animated_values.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает track_animated_values.add_to(this)
```

<a id="sym-32557"></a>

## acl::acl_impl::scalar_tracks_header::get_track_animated_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 164 · function

```
const uint8_t * acl::acl_impl::scalar_tracks_header::get_track_animated_values() const
```

Возвращает результат track_animated_values.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает track_animated_values.add_to(this)
```

<a id="sym-32558"></a>

## acl::acl_impl::tracks_database_header::get_clip_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 210 · function

```
database_runtime_clip_header * acl::acl_impl::tracks_database_header::get_clip_header(void * base)
```

Возвращает результат clip_header_offset.add_to с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает clip_header_offset.add_to(base)
```

<a id="sym-32559"></a>

## acl::acl_impl::tracks_database_header::get_clip_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 211 · function

```
const database_runtime_clip_header * acl::acl_impl::tracks_database_header::get_clip_header(const void * base) const
```

Возвращает результат clip_header_offset.add_to с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает clip_header_offset.add_to(base)
```

<a id="sym-32560"></a>

## acl::acl_impl::transform_tracks_header::transform_tracks_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 229 · prototype

```
acl::acl_impl::transform_tracks_header::transform_tracks_header()
```

Явное объявление · строки 229–229

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32561"></a>

## acl::acl_impl::transform_tracks_header::has_multiple_segments

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 266 · function

```
bool acl::acl_impl::transform_tracks_header::has_multiple_segments() const
```

Результат определяет оператор > для левого операнда num_segments и правого операнда 1.

AST · строки 266–266

```
266 Возвращает num_segments > 1
```

<a id="sym-32562"></a>

## acl::acl_impl::transform_tracks_header::get_segment_start_indices

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 271 · function

```
uint32_t * acl::acl_impl::transform_tracks_header::get_segment_start_indices()
```

AST · строки 271–271

```
271 Вызывает ACL_ASSERT(has_multiple_segments(), "Must have multiple segments to contain segment indices")
271 Возвращает add_offset_to_ptr<uint32_t>(this, align_to(sizeof(transform_tracks_header), 4))
```

<a id="sym-32563"></a>

## acl::acl_impl::transform_tracks_header::get_segment_start_indices

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 272 · function

```
const uint32_t * acl::acl_impl::transform_tracks_header::get_segment_start_indices() const
```

AST · строки 272–272

```
272 Вызывает ACL_ASSERT(has_multiple_segments(), "Must have multiple segments to contain segment indices")
272 Возвращает add_offset_to_ptr<const uint32_t>(this, align_to(sizeof(transform_tracks_header), 4))
```

<a id="sym-32564"></a>

## acl::acl_impl::transform_tracks_header::get_database_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 274 · function

```
tracks_database_header * acl::acl_impl::transform_tracks_header::get_database_header()
```

Возвращает результат database_header_offset.safe_add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает database_header_offset.safe_add_to(this)
```

<a id="sym-32565"></a>

## acl::acl_impl::transform_tracks_header::get_database_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 275 · function

```
const tracks_database_header * acl::acl_impl::transform_tracks_header::get_database_header() const
```

Возвращает результат database_header_offset.safe_add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает database_header_offset.safe_add_to(this)
```

<a id="sym-32566"></a>

## acl::acl_impl::transform_tracks_header::get_segment_headers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 277 · function

```
segment_header * acl::acl_impl::transform_tracks_header::get_segment_headers()
```

Возвращает результат segment_headers_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает segment_headers_offset.add_to(this)
```

<a id="sym-32567"></a>

## acl::acl_impl::transform_tracks_header::get_segment_headers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 278 · function

```
const segment_header * acl::acl_impl::transform_tracks_header::get_segment_headers() const
```

Возвращает результат segment_headers_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает segment_headers_offset.add_to(this)
```

<a id="sym-32568"></a>

## acl::acl_impl::transform_tracks_header::get_stripped_segment_headers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 280 · function

```
stripped_segment_header_t * acl::acl_impl::transform_tracks_header::get_stripped_segment_headers()
```

Возвращает результат stripped_segment_headers_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает stripped_segment_headers_offset.add_to(this)
```

<a id="sym-32569"></a>

## acl::acl_impl::transform_tracks_header::get_stripped_segment_headers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 281 · function

```
const stripped_segment_header_t * acl::acl_impl::transform_tracks_header::get_stripped_segment_headers() const
```

Возвращает результат stripped_segment_headers_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает stripped_segment_headers_offset.add_to(this)
```

<a id="sym-32570"></a>

## acl::acl_impl::transform_tracks_header::get_sub_track_types

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 283 · function

```
packed_sub_track_types * acl::acl_impl::transform_tracks_header::get_sub_track_types()
```

Возвращает результат sub_track_types_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает sub_track_types_offset.add_to(this)
```

<a id="sym-32571"></a>

## acl::acl_impl::transform_tracks_header::get_sub_track_types

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 284 · function

```
const packed_sub_track_types * acl::acl_impl::transform_tracks_header::get_sub_track_types() const
```

Возвращает результат sub_track_types_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает sub_track_types_offset.add_to(this)
```

<a id="sym-32572"></a>

## acl::acl_impl::transform_tracks_header::get_constant_track_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 286 · function

```
uint8_t * acl::acl_impl::transform_tracks_header::get_constant_track_data()
```

Возвращает результат constant_track_data_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает constant_track_data_offset.add_to(this)
```

<a id="sym-32573"></a>

## acl::acl_impl::transform_tracks_header::get_constant_track_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 287 · function

```
const uint8_t * acl::acl_impl::transform_tracks_header::get_constant_track_data() const
```

Возвращает результат constant_track_data_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает constant_track_data_offset.add_to(this)
```

<a id="sym-32574"></a>

## acl::acl_impl::transform_tracks_header::get_clip_range_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 289 · function

```
uint8_t * acl::acl_impl::transform_tracks_header::get_clip_range_data()
```

Возвращает результат clip_range_data_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает clip_range_data_offset.add_to(this)
```

<a id="sym-32575"></a>

## acl::acl_impl::transform_tracks_header::get_clip_range_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 290 · function

```
const uint8_t * acl::acl_impl::transform_tracks_header::get_clip_range_data() const
```

Возвращает результат clip_range_data_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает clip_range_data_offset.add_to(this)
```

<a id="sym-32576"></a>

## acl::acl_impl::transform_tracks_header::get_segment_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 293 · function

```
void acl::acl_impl::transform_tracks_header::get_segment_data(const segment_header_type & header,uint8_t * & out_format_per_track_data,uint8_t * & out_range_data,uint8_t * & out_animated_data)
```

AST · строки 293–307

```
295 Объявляет — uint8_t* segment_data = header.segment_data.add_to(this);
297 Объявляет — uint8_t* format_per_track_data = segment_data;
299 Объявляет — uint8_t* range_data = align_to(format_per_track_data + num_animated_variable_sub_tracks, 2);
300 Объявляет — const uint32_t range_data_size = has_multiple_segments() ? (k_segment_range_reduction_num_bytes_per_component * 6 * num_animated_variable_sub_tracks) : 0;
302 Объявляет — uint8_t* animated_data = align_to(range_data + range_data_size, 4);
304 Записывает в out_format_per_track_data значение format_per_track_data
305 Записывает в out_range_data значение range_data
306 Записывает в out_animated_data значение animated_data
```

<a id="sym-32577"></a>

## acl::acl_impl::transform_tracks_header::get_segment_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 310 · function

```
void acl::acl_impl::transform_tracks_header::get_segment_data(const segment_header_type & header,const uint8_t * & out_format_per_track_data,const uint8_t * & out_range_data,const uint8_t * & out_animated_data) const
```

AST · строки 310–324

```
312 Объявляет — const uint8_t* segment_data = header.segment_data.add_to(this);
314 Объявляет — const uint8_t* format_per_track_data = segment_data;
316 Объявляет — const uint8_t* range_data = align_to(format_per_track_data + num_animated_variable_sub_tracks, 2);
317 Объявляет — const uint32_t range_data_size = has_multiple_segments() ? (k_segment_range_reduction_num_bytes_per_component * 6 * num_animated_variable_sub_tracks) : 0;
319 Объявляет — const uint8_t* animated_data = align_to(range_data + range_data_size, 4);
321 Записывает в out_format_per_track_data значение format_per_track_data
322 Записывает в out_range_data значение range_data
323 Записывает в out_animated_data значение animated_data
```

<a id="sym-32578"></a>

## acl::acl_impl::keyframe_stripping_metadata_t::keyframe_stripping_metadata_t

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 356 · prototype

```
acl::acl_impl::keyframe_stripping_metadata_t::keyframe_stripping_metadata_t()
```

Явное объявление · строки 356–356

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32579"></a>

## acl::acl_impl::keyframe_stripping_metadata_t::keyframe_stripping_metadata_t

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 357 · function

```
acl::acl_impl::keyframe_stripping_metadata_t::keyframe_stripping_metadata_t(uint32_t keyframe_index_,uint32_t segment_index_,uint32_t stripping_index_,float stripping_error_,bool is_keyframe_trivial_)
```

AST · строки 357–363

```
358 Инициализирует — : keyframe_index(keyframe_index_) , segment_index(segment_index_) , stripping_index(stripping_index_) , stripping_error(stripping_error_) , is_keyframe_trivial(is_keyframe_trivial_)
363 Пустое тело функции.
```

<a id="sym-32580"></a>

## acl::acl_impl::optional_metadata_header::get_track_list_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 383 · function

```
char * acl::acl_impl::optional_metadata_header::get_track_list_name(compressed_tracks & tracks)
```

Возвращает результат track_list_name.safe_add_to с аргументами &tracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает track_list_name.safe_add_to(&tracks)
```

<a id="sym-32581"></a>

## acl::acl_impl::optional_metadata_header::get_track_list_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 384 · function

```
const char * acl::acl_impl::optional_metadata_header::get_track_list_name(const compressed_tracks & tracks) const
```

Возвращает результат track_list_name.safe_add_to с аргументами &tracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает track_list_name.safe_add_to(&tracks)
```

<a id="sym-32582"></a>

## acl::acl_impl::optional_metadata_header::get_track_name_offsets

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 385 · function

```
uint32_t * acl::acl_impl::optional_metadata_header::get_track_name_offsets(compressed_tracks & tracks)
```

Возвращает результат track_name_offsets.safe_add_to с аргументами &tracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–385

```
385 Возвращает track_name_offsets.safe_add_to(&tracks)
```

<a id="sym-32583"></a>

## acl::acl_impl::optional_metadata_header::get_track_name_offsets

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 386 · function

```
const uint32_t * acl::acl_impl::optional_metadata_header::get_track_name_offsets(const compressed_tracks & tracks) const
```

Возвращает результат track_name_offsets.safe_add_to с аргументами &tracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает track_name_offsets.safe_add_to(&tracks)
```

<a id="sym-32584"></a>

## acl::acl_impl::optional_metadata_header::get_parent_track_indices

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 387 · function

```
uint32_t * acl::acl_impl::optional_metadata_header::get_parent_track_indices(compressed_tracks & tracks)
```

Возвращает результат parent_track_indices.safe_add_to с аргументами &tracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает parent_track_indices.safe_add_to(&tracks)
```

<a id="sym-32585"></a>

## acl::acl_impl::optional_metadata_header::get_parent_track_indices

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 388 · function

```
const uint32_t * acl::acl_impl::optional_metadata_header::get_parent_track_indices(const compressed_tracks & tracks) const
```

Возвращает результат parent_track_indices.safe_add_to с аргументами &tracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–388

```
388 Возвращает parent_track_indices.safe_add_to(&tracks)
```

<a id="sym-32586"></a>

## acl::acl_impl::optional_metadata_header::get_track_descriptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 389 · function

```
uint8_t * acl::acl_impl::optional_metadata_header::get_track_descriptions(compressed_tracks & tracks)
```

Возвращает результат track_descriptions.safe_add_to с аргументами &tracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает track_descriptions.safe_add_to(&tracks)
```

<a id="sym-32587"></a>

## acl::acl_impl::optional_metadata_header::get_track_descriptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 390 · function

```
const uint8_t * acl::acl_impl::optional_metadata_header::get_track_descriptions(const compressed_tracks & tracks) const
```

Возвращает результат track_descriptions.safe_add_to с аргументами &tracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает track_descriptions.safe_add_to(&tracks)
```

<a id="sym-32588"></a>

## acl::acl_impl::optional_metadata_header::get_contributing_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 391 · function

```
uint8_t * acl::acl_impl::optional_metadata_header::get_contributing_error(compressed_tracks & tracks)
```

Возвращает результат contributing_error.safe_add_to с аргументами &tracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–391

```
391 Возвращает contributing_error.safe_add_to(&tracks)
```

<a id="sym-32589"></a>

## acl::acl_impl::optional_metadata_header::get_contributing_error

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 392 · function

```
const uint8_t * acl::acl_impl::optional_metadata_header::get_contributing_error(const compressed_tracks & tracks) const
```

Возвращает результат contributing_error.safe_add_to с аргументами &tracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–392

```
392 Возвращает contributing_error.safe_add_to(&tracks)
```

<a id="sym-32590"></a>

## acl::acl_impl::database_runtime_segment_header::database_runtime_segment_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 407 · prototype

```
acl::acl_impl::database_runtime_segment_header::database_runtime_segment_header(const database_runtime_segment_header &)
```

Явное объявление · строки 407–407

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32591"></a>

## acl::acl_impl::database_runtime_segment_header::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 408 · prototype

```
database_runtime_segment_header & acl::acl_impl::database_runtime_segment_header::operator =(const database_runtime_segment_header &)
```

Явное объявление · строки 408–408

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32592"></a>

## acl::acl_impl::database_runtime_clip_header::get_segment_headers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 437 · function

```
database_runtime_segment_header * acl::acl_impl::database_runtime_clip_header::get_segment_headers()
```

AST · строки 437–437

```
437 Возвращает add_offset_to_ptr<database_runtime_segment_header>(this, sizeof(database_runtime_clip_header))
```

<a id="sym-32593"></a>

## acl::acl_impl::database_runtime_clip_header::get_segment_headers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 438 · function

```
const database_runtime_segment_header * acl::acl_impl::database_runtime_clip_header::get_segment_headers() const
```

AST · строки 438–438

```
438 Возвращает add_offset_to_ptr<const database_runtime_segment_header>(this, sizeof(database_runtime_clip_header))
```

<a id="sym-32594"></a>

## acl::acl_impl::database_chunk_segment_header::get_clip_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 469 · function

```
database_runtime_clip_header * acl::acl_impl::database_chunk_segment_header::get_clip_header(void * base) const
```

Возвращает результат clip_header_offset.add_to с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–469

```
469 Возвращает clip_header_offset.add_to(base)
```

<a id="sym-32595"></a>

## acl::acl_impl::database_chunk_segment_header::get_clip_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 470 · function

```
const database_runtime_clip_header * acl::acl_impl::database_chunk_segment_header::get_clip_header(const void * base) const
```

Возвращает результат clip_header_offset.add_to с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает clip_header_offset.add_to(base)
```

<a id="sym-32596"></a>

## acl::acl_impl::database_chunk_segment_header::get_segment_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 472 · function

```
database_runtime_segment_header * acl::acl_impl::database_chunk_segment_header::get_segment_header(void * base) const
```

Возвращает результат segment_header_offset.add_to с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–472

```
472 Возвращает segment_header_offset.add_to(base)
```

<a id="sym-32597"></a>

## acl::acl_impl::database_chunk_segment_header::get_segment_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 473 · function

```
const database_runtime_segment_header * acl::acl_impl::database_chunk_segment_header::get_segment_header(const void * base) const
```

Возвращает результат segment_header_offset.add_to с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–473

```
473 Возвращает segment_header_offset.add_to(base)
```

<a id="sym-32598"></a>

## acl::acl_impl::database_chunk_header::get_segment_headers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 497 · function

```
database_chunk_segment_header * acl::acl_impl::database_chunk_header::get_segment_headers()
```

AST · строки 497–497

```
497 Возвращает add_offset_to_ptr<database_chunk_segment_header>(this, sizeof(database_chunk_header))
```

<a id="sym-32599"></a>

## acl::acl_impl::database_chunk_header::get_segment_headers

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 498 · function

```
const database_chunk_segment_header * acl::acl_impl::database_chunk_header::get_segment_headers() const
```

AST · строки 498–498

```
498 Возвращает add_offset_to_ptr<const database_chunk_segment_header>(this, sizeof(database_chunk_header))
```

<a id="sym-32600"></a>

## acl::acl_impl::database_chunk_description::get_chunk_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 518 · function

```
database_chunk_header * acl::acl_impl::database_chunk_description::get_chunk_header(void * base) const
```

Возвращает результат offset.add_to с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–518

```
518 Возвращает offset.add_to(base)
```

<a id="sym-32601"></a>

## acl::acl_impl::database_chunk_description::get_chunk_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 519 · function

```
const database_chunk_header * acl::acl_impl::database_chunk_description::get_chunk_header(const void * base) const
```

Возвращает результат offset.add_to с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–519

```
519 Возвращает offset.add_to(base)
```

<a id="sym-32602"></a>

## acl::acl_impl::database_clip_metadata::get_clip_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 533 · function

```
database_runtime_clip_header * acl::acl_impl::database_clip_metadata::get_clip_header(void * base) const
```

Возвращает результат clip_header_offset.add_to с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–533

```
533 Возвращает clip_header_offset.add_to(base)
```

<a id="sym-32603"></a>

## acl::acl_impl::database_clip_metadata::get_clip_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 534 · function

```
const database_runtime_clip_header * acl::acl_impl::database_clip_metadata::get_clip_header(const void * base) const
```

Возвращает результат clip_header_offset.add_to с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–534

```
534 Возвращает clip_header_offset.add_to(base)
```

<a id="sym-32604"></a>

## acl::acl_impl::database_header::get_is_bulk_data_inline

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 584 · function

```
bool acl::acl_impl::database_header::get_is_bulk_data_inline() const
```

AST · строки 584–584

```
584 Возвращает (misc_packed & (1 << 0)) != 0
```

<a id="sym-32605"></a>

## acl::acl_impl::database_header::set_is_bulk_data_inline

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 585 · function

```
void acl::acl_impl::database_header::set_is_bulk_data_inline(bool is_inline)
```

AST · строки 585–585

```
585 Записывает в misc_packed значение static_cast<uint16_t>((misc_packed & ~(static_cast<uint16_t>(1) << 0)) | (static_cast<uint16_t>(is_inline) << 0))
```

<a id="sym-32606"></a>

## acl::acl_impl::database_header::get_chunk_descriptions_medium

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 591 · function

```
database_chunk_description * acl::acl_impl::database_header::get_chunk_descriptions_medium()
```

AST · строки 591–591

```
591 Возвращает add_offset_to_ptr<database_chunk_description>(this, align_to(sizeof(database_header), 4))
```

<a id="sym-32607"></a>

## acl::acl_impl::database_header::get_chunk_descriptions_medium

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 592 · function

```
const database_chunk_description * acl::acl_impl::database_header::get_chunk_descriptions_medium() const
```

AST · строки 592–592

```
592 Возвращает add_offset_to_ptr<const database_chunk_description>(this, align_to(sizeof(database_header), 4))
```

<a id="sym-32608"></a>

## acl::acl_impl::database_header::get_chunk_descriptions_low

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 595 · function

```
database_chunk_description * acl::acl_impl::database_header::get_chunk_descriptions_low()
```

AST · строки 595–595

```
595 Возвращает add_offset_to_ptr<database_chunk_description>(this, align_to(align_to(sizeof(database_header), 4) + num_chunks[0] * sizeof(database_chunk_description), 4))
```

<a id="sym-32609"></a>

## acl::acl_impl::database_header::get_chunk_descriptions_low

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 596 · function

```
const database_chunk_description * acl::acl_impl::database_header::get_chunk_descriptions_low() const
```

AST · строки 596–596

```
596 Возвращает add_offset_to_ptr<const database_chunk_description>(this, align_to(align_to(sizeof(database_header), 4) + num_chunks[0] * sizeof(database_chunk_description), 4))
```

<a id="sym-32610"></a>

## acl::acl_impl::database_header::get_clip_metadatas

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 598 · function

```
database_clip_metadata * acl::acl_impl::database_header::get_clip_metadatas()
```

Возвращает результат clip_metadata_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–598

```
598 Возвращает clip_metadata_offset.add_to(this)
```

<a id="sym-32611"></a>

## acl::acl_impl::database_header::get_clip_metadatas

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 599 · function

```
const database_clip_metadata * acl::acl_impl::database_header::get_clip_metadatas() const
```

Возвращает результат clip_metadata_offset.add_to с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–599

```
599 Возвращает clip_metadata_offset.add_to(this)
```

<a id="sym-32612"></a>

## acl::acl_impl::database_header::get_bulk_data_medium

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 601 · function

```
uint8_t * acl::acl_impl::database_header::get_bulk_data_medium()
```

AST · строки 601–601

```
601 Возвращает bulk_data_offset[0].safe_add_to(this)
```

<a id="sym-32613"></a>

## acl::acl_impl::database_header::get_bulk_data_medium

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 602 · function

```
const uint8_t * acl::acl_impl::database_header::get_bulk_data_medium() const
```

AST · строки 602–602

```
602 Возвращает bulk_data_offset[0].safe_add_to(this)
```

<a id="sym-32614"></a>

## acl::acl_impl::database_header::get_bulk_data_low

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 604 · function

```
uint8_t * acl::acl_impl::database_header::get_bulk_data_low()
```

AST · строки 604–604

```
604 Возвращает bulk_data_offset[1].safe_add_to(this)
```

<a id="sym-32615"></a>

## acl::acl_impl::database_header::get_bulk_data_low

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_headers.h, строка 605 · function

```
const uint8_t * acl::acl_impl::database_header::get_bulk_data_low() const
```

AST · строки 605–605

```
605 Возвращает bulk_data_offset[1].safe_add_to(this)
```

<a id="sym-32616"></a>

## acl::acl_impl::get_tracks_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 42 · function

```
const tracks_header & acl::acl_impl::get_tracks_header(const compressed_tracks & tracks)
```

Границы Ctags · строки 42–45

```
44 Возвращает *bit_cast<const tracks_header*>(bit_cast<const uint8_t*>(&tracks) + sizeof(raw_buffer_header))
```

<a id="sym-32617"></a>

## acl::acl_impl::get_scalar_tracks_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 47 · function

```
const scalar_tracks_header & acl::acl_impl::get_scalar_tracks_header(const compressed_tracks & tracks)
```

Границы Ctags · строки 47–50

```
49 Возвращает *bit_cast<const scalar_tracks_header*>(bit_cast<const uint8_t*>(&tracks) + sizeof(raw_buffer_header) + sizeof(tracks_header))
```

<a id="sym-32618"></a>

## acl::acl_impl::get_transform_tracks_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 52 · function

```
transform_tracks_header & acl::acl_impl::get_transform_tracks_header(compressed_tracks & tracks)
```

Границы Ctags · строки 52–55

```
54 Возвращает *bit_cast<transform_tracks_header*>(bit_cast<uint8_t*>(&tracks) + sizeof(raw_buffer_header) + sizeof(tracks_header))
```

<a id="sym-32619"></a>

## acl::acl_impl::get_transform_tracks_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 57 · function

```
const transform_tracks_header & acl::acl_impl::get_transform_tracks_header(const compressed_tracks & tracks)
```

Границы Ctags · строки 57–60

```
59 Возвращает *bit_cast<const transform_tracks_header*>(bit_cast<const uint8_t*>(&tracks) + sizeof(raw_buffer_header) + sizeof(tracks_header))
```

<a id="sym-32620"></a>

## acl::acl_impl::get_optional_metadata_header

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 62 · function

```
const optional_metadata_header & acl::acl_impl::get_optional_metadata_header(const compressed_tracks & tracks)
```

Границы Ctags · строки 62–65

```
64 Возвращает *bit_cast<const optional_metadata_header*>(bit_cast<const uint8_t*>(&tracks) + tracks.get_size() - sizeof(optional_metadata_header))
```

<a id="sym-32621"></a>

## acl::compressed_tracks::get_algorithm_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 68 · function

```
algorithm_type8 acl::compressed_tracks::get_algorithm_type() const
```

AST · строки 68–68

```
68 Возвращает acl_impl::get_tracks_header(*this).algorithm_type
```

<a id="sym-32622"></a>

## acl::compressed_tracks::get_tag

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 70 · function

```
buffer_tag32 acl::compressed_tracks::get_tag() const
```

AST · строки 70–70

```
70 Возвращает static_cast<buffer_tag32>(acl_impl::get_tracks_header(*this).tag)
```

<a id="sym-32623"></a>

## acl::compressed_tracks::get_version

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 72 · function

```
compressed_tracks_version16 acl::compressed_tracks::get_version() const
```

AST · строки 72–72

```
72 Возвращает acl_impl::get_tracks_header(*this).version
```

<a id="sym-32624"></a>

## acl::compressed_tracks::get_num_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 74 · function

```
uint32_t acl::compressed_tracks::get_num_tracks() const
```

AST · строки 74–74

```
74 Возвращает acl_impl::get_tracks_header(*this).num_tracks
```

<a id="sym-32625"></a>

## acl::compressed_tracks::get_num_samples_per_track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 76 · function

```
uint32_t acl::compressed_tracks::get_num_samples_per_track() const
```

AST · строки 76–76

```
76 Возвращает acl_impl::get_tracks_header(*this).num_samples
```

<a id="sym-32626"></a>

## acl::compressed_tracks::get_track_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 78 · function

```
track_type8 acl::compressed_tracks::get_track_type() const
```

AST · строки 78–78

```
78 Возвращает acl_impl::get_tracks_header(*this).track_type
```

<a id="sym-32627"></a>

## acl::compressed_tracks::get_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 80 · function

```
float acl::compressed_tracks::get_duration(sample_looping_policy looping_policy) const
```

AST · строки 80–100

```
82 Объявляет — const acl_impl::tracks_header& header = acl_impl::get_tracks_header(*this);
84 Если (looping_policy == sample_looping_policy::as_compressed)
86   Если (header.version <= compressed_tracks_version16::v02_00_00)
87     Записывает в looping_policy значение sample_looping_policy::clamp
88   Иначе
88     Если (header.get_is_wrap_optimized())
89       Записывает в looping_policy значение sample_looping_policy::wrap
90     Иначе
91       Записывает в looping_policy значение sample_looping_policy::clamp
95 Объявляет — uint32_t num_samples = header.num_samples;
96 Если (looping_policy == sample_looping_policy::wrap && num_samples != 0)
97   Операция — num_samples++
99 Возвращает calculate_duration(num_samples, header.sample_rate)
```

<a id="sym-32628"></a>

## acl::compressed_tracks::get_finite_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 102 · function

```
float acl::compressed_tracks::get_finite_duration(sample_looping_policy looping_policy) const
```

AST · строки 102–122

```
104 Объявляет — const acl_impl::tracks_header& header = acl_impl::get_tracks_header(*this);
106 Если (looping_policy == sample_looping_policy::as_compressed)
108   Если (header.version <= compressed_tracks_version16::v02_00_00)
109     Записывает в looping_policy значение sample_looping_policy::clamp
110   Иначе
110     Если (header.get_is_wrap_optimized())
111       Записывает в looping_policy значение sample_looping_policy::wrap
112     Иначе
113       Записывает в looping_policy значение sample_looping_policy::clamp
117 Объявляет — uint32_t num_samples = header.num_samples;
118 Если (looping_policy == sample_looping_policy::wrap && num_samples != 0)
119   Операция — num_samples++
121 Возвращает calculate_finite_duration(num_samples, header.sample_rate)
```

<a id="sym-32629"></a>

## acl::compressed_tracks::get_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 124 · function

```
float acl::compressed_tracks::get_sample_rate() const
```

AST · строки 124–124

```
124 Возвращает acl_impl::get_tracks_header(*this).sample_rate
```

<a id="sym-32630"></a>

## acl::compressed_tracks::has_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 126 · function

```
bool acl::compressed_tracks::has_database() const
```

AST · строки 126–126

```
126 Возвращает acl_impl::get_tracks_header(*this).get_has_database()
```

<a id="sym-32631"></a>

## acl::compressed_tracks::has_trivial_default_values

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 128 · function

```
bool acl::compressed_tracks::has_trivial_default_values() const
```

AST · строки 128–128

```
128 Возвращает acl_impl::get_tracks_header(*this).get_has_trivial_default_values()
```

<a id="sym-32632"></a>

## acl::compressed_tracks::has_stripped_keyframes

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 130 · function

```
bool acl::compressed_tracks::has_stripped_keyframes() const
```

AST · строки 130–130

```
130 Возвращает acl_impl::get_tracks_header(*this).get_has_stripped_keyframes()
```

<a id="sym-32633"></a>

## acl::compressed_tracks::get_default_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 132 · function

```
int32_t acl::compressed_tracks::get_default_scale() const
```

AST · строки 132–132

```
132 Возвращает acl_impl::get_tracks_header(*this).get_default_scale()
```

<a id="sym-32634"></a>

## acl::compressed_tracks::get_looping_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 134 · function

```
sample_looping_policy acl::compressed_tracks::get_looping_policy() const
```

AST · строки 134–141

```
136 Объявляет — const acl_impl::tracks_header& header = acl_impl::get_tracks_header(*this);
137 Если (header.version <= compressed_tracks_version16::v02_00_00)
138   Возвращает sample_looping_policy::clamp
140 Возвращает header.get_is_wrap_optimized() ? sample_looping_policy::wrap : sample_looping_policy::clamp
```

<a id="sym-32635"></a>

## acl::compressed_tracks::get_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 143 · function

```
const char * acl::compressed_tracks::get_name() const
```

AST · строки 143–154

```
145 Объявляет — const acl_impl::tracks_header& header = acl_impl::get_tracks_header(*this);
146 Если (!header.get_has_metadata())
147   Возвращает ""
149 Объявляет — const acl_impl::optional_metadata_header& metadata_header = acl_impl::get_optional_metadata_header(*this);
150 Если (!metadata_header.track_name_offsets.is_valid())
151   Возвращает ""
153 Возвращает metadata_header.get_track_list_name(*this)
```

<a id="sym-32636"></a>

## acl::compressed_tracks::get_track_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 156 · function

```
const char * acl::compressed_tracks::get_track_name(uint32_t track_index) const
```

AST · строки 156–173

```
158 Объявляет — const acl_impl::tracks_header& header = acl_impl::get_tracks_header(*this);
159 Если (!header.get_has_metadata())
160   Возвращает ""
162 Вызывает ACL_ASSERT(track_index < header.num_tracks, "Invalid track index")
163 Если (track_index >= header.num_tracks)
164   Возвращает ""
166 Объявляет — const acl_impl::optional_metadata_header& metadata_header = acl_impl::get_optional_metadata_header(*this);
167 Если (!metadata_header.track_name_offsets.is_valid())
168   Возвращает ""
170 Объявляет — const uint32_t* track_names_offsets = metadata_header.get_track_name_offsets(*this);
171 Объявляет — const ptr_offset32<char> offset = track_names_offsets[track_index];
172 Возвращает offset.add_to(track_names_offsets)
```

<a id="sym-32637"></a>

## acl::compressed_tracks::get_parent_track_index

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 175 · function

```
uint32_t acl::compressed_tracks::get_parent_track_index(uint32_t track_index) const
```

AST · строки 175–191

```
177 Объявляет — const acl_impl::tracks_header& header = acl_impl::get_tracks_header(*this);
178 Если (!header.get_has_metadata())
179   Возвращает k_invalid_track_index
181 Вызывает ACL_ASSERT(track_index < header.num_tracks, "Invalid track index")
182 Если (track_index >= header.num_tracks)
183   Возвращает k_invalid_track_index
185 Объявляет — const acl_impl::optional_metadata_header& metadata_header = acl_impl::get_optional_metadata_header(*this);
186 Если (!metadata_header.parent_track_indices.is_valid())
187   Возвращает k_invalid_track_index
189 Объявляет — const uint32_t* parent_track_indices = metadata_header.get_parent_track_indices(*this);
190 Возвращает parent_track_indices[track_index]
```

<a id="sym-32638"></a>

## acl::compressed_tracks::get_track_description

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 193 · function

```
bool acl::compressed_tracks::get_track_description(uint32_t track_index,track_desc_scalarf & out_description) const
```

AST · строки 193–214

```
195 Объявляет — const acl_impl::tracks_header& header = acl_impl::get_tracks_header(*this);
196 Если (!header.get_has_metadata())
197   Возвращает false
199 Вызывает ACL_ASSERT(track_index < header.num_tracks, "Invalid track index")
200 Если (track_index >= header.num_tracks)
201   Возвращает false
203 Объявляет — const acl_impl::optional_metadata_header& metadata_header = acl_impl::get_optional_metadata_header(*this);
204 Если (!metadata_header.track_descriptions.is_valid())
205   Возвращает false
207 Объявляет — const uint8_t* descriptions = metadata_header.get_track_descriptions(*this);
208 Объявляет — const float* description_data = acl_impl::bit_cast<const float*>(descriptions + (track_index * sizeof(float) * 1));
210 Записывает в out_description.output_index значение track_index
211 Записывает в out_description.precision значение description_data[0]
213 Возвращает true
```

<a id="sym-32639"></a>

## acl::compressed_tracks::get_track_description

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 216 · function

```
bool acl::compressed_tracks::get_track_description(uint32_t track_index,track_desc_transformf & out_description) const
```

AST · строки 216–276

```
218 Объявляет — const acl_impl::tracks_header& header = acl_impl::get_tracks_header(*this);
219 Если (!header.get_has_metadata())
220   Возвращает false
222 Вызывает ACL_ASSERT(track_index < header.num_tracks, "Invalid track index")
223 Если (track_index >= header.num_tracks)
224   Возвращает false
226 Объявляет — const acl_impl::optional_metadata_header& metadata_header = acl_impl::get_optional_metadata_header(*this);
227 Если (!metadata_header.track_descriptions.is_valid())
228   Возвращает false
230 Если (!metadata_header.parent_track_indices.is_valid())
231   Возвращает false
233 Объявляет — const compressed_tracks_version16 version = header.version;
234 Объявляет — const uint32_t* parent_track_indices = metadata_header.get_parent_track_indices(*this);
235 Объявляет — const uint8_t* descriptions = metadata_header.get_track_descriptions(*this);
240 Объявляет — uint32_t track_description_size = sizeof(float) * 5;
243 Если (version >= compressed_tracks_version16::v02_01_99)
244   Обновляет track_description_size операцией += с sizeof(float) * 10
247 Если (version >= compressed_tracks_version16::v02_01_99_1)
248   Обновляет track_description_size операцией -= с sizeof(float) * 3
250 Объявляет — const float* description_data = acl_impl::bit_cast<const float*>(descriptions + (size_t(track_index) * track_description_size));
254 Записывает в out_description.output_index значение track_index
255 Записывает в out_description.parent_index значение parent_track_indices[track_index]
256 Записывает в out_description.precision значение description_data[0]
257 Записывает в out_description.shell_distance значение description_data[1]
260 Если (version >= compressed_tracks_version16::v02_01_99)
263   Если (version < compressed_tracks_version16::v02_01_99_1)
264     Обновляет description_data операцией += с 3
266   Записывает в out_description.default_value.rotation значение rtm::quat_load(description_data + 2)
267   Записывает в out_description.default_value.translation значение rtm::vector_load3(description_data + 6)
268   Записывает в out_description.default_value.scale значение rtm::vector_load3(description_data + 9)
270 Иначе
272   Записывает в out_description.default_value значение rtm::qvv_identity()
275 Возвращает true
```

<a id="sym-32640"></a>

## acl::compressed_tracks::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 278 · function

```
error_result acl::compressed_tracks::is_valid(bool check_hash) const
```

AST · строки 278–301

```
280 Если (!is_aligned_to(this, alignof(compressed_tracks)))
281   Возвращает error_result("Invalid alignment")
283 Объявляет — const acl_impl::tracks_header& header = acl_impl::get_tracks_header(*this);
284 Если (header.tag != static_cast<uint32_t>(buffer_tag32::compressed_tracks))
285   Возвращает error_result("Invalid tag")
287 Если (!is_valid_algorithm_type(header.algorithm_type))
288   Возвращает error_result("Invalid algorithm type")
290 Если (header.version < compressed_tracks_version16::first || header.version > compressed_tracks_version16::latest)
291   Возвращает error_result("Invalid algorithm version")
293 Если (check_hash)
295   Объявляет — const uint32_t hash = hash32(safe_ptr_cast<const uint8_t>(&m_padding[0]), m_buffer_header.size - sizeof(acl_impl::raw_buffer_header));
296   Если (hash != m_buffer_header.hash)
297     Возвращает error_result("Invalid hash")
300 Возвращает error_result()
```

<a id="sym-32641"></a>

## acl::acl_impl::make_compressed_tracks_impl

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 305 · function

```
const compressed_tracks * acl::acl_impl::make_compressed_tracks_impl(const void * buffer,error_result * out_error_result)
```

AST · строки 305–326

```
307 Если (buffer == nullptr)
309   Если (out_error_result != nullptr)
310     Записывает в *out_error_result значение error_result("Buffer is not a valid pointer")
312   Возвращает nullptr
315 Объявляет — const compressed_tracks* clip = static_cast<const compressed_tracks*>(buffer);
316 Если (out_error_result != nullptr)
318   Объявляет — const error_result result = clip->is_valid(false);
319   Записывает в *out_error_result значение result
321   Если (result.any())
322     Возвращает nullptr
325 Возвращает clip
```

<a id="sym-32642"></a>

## acl::make_compressed_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 329 · function

```
const compressed_tracks * acl::make_compressed_tracks(const void * buffer,error_result * out_error_result)
```

Возвращает результат acl_impl::make_compressed_tracks_impl с аргументами buffer, out_error_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает acl_impl::make_compressed_tracks_impl(buffer, out_error_result)
```

<a id="sym-32643"></a>

## acl::make_compressed_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/compressed_tracks.impl.h, строка 334 · function

```
compressed_tracks * acl::make_compressed_tracks(void * buffer,error_result * out_error_result)
```

AST · строки 334–337

```
336 Возвращает const_cast<compressed_tracks*>(acl_impl::make_compressed_tracks_impl(buffer, out_error_result))
```

<a id="sym-32644"></a>

## acl::acl_impl::debug_track_writer::debug_track_writer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 53 · function

```
acl::acl_impl::debug_track_writer::debug_track_writer(iallocator & allocator_,track_type8 type_,uint32_t num_tracks_)
```

AST · строки 53–63

```
54 Инициализирует — : allocator(allocator_) , tracks_typed{ nullptr } , buffer_size(0) , num_tracks(num_tracks_) , type(type_)
61 Записывает в buffer_size значение sizeof(rtm::qvvf) * num_tracks_
62 Записывает в tracks_typed.any значение allocator_.allocate(buffer_size, alignof(rtm::qvvf))
```

<a id="sym-32645"></a>

## acl::acl_impl::debug_track_writer::~debug_track_writer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 65 · function

```
acl::acl_impl::debug_track_writer::~debug_track_writer()
```

Передаёт управление allocator.deallocate с аргументами tracks_typed.any, buffer_size. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает allocator.deallocate(tracks_typed.any, buffer_size)
```

<a id="sym-32646"></a>

## acl::acl_impl::debug_track_writer::debug_track_writer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 71 · prototype

```
acl::acl_impl::debug_track_writer::debug_track_writer(const debug_track_writer &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32647"></a>

## acl::acl_impl::debug_track_writer::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 72 · prototype

```
debug_track_writer & acl::acl_impl::debug_track_writer::operator =(const debug_track_writer &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32648"></a>

## acl::acl_impl::debug_track_writer::get_default_rotation_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 77 · function

```
default_sub_track_mode acl::acl_impl::debug_track_writer::get_default_rotation_mode()
```

AST · строки 77–77

```
77 Возвращает default_sub_track_mode::skipped
```

<a id="sym-32649"></a>

## acl::acl_impl::debug_track_writer::get_default_translation_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 78 · function

```
default_sub_track_mode acl::acl_impl::debug_track_writer::get_default_translation_mode()
```

AST · строки 78–78

```
78 Возвращает default_sub_track_mode::skipped
```

<a id="sym-32650"></a>

## acl::acl_impl::debug_track_writer::get_default_scale_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 79 · function

```
default_sub_track_mode acl::acl_impl::debug_track_writer::get_default_scale_mode()
```

AST · строки 79–79

```
79 Возвращает default_sub_track_mode::skipped
```

<a id="sym-32651"></a>

## acl::acl_impl::debug_track_writer::initialize_with_defaults

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 86 · function

```
void acl::acl_impl::debug_track_writer::initialize_with_defaults(const track_array & tracks)
```

AST · строки 86–98

```
88 Объявляет — const track_array_qvvf& tracks_ = track_array_cast<track_array_qvvf>(tracks);
90 Перебор — for (const track_qvvf& track : tracks_)
92   Объявляет — const track_desc_transformf& desc = track.get_description();
93   Если (desc.output_index == k_invalid_track_index)
94     Переходит к следующей итерации — continue;
96   Записывает в tracks_typed.qvvf[desc.output_index] значение desc.default_value
```

<a id="sym-32652"></a>

## acl::acl_impl::debug_track_writer::write_float1

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 102 · function

```
void RTM_SIMD_CALL acl::acl_impl::debug_track_writer::write_float1(uint32_t track_index,rtm::scalarf_arg0 value)
```

AST · строки 102–106

```
104 Вызывает ACL_ASSERT(type == track_type8::float1f, "Unexpected track type access")
105 Вызывает rtm::scalar_store(value, &tracks_typed.float1f[track_index])
```

<a id="sym-32653"></a>

## acl::acl_impl::debug_track_writer::read_float1

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 108 · function

```
float RTM_SIMD_CALL acl::acl_impl::debug_track_writer::read_float1(uint32_t track_index) const
```

AST · строки 108–112

```
110 Вызывает ACL_ASSERT(type == track_type8::float1f, "Unexpected track type access")
111 Возвращает tracks_typed.float1f[track_index]
```

<a id="sym-32654"></a>

## acl::acl_impl::debug_track_writer::write_float2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 116 · function

```
void RTM_SIMD_CALL acl::acl_impl::debug_track_writer::write_float2(uint32_t track_index,rtm::vector4f_arg0 value)
```

AST · строки 116–120

```
118 Вызывает ACL_ASSERT(type == track_type8::float2f, "Unexpected track type access")
119 Вызывает rtm::vector_store2(value, &tracks_typed.float2f[track_index])
```

<a id="sym-32655"></a>

## acl::acl_impl::debug_track_writer::read_float2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 122 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::debug_track_writer::read_float2(uint32_t track_index) const
```

AST · строки 122–126

```
124 Вызывает ACL_ASSERT(type == track_type8::float2f, "Unexpected track type access")
125 Возвращает rtm::vector_load2(&tracks_typed.float2f[track_index])
```

<a id="sym-32656"></a>

## acl::acl_impl::debug_track_writer::write_float3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 130 · function

```
void RTM_SIMD_CALL acl::acl_impl::debug_track_writer::write_float3(uint32_t track_index,rtm::vector4f_arg0 value)
```

AST · строки 130–134

```
132 Вызывает ACL_ASSERT(type == track_type8::float3f, "Unexpected track type access")
133 Вызывает rtm::vector_store3(value, &tracks_typed.float3f[track_index])
```

<a id="sym-32657"></a>

## acl::acl_impl::debug_track_writer::read_float3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 136 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::debug_track_writer::read_float3(uint32_t track_index) const
```

AST · строки 136–140

```
138 Вызывает ACL_ASSERT(type == track_type8::float3f, "Unexpected track type access")
139 Возвращает rtm::vector_load3(&tracks_typed.float3f[track_index])
```

<a id="sym-32658"></a>

## acl::acl_impl::debug_track_writer::write_float4

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 144 · function

```
void RTM_SIMD_CALL acl::acl_impl::debug_track_writer::write_float4(uint32_t track_index,rtm::vector4f_arg0 value)
```

AST · строки 144–148

```
146 Вызывает ACL_ASSERT(type == track_type8::float4f, "Unexpected track type access")
147 Вызывает rtm::vector_store(value, &tracks_typed.float4f[track_index])
```

<a id="sym-32659"></a>

## acl::acl_impl::debug_track_writer::read_float4

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 150 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::debug_track_writer::read_float4(uint32_t track_index) const
```

AST · строки 150–154

```
152 Вызывает ACL_ASSERT(type == track_type8::float4f, "Unexpected track type access")
153 Возвращает rtm::vector_load(&tracks_typed.float4f[track_index])
```

<a id="sym-32660"></a>

## acl::acl_impl::debug_track_writer::write_vector4

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 158 · function

```
void RTM_SIMD_CALL acl::acl_impl::debug_track_writer::write_vector4(uint32_t track_index,rtm::vector4f_arg0 value)
```

AST · строки 158–162

```
160 Вызывает ACL_ASSERT(type == track_type8::vector4f, "Unexpected track type access")
161 Записывает в tracks_typed.vector4f[track_index] значение value
```

<a id="sym-32661"></a>

## acl::acl_impl::debug_track_writer::read_vector4

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 164 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::debug_track_writer::read_vector4(uint32_t track_index) const
```

AST · строки 164–168

```
166 Вызывает ACL_ASSERT(type == track_type8::vector4f, "Unexpected track type access")
167 Возвращает tracks_typed.vector4f[track_index]
```

<a id="sym-32662"></a>

## acl::acl_impl::debug_track_writer::write_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 172 · function

```
void RTM_SIMD_CALL acl::acl_impl::debug_track_writer::write_rotation(uint32_t track_index,rtm::quatf_arg0 rotation)
```

AST · строки 172–176

```
174 Вызывает ACL_ASSERT(type == track_type8::qvvf, "Unexpected track type access")
175 Записывает в tracks_typed.qvvf[track_index].rotation значение rotation
```

<a id="sym-32663"></a>

## acl::acl_impl::debug_track_writer::write_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 180 · function

```
void RTM_SIMD_CALL acl::acl_impl::debug_track_writer::write_translation(uint32_t track_index,rtm::vector4f_arg0 translation)
```

AST · строки 180–184

```
182 Вызывает ACL_ASSERT(type == track_type8::qvvf, "Unexpected track type access")
183 Записывает в tracks_typed.qvvf[track_index].translation значение translation
```

<a id="sym-32664"></a>

## acl::acl_impl::debug_track_writer::write_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 188 · function

```
void RTM_SIMD_CALL acl::acl_impl::debug_track_writer::write_scale(uint32_t track_index,rtm::vector4f_arg0 scale)
```

AST · строки 188–192

```
190 Вызывает ACL_ASSERT(type == track_type8::qvvf, "Unexpected track type access")
191 Записывает в tracks_typed.qvvf[track_index].scale значение scale
```

<a id="sym-32665"></a>

## acl::acl_impl::debug_track_writer::read_qvv

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 194 · function

```
const rtm::qvvf & RTM_SIMD_CALL acl::acl_impl::debug_track_writer::read_qvv(uint32_t track_index) const
```

Границы Ctags · строки 194–198

```
196 Вызывает ACL_ASSERT(type == track_type8::qvvf, "Unexpected track type access")
197 Возвращает tracks_typed.qvvf[track_index]
```

<a id="sym-32666"></a>

## acl::acl_impl::debug_track_writer_constant_defaults::debug_track_writer_constant_defaults

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 229 · function

```
acl::acl_impl::debug_track_writer_constant_defaults::debug_track_writer_constant_defaults(iallocator & allocator_,track_type8 type_,uint32_t num_tracks_)
```

AST · строки 229–236

```
230 Инициализирует — : debug_track_writer(allocator_, type_, num_tracks_) , default_rotation(rtm::quat_identity()) , default_translation(rtm::vector_zero()) , default_scale(rtm::vector_set(1.0F))
235 Вызывает ACL_ASSERT(type_ == track_type8::qvvf, "Only qvvf tracks are supported")
```

<a id="sym-32667"></a>

## acl::acl_impl::debug_track_writer_constant_defaults::debug_track_writer_constant_defaults

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 239 · prototype

```
acl::acl_impl::debug_track_writer_constant_defaults::debug_track_writer_constant_defaults(const debug_track_writer_constant_defaults &)
```

Явное объявление · строки 239–239

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32668"></a>

## acl::acl_impl::debug_track_writer_constant_defaults::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 240 · prototype

```
debug_track_writer_constant_defaults & acl::acl_impl::debug_track_writer_constant_defaults::operator =(const debug_track_writer_constant_defaults &)
```

Явное объявление · строки 240–240

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32669"></a>

## acl::acl_impl::debug_track_writer_constant_defaults::get_default_rotation_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 242 · function

```
default_sub_track_mode acl::acl_impl::debug_track_writer_constant_defaults::get_default_rotation_mode()
```

AST · строки 242–242

```
242 Возвращает default_sub_track_mode::constant
```

<a id="sym-32670"></a>

## acl::acl_impl::debug_track_writer_constant_defaults::get_default_translation_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 243 · function

```
default_sub_track_mode acl::acl_impl::debug_track_writer_constant_defaults::get_default_translation_mode()
```

AST · строки 243–243

```
243 Возвращает default_sub_track_mode::constant
```

<a id="sym-32671"></a>

## acl::acl_impl::debug_track_writer_constant_defaults::get_default_scale_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 244 · function

```
default_sub_track_mode acl::acl_impl::debug_track_writer_constant_defaults::get_default_scale_mode()
```

AST · строки 244–244

```
244 Возвращает default_sub_track_mode::constant
```

<a id="sym-32672"></a>

## acl::acl_impl::debug_track_writer_constant_defaults::get_constant_default_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 246 · function

```
rtm::quatf RTM_SIMD_CALL acl::acl_impl::debug_track_writer_constant_defaults::get_constant_default_rotation() const
```

AST · строки 246–246

```
246 Возвращает default_rotation
```

<a id="sym-32673"></a>

## acl::acl_impl::debug_track_writer_constant_defaults::get_constant_default_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 247 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::debug_track_writer_constant_defaults::get_constant_default_translation() const
```

AST · строки 247–247

```
247 Возвращает default_translation
```

<a id="sym-32674"></a>

## acl::acl_impl::debug_track_writer_constant_defaults::get_constant_default_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 248 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::debug_track_writer_constant_defaults::get_constant_default_scale() const
```

AST · строки 248–248

```
248 Возвращает default_scale
```

<a id="sym-32675"></a>

## acl::acl_impl::debug_track_writer_variable_defaults::debug_track_writer_variable_defaults

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 261 · function

```
acl::acl_impl::debug_track_writer_variable_defaults::debug_track_writer_variable_defaults(iallocator & allocator_,track_type8 type_,uint32_t num_tracks_)
```

AST · строки 261–266

```
262 Инициализирует — : debug_track_writer(allocator_, type_, num_tracks_) , default_sub_tracks(nullptr)
265 Вызывает ACL_ASSERT(type_ == track_type8::qvvf, "Only qvvf tracks are supported")
```

<a id="sym-32676"></a>

## acl::acl_impl::debug_track_writer_variable_defaults::debug_track_writer_variable_defaults

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 269 · prototype

```
acl::acl_impl::debug_track_writer_variable_defaults::debug_track_writer_variable_defaults(const debug_track_writer_variable_defaults &)
```

Явное объявление · строки 269–269

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32677"></a>

## acl::acl_impl::debug_track_writer_variable_defaults::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 270 · prototype

```
debug_track_writer_variable_defaults & acl::acl_impl::debug_track_writer_variable_defaults::operator =(const debug_track_writer_variable_defaults &)
```

Явное объявление · строки 270–270

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32678"></a>

## acl::acl_impl::debug_track_writer_variable_defaults::get_default_rotation_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 272 · function

```
default_sub_track_mode acl::acl_impl::debug_track_writer_variable_defaults::get_default_rotation_mode()
```

AST · строки 272–272

```
272 Возвращает default_sub_track_mode::variable
```

<a id="sym-32679"></a>

## acl::acl_impl::debug_track_writer_variable_defaults::get_default_translation_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 273 · function

```
default_sub_track_mode acl::acl_impl::debug_track_writer_variable_defaults::get_default_translation_mode()
```

AST · строки 273–273

```
273 Возвращает default_sub_track_mode::variable
```

<a id="sym-32680"></a>

## acl::acl_impl::debug_track_writer_variable_defaults::get_default_scale_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 274 · function

```
default_sub_track_mode acl::acl_impl::debug_track_writer_variable_defaults::get_default_scale_mode()
```

AST · строки 274–274

```
274 Возвращает default_sub_track_mode::variable
```

<a id="sym-32681"></a>

## acl::acl_impl::debug_track_writer_variable_defaults::get_variable_default_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 276 · function

```
rtm::quatf RTM_SIMD_CALL acl::acl_impl::debug_track_writer_variable_defaults::get_variable_default_rotation(uint32_t track_index) const
```

AST · строки 276–276

```
276 Возвращает default_sub_tracks[track_index].rotation
```

<a id="sym-32682"></a>

## acl::acl_impl::debug_track_writer_variable_defaults::get_variable_default_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 277 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::debug_track_writer_variable_defaults::get_variable_default_translation(uint32_t track_index) const
```

AST · строки 277–277

```
277 Возвращает default_sub_tracks[track_index].translation
```

<a id="sym-32683"></a>

## acl::acl_impl::debug_track_writer_variable_defaults::get_variable_default_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 278 · function

```
rtm::vector4f RTM_SIMD_CALL acl::acl_impl::debug_track_writer_variable_defaults::get_variable_default_scale(uint32_t track_index) const
```

AST · строки 278–278

```
278 Возвращает default_sub_tracks[track_index].scale
```

<a id="sym-32684"></a>

## acl::acl_impl::debug_track_writer_per_track_rounding::debug_track_writer_per_track_rounding

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 288 · function

```
acl::acl_impl::debug_track_writer_per_track_rounding::debug_track_writer_per_track_rounding(iallocator & allocator_,track_type8 type_,uint32_t num_tracks_)
```

AST · строки 288–292

```
289 Инициализирует — : debug_track_writer(allocator_, type_, num_tracks_) , rounding_policy(sample_rounding_policy::per_track)
291 Пустое тело функции.
```

<a id="sym-32685"></a>

## acl::acl_impl::debug_track_writer_per_track_rounding::debug_track_writer_per_track_rounding

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 295 · prototype

```
acl::acl_impl::debug_track_writer_per_track_rounding::debug_track_writer_per_track_rounding(const debug_track_writer_per_track_rounding &)
```

Явное объявление · строки 295–295

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32686"></a>

## acl::acl_impl::debug_track_writer_per_track_rounding::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 296 · prototype

```
debug_track_writer_per_track_rounding & acl::acl_impl::debug_track_writer_per_track_rounding::operator =(const debug_track_writer_per_track_rounding &)
```

Явное объявление · строки 296–296

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32687"></a>

## acl::acl_impl::debug_track_writer_per_track_rounding::get_rounding_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/debug_track_writer.h, строка 298 · function

```
sample_rounding_policy acl::acl_impl::debug_track_writer_per_track_rounding::get_rounding_policy(sample_rounding_policy,uint32_t) const
```

AST · строки 298–298

```
298 Возвращает rounding_policy
```

<a id="sym-32688"></a>

## acl::find_linear_interpolation_samples_with_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/interpolation_utils.impl.h, строка 57 · function

```
ACL_IMPL_VERSION_NAMESPACE_BEGIN void acl::find_linear_interpolation_samples_with_duration(uint32_t num_samples,float duration,float sample_time,sample_rounding_policy rounding_policy,sample_looping_policy looping_policy,uint32_t & out_sample_index0,uint32_t & out_sample_index1,float & out_interpolation_alpha)
```

AST · строки 57–118

```
68 Вызывает ACL_ASSERT(duration >= 0.0F && rtm::scalar_is_finite(duration), "Invalid duration: %f", duration)
69 Вызывает ACL_ASSERT(sample_time >= 0.0F && sample_time <= duration, "Invalid sample time: 0.0 <= %f <= %f", sample_time, duration)
70 Вызывает ACL_ASSERT(num_samples > 0, "Invalid num_samples: %u", num_samples)
71 Вызывает ACL_ASSERT(looping_policy != sample_looping_policy::as_compressed, "As compressed looping policy is not supported")
73 Объявляет — const uint32_t last_sample_index = num_samples - 1;
75 Объявляет — float sample_rate;
76 Если (duration == 0.0F)
77   Записывает в sample_rate значение 0.0F
78 Иначе
78   Если (looping_policy == sample_looping_policy::clamp)
79     Записывает в sample_rate значение float(last_sample_index) / duration
80   Иначе
81     Записывает в sample_rate значение float(num_samples) / duration
82 Вызывает ACL_ASSERT(sample_rate >= 0.0F && rtm::scalar_is_finite(sample_rate), "Invalid sample_rate: %f", sample_rate)
84 Объявляет — float sample_index = sample_time * sample_rate;
86 Объявляет — uint32_t sample_index0 = static_cast<uint32_t>(sample_index);
87 Объявляет — const uint32_t next_sample_index = sample_index0 + 1;
89 Объявляет — uint32_t sample_index1;
90 Если (looping_policy == sample_looping_policy::clamp)
92   Записывает в sample_index1 значение (std::min)(next_sample_index, last_sample_index)
93   Вызывает ACL_ASSERT(sample_index0 <= sample_index1 && sample_index1 < num_samples, "Invalid sample indices: 0 <= %u <= %u < %u", sample_index0, sample_index1, num_samples)
95 Иначе
97   Если (sample_index0 > last_sample_index)
100     Вызывает ACL_ASSERT(rtm::scalar_near_equal(sample_time, duration, 0.00001F), "Sampling our repeating first sample with full weight")
101     Записывает в sample_index значение 0.0F
102     Записывает в sample_index0 значение 0
103     Записывает в sample_index1 значение 0
105   Иначе
107     Записывает в sample_index1 значение next_sample_index >= num_samples ? 0 : next_sample_index
108     Вызывает ACL_ASSERT(sample_index0 < num_samples&& sample_index1 < num_samples, "Invalid sample indices: %u, %u, %u", sample_index0, sample_index1, num_samples)
112 Объявляет — const float interpolation_alpha = sample_index - float(sample_index0);
113 Вызывает ACL_ASSERT(interpolation_alpha >= 0.0F && interpolation_alpha <= 1.0F, "Invalid interpolation alpha: 0.0 <= %f <= 1.0", interpolation_alpha)
115 Записывает в out_sample_index0 значение sample_index0
116 Записывает в out_sample_index1 значение sample_index1
117 Записывает в out_interpolation_alpha значение apply_rounding_policy(interpolation_alpha, rounding_policy)
```

<a id="sym-32689"></a>

## acl::find_linear_interpolation_samples_with_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/interpolation_utils.impl.h, строка 127 · function

```
ACL_DEPRECATED ("Specify explicitly the sample_looping_policy, to be removed in v3.0")void acl::find_linear_interpolation_samples_with_duration(uint32_t num_samples,float duration,float sample_time,sample_rounding_policy rounding_policy,uint32_t & out_sample_index0,uint32_t & out_sample_index1,float & out_interpolation_alpha)
```

Передаёт управление find_linear_interpolation_samples_with_duration с аргументами num_samples, duration, sample_time, rounding_policy, sample_looping_policy::clamp, out_sample_index0, out_sample_index1, out_interpolation_alpha. Сам вызов записан как отдельная инструкция.

AST · строки 127–137

```
136 Вызывает find_linear_interpolation_samples_with_duration(num_samples, duration, sample_time, rounding_policy, sample_looping_policy::clamp, out_sample_index0, out_sample_index1, out_interpolation_alpha)
```

<a id="sym-32690"></a>

## acl::find_linear_interpolation_samples_with_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/interpolation_utils.impl.h, строка 143 · function

```
void acl::find_linear_interpolation_samples_with_sample_rate(uint32_t num_samples,float sample_rate,float sample_time,sample_rounding_policy rounding_policy,sample_looping_policy looping_policy,uint32_t & out_sample_index0,uint32_t & out_sample_index1,float & out_interpolation_alpha)
```

AST · строки 143–201

```
154 Вызывает ACL_ASSERT(sample_rate >= 0.0F, "Invalid sample rate: %f", sample_rate)
155 Вызывает ACL_ASSERT(num_samples > 0, "Invalid num_samples: %u", num_samples)
156 Вызывает ACL_ASSERT(looping_policy != sample_looping_policy::as_compressed, "As compressed looping policy is not supported")
165 Объявляет — const uint32_t last_sample_index = num_samples - 1;
167 Объявляет — float sample_index = sample_time * sample_rate;
169 Объявляет — uint32_t sample_index0 = static_cast<uint32_t>(sample_index);
170 Объявляет — const uint32_t next_sample_index = sample_index0 + 1;
172 Объявляет — uint32_t sample_index1;
173 Если (looping_policy == sample_looping_policy::clamp)
175   Записывает в sample_index1 значение (std::min)(next_sample_index, last_sample_index)
176   Вызывает ACL_ASSERT(sample_index0 <= sample_index1 && sample_index1 < num_samples, "Invalid sample indices: 0 <= %u <= %u < %u", sample_index0, sample_index1, num_samples)
178 Иначе
180   Если (sample_index0 > last_sample_index)
183     Вызывает ACL_ASSERT(rtm::scalar_near_equal(sample_time, calculate_finite_duration(num_samples + 1, sample_rate), 0.00001F), "Sampling our repeating first sample with full weight")
184     Записывает в sample_index значение 0.0F
185     Записывает в sample_index0 значение 0
186     Записывает в sample_index1 значение 0
188   Иначе
190     Записывает в sample_index1 значение next_sample_index >= num_samples ? 0 : next_sample_index
191     Вызывает ACL_ASSERT(sample_index0 < num_samples&& sample_index1 < num_samples, "Invalid sample indices: %u, %u, %u", sample_index0, sample_index1, num_samples)
195 Объявляет — const float interpolation_alpha = sample_index - float(sample_index0);
196 Вызывает ACL_ASSERT(interpolation_alpha >= 0.0F && interpolation_alpha <= 1.0F, "Invalid interpolation alpha: 0.0 <= %f <= 1.0", interpolation_alpha)
198 Записывает в out_sample_index0 значение sample_index0
199 Записывает в out_sample_index1 значение sample_index1
200 Записывает в out_interpolation_alpha значение apply_rounding_policy(interpolation_alpha, rounding_policy)
```

<a id="sym-32691"></a>

## acl::find_linear_interpolation_samples_with_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/interpolation_utils.impl.h, строка 208 · function

```
ACL_DEPRECATED ("Specify explicitly the sample_looping_policy, to be removed in v3.0")void acl::find_linear_interpolation_samples_with_sample_rate(uint32_t num_samples,float sample_rate,float sample_time,sample_rounding_policy rounding_policy,uint32_t & out_sample_index0,uint32_t & out_sample_index1,float & out_interpolation_alpha)
```

Передаёт управление find_linear_interpolation_samples_with_sample_rate с аргументами num_samples, sample_rate, sample_time, rounding_policy, sample_looping_policy::clamp, out_sample_index0, out_sample_index1, out_interpolation_alpha. Сам вызов записан как отдельная инструкция.

AST · строки 208–218

```
217 Вызывает find_linear_interpolation_samples_with_sample_rate(num_samples, sample_rate, sample_time, rounding_policy, sample_looping_policy::clamp, out_sample_index0, out_sample_index1, out_interpolation_alpha)
```

<a id="sym-32692"></a>

## acl::find_linear_interpolation_alpha

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/interpolation_utils.impl.h, строка 224 · function

```
float acl::find_linear_interpolation_alpha(float sample_index,uint32_t sample_index0,uint32_t sample_index1,sample_rounding_policy rounding_policy,sample_looping_policy looping_policy)
```

AST · строки 224–253

```
226 Вызывает ACL_ASSERT(sample_index >= 0.0F, "Invalid sample rate: %f", sample_index)
227 Вызывает ACL_ASSERT(looping_policy != sample_looping_policy::as_compressed, "As compressed looping policy is not supported")
228 Операция — (void)looping_policy
230 Если (rounding_policy == sample_rounding_policy::floor)
231   Возвращает 0.0F
232 Иначе
232   Если (rounding_policy == sample_rounding_policy::ceil)
233     Возвращает 1.0F
234   Иначе
234     Если (sample_index0 == sample_index1)
235       Возвращает 0.0F
237 Вызывает ACL_ASSERT(sample_index0 < sample_index1 || (looping_policy == sample_looping_policy::wrap && sample_index1 == 0), "Invalid sample indices: %u >= %u", sample_index0, sample_index1)
239 Объявляет — float interpolation_alpha;
240 Если (sample_index0 < sample_index1)
241   Записывает в interpolation_alpha значение (sample_index - float(sample_index0)) / float(sample_index1 - sample_index0)
242 Иначе
243   Записывает в interpolation_alpha значение (sample_index - float(sample_index0))
245 Вызывает ACL_ASSERT(interpolation_alpha >= 0.0F && interpolation_alpha <= 1.0F, "Invalid interpolation alpha: 0.0 <= %f <= 1.0", interpolation_alpha)
249 Если (rounding_policy == sample_rounding_policy::none || rounding_policy == sample_rounding_policy::per_track)
250   Возвращает interpolation_alpha
251 Иначе
252   Возвращает rtm::scalar_floor(interpolation_alpha + 0.5F)
```

<a id="sym-32693"></a>

## acl::find_linear_interpolation_alpha

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/interpolation_utils.impl.h, строка 256 · function

```
ACL_DEPRECATED ("Specify explicitly the sample_looping_policy, to be removed in v3.0")float acl::find_linear_interpolation_alpha(float sample_index,uint32_t sample_index0,uint32_t sample_index1,sample_rounding_policy rounding_policy)
```

Возвращает результат find_linear_interpolation_alpha с аргументами sample_index, sample_index0, sample_index1, rounding_policy, sample_looping_policy::clamp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает find_linear_interpolation_alpha(sample_index, sample_index0, sample_index1, rounding_policy, sample_looping_policy::clamp)
```

<a id="sym-32694"></a>

## acl::apply_rounding_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/interpolation_utils.impl.h, строка 261 · function

```
float acl::apply_rounding_policy(float interpolation_alpha,sample_rounding_policy policy)
```

AST · строки 261–278

```
263 Выбор ветви — switch (policy)
265   Ветка default
266   Ветка sample_rounding_policy::none
267   Ветка sample_rounding_policy::per_track
270     Возвращает interpolation_alpha
271   Ветка sample_rounding_policy::floor
272     Возвращает 0.0F
273   Ветка sample_rounding_policy::ceil
274     Возвращает 1.0F
275   Ветка sample_rounding_policy::nearest
276     Возвращает rtm::scalar_floor(interpolation_alpha + 0.5F)
```

<a id="sym-32695"></a>

## acl::calculate_num_samples

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/time_utils.impl.h, строка 56 · function

```
ACL_IMPL_VERSION_NAMESPACE_BEGIN uint32_t acl::calculate_num_samples(float duration,float sample_rate)
```

AST · строки 56–69

```
58 Вызывает ACL_ASSERT(duration >= 0.0F, "Invalid duration: %f", duration)
59 Если (duration == 0.0F)
60   Возвращает 0
62 Если (duration == std::numeric_limits<float>::infinity())
63   Возвращает 1
66 Вызывает ACL_ASSERT(sample_rate > 0.0F, "Invalid sample rate: %f", sample_rate)
68 Возвращает safe_static_cast<uint32_t>(rtm::scalar_floor((duration * sample_rate) + 0.5F)) + 1
```

<a id="sym-32696"></a>

## acl::calculate_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/time_utils.impl.h, строка 82 · function

```
float acl::calculate_duration(uint32_t num_samples,float sample_rate)
```

AST · строки 82–93

```
84 Если (num_samples == 0)
85   Возвращает 0.0F
87 Если (num_samples == 1)
88   Возвращает std::numeric_limits<float>::infinity()
91 Вызывает ACL_ASSERT(sample_rate > 0.0F, "Invalid sample rate: %f", sample_rate)
92 Возвращает float(num_samples - 1) / sample_rate
```

<a id="sym-32697"></a>

## acl::calculate_finite_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/time_utils.impl.h, строка 102 · function

```
float acl::calculate_finite_duration(uint32_t num_samples,float sample_rate)
```

AST · строки 102–112

```
106 Если (num_samples <= 1)
107   Возвращает 0.0F
110 Вызывает ACL_ASSERT(sample_rate > 0.0F, "Invalid sample rate: %f", sample_rate)
111 Возвращает float(num_samples - 1) / sample_rate
```

<a id="sym-32698"></a>

## acl::track_desc_scalarf::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_desc.impl.h, строка 44 · function

```
ACL_IMPL_VERSION_NAMESPACE_BEGIN error_result acl::track_desc_scalarf::is_valid() const
```

AST · строки 44–50

```
46 Если (precision < 0.0F || !rtm::scalar_is_finite(precision))
47   Возвращает error_result("Invalid precision")
49 Возвращает error_result()
```

<a id="sym-32699"></a>

## acl::track_desc_transformf::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_desc.impl.h, строка 52 · function

```
error_result acl::track_desc_transformf::is_valid() const
```

AST · строки 52–67

```
54 Если (precision < 0.0F || !rtm::scalar_is_finite(precision))
55   Возвращает error_result("Invalid precision")
57 Если (shell_distance < 0.0F || !rtm::scalar_is_finite(shell_distance))
58   Возвращает error_result("Invalid shell_distance")
60 Если (!rtm::qvv_is_finite(default_value))
61   Возвращает error_result("Invalid default_value must be finite")
63 Если (!rtm::quat_is_normalized(default_value.rotation))
64   Возвращает error_result("Description default_value rotation is not normalized")
66 Возвращает error_result()
```

<a id="sym-32700"></a>

## acl::get_rotation_format_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_formats.impl.h, строка 41 · function

```
ACL_IMPL_VERSION_NAMESPACE_BEGIN const char * acl::get_rotation_format_name(rotation_format8 format)
```

AST · строки 41–50

```
43 Выбор ветви — switch (format)
45   Ветка rotation_format8::quatf_full
45     Возвращает "quatf_full"
46   Ветка rotation_format8::quatf_drop_w_full
46     Возвращает "quatf_drop_w_full"
47   Ветка rotation_format8::quatf_drop_w_variable
47     Возвращает "quatf_drop_w_variable"
48   Ветка default
48     Возвращает "<Invalid>"
```

<a id="sym-32701"></a>

## acl::get_rotation_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_formats.impl.h, строка 52 · function

```
bool acl::get_rotation_format(const char * format,rotation_format8 & out_format)
```

AST · строки 52–86

```
54 Вызывает ACL_ASSERT(format != nullptr, "Rotation format name cannot be null")
55 Если (format == nullptr)
56   Возвращает false
58 Объявляет — const char* quat_128_format = "Quat_128";
59 Объявляет — const char* quatf_full_format = "quatf_full";
60 Если (std::strncmp(format, quat_128_format, std::strlen(quat_128_format)) == 0 || std::strncmp(format, quatf_full_format, std::strlen(quatf_full_format)) == 0)
63   Записывает в out_format значение rotation_format8::quatf_full
64   Возвращает true
67 Объявляет — const char* quatdropw_96_format = "QuatDropW_96";
68 Объявляет — const char* quatf_drop_w_full_format = "quatf_drop_w_full";
69 Если (std::strncmp(format, quatdropw_96_format, std::strlen(quatdropw_96_format)) == 0 || std::strncmp(format, quatf_drop_w_full_format, std::strlen(quatf_drop_w_full_format)) == 0)
72   Записывает в out_format значение rotation_format8::quatf_drop_w_full
73   Возвращает true
76 Объявляет — const char* quatdropw_variable_format = "QuatDropW_Variable";
77 Объявляет — const char* quatf_drop_w_variable_format = "quatf_drop_w_variable";
78 Если (std::strncmp(format, quatdropw_variable_format, std::strlen(quatdropw_variable_format)) == 0 || std::strncmp(format, quatf_drop_w_variable_format, std::strlen(quatf_drop_w_variable_format)) == 0)
81   Записывает в out_format значение rotation_format8::quatf_drop_w_variable
82   Возвращает true
85 Возвращает false
```

<a id="sym-32702"></a>

## acl::get_vector_format_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_formats.impl.h, строка 88 · function

```
const char * acl::get_vector_format_name(vector_format8 format)
```

AST · строки 88–91

```
90 Возвращает format == vector_format8::vector3f_full ? "vector3f_full" : "vector3f_variable"
```

<a id="sym-32703"></a>

## acl::get_vector_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_formats.impl.h, строка 93 · function

```
bool acl::get_vector_format(const char * format,vector_format8 & out_format)
```

AST · строки 93–118

```
95 Вызывает ACL_ASSERT(format != nullptr, "Vector format name cannot be null")
96 Если (format == nullptr)
97   Возвращает false
99 Объявляет — const char* vector3_96_format = "Vector3_96";
100 Объявляет — const char* vector3f_full_format = "vector3f_full";
101 Если (std::strncmp(format, vector3_96_format, std::strlen(vector3_96_format)) == 0 || std::strncmp(format, vector3f_full_format, std::strlen(vector3f_full_format)) == 0)
104   Записывает в out_format значение vector_format8::vector3f_full
105   Возвращает true
108 Объявляет — const char* vector3_variable_format = "Vector3_Variable";
109 Объявляет — const char* vector3f_variable_format = "vector3f_variable";
110 Если (std::strncmp(format, vector3_variable_format, std::strlen(vector3_variable_format)) == 0 || std::strncmp(format, vector3f_variable_format, std::strlen(vector3f_variable_format)) == 0)
113   Записывает в out_format значение vector_format8::vector3f_variable
114   Возвращает true
117 Возвращает false
```

<a id="sym-32704"></a>

## acl::get_rotation_variant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_formats.impl.h, строка 120 · function

```
rotation_variant8 acl::get_rotation_variant(rotation_format8 rotation_format)
```

AST · строки 120–123

```
122 Возвращает rotation_format == rotation_format8::quatf_full ? rotation_variant8::quat : rotation_variant8::quat_drop_w
```

<a id="sym-32705"></a>

## acl::get_highest_variant_precision

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_formats.impl.h, строка 125 · function

```
rotation_format8 acl::get_highest_variant_precision(rotation_variant8 variant)
```

AST · строки 125–128

```
127 Возвращает variant == rotation_variant8::quat ? rotation_format8::quatf_full : rotation_format8::quatf_drop_w_full
```

<a id="sym-32706"></a>

## acl::is_rotation_format_variable

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_formats.impl.h, строка 130 · function

```
bool acl::is_rotation_format_variable(rotation_format8 format)
```

Результат определяет оператор == для левого операнда format и правого операнда rotation_format8::quatf_drop_w_variable.

AST · строки 130–133

```
132 Возвращает format == rotation_format8::quatf_drop_w_variable
```

<a id="sym-32707"></a>

## acl::is_rotation_format_full_precision

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_formats.impl.h, строка 135 · function

```
bool acl::is_rotation_format_full_precision(rotation_format8 format)
```

AST · строки 135–138

```
137 Возвращает format == rotation_format8::quatf_full || format == rotation_format8::quatf_drop_w_full
```

<a id="sym-32708"></a>

## acl::is_vector_format_variable

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_formats.impl.h, строка 140 · function

```
bool acl::is_vector_format_variable(vector_format8 format)
```

Результат определяет оператор == для левого операнда format и правого операнда vector_format8::vector3f_variable.

AST · строки 140–143

```
142 Возвращает format == vector_format8::vector3f_variable
```

<a id="sym-32709"></a>

## acl::is_vector_format_full_precision

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/track_formats.impl.h, строка 145 · function

```
bool acl::is_vector_format_full_precision(vector_format8 format)
```

Результат определяет оператор == для левого операнда format и правого операнда vector_format8::vector3f_full.

AST · строки 145–148

```
147 Возвращает format == vector_format8::vector3f_full
```

<a id="sym-32710"></a>

## acl::acl_impl::get_num_bits_at_bit_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/variable_bit_rates.h, строка 55 · function

```
uint32_t acl::acl_impl::get_num_bits_at_bit_rate(uint32_t bit_rate)
```

AST · строки 55–59

```
57 Вызывает ACL_ASSERT(bit_rate <= k_highest_bit_rate, "Invalid bit rate: %u", bit_rate)
58 Возвращает k_bit_rate_num_bits[bit_rate]
```

<a id="sym-32711"></a>

## acl::acl_impl::is_constant_bit_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/variable_bit_rates.h, строка 62 · function

```
bool acl::acl_impl::is_constant_bit_rate(uint32_t bit_rate)
```

Результат определяет оператор == для левого операнда bit_rate и правого операнда 0.

AST · строки 62–62

```
62 Возвращает bit_rate == 0
```

<a id="sym-32712"></a>

## acl::acl_impl::is_raw_bit_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/impl/variable_bit_rates.h, строка 63 · function

```
bool acl::acl_impl::is_raw_bit_rate(uint32_t bit_rate)
```

Результат определяет оператор == для левого операнда bit_rate и правого операнда k_highest_bit_rate.

AST · строки 63–63

```
63 Возвращает bit_rate == k_highest_bit_rate
```

<a id="sym-32713"></a>

## acl::find_linear_interpolation_samples_with_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/interpolation_utils.h, строка 51 · prototype

```
ACL_IMPL_VERSION_NAMESPACE_BEGIN void acl::find_linear_interpolation_samples_with_duration(uint32_t num_samples,float duration,float sample_time,sample_rounding_policy rounding_policy,sample_looping_policy looping_policy,uint32_t & out_sample_index0,uint32_t & out_sample_index1,float & out_interpolation_alpha)
```

Комментарий исходника

```

Calculates the sample indices and the interpolation required to linearly
interpolate when the samples are uniform.
The returned sample indices are clamped and do not loop.
If the sample rate is available, prefer using find_linear_interpolation_samples_with_sample_rate
instead. It is faster and more accurate.
If the wrap looping policy is used:
- the `num_samples` value must be the actual number of samples
stored in memory, it must not include the artificially repeating first sample.
- the duration value must include the repeating first sample
```

<a id="sym-32714"></a>

## acl::find_linear_interpolation_samples_with_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/interpolation_utils.h, строка 68 · prototype

```
ACL_DEPRECATED ("Specify explicitly the sample_looping_policy, to be removed in v3.0")void acl::find_linear_interpolation_samples_with_duration(uint32_t num_samples,float duration,float sample_time,sample_rounding_policy rounding_policy,uint32_t & out_sample_index0,uint32_t & out_sample_index1,float & out_interpolation_alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-32715"></a>

## acl::find_linear_interpolation_samples_with_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/interpolation_utils.h, строка 81 · prototype

```
void acl::find_linear_interpolation_samples_with_sample_rate(uint32_t num_samples,float sample_rate,float sample_time,sample_rounding_policy rounding_policy,sample_looping_policy looping_policy,uint32_t & out_sample_index0,uint32_t & out_sample_index1,float & out_interpolation_alpha)
```

Комментарий исходника

```

Calculates the sample indices and the interpolation required to linearly
interpolate when the samples are uniform.
The returned sample indices are clamped and do not loop.
```

<a id="sym-32716"></a>

## acl::find_linear_interpolation_samples_with_sample_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/interpolation_utils.h, строка 96 · prototype

```
ACL_DEPRECATED ("Specify explicitly the sample_looping_policy, to be removed in v3.0")void acl::find_linear_interpolation_samples_with_sample_rate(uint32_t num_samples,float sample_rate,float sample_time,sample_rounding_policy rounding_policy,uint32_t & out_sample_index0,uint32_t & out_sample_index1,float & out_interpolation_alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-32717"></a>

## acl::find_linear_interpolation_alpha

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/interpolation_utils.h, строка 109 · prototype

```
float acl::find_linear_interpolation_alpha(float sample_index,uint32_t sample_index0,uint32_t sample_index1,sample_rounding_policy rounding_policy,sample_looping_policy looping_policy)
```

Комментарий исходника

```

Calculates the sample indices and the interpolation required to linearly
interpolate when the samples are uniform.
This function does not support looping.
```

<a id="sym-32718"></a>

## acl::find_linear_interpolation_alpha

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/interpolation_utils.h, строка 116 · prototype

```
ACL_DEPRECATED ("Specify explicitly the sample_looping_policy, to be removed in v3.0")float acl::find_linear_interpolation_alpha(float sample_index,uint32_t sample_index0,uint32_t sample_index1,sample_rounding_policy rounding_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-32719"></a>

## acl::apply_rounding_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/interpolation_utils.h, строка 120 · prototype

```
float acl::apply_rounding_policy(float interpolation_alpha,sample_rounding_policy policy)
```

Комментарий исходника

```

Modify an interpolation alpha value given a sample rounding policy
```

<a id="sym-32720"></a>

## acl::acl_impl::array_iterator_impl::array_iterator_impl

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 47 · function

```
acl::acl_impl::array_iterator_impl::array_iterator_impl(item_ptr_type items,size_t num_items)
```

AST · строки 47–47

```
47 Инициализирует — : m_items(items), m_num_items(num_items)
47 Пустое тело функции.
```

<a id="sym-32721"></a>

## acl::acl_impl::array_iterator_impl::begin

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 49 · function

```
item_ptr_type acl::acl_impl::array_iterator_impl::begin() const
```

AST · строки 49–49

```
49 Возвращает m_items
```

<a id="sym-32722"></a>

## acl::acl_impl::array_iterator_impl::end

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 50 · function

```
item_ptr_type acl::acl_impl::array_iterator_impl::end() const
```

AST · строки 50–50

```
50 Возвращает m_items + m_num_items
```

<a id="sym-32723"></a>

## acl::acl_impl::array_reverse_iterator_impl::array_reverse_iterator_impl

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 63 · function

```
acl::acl_impl::array_reverse_iterator_impl::array_reverse_iterator_impl(item_ptr_type items,size_t num_items)
```

AST · строки 63–63

```
63 Инициализирует — : m_items(items), m_num_items(num_items)
63 Пустое тело функции.
```

<a id="sym-32724"></a>

## acl::acl_impl::array_reverse_iterator_impl::begin

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 65 · function

```
std::reverse_iterator<item_ptr_type> acl::acl_impl::array_reverse_iterator_impl::begin() const
```

AST · строки 65–65

```
65 Возвращает std::reverse_iterator<item_ptr_type>(m_items + m_num_items)
```

<a id="sym-32725"></a>

## acl::acl_impl::array_reverse_iterator_impl::end

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 66 · function

```
std::reverse_iterator<item_ptr_type> acl::acl_impl::array_reverse_iterator_impl::end() const
```

AST · строки 66–66

```
66 Возвращает std::reverse_iterator<item_ptr_type>(m_items)
```

<a id="sym-32726"></a>

## acl::make_iterator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 89 · function

```
array_iterator<item_type> acl::make_iterator(item_type (& items)[num_items])
```

AST · строки 89–92

```
91 Возвращает array_iterator<item_type>(items, num_items)
```

<a id="sym-32727"></a>

## acl::make_iterator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 95 · function

```
const_array_iterator<item_type> acl::make_iterator(item_type const (& items)[num_items])
```

AST · строки 95–98

```
97 Возвращает const_array_iterator<item_type>(items, num_items)
```

<a id="sym-32728"></a>

## acl::make_iterator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 101 · function

```
array_iterator<item_type> acl::make_iterator(item_type * items,size_t num_items)
```

AST · строки 101–104

```
103 Возвращает array_iterator<item_type>(items, num_items)
```

<a id="sym-32729"></a>

## acl::make_iterator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 107 · function

```
const_array_iterator<item_type> acl::make_iterator(const item_type * items,size_t num_items)
```

AST · строки 107–110

```
109 Возвращает const_array_iterator<item_type>(items, num_items)
```

<a id="sym-32730"></a>

## acl::make_reverse_iterator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 119 · function

```
array_reverse_iterator<item_type> acl::make_reverse_iterator(item_type (& items)[num_items])
```

AST · строки 119–122

```
121 Возвращает array_reverse_iterator<item_type>(items, num_items)
```

<a id="sym-32731"></a>

## acl::make_reverse_iterator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 125 · function

```
const_array_reverse_iterator<item_type> acl::make_reverse_iterator(item_type const (& items)[num_items])
```

AST · строки 125–128

```
127 Возвращает const_array_reverse_iterator<item_type>(items, num_items)
```

<a id="sym-32732"></a>

## acl::make_reverse_iterator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 131 · function

```
array_reverse_iterator<item_type> acl::make_reverse_iterator(item_type * items,size_t num_items)
```

AST · строки 131–134

```
133 Возвращает array_reverse_iterator<item_type>(items, num_items)
```

<a id="sym-32733"></a>

## acl::make_reverse_iterator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/iterator.h, строка 137 · function

```
const_array_reverse_iterator<item_type> acl::make_reverse_iterator(const item_type * items,size_t num_items)
```

AST · строки 137–140

```
139 Возвращает const_array_reverse_iterator<item_type>(items, num_items)
```

<a id="sym-32734"></a>

## acl::static_condition::test

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 63 · function

```
bool acl::static_condition::test()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-32735"></a>

## acl::static_condition::test

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 66 · function

```
bool acl::static_condition::test()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-32736"></a>

## acl::is_power_of_two

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 71 · function

```
RTM_FORCE_INLINE bool acl::is_power_of_two(size_t input)
```

AST · строки 71–74

```
73 Возвращает input != 0 && (input & (input - 1)) == 0
```

<a id="sym-32737"></a>

## acl::is_alignment_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 77 · function

```
RTM_FORCE_INLINE bool acl::is_alignment_valid(size_t alignment)
```

AST · строки 77–80

```
79 Возвращает is_power_of_two(alignment) && alignment >= alignof(Type)
```

<a id="sym-32738"></a>

## acl::is_aligned_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 83 · function

```
RTM_FORCE_INLINE bool acl::is_aligned_to(PtrType * value,size_t alignment)
```

AST · строки 83–87

```
85 Вызывает ACL_ASSERT(is_power_of_two(alignment), "Alignment value must be a power of two")
86 Возвращает (acl_impl::bit_cast<intptr_t>(value) & (alignment - 1)) == 0
```

<a id="sym-32739"></a>

## acl::is_aligned_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 90 · function

```
RTM_FORCE_INLINE bool acl::is_aligned_to(IntegralType value,size_t alignment)
```

AST · строки 90–94

```
92 Вызывает ACL_ASSERT(is_power_of_two(alignment), "Alignment value must be a power of two")
93 Возвращает (static_cast<size_t>(value) & (alignment - 1)) == 0
```

<a id="sym-32740"></a>

## acl::is_aligned

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 97 · function

```
RTM_FORCE_INLINE bool acl::is_aligned(PtrType * value)
```

AST · строки 97–100

```
99 Возвращает is_aligned_to(value, alignof(PtrType))
```

<a id="sym-32741"></a>

## acl::align_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 103 · function

```
RTM_FORCE_INLINE PtrType * acl::align_to(PtrType * value,size_t alignment)
```

AST · строки 103–107

```
105 Вызывает ACL_ASSERT(is_power_of_two(alignment), "Alignment value must be a power of two")
106 Возвращает acl_impl::bit_cast<PtrType*>((acl_impl::bit_cast<intptr_t>(value) + (alignment - 1)) & ~(alignment - 1))
```

<a id="sym-32742"></a>

## acl::align_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 110 · function

```
RTM_FORCE_INLINE IntegralType acl::align_to(IntegralType value,size_t alignment)
```

AST · строки 110–114

```
112 Вызывает ACL_ASSERT(is_power_of_two(alignment), "Alignment value must be a power of two")
113 Возвращает static_cast<IntegralType>((static_cast<size_t>(value) + (alignment - 1)) & ~(alignment - 1))
```

<a id="sym-32743"></a>

## acl::get_required_padding

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 117 · function

```
RTM_FORCE_INLINE size_t acl::get_required_padding()
```

AST · строки 117–121

```
120 Возвращает ((sizeof(PreviousMemberType) + (alignof(NextMemberType) - 1)) & ~(alignof(NextMemberType)- 1)) - sizeof(PreviousMemberType)
```

<a id="sym-32744"></a>

## acl::get_array_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 124 · function

```
RTM_FORCE_INLINE size_t acl::get_array_size(ElementType const (&)[num_elements])
```

AST · строки 124–124

```
124 Возвращает num_elements
```

<a id="sym-32745"></a>

## acl::memory_impl::safe_ptr_to_ptr_cast_impl::cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 134 · function

```
RTM_FORCE_INLINE DestPtrType * acl::memory_impl::safe_ptr_to_ptr_cast_impl::cast(SrcType * input)
```

Границы Ctags · строки 134–138

```
136 Вызывает ACL_ASSERT(is_aligned_to(input, alignof(DestPtrType)), "bit_cast would result in an unaligned pointer")
137 Возвращает acl_impl::bit_cast<DestPtrType*>(input)
```

<a id="sym-32746"></a>

## acl::memory_impl::safe_ptr_to_ptr_cast_impl::cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 144 · function

```
RTM_FORCE_INLINE void * acl::memory_impl::safe_ptr_to_ptr_cast_impl::cast(SrcType * input)
```

AST · строки 144–144

```
144 Возвращает input
```

<a id="sym-32747"></a>

## acl::memory_impl::safe_int_to_ptr_cast_impl::cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 150 · function

```
RTM_FORCE_INLINE DestPtrType * acl::memory_impl::safe_int_to_ptr_cast_impl::cast(SrcType input)
```

Границы Ctags · строки 150–154

```
152 Вызывает ACL_ASSERT(is_aligned_to(input, alignof(DestPtrType)), "bit_cast would result in an unaligned pointer")
153 Возвращает acl_impl::bit_cast<DestPtrType*>(static_cast<uintptr_t>(input))
```

<a id="sym-32748"></a>

## acl::memory_impl::safe_int_to_ptr_cast_impl::cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 160 · function

```
RTM_FORCE_INLINE void * acl::memory_impl::safe_int_to_ptr_cast_impl::cast(SrcType input)
```

AST · строки 160–160

```
160 Возвращает acl_impl::bit_cast<void*>(static_cast<uintptr_t>(input))
```

<a id="sym-32749"></a>

## acl::safe_ptr_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 166 · function

```
RTM_FORCE_INLINE dest_ptr_t * acl::safe_ptr_cast(src_ptr_t * input)
```

AST · строки 166–169

```
168 Возвращает memory_impl::safe_ptr_to_ptr_cast_impl<dest_ptr_t, src_ptr_t>::cast(input)
```

<a id="sym-32750"></a>

## acl::safe_ptr_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 173 · function

```
RTM_FORCE_INLINE dest_ptr_t * acl::safe_ptr_cast(src_int_t input)
```

AST · строки 173–176

```
175 Возвращает memory_impl::safe_int_to_ptr_cast_impl<dest_ptr_t, src_int_t>::cast(input)
```

<a id="sym-32751"></a>

## acl::memory_impl::is_static_cast_safe_s::test

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 196 · function

```
RTM_FORCE_INLINE bool acl::memory_impl::is_static_cast_safe_s::test(SrcType input)
```

AST · строки 196–206

```
198 Операция — using SrcRealType = typename safe_underlying_type<SrcType, std::is_enum<SrcType>::value>::type;
200 Если (static_condition<std::is_signed<DstType>::value == std::is_signed<SrcRealType>::value>::test())
201   Возвращает SrcType(DstType(input)) == input
202 Иначе
202   Если (static_condition<std::is_signed<SrcRealType>::value>::test())
203     Возвращает int64_t(input) >= 0 && SrcType(DstType(input)) == input
204   Иначе
205     Возвращает uint64_t(input) <= uint64_t((std::numeric_limits<DstType>::max)())
```

<a id="sym-32752"></a>

## acl::memory_impl::is_static_cast_safe_s::test

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 212 · function

```
RTM_FORCE_INLINE bool acl::memory_impl::is_static_cast_safe_s::test(SrcType input)
```

AST · строки 212–215

```
214 Возвращает SrcType(DstType(input)) == input
```

<a id="sym-32753"></a>

## acl::memory_impl::is_static_cast_safe

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 219 · function

```
RTM_FORCE_INLINE bool acl::memory_impl::is_static_cast_safe(SrcType input)
```

AST · строки 219–223

```
222 Возвращает is_static_cast_safe_s<DstType, SrcType, static_condition<(std::is_floating_point<SrcType>::value || std::is_floating_point<DstType>::value)>::test()>::test(input)
```

<a id="sym-32754"></a>

## acl::safe_static_cast

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 227 · function

```
RTM_FORCE_INLINE DstType acl::safe_static_cast(SrcType input)
```

AST · строки 227–235

```
229 Ветка препроцессора — #if defined(ACL_HAS_ASSERT_CHECKS)
230   Объявляет — const bool is_safe = memory_impl::is_static_cast_safe<DstType, SrcType>(input);
231   Вызывает ACL_ASSERT(is_safe, "Unsafe static cast resulted in data loss")
234 Возвращает static_cast<DstType>(input)
```

<a id="sym-32755"></a>

## acl::add_offset_to_ptr

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 245 · function

```
RTM_FORCE_INLINE OutputPtrType * acl::add_offset_to_ptr(InputPtrType * ptr,offset_type offset)
```

Границы Ctags · строки 245–248

```
247 Возвращает safe_ptr_cast<OutputPtrType>(acl_impl::bit_cast<uintptr_t>(ptr) + offset)
```

<a id="sym-32756"></a>

## acl::byte_swap

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 250 · function

```
RTM_FORCE_INLINE uint16_t acl::byte_swap(uint16_t value)
```

AST · строки 250–261

```
252 Ветка препроцессора — #if defined(RTM_COMPILER_MSVC)
253   Возвращает _byteswap_ushort(value)
254   Ветка препроцессора — #elif defined(__APPLE__)
255     Возвращает OSSwapInt16(value)
256     Ветка препроцессора — #elif defined(RTM_COMPILER_GCC) || defined(RTM_COMPILER_CLANG)
257       Возвращает __builtin_bswap16(value)
258       Ветка препроцессора — #else
259         Возвращает (value & 0x00FF) << 8 | (value & 0xFF00) >> 8
```

<a id="sym-32757"></a>

## acl::byte_swap

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 263 · function

```
RTM_FORCE_INLINE uint32_t acl::byte_swap(uint32_t value)
```

AST · строки 263–276

```
265 Ветка препроцессора — #if defined(RTM_COMPILER_MSVC)
266   Возвращает _byteswap_ulong(value)
267   Ветка препроцессора — #elif defined(__APPLE__)
268     Возвращает OSSwapInt32(value)
269     Ветка препроцессора — #elif defined(RTM_COMPILER_GCC) || defined(RTM_COMPILER_CLANG)
270       Возвращает __builtin_bswap32(value)
271       Ветка препроцессора — #else
272         Записывает в value значение (value & 0x0000FFFF) << 16 | (value & 0xFFFF0000) >> 16
273         Записывает в value значение (value & 0x00FF00FF) << 8 | (value & 0xFF00FF00) >> 8
274         Возвращает value
```

<a id="sym-32758"></a>

## acl::byte_swap

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 278 · function

```
RTM_FORCE_INLINE uint64_t acl::byte_swap(uint64_t value)
```

AST · строки 278–292

```
280 Ветка препроцессора — #if defined(RTM_COMPILER_MSVC)
281   Возвращает _byteswap_uint64(value)
282   Ветка препроцессора — #elif defined(__APPLE__)
283     Возвращает OSSwapInt64(value)
284     Ветка препроцессора — #elif defined(RTM_COMPILER_GCC) || defined(RTM_COMPILER_CLANG)
285       Возвращает __builtin_bswap64(value)
286       Ветка препроцессора — #else
287         Записывает в value значение (value & 0x00000000FFFFFFFF) << 32 | (value & 0xFFFFFFFF00000000) >> 32
288         Записывает в value значение (value & 0x0000FFFF0000FFFF) << 16 | (value & 0xFFFF0000FFFF0000) >> 16
289         Записывает в value значение (value & 0x00FF00FF00FF00FF) << 8 | (value & 0xFF00FF00FF00FF00) >> 8
290         Возвращает value
```

<a id="sym-32759"></a>

## acl::memcpy_bits

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 295 · function

```
void acl::memcpy_bits(void * dest,uint64_t dest_bit_offset,const void * src,uint64_t src_bit_offset,uint64_t num_bits_to_copy)
```

AST · строки 295–335

```
297 Если (num_bits_to_copy == 0)
298   Завершает вызов без значения
300 Цикл с условием — while (true)
302   Объявляет — uint64_t src_byte_offset = src_bit_offset / 8;
303   Объявляет — uint32_t src_byte_bit_offset = safe_static_cast<uint32_t>(src_bit_offset % 8);
304   Объявляет — uint64_t dest_byte_offset = dest_bit_offset / 8;
305   Объявляет — uint32_t dest_byte_bit_offset = safe_static_cast<uint32_t>(dest_bit_offset % 8);
307   Объявляет — const uint8_t* src_bytes = add_offset_to_ptr<const uint8_t>(src, src_byte_offset);
308   Объявляет — uint8_t* dest_byte = add_offset_to_ptr<uint8_t>(dest, dest_byte_offset);
311   Объявляет — uint32_t num_bits_dest_remain_in_byte = 8 - dest_byte_bit_offset;
312   Объявляет — uint32_t num_bits_src_remain_in_byte = 8 - src_byte_bit_offset;
313   Объявляет — uint64_t num_bits_copied = std::min<uint64_t>(std::min<uint32_t>(num_bits_dest_remain_in_byte, num_bits_src_remain_in_byte), num_bits_to_copy);
314   Объявляет — uint32_t num_bits_copied_u32 = safe_static_cast<uint32_t>(num_bits_copied);
317   Объявляет — uint32_t dest_shift_offset = dest_byte_bit_offset;
318   Объявляет — uint32_t dest_byte_mask = ~(0xFFU >> dest_shift_offset) | ~(0xFFU << (8 - num_bits_copied_u32 - dest_byte_bit_offset));
320   Объявляет — uint32_t src_shift_offset = 8 - src_byte_bit_offset - num_bits_copied_u32;
321   Объявляет — uint32_t src_byte_mask = 0xFFU >> (8 - num_bits_copied_u32);
322   Объявляет — uint32_t src_insert_shift_offset = 8 - num_bits_copied_u32 - dest_byte_bit_offset;
324   Объявляет — uint32_t partial_dest_value = *dest_byte & dest_byte_mask;
325   Объявляет — uint32_t partial_src_value = (*src_bytes >> src_shift_offset) & src_byte_mask;
326   Записывает в *dest_byte значение safe_static_cast<uint8_t>(partial_dest_value | (partial_src_value << src_insert_shift_offset))
328   Если (num_bits_to_copy <= num_bits_copied)
329     Выходит из ближайшего цикла или switch — break;
331   Обновляет num_bits_to_copy операцией -= с num_bits_copied
332   Обновляет dest_bit_offset операцией += с num_bits_copied
333   Обновляет src_bit_offset операцией += с num_bits_copied
```

<a id="sym-32760"></a>

## acl::unaligned_load

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 338 · function

```
RTM_FORCE_INLINE data_type acl::unaligned_load(const void * input)
```

AST · строки 338–343

```
340 Объявляет — data_type result;
341 Вызывает std::memcpy(&result, input, sizeof(data_type))
342 Возвращает result
```

<a id="sym-32761"></a>

## acl::aligned_load

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 346 · function

```
RTM_FORCE_INLINE data_type acl::aligned_load(const void * input)
```

AST · строки 346–349

```
348 Возвращает *safe_ptr_cast<const data_type>(input)
```

<a id="sym-32762"></a>

## acl::unaligned_write

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 352 · function

```
RTM_FORCE_INLINE void acl::unaligned_write(data_type input,void * output)
```

AST · строки 352–355

```
354 Вызывает std::memcpy(output, &input, sizeof(data_type))
```

<a id="sym-32763"></a>

## acl::memory_prefetch

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/memory_utils.h, строка 358 · function

```
RTM_FORCE_INLINE void acl::memory_prefetch(const void * ptr)
```

AST · строки 358–369

```
360 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
361   Вызывает _mm_prefetch(acl_impl::bit_cast<const char*>(ptr), _MM_HINT_T0)
362   Ветка препроцессора — #elif defined(RTM_COMPILER_GCC) || defined(RTM_COMPILER_CLANG)
363     Вызывает __builtin_prefetch(ptr, 0, 3)
364     Ветка препроцессора — #elif defined(RTM_NEON64_INTRINSICS) && defined(RTM_COMPILER_MSVC)
365       Вызывает __prefetch(ptr)
366       Ветка препроцессора — #else
367         Операция — (void)ptr
```

<a id="sym-32764"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 57 · function

```
acl::ptr_offset::ptr_offset()
```

AST · строки 57–57

```
57 Инициализирует — : m_value(0)
57 Пустое тело функции.
```

<a id="sym-32765"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 62 · function

```
acl::ptr_offset::ptr_offset(uint64_t value)
```

AST · строки 62–62

```
62 Инициализирует — : m_value(safe_static_cast<offset_type>(value))
62 Пустое тело функции.
```

<a id="sym-32766"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 63 · function

```
acl::ptr_offset::ptr_offset(int64_t value)
```

AST · строки 63–63

```
63 Инициализирует — : m_value(safe_static_cast<offset_type>(value))
63 Пустое тело функции.
```

<a id="sym-32767"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 64 · function

```
acl::ptr_offset::ptr_offset(uint32_t value)
```

AST · строки 64–64

```
64 Инициализирует — : m_value(safe_static_cast<offset_type>(value))
64 Пустое тело функции.
```

<a id="sym-32768"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 65 · function

```
acl::ptr_offset::ptr_offset(int32_t value)
```

AST · строки 65–65

```
65 Инициализирует — : m_value(safe_static_cast<offset_type>(value))
65 Пустое тело функции.
```

<a id="sym-32769"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 66 · function

```
acl::ptr_offset::ptr_offset(uint16_t value)
```

AST · строки 66–66

```
66 Инициализирует — : m_value(safe_static_cast<offset_type>(value))
66 Пустое тело функции.
```

<a id="sym-32770"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 67 · function

```
acl::ptr_offset::ptr_offset(int16_t value)
```

AST · строки 67–67

```
67 Инициализирует — : m_value(safe_static_cast<offset_type>(value))
67 Пустое тело функции.
```

<a id="sym-32771"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 68 · function

```
acl::ptr_offset::ptr_offset(uint8_t value)
```

AST · строки 68–68

```
68 Инициализирует — : m_value(safe_static_cast<offset_type>(value))
68 Пустое тело функции.
```

<a id="sym-32772"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 69 · function

```
acl::ptr_offset::ptr_offset(int8_t value)
```

AST · строки 69–69

```
69 Инициализирует — : m_value(safe_static_cast<offset_type>(value))
69 Пустое тело функции.
```

<a id="sym-32773"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 73 · function

```
acl::ptr_offset::ptr_offset(const void * base,const void * ptr)
```

AST · строки 73–73

```
73 Инициализирует — : m_value(safe_static_cast<offset_type>(acl_impl::bit_cast<const uint8_t*>(ptr) - acl_impl::bit_cast<const uint8_t*>(base)))
73 Пустое тело функции.
```

<a id="sym-32774"></a>

## acl::ptr_offset::ptr_offset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 77 · function

```
acl::ptr_offset::ptr_offset(invalid_ptr_offset)
```

AST · строки 77–77

```
77 Инициализирует — : m_value(k_invalid_value)
77 Пустое тело функции.
```

<a id="sym-32775"></a>

## acl::ptr_offset::add_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 82 · function

```
data_type * acl::ptr_offset::add_to(BaseType * ptr) const
```

AST · строки 82–86

```
84 Вызывает ACL_ASSERT(is_valid(), "Invalid ptr_offset!")
85 Возвращает add_offset_to_ptr<data_type>(ptr, m_value)
```

<a id="sym-32776"></a>

## acl::ptr_offset::add_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 91 · function

```
const data_type * acl::ptr_offset::add_to(const BaseType * ptr) const
```

AST · строки 91–95

```
93 Вызывает ACL_ASSERT(is_valid(), "Invalid ptr_offset!")
94 Возвращает add_offset_to_ptr<const data_type>(ptr, m_value)
```

<a id="sym-32777"></a>

## acl::ptr_offset::safe_add_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 100 · function

```
data_type * acl::ptr_offset::safe_add_to(BaseType * ptr) const
```

AST · строки 100–103

```
102 Возвращает is_valid() ? add_offset_to_ptr<data_type>(ptr, m_value) : nullptr
```

<a id="sym-32778"></a>

## acl::ptr_offset::safe_add_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 108 · function

```
const data_type * acl::ptr_offset::safe_add_to(const BaseType * ptr) const
```

AST · строки 108–111

```
110 Возвращает is_valid() ? add_offset_to_ptr<data_type>(ptr, m_value) : nullptr
```

<a id="sym-32779"></a>

## acl::ptr_offset::operator offset_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 115 · function

```
acl::ptr_offset::operator offset_type() const
```

Границы Ctags · строки 115–115

```
115 Возвращает m_value
```

<a id="sym-32780"></a>

## acl::ptr_offset::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/ptr_offset.h, строка 119 · function

```
bool acl::ptr_offset::is_valid() const
```

Результат определяет оператор != для левого операнда m_value и правого операнда k_invalid_value.

AST · строки 119–119

```
119 Возвращает m_value != k_invalid_value
```

<a id="sym-32781"></a>

## acl::ACL_IMPL_ENUM_FLAGS_OPERATORS

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/range_reduction_types.h, строка 64 · function

```
acl::ACL_IMPL_ENUM_FLAGS_OPERATORS(range_reduction_flags8) const
```

Границы Ctags · строки 64–92

```
74 Если (flags == range_reduction_flags8::none)
75   Возвращает "range_reduction::none"
76 Иначе
76   Если (flags == range_reduction_flags8::rotations)
77     Возвращает "range_reduction::rotations"
78   Иначе
78     Если (flags == range_reduction_flags8::translations)
79       Возвращает "range_reduction::translations"
80     Иначе
80       Если (flags == range_reduction_flags8::scales)
81         Возвращает "range_reduction::scales"
82       Иначе
82         Если (flags == (range_reduction_flags8::rotations | range_reduction_flags8::translations))
83           Возвращает "range_reduction::rotations | range_reduction::translations"
84         Иначе
84           Если (flags == (range_reduction_flags8::rotations | range_reduction_flags8::scales))
85             Возвращает "range_reduction::rotations | range_reduction::scales"
86           Иначе
86             Если (flags == (range_reduction_flags8::translations | range_reduction_flags8::scales))
87               Возвращает "range_reduction::translations | range_reduction::scales"
88             Иначе
88               Если (flags == (range_reduction_flags8::rotations | range_reduction_flags8::translations | range_reduction_flags8::scales))
89                 Возвращает "range_reduction::rotations | range_reduction::translations | range_reduction::scales"
90               Иначе
91                 Возвращает "<Invalid>"
```

<a id="sym-32782"></a>

## acl::scope_profiler::scope_profiler

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 47 · prototype

```
acl::scope_profiler::scope_profiler()
```

[Разбор связанной реализации](symbols-0033.md#sym-32791)

Комментарий исходника

```

Creates and starts a scope profiler and automatically starts it.
```

<a id="sym-32783"></a>

## acl::scope_profiler::~scope_profiler

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 51 · prototype

```
acl::scope_profiler::~scope_profiler()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32784"></a>

## acl::scope_profiler::stop

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 55 · prototype

```
void acl::scope_profiler::stop()
```

[Разбор связанной реализации](symbols-0033.md#sym-32792)

Комментарий исходника

```

Manually stops the profiler.
```

<a id="sym-32785"></a>

## acl::scope_profiler::get_elapsed_time

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 59 · function

```
std::chrono::nanoseconds acl::scope_profiler::get_elapsed_time() const
```

AST · строки 59–59

```
59 Возвращает std::chrono::duration_cast<std::chrono::nanoseconds>(m_end_time - m_start_time)
```

<a id="sym-32786"></a>

## acl::scope_profiler::get_elapsed_microseconds

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 63 · function

```
double acl::scope_profiler::get_elapsed_microseconds() const
```

AST · строки 63–63

```
63 Возвращает std::chrono::duration<double, std::chrono::microseconds::period>(get_elapsed_time()).count()
```

<a id="sym-32787"></a>

## acl::scope_profiler::get_elapsed_milliseconds

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 67 · function

```
double acl::scope_profiler::get_elapsed_milliseconds() const
```

AST · строки 67–67

```
67 Возвращает std::chrono::duration<double, std::chrono::milliseconds::period>(get_elapsed_time()).count()
```

<a id="sym-32788"></a>

## acl::scope_profiler::get_elapsed_seconds

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 71 · function

```
double acl::scope_profiler::get_elapsed_seconds() const
```

AST · строки 71–71

```
71 Возвращает std::chrono::duration<double, std::chrono::seconds::period>(get_elapsed_time()).count()
```

<a id="sym-32789"></a>

## acl::scope_profiler::scope_profiler

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 74 · prototype

```
acl::scope_profiler::scope_profiler(const scope_profiler &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32790"></a>

## acl::scope_profiler::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 75 · prototype

```
scope_profiler & acl::scope_profiler::operator =(const scope_profiler &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32791"></a>

## acl::scope_profiler::scope_profiler

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 86 · function

```
acl::scope_profiler::scope_profiler()
```

AST · строки 86–89

```
88 Записывает в m_start_time значение m_end_time = std::chrono::high_resolution_clock::now()
```

<a id="sym-32792"></a>

## acl::scope_profiler::stop

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/scope_profiler.h, строка 91 · function

```
void acl::scope_profiler::stop()
```

AST · строки 91–95

```
93 Если (m_start_time == m_end_time)
94   Записывает в m_end_time значение std::chrono::high_resolution_clock::now()
```

<a id="sym-32793"></a>

## acl::string::string

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 49 · function

```
acl::string::string()
```

AST · строки 49–49

```
49 Инициализирует — : m_allocator(nullptr), m_c_str(nullptr)
49 Пустое тело функции.
```

<a id="sym-32794"></a>

## acl::string::string

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 51 · function

```
acl::string::string(iallocator & allocator,const char * c_str,size_t length)
```

AST · строки 51–69

```
52 Инициализирует — : m_allocator(&allocator)
54 Если (length > 0)
56   Ветка препроцессора — #if defined(ACL_HAS_ASSERT_CHECKS) && !defined(NDEBUG)
57     Цикл — for (size_t i = 0; i < length; ++i)
58       Вызывает ACL_ASSERT(c_str[i] != '\0', "String cannot contain NULL terminators")
61   Записывает в m_c_str значение allocate_type_array<char>(allocator, length + 1)
62   Вызывает std::memcpy(m_c_str, c_str, length)
63   Записывает в m_c_str[length] значение '\0'
65 Иначе
67   Записывает в m_c_str значение nullptr
```

<a id="sym-32795"></a>

## acl::string::string

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 71 · function

```
acl::string::string(iallocator & allocator,const char * c_str)
```

AST · строки 71–73

```
72 Инициализирует — : string(allocator, c_str, c_str != nullptr ? std::strlen(c_str) : 0)
73 Пустое тело функции.
```

<a id="sym-32796"></a>

## acl::string::string

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 75 · function

```
acl::string::string(iallocator & allocator,const string & str)
```

AST · строки 75–77

```
76 Инициализирует — : string(allocator, str.c_str(), str.size())
77 Пустое тело функции.
```

<a id="sym-32797"></a>

## acl::string::~string

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 79 · function

```
acl::string::~string()
```

AST · строки 79–83

```
81 Если (m_c_str != nullptr)
82   Вызывает deallocate_type_array(*m_allocator, m_c_str, std::strlen(m_c_str) + 1)
```

<a id="sym-32798"></a>

## acl::string::string

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 86 · prototype

```
acl::string::string(const string &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32799"></a>

## acl::string::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 87 · prototype

```
string & acl::string::operator =(const string &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32800"></a>

## acl::string::string

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 89 · function

```
acl::string::string(string && other)
```

AST · строки 89–94

```
90 Инициализирует — : m_allocator(other.m_allocator) , m_c_str(other.m_c_str)
93 Операция — new(&other) string()
```

<a id="sym-32801"></a>

## acl::string::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 96 · function

```
string & acl::string::operator =(string && other)
```

Границы Ctags · строки 96–101

```
98 Вызывает std::swap(m_allocator, other.m_allocator)
99 Вызывает std::swap(m_c_str, other.m_c_str)
100 Возвращает *this
```

<a id="sym-32802"></a>

## acl::string::operator ==

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 103 · function

```
bool acl::string::operator ==(const char * c_str) const
```

AST · строки 103–114

```
105 Объявляет — const size_t this_length = m_c_str == nullptr ? 0 : std::strlen(m_c_str);
106 Объявляет — const size_t other_length = c_str == nullptr ? 0 : std::strlen(c_str);
107 Если (this_length != other_length)
108   Возвращает false
110 Если (this_length == 0)
111   Возвращает true
113 Возвращает std::memcmp(m_c_str, c_str, other_length) == 0
```

<a id="sym-32803"></a>

## acl::string::operator !=

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 116 · function

```
bool acl::string::operator !=(const char * c_str) const
```

AST · строки 116–116

```
116 Возвращает !(*this == c_str)
```

<a id="sym-32804"></a>

## acl::string::operator ==

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 118 · function

```
bool acl::string::operator ==(const string & other) const
```

AST · строки 118–118

```
118 Возвращает (*this == other.c_str())
```

<a id="sym-32805"></a>

## acl::string::operator !=

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 119 · function

```
bool acl::string::operator !=(const string & other) const
```

AST · строки 119–119

```
119 Возвращает !(*this == other.c_str())
```

<a id="sym-32806"></a>

## acl::string::get_allocator

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 123 · function

```
iallocator * acl::string::get_allocator() const
```

AST · строки 123–123

```
123 Возвращает m_allocator
```

<a id="sym-32807"></a>

## acl::string::get_copy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 128 · function

```
string acl::string::get_copy() const
```

AST · строки 128–134

```
130 Если (m_c_str == nullptr)
131   Возвращает string()
133 Возвращает string(*m_allocator, m_c_str, std::strlen(m_c_str))
```

<a id="sym-32808"></a>

## acl::string::get_copy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 139 · function

```
string acl::string::get_copy(iallocator & allocator) const
```

AST · строки 139–145

```
141 Если (m_c_str == nullptr)
142   Возвращает string()
144 Возвращает string(allocator, m_c_str, std::strlen(m_c_str))
```

<a id="sym-32809"></a>

## acl::string::c_str

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 147 · function

```
const char * acl::string::c_str() const
```

AST · строки 147–147

```
147 Возвращает m_c_str != nullptr ? m_c_str : ""
```

<a id="sym-32810"></a>

## acl::string::size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 148 · function

```
size_t acl::string::size() const
```

AST · строки 148–148

```
148 Возвращает m_c_str != nullptr ? std::strlen(m_c_str) : 0
```

<a id="sym-32811"></a>

## acl::string::empty

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/string.h, строка 149 · function

```
bool acl::string::empty() const
```

AST · строки 149–149

```
149 Возвращает m_c_str != nullptr ? (m_c_str[0] == '\0') : true
```

<a id="sym-32812"></a>

## acl::calculate_num_samples

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/time_utils.h, строка 49 · prototype

```
ACL_IMPL_VERSION_NAMESPACE_BEGIN uint32_t acl::calculate_num_samples(float duration,float sample_rate)
```

Комментарий исходника

```

Calculate the number of samples present from a duration and sample rate.
Conceptually, a clip with 1 sample at any sample rate has a single static
pose and as such no definite duration. A clip with 2 samples at 30 FPS
has a sample at time 0.0 and another at time 1/30s for a duration of 1/30s.
We consider a 0.0 duration as having no samples, an infinite duration as
having 1 sample, and otherwise having at least 1 sample.
This does not account for the repeating first sample when the wrap
looping policy is used.
See `sample_looping_policy` for details.
```

<a id="sym-32813"></a>

## acl::calculate_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/time_utils.h, строка 62 · prototype

```
float acl::calculate_duration(uint32_t num_samples,float sample_rate)
```

Комментарий исходника

```

Calculate a clip duration from its number of samples and sample rate.
Conceptually, a clip with 1 sample at any sample rate has a single static
pose and as such no definite duration. A clip with 2 samples at 30 FPS
has a sample at time 0.0 and another at time 1/30s for a duration of 1/30s.
We consider a 0.0 duration as having no samples, an infinite duration as
having 1 sample, and otherwise having at least 1 sample.
This does not account for the repeating first sample when the wrap
looping policy is used.
See `sample_looping_policy` for details.
```

<a id="sym-32814"></a>

## acl::calculate_finite_duration

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/time_utils.h, строка 71 · prototype

```
float acl::calculate_finite_duration(uint32_t num_samples,float sample_rate)
```

Комментарий исходника

```

Calculate a clip duration from its number of samples and sample rate
and returns a finite duration suitable for clamping.
This does not account for the repeating first sample when the wrap
looping policy is used.
See `sample_looping_policy` for details.
```

<a id="sym-32815"></a>

## acl::track_desc_scalarf::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_desc.h, строка 71 · prototype

```
error_result acl::track_desc_scalarf::is_valid() const
```

Комментарий исходника

```

Returns whether a scalar track description is valid or not.
It is valid if:
- The precision is positive or zero and finite
```

<a id="sym-32816"></a>

## acl::track_desc_transformf::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_desc.h, строка 167 · prototype

```
error_result acl::track_desc_transformf::is_valid() const
```

Комментарий исходника

```

Returns whether a transform track description is valid or not.
It is valid if:
- The precision is positive or zero and finite
- The shell distance is positive or zero and finite
- The constant rotation threshold angle is positive or zero and finite
- The constant translation threshold is positive or zero and finite
- The constant scale threshold is positive or zero and finite
```

<a id="sym-32817"></a>

## acl::track_format8::track_format8

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 78 · function

```
acl::track_format8::track_format8()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-32818"></a>

## acl::track_format8::track_format8

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 79 · function

```
acl::track_format8::track_format8(rotation_format8 format)
```

AST · строки 79–79

```
79 Инициализирует — : rotation(format)
79 Пустое тело функции.
```

<a id="sym-32819"></a>

## acl::track_format8::track_format8

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 80 · function

```
acl::track_format8::track_format8(vector_format8 format)
```

AST · строки 80–80

```
80 Инициализирует — : vector(format)
80 Пустое тело функции.
```

<a id="sym-32820"></a>

## acl::get_rotation_format_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 100 · prototype

```
const char * acl::get_rotation_format_name(rotation_format8 format)
```

Реализация для этой записи пока не установлена.

<a id="sym-32821"></a>

## acl::get_rotation_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 102 · prototype

```
bool acl::get_rotation_format(const char * format,rotation_format8 & out_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-32822"></a>

## acl::get_vector_format_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 104 · prototype

```
const char * acl::get_vector_format_name(vector_format8 format)
```

Реализация для этой записи пока не установлена.

<a id="sym-32823"></a>

## acl::get_vector_format

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 106 · prototype

```
bool acl::get_vector_format(const char * format,vector_format8 & out_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-32824"></a>

## acl::get_rotation_variant

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 108 · prototype

```
rotation_variant8 acl::get_rotation_variant(rotation_format8 rotation_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-32825"></a>

## acl::get_highest_variant_precision

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 110 · prototype

```
rotation_format8 acl::get_highest_variant_precision(rotation_variant8 variant)
```

Реализация для этой записи пока не установлена.

<a id="sym-32826"></a>

## acl::is_rotation_format_variable

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 112 · prototype

```
bool acl::is_rotation_format_variable(rotation_format8 format)
```

Реализация для этой записи пока не установлена.

<a id="sym-32827"></a>

## acl::is_rotation_format_full_precision

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 114 · prototype

```
bool acl::is_rotation_format_full_precision(rotation_format8 format)
```

Реализация для этой записи пока не установлена.

<a id="sym-32828"></a>

## acl::is_vector_format_variable

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 116 · prototype

```
bool acl::is_vector_format_variable(vector_format8 format)
```

Реализация для этой записи пока не установлена.

<a id="sym-32829"></a>

## acl::is_vector_format_full_precision

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_formats.h, строка 118 · prototype

```
bool acl::is_vector_format_full_precision(vector_format8 format)
```

Реализация для этой записи пока не установлена.

<a id="sym-32830"></a>

## acl::track_traits::load_as_vector

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_traits.h, строка 65 · function

```
rtm::vector4f RTM_SIMD_CALL acl::track_traits::load_as_vector(const sample_type * ptr)
```

Возвращает результат rtm::vector_set с аргументами *ptr, 0.0F, 0.0F, 0.0F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает rtm::vector_set(*ptr, 0.0F, 0.0F, 0.0F)
```

<a id="sym-32831"></a>

## acl::track_traits::load_as_vector

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_traits.h, строка 76 · function

```
rtm::vector4f RTM_SIMD_CALL acl::track_traits::load_as_vector(const sample_type * ptr)
```

Возвращает результат rtm::vector_load2 с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает rtm::vector_load2(ptr)
```

<a id="sym-32832"></a>

## acl::track_traits::load_as_vector

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_traits.h, строка 87 · function

```
rtm::vector4f RTM_SIMD_CALL acl::track_traits::load_as_vector(const sample_type * ptr)
```

Возвращает результат rtm::vector_load3 с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает rtm::vector_load3(ptr)
```

<a id="sym-32833"></a>

## acl::track_traits::load_as_vector

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_traits.h, строка 98 · function

```
rtm::vector4f RTM_SIMD_CALL acl::track_traits::load_as_vector(const sample_type * ptr)
```

Возвращает результат rtm::vector_load с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает rtm::vector_load(ptr)
```

<a id="sym-32834"></a>

## acl::track_traits::load_as_vector

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_traits.h, строка 109 · function

```
rtm::vector4f RTM_SIMD_CALL acl::track_traits::load_as_vector(const sample_type * ptr)
```

AST · строки 109–109

```
109 Возвращает *ptr
```

<a id="sym-32835"></a>

## acl::get_track_type_name

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_types.h, строка 101 · function

```
const char * acl::get_track_type_name(track_type8 type)
```

AST · строки 101–113

```
103 Выбор ветви — switch (type)
105   Ветка track_type8::float1f
105     Возвращает "float1f"
106   Ветка track_type8::float2f
106     Возвращает "float2f"
107   Ветка track_type8::float3f
107     Возвращает "float3f"
108   Ветка track_type8::float4f
108     Возвращает "float4f"
109   Ветка track_type8::vector4f
109     Возвращает "vector4f"
110   Ветка track_type8::qvvf
110     Возвращает "qvvf"
111   Ветка default
111     Возвращает "<Invalid>"
```

<a id="sym-32836"></a>

## acl::get_track_type

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_types.h, строка 118 · function

```
bool acl::get_track_type(const char * type,track_type8 & out_type)
```

AST · строки 118–158

```
121 Объявляет — static const char* k_track_type_names[] = { "float1f", "float2f", "float3f", "float4f", "vector4f", "float1d", "float2d", "float3d", "float4d", "vector4d", "quatf", "quatd", "qvvf", };
141 Операция — static_assert(get_array_size(k_track_type_names) == (size_t)track_type8::qvvf + 1, "Unexpected array size");
143 Вызывает ACL_ASSERT(type != nullptr, "Track type name cannot be null")
144 Если (type == nullptr)
145   Возвращает false
147 Цикл — for (size_t type_index = 0; type_index < get_array_size(k_track_type_names); ++type_index)
149   Объявляет — const char* type_name = k_track_type_names[type_index];
150   Если (std::strncmp(type, type_name, std::strlen(type_name)) == 0)
152     Записывает в out_type значение safe_static_cast<track_type8>(type_index)
153     Возвращает true
157 Возвращает false
```

<a id="sym-32837"></a>

## acl::get_track_category

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_types.h, строка 162 · function

```
track_category8 acl::get_track_category(track_type8 type)
```

AST · строки 162–189

```
165 Объявляет — static constexpr track_category8 k_track_type_to_category[] { track_category8::scalarf, // float1f track_category8::scalarf, // float2f track_category8::scalarf, // float3f track_category8::scalarf, // float4f track_category8::scalarf, // vector4f track_category8::scalard, // float1d track_category8::scalard, // float2d track_category8::scalard, // float3d track_category8::scalard, // float4d track_category8::scalard, // vector4d track_category8::transformf, // quatf track_category8::transformd, // quatd track_category8::transformf, // qvvf };
185 Операция — static_assert(get_array_size(k_track_type_to_category) == (size_t)track_type8::qvvf + 1, "Unexpected array size");
187 Вызывает ACL_ASSERT(type <= track_type8::qvvf, "Unexpected track type")
188 Возвращает type <= track_type8::qvvf ? k_track_type_to_category[static_cast<uint32_t>(type)] : track_category8::scalarf
```

<a id="sym-32838"></a>

## acl::get_track_num_sample_elements

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_types.h, строка 193 · function

```
uint32_t acl::get_track_num_sample_elements(track_type8 type)
```

AST · строки 193–220

```
196 Объявляет — static constexpr uint32_t k_track_type_to_num_elements[] { 1, // float1f 2, // float2f 3, // float3f 4, // float4f 4, // vector4f 1, // float1d 2, // float2d 3, // float3d 4, // float4d 4, // vector4d 4, // quatf 4, // quatd 12, // qvvf };
216 Операция — static_assert(get_array_size(k_track_type_to_num_elements) == (size_t)track_type8::qvvf + 1, "Unexpected array size");
218 Вызывает ACL_ASSERT(type <= track_type8::qvvf, "Unexpected track type")
219 Возвращает type <= track_type8::qvvf ? k_track_type_to_num_elements[static_cast<uint32_t>(type)] : 0
```

<a id="sym-32839"></a>

## acl::track_writer::get_rounding_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 96 · function

```
sample_rounding_policy acl::track_writer::get_rounding_policy(sample_rounding_policy seek_policy,uint32_t) const
```

AST · строки 96–96

```
96 Возвращает seek_policy
```

<a id="sym-32840"></a>

## acl::track_writer::write_float1

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 103 · function

```
void RTM_SIMD_CALL acl::track_writer::write_float1(uint32_t track_index,rtm::scalarf_arg0 value)
```

AST · строки 103–107

```
105 Операция — (void)track_index
106 Операция — (void)value
```

<a id="sym-32841"></a>

## acl::track_writer::write_float2

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 111 · function

```
void RTM_SIMD_CALL acl::track_writer::write_float2(uint32_t track_index,rtm::vector4f_arg0 value)
```

AST · строки 111–115

```
113 Операция — (void)track_index
114 Операция — (void)value
```

<a id="sym-32842"></a>

## acl::track_writer::write_float3

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 119 · function

```
void RTM_SIMD_CALL acl::track_writer::write_float3(uint32_t track_index,rtm::vector4f_arg0 value)
```

AST · строки 119–123

```
121 Операция — (void)track_index
122 Операция — (void)value
```

<a id="sym-32843"></a>

## acl::track_writer::write_float4

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 127 · function

```
void RTM_SIMD_CALL acl::track_writer::write_float4(uint32_t track_index,rtm::vector4f_arg0 value)
```

AST · строки 127–131

```
129 Операция — (void)track_index
130 Операция — (void)value
```

<a id="sym-32844"></a>

## acl::track_writer::write_vector4

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 135 · function

```
void RTM_SIMD_CALL acl::track_writer::write_vector4(uint32_t track_index,rtm::vector4f_arg0 value)
```

AST · строки 135–139

```
137 Операция — (void)track_index
138 Операция — (void)value
```

<a id="sym-32845"></a>

## acl::track_writer::get_default_rotation_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 150 · function

```
default_sub_track_mode acl::track_writer::get_default_rotation_mode()
```

AST · строки 150–150

```
150 Возвращает default_sub_track_mode::constant
```

<a id="sym-32846"></a>

## acl::track_writer::get_default_translation_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 151 · function

```
default_sub_track_mode acl::track_writer::get_default_translation_mode()
```

AST · строки 151–151

```
151 Возвращает default_sub_track_mode::constant
```

<a id="sym-32847"></a>

## acl::track_writer::get_default_scale_mode

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 152 · function

```
default_sub_track_mode acl::track_writer::get_default_scale_mode()
```

AST · строки 152–152

```
152 Возвращает default_sub_track_mode::legacy
```

<a id="sym-32848"></a>

## acl::track_writer::get_constant_default_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 156 · function

```
rtm::quatf RTM_SIMD_CALL acl::track_writer::get_constant_default_rotation() const
```

Возвращает результат rtm::quat_identity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает rtm::quat_identity()
```

<a id="sym-32849"></a>

## acl::track_writer::get_constant_default_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 157 · function

```
rtm::vector4f RTM_SIMD_CALL acl::track_writer::get_constant_default_translation() const
```

Возвращает результат rtm::vector_zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает rtm::vector_zero()
```

<a id="sym-32850"></a>

## acl::track_writer::get_constant_default_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 158 · function

```
rtm::vector4f RTM_SIMD_CALL acl::track_writer::get_constant_default_scale() const
```

Возвращает результат rtm::vector_set с аргументами 1.0F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает rtm::vector_set(1.0F)
```

<a id="sym-32851"></a>

## acl::track_writer::get_variable_default_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 162 · function

```
rtm::quatf RTM_SIMD_CALL acl::track_writer::get_variable_default_rotation(uint32_t) const
```

Возвращает результат rtm::quat_identity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает rtm::quat_identity()
```

<a id="sym-32852"></a>

## acl::track_writer::get_variable_default_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 163 · function

```
rtm::vector4f RTM_SIMD_CALL acl::track_writer::get_variable_default_translation(uint32_t) const
```

Возвращает результат rtm::vector_zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает rtm::vector_zero()
```

<a id="sym-32853"></a>

## acl::track_writer::get_variable_default_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 164 · function

```
rtm::vector4f RTM_SIMD_CALL acl::track_writer::get_variable_default_scale(uint32_t) const
```

Возвращает результат rtm::vector_set с аргументами 1.0F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает rtm::vector_set(1.0F)
```

<a id="sym-32854"></a>

## acl::track_writer::skip_all_rotations

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 170 · function

```
bool acl::track_writer::skip_all_rotations()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–170

```
170 Возвращает false
```

<a id="sym-32855"></a>

## acl::track_writer::skip_all_translations

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 171 · function

```
bool acl::track_writer::skip_all_translations()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 171–171

```
171 Возвращает false
```

<a id="sym-32856"></a>

## acl::track_writer::skip_all_scales

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 172 · function

```
bool acl::track_writer::skip_all_scales()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–172

```
172 Возвращает false
```

<a id="sym-32857"></a>

## acl::track_writer::skip_track_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 178 · function

```
bool acl::track_writer::skip_track_rotation(uint32_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 178–178

```
178 Возвращает false
```

<a id="sym-32858"></a>

## acl::track_writer::skip_track_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 179 · function

```
bool acl::track_writer::skip_track_translation(uint32_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–179

```
179 Возвращает false
```

<a id="sym-32859"></a>

## acl::track_writer::skip_track_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 180 · function

```
bool acl::track_writer::skip_track_scale(uint32_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 180–180

```
180 Возвращает false
```

<a id="sym-32860"></a>

## acl::track_writer::write_rotation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 184 · function

```
void RTM_SIMD_CALL acl::track_writer::write_rotation(uint32_t track_index,rtm::quatf_arg0 rotation)
```

AST · строки 184–188

```
186 Операция — (void)track_index
187 Операция — (void)rotation
```

<a id="sym-32861"></a>

## acl::track_writer::write_translation

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 192 · function

```
void RTM_SIMD_CALL acl::track_writer::write_translation(uint32_t track_index,rtm::vector4f_arg0 translation)
```

AST · строки 192–196

```
194 Операция — (void)track_index
195 Операция — (void)translation
```

<a id="sym-32862"></a>

## acl::track_writer::write_scale

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/track_writer.h, строка 200 · function

```
void RTM_SIMD_CALL acl::track_writer::write_scale(uint32_t track_index,rtm::vector4f_arg0 scale)
```

AST · строки 200–204

```
202 Операция — (void)track_index
203 Операция — (void)scale
```

<a id="sym-32863"></a>

## acl::deleter::deleter

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/unique_ptr.h, строка 41 · function

```
acl::deleter::deleter()
```

AST · строки 41–41

```
41 Инициализирует — : m_allocator(nullptr)
41 Пустое тело функции.
```

<a id="sym-32864"></a>

## acl::deleter::deleter

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/unique_ptr.h, строка 42 · function

```
acl::deleter::deleter(iallocator & allocator)
```

AST · строки 42–42

```
42 Инициализирует — : m_allocator(&allocator)
42 Пустое тело функции.
```

<a id="sym-32865"></a>

## acl::deleter::deleter

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/unique_ptr.h, строка 43 · prototype

```
acl::deleter::deleter(const deleter &)
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32866"></a>

## acl::deleter::deleter

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/unique_ptr.h, строка 44 · prototype

```
acl::deleter::deleter(deleter &&)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32867"></a>

## acl::deleter::~deleter

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/unique_ptr.h, строка 45 · prototype

```
acl::deleter::~deleter()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32868"></a>

## acl::deleter::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/unique_ptr.h, строка 46 · prototype

```
deleter & acl::deleter::operator =(const deleter &)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-32869"></a>

## acl::deleter::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/unique_ptr.h, строка 47 · prototype

```
deleter & acl::deleter::operator =(deleter &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-32870"></a>

## acl::deleter::operator ()

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/unique_ptr.h, строка 49 · function

```
void acl::deleter::operator ()(allocated_type * ptr)
```

AST · строки 49–58

```
51 Если (ptr == nullptr)
52   Завершает вызов без значения
54 Если (!std::is_trivially_destructible<allocated_type>::value)
55   Вызывает ptr->~allocated_type()
57 Вызывает m_allocator->deallocate(ptr, sizeof(allocated_type))
```

<a id="sym-32871"></a>

## acl::make_unique

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/unique_ptr.h, строка 65 · function

```
std::unique_ptr<allocated_type,deleter<allocated_type>> acl::make_unique(iallocator & allocator,args &&...arguments)
```

AST · строки 65–70

```
67 Возвращает std::unique_ptr<allocated_type, deleter<allocated_type>>( allocate_type<allocated_type>(allocator, std::forward<args>(arguments)...), deleter<allocated_type>(allocator))
```

<a id="sym-32872"></a>

## acl::make_unique_aligned

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/unique_ptr.h, строка 73 · function

```
std::unique_ptr<allocated_type,deleter<allocated_type>> acl::make_unique_aligned(iallocator & allocator,size_t alignment,args &&...arguments)
```

AST · строки 73–78

```
75 Возвращает std::unique_ptr<allocated_type, deleter<allocated_type>>( allocate_type_aligned<allocated_type>(allocator, alignment, std::forward<args>(arguments)...), deleter<allocated_type>(allocator))
```

<a id="sym-32873"></a>

## acl::get_array_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/variable_bit_rates.h, строка 52 · prototype

```
static_assert (==25,"Expecting 25 bit rates") acl::get_array_size(k_bit_rate_num_bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-32874"></a>

## acl::get_num_bits_at_bit_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/variable_bit_rates.h, строка 55 · function

```
acl::get_num_bits_at_bit_rate(uint32_t bit_rate)
```

AST · строки 55–60

```
57 Вызывает ACL_ASSERT(bit_rate <= 24, "Invalid bit rate: %u", bit_rate)
58 Объявляет — constexpr uint8_t bit_rate_num_bits[] = { 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 32 };
59 Возвращает bit_rate_num_bits[bit_rate]
```

<a id="sym-32875"></a>

## acl::is_constant_bit_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/variable_bit_rates.h, строка 64 · function

```
ACL_DEPRECATED ("Internal implementation detail; to be removed in v3.0")bool acl::is_constant_bit_rate(uint32_t bit_rate)
```

Результат определяет оператор == для левого операнда bit_rate и правого операнда 0.

AST · строки 64–64

```
64 Возвращает bit_rate == 0
```

<a id="sym-32876"></a>

## acl::is_raw_bit_rate

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/core/variable_bit_rates.h, строка 67 · function

```
ACL_DEPRECATED ("Internal implementation detail; to be removed in v3.0")bool acl::is_raw_bit_rate(uint32_t bit_rate)
```

Результат определяет оператор == для левого операнда bit_rate и правого операнда 24.

AST · строки 67–67

```
67 Возвращает bit_rate == 24
```

<a id="sym-32877"></a>

## acl::database_context::database_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 95 · prototype

```
acl::database_context::database_context()
```

Комментарий исходника

```

Constructs a context instance.
```

<a id="sym-32878"></a>

## acl::database_context::~database_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 99 · prototype

```
acl::database_context::~database_context()
```

Комментарий исходника

```

Destructs a context instance.
```

<a id="sym-32879"></a>

## acl::database_context::get_compressed_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 103 · prototype

```
const compressed_database * acl::database_context::get_compressed_database() const
```

Комментарий исходника

```

Returns the compressed database bound to this context instance.
```

<a id="sym-32880"></a>

## acl::database_context::initialize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 109 · prototype

```
bool acl::database_context::initialize(iallocator & allocator,const compressed_database & database)
```

Комментарий исходника

```

Initializes the context instance to a particular compressed database instance.
No streaming can be performed and it is assumed that all the data is present in memory.
Returns whether initialization was successful or not.
```

<a id="sym-32881"></a>

## acl::database_context::initialize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 116 · prototype

```
bool acl::database_context::initialize(iallocator & allocator,const compressed_database & database,database_streamer & medium_tier_streamer,database_streamer & low_tier_streamer)
```

Комментарий исходника

```

Initializes the context instance to a particular compressed database instance.
The streamer instances will be used to issue IO stream in/out requests.
If a tier is stripped, the null_database_streamer can be used.
Returns whether initialization was successful or not.
```

<a id="sym-32882"></a>

## acl::database_context::is_initialized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 120 · prototype

```
bool acl::database_context::is_initialized() const
```

Комментарий исходника

```

Returns true if this context instance is bound to a compressed database instance, false otherwise.
```

<a id="sym-32883"></a>

## acl::database_context::reset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 125 · prototype

```
void acl::database_context::reset()
```

Комментарий исходника

```

Resets the context instance to its default constructed state. If the context was
currently bound to a database instance, it will no longer be bound to it.
```

<a id="sym-32884"></a>

## acl::database_context::relocated

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 131 · prototype

```
bool acl::database_context::relocated(const compressed_database & database)
```

Комментарий исходника

```

If the bound compressed database instance has relocated elsewhere in memory, this function
rebinds the context to it, avoiding the need to re-initialize it entirely.
Returns whether rebinding was successful or not.
```

<a id="sym-32885"></a>

## acl::database_context::relocated

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 140 · prototype

```
bool acl::database_context::relocated(const compressed_database & database,database_streamer & medium_tier_streamer,database_streamer & low_tier_streamer)
```

Комментарий исходника

```

If the bound compressed database instance has relocated elsewhere in memory, this function
rebinds the context to it, avoiding the need to re-initialize it entirely.
This can also be called if the streamers relocated, it will cause them to be rebound as well.
Assumes that the streamers have retained the same bulk data state as well. If it is
not the case, reset and re-initialize the context.
Returns whether rebinding was successful or not.
```

<a id="sym-32886"></a>

## acl::database_context::is_bound_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 144 · prototype

```
bool acl::database_context::is_bound_to(const compressed_database & database) const
```

Комментарий исходника

```

Returns true if this context instance is bound to the specified database instance, false otherwise.
```

<a id="sym-32887"></a>

## acl::database_context::contains

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 148 · prototype

```
bool acl::database_context::contains(const compressed_tracks & tracks) const
```

Комментарий исходника

```

Returns whether the database bound contains the provided compressed tracks instance data.
```

<a id="sym-32888"></a>

## acl::database_context::is_streamed_in

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 152 · prototype

```
bool acl::database_context::is_streamed_in(quality_tier tier) const
```

Комментарий исходника

```

Returns whether or not we have streamed in any of the database bulk data for the specified tier (medium or low).
```

<a id="sym-32889"></a>

## acl::database_context::is_streaming

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 156 · prototype

```
bool acl::database_context::is_streaming(quality_tier tier) const
```

Комментарий исходника

```

Returns whether or not a streaming request is in flight for the specified tier (medium or low).
```

<a id="sym-32890"></a>

## acl::database_context::stream_in

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 162 · prototype

```
database_stream_request_result acl::database_context::stream_in(quality_tier tier,uint32_t num_chunks_to_stream=~0U)
```

Комментарий исходника

```

Issues a stream in request and returns the current status for the specified tier (medium or low).
By default, every chunk will be streamed in but they can be streamed progressively
by providing a number of chunks.
```

<a id="sym-32891"></a>

## acl::database_context::stream_out

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 168 · prototype

```
database_stream_request_result acl::database_context::stream_out(quality_tier tier,uint32_t num_chunks_to_stream=~0U)
```

Комментарий исходника

```

Issues a stream out request and returns the current status for the specified tier (medium or low).
By default, every chunk will be streamed out but they can be streamed progressively
by providing a number of chunks.
```

<a id="sym-32892"></a>

## acl::database_context::database_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 171 · prototype

```
acl::database_context::database_context(const database_context & other)
```

Явное объявление · строки 171–171

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32893"></a>

## acl::database_context::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database.h, строка 172 · prototype

```
database_context & acl::database_context::operator =(const database_context & other)
```

Явное объявление · строки 172–172

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32894"></a>

## acl::database_settings::version_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_settings.h, строка 55 · function

```
compressed_tracks_version16 acl::database_settings::version_supported()
```

AST · строки 55–55

```
55 Возвращает compressed_tracks_version16::any
```

<a id="sym-32895"></a>

## acl::null_database_settings::version_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_settings.h, строка 63 · function

```
compressed_tracks_version16 acl::null_database_settings::version_supported()
```

AST · строки 63–63

```
63 Возвращает compressed_tracks_version16::none
```

<a id="sym-32896"></a>

## acl::streaming_request::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 64 · function

```
bool acl::streaming_request::is_valid() const
```

Результат определяет оператор != для левого операнда tier и правого операнда quality_tier::highest_importance.

AST · строки 64–64

```
64 Возвращает tier != quality_tier::highest_importance
```

<a id="sym-32897"></a>

## acl::streaming_request::reset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 65 · function

```
void acl::streaming_request::reset()
```

Выполняет присваивание tier из quality_tier::highest_importance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в tier значение quality_tier::highest_importance
```

<a id="sym-32898"></a>

## acl::streaming_request_id::is_valid

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 78 · function

```
bool acl::streaming_request_id::is_valid() const
```

AST · строки 78–78

```
78 Возвращает value != ~0ULL
```

<a id="sym-32899"></a>

## acl::database_streamer::~database_streamer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 100 · prototype

```
acl::database_streamer::~database_streamer()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-32900"></a>

## acl::database_streamer::is_initialized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 104 · prototype

```
bool acl::database_streamer::is_initialized() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-32901"></a>

## acl::database_streamer::get_bulk_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 111 · prototype

```
const uint8_t * acl::database_streamer::get_bulk_data(quality_tier tier) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-32902"></a>

## acl::database_streamer::stream_in

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 123 · prototype

```
void acl::database_streamer::stream_in(uint32_t offset,uint32_t size,bool can_allocate_bulk_data,quality_tier tier,streaming_request_id request_id)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-32903"></a>

## acl::database_streamer::stream_out

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 138 · prototype

```
void acl::database_streamer::stream_out(uint32_t offset,uint32_t size,bool can_deallocate_bulk_data,quality_tier tier,streaming_request_id request_id)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-32904"></a>

## acl::database_streamer::complete

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 143 · prototype

```
void acl::database_streamer::complete(streaming_request_id request_id)
```

Комментарий исходника

```

Signifies that the streamer has completed this streaming request successfully.
The bulk data must be allocated and ready to use.
```

<a id="sym-32905"></a>

## acl::database_streamer::cancel

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 147 · prototype

```
void acl::database_streamer::cancel(streaming_request_id request_id)
```

Комментарий исходника

```

Signifies that the streamer will not complete this streaming request.
```

<a id="sym-32906"></a>

## acl::database_streamer::database_streamer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 153 · prototype

```
acl::database_streamer::database_streamer(streaming_request * requests,uint32_t num_requests)
```

Комментарий исходника

```

Constructs the database streamer.
The provided requests will be used and recycled internally when we stream in/out.
```

<a id="sym-32907"></a>

## acl::database_streamer::bind

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 159 · prototype

```
void acl::database_streamer::bind(acl_impl::database_context_v0 & context)
```

Комментарий исходника

```

Binds this streamer instance to our database context.
The same streamer can be bound multiple times to the same database context.
```

<a id="sym-32908"></a>

## acl::database_streamer::build_request

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/database_streamer.h, строка 164 · prototype

```
streaming_request_id acl::database_streamer::build_request(streaming_action action,quality_tier tier,uint32_t first_chunk_index,uint32_t num_streaming_chunks)
```

Комментарий исходника

```

Finds and builds a new streaming request if we have one to spare, otherwise
the request ID is invalid.
```

<a id="sym-32909"></a>

## acl::acl_impl::calculate_runtime_data_size

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 47 · function

```
uint32_t acl::acl_impl::calculate_runtime_data_size(const compressed_database & database)
```

AST · строки 47–72

```
49 Объявляет — const database_header& header = get_database_header(database);
51 Объявляет — const uint32_t num_medium_chunks = header.num_chunks[0];
52 Объявляет — const uint32_t num_low_chunks = header.num_chunks[1];
53 Объявляет — const uint32_t num_clips = header.num_clips;
54 Объявляет — const uint32_t num_segments = header.num_segments;
56 Объявляет — const bitset_description medium_desc = bitset_description::make_from_num_bits(num_medium_chunks);
57 Объявляет — const bitset_description low_desc = bitset_description::make_from_num_bits(num_low_chunks);
59 Объявляет — const uint32_t medium_bitset_size = medium_desc.get_num_bytes();
60 Объявляет — const uint32_t low_bitset_size = low_desc.get_num_bytes();
62 Объявляет — uint32_t runtime_data_size = 0;
63 Обновляет runtime_data_size операцией += с medium_bitset_size
64 Обновляет runtime_data_size операцией += с medium_bitset_size
65 Обновляет runtime_data_size операцией += с low_bitset_size
66 Обновляет runtime_data_size операцией += с low_bitset_size
67 Записывает в runtime_data_size значение align_to(runtime_data_size, 8)
68 Обновляет runtime_data_size операцией += с num_clips * sizeof(database_runtime_clip_header)
69 Обновляет runtime_data_size операцией += с num_segments * sizeof(database_runtime_segment_header)
71 Возвращает runtime_data_size
```

<a id="sym-32910"></a>

## acl::database_context::database_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 76 · function

```
acl::database_context::database_context()
```

AST · строки 76–81

```
78 Вызывает m_context.reset()
80 Операция — static_assert(offsetof(database_context<database_settings_type>, m_context) == 0, "m_context must be the first data member!");
```

<a id="sym-32911"></a>

## acl::database_context::~database_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 84 · function

```
acl::database_context::~database_context()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает reset()
```

<a id="sym-32912"></a>

## acl::database_context::get_compressed_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 90 · function

```
const compressed_database * acl::database_context::get_compressed_database() const
```

Возвращает результат m_context.get_compressed_database без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает m_context.get_compressed_database()
```

<a id="sym-32913"></a>

## acl::database_context::initialize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 93 · function

```
bool acl::database_context::initialize(iallocator & allocator,const compressed_database & database)
```

AST · строки 93–212

```
95 Объявляет — const bool is_valid = database.is_valid(false).empty();
96 Вызывает ACL_ASSERT(is_valid, "Invalid compressed database instance")
97 Если (!is_valid)
98   Возвращает false
100 Вызывает ACL_ASSERT(database.is_bulk_data_inline(), "Bulk data must be inline when initializing without a streamer")
101 Если (!database.is_bulk_data_inline())
102   Возвращает false
104 Вызывает ACL_ASSERT(!is_initialized(), "Cannot initialize database twice")
105 Если (is_initialized())
106   Возвращает false
108 Записывает в m_context.db значение &database
109 Записывает в m_context.db_hash значение database.get_hash()
110 Записывает в m_context.allocator значение &allocator
111 Записывает в m_context.bulk_data[0] значение database.get_bulk_data(quality_tier::medium_importance)
112 Записывает в m_context.bulk_data[1] значение database.get_bulk_data(quality_tier::lowest_importance)
113 Записывает в m_context.streamers[0] значение m_context.streamers[1] = nullptr
115 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(database);
117 Объявляет — const uint32_t num_medium_chunks = header.num_chunks[0];
118 Объявляет — const uint32_t num_low_chunks = header.num_chunks[1];
120 Объявляет — const bitset_description medium_desc = bitset_description::make_from_num_bits(num_medium_chunks);
121 Объявляет — const bitset_description low_desc = bitset_description::make_from_num_bits(num_low_chunks);
123 Объявляет — const uint32_t medium_bitset_size = medium_desc.get_num_bytes();
124 Объявляет — const uint32_t low_bitset_size = low_desc.get_num_bytes();
128 Объявляет — const uint32_t runtime_data_size = acl_impl::calculate_runtime_data_size(database);
129 Объявляет — uint8_t* runtime_data_buffer = allocate_type_array_aligned<uint8_t>(allocator, runtime_data_size, 16);
132 Вызывает std::memset(runtime_data_buffer, 0, runtime_data_size)
134 Записывает в m_context.loaded_chunks[0] значение acl_impl::bit_cast<uint32_t*>(runtime_data_buffer)
135 Обновляет runtime_data_buffer операцией += с medium_bitset_size
137 Записывает в m_context.streaming_chunks[0] значение acl_impl::bit_cast<uint32_t*>(runtime_data_buffer)
138 Обновляет runtime_data_buffer операцией += с medium_bitset_size
140 Записывает в m_context.loaded_chunks[1] значение acl_impl::bit_cast<uint32_t*>(runtime_data_buffer)
141 Обновляет runtime_data_buffer операцией += с low_bitset_size
143 Записывает в m_context.streaming_chunks[1] значение acl_impl::bit_cast<uint32_t*>(runtime_data_buffer)
144 Обновляет runtime_data_buffer операцией += с low_bitset_size
146 Записывает в m_context.clip_segment_headers значение align_to(runtime_data_buffer, 8)
149 Объявляет — const uint32_t num_clips = header.num_clips;
150 Объявляет — const acl_impl::database_clip_metadata* clip_metadatas = header.get_clip_metadatas();
151 Цикл — for (uint32_t clip_index = 0; clip_index < num_clips; ++clip_index)
153   Объявляет — const acl_impl::database_clip_metadata& clip_metadata = clip_metadatas[clip_index];
154   Объявляет — acl_impl::database_runtime_clip_header* clip_header = clip_metadata.get_clip_header(m_context.clip_segment_headers);
155   Записывает в clip_header->clip_hash значение clip_metadata.clip_hash
159 Объявляет — const acl_impl::database_chunk_description* chunk_descriptions = header.get_chunk_descriptions_medium();
160 Цикл — for (uint32_t chunk_index = 0; chunk_index < num_medium_chunks; ++chunk_index)
162   Объявляет — const acl_impl::database_chunk_description& chunk_description = chunk_descriptions[chunk_index];
163   Объявляет — const acl_impl::database_chunk_header* chunk_header = chunk_description.get_chunk_header(m_context.bulk_data[0]);
164   Вызывает ACL_ASSERT(chunk_header->index == chunk_index, "Unexpected chunk index")
166   Объявляет — const acl_impl::database_chunk_segment_header* chunk_segment_headers = chunk_header->get_segment_headers();
167   Объявляет — const uint32_t num_segments = chunk_header->num_segments;
168   Цикл — for (uint32_t segment_index = 0; segment_index < num_segments; ++segment_index)
170     Объявляет — const acl_impl::database_chunk_segment_header& chunk_segment_header = chunk_segment_headers[segment_index];
172     Ветка препроцессора — #if defined(ACL_HAS_ASSERT_CHECKS)
173       Объявляет — const acl_impl::database_runtime_clip_header* clip_header = chunk_segment_header.get_clip_header(m_context.clip_segment_headers);
174       Вызывает ACL_ASSERT(clip_header->clip_hash == chunk_segment_header.clip_hash, "Unexpected clip hash")
177     Объявляет — acl_impl::database_runtime_segment_header* segment_header = chunk_segment_header.get_segment_header(m_context.clip_segment_headers);
178     Вызывает ACL_ASSERT(segment_header->tier_metadata[0].load(acl_impl::k_memory_order_relaxed) == 0, "Tier metadata should not be initialized")
179     Вызывает segment_header->tier_metadata[0].store((uint64_t(chunk_segment_header.samples_offset) << 32) | chunk_segment_header.sample_indices, acl_impl::k_memory_order_relaxed)
182   Вызывает bitset_set(m_context.loaded_chunks[0], medium_desc, chunk_index, true)
185 Записывает в chunk_descriptions значение header.get_chunk_descriptions_low()
186 Цикл — for (uint32_t chunk_index = 0; chunk_index < num_low_chunks; ++chunk_index)
188   Объявляет — const acl_impl::database_chunk_description& chunk_description = chunk_descriptions[chunk_index];
189   Объявляет — const acl_impl::database_chunk_header* chunk_header = chunk_description.get_chunk_header(m_context.bulk_data[1]);
190   Вызывает ACL_ASSERT(chunk_header->index == chunk_index, "Unexpected chunk index")
192   Объявляет — const acl_impl::database_chunk_segment_header* chunk_segment_headers = chunk_header->get_segment_headers();
193   Объявляет — const uint32_t num_segments = chunk_header->num_segments;
194   Цикл — for (uint32_t segment_index = 0; segment_index < num_segments; ++segment_index)
196     Объявляет — const acl_impl::database_chunk_segment_header& chunk_segment_header = chunk_segment_headers[segment_index];
198     Ветка препроцессора — #if defined(ACL_HAS_ASSERT_CHECKS)
199       Объявляет — const acl_impl::database_runtime_clip_header* clip_header = chunk_segment_header.get_clip_header(m_context.clip_segment_headers);
200       Вызывает ACL_ASSERT(clip_header->clip_hash == chunk_segment_header.clip_hash, "Unexpected clip hash")
203     Объявляет — acl_impl::database_runtime_segment_header* segment_header = chunk_segment_header.get_segment_header(m_context.clip_segment_headers);
204     Вызывает ACL_ASSERT(segment_header->tier_metadata[1].load(acl_impl::k_memory_order_relaxed) == 0, "Tier metadata should not be initialized")
205     Вызывает segment_header->tier_metadata[1].store((uint64_t(chunk_segment_header.samples_offset) << 32) | chunk_segment_header.sample_indices, acl_impl::k_memory_order_relaxed)
208   Вызывает bitset_set(m_context.loaded_chunks[1], low_desc, chunk_index, true)
211 Возвращает true
```

<a id="sym-32914"></a>

## acl::database_context::initialize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 215 · function

```
bool acl::database_context::initialize(iallocator & allocator,const compressed_database & database,database_streamer & medium_tier_streamer,database_streamer & low_tier_streamer)
```

AST · строки 215–288

```
217 Объявляет — const bool is_valid = database.is_valid(false).empty();
218 Вызывает ACL_ASSERT(is_valid, "Invalid compressed database instance")
219 Если (!is_valid)
220   Возвращает false
222 Вызывает ACL_ASSERT(medium_tier_streamer.is_initialized(), "Medium importance tier streamer must be initialized")
223 Если (!medium_tier_streamer.is_initialized())
224   Возвращает false
226 Вызывает ACL_ASSERT(low_tier_streamer.is_initialized(), "Low importance tier streamer must be initialized")
227 Если (!low_tier_streamer.is_initialized())
228   Возвращает false
230 Вызывает ACL_ASSERT(!is_initialized(), "Cannot initialize database twice")
231 Если (is_initialized())
232   Возвращает false
234 Записывает в m_context.db значение &database
235 Записывает в m_context.db_hash значение database.get_hash()
236 Записывает в m_context.allocator значение &allocator
237 Записывает в m_context.bulk_data[0] значение m_context.bulk_data[1] = nullptr
238 Записывает в m_context.streamers[0] значение &medium_tier_streamer
239 Записывает в m_context.streamers[1] значение &low_tier_streamer
241 Вызывает medium_tier_streamer.bind(m_context)
242 Вызывает low_tier_streamer.bind(m_context)
244 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(database);
246 Объявляет — const uint32_t num_medium_chunks = header.num_chunks[0];
247 Объявляет — const uint32_t num_low_chunks = header.num_chunks[1];
249 Объявляет — const bitset_description medium_desc = bitset_description::make_from_num_bits(num_medium_chunks);
250 Объявляет — const bitset_description low_desc = bitset_description::make_from_num_bits(num_low_chunks);
252 Объявляет — const uint32_t medium_bitset_size = medium_desc.get_num_bytes();
253 Объявляет — const uint32_t low_bitset_size = low_desc.get_num_bytes();
257 Объявляет — const uint32_t runtime_data_size = acl_impl::calculate_runtime_data_size(database);
258 Объявляет — uint8_t* runtime_data_buffer = allocate_type_array_aligned<uint8_t>(allocator, runtime_data_size, 16);
261 Вызывает std::memset(runtime_data_buffer, 0, runtime_data_size)
263 Записывает в m_context.loaded_chunks[0] значение acl_impl::bit_cast<uint32_t*>(runtime_data_buffer)
264 Обновляет runtime_data_buffer операцией += с medium_bitset_size
266 Записывает в m_context.streaming_chunks[0] значение acl_impl::bit_cast<uint32_t*>(runtime_data_buffer)
267 Обновляет runtime_data_buffer операцией += с medium_bitset_size
269 Записывает в m_context.loaded_chunks[1] значение acl_impl::bit_cast<uint32_t*>(runtime_data_buffer)
270 Обновляет runtime_data_buffer операцией += с low_bitset_size
272 Записывает в m_context.streaming_chunks[1] значение acl_impl::bit_cast<uint32_t*>(runtime_data_buffer)
273 Обновляет runtime_data_buffer операцией += с low_bitset_size
275 Записывает в m_context.clip_segment_headers значение align_to(runtime_data_buffer, 8)
278 Объявляет — const uint32_t num_clips = header.num_clips;
279 Объявляет — const acl_impl::database_clip_metadata* clip_metadatas = header.get_clip_metadatas();
280 Цикл — for (uint32_t clip_index = 0; clip_index < num_clips; ++clip_index)
282   Объявляет — const acl_impl::database_clip_metadata& clip_metadata = clip_metadatas[clip_index];
283   Объявляет — acl_impl::database_runtime_clip_header* clip_header = clip_metadata.get_clip_header(m_context.clip_segment_headers);
284   Записывает в clip_header->clip_hash значение clip_metadata.clip_hash
287 Возвращает true
```

<a id="sym-32915"></a>

## acl::database_context::is_initialized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 291 · function

```
bool acl::database_context::is_initialized() const
```

Возвращает результат m_context.is_initialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает m_context.is_initialized()
```

<a id="sym-32916"></a>

## acl::database_context::reset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 294 · function

```
void acl::database_context::reset()
```

AST · строки 294–307

```
296 Если (!is_initialized())
297   Завершает вызов без значения
299 Вызывает ACL_ASSERT(!is_streaming(quality_tier::medium_importance), "Behavior is undefined if context is reset while streaming is in progress")
300 Вызывает ACL_ASSERT(!is_streaming(quality_tier::lowest_importance), "Behavior is undefined if context is reset while streaming is in progress")
302 Объявляет — const uint32_t runtime_data_size = acl_impl::calculate_runtime_data_size(*m_context.db);
303 Вызывает deallocate_type_array(*m_context.allocator, acl_impl::bit_cast<uint8_t*>(m_context.loaded_chunks[0]), runtime_data_size)
306 Записывает в m_context.db значение nullptr
```

<a id="sym-32917"></a>

## acl::database_context::relocated

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 310 · function

```
bool acl::database_context::relocated(const compressed_database & database)
```

AST · строки 310–329

```
312 Если (!m_context.is_initialized())
313   Возвращает false
315 Объявляет — const bool is_valid = database.is_valid(false).empty();
316 Вызывает ACL_ASSERT(is_valid, "Invalid compressed database instance")
317 Если (!is_valid)
318   Возвращает false
320 Если (m_context.db_hash != database.get_hash())
321   Возвращает false
324 Записывает в m_context.db значение &database
325 Записывает в m_context.bulk_data[0] значение database.get_bulk_data(quality_tier::medium_importance)
326 Записывает в m_context.bulk_data[1] значение database.get_bulk_data(quality_tier::lowest_importance)
328 Возвращает true
```

<a id="sym-32918"></a>

## acl::database_context::relocated

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 332 · function

```
bool acl::database_context::relocated(const compressed_database & database,database_streamer & medium_tier_streamer,database_streamer & low_tier_streamer)
```

AST · строки 332–354

```
334 Если (!m_context.is_initialized())
335   Возвращает false
337 Объявляет — const bool is_valid = database.is_valid(false).empty();
338 Вызывает ACL_ASSERT(is_valid, "Invalid compressed database instance")
339 Если (!is_valid)
340   Возвращает false
342 Если (m_context.db_hash != database.get_hash())
343   Возвращает false
346 Записывает в m_context.db значение &database
347 Записывает в m_context.streamers[0] значение &medium_tier_streamer
348 Записывает в m_context.streamers[1] значение &low_tier_streamer
350 Вызывает medium_tier_streamer.bind(m_context)
351 Вызывает low_tier_streamer.bind(m_context)
353 Возвращает true
```

<a id="sym-32919"></a>

## acl::database_context::is_bound_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 357 · function

```
bool acl::database_context::is_bound_to(const compressed_database & database) const
```

AST · строки 357–367

```
359 Если (m_context.db != &database)
360   Возвращает false
362 Если (m_context.db_hash != database.get_hash())
363   Возвращает false
366 Возвращает true
```

<a id="sym-32920"></a>

## acl::database_context::contains

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 370 · function

```
bool acl::database_context::contains(const compressed_tracks & tracks) const
```

AST · строки 370–405

```
372 Вызывает ACL_ASSERT(is_initialized(), "Database isn't initialized")
373 Если (!is_initialized())
374   Возвращает false
376 Если (!tracks.has_database())
377   Возвращает false
379 Объявляет — const acl_impl::transform_tracks_header& transform_header = acl_impl::get_transform_tracks_header(tracks);
380 Объявляет — const acl_impl::tracks_database_header* tracks_db_header = transform_header.get_database_header();
381 Вызывает ACL_ASSERT(tracks_db_header != nullptr, "Expected a 'tracks_database_header'")
383 Если (!tracks_db_header->clip_header_offset.is_valid())
384   Возвращает false
386 Объявляет — const uint32_t num_clips = m_context.db->get_num_clips();
387 Объявляет — const uint32_t num_segments = m_context.db->get_num_segments();
389 Объявляет — uint32_t largest_offset = 0;
390 Обновляет largest_offset операцией += с num_clips * sizeof(acl_impl::database_runtime_clip_header)
391 Обновляет largest_offset операцией += с num_segments * sizeof(acl_impl::database_runtime_segment_header)
394 Обновляет largest_offset операцией -= с sizeof(acl_impl::database_runtime_segment_header)
396 Если (tracks_db_header->clip_header_offset > largest_offset)
397   Возвращает false
399 Объявляет — const acl_impl::database_runtime_clip_header* db_clip_header = tracks_db_header->get_clip_header(m_context.clip_segment_headers);
400 Если (db_clip_header->clip_hash != tracks.get_hash())
401   Возвращает false
404 Возвращает true
```

<a id="sym-32921"></a>

## acl::database_context::is_streamed_in

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 408 · function

```
bool acl::database_context::is_streamed_in(quality_tier tier) const
```

AST · строки 408–423

```
410 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "The database does not contain data for the high importance tier, it lives inside compressed_tracks")
411 Вызывает ACL_ASSERT(is_initialized(), "Database isn't initialized")
412 Если (!is_initialized() || tier == quality_tier::highest_importance)
413   Возвращает false
415 Объявляет — const uint32_t num_chunks = m_context.db->get_num_chunks(tier);
416 Объявляет — const bitset_description desc = bitset_description::make_from_num_bits(num_chunks);
417 Объявляет — const uint32_t tier_index = uint32_t(tier) - 1;
419 Объявляет — const uint32_t* loaded_chunks = m_context.loaded_chunks[tier_index];
420 Объявляет — const uint32_t num_loaded_chunks = bitset_count_set_bits(loaded_chunks, desc);
422 Возвращает num_loaded_chunks == num_chunks
```

<a id="sym-32922"></a>

## acl::database_context::is_streaming

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 426 · function

```
bool acl::database_context::is_streaming(quality_tier tier) const
```

AST · строки 426–441

```
428 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "The database does not contain data for the high importance tier, it lives inside compressed_tracks")
429 Вызывает ACL_ASSERT(is_initialized(), "Database isn't initialized")
430 Если (!is_initialized() || tier == quality_tier::highest_importance)
431   Возвращает false
433 Объявляет — const uint32_t num_chunks = m_context.db->get_num_chunks(tier);
434 Объявляет — const bitset_description desc = bitset_description::make_from_num_bits(num_chunks);
435 Объявляет — const uint32_t tier_index = uint32_t(tier) - 1;
437 Объявляет — const uint32_t* streaming_chunks = m_context.streaming_chunks[tier_index];
438 Объявляет — const uint32_t num_streaming_chunks = bitset_count_set_bits(streaming_chunks, desc);
440 Возвращает num_streaming_chunks != 0
```

<a id="sym-32923"></a>

## acl::database_context::stream_in

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 444 · function

```
database_stream_request_result acl::database_context::stream_in(quality_tier tier,uint32_t num_chunks_to_stream)
```

AST · строки 444–523

```
446 Вызывает ACL_ASSERT(is_initialized(), "Database isn't initialized")
447 Если (!is_initialized())
448   Возвращает database_stream_request_result::context_not_initialized
450 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "The database does not contain data for the high importance tier, it lives inside compressed_tracks")
451 Если (tier == quality_tier::highest_importance)
452   Возвращает database_stream_request_result::invalid_database_tier
454 Если (is_streaming(tier))
455   Возвращает database_stream_request_result::streaming_in_progress
457 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(*m_context.db);
458 Объявляет — const acl_impl::database_chunk_description* chunk_descriptions = tier == quality_tier::medium_importance ? header.get_chunk_descriptions_medium() : header.get_chunk_descriptions_low();
460 Объявляет — const uint32_t tier_index = uint32_t(tier) - 1;
462 Объявляет — const uint32_t num_chunks = header.num_chunks[tier_index];
463 Объявляет — const bitset_description desc = bitset_description::make_from_num_bits(num_chunks);
464 Объявляет — const uint32_t max_chunk_size = header.max_chunk_size;
466 Объявляет — uint32_t first_chunk_index = ~0U;
469 Записывает в num_chunks_to_stream значение std::min<uint32_t>(num_chunks_to_stream, num_chunks)
472 Объявляет — const uint32_t num_entries = desc.get_size();
473 Объявляет — const uint32_t* loaded_chunks = m_context.loaded_chunks[tier_index];
474 Цикл — for (uint32_t entry_index = 0; entry_index < num_entries; ++entry_index)
476   Объявляет — const uint32_t maybe_loaded = loaded_chunks[entry_index];
477   Объявляет — const uint32_t num_pending_chunks = count_trailing_zeros(maybe_loaded);
478   Если (num_pending_chunks != 0)
480     Записывает в first_chunk_index значение (entry_index * 32) + (32 - num_pending_chunks)
481     Выходит из ближайшего цикла или switch — break;
485 Если (first_chunk_index == ~0U)
486   Возвращает database_stream_request_result::done
489 Объявляет — const uint64_t last_chunk_index64 = uint64_t(first_chunk_index) + uint64_t(num_chunks_to_stream) - 1;
490 Объявляет — const uint32_t last_chunk_index = last_chunk_index64 >= uint64_t(num_chunks) ? (num_chunks - 1) : uint32_t(last_chunk_index64);
493 Объявляет — const uint32_t num_streaming_chunks = last_chunk_index - first_chunk_index + 1;
495 Если (num_streaming_chunks == 0)
496   Возвращает database_stream_request_result::done
498 Объявляет — database_streamer* streamer = m_context.streamers[tier_index];
500 Объявляет — const streaming_request_id request_id = streamer->build_request(streaming_action::stream_in, tier, first_chunk_index, num_streaming_chunks);
501 Если (!request_id.is_valid())
502   Возвращает database_stream_request_result::no_free_streaming_requests
505 Объявляет — const acl_impl::database_chunk_description& first_chunk_description = chunk_descriptions[first_chunk_index];
506 Объявляет — const uint32_t stream_start_offset = first_chunk_description.offset;
508 Объявляет — const acl_impl::database_chunk_description& last_chunk_description = chunk_descriptions[last_chunk_index];
509 Объявляет — const uint32_t stream_size = ((num_streaming_chunks - 1) * max_chunk_size) + last_chunk_description.size;
512 Объявляет — const uint8_t* bulk_data = m_context.bulk_data[tier_index];
513 Объявляет — const bool can_allocate_bulk_data = bulk_data == nullptr;
516 Объявляет — uint32_t* streaming_chunks = m_context.streaming_chunks[tier_index];
517 Вызывает bitset_set_range(streaming_chunks, desc, first_chunk_index, num_streaming_chunks, true)
520 Вызывает streamer->stream_in(stream_start_offset, stream_size, can_allocate_bulk_data, tier, request_id)
522 Возвращает database_stream_request_result::dispatched
```

<a id="sym-32924"></a>

## acl::database_context::stream_out

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database.impl.h, строка 526 · function

```
database_stream_request_result acl::database_context::stream_out(quality_tier tier,uint32_t num_chunks_to_stream)
```

AST · строки 526–637

```
528 Вызывает ACL_ASSERT(is_initialized(), "Database isn't initialized")
529 Если (!is_initialized())
530   Возвращает database_stream_request_result::context_not_initialized
532 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "The database does not contain data for the high importance tier, it lives inside compressed_tracks")
533 Если (tier == quality_tier::highest_importance)
534   Возвращает database_stream_request_result::invalid_database_tier
536 Если (is_streaming(tier))
537   Возвращает database_stream_request_result::streaming_in_progress
539 Объявляет — const acl_impl::database_header& header = acl_impl::get_database_header(*m_context.db);
540 Объявляет — const acl_impl::database_chunk_description* chunk_descriptions = tier == quality_tier::medium_importance ? header.get_chunk_descriptions_medium() : header.get_chunk_descriptions_low();
542 Объявляет — const uint32_t tier_index = uint32_t(tier) - 1;
544 Объявляет — const uint32_t num_chunks = header.num_chunks[tier_index];
545 Объявляет — const bitset_description desc = bitset_description::make_from_num_bits(num_chunks);
546 Объявляет — const uint32_t max_chunk_size = header.max_chunk_size;
549 Записывает в num_chunks_to_stream значение std::min<uint32_t>(num_chunks_to_stream, num_chunks)
551 Объявляет — uint32_t first_chunk_index = ~0U;
554 Объявляет — const uint32_t num_entries = desc.get_size();
555 Объявляет — const uint32_t* loaded_chunks = m_context.loaded_chunks[tier_index];
556 Цикл — for (uint32_t entry_index = 0; entry_index < num_entries; ++entry_index)
558   Объявляет — const uint32_t maybe_loaded = loaded_chunks[entry_index];
559   Объявляет — const uint32_t num_pending_chunks = count_leading_zeros(maybe_loaded);
560   Если (num_pending_chunks != 32)
562     Записывает в first_chunk_index значение (entry_index * 32) + num_pending_chunks
563     Выходит из ближайшего цикла или switch — break;
567 Если (first_chunk_index == ~0U)
568   Возвращает database_stream_request_result::done
571 Объявляет — const uint64_t last_chunk_index64 = uint64_t(first_chunk_index) + uint64_t(num_chunks_to_stream) - 1;
572 Объявляет — const uint32_t last_chunk_index = last_chunk_index64 >= uint64_t(num_chunks) ? (num_chunks - 1) : uint32_t(last_chunk_index64);
575 Объявляет — const uint32_t num_streaming_chunks = last_chunk_index - first_chunk_index + 1;
577 Если (num_streaming_chunks == 0)
578   Возвращает database_stream_request_result::done
580 Объявляет — database_streamer* streamer = m_context.streamers[tier_index];
582 Объявляет — const streaming_request_id request_id = streamer->build_request(streaming_action::stream_out, tier, first_chunk_index, num_streaming_chunks);
583 Если (!request_id.is_valid())
584   Возвращает database_stream_request_result::no_free_streaming_requests
587 Объявляет — const acl_impl::database_chunk_description& first_chunk_description = chunk_descriptions[first_chunk_index];
588 Объявляет — const uint32_t stream_start_offset = first_chunk_description.offset;
590 Объявляет — const acl_impl::database_chunk_description& last_chunk_description = chunk_descriptions[last_chunk_index];
591 Объявляет — const uint32_t stream_size = ((num_streaming_chunks - 1) * max_chunk_size) + last_chunk_description.size;
594 Объявляет — uint32_t* streaming_chunks = m_context.streaming_chunks[tier_index];
595 Вызывает bitset_set_range(streaming_chunks, desc, first_chunk_index, num_streaming_chunks, true)
597 Объявляет — const uint8_t*& bulk_data_ref = m_context.bulk_data[tier_index];
598 Объявляет — const uint8_t* bulk_data = bulk_data_ref;
599 Вызывает ACL_ASSERT(bulk_data != nullptr, "Bulk data should be allocated when we stream out")
602 Объявляет — const uint32_t num_loaded_chunks = bitset_count_set_bits(loaded_chunks, desc);
603 Объявляет — const bool can_deallocate_bulk_data = num_streaming_chunks == num_loaded_chunks;
604 Если (can_deallocate_bulk_data)
605   Записывает в bulk_data_ref значение nullptr
608 Объявляет — const uint32_t end_chunk_index = first_chunk_index + num_streaming_chunks;
609 Цикл — for (uint32_t chunk_index = first_chunk_index; chunk_index < end_chunk_index; ++chunk_index)
611   Объявляет — const acl_impl::database_chunk_description& chunk_description = chunk_descriptions[chunk_index];
612   Объявляет — const acl_impl::database_chunk_header* chunk_header = chunk_description.get_chunk_header(bulk_data);
613   Вызывает ACL_ASSERT(chunk_header->index == chunk_index, "Unexpected chunk index")
615   Объявляет — const acl_impl::database_chunk_segment_header* chunk_segment_headers = chunk_header->get_segment_headers();
616   Объявляет — const uint32_t num_segments = chunk_header->num_segments;
617   Цикл — for (uint32_t segment_index = 0; segment_index < num_segments; ++segment_index)
619     Объявляет — const acl_impl::database_chunk_segment_header& chunk_segment_header = chunk_segment_headers[segment_index];
621     Ветка препроцессора — #if defined(ACL_HAS_ASSERT_CHECKS)
622       Объявляет — const acl_impl::database_runtime_clip_header* clip_header = chunk_segment_header.get_clip_header(m_context.clip_segment_headers);
623       Вызывает ACL_ASSERT(clip_header->clip_hash == chunk_segment_header.clip_hash, "Unexpected clip hash")
626     Объявляет — acl_impl::database_runtime_segment_header* segment_header = chunk_segment_header.get_segment_header(m_context.clip_segment_headers);
627     Объявляет — const uint64_t tier_metadata = (uint64_t(chunk_segment_header.samples_offset) << 32) | chunk_segment_header.sample_indices;
628     Вызывает ACL_ASSERT(segment_header->tier_metadata[tier_index].load(acl_impl::k_memory_order_relaxed) == tier_metadata, "Database tier metadata should have been initialized")
628     Операция — (void)tier_metadata
629     Вызывает segment_header->tier_metadata[tier_index].store(0, acl_impl::k_memory_order_relaxed)
634 Вызывает streamer->stream_out(stream_start_offset, stream_size, can_deallocate_bulk_data, tier, request_id)
636 Возвращает database_stream_request_result::dispatched
```

<a id="sym-32925"></a>

## acl::acl_impl::database_context_v0::get_compressed_database

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_context.h, строка 76 · function

```
const compressed_database * acl::acl_impl::database_context_v0::get_compressed_database() const
```

AST · строки 76–76

```
76 Возвращает db
```

<a id="sym-32926"></a>

## acl::acl_impl::database_context_v0::get_version

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_context.h, строка 77 · function

```
compressed_tracks_version16 acl::acl_impl::database_context_v0::get_version() const
```

Возвращает результат db->get_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает db->get_version()
```

<a id="sym-32927"></a>

## acl::acl_impl::database_context_v0::is_initialized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_context.h, строка 78 · function

```
bool acl::acl_impl::database_context_v0::is_initialized() const
```

Результат определяет оператор != для левого операнда db и правого операнда nullptr.

AST · строки 78–78

```
78 Возвращает db != nullptr
```

<a id="sym-32928"></a>

## acl::acl_impl::database_context_v0::reset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_context.h, строка 79 · function

```
void acl::acl_impl::database_context_v0::reset()
```

Выполняет присваивание db из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в db значение nullptr
```

<a id="sym-32929"></a>

## acl::acl_impl::offsetof

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_context.h, строка 83 · prototype

```
static_assert (==0,"db pointer needs to be the first member, see initialize_v0") acl::acl_impl::offsetof(database_context_v0,db)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-32930"></a>

## acl::acl_impl::make_request_id

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_streamer.impl.h, строка 45 · function

```
streaming_request_id acl::acl_impl::make_request_id(uint32_t request_index,uint32_t generation_id)
```

AST · строки 45–48

```
47 Возвращает streaming_request_id{ uint64_t(generation_id) << 32 | request_index }
```

<a id="sym-32931"></a>

## acl::acl_impl::get_request_index

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_streamer.impl.h, строка 50 · function

```
uint32_t acl::acl_impl::get_request_index(streaming_request_id request_id)
```

Возвращает результат uint32_t с аргументами request_id.value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает uint32_t(request_id.value)
```

<a id="sym-32932"></a>

## acl::acl_impl::get_generation_id

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_streamer.impl.h, строка 55 · function

```
uint32_t acl::acl_impl::get_generation_id(streaming_request_id request_id)
```

Возвращает результат uint32_t с аргументами request_id.value >> 32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает uint32_t(request_id.value >> 32)
```

<a id="sym-32933"></a>

## acl::acl_impl::execute_request

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_streamer.impl.h, строка 60 · function

```
void acl::acl_impl::execute_request(bool success,database_context_v0 & context,const streaming_request & request)
```

AST · строки 60–136

```
62 Объявляет — const quality_tier tier = request.tier;
63 Объявляет — const uint32_t first_chunk_index = request.first_chunk_index;
64 Объявляет — const uint32_t num_streaming_chunks = request.num_streaming_chunks;
66 Объявляет — const uint32_t num_chunks_ = context.db->get_num_chunks(tier);
67 Объявляет — const bitset_description desc_ = bitset_description::make_from_num_bits(num_chunks_);
68 Объявляет — const uint32_t tier_index_ = uint32_t(tier) - 1;
70 Если (request.action == streaming_action::stream_in)
73   Если (success)
75     Объявляет — const uint8_t*& bulk_data_ref = context.bulk_data[tier_index_];
76     Объявляет — const uint8_t* bulk_data_ = bulk_data_ref;
77     Если (bulk_data_ == nullptr)
80       Объявляет — const database_streamer* streamer_ = context.streamers[tier_index_];
81       Записывает в bulk_data_ значение streamer_->get_bulk_data(tier)
82       Вызывает ACL_ASSERT(bulk_data_ != nullptr, "Bulk data should be allocated when we stream in")
84       Записывает в bulk_data_ref значение bulk_data_
88     Объявляет — const database_header& header_ = get_database_header(*context.db);
89     Объявляет — const database_chunk_description* chunk_descriptions_ = tier == quality_tier::medium_importance ? header_.get_chunk_descriptions_medium() : header_.get_chunk_descriptions_low();
90     Объявляет — const uint32_t end_chunk_index = first_chunk_index + num_streaming_chunks;
91     Цикл — for (uint32_t chunk_index = first_chunk_index; chunk_index < end_chunk_index; ++chunk_index)
93       Объявляет — const database_chunk_description& chunk_description = chunk_descriptions_[chunk_index];
94       Объявляет — const database_chunk_header* chunk_header = chunk_description.get_chunk_header(bulk_data_);
95       Вызывает ACL_ASSERT(chunk_header->index == chunk_index, "Unexpected chunk index")
97       Объявляет — const database_chunk_segment_header* chunk_segment_headers = chunk_header->get_segment_headers();
98       Объявляет — const uint32_t num_segments = chunk_header->num_segments;
99       Цикл — for (uint32_t segment_index = 0; segment_index < num_segments; ++segment_index)
101         Объявляет — const database_chunk_segment_header& chunk_segment_header = chunk_segment_headers[segment_index];
103         Ветка препроцессора — #if defined(ACL_HAS_ASSERT_CHECKS)
104           Объявляет — const database_runtime_clip_header* clip_header = chunk_segment_header.get_clip_header(context.clip_segment_headers);
105           Вызывает ACL_ASSERT(clip_header->clip_hash == chunk_segment_header.clip_hash, "Unexpected clip hash")
108         Объявляет — database_runtime_segment_header* segment_header = chunk_segment_header.get_segment_header(context.clip_segment_headers);
109         Вызывает ACL_ASSERT(segment_header->tier_metadata[tier_index_].load(k_memory_order_relaxed) == 0, "Tier metadata should not be initialized")
110         Вызывает segment_header->tier_metadata[tier_index_].store((uint64_t(chunk_segment_header.samples_offset) << 32) | chunk_segment_header.sample_indices, k_memory_order_relaxed)
115     Объявляет — uint32_t* loaded_chunks_ = context.loaded_chunks[tier_index_];
116     Вызывает bitset_set_range(loaded_chunks_, desc_, first_chunk_index, num_streaming_chunks, true)
120   Объявляет — uint32_t* streaming_chunks_ = context.streaming_chunks[tier_index_];
121   Вызывает bitset_set_range(streaming_chunks_, desc_, first_chunk_index, num_streaming_chunks, false)
123 Иначе
126   Вызывает ACL_ASSERT(success, "Cannot cancel/abort stream out request")
129   Объявляет — uint32_t* loaded_chunks_ = context.loaded_chunks[tier_index_];
130   Вызывает bitset_set_range(loaded_chunks_, desc_, first_chunk_index, num_streaming_chunks, false)
133   Объявляет — uint32_t* streaming_chunks_ = context.streaming_chunks[tier_index_];
134   Вызывает bitset_set_range(streaming_chunks_, desc_, first_chunk_index, num_streaming_chunks, false)
```

<a id="sym-32934"></a>

## acl::database_streamer::database_streamer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_streamer.impl.h, строка 139 · function

```
acl::database_streamer::database_streamer(streaming_request * requests,uint32_t num_requests)
```

AST · строки 139–148

```
140 Инициализирует — : m_context(nullptr) , m_requests(requests) , m_generation_id(0) , m_next_request_index(0) , m_num_requests(num_requests)
146 Вызывает ACL_ASSERT(requests != nullptr, "Requests must be valid")
147 Вызывает ACL_ASSERT(num_requests != 0, "Must have at least one request")
```

<a id="sym-32935"></a>

## acl::database_streamer::complete

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_streamer.impl.h, строка 150 · function

```
void acl::database_streamer::complete(streaming_request_id request_id)
```

AST · строки 150–172

```
152 Объявляет — const uint32_t request_index = acl_impl::get_request_index(request_id);
153 Вызывает ACL_ASSERT(request_index < m_num_requests, "Invalid request index")
154 Если (request_index >= m_num_requests)
155   Завершает вызов без значения
157 Объявляет — const uint32_t generation_id = acl_impl::get_generation_id(request_id);
159 Объявляет — streaming_request& request = m_requests[request_index];
160 Вызывает ACL_ASSERT(request.is_valid(), "Request is invalid")
161 Если (!request.is_valid())
162   Завершает вызов без значения
164 Вызывает ACL_ASSERT(request.generation_id == generation_id, "Unexpected request generation id")
165 Если (request.generation_id != generation_id)
166   Завершает вызов без значения
168 Вызывает acl_impl::execute_request(true, *m_context, request)
171 Вызывает request.reset()
```

<a id="sym-32936"></a>

## acl::database_streamer::cancel

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_streamer.impl.h, строка 174 · function

```
void acl::database_streamer::cancel(streaming_request_id request_id)
```

AST · строки 174–196

```
176 Объявляет — const uint32_t request_index = acl_impl::get_request_index(request_id);
177 Вызывает ACL_ASSERT(request_index < m_num_requests, "Invalid request index")
178 Если (request_index >= m_num_requests)
179   Завершает вызов без значения
181 Объявляет — const uint32_t generation_id = acl_impl::get_generation_id(request_id);
183 Объявляет — streaming_request& request = m_requests[request_index];
184 Вызывает ACL_ASSERT(request.is_valid(), "Request is invalid")
185 Если (!request.is_valid())
186   Завершает вызов без значения
188 Вызывает ACL_ASSERT(request.generation_id == generation_id, "Unexpected request generation id")
189 Если (request.generation_id != generation_id)
190   Завершает вызов без значения
192 Вызывает acl_impl::execute_request(false, *m_context, request)
195 Вызывает request.reset()
```

<a id="sym-32937"></a>

## acl::database_streamer::bind

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_streamer.impl.h, строка 198 · function

```
void acl::database_streamer::bind(acl_impl::database_context_v0 & context)
```

AST · строки 198–202

```
200 Вызывает ACL_ASSERT(m_context == nullptr || m_context == &context, "Streamer cannot be bound to two different database contexts")
201 Записывает в m_context значение &context
```

<a id="sym-32938"></a>

## acl::database_streamer::build_request

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/database_streamer.impl.h, строка 204 · function

```
streaming_request_id acl::database_streamer::build_request(streaming_action action,quality_tier tier,uint32_t first_chunk_index,uint32_t num_streaming_chunks)
```

AST · строки 204–225

```
206 Объявляет — const uint32_t request_index = m_next_request_index;
207 Объявляет — streaming_request& request = m_requests[request_index];
208 Вызывает ACL_ASSERT(request.tier == quality_tier::highest_importance, "Ran out of free requests")
209 Если (request.tier != quality_tier::highest_importance)
210   Возвращает k_invalid_streamer_request_id
213 Записывает в m_next_request_index значение (m_next_request_index + 1) % m_num_requests
216 Объявляет — const uint32_t generation_id = m_generation_id++;
218 Записывает в request.action значение action
219 Записывает в request.tier значение tier
220 Записывает в request.first_chunk_index значение first_chunk_index
221 Записывает в request.num_streaming_chunks значение num_streaming_chunks
222 Записывает в request.generation_id значение generation_id
224 Возвращает acl_impl::make_request_id(request_index, generation_id)
```

<a id="sym-32939"></a>

## acl::debug_database_streamer::debug_database_streamer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/debug_database_streamer.h, строка 50 · function

```
acl::debug_database_streamer::debug_database_streamer(iallocator & allocator,const uint8_t * bulk_data,uint32_t bulk_data_size)
```

AST · строки 50–57

```
51 Инициализирует — : database_streamer(m_requests, k_max_num_requests) , m_allocator(allocator) , m_src_bulk_data(bulk_data) , m_streamed_bulk_data(nullptr) , m_bulk_data_size(bulk_data_size)
56 Пустое тело функции.
```

<a id="sym-32940"></a>

## acl::debug_database_streamer::~debug_database_streamer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/debug_database_streamer.h, строка 59 · function

```
acl::debug_database_streamer::~debug_database_streamer()
```

Передаёт управление deallocate_type_array с аргументами m_allocator, m_streamed_bulk_data, m_bulk_data_size. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает deallocate_type_array(m_allocator, m_streamed_bulk_data, m_bulk_data_size)
```

<a id="sym-32941"></a>

## acl::debug_database_streamer::is_initialized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/debug_database_streamer.h, строка 64 · function

```
bool acl::debug_database_streamer::is_initialized() const
```

AST · строки 64–64

```
64 Возвращает m_bulk_data_size == 0 || m_src_bulk_data != nullptr
```

<a id="sym-32942"></a>

## acl::debug_database_streamer::get_bulk_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/debug_database_streamer.h, строка 66 · function

```
const uint8_t * acl::debug_database_streamer::get_bulk_data(quality_tier tier) const
```

AST · строки 66–71

```
68 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "Cannot stream the highest importance tier")
69 Операция — (void)tier
70 Возвращает m_streamed_bulk_data
```

<a id="sym-32943"></a>

## acl::debug_database_streamer::stream_in

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/debug_database_streamer.h, строка 73 · function

```
void acl::debug_database_streamer::stream_in(uint32_t offset,uint32_t size,bool can_allocate_bulk_data,quality_tier tier,streaming_request_id request_id)
```

AST · строки 73–91

```
75 Вызывает ACL_ASSERT(offset < m_bulk_data_size, "Steam offset is outside of the bulk data range")
76 Вызывает ACL_ASSERT(size <= m_bulk_data_size, "Stream size is larger than the bulk data size")
77 Вызывает ACL_ASSERT(uint64_t(offset) + uint64_t(size) <= uint64_t(m_bulk_data_size), "Streaming request is outside of the bulk data range")
78 Операция — (void)tier
80 Если (can_allocate_bulk_data)
82   Вызывает ACL_ASSERT(m_streamed_bulk_data == nullptr, "Bulk data already allocated")
84   Записывает в m_streamed_bulk_data значение allocate_type_array<uint8_t>(m_allocator, m_bulk_data_size)
86   Вызывает std::memset(m_streamed_bulk_data, 0xCD, m_bulk_data_size)
89 Вызывает std::memcpy(m_streamed_bulk_data + offset, m_src_bulk_data + offset, size)
90 Вызывает complete(request_id)
```

<a id="sym-32944"></a>

## acl::debug_database_streamer::stream_out

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/debug_database_streamer.h, строка 93 · function

```
void acl::debug_database_streamer::stream_out(uint32_t offset,uint32_t size,bool can_deallocate_bulk_data,quality_tier tier,streaming_request_id request_id)
```

AST · строки 93–111

```
95 Вызывает ACL_ASSERT(offset < m_bulk_data_size, "Steam offset is outside of the bulk data range")
96 Вызывает ACL_ASSERT(size <= m_bulk_data_size, "Stream size is larger than the bulk data size")
97 Вызывает ACL_ASSERT(uint64_t(offset) + uint64_t(size) <= uint64_t(m_bulk_data_size), "Streaming request is outside of the bulk data range")
98 Операция — (void)tier
100 Вызывает std::memset(m_streamed_bulk_data + offset, 0xCD, size)
102 Если (can_deallocate_bulk_data)
104   Вызывает ACL_ASSERT(m_streamed_bulk_data != nullptr, "Bulk data already deallocated")
106   Вызывает deallocate_type_array(m_allocator, m_streamed_bulk_data, m_bulk_data_size)
107   Записывает в m_streamed_bulk_data значение nullptr
110 Вызывает complete(request_id)
```

<a id="sym-32945"></a>

## acl::debug_database_streamer::debug_database_streamer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/debug_database_streamer.h, строка 114 · prototype

```
acl::debug_database_streamer::debug_database_streamer(const debug_database_streamer &)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32946"></a>

## acl::debug_database_streamer::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/impl/debug_database_streamer.h, строка 115 · prototype

```
debug_database_streamer & acl::debug_database_streamer::operator =(const debug_database_streamer &)
```

Явное объявление · строки 115–115

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32947"></a>

## acl::null_database_streamer::null_database_streamer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/null_database_streamer.h, строка 49 · function

```
acl::null_database_streamer::null_database_streamer(const uint8_t * bulk_data,uint32_t bulk_data_size)
```

AST · строки 49–55

```
50 Инициализирует — : database_streamer(&m_request, 1) , m_bulk_data(bulk_data) , m_bulk_data_size(bulk_data_size)
54 Вызывает ACL_ASSERT(bulk_data != nullptr, "Bulk data buffer cannot be null")
```

<a id="sym-32948"></a>

## acl::null_database_streamer::is_initialized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/null_database_streamer.h, строка 57 · function

```
bool acl::null_database_streamer::is_initialized() const
```

AST · строки 57–57

```
57 Возвращает m_bulk_data_size == 0 || m_bulk_data != nullptr
```

<a id="sym-32949"></a>

## acl::null_database_streamer::get_bulk_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/null_database_streamer.h, строка 59 · function

```
const uint8_t * acl::null_database_streamer::get_bulk_data(quality_tier tier) const
```

AST · строки 59–64

```
61 Вызывает ACL_ASSERT(tier != quality_tier::highest_importance, "Cannot stream the highest importance tier")
62 Операция — (void)tier
63 Возвращает m_bulk_data
```

<a id="sym-32950"></a>

## acl::null_database_streamer::stream_in

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/null_database_streamer.h, строка 66 · function

```
void acl::null_database_streamer::stream_in(uint32_t offset,uint32_t size,bool can_allocate_bulk_data,quality_tier tier,streaming_request_id request_id)
```

AST · строки 66–77

```
68 Вызывает ACL_ASSERT(offset < m_bulk_data_size, "Steam offset is outside of the bulk data range")
69 Вызывает ACL_ASSERT(size <= m_bulk_data_size, "Stream size is larger than the bulk data size")
70 Вызывает ACL_ASSERT(uint64_t(offset) + uint64_t(size) <= uint64_t(m_bulk_data_size), "Streaming request is outside of the bulk data range")
71 Операция — (void)offset
72 Операция — (void)size
73 Операция — (void)can_allocate_bulk_data
74 Операция — (void)tier
76 Вызывает complete(request_id)
```

<a id="sym-32951"></a>

## acl::null_database_streamer::stream_out

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/null_database_streamer.h, строка 79 · function

```
void acl::null_database_streamer::stream_out(uint32_t offset,uint32_t size,bool can_deallocate_bulk_data,quality_tier tier,streaming_request_id request_id)
```

AST · строки 79–90

```
81 Вызывает ACL_ASSERT(offset < m_bulk_data_size, "Steam offset is outside of the bulk data range")
82 Вызывает ACL_ASSERT(size <= m_bulk_data_size, "Stream size is larger than the bulk data size")
83 Вызывает ACL_ASSERT(uint64_t(offset) + uint64_t(size) <= uint64_t(m_bulk_data_size), "Streaming request is outside of the bulk data range")
84 Операция — (void)offset
85 Операция — (void)size
86 Операция — (void)can_deallocate_bulk_data
87 Операция — (void)tier
89 Вызывает complete(request_id)
```

<a id="sym-32952"></a>

## acl::null_database_streamer::null_database_streamer

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/null_database_streamer.h, строка 93 · prototype

```
acl::null_database_streamer::null_database_streamer(const null_database_streamer &)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32953"></a>

## acl::null_database_streamer::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/database/null_database_streamer.h, строка 94 · prototype

```
null_database_streamer & acl::null_database_streamer::operator =(const null_database_streamer &)
```

Явное объявление · строки 94–94

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32954"></a>

## acl::decompression_context::decompression_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 90 · prototype

```
acl::decompression_context::decompression_context()
```

Комментарий исходника

```

Constructs a context instance.
```

<a id="sym-32955"></a>

## acl::decompression_context::~decompression_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 94 · prototype

```
acl::decompression_context::~decompression_context()
```

Комментарий исходника

```

Destructs a context instance.
```

<a id="sym-32956"></a>

## acl::decompression_context::get_compressed_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 98 · function

```
const compressed_tracks * acl::decompression_context::get_compressed_tracks() const
```

Возвращает результат m_context.get_compressed_tracks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает m_context.get_compressed_tracks()
```

<a id="sym-32957"></a>

## acl::decompression_context::initialize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 103 · prototype

```
bool acl::decompression_context::initialize(const compressed_tracks & tracks)
```

Комментарий исходника

```

Initializes the context instance to a particular compressed tracks instance.
Returns whether initialization was successful or not.
```

<a id="sym-32958"></a>

## acl::decompression_context::initialize

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 108 · prototype

```
bool acl::decompression_context::initialize(const compressed_tracks & tracks,const database_context<db_settings_type> & database)
```

Комментарий исходника

```

Initializes the context instance to a particular compressed tracks instance and its database instance.
Returns whether initialization was successful or not.
```

<a id="sym-32959"></a>

## acl::decompression_context::is_initialized

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 112 · function

```
bool acl::decompression_context::is_initialized() const
```

Возвращает результат m_context.is_initialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает m_context.is_initialized()
```

<a id="sym-32960"></a>

## acl::decompression_context::reset

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 117 · prototype

```
void acl::decompression_context::reset()
```

Комментарий исходника

```

Resets the context instance to its default constructed state. If the context was
currently bound to a compressed tracks instance (and database), it will no longer be bound to anything.
```

<a id="sym-32961"></a>

## acl::decompression_context::relocated

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 123 · prototype

```
bool acl::decompression_context::relocated(const compressed_tracks & tracks)
```

Комментарий исходника

```

If the bound compressed tracks instance has relocated elsewhere in memory, this function
rebinds the context to it, avoiding the need to re-initialize it entirely.
Returns whether rebinding was successful or not.
```

<a id="sym-32962"></a>

## acl::decompression_context::relocated

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 129 · prototype

```
bool acl::decompression_context::relocated(const compressed_tracks & tracks,const database_context<db_settings_type> & database)
```

Комментарий исходника

```

If the bound compressed tracks and database instances have relocated elsewhere in memory, this function
rebinds the context to them, avoiding the need to re-initialize it entirely.
Returns whether rebinding was successful or not.
```

<a id="sym-32963"></a>

## acl::decompression_context::is_dirty

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 134 · prototype

```
ACL_DEPRECATED ("Renamed to is_bound_to, to be removed in v3.0")bool acl::decompression_context::is_dirty(const compressed_tracks & tracks) const
```

Реализация для этой записи пока не установлена.

<a id="sym-32964"></a>

## acl::decompression_context::is_bound_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 138 · prototype

```
bool acl::decompression_context::is_bound_to(const compressed_tracks & tracks) const
```

Комментарий исходника

```

Returns true if this context instance is bound to the specified compressed tracks instance, false otherwise.
```

<a id="sym-32965"></a>

## acl::decompression_context::is_bound_to

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 142 · prototype

```
bool acl::decompression_context::is_bound_to(const compressed_database & database) const
```

Комментарий исходника

```

Returns true if this context instance is bound to the specified database instance, false otherwise.
```

<a id="sym-32966"></a>

## acl::decompression_context::set_looping_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 149 · prototype

```
void acl::decompression_context::set_looping_policy(sample_looping_policy policy)
```

Комментарий исходника

```

Sets the looping policy.
Should only be used when the host runtime requires overriding the default behavior.
By default, `sample_looping_policy::as_compressed` is used which uses `clamp` if
loops were not optimized.
```

<a id="sym-32967"></a>

## acl::decompression_context::get_looping_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 154 · prototype

```
sample_looping_policy acl::decompression_context::get_looping_policy() const
```

Комментарий исходника

```

Gets the current looping policy.
If wrapping is not disabled, this is the policy from the compressed data by default.
```

<a id="sym-32968"></a>

## acl::decompression_context::seek

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 160 · prototype

```
void acl::decompression_context::seek(float sample_time,sample_rounding_policy rounding_policy)
```

Комментарий исходника

```

Seeks within the compressed tracks to a particular point in time with the
desired rounding policy.
The sample_time value must be within [0, clip duration] inclusive otherwise it will be clamped.
```

<a id="sym-32969"></a>

## acl::decompression_context::decompress_tracks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 166 · prototype

```
void acl::decompression_context::decompress_tracks(track_writer_type & writer)
```

Комментарий исходника

```

Decompress every track at the current sample time.
The track_writer_type allows complete control over how the tracks are written out.
```

<a id="sym-32970"></a>

## acl::decompression_context::decompress_track

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 172 · prototype

```
void acl::decompression_context::decompress_track(uint32_t track_index,track_writer_type & writer)
```

Комментарий исходника

```

Decompress a single track at the current sample time.
The track_writer_type allows complete control over how the track is written out.
```

<a id="sym-32971"></a>

## acl::decompression_context::decompression_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 175 · prototype

```
acl::decompression_context::decompression_context(const decompression_context & other)
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-32972"></a>

## acl::decompression_context::operator =

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 176 · prototype

```
decompression_context & acl::decompression_context::operator =(const decompression_context & other)
```

Явное объявление · строки 176–176

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-32973"></a>

## acl::decompression_context::settings_type::version_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 199 · prototype

```
static_assert (!=compressed_tracks_version16::none,"decompression_settings_type must support at least one version") acl::decompression_context::settings_type::version_supported()
```

Реализация для этой записи пока не установлена.

<a id="sym-32974"></a>

## acl::decompression_context::db_settings_type::version_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 200 · prototype

```
static_assert (==compressed_tracks_version16::none||db_settings_type::version_supported ()==settings_type::version_supported (),"database_settings_type's supported version must be none or match the supported version from decompression_settings_type") acl::decompression_context::db_settings_type::version_supported()
```

Реализация для этой записи пока не установлена.

<a id="sym-32975"></a>

## acl::make_decompression_context

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompress.h, строка 206 · function

```
decompression_context<decompression_settings_type> * acl::make_decompression_context(iallocator & allocator)
```

AST · строки 206–209

```
208 Возвращает allocate_type<decompression_context<decompression_settings_type>>(allocator)
```

<a id="sym-32976"></a>

## acl::decompression_settings::clamp_sample_time

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 82 · function

```
bool acl::decompression_settings::clamp_sample_time()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-32977"></a>

## acl::decompression_settings::is_track_type_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 89 · function

```
bool acl::decompression_settings::is_track_type_supported(track_type8)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-32978"></a>

## acl::decompression_settings::disable_fp_exeptions

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 97 · function

```
bool acl::decompression_settings::disable_fp_exeptions()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-32979"></a>

## acl::decompression_settings::version_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 107 · function

```
compressed_tracks_version16 acl::decompression_settings::version_supported()
```

AST · строки 107–107

```
107 Возвращает compressed_tracks_version16::any
```

<a id="sym-32980"></a>

## acl::decompression_settings::is_rotation_format_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 116 · function

```
bool acl::decompression_settings::is_rotation_format_supported(rotation_format8)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–116

```
116 Возвращает true
```

<a id="sym-32981"></a>

## acl::decompression_settings::is_translation_format_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 117 · function

```
bool acl::decompression_settings::is_translation_format_supported(vector_format8)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-32982"></a>

## acl::decompression_settings::is_scale_format_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 118 · function

```
bool acl::decompression_settings::is_scale_format_supported(vector_format8)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-32983"></a>

## acl::decompression_settings::normalize_rotations

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 126 · function

```
bool acl::decompression_settings::normalize_rotations()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–126

```
126 Возвращает true
```

<a id="sym-32984"></a>

## acl::decompression_settings::get_rotation_normalization_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 132 · function

```
rotation_normalization_policy_t acl::decompression_settings::get_rotation_normalization_policy()
```

AST · строки 132–132

```
132 Возвращает rotation_normalization_policy_t::always
```

<a id="sym-32985"></a>

## acl::decompression_settings::skip_initialize_safety_checks

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 142 · function

```
bool acl::decompression_settings::skip_initialize_safety_checks()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–142

```
142 Возвращает false
```

<a id="sym-32986"></a>

## acl::decompression_settings::is_wrapping_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 151 · function

```
bool acl::decompression_settings::is_wrapping_supported()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–151

```
151 Возвращает true
```

<a id="sym-32987"></a>

## acl::decompression_settings::is_per_track_rounding_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 160 · function

```
bool acl::decompression_settings::is_per_track_rounding_supported()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–160

```
160 Возвращает true
```

<a id="sym-32988"></a>

## acl::debug_scalar_decompression_settings::is_track_type_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 176 · function

```
bool acl::debug_scalar_decompression_settings::is_track_type_supported(track_type8 type)
```

Результат определяет оператор != для левого операнда type и правого операнда track_type8::qvvf.

AST · строки 176–176

```
176 Возвращает type != track_type8::qvvf
```

<a id="sym-32989"></a>

## acl::debug_transform_decompression_settings::is_track_type_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 187 · function

```
bool acl::debug_transform_decompression_settings::is_track_type_supported(track_type8 type)
```

Результат определяет оператор == для левого операнда type и правого операнда track_type8::qvvf.

AST · строки 187–187

```
187 Возвращает type == track_type8::qvvf
```

<a id="sym-32990"></a>

## acl::default_scalar_decompression_settings::is_track_type_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 199 · function

```
bool acl::default_scalar_decompression_settings::is_track_type_supported(track_type8 type)
```

Результат определяет оператор != для левого операнда type и правого операнда track_type8::qvvf.

AST · строки 199–199

```
199 Возвращает type != track_type8::qvvf
```

<a id="sym-32991"></a>

## acl::default_scalar_decompression_settings::is_per_track_rounding_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 203 · function

```
bool acl::default_scalar_decompression_settings::is_per_track_rounding_supported()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 203–203

```
203 Возвращает false
```

<a id="sym-32992"></a>

## acl::default_transform_decompression_settings::is_track_type_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 215 · function

```
bool acl::default_transform_decompression_settings::is_track_type_supported(track_type8 type)
```

Результат определяет оператор == для левого операнда type и правого операнда track_type8::qvvf.

AST · строки 215–215

```
215 Возвращает type == track_type8::qvvf
```

<a id="sym-32993"></a>

## acl::default_transform_decompression_settings::is_rotation_format_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 219 · function

```
bool acl::default_transform_decompression_settings::is_rotation_format_supported(rotation_format8 format)
```

Результат определяет оператор == для левого операнда format и правого операнда rotation_format8::quatf_drop_w_variable.

AST · строки 219–219

```
219 Возвращает format == rotation_format8::quatf_drop_w_variable
```

<a id="sym-32994"></a>

## acl::default_transform_decompression_settings::is_translation_format_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 220 · function

```
bool acl::default_transform_decompression_settings::is_translation_format_supported(vector_format8 format)
```

Результат определяет оператор == для левого операнда format и правого операнда vector_format8::vector3f_variable.

AST · строки 220–220

```
220 Возвращает format == vector_format8::vector3f_variable
```

<a id="sym-32995"></a>

## acl::default_transform_decompression_settings::is_scale_format_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 221 · function

```
bool acl::default_transform_decompression_settings::is_scale_format_supported(vector_format8 format)
```

Результат определяет оператор == для левого операнда format и правого операнда vector_format8::vector3f_variable.

AST · строки 221–221

```
221 Возвращает format == vector_format8::vector3f_variable
```

<a id="sym-32996"></a>

## acl::default_transform_decompression_settings::get_rotation_normalization_policy

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 227 · function

```
rotation_normalization_policy_t acl::default_transform_decompression_settings::get_rotation_normalization_policy()
```

AST · строки 227–227

```
227 Возвращает rotation_normalization_policy_t::lerp_only
```

<a id="sym-32997"></a>

## acl::default_transform_decompression_settings::is_per_track_rounding_supported

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/decompression_settings.h, строка 231 · function

```
bool acl::default_transform_decompression_settings::is_per_track_rounding_supported()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 231–231

```
231 Возвращает false
```

<a id="sym-32998"></a>

## acl::acl_impl::unpack_segment_range_data

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/impl/animated_track_cache.transform.h, строка 157 · function

```
RTM_DISABLE_SECURITY_COOKIE_CHECK void acl::acl_impl::unpack_segment_range_data(const uint8_t * segment_range_data,uint32_t scratch_offset,segment_animated_scratch_v0 & output_scratch)
```

AST · строки 157–298

```
161 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
162   Объявляет — const __m128i zero = _mm_setzero_si128();
164   Объявляет — const __m128i segment_range_min_xxxx_yyyy_zzzz_extent_xxxx_u8 = _mm_loadu_si128((const __m128i*)segment_range_data);
165   Объявляет — const __m128i segment_range_extent_yyyy_zzzz_u8 = _mm_loadu_si128((const __m128i*)(segment_range_data + 16));
168   Объявляет — const __m128i segment_range_min_xxxx_yyyy_u16 = _mm_unpacklo_epi8(segment_range_min_xxxx_yyyy_zzzz_extent_xxxx_u8, zero);
169   Объявляет — const __m128i segment_range_min_zzzz_extent_xxxx_u16 = _mm_unpackhi_epi8(segment_range_min_xxxx_yyyy_zzzz_extent_xxxx_u8, zero);
170   Объявляет — const __m128i segment_range_extent_yyyy_zzzz_u16 = _mm_unpacklo_epi8(segment_range_extent_yyyy_zzzz_u8, zero);
172   Объявляет — __m128i segment_range_min_xxxx_u32 = _mm_unpacklo_epi16(segment_range_min_xxxx_yyyy_u16, zero);
173   Объявляет — __m128i segment_range_min_yyyy_u32 = _mm_unpackhi_epi16(segment_range_min_xxxx_yyyy_u16, zero);
174   Объявляет — __m128i segment_range_min_zzzz_u32 = _mm_unpacklo_epi16(segment_range_min_zzzz_extent_xxxx_u16, zero);
176   Объявляет — const __m128i segment_range_extent_xxxx_u32 = _mm_unpackhi_epi16(segment_range_min_zzzz_extent_xxxx_u16, zero);
177   Объявляет — const __m128i segment_range_extent_yyyy_u32 = _mm_unpacklo_epi16(segment_range_extent_yyyy_zzzz_u16, zero);
178   Объявляет — const __m128i segment_range_extent_zzzz_u32 = _mm_unpackhi_epi16(segment_range_extent_yyyy_zzzz_u16, zero);
180   Объявляет — __m128 segment_range_min_xxxx = _mm_cvtepi32_ps(segment_range_min_xxxx_u32);
181   Объявляет — __m128 segment_range_min_yyyy = _mm_cvtepi32_ps(segment_range_min_yyyy_u32);
182   Объявляет — __m128 segment_range_min_zzzz = _mm_cvtepi32_ps(segment_range_min_zzzz_u32);
184   Объявляет — __m128 segment_range_extent_xxxx = _mm_cvtepi32_ps(segment_range_extent_xxxx_u32);
185   Объявляет — __m128 segment_range_extent_yyyy = _mm_cvtepi32_ps(segment_range_extent_yyyy_u32);
186   Объявляет — __m128 segment_range_extent_zzzz = _mm_cvtepi32_ps(segment_range_extent_zzzz_u32);
188   Объявляет — const __m128 normalization_value = _mm_set_ps1(1.0F / 255.0F);
190   Записывает в segment_range_min_xxxx значение _mm_mul_ps(segment_range_min_xxxx, normalization_value)
191   Записывает в segment_range_min_yyyy значение _mm_mul_ps(segment_range_min_yyyy, normalization_value)
192   Записывает в segment_range_min_zzzz значение _mm_mul_ps(segment_range_min_zzzz, normalization_value)
194   Записывает в segment_range_extent_xxxx значение _mm_mul_ps(segment_range_extent_xxxx, normalization_value)
195   Записывает в segment_range_extent_yyyy значение _mm_mul_ps(segment_range_extent_yyyy, normalization_value)
196   Записывает в segment_range_extent_zzzz значение _mm_mul_ps(segment_range_extent_zzzz, normalization_value)
197   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
198     Объявляет — const uint8x16_t segment_range_min_xxxx_yyyy_zzzz_extent_xxxx_u8 = vld1q_u8(segment_range_data);
199     Объявляет — const uint8x8_t segment_range_extent_yyyy_zzzz_u8 = vld1_u8(segment_range_data + 16);
202     Объявляет — const uint16x8_t segment_range_min_xxxx_yyyy_u16 = vmovl_u8(vget_low_u8(segment_range_min_xxxx_yyyy_zzzz_extent_xxxx_u8));
203     Объявляет — const uint16x8_t segment_range_min_zzzz_extent_xxxx_u16 = vmovl_u8(vget_high_u8(segment_range_min_xxxx_yyyy_zzzz_extent_xxxx_u8));
204     Объявляет — const uint16x8_t segment_range_extent_yyyy_zzzz_u16 = vmovl_u8(segment_range_extent_yyyy_zzzz_u8);
206     Объявляет — uint32x4_t segment_range_min_xxxx_u32 = vmovl_u16(vget_low_u16(segment_range_min_xxxx_yyyy_u16));
207     Объявляет — uint32x4_t segment_range_min_yyyy_u32 = vmovl_u16(vget_high_u16(segment_range_min_xxxx_yyyy_u16));
208     Объявляет — uint32x4_t segment_range_min_zzzz_u32 = vmovl_u16(vget_low_u16(segment_range_min_zzzz_extent_xxxx_u16));
210     Объявляет — const uint32x4_t segment_range_extent_xxxx_u32 = vmovl_u16(vget_high_u16(segment_range_min_zzzz_extent_xxxx_u16));
211     Объявляет — const uint32x4_t segment_range_extent_yyyy_u32 = vmovl_u16(vget_low_u16(segment_range_extent_yyyy_zzzz_u16));
212     Объявляет — const uint32x4_t segment_range_extent_zzzz_u32 = vmovl_u16(vget_high_u16(segment_range_extent_yyyy_zzzz_u16));
214     Объявляет — float32x4_t segment_range_min_xxxx = vcvtq_f32_u32(segment_range_min_xxxx_u32);
215     Объявляет — float32x4_t segment_range_min_yyyy = vcvtq_f32_u32(segment_range_min_yyyy_u32);
216     Объявляет — float32x4_t segment_range_min_zzzz = vcvtq_f32_u32(segment_range_min_zzzz_u32);
218     Объявляет — float32x4_t segment_range_extent_xxxx = vcvtq_f32_u32(segment_range_extent_xxxx_u32);
219     Объявляет — float32x4_t segment_range_extent_yyyy = vcvtq_f32_u32(segment_range_extent_yyyy_u32);
220     Объявляет — float32x4_t segment_range_extent_zzzz = vcvtq_f32_u32(segment_range_extent_zzzz_u32);
222     Объявляет — const float normalization_value = 1.0F / 255.0F;
224     Записывает в segment_range_min_xxxx значение vmulq_n_f32(segment_range_min_xxxx, normalization_value)
225     Записывает в segment_range_min_yyyy значение vmulq_n_f32(segment_range_min_yyyy, normalization_value)
226     Записывает в segment_range_min_zzzz значение vmulq_n_f32(segment_range_min_zzzz, normalization_value)
228     Записывает в segment_range_extent_xxxx значение vmulq_n_f32(segment_range_extent_xxxx, normalization_value)
229     Записывает в segment_range_extent_yyyy значение vmulq_n_f32(segment_range_extent_yyyy, normalization_value)
230     Записывает в segment_range_extent_zzzz значение vmulq_n_f32(segment_range_extent_zzzz, normalization_value)
231     Ветка препроцессора — #else
232       Объявляет — rtm::vector4f segment_range_min_xxxx = rtm::vector_set(float(segment_range_data[0]), float(segment_range_data[1]), float(segment_range_data[2]), float(segment_range_data[3]));
233       Объявляет — rtm::vector4f segment_range_min_yyyy = rtm::vector_set(float(segment_range_data[4]), float(segment_range_data[5]), float(segment_range_data[6]), float(segment_range_data[7]));
234       Объявляет — rtm::vector4f segment_range_min_zzzz = rtm::vector_set(float(segment_range_data[8]), float(segment_range_data[9]), float(segment_range_data[10]), float(segment_range_data[11]));
236       Объявляет — rtm::vector4f segment_range_extent_xxxx = rtm::vector_set(float(segment_range_data[12]), float(segment_range_data[13]), float(segment_range_data[14]), float(segment_range_data[15]));
237       Объявляет — rtm::vector4f segment_range_extent_yyyy = rtm::vector_set(float(segment_range_data[16]), float(segment_range_data[17]), float(segment_range_data[18]), float(segment_range_data[19]));
238       Объявляет — rtm::vector4f segment_range_extent_zzzz = rtm::vector_set(float(segment_range_data[20]), float(segment_range_data[21]), float(segment_range_data[22]), float(segment_range_data[23]));
240       Объявляет — const float normalization_value = 1.0F / 255.0F;
242       Записывает в segment_range_min_xxxx значение rtm::vector_mul(segment_range_min_xxxx, normalization_value)
243       Записывает в segment_range_min_yyyy значение rtm::vector_mul(segment_range_min_yyyy, normalization_value)
244       Записывает в segment_range_min_zzzz значение rtm::vector_mul(segment_range_min_zzzz, normalization_value)
246       Записывает в segment_range_extent_xxxx значение rtm::vector_mul(segment_range_extent_xxxx, normalization_value)
247       Записывает в segment_range_extent_yyyy значение rtm::vector_mul(segment_range_extent_yyyy, normalization_value)
248       Записывает в segment_range_extent_zzzz значение rtm::vector_mul(segment_range_extent_zzzz, normalization_value)
251 Ветка препроцессора — #if defined(ACL_IMPL_PREFETCH_EARLY)
264   Вызывает ACL_IMPL_ANIMATED_PREFETCH(segment_range_data + 64)
267 Ветка препроцессора — #if defined(ACL_IMPL_USE_AVX_8_WIDE_DECOMP)
269   Если (scratch_offset == 0)
273     Вызывает _mm256_store_ps(bit_cast<float*>(&output_scratch.segment_range_min[0]), _mm256_set_m128(segment_range_min_xxxx, segment_range_min_xxxx))
274     Вызывает _mm256_store_ps(bit_cast<float*>(&output_scratch.segment_range_min[2]), _mm256_set_m128(segment_range_min_yyyy, segment_range_min_yyyy))
275     Вызывает _mm256_store_ps(bit_cast<float*>(&output_scratch.segment_range_min[4]), _mm256_set_m128(segment_range_min_zzzz, segment_range_min_zzzz))
276     Вызывает _mm256_store_ps(bit_cast<float*>(&output_scratch.segment_range_extent[0]), _mm256_set_m128(segment_range_extent_xxxx, segment_range_extent_xxxx))
277     Вызывает _mm256_store_ps(bit_cast<float*>(&output_scratch.segment_range_extent[2]), _mm256_set_m128(segment_range_extent_yyyy, segment_range_extent_yyyy))
278     Вызывает _mm256_store_ps(bit_cast<float*>(&output_scratch.segment_range_extent[4]), _mm256_set_m128(segment_range_extent_zzzz, segment_range_extent_zzzz))
280   Иначе
283     Записывает в output_scratch.segment_range_min[1] значение segment_range_min_xxxx
284     Записывает в output_scratch.segment_range_min[3] значение segment_range_min_yyyy
285     Записывает в output_scratch.segment_range_min[5] значение segment_range_min_zzzz
286     Записывает в output_scratch.segment_range_extent[1] значение segment_range_extent_xxxx
287     Записывает в output_scratch.segment_range_extent[3] значение segment_range_extent_yyyy
288     Записывает в output_scratch.segment_range_extent[5] значение segment_range_extent_zzzz
290   Ветка препроцессора — #else
291     Записывает в output_scratch.segment_range_min[scratch_offset + 0] значение segment_range_min_xxxx
292     Записывает в output_scratch.segment_range_min[scratch_offset + 2] значение segment_range_min_yyyy
293     Записывает в output_scratch.segment_range_min[scratch_offset + 4] значение segment_range_min_zzzz
294     Записывает в output_scratch.segment_range_extent[scratch_offset + 0] значение segment_range_extent_xxxx
295     Записывает в output_scratch.segment_range_extent[scratch_offset + 2] значение segment_range_extent_yyyy
296     Записывает в output_scratch.segment_range_extent[scratch_offset + 4] значение segment_range_extent_zzzz
```

<a id="sym-32999"></a>

## acl::acl_impl::remap_segment_range_data4

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/impl/animated_track_cache.transform.h, строка 302 · function

```
RTM_FORCE_INLINE RTM_DISABLE_SECURITY_COOKIE_CHECK void RTM_SIMD_CALL acl::acl_impl::remap_segment_range_data4(const segment_animated_scratch_v0 & segment_scratch,uint32_t scratch_offset,range_reduction_masks_t range_reduction_masks,rtm::vector4f & xxxx,rtm::vector4f & yyyy,rtm::vector4f & zzzz)
```

AST · строки 302–350

```
306 Объявляет — const rtm::vector4f one_v = rtm::vector_set(1.0F);
308 Объявляет — rtm::vector4f segment_range_min_xxxx = segment_scratch.segment_range_min[scratch_offset + 0];
309 Объявляет — rtm::vector4f segment_range_min_yyyy = segment_scratch.segment_range_min[scratch_offset + 2];
310 Объявляет — rtm::vector4f segment_range_min_zzzz = segment_scratch.segment_range_min[scratch_offset + 4];
312 Объявляет — rtm::vector4f segment_range_extent_xxxx = segment_scratch.segment_range_extent[scratch_offset + 0];
313 Объявляет — rtm::vector4f segment_range_extent_yyyy = segment_scratch.segment_range_extent[scratch_offset + 2];
314 Объявляет — rtm::vector4f segment_range_extent_zzzz = segment_scratch.segment_range_extent[scratch_offset + 4];
316 Ветка препроцессора — #if defined(RTM_SSE2_INTRINSICS)
318   Объявляет — const rtm::mask4f segment_range_ignore_mask_v = _mm_castsi128_ps(_mm_unpacklo_epi16(range_reduction_masks, range_reduction_masks));
320   Записывает в segment_range_min_xxxx значение _mm_andnot_ps(segment_range_ignore_mask_v, segment_range_min_xxxx)
321   Записывает в segment_range_min_yyyy значение _mm_andnot_ps(segment_range_ignore_mask_v, segment_range_min_yyyy)
322   Записывает в segment_range_min_zzzz значение _mm_andnot_ps(segment_range_ignore_mask_v, segment_range_min_zzzz)
323   Ветка препроцессора — #elif defined(RTM_NEON_INTRINSICS)
325     Объявляет — const uint32x4_t segment_range_ignore_mask_v = vreinterpretq_u32_s32(vmovl_s16(vget_low_s16(range_reduction_masks)));
327     Записывает в segment_range_min_xxxx значение vreinterpretq_f32_u32(vbicq_u32(vreinterpretq_u32_f32(segment_range_min_xxxx), segment_range_ignore_mask_v))
328     Записывает в segment_range_min_yyyy значение vreinterpretq_f32_u32(vbicq_u32(vreinterpretq_u32_f32(segment_range_min_yyyy), segment_range_ignore_mask_v))
329     Записывает в segment_range_min_zzzz значение vreinterpretq_f32_u32(vbicq_u32(vreinterpretq_u32_f32(segment_range_min_zzzz), segment_range_ignore_mask_v))
330     Ветка препроцессора — #else
331       Объявляет — const rtm::vector4f zero_v = rtm::vector_zero();
333       Объявляет — const uint32_t segment_range_mask_u32 = uint32_t(range_reduction_masks);
334       Объявляет — const rtm::mask4f segment_range_ignore_mask_v = rtm::mask_set((segment_range_mask_u32 & 0x000000FF) != 0, (segment_range_mask_u32 & 0x0000FF00) != 0, (segment_range_mask_u32 & 0x00FF0000) != 0, (segment_range_mask_u32 & 0xFF000000) != 0);
336       Записывает в segment_range_min_xxxx значение rtm::vector_select(segment_range_ignore_mask_v, zero_v, segment_range_min_xxxx)
337       Записывает в segment_range_min_yyyy значение rtm::vector_select(segment_range_ignore_mask_v, zero_v, segment_range_min_yyyy)
338       Записывает в segment_range_min_zzzz значение rtm::vector_select(segment_range_ignore_mask_v, zero_v, segment_range_min_zzzz)
342 Записывает в segment_range_extent_xxxx значение rtm::vector_select(segment_range_ignore_mask_v, one_v, segment_range_extent_xxxx)
343 Записывает в segment_range_extent_yyyy значение rtm::vector_select(segment_range_ignore_mask_v, one_v, segment_range_extent_yyyy)
344 Записывает в segment_range_extent_zzzz значение rtm::vector_select(segment_range_ignore_mask_v, one_v, segment_range_extent_zzzz)
347 Записывает в xxxx значение rtm::vector_mul_add(xxxx, segment_range_extent_xxxx, segment_range_min_xxxx)
348 Записывает в yyyy значение rtm::vector_mul_add(yyyy, segment_range_extent_yyyy, segment_range_min_yyyy)
349 Записывает в zzzz значение rtm::vector_mul_add(zzzz, segment_range_extent_zzzz, segment_range_min_zzzz)
```

<a id="sym-33000"></a>

## acl::acl_impl::remap_segment_range_data_avx8

Plugins/Animation/ACLPlugin/Source/ThirdParty/acl/includes/acl/decompression/impl/animated_track_cache.transform.h, строка 354 · function

```
RTM_FORCE_INLINE RTM_DISABLE_SECURITY_COOKIE_CHECK void RTM_SIMD_CALL acl::acl_impl::remap_segment_range_data_avx8(const segment_animated_scratch_v0 & segment_scratch,range_reduction_masks_t range_reduction_masks0,range_reduction_masks_t range_reduction_masks1,__m256 & xxxx0_xxxx1,__m256 & yyyy0_yyyy1,__m256 & zzzz0_zzzz1)
```

AST · строки 354–386

```
359 Объявляет — const __m256 one_v = _mm256_set1_ps(1.0F);
361 Объявляет — __m256 segment_range_min_xxxx0_xxxx1 = _mm256_load_ps(bit_cast<const float*>(&segment_scratch.segment_range_min[0]));
362 Объявляет — __m256 segment_range_min_yyyy0_yyyy1 = _mm256_load_ps(bit_cast<const float*>(&segment_scratch.segment_range_min[2]));
363 Объявляет — __m256 segment_range_min_zzzz0_zzzz1 = _mm256_load_ps(bit_cast<const float*>(&segment_scratch.segment_range_min[4]));
365 Объявляет — __m256 segment_range_extent_xxxx0_xxxx1 = _mm256_load_ps(bit_cast<const float*>(&segment_scratch.segment_range_extent[0]));
366 Объявляет — __m256 segment_range_extent_yyyy0_yyyy1 = _mm256_load_ps(bit_cast<const float*>(&segment_scratch.segment_range_extent[2]));
367 Объявляет — __m256 segment_range_extent_zzzz0_zzzz1 = _mm256_load_ps(bit_cast<const float*>(&segment_scratch.segment_range_extent[4]));
370 Объявляет — const __m128 segment_range_ignore_mask_v0 = _mm_castsi128_ps(_mm_unpacklo_epi16(range_reduction_masks0, range_reduction_masks0));
371 Объявляет — const __m128 segment_range_ignore_mask_v1 = _mm_castsi128_ps(_mm_unpacklo_epi16(range_reduction_masks1, range_reduction_masks1));
373 Объявляет — const __m256 segment_range_mask0_mask1 = _mm256_set_m128(segment_range_ignore_mask_v1, segment_range_ignore_mask_v0);
375 Записывает в segment_range_min_xxxx0_xxxx1 значение _mm256_andnot_ps(segment_range_mask0_mask1, segment_range_min_xxxx0_xxxx1)
376 Записывает в segment_range_min_yyyy0_yyyy1 значение _mm256_andnot_ps(segment_range_mask0_mask1, segment_range_min_yyyy0_yyyy1)
377 Записывает в segment_range_min_zzzz0_zzzz1 значение _mm256_andnot_ps(segment_range_mask0_mask1, segment_range_min_zzzz0_zzzz1)
379 Записывает в segment_range_extent_xxxx0_xxxx1 значение _mm256_blendv_ps(segment_range_extent_xxxx0_xxxx1, one_v, segment_range_mask0_mask1)
380 Записывает в segment_range_extent_yyyy0_yyyy1 значение _mm256_blendv_ps(segment_range_extent_yyyy0_yyyy1, one_v, segment_range_mask0_mask1)
381 Записывает в segment_range_extent_zzzz0_zzzz1 значение _mm256_blendv_ps(segment_range_extent_zzzz0_zzzz1, one_v, segment_range_mask0_mask1)
383 Записывает в xxxx0_xxxx1 значение _mm256_add_ps(_mm256_mul_ps(xxxx0_xxxx1, segment_range_extent_xxxx0_xxxx1), segment_range_min_xxxx0_xxxx1)
384 Записывает в yyyy0_yyyy1 значение _mm256_add_ps(_mm256_mul_ps(yyyy0_yyyy1, segment_range_extent_yyyy0_yyyy1), segment_range_min_yyyy0_yyyy1)
385 Записывает в zzzz0_zzzz1 значение _mm256_add_ps(_mm256_mul_ps(zzzz0_zzzz1, segment_range_extent_zzzz0_zzzz1), segment_range_min_zzzz0_zzzz1)
```

