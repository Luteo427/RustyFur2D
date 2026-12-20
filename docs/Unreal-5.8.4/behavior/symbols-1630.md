# Записи 1629001–1630000

[По модулям](README.md) · [Предыдущий том](symbols-1629.md) · [Следующий том](symbols-1631.md)

<a id="sym-1629001"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/transform_iterator.hpp, строка 85 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & kernel,const transform_iterator_index_expr<InputIterator,UnaryFunction,IndexExpr> & expr)
```

Границы Ctags · строки 85–91

```
90 Возвращает kernel << expr.m_transform_expr(expr.m_input_iter[expr.m_index_expr])
```

<a id="sym-1629002"></a>

## boost::compute::transform_iterator::transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/transform_iterator.hpp, строка 121 · function

```
boost::compute::transform_iterator::transform_iterator(InputIterator iterator,UnaryFunction transform)
```

AST · строки 121–125

```
122 Инициализирует — : super_type(iterator), m_transform(transform)
124 Пустое тело функции.
```

<a id="sym-1629003"></a>

## boost::compute::transform_iterator::transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/transform_iterator.hpp, строка 127 · function

```
boost::compute::transform_iterator::transform_iterator(const transform_iterator<InputIterator,UnaryFunction> & other)
```

AST · строки 127–132

```
129 Инициализирует — : super_type(other.base()), m_transform(other.m_transform)
131 Пустое тело функции.
```

<a id="sym-1629004"></a>

## boost::compute::transform_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/transform_iterator.hpp, строка 135 · function

```
transform_iterator<InputIterator,UnaryFunction> & boost::compute::transform_iterator::operator =(const transform_iterator<InputIterator,UnaryFunction> & other)
```

AST · строки 135–145

```
138 Если (this != &other)
139   Вызывает super_type::operator=(other)
141   Записывает в m_transform значение other.m_transform
144 Возвращает *this
```

<a id="sym-1629005"></a>

## boost::compute::transform_iterator::~transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/transform_iterator.hpp, строка 147 · function

```
boost::compute::transform_iterator::~transform_iterator()
```

AST · строки 147–149

```
148 Пустое тело функции.
```

<a id="sym-1629006"></a>

## boost::compute::transform_iterator::get_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/transform_iterator.hpp, строка 151 · function

```
size_t boost::compute::transform_iterator::get_index() const
```

AST · строки 151–154

```
153 Возвращает super_type::base().get_index()
```

<a id="sym-1629007"></a>

## boost::compute::transform_iterator::get_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/transform_iterator.hpp, строка 156 · function

```
const buffer & boost::compute::transform_iterator::get_buffer() const
```

Возвращает результат detail::get_base_iterator_buffer с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 156–159

```
158 Возвращает detail::get_base_iterator_buffer(*this)
```

<a id="sym-1629008"></a>

## boost::compute::transform_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/transform_iterator.hpp, строка 163 · function

```
detail::transform_iterator_index_expr<InputIterator,UnaryFunction,IndexExpression> boost::compute::transform_iterator::operator [](const IndexExpression & expr) const
```

AST · строки 163–170

```
165 Возвращает detail::transform_iterator_index_expr<InputIterator, UnaryFunction, IndexExpression>(super_type::base(), m_transform, expr)
```

<a id="sym-1629009"></a>

## boost::compute::transform_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/transform_iterator.hpp, строка 175 · function

```
reference boost::compute::transform_iterator::dereference() const
```

AST · строки 175–193

```
177 Объявляет — const context &context = super_type::base().get_buffer().get_context();
178 Объявляет — command_queue queue(context, context.get_device());
180 Объявляет — detail::meta_kernel k("read");
181 Объявляет — size_t output_arg = k.add_arg<value_type *>(memory_object::global_memory, "output");
182 Операция — k << "*output = " << m_transform(super_type::base()[k.lit(0)]) << ";"
184 Объявляет — kernel kernel = k.compile(context);
186 Объявляет — buffer output_buffer(context, sizeof(value_type));
188 Вызывает kernel.set_arg(output_arg, output_buffer)
190 Вызывает queue.enqueue_task(kernel)
192 Возвращает detail::read_single_value<value_type>(output_buffer, queue)
```

<a id="sym-1629010"></a>

## boost::compute::make_transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/transform_iterator.hpp, строка 213 · function

```
transform_iterator<InputIterator,UnaryFunction> boost::compute::make_transform_iterator(InputIterator iterator,UnaryFunction transform)
```

AST · строки 213–217

```
215 Возвращает transform_iterator<InputIterator, UnaryFunction>(iterator, transform)
```

<a id="sym-1629011"></a>

## boost::compute::detail::zip_iterator_index_expr::zip_iterator_index_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 88 · function

```
boost::compute::detail::zip_iterator_index_expr::zip_iterator_index_expr(const IteratorTuple & iterators,const IndexExpr & index_expr)
```

AST · строки 88–93

```
90 Инициализирует — : m_iterators(iterators), m_index_expr(index_expr)
92 Пустое тело функции.
```

<a id="sym-1629012"></a>

## boost::compute::detail::iterator_advancer::iterator_advancer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 135 · function

```
boost::compute::detail::iterator_advancer::iterator_advancer(size_t n)
```

AST · строки 135–138

```
136 Инициализирует — : m_distance(n)
137 Пустое тело функции.
```

<a id="sym-1629013"></a>

## boost::compute::detail::iterator_advancer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 141 · function

```
void boost::compute::detail::iterator_advancer::operator ()(Iterator & i) const
```

Передаёт управление std::advance с аргументами i, m_distance. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает std::advance(i, m_distance)
```

<a id="sym-1629014"></a>

## boost::compute::detail::increment_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 150 · function

```
void boost::compute::detail::increment_iterator(Iterator & i)
```

AST · строки 150–153

```
152 Операция — i++
```

<a id="sym-1629015"></a>

## boost::compute::detail::decrement_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 156 · function

```
void boost::compute::detail::decrement_iterator(Iterator & i)
```

AST · строки 156–159

```
158 Операция — i--
```

<a id="sym-1629016"></a>

## boost::compute::zip_iterator::zip_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 183 · function

```
boost::compute::zip_iterator::zip_iterator(IteratorTuple iterators)
```

AST · строки 183–186

```
184 Инициализирует — : m_iterators(iterators)
185 Пустое тело функции.
```

<a id="sym-1629017"></a>

## boost::compute::zip_iterator::zip_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 188 · function

```
boost::compute::zip_iterator::zip_iterator(const zip_iterator<IteratorTuple> & other)
```

AST · строки 188–191

```
189 Инициализирует — : m_iterators(other.m_iterators)
190 Пустое тело функции.
```

<a id="sym-1629018"></a>

## boost::compute::zip_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 194 · function

```
zip_iterator<IteratorTuple> & boost::compute::zip_iterator::operator =(const zip_iterator<IteratorTuple> & other)
```

AST · строки 194–203

```
196 Если (this != &other)
197   Вызывает super_type::operator=(other)
199   Записывает в m_iterators значение other.m_iterators
202 Возвращает *this
```

<a id="sym-1629019"></a>

## boost::compute::zip_iterator::~zip_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 205 · function

```
boost::compute::zip_iterator::~zip_iterator()
```

AST · строки 205–207

```
206 Пустое тело функции.
```

<a id="sym-1629020"></a>

## boost::compute::zip_iterator::get_iterator_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 209 · function

```
const IteratorTuple & boost::compute::zip_iterator::get_iterator_tuple() const
```

Границы Ctags · строки 209–212

```
211 Возвращает m_iterators
```

<a id="sym-1629021"></a>

## boost::compute::zip_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 216 · function

```
detail::zip_iterator_index_expr<IteratorTuple,IndexExpression> boost::compute::zip_iterator::operator [](const IndexExpression & expr) const
```

AST · строки 216–221

```
218 Возвращает detail::zip_iterator_index_expr<IteratorTuple, IndexExpression>(m_iterators, expr)
```

<a id="sym-1629022"></a>

## boost::compute::zip_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 226 · function

```
reference boost::compute::zip_iterator::dereference() const
```

Возвращает результат reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает reference()
```

<a id="sym-1629023"></a>

## boost::compute::zip_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 231 · function

```
bool boost::compute::zip_iterator::equal(const zip_iterator<IteratorTuple> & other) const
```

Результат определяет оператор == для левого операнда m_iterators и правого операнда other.m_iterators.

AST · строки 231–234

```
233 Возвращает m_iterators == other.m_iterators
```

<a id="sym-1629024"></a>

## boost::compute::zip_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 236 · function

```
void boost::compute::zip_iterator::increment()
```

Передаёт управление boost::fusion::for_each с аргументами m_iterators, detail::increment_iterator. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает boost::fusion::for_each(m_iterators, detail::increment_iterator)
```

<a id="sym-1629025"></a>

## boost::compute::zip_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 241 · function

```
void boost::compute::zip_iterator::decrement()
```

Передаёт управление boost::fusion::for_each с аргументами m_iterators, detail::decrement_iterator. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает boost::fusion::for_each(m_iterators, detail::decrement_iterator)
```

<a id="sym-1629026"></a>

## boost::compute::zip_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 246 · function

```
void boost::compute::zip_iterator::advance(difference_type n)
```

AST · строки 246–249

```
248 Вызывает boost::fusion::for_each(m_iterators, detail::iterator_advancer(n))
```

<a id="sym-1629027"></a>

## boost::compute::zip_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 251 · function

```
difference_type boost::compute::zip_iterator::distance_to(const zip_iterator<IteratorTuple> & other) const
```

AST · строки 251–255

```
253 Возвращает std::distance(boost::get<0>(m_iterators), boost::get<0>(other.m_iterators))
```

<a id="sym-1629028"></a>

## boost::compute::make_zip_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/iterator/zip_iterator.hpp, строка 276 · function

```
zip_iterator<IteratorTuple> boost::compute::make_zip_iterator(IteratorTuple iterators)
```

AST · строки 276–279

```
278 Возвращает zip_iterator<IteratorTuple>(iterators)
```

<a id="sym-1629029"></a>

## boost::compute::kernel::kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 47 · function

```
boost::compute::kernel::kernel()
```

AST · строки 47–50

```
48 Инициализирует — : m_kernel(0)
49 Пустое тело функции.
```

<a id="sym-1629030"></a>

## boost::compute::kernel::kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 54 · function

```
boost::compute::kernel::kernel(cl_kernel kernel,bool retain=true)
```

AST · строки 54–60

```
55 Инициализирует — : m_kernel(kernel)
57 Если (m_kernel && retain)
58   Вызывает clRetainKernel(m_kernel)
```

<a id="sym-1629031"></a>

## boost::compute::kernel::kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 63 · function

```
boost::compute::kernel::kernel(const program & program,const std::string & name)
```

AST · строки 63–71

```
65 Объявляет — cl_int error = 0;
66 Записывает в m_kernel значение clCreateKernel(program.get(), name.c_str(), &error)
68 Если (!m_kernel)
69   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
```

<a id="sym-1629032"></a>

## boost::compute::kernel::kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 74 · function

```
boost::compute::kernel::kernel(const kernel & other)
```

AST · строки 74–80

```
75 Инициализирует — : m_kernel(other.m_kernel)
77 Если (m_kernel)
78   Вызывает clRetainKernel(m_kernel)
```

<a id="sym-1629033"></a>

## boost::compute::kernel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 83 · function

```
kernel & boost::compute::kernel::operator =(const kernel & other)
```

Границы Ctags · строки 83–98

```
85 Если (this != &other)
86   Если (m_kernel)
87     Вызывает clReleaseKernel(m_kernel)
90   Записывает в m_kernel значение other.m_kernel
92   Если (m_kernel)
93     Вызывает clRetainKernel(m_kernel)
97 Возвращает *this
```

<a id="sym-1629034"></a>

## boost::compute::kernel::kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 102 · function

```
boost::compute::kernel::kernel(kernel && other)
```

AST · строки 102–106

```
103 Инициализирует — : m_kernel(other.m_kernel)
105 Записывает в other.m_kernel значение 0
```

<a id="sym-1629035"></a>

## boost::compute::kernel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 109 · function

```
kernel & boost::compute::kernel::operator =(kernel && other)
```

Границы Ctags · строки 109–119

```
111 Если (m_kernel)
112   Вызывает clReleaseKernel(m_kernel)
115 Записывает в m_kernel значение other.m_kernel
116 Записывает в other.m_kernel значение 0
118 Возвращает *this
```

<a id="sym-1629036"></a>

## boost::compute::kernel::~kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 123 · function

```
boost::compute::kernel::~kernel()
```

AST · строки 123–130

```
125 Если (m_kernel)
126   Вызывает BOOST_COMPUTE_ASSERT_CL_SUCCESS( clReleaseKernel(m_kernel) )
```

<a id="sym-1629037"></a>

## boost::compute::kernel::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 139 · function

```
kernel boost::compute::kernel::clone()
```

AST · строки 139–144

```
141 Объявляет — cl_int ret = 0;
142 Объявляет — cl_kernel k = clCloneKernel(m_kernel, &ret);
143 Возвращает kernel(k, false)
```

<a id="sym-1629038"></a>

## boost::compute::kernel::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 148 · function

```
cl_kernel & boost::compute::kernel::get() const
```

Границы Ctags · строки 148–151

```
150 Возвращает const_cast<cl_kernel &>(m_kernel)
```

<a id="sym-1629039"></a>

## boost::compute::kernel::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 154 · function

```
std::string boost::compute::kernel::name() const
```

AST · строки 154–157

```
156 Возвращает get_info<std::string>(CL_KERNEL_FUNCTION_NAME)
```

<a id="sym-1629040"></a>

## boost::compute::kernel::arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 160 · function

```
size_t boost::compute::kernel::arity() const
```

AST · строки 160–163

```
162 Возвращает get_info<cl_uint>(CL_KERNEL_NUM_ARGS)
```

<a id="sym-1629041"></a>

## boost::compute::kernel::get_program

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 166 · function

```
program boost::compute::kernel::get_program() const
```

AST · строки 166–169

```
168 Возвращает program(get_info<cl_program>(CL_KERNEL_PROGRAM))
```

<a id="sym-1629042"></a>

## boost::compute::kernel::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 172 · function

```
context boost::compute::kernel::get_context() const
```

AST · строки 172–175

```
174 Возвращает context(get_info<cl_context>(CL_KERNEL_CONTEXT))
```

<a id="sym-1629043"></a>

## boost::compute::kernel::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 181 · function

```
T boost::compute::kernel::get_info(cl_kernel_info info) const
```

AST · строки 181–184

```
183 Возвращает detail::get_object_info<T>(clGetKernelInfo, m_kernel, info)
```

<a id="sym-1629044"></a>

## boost::compute::kernel::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 189 · prototype

```
detail::get_object_info_type<kernel,Enum>::type boost::compute::kernel::get_info() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1629045"></a>

## boost::compute::kernel::get_arg_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 209 · function

```
T boost::compute::kernel::get_arg_info(size_t index,cl_kernel_arg_info info) const
```

AST · строки 209–214

```
211 Возвращает detail::get_object_info<T>( clGetKernelArgInfo, m_kernel, info, static_cast<cl_uint>(index) )
```

<a id="sym-1629046"></a>

## boost::compute::kernel::get_arg_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 219 · prototype

```
detail::get_object_info_type<kernel,Enum>::type boost::compute::kernel::get_arg_info(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1629047"></a>

## boost::compute::kernel::get_work_group_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 226 · function

```
T boost::compute::kernel::get_work_group_info(const device & device,cl_kernel_work_group_info info) const
```

AST · строки 226–229

```
228 Возвращает detail::get_object_info<T>(clGetKernelWorkGroupInfo, m_kernel, info, device.id())
```

<a id="sym-1629048"></a>

## boost::compute::kernel::get_sub_group_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 240 · function

```
boost::optional<T> boost::compute::kernel::get_sub_group_info(const device & device,cl_kernel_sub_group_info info,const size_t input_size,const void * input) const
```

AST · строки 240–272

```
243 Если (device.check_version(2, 1))
245   Возвращает detail::get_object_info<T>( clGetKernelSubGroupInfo, m_kernel, info, device.id(), input_size, input )
249 Иначе
249   Если (!device.check_version(2, 0) || !device.supports_extension("cl_khr_subgroups"))
251     Возвращает boost::optional<T>()
255   Иначе
255     Если (info != CL_KERNEL_MAX_SUB_GROUP_SIZE_FOR_NDRANGE && info != CL_KERNEL_SUB_GROUP_COUNT_FOR_NDRANGE)
257       Возвращает boost::optional<T>()
260 Вызывает BOOST_COMPUTE_DISABLE_DEPRECATED_DECLARATIONS()
261 Объявляет — clGetKernelSubGroupInfoKHR_fn clGetKernelSubGroupInfoKHR_fptr = reinterpret_cast<clGetKernelSubGroupInfoKHR_fn>( reinterpret_cast<size_t>( device.platform().get_extension_function_address("clGetKernelSubGroupInfoKHR") ) );
267 Вызывает BOOST_COMPUTE_ENABLE_DEPRECATED_DECLARATIONS()
269 Возвращает detail::get_object_info<T>( clGetKernelSubGroupInfoKHR_fptr, m_kernel, info, device.id(), input_size, input )
```

<a id="sym-1629049"></a>

## boost::compute::kernel::get_sub_group_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 276 · function

```
boost::optional<T> boost::compute::kernel::get_sub_group_info(const device & device,cl_kernel_sub_group_info info) const
```

AST · строки 276–279

```
278 Возвращает get_sub_group_info<T>(device, info, 0, 0)
```

<a id="sym-1629050"></a>

## boost::compute::kernel::get_sub_group_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 283 · function

```
boost::optional<T> boost::compute::kernel::get_sub_group_info(const device & device,cl_kernel_sub_group_info info,const size_t input) const
```

AST · строки 283–287

```
286 Возвращает get_sub_group_info<T>(device, info, sizeof(size_t), &input)
```

<a id="sym-1629051"></a>

## boost::compute::kernel::get_sub_group_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 297 · function

```
boost::optional<T> boost::compute::kernel::get_sub_group_info(const device & device,cl_kernel_sub_group_info info,const size_t input_size,const void * input) const
```

AST · строки 297–317

```
300 Если (!device.check_version(2, 0) || !device.supports_extension("cl_khr_subgroups"))
302   Возвращает boost::optional<T>()
305 Вызывает BOOST_COMPUTE_DISABLE_DEPRECATED_DECLARATIONS()
306 Объявляет — clGetKernelSubGroupInfoKHR_fn clGetKernelSubGroupInfoKHR_fptr = reinterpret_cast<clGetKernelSubGroupInfoKHR_fn>( reinterpret_cast<size_t>( device.platform().get_extension_function_address("clGetKernelSubGroupInfoKHR") ) );
312 Вызывает BOOST_COMPUTE_ENABLE_DEPRECATED_DECLARATIONS()
314 Возвращает detail::get_object_info<T>( clGetKernelSubGroupInfoKHR_fptr, m_kernel, info, device.id(), input_size, input )
```

<a id="sym-1629052"></a>

## boost::compute::kernel::get_sub_group_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 323 · function

```
boost::optional<T> boost::compute::kernel::get_sub_group_info(const device & device,cl_kernel_sub_group_info info,const std::vector<size_t> input) const
```

AST · строки 323–328

```
326 Вызывает BOOST_ASSERT(input.size() > 0)
327 Возвращает get_sub_group_info<T>(device, info, input.size() * sizeof(size_t), &input[0])
```

<a id="sym-1629053"></a>

## boost::compute::kernel::set_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 334 · function

```
void boost::compute::kernel::set_arg(size_t index,size_t size,const void * value)
```

AST · строки 334–345

```
336 Вызывает BOOST_ASSERT(index < arity())
338 Объявляет — cl_int ret = clSetKernelArg(m_kernel, static_cast<cl_uint>(index), size, value);
342 Если (ret != CL_SUCCESS)
343   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
```

<a id="sym-1629054"></a>

## boost::compute::kernel::set_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 372 · function

```
void boost::compute::kernel::set_arg(size_t index,const T & value)
```

AST · строки 372–377

```
376 Вызывает detail::set_kernel_arg<T>()(*this, index, value)
```

<a id="sym-1629055"></a>

## boost::compute::kernel::set_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 381 · function

```
void boost::compute::kernel::set_arg(size_t index,std::nullptr_t nul)
```

AST · строки 381–384

```
383 Вызывает set_arg(index, sizeof(cl_mem), NULL)
```

<a id="sym-1629056"></a>

## boost::compute::kernel::set_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 388 · function

```
void boost::compute::kernel::set_arg(size_t index,const cl_mem mem)
```

AST · строки 388–391

```
390 Вызывает set_arg(index, sizeof(cl_mem), static_cast<const void *>(&mem))
```

<a id="sym-1629057"></a>

## boost::compute::kernel::set_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 394 · function

```
void boost::compute::kernel::set_arg(size_t index,const cl_sampler sampler)
```

AST · строки 394–397

```
396 Вызывает set_arg(index, sizeof(cl_sampler), static_cast<const void *>(&sampler))
```

<a id="sym-1629058"></a>

## boost::compute::kernel::set_arg_svm_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 400 · function

```
void boost::compute::kernel::set_arg_svm_ptr(size_t index,void * ptr)
```

AST · строки 400–412

```
402 Ветка препроцессора — #ifdef BOOST_COMPUTE_CL_VERSION_2_0
403   Объявляет — cl_int ret = clSetKernelArgSVMPointer(m_kernel, static_cast<cl_uint>(index), ptr);
404   Если (ret != CL_SUCCESS)
405     Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
407   Ветка препроцессора — #else
408     Операция — (void) index
409     Операция — (void) ptr
410     Вызывает BOOST_THROW_EXCEPTION(opencl_error(CL_INVALID_ARG_VALUE))
```

<a id="sym-1629059"></a>

## boost::compute::kernel::set_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 417 · function

```
void boost::compute::kernel::set_args(T &&...args)
```

AST · строки 417–422

```
419 Вызывает BOOST_ASSERT(sizeof...(T) <= arity())
421 Вызывает _set_args<0>(args...)
```

<a id="sym-1629060"></a>

## boost::compute::kernel::set_exec_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 431 · function

```
void boost::compute::kernel::set_exec_info(cl_kernel_exec_info info,size_t size,const void * value)
```

AST · строки 431–437

```
433 Объявляет — cl_int ret = clSetKernelExecInfo(m_kernel, info, size, value);
434 Если (ret != CL_SUCCESS)
435   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
```

<a id="sym-1629061"></a>

## boost::compute::kernel::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 441 · function

```
bool boost::compute::kernel::operator ==(const kernel & other) const
```

Результат определяет оператор == для левого операнда m_kernel и правого операнда other.m_kernel.

AST · строки 441–444

```
443 Возвращает m_kernel == other.m_kernel
```

<a id="sym-1629062"></a>

## boost::compute::kernel::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 447 · function

```
bool boost::compute::kernel::operator !=(const kernel & other) const
```

Результат определяет оператор != для левого операнда m_kernel и правого операнда other.m_kernel.

AST · строки 447–450

```
449 Возвращает m_kernel != other.m_kernel
```

<a id="sym-1629063"></a>

## boost::compute::kernel::operator cl_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 453 · function

```
boost::compute::kernel::operator cl_kernel() const
```

Границы Ctags · строки 453–456

```
455 Возвращает m_kernel
```

<a id="sym-1629064"></a>

## boost::compute::kernel::create_with_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 459 · function

```
kernel boost::compute::kernel::create_with_source(const std::string & source,const std::string & name,const context & context)
```

AST · строки 459–464

```
463 Возвращает program::build_with_source(source, context).create_kernel(name)
```

<a id="sym-1629065"></a>

## boost::compute::kernel::_set_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 470 · function

```
void boost::compute::kernel::_set_args()
```

AST · строки 470–472

```
471 Пустое тело функции.
```

<a id="sym-1629066"></a>

## boost::compute::kernel::_set_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 476 · function

```
void boost::compute::kernel::_set_args(T && arg,Args &&...rest)
```

AST · строки 476–480

```
478 Вызывает set_arg(N, arg)
479 Вызывает _set_args<N+1>(rest...)
```

<a id="sym-1629067"></a>

## boost::compute::program::create_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 487 · function

```
kernel boost::compute::program::create_kernel(const std::string & name) const
```

Возвращает результат kernel с аргументами *this, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает kernel(*this, name)
```

<a id="sym-1629068"></a>

## boost::compute::detail::set_kernel_arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 531 · function

```
boost::enable_if<is_fundamental<T>>::type boost::compute::detail::set_kernel_arg::operator ()(kernel & kernel_,size_t index,const T & value)
```

AST · строки 531–534

```
533 Вызывает kernel_.set_arg(index, sizeof(T), &value)
```

<a id="sym-1629069"></a>

## boost::compute::detail::set_kernel_arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/kernel.hpp, строка 541 · function

```
void boost::compute::detail::set_kernel_arg::operator ()(kernel & kernel_,size_t index,const char c)
```

AST · строки 541–544

```
543 Вызывает kernel_.set_arg(index, sizeof(char), &c)
```

<a id="sym-1629070"></a>

## boost::compute::lambda::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 67 · function

```
boost::compute::lambda::context::context(boost::compute::detail::meta_kernel & kernel,const Args & args_)
```

AST · строки 67–71

```
68 Инициализирует — : stream(kernel), args(args_)
70 Пустое тело функции.
```

<a id="sym-1629071"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 75 · function

```
void boost::compute::lambda::context::operator ()(proto::tag::terminal,const T & x)
```

AST · строки 75–79

```
78 Операция — stream << stream.lit(x)
```

<a id="sym-1629072"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 81 · function

```
void boost::compute::lambda::context::operator ()(proto::tag::terminal,const uchar_ & x)
```

AST · строки 81–84

```
83 Операция — stream << "(uchar)(" << stream.lit(uint_(x)) << "u)"
```

<a id="sym-1629073"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 86 · function

```
void boost::compute::lambda::context::operator ()(proto::tag::terminal,const char_ & x)
```

AST · строки 86–89

```
88 Операция — stream << "(char)(" << stream.lit(int_(x)) << ")"
```

<a id="sym-1629074"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 91 · function

```
void boost::compute::lambda::context::operator ()(proto::tag::terminal,const ushort_ & x)
```

AST · строки 91–94

```
93 Операция — stream << "(ushort)(" << stream.lit(x) << "u)"
```

<a id="sym-1629075"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 96 · function

```
void boost::compute::lambda::context::operator ()(proto::tag::terminal,const short_ & x)
```

AST · строки 96–99

```
98 Операция — stream << "(short)(" << stream.lit(x) << ")"
```

<a id="sym-1629076"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 101 · function

```
void boost::compute::lambda::context::operator ()(proto::tag::terminal,const uint_ & x)
```

AST · строки 101–104

```
103 Операция — stream << "(" << stream.lit(x) << "u)"
```

<a id="sym-1629077"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 106 · function

```
void boost::compute::lambda::context::operator ()(proto::tag::terminal,const ulong_ & x)
```

AST · строки 106–109

```
108 Операция — stream << "(" << stream.lit(x) << "ul)"
```

<a id="sym-1629078"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 111 · function

```
void boost::compute::lambda::context::operator ()(proto::tag::terminal,const long_ & x)
```

AST · строки 111–114

```
113 Операция — stream << "(" << stream.lit(x) << "l)"
```

<a id="sym-1629079"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 118 · function

```
void boost::compute::lambda::context::operator ()(proto::tag::terminal,placeholder<I>)
```

AST · строки 118–121

```
120 Операция — stream << boost::get<I>(args)
```

<a id="sym-1629080"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 163 · function

```
boost::compute::lambda::context::operator ()(proto::tag::subscript,const LHS & lhs,const RHS & rhs)
```

AST · строки 163–169

```
165 Вызывает proto::eval(lhs, *this)
166 Операция — stream << '['
167 Вызывает proto::eval(rhs, *this)
168 Операция — stream << ']'
```

<a id="sym-1629081"></a>

## boost::compute::lambda::context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 173 · function

```
void boost::compute::lambda::context::operator ()(proto::tag::if_else_,const Pred & p,const Arg1 & x,const Arg2 & y)
```

AST · строки 173–180

```
175 Вызывает proto::eval(p, *this)
176 Операция — stream << '?'
177 Вызывает proto::eval(x, *this)
178 Операция — stream << ':'
179 Вызывает proto::eval(y, *this)
```

<a id="sym-1629082"></a>

## boost::compute::lambda::detail::invoked_unary_expression::invoked_unary_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 193 · function

```
boost::compute::lambda::detail::invoked_unary_expression::invoked_unary_expression(const Expr & expr,const Arg & arg)
```

AST · строки 193–197

```
194 Инициализирует — : m_expr(expr), m_arg(arg)
196 Пустое тело функции.
```

<a id="sym-1629083"></a>

## boost::compute::lambda::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 205 · function

```
boost::compute::detail::meta_kernel & boost::compute::lambda::detail::operator <<(boost::compute::detail::meta_kernel & kernel,const invoked_unary_expression<Expr,Arg> & expr)
```

AST · строки 205–212

```
208 Объявляет — context<boost::tuple<Arg> > ctx(kernel, boost::make_tuple(expr.m_arg));
209 Вызывает proto::eval(expr.m_expr, ctx)
211 Возвращает kernel
```

<a id="sym-1629084"></a>

## boost::compute::lambda::detail::invoked_binary_expression::invoked_binary_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 219 · function

```
boost::compute::lambda::detail::invoked_binary_expression::invoked_binary_expression(const Expr & expr,const Arg1 & arg1,const Arg2 & arg2)
```

AST · строки 219–226

```
222 Инициализирует — : m_expr(expr), m_arg1(arg1), m_arg2(arg2)
225 Пустое тело функции.
```

<a id="sym-1629085"></a>

## boost::compute::lambda::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 235 · function

```
boost::compute::detail::meta_kernel & boost::compute::lambda::detail::operator <<(boost::compute::detail::meta_kernel & kernel,const invoked_binary_expression<Expr,Arg1,Arg2> & expr)
```

AST · строки 235–245

```
238 Объявляет — context<boost::tuple<Arg1, Arg2> > ctx( kernel, boost::make_tuple(expr.m_arg1, expr.m_arg2) );
242 Вызывает proto::eval(expr.m_expr, ctx)
244 Возвращает kernel
```

<a id="sym-1629086"></a>

## boost::compute::lambda::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 260 · function

```
expression boost::compute::lambda::expression::expression(const Expr & expr=Expr ())
```

AST · строки 260–263

```
261 Инициализирует — : base_type(expr)
262 Пустое тело функции.
```

<a id="sym-1629087"></a>

## boost::compute::lambda::expression::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 300 · function

```
detail::invoked_unary_expression<expression<Expr>,Arg> boost::compute::lambda::expression::operator ()(const Arg & x) const
```

AST · строки 300–303

```
302 Возвращает detail::invoked_unary_expression<expression<Expr>, Arg>(*this, x)
```

<a id="sym-1629088"></a>

## boost::compute::lambda::expression::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 307 · function

```
detail::invoked_binary_expression<expression<Expr>,Arg1,Arg2> boost::compute::lambda::expression::operator ()(const Arg1 & x,const Arg2 & y) const
```

AST · строки 307–314

```
309 Возвращает detail::invoked_binary_expression< expression<Expr>, Arg1, Arg2 >(*this, x, y)
```

<a id="sym-1629089"></a>

## boost::compute::lambda::expression::operator function<R(A1)>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 318 · function

```
boost::compute::lambda::expression::operator function<R(A1)>() const
```

Границы Ctags · строки 318–333

```
320 Объявляет — using ::boost::compute::detail::meta_kernel;
322 Объявляет — std::stringstream source;
324 Объявляет — ::boost::compute::detail::meta_kernel_variable<A1> arg1("x");
326 Операция — source << "inline " << type_name<R>() << " lambda" << ::boost::compute::detail::generate_argument_list<R(A1)>('x') << "{\n" << "    return " << meta_kernel::expr_to_string((*this)(arg1)) << ";\n" << "}\n"
332 Возвращает make_function_from_source<R(A1)>("lambda", source.str())
```

<a id="sym-1629090"></a>

## boost::compute::lambda::expression::operator function<R(A1, A2)>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/context.hpp, строка 336 · function

```
boost::compute::lambda::expression::operator function<R(A1, A2)>() const
```

Границы Ctags · строки 336–352

```
338 Объявляет — using ::boost::compute::detail::meta_kernel;
340 Объявляет — std::stringstream source;
342 Объявляет — ::boost::compute::detail::meta_kernel_variable<A1> arg1("x");
343 Объявляет — ::boost::compute::detail::meta_kernel_variable<A1> arg2("y");
345 Операция — source << "inline " << type_name<R>() << " lambda" << ::boost::compute::detail::generate_argument_list<R(A1, A2)>('x') << "{\n" << "    return " << meta_kernel::expr_to_string((*this)(arg1, arg2)) << ";\n" << "}\n"
351 Возвращает make_function_from_source<R(A1, A2)>("lambda", source.str())
```

<a id="sym-1629091"></a>

## boost::compute::lambda::detail::get_func::make_get_suffix::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/get.hpp, строка 52 · function

```
std::string boost::compute::lambda::detail::get_func::make_get_suffix::value()
```

AST · строки 52–66

```
54 Вызывает BOOST_STATIC_ASSERT(N < 16)
56 Объявляет — std::stringstream stream;
58 Если (N < 10)
59   Операция — stream << ".s" << uint_(N)
61 Иначе
61   Если (N < 16)
62     Операция — stream << ".s" << char('a' + (N - 10))
65 Возвращает stream.str()
```

<a id="sym-1629092"></a>

## boost::compute::lambda::detail::get_func::make_get_suffix::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/get.hpp, строка 73 · function

```
std::string boost::compute::lambda::detail::get_func::make_get_suffix::value()
```

AST · строки 73–83

```
75 Вызывает BOOST_STATIC_ASSERT(N < 2)
77 Если (N == 0)
78   Возвращает ".first"
80 Иначе
81   Возвращает ".second"
```

<a id="sym-1629093"></a>

## boost::compute::lambda::detail::get_func::dispatch_apply_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/get.hpp, строка 103 · function

```
BOOST_PP_REPEAT_FROM_TO (1,BOOST_COMPUTE_MAX_ARITY,BOOST_COMPUTE_LAMBDA_GET_MAKE_TUPLE_SUFFIX,~)void boost::compute::lambda::detail::get_func::dispatch_apply_terminal(Context & ctx,const Arg & arg)
```

AST · строки 103–109

```
105 Операция — typedef typename make_get_result_type<Context, Arg>::type T;
107 Вызывает proto::eval(arg, ctx)
108 Операция — ctx.stream << make_get_suffix<T>::value()
```

<a id="sym-1629094"></a>

## boost::compute::lambda::detail::get_func::dispatch_apply_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/get.hpp, строка 112 · function

```
void boost::compute::lambda::detail::get_func::dispatch_apply_terminal(Context & ctx,placeholder<I>)
```

AST · строки 112–115

```
114 Операция — ctx.stream << ::boost::compute::get<N>()(::boost::get<I>(ctx.args))
```

<a id="sym-1629095"></a>

## boost::compute::lambda::detail::get_func::dispatch_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/get.hpp, строка 118 · function

```
void boost::compute::lambda::detail::get_func::dispatch_apply(Context & ctx,const Arg & arg,proto::tag::terminal)
```

AST · строки 118–121

```
120 Вызывает dispatch_apply_terminal(ctx, proto::value(arg))
```

<a id="sym-1629096"></a>

## boost::compute::lambda::detail::get_func::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/get.hpp, строка 124 · function

```
void boost::compute::lambda::detail::get_func::apply(Context & ctx,const Arg & arg)
```

AST с фрагментами · строки 124–127

```
126 Фрагмент с неоднозначным синтаксисом — dispatch_apply(ctx, arg, typename proto::tag_of<Arg>::type())
126 Операция — ;
```

<a id="sym-1629097"></a>

## boost::compute::lambda::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/get.hpp, строка 137 · function

```
proto::result_of::make_expr<proto::tag::function,detail::get_func<N>,const Arg &>::type const boost::compute::lambda::get(const Arg & arg)
```

AST · строки 137–142

```
139 Возвращает proto::make_expr<proto::tag::function>( detail::get_func<N>(), ::boost::ref(arg) )
```

<a id="sym-1629098"></a>

## boost::compute::lambda::detail::make_pair_func::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/make_pair.hpp, строка 37 · function

```
void boost::compute::lambda::detail::make_pair_func::apply(Context & ctx,const Arg1 & arg1,const Arg2 & arg2)
```

AST · строки 37–49

```
39 Операция — typedef typename lambda::result_of<Arg1, typename Context::args_tuple>::type T1;
40 Операция — typedef typename lambda::result_of<Arg2, typename Context::args_tuple>::type T2;
42 Операция — ctx.stream << "boost_make_pair("
43 Операция — ctx.stream << type_name<T1>() << ", "
44 Вызывает proto::eval(arg1, ctx)
45 Операция — ctx.stream << ", "
46 Операция — ctx.stream << type_name<T2>() << ", "
47 Вызывает proto::eval(arg2, ctx)
48 Операция — ctx.stream << ")"
```

<a id="sym-1629099"></a>

## boost::compute::lambda::make_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/lambda/make_pair.hpp, строка 59 · function

```
proto::result_of::make_expr<proto::tag::function,detail::make_pair_func,const Arg1 &,const Arg2 &>::type const boost::compute::lambda::make_pair(const Arg1 & first,const Arg2 & second)
```

AST · строки 59–64

```
61 Возвращает proto::make_expr<proto::tag::function>( detail::make_pair_func(), ::boost::ref(first), ::boost::ref(second) )
```

<a id="sym-1629100"></a>

## boost::compute::local_buffer::local_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/local_buffer.hpp, строка 39 · function

```
boost::compute::local_buffer::local_buffer(const size_t size)
```

AST · строки 39–42

```
40 Инициализирует — : m_size(size)
41 Пустое тело функции.
```

<a id="sym-1629101"></a>

## boost::compute::local_buffer::local_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/local_buffer.hpp, строка 45 · function

```
boost::compute::local_buffer::local_buffer(const local_buffer & other)
```

AST · строки 45–48

```
46 Инициализирует — : m_size(other.m_size)
47 Пустое тело функции.
```

<a id="sym-1629102"></a>

## boost::compute::local_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/local_buffer.hpp, строка 51 · function

```
local_buffer & boost::compute::local_buffer::operator =(const local_buffer & other)
```

Границы Ctags · строки 51–58

```
53 Если (this != &other)
54   Записывает в m_size значение other.m_size
57 Возвращает *this
```

<a id="sym-1629103"></a>

## boost::compute::local_buffer::~local_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/local_buffer.hpp, строка 61 · function

```
boost::compute::local_buffer::~local_buffer()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1629104"></a>

## boost::compute::local_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/local_buffer.hpp, строка 66 · function

```
size_t boost::compute::local_buffer::size() const
```

AST · строки 66–69

```
68 Возвращает m_size
```

<a id="sym-1629105"></a>

## boost::compute::detail::set_kernel_arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/local_buffer.hpp, строка 81 · function

```
void boost::compute::detail::set_kernel_arg::operator ()(kernel & kernel_,size_t index,const local_buffer<T> & buffer)
```

AST · строки 81–84

```
83 Вызывает kernel_.set_arg(index, buffer.size() * sizeof(T), 0)
```

<a id="sym-1629106"></a>

## boost::compute::detail::svm_ptr_index_expr::svm_ptr_index_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 40 · function

```
boost::compute::detail::svm_ptr_index_expr::svm_ptr_index_expr(const svm_ptr<T> & svm_ptr,const IndexExpr & expr)
```

AST · строки 40–45

```
42 Инициализирует — : m_svm_ptr(svm_ptr), m_expr(expr)
44 Пустое тело функции.
```

<a id="sym-1629107"></a>

## boost::compute::detail::svm_ptr_index_expr::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 47 · function

```
boost::compute::detail::svm_ptr_index_expr::operator T() const
```

Границы Ctags · строки 47–66

```
49 Вызывает BOOST_STATIC_ASSERT_MSG(boost::is_integral<IndexExpr>::value, "Index expression must be integral")
52 Вызывает BOOST_ASSERT(m_svm_ptr.get())
54 Объявляет — const context &context = m_svm_ptr.get_context();
55 Объявляет — const device &device = context.get_device();
56 Объявляет — command_queue queue(context, device);
58 Объявляет — T value;
59 Объявляет — T* ptr = static_cast<T*>(m_svm_ptr.get()) + static_cast<std::ptrdiff_t>(m_expr);
61 Вызывает queue.enqueue_svm_map(static_cast<void*>(ptr), sizeof(T), CL_MAP_READ)
62 Записывает в value значение *(ptr)
63 Вызывает queue.enqueue_svm_unmap(static_cast<void*>(ptr)).wait()
65 Возвращает value
```

<a id="sym-1629108"></a>

## boost::compute::svm_ptr::svm_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 85 · function

```
boost::compute::svm_ptr::svm_ptr()
```

AST · строки 85–88

```
86 Инициализирует — : m_ptr(0)
87 Пустое тело функции.
```

<a id="sym-1629109"></a>

## boost::compute::svm_ptr::svm_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 90 · function

```
boost::compute::svm_ptr::svm_ptr(void * ptr,const context & context)
```

AST · строки 90–94

```
91 Инициализирует — : m_ptr(static_cast<T*>(ptr)), m_context(context)
93 Пустое тело функции.
```

<a id="sym-1629110"></a>

## boost::compute::svm_ptr::svm_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 96 · function

```
boost::compute::svm_ptr::svm_ptr(const svm_ptr<T> & other)
```

AST · строки 96–100

```
97 Инициализирует — : m_ptr(other.m_ptr), m_context(other.m_context)
99 Пустое тело функции.
```

<a id="sym-1629111"></a>

## boost::compute::svm_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 102 · function

```
svm_ptr<T> & boost::compute::svm_ptr::operator =(const svm_ptr<T> & other)
```

Границы Ctags · строки 102–107

```
104 Записывает в m_ptr значение other.m_ptr
105 Записывает в m_context значение other.m_context
106 Возвращает *this
```

<a id="sym-1629112"></a>

## boost::compute::svm_ptr::~svm_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 109 · function

```
boost::compute::svm_ptr::~svm_ptr()
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-1629113"></a>

## boost::compute::svm_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 113 · function

```
void * boost::compute::svm_ptr::get() const
```

AST · строки 113–116

```
115 Возвращает m_ptr
```

<a id="sym-1629114"></a>

## boost::compute::svm_ptr::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 118 · function

```
svm_ptr<T> boost::compute::svm_ptr::operator +(difference_type n)
```

AST · строки 118–121

```
120 Возвращает svm_ptr<T>(m_ptr + n, m_context)
```

<a id="sym-1629115"></a>

## boost::compute::svm_ptr::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 123 · function

```
difference_type boost::compute::svm_ptr::operator -(svm_ptr<T> other)
```

AST · строки 123–127

```
125 Вызывает BOOST_ASSERT(other.m_context == m_context)
126 Возвращает m_ptr - other.m_ptr
```

<a id="sym-1629116"></a>

## boost::compute::svm_ptr::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 129 · function

```
const context & boost::compute::svm_ptr::get_context() const
```

Границы Ctags · строки 129–132

```
131 Возвращает m_context
```

<a id="sym-1629117"></a>

## boost::compute::svm_ptr::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 134 · function

```
bool boost::compute::svm_ptr::operator ==(const svm_ptr<T> & other) const
```

AST · строки 134–137

```
136 Возвращает (other.m_context == m_context) && (m_ptr == other.m_ptr)
```

<a id="sym-1629118"></a>

## boost::compute::svm_ptr::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 139 · function

```
bool boost::compute::svm_ptr::operator !=(const svm_ptr<T> & other) const
```

AST · строки 139–142

```
141 Возвращает (other.m_context != m_context) || (m_ptr != other.m_ptr)
```

<a id="sym-1629119"></a>

## boost::compute::svm_ptr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 149 · function

```
detail::svm_ptr_index_expr<T,Expr> boost::compute::svm_ptr::operator [](const Expr & expr) const
```

AST · строки 149–155

```
151 Вызывает BOOST_ASSERT(m_ptr)
153 Возвращает detail::svm_ptr_index_expr<T, Expr>(*this, expr)
```

<a id="sym-1629120"></a>

## boost::compute::detail::set_kernel_arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory/svm_ptr.hpp, строка 169 · function

```
void boost::compute::detail::set_kernel_arg::operator ()(kernel & kernel_,size_t index,const svm_ptr<T> & ptr)
```

AST · строки 169–172

```
171 Вызывает kernel_.set_arg_svm_ptr(index, ptr.get())
```

<a id="sym-1629121"></a>

## boost::compute::memory_object::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 58 · function

```
cl_mem & boost::compute::memory_object::get() const
```

Границы Ctags · строки 58–61

```
60 Возвращает const_cast<cl_mem &>(m_mem)
```

<a id="sym-1629122"></a>

## boost::compute::memory_object::get_memory_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 64 · function

```
size_t boost::compute::memory_object::get_memory_size() const
```

AST · строки 64–67

```
66 Возвращает get_memory_info<size_t>(CL_MEM_SIZE)
```

<a id="sym-1629123"></a>

## boost::compute::memory_object::get_memory_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 70 · function

```
cl_mem_object_type boost::compute::memory_object::get_memory_type() const
```

AST · строки 70–73

```
72 Возвращает get_memory_info<cl_mem_object_type>(CL_MEM_TYPE)
```

<a id="sym-1629124"></a>

## boost::compute::memory_object::get_memory_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 76 · function

```
cl_mem_flags boost::compute::memory_object::get_memory_flags() const
```

AST · строки 76–79

```
78 Возвращает get_memory_info<cl_mem_flags>(CL_MEM_FLAGS)
```

<a id="sym-1629125"></a>

## boost::compute::memory_object::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 82 · function

```
context boost::compute::memory_object::get_context() const
```

AST · строки 82–85

```
84 Возвращает context(get_memory_info<cl_context>(CL_MEM_CONTEXT))
```

<a id="sym-1629126"></a>

## boost::compute::memory_object::get_host_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 88 · function

```
void * boost::compute::memory_object::get_host_ptr() const
```

AST · строки 88–91

```
90 Возвращает get_memory_info<void *>(CL_MEM_HOST_PTR)
```

<a id="sym-1629127"></a>

## boost::compute::memory_object::reference_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 94 · function

```
uint_ boost::compute::memory_object::reference_count() const
```

AST · строки 94–97

```
96 Возвращает get_memory_info<uint_>(CL_MEM_REFERENCE_COUNT)
```

<a id="sym-1629128"></a>

## boost::compute::memory_object::get_memory_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 103 · function

```
T boost::compute::memory_object::get_memory_info(cl_mem_info info) const
```

AST · строки 103–106

```
105 Возвращает detail::get_object_info<T>(clGetMemObjectInfo, m_mem, info)
```

<a id="sym-1629129"></a>

## boost::compute::memory_object::set_destructor_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 115 · function

```
void boost::compute::memory_object::set_destructor_callback(void (BOOST_COMPUTE_CL_CALLBACK * callback)(cl_mem memobj,void * user_data),void * user_data=0)
```

AST · строки 115–124

```
120 Объявляет — cl_int ret = clSetMemObjectDestructorCallback(m_mem, callback, user_data);
121 Если (ret != CL_SUCCESS)
122   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
```

<a id="sym-1629130"></a>

## boost::compute::memory_object::set_destructor_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 133 · function

```
void boost::compute::memory_object::set_destructor_callback(Function callback)
```

AST · строки 133–139

```
135 Вызывает set_destructor_callback( destructor_callback_invoker, new boost::function<void()>(callback) )
```

<a id="sym-1629131"></a>

## boost::compute::memory_object::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 143 · function

```
bool boost::compute::memory_object::operator ==(const memory_object & other) const
```

Результат определяет оператор == для левого операнда m_mem и правого операнда other.m_mem.

AST · строки 143–146

```
145 Возвращает m_mem == other.m_mem
```

<a id="sym-1629132"></a>

## boost::compute::memory_object::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 149 · function

```
bool boost::compute::memory_object::operator !=(const memory_object & other) const
```

Результат определяет оператор != для левого операнда m_mem и правого операнда other.m_mem.

AST · строки 149–152

```
151 Возвращает m_mem != other.m_mem
```

<a id="sym-1629133"></a>

## boost::compute::memory_object::destructor_callback_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 158 · function

```
void BOOST_COMPUTE_CL_CALLBACK boost::compute::memory_object::destructor_callback_invoker(cl_mem,void * user_data)
```

AST · строки 158–166

```
160 Объявляет — boost::function<void()> *callback = static_cast<boost::function<void()> *>(user_data);
163 Вызывает (*callback)()
165 Операция — delete callback
```

<a id="sym-1629134"></a>

## boost::compute::memory_object::memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 171 · function

```
boost::compute::memory_object::memory_object()
```

AST · строки 171–174

```
172 Инициализирует — : m_mem(0)
173 Пустое тело функции.
```

<a id="sym-1629135"></a>

## boost::compute::memory_object::memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 177 · function

```
boost::compute::memory_object::memory_object(cl_mem mem,bool retain=true)
```

AST · строки 177–183

```
178 Инициализирует — : m_mem(mem)
180 Если (m_mem && retain)
181   Вызывает clRetainMemObject(m_mem)
```

<a id="sym-1629136"></a>

## boost::compute::memory_object::memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 186 · function

```
boost::compute::memory_object::memory_object(const memory_object & other)
```

AST · строки 186–192

```
187 Инициализирует — : m_mem(other.m_mem)
189 Если (m_mem)
190   Вызывает clRetainMemObject(m_mem)
```

<a id="sym-1629137"></a>

## boost::compute::memory_object::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 195 · function

```
memory_object & boost::compute::memory_object::operator =(const memory_object & other)
```

Границы Ctags · строки 195–210

```
197 Если (this != &other)
198   Если (m_mem)
199     Вызывает clReleaseMemObject(m_mem)
202   Записывает в m_mem значение other.m_mem
204   Если (m_mem)
205     Вызывает clRetainMemObject(m_mem)
209 Возвращает *this
```

<a id="sym-1629138"></a>

## boost::compute::memory_object::memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 214 · function

```
boost::compute::memory_object::memory_object(memory_object && other)
```

AST · строки 214–218

```
215 Инициализирует — : m_mem(other.m_mem)
217 Записывает в other.m_mem значение 0
```

<a id="sym-1629139"></a>

## boost::compute::memory_object::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 221 · function

```
memory_object & boost::compute::memory_object::operator =(memory_object && other)
```

Границы Ctags · строки 221–231

```
223 Если (m_mem)
224   Вызывает clReleaseMemObject(m_mem)
227 Записывает в m_mem значение other.m_mem
228 Записывает в other.m_mem значение 0
230 Возвращает *this
```

<a id="sym-1629140"></a>

## boost::compute::memory_object::~memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 235 · function

```
boost::compute::memory_object::~memory_object()
```

AST · строки 235–242

```
237 Если (m_mem)
238   Вызывает BOOST_COMPUTE_ASSERT_CL_SUCCESS( clReleaseMemObject(m_mem) )
```

<a id="sym-1629141"></a>

## boost::compute::detail::set_kernel_arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/memory_object.hpp, строка 254 · function

```
void boost::compute::detail::set_kernel_arg::operator ()(kernel & kernel_,size_t index,const memory_object & mem)
```

AST · строки 254–257

```
256 Вызывает kernel_.set_arg(index, mem.get())
```

<a id="sym-1629142"></a>

## boost::compute::pipe::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 36 · function

```
boost::compute::pipe::pipe()
```

AST · строки 36–39

```
37 Инициализирует — : memory_object()
38 Пустое тело функции.
```

<a id="sym-1629143"></a>

## boost::compute::pipe::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 43 · function

```
boost::compute::pipe::pipe(cl_mem mem,bool retain=true)
```

AST · строки 43–46

```
44 Инициализирует — : memory_object(mem, retain)
45 Пустое тело функции.
```

<a id="sym-1629144"></a>

## boost::compute::pipe::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 49 · function

```
boost::compute::pipe::pipe(const context & context,uint_ pipe_packet_size,uint_ pipe_max_packets,cl_mem_flags flags=read_write,const cl_pipe_properties * properties=0)
```

AST · строки 49–65

```
55 Объявляет — cl_int error = 0;
56 Записывает в m_mem значение clCreatePipe(context, flags, pipe_packet_size, pipe_max_packets, properties, &error)
62 Если (!m_mem)
63   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
```

<a id="sym-1629145"></a>

## boost::compute::pipe::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 68 · function

```
boost::compute::pipe::pipe(const pipe & other)
```

AST · строки 68–71

```
69 Инициализирует — : memory_object(other)
70 Пустое тело функции.
```

<a id="sym-1629146"></a>

## boost::compute::pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 74 · function

```
pipe & boost::compute::pipe::operator =(const pipe & other)
```

Границы Ctags · строки 74–81

```
76 Если (this != &other)
77   Вызывает memory_object::operator=(other)
80 Возвращает *this
```

<a id="sym-1629147"></a>

## boost::compute::pipe::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 85 · function

```
boost::compute::pipe::pipe(pipe && other)
```

AST · строки 85–88

```
86 Инициализирует — : memory_object(std::move(other))
87 Пустое тело функции.
```

<a id="sym-1629148"></a>

## boost::compute::pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 91 · function

```
pipe & boost::compute::pipe::operator =(pipe && other)
```

Границы Ctags · строки 91–96

```
93 Вызывает memory_object::operator=(std::move(other))
95 Возвращает *this
```

<a id="sym-1629149"></a>

## boost::compute::pipe::~pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 100 · function

```
boost::compute::pipe::~pipe()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-1629150"></a>

## boost::compute::pipe::packet_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 105 · function

```
uint_ boost::compute::pipe::packet_size() const
```

AST · строки 105–108

```
107 Возвращает get_info<uint_>(CL_PIPE_PACKET_SIZE)
```

<a id="sym-1629151"></a>

## boost::compute::pipe::max_packets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 111 · function

```
uint_ boost::compute::pipe::max_packets() const
```

AST · строки 111–114

```
113 Возвращает get_info<uint_>(CL_PIPE_MAX_PACKETS)
```

<a id="sym-1629152"></a>

## boost::compute::pipe::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 120 · function

```
T boost::compute::pipe::get_info(cl_pipe_info info) const
```

AST · строки 120–123

```
122 Возвращает detail::get_object_info<T>(clGetPipeInfo, m_mem, info)
```

<a id="sym-1629153"></a>

## boost::compute::pipe::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 127 · prototype

```
detail::get_object_info_type<pipe,Enum>::type boost::compute::pipe::get_info() const
```

Комментарий исходника

```
\overload
```

<a id="sym-1629154"></a>

## boost::compute::detail::set_kernel_arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/pipe.hpp, строка 142 · function

```
void boost::compute::detail::set_kernel_arg::operator ()(kernel & kernel_,size_t index,const pipe & pipe_)
```

AST · строки 142–145

```
144 Вызывает kernel_.set_arg(index, pipe_.get())
```

<a id="sym-1629155"></a>

## boost::compute::platform::platform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 41 · function

```
boost::compute::platform::platform(cl_platform_id id)
```

AST · строки 41–44

```
42 Инициализирует — : m_platform(id)
43 Пустое тело функции.
```

<a id="sym-1629156"></a>

## boost::compute::platform::platform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 47 · function

```
boost::compute::platform::platform(const platform & other)
```

AST · строки 47–50

```
48 Инициализирует — : m_platform(other.m_platform)
49 Пустое тело функции.
```

<a id="sym-1629157"></a>

## boost::compute::platform::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 53 · function

```
platform & boost::compute::platform::operator =(const platform & other)
```

Границы Ctags · строки 53–60

```
55 Если (this != &other)
56   Записывает в m_platform значение other.m_platform
59 Возвращает *this
```

<a id="sym-1629158"></a>

## boost::compute::platform::~platform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 63 · function

```
boost::compute::platform::~platform()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-1629159"></a>

## boost::compute::platform::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 68 · function

```
cl_platform_id boost::compute::platform::id() const
```

AST · строки 68–71

```
70 Возвращает m_platform
```

<a id="sym-1629160"></a>

## boost::compute::platform::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 74 · function

```
std::string boost::compute::platform::name() const
```

AST · строки 74–77

```
76 Возвращает get_info<std::string>(CL_PLATFORM_NAME)
```

<a id="sym-1629161"></a>

## boost::compute::platform::vendor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 80 · function

```
std::string boost::compute::platform::vendor() const
```

AST · строки 80–83

```
82 Возвращает get_info<std::string>(CL_PLATFORM_VENDOR)
```

<a id="sym-1629162"></a>

## boost::compute::platform::profile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 86 · function

```
std::string boost::compute::platform::profile() const
```

AST · строки 86–89

```
88 Возвращает get_info<std::string>(CL_PLATFORM_PROFILE)
```

<a id="sym-1629163"></a>

## boost::compute::platform::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 92 · function

```
std::string boost::compute::platform::version() const
```

AST · строки 92–95

```
94 Возвращает get_info<std::string>(CL_PLATFORM_VERSION)
```

<a id="sym-1629164"></a>

## boost::compute::platform::extensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 98 · function

```
std::vector<std::string> boost::compute::platform::extensions() const
```

AST · строки 98–108

```
100 Объявляет — std::string extensions_string = get_info<std::string>(CL_PLATFORM_EXTENSIONS);
102 Объявляет — std::vector<std::string> extensions_vector;
103 Вызывает boost::split(extensions_vector, extensions_string, boost::is_any_of("\t "), boost::token_compress_on)
107 Возвращает extensions_vector
```

<a id="sym-1629165"></a>

## boost::compute::platform::supports_extension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 112 · function

```
bool boost::compute::platform::supports_extension(const std::string & name) const
```

AST · строки 112–118

```
114 Объявляет — const std::vector<std::string> extensions = this->extensions();
116 Возвращает std::find( extensions.begin(), extensions.end(), name) != extensions.end()
```

<a id="sym-1629166"></a>

## boost::compute::platform::devices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 121 · function

```
std::vector<device> boost::compute::platform::devices(cl_device_type type=CL_DEVICE_TYPE_ALL) const
```

AST · строки 121–145

```
123 Объявляет — size_t count = device_count(type);
124 Если (count == 0)
126   Возвращает std::vector<device>()
129 Объявляет — std::vector<cl_device_id> device_ids(count);
130 Объявляет — cl_int ret = clGetDeviceIDs(m_platform, type, static_cast<cl_uint>(count), &device_ids[0], 0);
135 Если (ret != CL_SUCCESS)
136   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
139 Объявляет — std::vector<device> devices;
140 Цикл — for(cl_uint i = 0; i < count; i++)
141   Вызывает devices.push_back(device(device_ids[i]))
144 Возвращает devices
```

<a id="sym-1629167"></a>

## boost::compute::platform::device_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 148 · function

```
size_t boost::compute::platform::device_count(cl_device_type type=CL_DEVICE_TYPE_ALL) const
```

AST · строки 148–164

```
150 Объявляет — cl_uint count = 0;
151 Объявляет — cl_int ret = clGetDeviceIDs(m_platform, type, 0, 0, &count);
152 Если (ret != CL_SUCCESS)
153   Если (ret == CL_DEVICE_NOT_FOUND)
155     Возвращает 0
157   Иначе
159     Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
163 Возвращает count
```

<a id="sym-1629168"></a>

## boost::compute::platform::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 170 · function

```
T boost::compute::platform::get_info(cl_platform_info info) const
```

AST · строки 170–173

```
172 Возвращает detail::get_object_info<T>(clGetPlatformInfo, m_platform, info)
```

<a id="sym-1629169"></a>

## boost::compute::platform::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 178 · prototype

```
detail::get_object_info_type<platform,Enum>::type boost::compute::platform::get_info() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1629170"></a>

## boost::compute::platform::get_extension_function_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 182 · function

```
void * boost::compute::platform::get_extension_function_address(const char * function_name) const
```

AST · строки 182–190

```
184 Ветка препроцессора — #ifdef BOOST_COMPUTE_CL_VERSION_1_2
185   Возвращает clGetExtensionFunctionAddressForPlatform(m_platform, function_name)
187   Ветка препроцессора — #else
188     Возвращает clGetExtensionFunctionAddress(function_name)
```

<a id="sym-1629171"></a>

## boost::compute::platform::unload_compiler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 193 · function

```
void boost::compute::platform::unload_compiler()
```

AST · строки 193–200

```
195 Ветка препроцессора — #ifdef BOOST_COMPUTE_CL_VERSION_1_2
196   Вызывает clUnloadPlatformCompiler(m_platform)
197   Ветка препроцессора — #else
198     Вызывает clUnloadCompiler()
```

<a id="sym-1629172"></a>

## boost::compute::platform::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 203 · function

```
bool boost::compute::platform::operator ==(const platform & other) const
```

Результат определяет оператор == для левого операнда m_platform и правого операнда other.m_platform.

AST · строки 203–206

```
205 Возвращает m_platform == other.m_platform
```

<a id="sym-1629173"></a>

## boost::compute::platform::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 209 · function

```
bool boost::compute::platform::operator !=(const platform & other) const
```

Результат определяет оператор != для левого операнда m_platform и правого операнда other.m_platform.

AST · строки 209–212

```
211 Возвращает m_platform != other.m_platform
```

<a id="sym-1629174"></a>

## boost::compute::platform::check_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 216 · function

```
bool boost::compute::platform::check_version(int major,int minor) const
```

AST · строки 216–229

```
218 Объявляет — std::stringstream stream;
219 Операция — stream << version()
221 Объявляет — int actual_major, actual_minor;
222 Вызывает stream.ignore(7)
223 Операция — stream >> actual_major
224 Вызывает stream.ignore(1)
225 Операция — stream >> actual_minor
227 Возвращает actual_major > major || (actual_major == major && actual_minor >= minor)
```

<a id="sym-1629175"></a>

## boost::compute::device::platform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/platform.hpp, строка 250 · function

```
boost::compute::device::platform() const
```

AST · строки 250–253

```
252 Возвращает boost::compute::platform(get_info<CL_DEVICE_PLATFORM>())
```

<a id="sym-1629176"></a>

## boost::compute::program::program

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 78 · function

```
boost::compute::program::program()
```

AST · строки 78–81

```
79 Инициализирует — : m_program(0)
80 Пустое тело функции.
```

<a id="sym-1629177"></a>

## boost::compute::program::program

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 85 · function

```
boost::compute::program::program(cl_program program,bool retain=true)
```

AST · строки 85–91

```
86 Инициализирует — : m_program(program)
88 Если (m_program && retain)
89   Вызывает clRetainProgram(m_program)
```

<a id="sym-1629178"></a>

## boost::compute::program::program

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 94 · function

```
boost::compute::program::program(const program & other)
```

AST · строки 94–100

```
95 Инициализирует — : m_program(other.m_program)
97 Если (m_program)
98   Вызывает clRetainProgram(m_program)
```

<a id="sym-1629179"></a>

## boost::compute::program::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 103 · function

```
program & boost::compute::program::operator =(const program & other)
```

Границы Ctags · строки 103–118

```
105 Если (this != &other)
106   Если (m_program)
107     Вызывает clReleaseProgram(m_program)
110   Записывает в m_program значение other.m_program
112   Если (m_program)
113     Вызывает clRetainProgram(m_program)
117 Возвращает *this
```

<a id="sym-1629180"></a>

## boost::compute::program::program

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 122 · function

```
boost::compute::program::program(program && other)
```

AST · строки 122–126

```
123 Инициализирует — : m_program(other.m_program)
125 Записывает в other.m_program значение 0
```

<a id="sym-1629181"></a>

## boost::compute::program::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 129 · function

```
program & boost::compute::program::operator =(program && other)
```

Границы Ctags · строки 129–139

```
131 Если (m_program)
132   Вызывает clReleaseProgram(m_program)
135 Записывает в m_program значение other.m_program
136 Записывает в other.m_program значение 0
138 Возвращает *this
```

<a id="sym-1629182"></a>

## boost::compute::program::~program

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 143 · function

```
boost::compute::program::~program()
```

AST · строки 143–150

```
145 Если (m_program)
146   Вызывает BOOST_COMPUTE_ASSERT_CL_SUCCESS( clReleaseProgram(m_program) )
```

<a id="sym-1629183"></a>

## boost::compute::program::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 153 · function

```
cl_program & boost::compute::program::get() const
```

Границы Ctags · строки 153–156

```
155 Возвращает const_cast<cl_program &>(m_program)
```

<a id="sym-1629184"></a>

## boost::compute::program::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 159 · function

```
std::string boost::compute::program::source() const
```

AST · строки 159–162

```
161 Возвращает get_info<std::string>(CL_PROGRAM_SOURCE)
```

<a id="sym-1629185"></a>

## boost::compute::program::binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 165 · function

```
std::vector<unsigned char> boost::compute::program::binary() const
```

AST · строки 165–181

```
167 Объявляет — size_t binary_size = get_info<size_t>(CL_PROGRAM_BINARY_SIZES);
168 Объявляет — std::vector<unsigned char> binary(binary_size);
170 Объявляет — unsigned char *binary_ptr = &binary[0];
171 Объявляет — cl_int error = clGetProgramInfo(m_program, CL_PROGRAM_BINARIES, sizeof(unsigned char **), &binary_ptr, 0);
176 Если (error != CL_SUCCESS)
177   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
180 Возвращает binary
```

<a id="sym-1629186"></a>

## boost::compute::program::il_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 185 · function

```
std::vector<unsigned char> boost::compute::program::il_binary() const
```

AST · строки 185–188

```
187 Возвращает get_info<std::vector<unsigned char> >(CL_PROGRAM_IL)
```

<a id="sym-1629187"></a>

## boost::compute::program::get_devices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 191 · function

```
std::vector<device> boost::compute::program::get_devices() const
```

AST · строки 191–202

```
193 Объявляет — std::vector<cl_device_id> device_ids = get_info<std::vector<cl_device_id> >(CL_PROGRAM_DEVICES);
196 Объявляет — std::vector<device> devices;
197 Цикл — for(size_t i = 0; i < device_ids.size(); i++)
198   Вызывает devices.push_back(device(device_ids[i]))
201 Возвращает devices
```

<a id="sym-1629188"></a>

## boost::compute::program::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 205 · function

```
context boost::compute::program::get_context() const
```

AST · строки 205–208

```
207 Возвращает context(get_info<cl_context>(CL_PROGRAM_CONTEXT))
```

<a id="sym-1629189"></a>

## boost::compute::program::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 214 · function

```
T boost::compute::program::get_info(cl_program_info info) const
```

AST · строки 214–217

```
216 Возвращает detail::get_object_info<T>(clGetProgramInfo, m_program, info)
```

<a id="sym-1629190"></a>

## boost::compute::program::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 222 · prototype

```
detail::get_object_info_type<program,Enum>::type boost::compute::program::get_info() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1629191"></a>

## boost::compute::program::get_build_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 235 · function

```
T boost::compute::program::get_build_info(cl_program_build_info info,const device & device) const
```

AST · строки 235–238

```
237 Возвращает detail::get_object_info<T>(clGetProgramBuildInfo, m_program, info, device.id())
```

<a id="sym-1629192"></a>

## boost::compute::program::build

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 256 · function

```
void boost::compute::program::build(const std::string & options=std::string ())
```

AST · строки 256–282

```
258 Объявляет — const char *options_string = 0;
260 Если (!options.empty())
261   Записывает в options_string значение options.c_str()
264 Объявляет — cl_int ret = clBuildProgram(m_program, 0, 0, options_string, 0, 0);
266 Ветка препроцессора — #ifdef BOOST_COMPUTE_DEBUG_KERNEL_COMPILATION
267   Если (ret != CL_SUCCESS)
269     Операция — std::cerr << "Boost.Compute: " << "kernel compilation failed (" << ret << ")\n" << "--- source ---\n" << source() << "\n--- build log ---\n" << build_log() << std::endl
279 Если (ret != CL_SUCCESS)
280   Вызывает BOOST_THROW_EXCEPTION(program_build_failure(ret, build_log()))
```

<a id="sym-1629193"></a>

## boost::compute::program::BOOST_THROW_EXCEPTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 331 · prototype

```
boost::compute::program::BOOST_THROW_EXCEPTION(opencl_error (ret))
```

[Одноимённые определения макроса](macros.md#macro-149)

Употребления имени в той же области · [строка 177](symbols-1630.md#sym-1629185) · [строка 280](symbols-1630.md#sym-1629192) · [строка 364](symbols-1630.md#sym-1629194) · [строка 419](symbols-1630.md#sym-1629200)

<a id="sym-1629194"></a>

## boost::compute::program::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 340 · function

```
program boost::compute::program::link(const std::vector<program> & programs,const context & context,const std::string & options=std::string ())
```

AST · строки 340–368

```
344 Объявляет — const char *options_string = 0;
346 Если (!options.empty())
347   Записывает в options_string значение options.c_str()
350 Объявляет — cl_int ret;
351 Объявляет — cl_program program_ = clLinkProgram( context.get(), 0, 0, options_string, static_cast<uint_>(programs.size()), reinterpret_cast<const cl_program*>(&programs[0]), 0, 0, &ret );
363 Если (!program_)
364   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
367 Возвращает program(program_, false)
```

<a id="sym-1629195"></a>

## boost::compute::program::build_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 372 · function

```
std::string boost::compute::program::build_log() const
```

AST · строки 372–375

```
374 Возвращает get_build_info<std::string>(CL_PROGRAM_BUILD_LOG, get_devices().front())
```

<a id="sym-1629196"></a>

## boost::compute::program::create_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 384 · prototype

```
kernel boost::compute::program::create_kernel(const std::string & name) const
```

[Разбор связанной реализации](symbols-1630.md#sym-1629067)

Комментарий исходника

```
Creates and returns a new kernel object for \p name.

For example, to create the \c "foo" kernel (after the program has been
created and built):
\code
boost::compute::kernel foo_kernel = foo_program.create_kernel("foo");
\endcode
```

<a id="sym-1629197"></a>

## boost::compute::program::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 387 · function

```
bool boost::compute::program::operator ==(const program & other) const
```

Результат определяет оператор == для левого операнда m_program и правого операнда other.m_program.

AST · строки 387–390

```
389 Возвращает m_program == other.m_program
```

<a id="sym-1629198"></a>

## boost::compute::program::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 393 · function

```
bool boost::compute::program::operator !=(const program & other) const
```

Результат определяет оператор != для левого операнда m_program и правого операнда other.m_program.

AST · строки 393–396

```
395 Возвращает m_program != other.m_program
```

<a id="sym-1629199"></a>

## boost::compute::program::operator cl_program

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 399 · function

```
boost::compute::program::operator cl_program() const
```

Границы Ctags · строки 399–402

```
401 Возвращает m_program
```

<a id="sym-1629200"></a>

## boost::compute::program::create_with_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 407 · function

```
program boost::compute::program::create_with_source(const std::string & source,const context & context)
```

AST · строки 407–423

```
410 Объявляет — const char *source_string = source.c_str();
412 Объявляет — cl_int error = 0;
413 Объявляет — cl_program program_ = clCreateProgramWithSource(context, uint_(1), &source_string, 0, &error);
418 Если (!program_)
419   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
422 Возвращает program(program_, false)
```

<a id="sym-1629201"></a>

## boost::compute::program::create_with_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 428 · function

```
program boost::compute::program::create_with_source(const std::vector<std::string> & sources,const context & context)
```

AST · строки 428–447

```
431 Объявляет — std::vector<const char*> source_strings(sources.size());
432 Цикл — for(size_t i = 0; i < sources.size(); i++)
433   Записывает в source_strings[i] значение sources[i].c_str()
436 Объявляет — cl_int error = 0;
437 Объявляет — cl_program program_ = clCreateProgramWithSource(context, uint_(sources.size()), &source_strings[0], 0, &error);
442 Если (!program_)
443   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
446 Возвращает program(program_, false)
```

<a id="sym-1629202"></a>

## boost::compute::program::create_with_source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 452 · function

```
program boost::compute::program::create_with_source_file(const std::string & file,const context & context)
```

AST · строки 452–457

```
456 Возвращает create_with_source(read_source_file(file), context)
```

<a id="sym-1629203"></a>

## boost::compute::program::create_with_source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 462 · function

```
program boost::compute::program::create_with_source_file(const std::vector<std::string> & files,const context & context)
```

AST · строки 462–484

```
465 Объявляет — std::vector<std::string> sources(files.size());
467 Цикл — for(size_t i = 0; i < files.size(); ++i)
469   Объявляет — std::ifstream stream(files[i].c_str());
471   Если (stream.fail())
472     Вызывает BOOST_THROW_EXCEPTION(std::ios_base::failure("failed to create stream."))
476   Записывает в sources[i] значение std::string( (std::istreambuf_iterator<char>(stream)), std::istreambuf_iterator<char>() )
483 Возвращает create_with_source(sources, context)
```

<a id="sym-1629204"></a>

## boost::compute::program::create_with_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 490 · function

```
program boost::compute::program::create_with_binary(const unsigned char * binary,size_t binary_size,const context & context)
```

AST · строки 490–513

```
494 Объявляет — const cl_device_id device = context.get_device().id();
496 Объявляет — cl_int error = 0;
497 Объявляет — cl_int binary_status = 0;
498 Объявляет — cl_program program_ = clCreateProgramWithBinary(context, uint_(1), &device, &binary_size, &binary, &binary_status, &error);
505 Если (!program_)
506   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
508 Если (binary_status != CL_SUCCESS)
509   Вызывает BOOST_THROW_EXCEPTION(opencl_error(binary_status))
512 Возвращает program(program_, false)
```

<a id="sym-1629205"></a>

## boost::compute::program::create_with_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 518 · function

```
program boost::compute::program::create_with_binary(const std::vector<unsigned char> & binary,const context & context)
```

AST · строки 518–522

```
521 Возвращает create_with_binary(&binary[0], binary.size(), context)
```

<a id="sym-1629206"></a>

## boost::compute::program::create_with_binary_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 527 · function

```
program boost::compute::program::create_with_binary_file(const std::string & file,const context & context)
```

AST · строки 527–541

```
531 Объявляет — std::ifstream stream(file.c_str(), std::ios::in | std::ios::binary);
534 Объявляет — std::vector<unsigned char> binary( (std::istreambuf_iterator<char>(stream)), std::istreambuf_iterator<char>() );
540 Возвращает create_with_binary(&binary[0], binary.size(), context)
```

<a id="sym-1629207"></a>

## boost::compute::program::create_with_builtin_kernels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 550 · function

```
program boost::compute::program::create_with_builtin_kernels(const context & context,const std::vector<device> & devices,const std::string & kernel_names)
```

AST · строки 550–569

```
554 Объявляет — cl_int error = 0;
556 Объявляет — cl_program program_ = clCreateProgramWithBuiltInKernels( context.get(), static_cast<uint_>(devices.size()), reinterpret_cast<const cl_device_id *>(&devices[0]), kernel_names.c_str(), &error );
564 Если (!program_)
565   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
568 Возвращает program(program_, false)
```

<a id="sym-1629208"></a>

## boost::compute::program::create_with_il

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 579 · function

```
program boost::compute::program::create_with_il(const void * il_binary,const size_t il_size,const context & context)
```

AST · строки 579–594

```
583 Объявляет — cl_int error = 0;
585 Объявляет — cl_program program_ = clCreateProgramWithIL( context.get(), il_binary, il_size, &error );
589 Если (!program_)
590   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
593 Возвращает program(program_, false)
```

<a id="sym-1629209"></a>

## boost::compute::program::create_with_il

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 602 · function

```
program boost::compute::program::create_with_il(const std::vector<unsigned char> & il_binary,const context & context)
```

AST · строки 602–606

```
605 Возвращает create_with_il(&il_binary[0], il_binary.size(), context)
```

<a id="sym-1629210"></a>

## boost::compute::program::create_with_il_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 614 · function

```
program boost::compute::program::create_with_il_file(const std::string & file,const context & context)
```

AST · строки 614–628

```
618 Объявляет — std::ifstream stream(file.c_str(), std::ios::in | std::ios::binary);
621 Объявляет — std::vector<unsigned char> il( (std::istreambuf_iterator<char>(stream)), std::istreambuf_iterator<char>() );
627 Возвращает create_with_il(&il[0], il.size(), context)
```

<a id="sym-1629211"></a>

## boost::compute::program::build_with_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 638 · function

```
program boost::compute::program::build_with_source(const std::string & source,const context & context,const std::string & options=std::string ())
```

AST · строки 638–693

```
644 Ветка препроцессора — #ifdef BOOST_COMPUTE_USE_OFFLINE_CACHE
646   Объявляет — device d = context.get_device();
647   Объявляет — platform p = d.platform();
649   Объявляет — detail::sha1 hash;
650   Вызывает hash.process( p.name() ) .process( p.version() ) .process( d.name() ) .process( options ) .process( source )
656   Объявляет — std::string hash_string = hash;
659   Защищённый блок — try
660     Объявляет — boost::optional<program> prog = load_program_binary(hash_string, context);
662     Если (prog)
663       Вызывает prog->build(options)
664       Возвращает *prog
666     Обработчик исключения — catch (...)
672 Объявляет — const char *source_string = source.c_str();
674 Объявляет — cl_int error = 0;
675 Объявляет — cl_program program_ = clCreateProgramWithSource(context, uint_(1), &source_string, 0, &error);
680 Если (!program_)
681   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
684 Объявляет — program prog(program_, false);
685 Вызывает prog.build(options)
687 Ветка препроцессора — #ifdef BOOST_COMPUTE_USE_OFFLINE_CACHE
689   Вызывает save_program_binary(hash_string, prog)
692 Возвращает prog
```

<a id="sym-1629212"></a>

## boost::compute::program::build_with_source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 702 · function

```
program boost::compute::program::build_with_source_file(const std::string & file,const context & context,const std::string & options=std::string ())
```

AST · строки 702–709

```
708 Возвращает build_with_source(read_source_file(file), context, options)
```

<a id="sym-1629213"></a>

## boost::compute::program::save_program_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 714 · function

```
void boost::compute::program::save_program_binary(const std::string & hash,const program & prog)
```

AST · строки 714–725

```
716 Объявляет — std::string fname = detail::program_binary_path(hash, true) + "kernel";
717 Объявляет — std::ofstream bfile(fname.c_str(), std::ios::binary);
718 Если (!bfile)
718   Завершает вызов без значения
720 Объявляет — std::vector<unsigned char> binary = prog.binary();
722 Объявляет — size_t binary_size = binary.size();
723 Вызывает bfile.write((char*)&binary_size, sizeof(size_t))
724 Вызывает bfile.write((char*)binary.data(), binary_size)
```

<a id="sym-1629214"></a>

## boost::compute::program::load_program_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 728 · function

```
boost::optional<program> boost::compute::program::load_program_binary(const std::string & hash,const context & ctx)
```

AST · строки 728–749

```
732 Объявляет — std::string fname = detail::program_binary_path(hash) + "kernel";
733 Объявляет — std::ifstream bfile(fname.c_str(), std::ios::binary);
734 Если (!bfile)
734   Возвращает boost::optional<program>()
736 Объявляет — size_t binary_size;
737 Объявляет — std::vector<unsigned char> binary;
739 Вызывает bfile.read((char*)&binary_size, sizeof(size_t))
741 Вызывает binary.resize(binary_size)
742 Вызывает bfile.read((char*)binary.data(), binary_size)
744 Возвращает boost::optional<program>( program::create_with_binary( binary.data(), binary_size, ctx ) )
```

<a id="sym-1629215"></a>

## boost::compute::program::read_source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/program.hpp, строка 752 · function

```
std::string boost::compute::program::read_source_file(const std::string & file)
```

AST · строки 752–766

```
755 Объявляет — std::ifstream stream(file.c_str());
757 Если (stream.fail())
758   Вызывает BOOST_THROW_EXCEPTION(std::ios_base::failure("failed to create stream."))
762 Возвращает std::string( (std::istreambuf_iterator<char>(stream)), std::istreambuf_iterator<char>() )
```

<a id="sym-1629216"></a>

## boost::compute::bernoulli_distribution::bernoulli_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/bernoulli_distribution.hpp, строка 43 · function

```
boost::compute::bernoulli_distribution::bernoulli_distribution(RealType p=0.5f)
```

AST · строки 43–46

```
44 Инициализирует — : m_p(p)
45 Пустое тело функции.
```

<a id="sym-1629217"></a>

## boost::compute::bernoulli_distribution::~bernoulli_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/bernoulli_distribution.hpp, строка 49 · function

```
boost::compute::bernoulli_distribution::~bernoulli_distribution()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1629218"></a>

## boost::compute::bernoulli_distribution::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/bernoulli_distribution.hpp, строка 54 · function

```
RealType boost::compute::bernoulli_distribution::p() const
```

AST · строки 54–57

```
56 Возвращает m_p
```

<a id="sym-1629219"></a>

## boost::compute::bernoulli_distribution::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/bernoulli_distribution.hpp, строка 62 · function

```
void boost::compute::bernoulli_distribution::generate(OutputIterator first,OutputIterator last,Generator & generator,command_queue & queue)
```

AST с фрагментами · строки 62–86

```
67 Объявляет — size_t count = detail::iterator_range_size(first, last);
69 Объявляет — vector<uint_> tmp(count, queue.get_context());
70 Вызывает generator.generate(tmp.begin(), tmp.end(), queue)
72 Фрагмент с неоднозначным синтаксисом — BOOST_COMPUTE_FUNCTION(bool, scale_random, (const uint_ x), { return (convert_RealType(x) / MAX_RANDOM) <
74 Операция — PARAM
```

<a id="sym-1629220"></a>

## boost::compute::discrete_distribution::discrete_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/discrete_distribution.hpp, строка 49 · function

```
boost::compute::discrete_distribution::discrete_distribution()
```

AST · строки 49–54

```
50 Инициализирует — : m_probabilities(1, double(1)), m_scanned_probabilities(1, double(1))
52 Пустое тело функции.
```

<a id="sym-1629221"></a>

## boost::compute::discrete_distribution::discrete_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/discrete_distribution.hpp, строка 59 · function

```
boost::compute::discrete_distribution::discrete_distribution(InputIterator first,InputIterator last)
```

AST · строки 59–84

```
60 Инициализирует — : m_probabilities(first, last), m_scanned_probabilities(std::distance(first, last))
63 Если (first != last)
66   Вызывает std::partial_sum(first, last, m_scanned_probabilities.begin())
68   Объявляет — std::vector<double>::iterator i = m_probabilities.begin();
69   Объявляет — std::vector<double>::iterator j = m_scanned_probabilities.begin();
70   Цикл — for(; i != m_probabilities.end(); ++i, ++j)
74     Записывает в *i значение *i / m_scanned_probabilities.back()
77     Записывает в *j значение *j / m_scanned_probabilities.back()
80 Иначе
81   Вызывает m_probabilities.push_back(double(1))
82   Вызывает m_scanned_probabilities.push_back(double(1))
```

<a id="sym-1629222"></a>

## boost::compute::discrete_distribution::~discrete_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/discrete_distribution.hpp, строка 87 · function

```
boost::compute::discrete_distribution::~discrete_distribution()
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-1629223"></a>

## boost::compute::discrete_distribution::probabilities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/discrete_distribution.hpp, строка 92 · function

```
::std::vector<double> boost::compute::discrete_distribution::probabilities() const
```

AST · строки 92–95

```
94 Возвращает m_probabilities
```

<a id="sym-1629224"></a>

## boost::compute::discrete_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/discrete_distribution.hpp, строка 98 · function

```
result_type min boost::compute::discrete_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат result_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает result_type(0)
```

<a id="sym-1629225"></a>

## boost::compute::discrete_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/discrete_distribution.hpp, строка 104 · function

```
result_type max boost::compute::discrete_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 104–113

```
106 Объявляет — size_t type_max = static_cast<size_t>( (std::numeric_limits<result_type>::max)() );
109 Если (m_probabilities.size() - 1 > type_max)
110   Возвращает (std::numeric_limits<result_type>::max)()
112 Возвращает static_cast<result_type>(m_probabilities.size() - 1)
```

<a id="sym-1629226"></a>

## boost::compute::discrete_distribution::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/discrete_distribution.hpp, строка 118 · function

```
void boost::compute::discrete_distribution::generate(OutputIterator first,OutputIterator last,Generator & generator,command_queue & queue)
```

AST с фрагментами · строки 118–145

```
123 Объявляет — std::string source = "inline IntType scale_random(uint x)\n";
125 Записывает в source значение source + "{\n" + "float rno = convert_float(x) / UINT_MAX;\n"
128 Цикл — for(size_t i = 0; i < m_scanned_probabilities.size() - 1; i++)
130   Записывает в source значение source + "if(rno <= " + detail::make_literal<float>(m_scanned_probabilities[i]) + ")\n" + "   return " + detail::make_literal(i) + ";\n"
135 Записывает в source значение source + "return " + detail::make_literal(m_scanned_probabilities.size() - 1) + ";\n" + "}\n"
139 Вызывает BOOST_COMPUTE_FUNCTION(IntType, scale_random, (const uint_ x), {})
141 Вызывает scale_random.set_source(source)
142 Вызывает scale_random.define("IntType", type_name<IntType>())
144 Вызывает generator.generate(first, last, scale_random, queue)
```

<a id="sym-1629227"></a>

## boost::compute::linear_congruential_engine::linear_congruential_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 50 · function

```
boost::compute::linear_congruential_engine::linear_congruential_engine(command_queue & queue,result_type value=default_seed)
```

AST · строки 50–63

```
52 Инициализирует — : m_context(queue.get_context()), m_multiplicands(m_context, threads * sizeof(result_type))
56 Вызывает load_program()
59 Вызывает seed(value, queue)
62 Вызывает generate_multiplicands(queue)
```

<a id="sym-1629228"></a>

## boost::compute::linear_congruential_engine::linear_congruential_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 66 · function

```
boost::compute::linear_congruential_engine::linear_congruential_engine(const linear_congruential_engine<T> & other)
```

AST · строки 66–72

```
67 Инициализирует — : m_context(other.m_context), m_program(other.m_program), m_seed(other.m_seed), m_multiplicands(other.m_multiplicands)
71 Пустое тело функции.
```

<a id="sym-1629229"></a>

## boost::compute::linear_congruential_engine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 76 · function

```
linear_congruential_engine<T> & boost::compute::linear_congruential_engine::operator =(const linear_congruential_engine<T> & other)
```

AST · строки 76–86

```
78 Если (this != &other)
79   Записывает в m_context значение other.m_context
80   Записывает в m_program значение other.m_program
81   Записывает в m_seed значение other.m_seed
82   Записывает в m_multiplicands значение other.m_multiplicands
85 Возвращает *this
```

<a id="sym-1629230"></a>

## boost::compute::linear_congruential_engine::~linear_congruential_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 89 · function

```
boost::compute::linear_congruential_engine::~linear_congruential_engine()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1629231"></a>

## boost::compute::linear_congruential_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 99 · function

```
void boost::compute::linear_congruential_engine::seed(result_type value,command_queue & queue)
```

AST · строки 99–104

```
101 Операция — (void) queue
103 Записывает в m_seed значение value
```

<a id="sym-1629232"></a>

## boost::compute::linear_congruential_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 107 · function

```
void boost::compute::linear_congruential_engine::seed(command_queue & queue)
```

Передаёт управление seed с аргументами default_seed, queue. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает seed(default_seed, queue)
```

<a id="sym-1629233"></a>

## boost::compute::linear_congruential_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 114 · function

```
void boost::compute::linear_congruential_engine::generate(OutputIterator first,OutputIterator last,command_queue & queue)
```

AST · строки 114–144

```
116 Объявляет — size_t size = detail::iterator_range_size(first, last);
118 Объявляет — kernel fill_kernel(m_program, "fill");
119 Вызывает fill_kernel.set_arg(1, m_multiplicands)
120 Вызывает fill_kernel.set_arg(2, first.get_buffer())
122 Объявляет — size_t offset = 0;
124 Цикл — for(;;)
125   Объявляет — size_t count = 0;
126   Если (size > threads)
127     Записывает в count значение (std::min)(static_cast<size_t>(threads), size - offset)
129   Иначе
130     Записывает в count значение size
132   Вызывает fill_kernel.set_arg(0, static_cast<const uint_>(m_seed))
133   Вызывает fill_kernel.set_arg(3, static_cast<const uint_>(offset))
134   Вызывает queue.enqueue_1d_range_kernel(fill_kernel, 0, count, 0)
136   Обновляет offset операцией += с count
138   Если (offset >= size)
139     Выходит из ближайшего цикла или switch — break;
142   Вызывает update_seed(queue)
```

<a id="sym-1629234"></a>

## boost::compute::linear_congruential_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 147 · function

```
void boost::compute::linear_congruential_engine::generate(discard_iterator first,discard_iterator last,command_queue & queue)
```

AST · строки 147–160

```
149 Операция — (void) queue
151 Объявляет — size_t size = detail::iterator_range_size(first, last);
152 Объявляет — uint_ max_mult = detail::read_single_value<T>(m_multiplicands, threads-1, queue);
154 Цикл с условием — while(size >= threads)
155   Обновляет m_seed операцией *= с max_mult
156   Обновляет size операцией -= с threads
158 Обновляет m_seed операцией *= с detail::read_single_value<T>(m_multiplicands, size-1, queue)
```

<a id="sym-1629235"></a>

## boost::compute::linear_congruential_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 165 · function

```
void boost::compute::linear_congruential_engine::generate(OutputIterator first,OutputIterator last,Function op,command_queue & queue)
```

AST · строки 165–170

```
167 Объявляет — vector<T> tmp(std::distance(first, last), queue.get_context());
168 Вызывает generate(tmp.begin(), tmp.end(), queue)
169 Вызывает transform(tmp.begin(), tmp.end(), first, op, queue)
```

<a id="sym-1629236"></a>

## boost::compute::linear_congruential_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 173 · function

```
void boost::compute::linear_congruential_engine::discard(size_t z,command_queue & queue)
```

AST · строки 173–176

```
175 Вызывает generate(discard_iterator(0), discard_iterator(z), queue)
```

<a id="sym-1629237"></a>

## boost::compute::linear_congruential_engine::generate_multiplicands

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 181 · function

```
void boost::compute::linear_congruential_engine::generate_multiplicands(command_queue & queue)
```

AST · строки 181–188

```
183 Объявляет — kernel multiplicand_kernel = m_program.create_kernel("multiplicand");
185 Вызывает multiplicand_kernel.set_arg(0, m_multiplicands)
187 Вызывает queue.enqueue_task(multiplicand_kernel)
```

<a id="sym-1629238"></a>

## boost::compute::linear_congruential_engine::update_seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 191 · function

```
void boost::compute::linear_congruential_engine::update_seed(command_queue & queue)
```

AST · строки 191–195

```
193 Обновляет m_seed операцией *= с detail::read_single_value<T>(m_multiplicands, threads-1, queue)
```

<a id="sym-1629239"></a>

## boost::compute::linear_congruential_engine::load_program

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/linear_congruential_engine.hpp, строка 198 · function

```
void boost::compute::linear_congruential_engine::load_program()
```

AST · строки 198–226

```
200 Объявляет — boost::shared_ptr<program_cache> cache = program_cache::get_global_cache(m_context);
203 Объявляет — std::string cache_key = std::string("__boost_linear_congruential_engine_") + type_name<T>();
206 Объявляет — const char source[] = "__kernel void multiplicand(__global uint *multiplicands)\n" "{\n" "    uint a = 1099087573;\n" "    multiplicands[0] = a;\n" "    for(uint i = 1; i < 1024; i++){\n" "        multiplicands[i] = a * multiplicands[i-1];\n" "    }\n" "}\n" "__kernel void fill(const uint seed,\n" "                   __global uint *multiplicands,\n" "                   __global uint *result," "                   const uint offset)\n" "{\n" "    const uint i = get_global_id(0);\n" "    result[offset+i] = seed * multiplicands[i];\n" "}\n";
225 Записывает в m_program значение cache->get_or_build(cache_key, std::string(), source, m_context)
```

<a id="sym-1629240"></a>

## boost::compute::mersenne_twister_engine::mersenne_twister_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 43 · function

```
boost::compute::mersenne_twister_engine::mersenne_twister_engine(command_queue & queue,result_type value=default_seed)
```

AST · строки 43–53

```
45 Инициализирует — : m_context(queue.get_context()), m_state_buffer(m_context, n * sizeof(result_type))
49 Вызывает load_program()
52 Вызывает seed(value, queue)
```

<a id="sym-1629241"></a>

## boost::compute::mersenne_twister_engine::mersenne_twister_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 56 · function

```
boost::compute::mersenne_twister_engine::mersenne_twister_engine(const mersenne_twister_engine<T> & other)
```

AST · строки 56–62

```
57 Инициализирует — : m_context(other.m_context), m_state_index(other.m_state_index), m_program(other.m_program), m_state_buffer(other.m_state_buffer)
61 Пустое тело функции.
```

<a id="sym-1629242"></a>

## boost::compute::mersenne_twister_engine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 65 · function

```
mersenne_twister_engine<T> & boost::compute::mersenne_twister_engine::operator =(const mersenne_twister_engine<T> & other)
```

Границы Ctags · строки 65–75

```
67 Если (this != &other)
68   Записывает в m_context значение other.m_context
69   Записывает в m_state_index значение other.m_state_index
70   Записывает в m_program значение other.m_program
71   Записывает в m_state_buffer значение other.m_state_buffer
74 Возвращает *this
```

<a id="sym-1629243"></a>

## boost::compute::mersenne_twister_engine::~mersenne_twister_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 78 · function

```
boost::compute::mersenne_twister_engine::~mersenne_twister_engine()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1629244"></a>

## boost::compute::mersenne_twister_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 88 · function

```
void boost::compute::mersenne_twister_engine::seed(result_type value,command_queue & queue)
```

AST · строки 88–97

```
90 Объявляет — kernel seed_kernel = m_program.create_kernel("seed");
91 Вызывает seed_kernel.set_arg(0, value)
92 Вызывает seed_kernel.set_arg(1, m_state_buffer)
94 Вызывает queue.enqueue_task(seed_kernel)
96 Записывает в m_state_index значение 0
```

<a id="sym-1629245"></a>

## boost::compute::mersenne_twister_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 100 · function

```
void boost::compute::mersenne_twister_engine::seed(command_queue & queue)
```

Передаёт управление seed с аргументами default_seed, queue. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает seed(default_seed, queue)
```

<a id="sym-1629246"></a>

## boost::compute::mersenne_twister_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 107 · function

```
void boost::compute::mersenne_twister_engine::generate(OutputIterator first,OutputIterator last,command_queue & queue)
```

AST · строки 107–140

```
109 Объявляет — const size_t size = detail::iterator_range_size(first, last);
111 Объявляет — kernel fill_kernel(m_program, "fill");
112 Вызывает fill_kernel.set_arg(0, m_state_buffer)
113 Вызывает fill_kernel.set_arg(2, first.get_buffer())
115 Объявляет — size_t offset = 0;
116 Объявляет — size_t &p = m_state_index;
118 Цикл — for(;;)
119   Объявляет — size_t count = 0;
120   Если (size > n)
121     Записывает в count значение (std::min)(static_cast<size_t>(n), size - offset)
123   Иначе
124     Записывает в count значение size
126   Вызывает fill_kernel.set_arg(1, static_cast<const uint_>(p))
127   Вызывает fill_kernel.set_arg(3, static_cast<const uint_>(offset))
128   Вызывает queue.enqueue_1d_range_kernel(fill_kernel, 0, count, 0)
130   Обновляет p операцией += с count
131   Обновляет offset операцией += с count
133   Если (offset >= size)
134     Выходит из ближайшего цикла или switch — break;
137   Вызывает generate_state(queue)
138   Записывает в p значение 0
```

<a id="sym-1629247"></a>

## boost::compute::mersenne_twister_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 143 · function

```
void boost::compute::mersenne_twister_engine::generate(discard_iterator first,discard_iterator last,command_queue & queue)
```

AST · строки 143–148

```
145 Операция — (void) queue
147 Обновляет m_state_index операцией += с std::distance(first, last)
```

<a id="sym-1629248"></a>

## boost::compute::mersenne_twister_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 153 · function

```
void boost::compute::mersenne_twister_engine::generate(OutputIterator first,OutputIterator last,Function op,command_queue & queue)
```

AST · строки 153–158

```
155 Объявляет — vector<T> tmp(std::distance(first, last), queue.get_context());
156 Вызывает generate(tmp.begin(), tmp.end(), queue)
157 Вызывает transform(tmp.begin(), tmp.end(), first, op, queue)
```

<a id="sym-1629249"></a>

## boost::compute::mersenne_twister_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 161 · function

```
void boost::compute::mersenne_twister_engine::discard(size_t z,command_queue & queue)
```

AST · строки 161–164

```
163 Вызывает generate(discard_iterator(0), discard_iterator(z), queue)
```

<a id="sym-1629250"></a>

## boost::compute::mersenne_twister_engine::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 168 · function

```
void boost::compute::mersenne_twister_engine::fill(OutputIterator first,OutputIterator last,command_queue & queue)
```

Передаёт управление generate с аргументами first, last, queue. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает generate(first, last, queue)
```

<a id="sym-1629251"></a>

## boost::compute::mersenne_twister_engine::generate_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 175 · function

```
void boost::compute::mersenne_twister_engine::generate_state(command_queue & queue)
```

AST · строки 175–181

```
177 Объявляет — kernel generate_state_kernel = m_program.create_kernel("generate_state");
179 Вызывает generate_state_kernel.set_arg(0, m_state_buffer)
180 Вызывает queue.enqueue_task(generate_state_kernel)
```

<a id="sym-1629252"></a>

## boost::compute::mersenne_twister_engine::load_program

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/mersenne_twister_engine.hpp, строка 184 · function

```
void boost::compute::mersenne_twister_engine::load_program()
```

AST · строки 184–240

```
186 Объявляет — boost::shared_ptr<program_cache> cache = program_cache::get_global_cache(m_context);
189 Объявляет — std::string cache_key = std::string("__boost_mersenne_twister_engine_") + type_name<T>();
192 Объявляет — const char source[] = "static uint twiddle(uint u, uint v)\n" "{\n" "    return (((u & 0x80000000U) | (v & 0x7FFFFFFFU)) >> 1) ^\n" "           ((v & 1U) ? 0x9908B0DFU : 0x0U);\n" "}\n" "__kernel void generate_state(__global uint *state)\n" "{\n" "    const uint n = 624;\n" "    const uint m = 397;\n" "    for(uint i = 0; i < (n - m); i++)\n" "        state[i] = state[i+m] ^ twiddle(state[i], state[i+1]);\n" "    for(uint i = n - m; i < (n - 1); i++)\n" "        state[i] = state[i+m-n] ^ twiddle(state[i], state[i+1]);\n" "    state[n-1] = state[m-1] ^ twiddle(state[n-1], state[0]);\n" "}\n" "__kernel void seed(const uint s, __global uint *state)\n" "{\n" "    const uint n = 624;\n" "    state[0] = s & 0xFFFFFFFFU;\n" "    for(uint i = 1; i < n; i++){\n" "        state[i] = 1812433253U * (state[i-1] ^ (state[i-1] >> 30)) + i;\n" "        state[i] &= 0xFFFFFFFFU;\n" "    }\n" "    generate_state(state);\n" "}\n" "static uint random_number(__global uint *state, const uint p)\n" "{\n" "    uint x = state[p];\n" "    x ^= (x >> 11);\n" "    x ^= (x << 7) & 0x9D2C5680U;\n" "    x ^= (x << 15) & 0xEFC60000U;\n" "    return x ^ (x >> 18);\n" "}\n" "__kernel void fill(__global uint *state,\n" "                   const uint state_index,\n" "                   __global uint *vector,\n" "                   const uint offset)\n" "{\n" "    const uint i = get_global_id(0);\n" "    vector[offset+i] = random_number(state, state_index + i);\n" "}\n";
239 Записывает в m_program значение cache->get_or_build(cache_key, std::string(), source, m_context)
```

<a id="sym-1629253"></a>

## boost::compute::normal_distribution::normal_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/normal_distribution.hpp, строка 44 · function

```
boost::compute::normal_distribution::normal_distribution(RealType mean=0.f,RealType stddev=1.f)
```

AST · строки 44–48

```
45 Инициализирует — : m_mean(mean), m_stddev(stddev)
47 Пустое тело функции.
```

<a id="sym-1629254"></a>

## boost::compute::normal_distribution::~normal_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/normal_distribution.hpp, строка 51 · function

```
boost::compute::normal_distribution::~normal_distribution()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-1629255"></a>

## boost::compute::normal_distribution::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/normal_distribution.hpp, строка 56 · function

```
result_type boost::compute::normal_distribution::mean() const
```

AST · строки 56–59

```
58 Возвращает m_mean
```

<a id="sym-1629256"></a>

## boost::compute::normal_distribution::stddev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/normal_distribution.hpp, строка 62 · function

```
result_type boost::compute::normal_distribution::stddev() const
```

AST · строки 62–65

```
64 Возвращает m_stddev
```

<a id="sym-1629257"></a>

## boost::compute::normal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/normal_distribution.hpp, строка 68 · function

```
result_type min boost::compute::normal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 68–71

```
70 Возвращает -std::numeric_limits<RealType>::infinity()
```

<a id="sym-1629258"></a>

## boost::compute::normal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/normal_distribution.hpp, строка 74 · function

```
result_type max boost::compute::normal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 74–77

```
76 Возвращает std::numeric_limits<RealType>::infinity()
```

<a id="sym-1629259"></a>

## boost::compute::normal_distribution::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/normal_distribution.hpp, строка 82 · function

```
void boost::compute::normal_distribution::generate(OutputIterator first,OutputIterator last,Generator & generator,command_queue & queue)
```

AST с фрагментами · строки 82–125

```
87 Операция — typedef typename make_vector_type<RealType, 2>::type RealType2;
89 Объявляет — size_t count = detail::iterator_range_size(first, last);
91 Объявляет — vector<uint_> tmp(count, queue.get_context());
92 Вызывает generator.generate(tmp.begin(), tmp.end(), queue)
94 Вызывает BOOST_COMPUTE_FUNCTION(RealType2, box_muller, (const uint2_ x), { const RealType one = 1; const RealType two = 2; // Use nextafter to push values down into [0,1) range; without this, floating point rounding can // lead to have x1 = 1, but that would lead to taking the log of 0, which would result in negative // infinities; by pushing the values off 1 towards 0, we ensure this won't happen. const RealType x1 = nextafter(x.x / (RealType) UINT_MAX, (RealType) 0); const RealType x2 = x.y / (RealType) UINT_MAX; const RealType rho = sqrt(-two * log(one-x1)); const RealType z1 = rho * cos(two * M_PI_F * x2); const RealType z2 = rho * sin(two * M_PI_F * x2); return (RealType2)(MEAN, MEAN) + (RealType2)(z1, z2) * (RealType2)(STDDEV, STDDEV); })
113 Вызывает box_muller.define("MEAN", boost::lexical_cast<std::string>(m_mean))
114 Вызывает box_muller.define("STDDEV", boost::lexical_cast<std::string>(m_stddev))
115 Вызывает box_muller.define("RealType", type_name<RealType>())
116 Вызывает box_muller.define("RealType2", type_name<RealType2>())
118 Вызывает transform( make_buffer_iterator<uint2_>(tmp.get_buffer(), 0), make_buffer_iterator<uint2_>(tmp.get_buffer(), count / 2), make_buffer_iterator<RealType2>(first.get_buffer(), 0), box_muller, queue )
```

<a id="sym-1629260"></a>

## boost::compute::threefry_engine::threefry_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 41 · function

```
boost::compute::threefry_engine::threefry_engine(command_queue & queue,ulong_ value=default_seed)
```

AST · строки 41–49

```
43 Инициализирует — : m_key(value), m_counter(0), m_context(queue.get_context())
48 Вызывает load_program()
```

<a id="sym-1629261"></a>

## boost::compute::threefry_engine::threefry_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 52 · function

```
boost::compute::threefry_engine::threefry_engine(const threefry_engine<T> & other)
```

AST · строки 52–58

```
53 Инициализирует — : m_key(other.m_key), m_counter(other.m_counter), m_context(other.m_context), m_program(other.m_program)
57 Пустое тело функции.
```

<a id="sym-1629262"></a>

## boost::compute::threefry_engine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 61 · function

```
threefry_engine<T> & boost::compute::threefry_engine::operator =(const threefry_engine<T> & other)
```

Границы Ctags · строки 61–71

```
63 Если (this != &other)
64   Записывает в m_key значение other.m_key
65   Записывает в m_counter значение other.m_counter
66   Записывает в m_context значение other.m_context
67   Записывает в m_program значение other.m_program
70 Возвращает *this
```

<a id="sym-1629263"></a>

## boost::compute::threefry_engine::~threefry_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 74 · function

```
boost::compute::threefry_engine::~threefry_engine()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1629264"></a>

## boost::compute::threefry_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 84 · function

```
void boost::compute::threefry_engine::seed(ulong_ value,command_queue & queue)
```

AST · строки 84–90

```
86 Операция — (void) queue
87 Записывает в m_key значение value
89 Записывает в m_counter значение 0
```

<a id="sym-1629265"></a>

## boost::compute::threefry_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 93 · function

```
void boost::compute::threefry_engine::seed(command_queue & queue)
```

Передаёт управление seed с аргументами default_seed, queue. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает seed(default_seed, queue)
```

<a id="sym-1629266"></a>

## boost::compute::threefry_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 100 · function

```
void boost::compute::threefry_engine::generate(OutputIterator first,OutputIterator last,command_queue & queue)
```

AST · строки 100–113

```
102 Объявляет — const size_t size = detail::iterator_range_size(first, last);
104 Объявляет — kernel fill_kernel(m_program, "fill");
105 Вызывает fill_kernel.set_arg(0, first.get_buffer())
106 Вызывает fill_kernel.set_arg(1, static_cast<const uint_>(size))
107 Вызывает fill_kernel.set_arg(2, m_key)
108 Вызывает fill_kernel.set_arg(3, m_counter)
110 Вызывает queue.enqueue_1d_range_kernel(fill_kernel, 0, (size + 1)/2, 0)
112 Вызывает discard(size, queue)
```

<a id="sym-1629267"></a>

## boost::compute::threefry_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 116 · function

```
void boost::compute::threefry_engine::generate(discard_iterator first,discard_iterator last,command_queue & queue)
```

AST · строки 116–121

```
118 Операция — (void) queue
119 Объявляет — ulong_ offset = std::distance(first, last);
120 Обновляет m_counter операцией += с offset
```

<a id="sym-1629268"></a>

## boost::compute::threefry_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 126 · function

```
void boost::compute::threefry_engine::generate(OutputIterator first,OutputIterator last,Function op,command_queue & queue)
```

AST · строки 126–131

```
128 Объявляет — vector<T> tmp(std::distance(first, last), queue.get_context());
129 Вызывает generate(tmp.begin(), tmp.end(), queue)
130 Вызывает ::boost::compute::transform(tmp.begin(), tmp.end(), first, op, queue)
```

<a id="sym-1629269"></a>

## boost::compute::threefry_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 134 · function

```
void boost::compute::threefry_engine::discard(size_t z,command_queue & queue)
```

AST · строки 134–137

```
136 Вызывает generate(discard_iterator(0), discard_iterator(z), queue)
```

<a id="sym-1629270"></a>

## boost::compute::threefry_engine::load_program

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/threefry_engine.hpp, строка 140 · function

```
void boost::compute::threefry_engine::load_program()
```

AST · строки 140–305

```
142 Объявляет — boost::shared_ptr<program_cache> cache = program_cache::get_global_cache(m_context);
144 Объявляет — std::string cache_key = std::string("__boost_threefry_engine_32x2");
176 Объявляет — const char source[] = "#define THREEFRY2x32_DEFAULT_ROUNDS 20\n" "#define SKEIN_KS_PARITY_32 0x1BD11BDA\n" "enum r123_enum_threefry32x2 {\n" "    R_32x2_0_0=13,\n" "    R_32x2_1_0=15,\n" "    R_32x2_2_0=26,\n" "    R_32x2_3_0= 6,\n" "    R_32x2_4_0=17,\n" "    R_32x2_5_0=29,\n" "    R_32x2_6_0=16,\n" "    R_32x2_7_0=24\n" "};\n" "static uint RotL_32(uint x, uint N)\n" "{\n" "    return (x << (N & 31)) | (x >> ((32-N) & 31));\n" "}\n" "struct r123array2x32 {\n" "    uint v[2];\n" "};\n" "typedef struct r123array2x32 threefry2x32_ctr_t;\n" "typedef struct r123array2x32 threefry2x32_key_t;\n" "threefry2x32_ctr_t threefry2x32_R(unsigned int Nrounds, threefry2x32_ctr_t in, threefry2x32_key_t k)\n" "{\n" "    threefry2x32_ctr_t X;\n" "    uint ks[3];\n" "    uint  i; \n" "    ks[2] =  SKEIN_KS_PARITY_32;\n" "    for (i=0;i < 2; i++) {\n" "        ks[i] = k.v[i];\n" "        X.v[i]  = in.v[i];\n" "        ks[2] ^= k.v[i];\n" "    }\n" "    X.v[0] += ks[0]; X.v[1] += ks[1];\n" "    if(Nrounds>0){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_0_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>1){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_1_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>2){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_2_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>3){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_3_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>3){\n" "        X.v[0] += ks[1]; X.v[1] += ks[2];\n" "        X.v[1] += 1;\n" "    }\n" "    if(Nrounds>4){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_4_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>5){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_5_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>6){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_6_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>7){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_7_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>7){\n" "        X.v[0] += ks[2]; X.v[1] += ks[0];\n" "        X.v[1] += 2;\n" "    }\n" "    if(Nrounds>8){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_0_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>9){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_1_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>10){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_2_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>11){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_3_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>11){\n" "        X.v[0] += ks[0]; X.v[1] += ks[1];\n" "        X.v[1] += 3;\n" "    }\n" "    if(Nrounds>12){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_4_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>13){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_5_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>14){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_6_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>15){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_7_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>15){\n" "        X.v[0] += ks[1]; X.v[1] += ks[2];\n" "        X.v[1] += 4;\n" "    }\n" "    if(Nrounds>16){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_0_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>17){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_1_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>18){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_2_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>19){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_3_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>19){\n" "        X.v[0] += ks[2]; X.v[1] += ks[0];\n" "        X.v[1] += 5;\n" "    }\n" "    if(Nrounds>20){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_4_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>21){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_5_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>22){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_6_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>23){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_7_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>23){\n" "        X.v[0] += ks[0]; X.v[1] += ks[1];\n" "        X.v[1] += 6;\n" "    }\n" "    if(Nrounds>24){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_0_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>25){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_1_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>26){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_2_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>27){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_3_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>27){\n" "        X.v[0] += ks[1]; X.v[1] += ks[2];\n" "        X.v[1] += 7;\n" "    }\n" "    if(Nrounds>28){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_4_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>29){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_5_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>30){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_6_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>31){  X.v[0] += X.v[1]; X.v[1] = RotL_32(X.v[1],R_32x2_7_0); X.v[1] ^= X.v[0]; }\n" "    if(Nrounds>31){\n" "        X.v[0] += ks[2]; X.v[1] += ks[0];\n" "        X.v[1] += 8;\n" "    }\n" "    return X;\n" "}\n" "__kernel void fill(__global uint * output,\n" "                   const uint output_size,\n" "                   const uint2 key,\n" "                   const uint2 counter)\n" "{\n" "    uint gid = get_global_id(0);\n" "    threefry2x32_ctr_t c;\n" "    c.v[0] = counter.x + gid;\n" "    c.v[1] = counter.y + (c.v[0] < counter.x ? 1 : 0);\n" "\n" "    threefry2x32_key_t k = { {key.x, key.y} };\n" "\n" "    threefry2x32_ctr_t result;\n" "    result = threefry2x32_R(THREEFRY2x32_DEFAULT_ROUNDS, c, k);\n" "\n" "    if(gid < output_size/2)\n" "    {\n" "       output[2 * gid] = result.v[0];\n" "       output[2 * gid + 1] = result.v[1];\n" "    }\n" "    else if(gid < (output_size+1)/2)\n" "       output[2 * gid] = result.v[0];\n" "}\n";
304 Записывает в m_program значение cache->get_or_build(cache_key, std::string(), source, m_context)
```

<a id="sym-1629271"></a>

## boost::compute::uniform_int_distribution::uniform_int_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_int_distribution.hpp, строка 45 · function

```
boost::compute::uniform_int_distribution::uniform_int_distribution(IntType a=0,IntType b=(std::numeric_limits<IntType>::max)())
```

AST · строки 45–50

```
47 Инициализирует — : m_a(a), m_b(b)
49 Пустое тело функции.
```

<a id="sym-1629272"></a>

## boost::compute::uniform_int_distribution::~uniform_int_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_int_distribution.hpp, строка 53 · function

```
boost::compute::uniform_int_distribution::~uniform_int_distribution()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1629273"></a>

## boost::compute::uniform_int_distribution::a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_int_distribution.hpp, строка 58 · function

```
result_type boost::compute::uniform_int_distribution::a() const
```

AST · строки 58–61

```
60 Возвращает m_a
```

<a id="sym-1629274"></a>

## boost::compute::uniform_int_distribution::b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_int_distribution.hpp, строка 64 · function

```
result_type boost::compute::uniform_int_distribution::b() const
```

AST · строки 64–67

```
66 Возвращает m_b
```

<a id="sym-1629275"></a>

## boost::compute::uniform_int_distribution::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_int_distribution.hpp, строка 72 · function

```
void boost::compute::uniform_int_distribution::generate(OutputIterator first,OutputIterator last,Generator & generator,command_queue & queue)
```

AST с фрагментами · строки 72–104

```
77 Объявляет — size_t size = std::distance(first, last);
78 Операция — typedef typename Generator::result_type g_result_type;
80 Объявляет — vector<g_result_type> tmp(size, queue.get_context());
81 Объявляет — vector<g_result_type> tmp2(size, queue.get_context());
83 Объявляет — uint_ bound = ((uint_(-1))/(m_b-m_a+1))*(m_b-m_a+1);
85 Объявляет — buffer_iterator<g_result_type> tmp2_iter;
87 Цикл с условием — while(size>0)
89   Вызывает generator.generate(tmp.begin(), tmp.begin() + size, queue)
90   Записывает в tmp2_iter значение copy_if(tmp.begin(), tmp.begin() + size, tmp2.begin(), _1 <= bound, queue)
92   Записывает в size значение std::distance(tmp2_iter, tmp2.end())
95 Вызывает BOOST_COMPUTE_FUNCTION(IntType, scale_random, (const g_result_type x), { return LO + (x % (HI-LO+1)); })
100 Вызывает scale_random.define("LO", boost::lexical_cast<std::string>(m_a))
101 Вызывает scale_random.define("HI", boost::lexical_cast<std::string>(m_b))
103 Вызывает transform(tmp2.begin(), tmp2.end(), first, scale_random, queue)
```

<a id="sym-1629276"></a>

## boost::compute::uniform_real_distribution::uniform_real_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_real_distribution.hpp, строка 43 · function

```
boost::compute::uniform_real_distribution::uniform_real_distribution(RealType a=0.f,RealType b=1.f)
```

AST · строки 43–48

```
44 Инициализирует — : m_a(a), m_b(b)
47 Вызывает BOOST_ASSERT(a < b)
```

<a id="sym-1629277"></a>

## boost::compute::uniform_real_distribution::~uniform_real_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_real_distribution.hpp, строка 51 · function

```
boost::compute::uniform_real_distribution::~uniform_real_distribution()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-1629278"></a>

## boost::compute::uniform_real_distribution::a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_real_distribution.hpp, строка 56 · function

```
result_type boost::compute::uniform_real_distribution::a() const
```

AST · строки 56–59

```
58 Возвращает m_a
```

<a id="sym-1629279"></a>

## boost::compute::uniform_real_distribution::b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_real_distribution.hpp, строка 62 · function

```
result_type boost::compute::uniform_real_distribution::b() const
```

AST · строки 62–65

```
64 Возвращает m_b
```

<a id="sym-1629280"></a>

## boost::compute::uniform_real_distribution::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_real_distribution.hpp, строка 70 · function

```
void boost::compute::uniform_real_distribution::generate(OutputIterator first,OutputIterator last,Generator & generator,command_queue & queue)
```

AST с фрагментами · строки 70–91

```
75 Вызывает BOOST_COMPUTE_FUNCTION(RealType, scale_random, (const uint_ x), { return nextafter(LO + (convert_RealType(x) / MAX_RANDOM) * (HI - LO), (RealType) LO); })
80 Вызывает scale_random.define("LO", detail::make_literal(m_a))
81 Вызывает scale_random.define("HI", detail::make_literal(m_b))
82 Вызывает scale_random.define("MAX_RANDOM", "UINT_MAX")
83 Вызывает scale_random.define( "convert_RealType", std::string("convert_") + type_name<RealType>() )
86 Вызывает scale_random.define("RealType", type_name<RealType>())
88 Вызывает generator.generate( first, last, scale_random, queue )
```

<a id="sym-1629281"></a>

## boost::compute::uniform_real_distribution::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/random/uniform_real_distribution.hpp, строка 95 · function

```
void boost::compute::uniform_real_distribution::fill(OutputIterator first,OutputIterator last,Generator & g,command_queue & queue)
```

Передаёт управление generate с аргументами first, last, g, queue. Сам вызов записан как отдельная инструкция.

AST · строки 95–101

```
100 Вызывает generate(first, last, g, queue)
```

<a id="sym-1629282"></a>

## boost::compute::svm_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/svm.hpp, строка 32 · function

```
svm_ptr<T> boost::compute::svm_alloc(const context & context,size_t size,cl_svm_mem_flags flags=CL_MEM_READ_WRITE,unsigned int alignment=0)
```

AST · строки 32–45

```
37 Объявляет — svm_ptr<T> ptr( clSVMAlloc(context.get(), flags, size * sizeof(T), alignment), context );
41 Если (!ptr.get())
42   Вызывает BOOST_THROW_EXCEPTION(opencl_error(CL_MEM_OBJECT_ALLOCATION_FAILURE))
44 Возвращает ptr
```

<a id="sym-1629283"></a>

## boost::compute::svm_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/svm.hpp, строка 55 · function

```
void boost::compute::svm_free(svm_ptr<T> ptr)
```

AST · строки 55–58

```
57 Вызывает clSVMFree(ptr.get_context(), ptr.get())
```

<a id="sym-1629284"></a>

## boost::compute::svm_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/svm.hpp, строка 62 · function

```
void boost::compute::svm_free(const context & context,svm_ptr<T> ptr)
```

AST · строки 62–65

```
64 Вызывает clSVMFree(context.get(), ptr.get())
```

<a id="sym-1629285"></a>

## boost::compute::system::default_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 92 · function

```
device boost::compute::system::default_device()
```

Возвращает результат init_default_device без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает init_default_device()
```

<a id="sym-1629286"></a>

## boost::compute::system::find_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 100 · function

```
device boost::compute::system::find_device(const std::string & name)
```

AST · строки 100–112

```
102 Объявляет — const std::vector<device> devices = system::devices();
103 Цикл — for(size_t i = 0; i < devices.size(); i++)
104   Объявляет — const device& device = devices[i];
106   Если (device.name() == name)
107     Возвращает device
111 Вызывает BOOST_THROW_EXCEPTION(no_device_found())
```

<a id="sym-1629287"></a>

## boost::compute::system::devices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 124 · function

```
std::vector<device> boost::compute::system::devices()
```

AST · строки 124–138

```
126 Объявляет — std::vector<device> devices;
128 Объявляет — const std::vector<platform> platforms = system::platforms();
129 Цикл — for(size_t i = 0; i < platforms.size(); i++)
130   Объявляет — const std::vector<device> platform_devices = platforms[i].devices();
132   Вызывает devices.insert( devices.end(), platform_devices.begin(), platform_devices.end() )
137 Возвращает devices
```

<a id="sym-1629288"></a>

## boost::compute::system::device_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 141 · function

```
size_t boost::compute::system::device_count()
```

AST · строки 141–151

```
143 Объявляет — size_t count = 0;
145 Объявляет — const std::vector<platform> platforms = system::platforms();
146 Цикл — for(size_t i = 0; i < platforms.size(); i++)
147   Обновляет count операцией += с platforms[i].device_count()
150 Возвращает count
```

<a id="sym-1629289"></a>

## boost::compute::system::default_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 161 · function

```
context boost::compute::system::default_context()
```

Возвращает результат init_default_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает init_default_context()
```

<a id="sym-1629290"></a>

## boost::compute::system::default_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 181 · function

```
command_queue & boost::compute::system::default_queue(const command_queue & user_queue=command_queue ())
```

Возвращает результат init_default_queue с аргументами user_queue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181–184

```
183 Возвращает init_default_queue(user_queue)
```

<a id="sym-1629291"></a>

## boost::compute::system::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 193 · function

```
void boost::compute::system::finish()
```

AST · строки 193–196

```
195 Вызывает default_queue().finish()
```

<a id="sym-1629292"></a>

## boost::compute::system::platforms

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 207 · function

```
std::vector<platform> boost::compute::system::platforms()
```

AST · строки 207–223

```
209 Объявляет — cl_uint count = 0;
210 Вызывает clGetPlatformIDs(0, 0, &count)
212 Объявляет — std::vector<platform> platforms;
213 Если (count > 0)
215   Объявляет — std::vector<cl_platform_id> platform_ids(count);
216   Вызывает clGetPlatformIDs(count, &platform_ids[0], 0)
218   Цикл — for(size_t i = 0; i < platform_ids.size(); i++)
219     Вызывает platforms.push_back(platform(platform_ids[i]))
222 Возвращает platforms
```

<a id="sym-1629293"></a>

## boost::compute::system::platform_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 226 · function

```
size_t boost::compute::system::platform_count()
```

AST · строки 226–231

```
228 Объявляет — cl_uint count = 0;
229 Вызывает clGetPlatformIDs(0, 0, &count)
230 Возвращает static_cast<size_t>(count)
```

<a id="sym-1629294"></a>

## boost::compute::system::find_default_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 235 · function

```
device boost::compute::system::find_default_device()
```

AST · строки 235–297

```
238 Объявляет — const std::vector<device> devices_ = devices();
239 Если (devices_.empty())
240   Вызывает BOOST_THROW_EXCEPTION(no_device_found())
244 Объявляет — const char *name = detail::getenv("BOOST_COMPUTE_DEFAULT_DEVICE");
245 Объявляет — const char *type = detail::getenv("BOOST_COMPUTE_DEFAULT_DEVICE_TYPE");
246 Объявляет — const char *platform = detail::getenv("BOOST_COMPUTE_DEFAULT_PLATFORM");
247 Объявляет — const char *vendor = detail::getenv("BOOST_COMPUTE_DEFAULT_VENDOR");
248 Объявляет — const char *enforce = detail::getenv("BOOST_COMPUTE_DEFAULT_ENFORCE");
250 Если (name || type || platform || vendor)
251   Цикл — for(size_t i = 0; i < devices_.size(); i++)
252     Объявляет — const device& device = devices_[i];
253     Если (name && !matches(device.name(), name))
254       Переходит к следующей итерации — continue;
256     Если (type && matches(std::string("GPU"), type))
257       Если (!(device.type() & device::gpu))
258         Переходит к следующей итерации — continue;
260     Если (type && matches(std::string("CPU"), type))
261       Если (!(device.type() & device::cpu))
262         Переходит к следующей итерации — continue;
264     Если (platform && !matches(device.platform().name(), platform))
265       Переходит к следующей итерации — continue;
267     Если (vendor && !matches(device.vendor(), vendor))
268       Переходит к следующей итерации — continue;
270     Возвращает device
273   Если (enforce && enforce[0] == '1')
274     Вызывает BOOST_THROW_EXCEPTION(no_device_found())
278 Цикл — for(size_t i = 0; i < devices_.size(); i++)
279   Объявляет — const device& device = devices_[i];
281   Если (device.type() & device::gpu)
282     Возвращает device
287 Цикл — for(size_t i = 0; i < devices_.size(); i++)
288   Объявляет — const device& device = devices_[i];
290   Если (device.type() & device::cpu)
291     Возвращает device
296 Возвращает devices_[0]
```

<a id="sym-1629295"></a>

## boost::compute::system::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 300 · function

```
bool boost::compute::system::matches(const std::string & str,const std::string & pattern)
```

AST · строки 300–303

```
302 Возвращает str.find(pattern) != std::string::npos
```

<a id="sym-1629296"></a>

## boost::compute::system::init_default_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 306 · function

```
device boost::compute::system::init_default_device(const device & user_device=device ())
```

AST · строки 306–340

```
308 Объявляет — static device default_device;
310 Ветка препроцессора — #ifdef BOOST_COMPUTE_THREAD_SAFE
311   Ветка препроцессора — #ifdef BOOST_COMPUTE_USE_CPP11
312     Объявляет — using namespace std;
313     Ветка препроцессора — #else
314       Объявляет — using namespace boost;
316   Объявляет — static atomic<bool> is_init;
317   Объявляет — static mutex init_mutex;
319   Объявляет — bool is_init_value = is_init.load(memory_order_consume);
320   Если (!is_init_value)
322     Объявляет — lock_guard<mutex> lock(init_mutex);
323     Записывает в is_init_value значение is_init.load(memory_order_consume)
324     Если (!is_init_value)
326       Записывает в default_device значение user_device.get() ? user_device : find_default_device()
329       Вызывает is_init.store(true, memory_order_release)
332   Ветка препроцессора — #else // BOOST_COMPUTE_THREAD_SAFE
333     Если (!default_device.get())
335       Записывает в default_device значение user_device.get() ? user_device : find_default_device()
339 Возвращает default_device
```

<a id="sym-1629297"></a>

## boost::compute::system::init_default_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 343 · function

```
context boost::compute::system::init_default_context(const context & user_context=context ())
```

AST · строки 343–377

```
345 Объявляет — static context default_context;
347 Ветка препроцессора — #ifdef BOOST_COMPUTE_THREAD_SAFE
348   Ветка препроцессора — #ifdef BOOST_COMPUTE_USE_CPP11
349     Объявляет — using namespace std;
350     Ветка препроцессора — #else
351       Объявляет — using namespace boost;
353   Объявляет — static atomic<bool> is_init;
354   Объявляет — static mutex init_mutex;
356   Объявляет — bool is_init_value = is_init.load(memory_order_consume);
357   Если (!is_init_value)
359     Объявляет — lock_guard<mutex> lock(init_mutex);
360     Записывает в is_init_value значение is_init.load(memory_order_consume)
361     Если (!is_init_value)
363       Записывает в default_context значение user_context.get() ? user_context : context(default_device())
366       Вызывает is_init.store(true, memory_order_release)
369   Ветка препроцессора — #else // BOOST_COMPUTE_THREAD_SAFE
370     Если (!default_context.get())
372       Записывает в default_context значение user_context.get() ? user_context : context(default_device())
376 Возвращает default_context
```

<a id="sym-1629298"></a>

## boost::compute::system::init_default_device_and_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 380 · function

```
void boost::compute::system::init_default_device_and_context(const command_queue & user_queue)
```

AST · строки 380–391

```
382 Объявляет — device user_device = user_queue.get_device();
383 Объявляет — context user_context = user_queue.get_context();
385 Если ( (user_device != init_default_device(user_device)) || (user_context != init_default_context(user_context)) )
389   Вызывает BOOST_THROW_EXCEPTION(set_default_queue_error())
```

<a id="sym-1629299"></a>

## boost::compute::system::init_default_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/system.hpp, строка 394 · function

```
command_queue & boost::compute::system::init_default_queue(const command_queue & user_queue=command_queue ())
```

Границы Ctags с фрагментами · строки 394–441

```
396 Объявляет — static command_queue default_queue;
398 Ветка препроцессора — #ifdef BOOST_COMPUTE_THREAD_SAFE
399   Ветка препроцессора — #ifdef BOOST_COMPUTE_USE_CPP11
400     Объявляет — using namespace std;
401     Ветка препроцессора — #else
402       Объявляет — using namespace boost;
404   Объявляет — static atomic<bool> is_init;
405   Объявляет — static mutex init_mutex;
407   Объявляет — bool is_init_value = is_init.load(memory_order_consume);
408   Если (!is_init_value)
410     Объявляет — lock_guard<mutex> lock(init_mutex);
411     Записывает в is_init_value значение is_init.load(memory_order_consume)
412     Если (!is_init_value)
414       Если (user_queue.get())
415         Вызывает init_default_device_and_context(user_queue)
417       Записывает в default_queue значение user_queue.get() ? user_queue : command_queue(default_context(), default_device())
421       Вызывает is_init.store(true, memory_order_release)
424   Ветка препроцессора — #else // BOOST_COMPUTE_THREAD_SAFE
425     Если (!default_queue.get())
427       Если (user_queue.get())
428         Вызывает init_default_device_and_context(user_queue)
430       Записывает в default_queue значение user_queue.get() ? user_queue : command_queue(default_context(), default_device())
435 Операция — else { BOOST_ASSERT_MSG(user_queue.get() == 0, "Default command queue has already been set.")
```

<a id="sym-1629300"></a>

## boost::compute::detail::capture_traits::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/type_traits/detail/capture_traits.hpp, строка 23 · function

```
std::string boost::compute::detail::capture_traits::type_name()
```

AST · строки 23–26

```
25 Возвращает ::boost::compute::type_name<T>()
```

<a id="sym-1629301"></a>

## boost::compute::detail::type_definition_trait::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/type_traits/type_definition.hpp, строка 23 · function

```
std::string boost::compute::detail::type_definition_trait::value()
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает std::string()
```

<a id="sym-1629302"></a>

## boost::compute::type_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/type_traits/type_definition.hpp, строка 34 · function

```
std::string boost::compute::type_definition()
```

AST · строки 34–37

```
36 Возвращает detail::type_definition_trait<T>::value()
```

<a id="sym-1629303"></a>

## boost::compute::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/type_traits/type_name.hpp, строка 96 · function

```
const char * boost::compute::type_name()
```

AST · строки 96–99

```
98 Возвращает detail::type_name_trait<T>::value()
```

<a id="sym-1629304"></a>

## boost::compute::vector_size::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/type_traits/vector_size.hpp, строка 33 · prototype

```
boost::compute::vector_size::BOOST_STATIC_CONSTANT(size_t,value=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
\internal_
```

<a id="sym-1629305"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 27 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & kernel,const std::complex<T> & x)
```

Границы Ctags · строки 27–35

```
29 Операция — typedef typename std::complex<T> value_type;
31 Операция — kernel << "(" << type_name<value_type>() << ")" << "(" << x.real() << ", " << x.imag() << ")"
34 Возвращает kernel
```

<a id="sym-1629306"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 46 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & kernel,const invoked_get<N,Arg,std::complex<T>> & expr)
```

Границы Ctags · строки 46–52

```
49 Вызывает BOOST_STATIC_ASSERT(N < 2)
51 Возвращает kernel << expr.m_arg << (N == 0 ? ".x" : ".y")
```

<a id="sym-1629307"></a>

## boost::compute::real::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 64 · function

```
detail::invoked_get<0,Arg,std::complex<T>> boost::compute::real::operator ()(const Arg & x) const
```

AST · строки 64–67

```
66 Возвращает detail::invoked_get<0, Arg, std::complex<T> >(x)
```

<a id="sym-1629308"></a>

## boost::compute::imag::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 78 · function

```
detail::invoked_get<1,Arg,std::complex<T>> boost::compute::imag::operator ()(const Arg & x) const
```

AST · строки 78–81

```
80 Возвращает detail::invoked_get<1, Arg, std::complex<T> >(x)
```

<a id="sym-1629309"></a>

## boost::compute::detail::invoked_complex_multiplies::invoked_complex_multiplies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 91 · function

```
boost::compute::detail::invoked_complex_multiplies::invoked_complex_multiplies(const Arg1 & x,const Arg2 & y)
```

AST · строки 91–95

```
92 Инициализирует — : m_x(x), m_y(y)
94 Пустое тело функции.
```

<a id="sym-1629310"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 102 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & kernel,const invoked_complex_multiplies<Arg1,Arg2,T> & expr)
```

Границы Ctags · строки 102–114

```
105 Операция — typedef typename std::complex<T> value_type;
107 Операция — kernel << "(" << type_name<value_type>() << ")" << "(" << expr.m_x << ".x*" << expr.m_y << ".x-" << expr.m_x << ".y*" << expr.m_y << ".y," << expr.m_x << ".y*" << expr.m_y << ".x+" << expr.m_x << ".x*" << expr.m_y << ".y" << ")"
113 Возвращает kernel
```

<a id="sym-1629311"></a>

## boost::compute::detail::invoked_complex_conj::invoked_complex_conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 121 · function

```
boost::compute::detail::invoked_complex_conj::invoked_complex_conj(const Arg & arg)
```

AST · строки 121–124

```
122 Инициализирует — : m_arg(arg)
123 Пустое тело функции.
```

<a id="sym-1629312"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 130 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & kernel,const invoked_complex_conj<Arg,T> & expr)
```

Границы Ctags · строки 130–139

```
133 Операция — typedef typename std::complex<T> value_type;
135 Операция — kernel << "(" << type_name<value_type>() << ")" << "(" << expr.m_arg << ".x" << ", -" << expr.m_arg << ".y" << ")"
138 Возвращает kernel
```

<a id="sym-1629313"></a>

## boost::compute::multiplies::multiplies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 149 · function

```
boost::compute::multiplies::multiplies()
```

AST · строки 149–154

```
149 Инициализирует — : function< std::complex<T> (std::complex<T>, std::complex<T>) >("complex_multiplies")
153 Пустое тело функции.
```

<a id="sym-1629314"></a>

## boost::compute::multiplies::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 158 · function

```
detail::invoked_complex_multiplies<Arg1,Arg2,T> boost::compute::multiplies::operator ()(const Arg1 & x,const Arg2 & y) const
```

AST · строки 158–161

```
160 Возвращает detail::invoked_complex_multiplies<Arg1, Arg2, T>(x, y)
```

<a id="sym-1629315"></a>

## boost::compute::conj::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 172 · function

```
detail::invoked_complex_conj<Arg,T> boost::compute::conj::operator ()(const Arg & x) const
```

AST · строки 172–175

```
174 Возвращает detail::invoked_complex_conj<Arg, T>(x)
```

<a id="sym-1629316"></a>

## boost::compute::detail::type_name_trait::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/complex.hpp, строка 184 · function

```
const char * boost::compute::detail::type_name_trait::value()
```

AST · строки 184–189

```
186 Операция — typedef typename make_vector_type<T, 2>::type vector_type;
188 Возвращает type_name<vector_type>()
```

<a id="sym-1629317"></a>

## boost::compute::detail::vector_type_desc::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 61 · function

```
Scalar & boost::compute::detail::vector_type_desc::operator [](size_t i)
```

Границы Ctags · строки 61–64

```
63 Возвращает (&x)[i]
```

<a id="sym-1629318"></a>

## boost::compute::detail::vector_type_desc::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 66 · function

```
const Scalar boost::compute::detail::vector_type_desc::operator [](size_t i) const
```

AST · строки 66–69

```
68 Возвращает (&x)[i]
```

<a id="sym-1629319"></a>

## boost::compute::detail::vector_type_desc::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 85 · function

```
Scalar & boost::compute::detail::vector_type_desc::operator [](size_t i)
```

Границы Ctags · строки 85–88

```
87 Возвращает (&s0)[i]
```

<a id="sym-1629320"></a>

## boost::compute::detail::vector_type_desc::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 90 · function

```
const Scalar boost::compute::detail::vector_type_desc::operator [](size_t i) const
```

AST · строки 90–93

```
92 Возвращает (&s0)[i]
```

<a id="sym-1629321"></a>

## boost::compute::vector_type::vector_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 113 · function

```
boost::compute::vector_type::vector_type()
```

AST · строки 113–117

```
114 Инициализирует — : base_type()
116 Вызывает BOOST_STATIC_ASSERT(sizeof(Scalar) * N == sizeof(vector_type<Scalar, N>))
```

<a id="sym-1629322"></a>

## boost::compute::vector_type::vector_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 119 · function

```
boost::compute::vector_type::vector_type(const Scalar scalar)
```

AST · строки 119–123

```
121 Цикл — for(size_t i = 0; i < N; i++)
122   Записывает в (*this)[i] значение scalar
```

<a id="sym-1629323"></a>

## boost::compute::vector_type::vector_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 125 · function

```
boost::compute::vector_type::vector_type(const vector_type<Scalar,N> & other)
```

AST · строки 125–128

```
127 Вызывает std::memcpy(this, &other, sizeof(Scalar) * N)
```

<a id="sym-1629324"></a>

## boost::compute::vector_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 131 · function

```
vector_type<Scalar,N> & boost::compute::vector_type::operator =(const vector_type<Scalar,N> & other)
```

AST · строки 131–135

```
133 Вызывает std::memcpy(this, &other, sizeof(Scalar) * N)
134 Возвращает *this
```

<a id="sym-1629325"></a>

## boost::compute::vector_type::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 137 · function

```
size_t boost::compute::vector_type::size() const
```

AST · строки 137–140

```
139 Возвращает N
```

<a id="sym-1629326"></a>

## boost::compute::vector_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 142 · function

```
bool boost::compute::vector_type::operator ==(const vector_type<Scalar,N> & other) const
```

AST · строки 142–145

```
144 Возвращает std::memcmp(this, &other, sizeof(Scalar) * N) == 0
```

<a id="sym-1629327"></a>

## boost::compute::vector_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/fundamental.hpp, строка 147 · function

```
bool boost::compute::vector_type::operator !=(const vector_type<Scalar,N> & other) const
```

AST · строки 147–150

```
149 Возвращает !(*this == other)
```

<a id="sym-1629328"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/pair.hpp, строка 29 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & kernel,const std::pair<T1,T2> & x)
```

AST · строки 29–36

```
31 Операция — kernel << "(" << type_name<std::pair<T1, T2> >() << ")" << "{" << kernel.make_lit(x.first) << ", " << kernel.make_lit(x.second) << "}"
35 Возвращает kernel
```

<a id="sym-1629329"></a>

## boost::compute::detail::inject_type_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/pair.hpp, строка 42 · function

```
void boost::compute::detail::inject_type_impl::operator ()(meta_kernel & kernel)
```

AST · строки 42–50

```
44 Операция — typedef std::pair<T1, T2> pair_type;
46 Вызывает kernel.inject_type<T1>()
47 Вызывает kernel.inject_type<T2>()
49 Вызывает kernel.add_type_declaration<pair_type>(type_definition<pair_type>())
```

<a id="sym-1629330"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/pair.hpp, строка 68 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & kernel,const invoked_get<N,Arg,std::pair<T1,T2>> & expr)
```

Границы Ctags · строки 68–74

```
71 Вызывает kernel.inject_type<std::pair<T1, T2> >()
73 Возвращает kernel << expr.m_arg << (N == 0 ? ".first" : ".second")
```

<a id="sym-1629331"></a>

## boost::compute::detail::type_name_trait::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/pair.hpp, строка 84 · function

```
const char * boost::compute::detail::type_name_trait::value()
```

AST · строки 84–92

```
86 Объявляет — static std::string name = std::string("_pair_") + type_name<T1>() + "_" + type_name<T2>() + "_t";
91 Возвращает name.c_str()
```

<a id="sym-1629332"></a>

## boost::compute::detail::type_definition_trait::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/pair.hpp, строка 99 · function

```
std::string boost::compute::detail::type_definition_trait::value()
```

AST · строки 99–110

```
101 Операция — typedef std::pair<T1, T2> pair_type;
103 Объявляет — std::stringstream declaration;
104 Операция — declaration << "typedef struct {\n" << "    " << type_name<T1>() << " first;\n" << "    " << type_name<T2>() << " second;\n" << "} " << type_name<pair_type>() << ";\n"
109 Возвращает declaration.str()
```

<a id="sym-1629333"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/size_t.hpp, строка 44 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & k,size_t v)
```

Границы Ctags · строки 44–48

```
45 Объявляет — std::ostringstream s;
46 Операция — s << v
47 Возвращает k << s.str()
```

<a id="sym-1629334"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/size_t.hpp, строка 50 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & k,ptrdiff_t v)
```

Границы Ctags · строки 50–54

```
51 Объявляет — std::ostringstream s;
52 Операция — s << v
53 Возвращает k << s.str()
```

<a id="sym-1629335"></a>

## boost::compute::detail::adapt_struct_insert_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/struct.hpp, строка 34 · function

```
std::string boost::compute::detail::adapt_struct_insert_member(T Struct::*,const char * name)
```

AST · строки 34–39

```
36 Объявляет — std::stringstream s;
37 Операция — s << "    " << type_name<T>() << " " << name << ";\n"
38 Возвращает s.str()
```

<a id="sym-1629336"></a>

## boost::compute::detail::adapt_struct_insert_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/struct.hpp, строка 43 · function

```
std::string boost::compute::detail::adapt_struct_insert_member(T (Struct::*)[N],const char * name)
```

Границы Ctags · строки 43–48

```
45 Объявляет — std::stringstream s;
46 Операция — s << "    " << type_name<T>() << " " << name << "[" << N << "]" << ";\n"
47 Возвращает s.str()
```

<a id="sym-1629337"></a>

## boost::compute::detail::type_name_trait::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/tuple.hpp, строка 164 · function

```
const char * boost::compute::detail::type_name_trait::value()
```

AST · строки 164–169

```
166 Объявляет — static std::string str = make_type_name();
168 Возвращает str.c_str()
```

<a id="sym-1629338"></a>

## boost::compute::detail::type_name_trait::make_type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/types/tuple.hpp, строка 171 · function

```
std::string boost::compute::detail::type_name_trait::make_type_name()
```

AST · строки 171–182

```
173 Операция — typedef typename std::tuple<T...> tuple_type;
175 Объявляет — std::stringstream s;
176 Операция — s << "std_tuple_"
177 Вызывает write_tuple_type_names< std::tuple_size<tuple_type>::value, T... >()(s)
180 Операция — s << "_t"
181 Возвращает s.str()
```

<a id="sym-1629339"></a>

## boost::compute::user_event::user_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/user_event.hpp, строка 33 · function

```
boost::compute::user_event::user_event(const context & context)
```

AST · строки 33–40

```
35 Объявляет — cl_int error;
36 Записывает в m_event значение clCreateUserEvent(context.get(), &error)
37 Если (!m_event)
38   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
```

<a id="sym-1629340"></a>

## boost::compute::user_event::user_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/user_event.hpp, строка 43 · function

```
boost::compute::user_event::user_event(const user_event & other)
```

AST · строки 43–46

```
44 Инициализирует — : event(other)
45 Пустое тело функции.
```

<a id="sym-1629341"></a>

## boost::compute::user_event::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/user_event.hpp, строка 49 · function

```
user_event & boost::compute::user_event::operator =(const user_event & other)
```

Границы Ctags · строки 49–54

```
51 Вызывает event::operator=(other)
53 Возвращает *this
```

<a id="sym-1629342"></a>

## boost::compute::user_event::user_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/user_event.hpp, строка 58 · function

```
boost::compute::user_event::user_event(user_event && other)
```

AST · строки 58–61

```
59 Инициализирует — : event(std::move(other))
60 Пустое тело функции.
```

<a id="sym-1629343"></a>

## boost::compute::user_event::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/user_event.hpp, строка 64 · function

```
user_event & boost::compute::user_event::operator =(user_event && other)
```

Границы Ctags · строки 64–69

```
66 Вызывает event::operator=(std::move(other))
68 Возвращает *this
```

<a id="sym-1629344"></a>

## boost::compute::user_event::set_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/user_event.hpp, строка 75 · function

```
void boost::compute::user_event::set_status(cl_int execution_status)
```

AST · строки 75–81

```
77 Объявляет — cl_int ret = clSetUserEventStatus(m_event, execution_status);
78 Если (ret != CL_SUCCESS)
79   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
```

<a id="sym-1629345"></a>

## boost::compute::dim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/dim.hpp, строка 31 · function

```
extents<sizeof...(Args)> boost::compute::dim(Args...args)
```

AST · строки 31–34

```
33 Возвращает extents<sizeof...(Args)>({ static_cast<size_t>(args)... })
```

<a id="sym-1629346"></a>

## boost::compute::dim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/dim.hpp, строка 40 · function

```
extents<1> boost::compute::dim(T arg)
```

AST · строки 40–43

```
42 Возвращает extents<1>(static_cast<size_t>(arg))
```

<a id="sym-1629347"></a>

## boost::compute::dim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/dim.hpp, строка 68 · function

```
extents<N> boost::compute::dim()
```

AST · строки 68–71

```
70 Возвращает extents<N>()
```

<a id="sym-1629348"></a>

## boost::compute::extents::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 47 · function

```
boost::compute::extents::extents()
```

Передаёт управление m_extents.fill с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает m_extents.fill(0)
```

<a id="sym-1629349"></a>

## boost::compute::extents::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 58 · function

```
boost::compute::extents::extents(size_t value)
```

Передаёт управление m_extents.fill с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает m_extents.fill(value)
```

<a id="sym-1629350"></a>

## boost::compute::extents::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 65 · function

```
boost::compute::extents::extents(std::initializer_list<size_t> values)
```

AST · строки 65–70

```
67 Вызывает BOOST_ASSERT(values.size() == N)
69 Вызывает std::copy(values.begin(), values.end(), m_extents.begin())
```

<a id="sym-1629351"></a>

## boost::compute::extents::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 74 · function

```
size_type boost::compute::extents::size() const
```

AST · строки 74–77

```
76 Возвращает N
```

<a id="sym-1629352"></a>

## boost::compute::extents::linear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 81 · function

```
size_type boost::compute::extents::linear() const
```

AST · строки 81–86

```
83 Возвращает std::accumulate( m_extents.begin(), m_extents.end(), 1, std::multiplies<size_type>() )
```

<a id="sym-1629353"></a>

## boost::compute::extents::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 92 · function

```
size_t * boost::compute::extents::data()
```

Возвращает результат m_extents.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает m_extents.data()
```

<a id="sym-1629354"></a>

## boost::compute::extents::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 98 · function

```
const size_t * boost::compute::extents::data() const
```

Возвращает результат m_extents.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает m_extents.data()
```

<a id="sym-1629355"></a>

## boost::compute::extents::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 103 · function

```
iterator boost::compute::extents::begin()
```

Возвращает результат m_extents.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает m_extents.begin()
```

<a id="sym-1629356"></a>

## boost::compute::extents::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 108 · function

```
const_iterator boost::compute::extents::begin() const
```

Возвращает результат m_extents.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает m_extents.begin()
```

<a id="sym-1629357"></a>

## boost::compute::extents::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 113 · function

```
const_iterator boost::compute::extents::cbegin() const
```

Возвращает результат m_extents.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает m_extents.cbegin()
```

<a id="sym-1629358"></a>

## boost::compute::extents::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 118 · function

```
iterator boost::compute::extents::end()
```

Возвращает результат m_extents.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает m_extents.end()
```

<a id="sym-1629359"></a>

## boost::compute::extents::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 123 · function

```
const_iterator boost::compute::extents::end() const
```

Возвращает результат m_extents.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает m_extents.end()
```

<a id="sym-1629360"></a>

## boost::compute::extents::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 128 · function

```
const_iterator boost::compute::extents::cend() const
```

Возвращает результат m_extents.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает m_extents.cend()
```

<a id="sym-1629361"></a>

## boost::compute::extents::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 134 · function

```
size_t & boost::compute::extents::operator [](size_t index)
```

Возвращает результат индексирования m_extents значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_extents.

Границы Ctags · строки 134–137

```
136 Возвращает m_extents[index]
```

<a id="sym-1629362"></a>

## boost::compute::extents::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 140 · function

```
const size_t & boost::compute::extents::operator [](size_t index) const
```

Возвращает результат индексирования m_extents значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_extents.

Границы Ctags · строки 140–143

```
142 Возвращает m_extents[index]
```

<a id="sym-1629363"></a>

## boost::compute::extents::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 146 · function

```
bool boost::compute::extents::operator ==(const extents & other) const
```

Результат определяет оператор == для левого операнда m_extents и правого операнда other.m_extents.

AST · строки 146–149

```
148 Возвращает m_extents == other.m_extents
```

<a id="sym-1629364"></a>

## boost::compute::extents::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/extents.hpp, строка 152 · function

```
bool boost::compute::extents::operator !=(const extents & other) const
```

Результат определяет оператор != для левого операнда m_extents и правого операнда other.m_extents.

AST · строки 152–155

```
154 Возвращает m_extents != other.m_extents
```

<a id="sym-1629365"></a>

## boost::compute::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/invoke.hpp, строка 65 · prototype

```
BOOST_PP_REPEAT_FROM_TO (1,BOOST_COMPUTE_MAX_ARITY,BOOST_COMPUTE_DETAIL_DEFINE_INVOKE,~)typename result_of<Function (Args...)>::type boost::compute::invoke(const Function & function,command_queue & queue,const Args &...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629366"></a>

## boost::compute::program_cache::program_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 57 · function

```
boost::compute::program_cache::program_cache(size_t capacity)
```

AST · строки 57–60

```
58 Инициализирует — : m_cache(capacity)
59 Пустое тело функции.
```

<a id="sym-1629367"></a>

## boost::compute::program_cache::~program_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 63 · function

```
boost::compute::program_cache::~program_cache()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-1629368"></a>

## boost::compute::program_cache::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 68 · function

```
size_t boost::compute::program_cache::size() const
```

Возвращает результат m_cache.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает m_cache.size()
```

<a id="sym-1629369"></a>

## boost::compute::program_cache::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 74 · function

```
size_t boost::compute::program_cache::capacity() const
```

Возвращает результат m_cache.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает m_cache.capacity()
```

<a id="sym-1629370"></a>

## boost::compute::program_cache::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 80 · function

```
void boost::compute::program_cache::clear()
```

Передаёт управление m_cache.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает m_cache.clear()
```

<a id="sym-1629371"></a>

## boost::compute::program_cache::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 87 · function

```
boost::optional<program> boost::compute::program_cache::get(const std::string & key)
```

AST · строки 87–90

```
89 Возвращает m_cache.get(std::make_pair(key, std::string()))
```

<a id="sym-1629372"></a>

## boost::compute::program_cache::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 94 · function

```
boost::optional<program> boost::compute::program_cache::get(const std::string & key,const std::string & options)
```

AST · строки 94–97

```
96 Возвращает m_cache.get(std::make_pair(key, options))
```

<a id="sym-1629373"></a>

## boost::compute::program_cache::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 100 · function

```
void boost::compute::program_cache::insert(const std::string & key,const program & program)
```

AST · строки 100–103

```
102 Вызывает insert(key, std::string(), program)
```

<a id="sym-1629374"></a>

## boost::compute::program_cache::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 106 · function

```
void boost::compute::program_cache::insert(const std::string & key,const std::string & options,const program & program)
```

AST · строки 106–109

```
108 Вызывает m_cache.insert(std::make_pair(key, options), program)
```

<a id="sym-1629375"></a>

## boost::compute::program_cache::get_or_build

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 129 · function

```
program boost::compute::program_cache::get_or_build(const std::string & key,const std::string & options,const std::string & source,const context & context)
```

AST · строки 129–141

```
134 Объявляет — boost::optional<program> p = get(key, options);
135 Если (!p)
136   Записывает в p значение program::build_with_source(source, context, options)
138   Вызывает insert(key, options, *p)
140 Возвращает *p
```

<a id="sym-1629376"></a>

## boost::compute::program_cache::get_global_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/program_cache.hpp, строка 149 · function

```
boost::shared_ptr<program_cache> boost::compute::program_cache::get_global_cache(const context & context)
```

AST · строки 149–163

```
151 Операция — typedef detail::lru_cache<cl_context, boost::shared_ptr<program_cache> > cache_map;
153 Вызывает BOOST_COMPUTE_DETAIL_GLOBAL_STATIC(cache_map, caches, (8))
155 Объявляет — boost::optional<boost::shared_ptr<program_cache> > cache = caches.get(context.get());
156 Если (!cache)
157   Записывает в cache значение boost::make_shared<program_cache>(64)
159   Вызывает caches.insert(context.get(), *cache)
162 Возвращает *cache
```

<a id="sym-1629377"></a>

## boost::compute::wait_list::wait_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 53 · function

```
boost::compute::wait_list::wait_list()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1629378"></a>

## boost::compute::wait_list::wait_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 58 · function

```
boost::compute::wait_list::wait_list(const event & event)
```

Передаёт управление insert с аргументами event. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает insert(event)
```

<a id="sym-1629379"></a>

## boost::compute::wait_list::wait_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 64 · function

```
boost::compute::wait_list::wait_list(const wait_list & other)
```

AST · строки 64–67

```
65 Инициализирует — : m_events(other.m_events)
66 Пустое тело функции.
```

<a id="sym-1629380"></a>

## boost::compute::wait_list::wait_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 71 · function

```
boost::compute::wait_list::wait_list(std::initializer_list<event> events)
```

AST · строки 71–74

```
72 Инициализирует — : m_events(events)
73 Пустое тело функции.
```

<a id="sym-1629381"></a>

## boost::compute::wait_list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 78 · function

```
wait_list & boost::compute::wait_list::operator =(const wait_list & other)
```

Границы Ctags · строки 78–85

```
80 Если (this != &other)
81   Записывает в m_events значение other.m_events
84 Возвращает *this
```

<a id="sym-1629382"></a>

## boost::compute::wait_list::wait_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 89 · function

```
boost::compute::wait_list::wait_list(wait_list && other)
```

AST · строки 89–92

```
90 Инициализирует — : m_events(std::move(other.m_events))
91 Пустое тело функции.
```

<a id="sym-1629383"></a>

## boost::compute::wait_list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 95 · function

```
wait_list & boost::compute::wait_list::operator =(wait_list && other)
```

Границы Ctags · строки 95–100

```
97 Записывает в m_events значение std::move(other.m_events)
99 Возвращает *this
```

<a id="sym-1629384"></a>

## boost::compute::wait_list::~wait_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 104 · function

```
boost::compute::wait_list::~wait_list()
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-1629385"></a>

## boost::compute::wait_list::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 109 · function

```
bool boost::compute::wait_list::empty() const
```

Возвращает результат m_events.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает m_events.empty()
```

<a id="sym-1629386"></a>

## boost::compute::wait_list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 115 · function

```
uint_ boost::compute::wait_list::size() const
```

AST · строки 115–118

```
117 Возвращает static_cast<uint_>(m_events.size())
```

<a id="sym-1629387"></a>

## boost::compute::wait_list::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 121 · function

```
void boost::compute::wait_list::clear()
```

Передаёт управление m_events.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает m_events.clear()
```

<a id="sym-1629388"></a>

## boost::compute::wait_list::get_event_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 131 · function

```
const cl_event * boost::compute::wait_list::get_event_ptr() const
```

AST · строки 131–138

```
133 Если (empty())
134   Возвращает 0
137 Возвращает reinterpret_cast<const cl_event *>(&m_events[0])
```

<a id="sym-1629389"></a>

## boost::compute::wait_list::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 141 · function

```
void boost::compute::wait_list::reserve(size_t new_capacity)
```

Передаёт управление m_events.reserve с аргументами new_capacity. Сам вызов записан как отдельная инструкция.

AST · строки 141–143

```
142 Вызывает m_events.reserve(new_capacity)
```

<a id="sym-1629390"></a>

## boost::compute::wait_list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 146 · function

```
void boost::compute::wait_list::insert(const event & event)
```

Передаёт управление m_events.push_back с аргументами event. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает m_events.push_back(event)
```

<a id="sym-1629391"></a>

## boost::compute::wait_list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 153 · function

```
void boost::compute::wait_list::insert(const future<T> & future)
```

AST · строки 153–156

```
155 Вызывает insert(future.get_event())
```

<a id="sym-1629392"></a>

## boost::compute::wait_list::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 161 · function

```
void boost::compute::wait_list::wait() const
```

AST · строки 161–168

```
163 Если (!empty())
164   Вызывает BOOST_COMPUTE_ASSERT_CL_SUCCESS( clWaitForEvents(size(), get_event_ptr()) )
```

<a id="sym-1629393"></a>

## boost::compute::wait_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 171 · function

```
const event & boost::compute::wait_list::operator [](size_t pos) const
```

Возвращает результат индексирования m_events значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа m_events.

Границы Ctags · строки 171–173

```
172 Возвращает m_events[pos]
```

<a id="sym-1629394"></a>

## boost::compute::wait_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 176 · function

```
event & boost::compute::wait_list::operator [](size_t pos)
```

Возвращает результат индексирования m_events значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа m_events.

Границы Ctags · строки 176–178

```
177 Возвращает m_events[pos]
```

<a id="sym-1629395"></a>

## boost::compute::wait_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 181 · function

```
iterator boost::compute::wait_list::begin()
```

Возвращает результат m_events.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–183

```
182 Возвращает m_events.begin()
```

<a id="sym-1629396"></a>

## boost::compute::wait_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 186 · function

```
const_iterator boost::compute::wait_list::begin() const
```

Возвращает результат m_events.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает m_events.begin()
```

<a id="sym-1629397"></a>

## boost::compute::wait_list::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 191 · function

```
const_iterator boost::compute::wait_list::cbegin() const
```

Возвращает результат m_events.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–193

```
192 Возвращает m_events.begin()
```

<a id="sym-1629398"></a>

## boost::compute::wait_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 196 · function

```
iterator boost::compute::wait_list::end()
```

Возвращает результат m_events.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–198

```
197 Возвращает m_events.end()
```

<a id="sym-1629399"></a>

## boost::compute::wait_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 201 · function

```
const_iterator boost::compute::wait_list::end() const
```

Возвращает результат m_events.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–203

```
202 Возвращает m_events.end()
```

<a id="sym-1629400"></a>

## boost::compute::wait_list::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/utility/wait_list.hpp, строка 206 · function

```
const_iterator boost::compute::wait_list::cend() const
```

Возвращает результат m_events.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает m_events.end()
```

<a id="sym-1629401"></a>

## boost::concepts::requirement::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/general.hpp, строка 35 · function

```
void boost::concepts::requirement::failed()
```

AST · строки 35–35

```
35 Вызывает ((Model*)0)->~Model()
```

<a id="sym-1629402"></a>

## boost::concepts::requirement::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/general.hpp, строка 50 · function

```
void boost::concepts::requirement::failed()
```

AST · строки 50–50

```
50 Вызывает ((Model*)0)->~Model()
```

<a id="sym-1629403"></a>

## boost::concepts::constraint::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/general.hpp, строка 65 · function

```
void boost::concepts::constraint::failed()
```

AST · строки 65–65

```
65 Вызывает ((Model*)0)->constraints()
```

<a id="sym-1629404"></a>

## boost::concepts::detail::has_constraints_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/has_constraints.hpp, строка 29 · prototype

```
no boost::concepts::detail::has_constraints_(...)
```

Комментарий исходника

```
Work around the following bogus error in Sun Studio 11, by
turning off the has_constraints function entirely:
Error: complex expression not allowed in dependent template
argument expression
```

<a id="sym-1629405"></a>

## boost::concepts::detail::has_constraints_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/has_constraints.hpp, строка 32 · prototype

```
yes boost::concepts::detail::has_constraints_(Model *,wrap_constraints<Model,& Model::constraints> * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629406"></a>

## boost::concepts::detail::has_constraints_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/has_constraints.hpp, строка 33 · prototype

```
no boost::concepts::detail::has_constraints_(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629407"></a>

## boost::concepts::not_satisfied::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/has_constraints.hpp, строка 42 · prototype

```
boost::concepts::not_satisfied::BOOST_STATIC_CONSTANT(bool,value=sizeof (detail::has_constraints_ ((Model *)0))==sizeof (detail::yes))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1629408"></a>

## boost::concepts::check::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/msvc.hpp, строка 27 · function

```
void boost::concepts::check::failed(Model * x)
```

AST · строки 27–30

```
29 Вызывает x->~Model()
```

<a id="sym-1629409"></a>

## boost::concepts::check::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/msvc.hpp, строка 38 · function

```
void boost::concepts::check::failed(Model * x)
```

AST · строки 38–41

```
40 Вызывает x->~Model()
```

<a id="sym-1629410"></a>

## boost::concepts::require::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/msvc.hpp, строка 90 · function

```
void boost::concepts::require::failed(Model *)
```

AST · строки 90–93

```
92 Вызывает require<Model>()
```

<a id="sym-1629411"></a>

## boost::concepts::require_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/detail/msvc.hpp, строка 107 · prototype

```
require<Model> boost::concepts::require_(void (*)(Model))
```

Реализация для этой записи пока не установлена.

<a id="sym-1629412"></a>

## boost::_requires_::BOOST_CONCEPT_ASSERT_FN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/requires.hpp, строка 49 · prototype

```
boost::_requires_::BOOST_CONCEPT_ASSERT_FN(ModelFn)
```

[Одноимённые определения макроса](macros.md#macro-62)

<a id="sym-1629413"></a>

## boost::concepts::usage_requirements::~usage_requirements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept/usage.hpp, строка 20 · function

```
boost::concepts::usage_requirements::~usage_requirements()
```

AST · строки 20–20

```
20 Вызывает ((Model*)0)->~Model()
```

<a id="sym-1629414"></a>

## boost::null_archetype::null_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 38 · function

```
boost::null_archetype::null_archetype()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1629415"></a>

## boost::null_archetype::null_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 39 · function

```
boost::null_archetype::null_archetype(const null_archetype &)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1629416"></a>

## boost::null_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 40 · function

```
null_archetype & boost::null_archetype::operator =(const null_archetype &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 40–40

```
40 Возвращает *this
```

<a id="sym-1629417"></a>

## boost::null_archetype::null_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 42 · function

```
boost::null_archetype::null_archetype(detail::dummy_constructor)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1629418"></a>

## boost::static_object::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 58 · function

```
T & boost::static_object::get()
```

Границы Ctags · строки 58–66

```
60 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x564))
61   Возвращает *reinterpret_cast<T*>(0)
62   Ветка препроцессора — #else
63     Объявляет — static char d[sizeof(T)];
64     Возвращает *reinterpret_cast<T*>(d)
```

<a id="sym-1629419"></a>

## boost::default_constructible_archetype::default_constructible_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 72 · function

```
boost::default_constructible_archetype::default_constructible_archetype()
```

AST · строки 72–73

```
73 Инициализирует — : Base(static_object<detail::dummy_constructor>::get())
73 Пустое тело функции.
```

<a id="sym-1629420"></a>

## boost::default_constructible_archetype::default_constructible_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 74 · function

```
boost::default_constructible_archetype::default_constructible_archetype(detail::dummy_constructor x)
```

AST · строки 74–74

```
74 Инициализирует — : Base(x)
74 Пустое тело функции.
```

<a id="sym-1629421"></a>

## boost::assignable_archetype::assignable_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 79 · function

```
boost::assignable_archetype::assignable_archetype()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1629422"></a>

## boost::assignable_archetype::assignable_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 80 · function

```
boost::assignable_archetype::assignable_archetype(const assignable_archetype &)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1629423"></a>

## boost::assignable_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 82 · function

```
assignable_archetype & boost::assignable_archetype::operator =(const assignable_archetype &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 82–84

```
83 Возвращает *this
```

<a id="sym-1629424"></a>

## boost::assignable_archetype::assignable_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 85 · function

```
boost::assignable_archetype::assignable_archetype(detail::dummy_constructor x)
```

AST · строки 85–85

```
85 Инициализирует — : Base(x)
85 Пустое тело функции.
```

<a id="sym-1629425"></a>

## boost::copy_constructible_archetype::copy_constructible_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 91 · function

```
boost::copy_constructible_archetype::copy_constructible_archetype()
```

AST · строки 91–92

```
92 Инициализирует — : Base(static_object<detail::dummy_constructor>::get())
92 Пустое тело функции.
```

<a id="sym-1629426"></a>

## boost::copy_constructible_archetype::copy_constructible_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 93 · function

```
boost::copy_constructible_archetype::copy_constructible_archetype(const copy_constructible_archetype &)
```

AST · строки 93–94

```
94 Инициализирует — : Base(static_object<detail::dummy_constructor>::get())
94 Пустое тело функции.
```

<a id="sym-1629427"></a>

## boost::copy_constructible_archetype::copy_constructible_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 95 · function

```
boost::copy_constructible_archetype::copy_constructible_archetype(detail::dummy_constructor x)
```

AST · строки 95–95

```
95 Инициализирует — : Base(x)
95 Пустое тело функции.
```

<a id="sym-1629428"></a>

## boost::sgi_assignable_archetype::sgi_assignable_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 101 · function

```
boost::sgi_assignable_archetype::sgi_assignable_archetype(const sgi_assignable_archetype &)
```

AST · строки 101–102

```
102 Инициализирует — : Base(static_object<detail::dummy_constructor>::get())
102 Пустое тело функции.
```

<a id="sym-1629429"></a>

## boost::sgi_assignable_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 103 · function

```
sgi_assignable_archetype & boost::sgi_assignable_archetype::operator =(const sgi_assignable_archetype &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 103–105

```
104 Возвращает *this
```

<a id="sym-1629430"></a>

## boost::sgi_assignable_archetype::sgi_assignable_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 106 · function

```
boost::sgi_assignable_archetype::sgi_assignable_archetype(const detail::dummy_constructor & x)
```

AST · строки 106–106

```
106 Инициализирует — : Base(x)
106 Пустое тело функции.
```

<a id="sym-1629431"></a>

## boost::default_archetype_base::default_archetype_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 110 · function

```
boost::default_archetype_base::default_archetype_base(detail::dummy_constructor)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1629432"></a>

## boost::convertible_to_archetype::convertible_to_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 119 · function

```
boost::convertible_to_archetype::convertible_to_archetype()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1629433"></a>

## boost::convertible_to_archetype::convertible_to_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 120 · function

```
boost::convertible_to_archetype::convertible_to_archetype(const convertible_to_archetype &)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1629434"></a>

## boost::convertible_to_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 121 · function

```
convertible_to_archetype & boost::convertible_to_archetype::operator =(const convertible_to_archetype &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 121–122

```
122 Возвращает *this
```

<a id="sym-1629435"></a>

## boost::convertible_to_archetype::convertible_to_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 124 · function

```
boost::convertible_to_archetype::convertible_to_archetype(detail::dummy_constructor x)
```

AST · строки 124–124

```
124 Инициализирует — : Base(x)
124 Пустое тело функции.
```

<a id="sym-1629436"></a>

## boost::convertible_to_archetype::operator const T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 125 · function

```
boost::convertible_to_archetype::operator const T&() const
```

Границы Ctags · строки 125–125

```
125 Возвращает static_object<T>::get()
```

<a id="sym-1629437"></a>

## boost::convertible_from_archetype::convertible_from_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 131 · function

```
boost::convertible_from_archetype::convertible_from_archetype()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1629438"></a>

## boost::convertible_from_archetype::convertible_from_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 132 · function

```
boost::convertible_from_archetype::convertible_from_archetype(const convertible_from_archetype &)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1629439"></a>

## boost::convertible_from_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 133 · function

```
convertible_from_archetype & boost::convertible_from_archetype::operator =(const convertible_from_archetype &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 133–134

```
134 Возвращает *this
```

<a id="sym-1629440"></a>

## boost::convertible_from_archetype::convertible_from_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 136 · function

```
boost::convertible_from_archetype::convertible_from_archetype(detail::dummy_constructor x)
```

AST · строки 136–136

```
136 Инициализирует — : Base(x)
136 Пустое тело функции.
```

<a id="sym-1629441"></a>

## boost::convertible_from_archetype::convertible_from_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 137 · function

```
boost::convertible_from_archetype::convertible_from_archetype(const T &)
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1629442"></a>

## boost::convertible_from_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 138 · function

```
convertible_from_archetype & boost::convertible_from_archetype::operator =(const T &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 138–139

```
139 Возвращает *this
```

<a id="sym-1629443"></a>

## boost::boolean_archetype::boolean_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 144 · function

```
boost::boolean_archetype::boolean_archetype(const boolean_archetype &)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1629444"></a>

## boost::boolean_archetype::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 145 · function

```
boost::boolean_archetype::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 145–145

```
145 Возвращает true
```

<a id="sym-1629445"></a>

## boost::boolean_archetype::boolean_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 146 · function

```
boost::boolean_archetype::boolean_archetype(detail::dummy_constructor)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1629446"></a>

## boost::boolean_archetype::boolean_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 148 · function

```
boost::boolean_archetype::boolean_archetype()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1629447"></a>

## boost::boolean_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 149 · function

```
boolean_archetype & boost::boolean_archetype::operator =(const boolean_archetype &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 149–149

```
149 Возвращает *this
```

<a id="sym-1629448"></a>

## boost::equality_comparable_archetype::equality_comparable_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 155 · function

```
boost::equality_comparable_archetype::equality_comparable_archetype(detail::dummy_constructor x)
```

AST · строки 155–155

```
155 Инициализирует — : Base(x)
155 Пустое тело функции.
```

<a id="sym-1629449"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 159 · function

```
boolean_archetype boost::operator ==(const equality_comparable_archetype<Base> &,const equality_comparable_archetype<Base> &)
```

AST · строки 159–163

```
162 Возвращает boolean_archetype(static_object<detail::dummy_constructor>::get())
```

<a id="sym-1629450"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 166 · function

```
boolean_archetype boost::operator !=(const equality_comparable_archetype<Base> &,const equality_comparable_archetype<Base> &)
```

AST · строки 166–170

```
169 Возвращает boolean_archetype(static_object<detail::dummy_constructor>::get())
```

<a id="sym-1629451"></a>

## boost::equality_comparable2_first_archetype::equality_comparable2_first_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 176 · function

```
boost::equality_comparable2_first_archetype::equality_comparable2_first_archetype(detail::dummy_constructor x)
```

AST · строки 176–177

```
177 Инициализирует — : Base(x)
177 Пустое тело функции.
```

<a id="sym-1629452"></a>

## boost::equality_comparable2_second_archetype::equality_comparable2_second_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 182 · function

```
boost::equality_comparable2_second_archetype::equality_comparable2_second_archetype(detail::dummy_constructor x)
```

AST · строки 182–183

```
183 Инициализирует — : Base(x)
183 Пустое тело функции.
```

<a id="sym-1629453"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 187 · function

```
boolean_archetype boost::operator ==(const equality_comparable2_first_archetype<Base1> &,const equality_comparable2_second_archetype<Base2> &)
```

AST · строки 187–191

```
190 Возвращает boolean_archetype(static_object<detail::dummy_constructor>::get())
```

<a id="sym-1629454"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 194 · function

```
boolean_archetype boost::operator !=(const equality_comparable2_first_archetype<Base1> &,const equality_comparable2_second_archetype<Base2> &)
```

AST · строки 194–198

```
197 Возвращает boolean_archetype(static_object<detail::dummy_constructor>::get())
```

<a id="sym-1629455"></a>

## boost::less_than_comparable_archetype::less_than_comparable_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 204 · function

```
boost::less_than_comparable_archetype::less_than_comparable_archetype(detail::dummy_constructor x)
```

AST · строки 204–204

```
204 Инициализирует — : Base(x)
204 Пустое тело функции.
```

<a id="sym-1629456"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 208 · function

```
boolean_archetype boost::operator <(const less_than_comparable_archetype<Base> &,const less_than_comparable_archetype<Base> &)
```

AST · строки 208–212

```
211 Возвращает boolean_archetype(static_object<detail::dummy_constructor>::get())
```

<a id="sym-1629457"></a>

## boost::comparable_archetype::comparable_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 219 · function

```
boost::comparable_archetype::comparable_archetype(detail::dummy_constructor x)
```

AST · строки 219–219

```
219 Инициализирует — : Base(x)
219 Пустое тело функции.
```

<a id="sym-1629458"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 223 · function

```
boolean_archetype boost::operator <(const comparable_archetype<Base> &,const comparable_archetype<Base> &)
```

AST · строки 223–227

```
226 Возвращает boolean_archetype(static_object<detail::dummy_constructor>::get())
```

<a id="sym-1629459"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 230 · function

```
boolean_archetype boost::operator <=(const comparable_archetype<Base> &,const comparable_archetype<Base> &)
```

AST · строки 230–234

```
233 Возвращает boolean_archetype(static_object<detail::dummy_constructor>::get())
```

<a id="sym-1629460"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 237 · function

```
boolean_archetype boost::operator >(const comparable_archetype<Base> &,const comparable_archetype<Base> &)
```

AST · строки 237–241

```
240 Возвращает boolean_archetype(static_object<detail::dummy_constructor>::get())
```

<a id="sym-1629461"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 244 · function

```
boolean_archetype boost::operator >=(const comparable_archetype<Base> &,const comparable_archetype<Base> &)
```

AST · строки 244–248

```
247 Возвращает boolean_archetype(static_object<detail::dummy_constructor>::get())
```

<a id="sym-1629462"></a>

## boost::generator_archetype::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 355 · function

```
const Return & boost::generator_archetype::operator ()()
```

Границы Ctags · строки 355–357

```
356 Возвращает static_object<Return>::get()
```

<a id="sym-1629463"></a>

## boost::void_generator_archetype::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 362 · function

```
void boost::void_generator_archetype::operator ()()
```

AST · строки 362–362

```
362 Пустое тело функции.
```

<a id="sym-1629464"></a>

## boost::unary_function_archetype::unary_function_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 368 · function

```
boost::unary_function_archetype::unary_function_archetype()
```

AST · строки 368–368

```
368 Пустое тело функции.
```

<a id="sym-1629465"></a>

## boost::unary_function_archetype::unary_function_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 370 · function

```
boost::unary_function_archetype::unary_function_archetype(detail::dummy_constructor)
```

AST · строки 370–370

```
370 Пустое тело функции.
```

<a id="sym-1629466"></a>

## boost::unary_function_archetype::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 371 · function

```
const Return & boost::unary_function_archetype::operator ()(const Arg &) const
```

Границы Ctags · строки 371–373

```
372 Возвращает static_object<Return>::get()
```

<a id="sym-1629467"></a>

## boost::binary_function_archetype::binary_function_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 379 · function

```
boost::binary_function_archetype::binary_function_archetype()
```

AST · строки 379–379

```
379 Пустое тело функции.
```

<a id="sym-1629468"></a>

## boost::binary_function_archetype::binary_function_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 381 · function

```
boost::binary_function_archetype::binary_function_archetype(detail::dummy_constructor)
```

AST · строки 381–381

```
381 Пустое тело функции.
```

<a id="sym-1629469"></a>

## boost::binary_function_archetype::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 382 · function

```
const Return & boost::binary_function_archetype::operator ()(const Arg1 &,const Arg2 &) const
```

Границы Ctags · строки 382–384

```
383 Возвращает static_object<Return>::get()
```

<a id="sym-1629470"></a>

## boost::unary_predicate_archetype::unary_predicate_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 390 · function

```
boost::unary_predicate_archetype::unary_predicate_archetype()
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-1629471"></a>

## boost::unary_predicate_archetype::unary_predicate_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 392 · function

```
boost::unary_predicate_archetype::unary_predicate_archetype(detail::dummy_constructor)
```

AST · строки 392–392

```
392 Пустое тело функции.
```

<a id="sym-1629472"></a>

## boost::unary_predicate_archetype::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 393 · function

```
const Return & boost::unary_predicate_archetype::operator ()(const Arg &) const
```

Границы Ctags · строки 393–395

```
394 Возвращает static_object<Return>::get()
```

<a id="sym-1629473"></a>

## boost::binary_predicate_archetype::binary_predicate_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 401 · function

```
boost::binary_predicate_archetype::binary_predicate_archetype()
```

AST · строки 401–401

```
401 Пустое тело функции.
```

<a id="sym-1629474"></a>

## boost::binary_predicate_archetype::binary_predicate_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 403 · function

```
boost::binary_predicate_archetype::binary_predicate_archetype(detail::dummy_constructor)
```

AST · строки 403–403

```
403 Пустое тело функции.
```

<a id="sym-1629475"></a>

## boost::binary_predicate_archetype::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 404 · function

```
const Return & boost::binary_predicate_archetype::operator ()(const Arg1 &,const Arg2 &) const
```

Границы Ctags · строки 404–406

```
405 Возвращает static_object<Return>::get()
```

<a id="sym-1629476"></a>

## boost::input_iterator_archetype::reference::operator const value_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 421 · function

```
boost::input_iterator_archetype::reference::operator const value_type&() const
```

Границы Ctags · строки 421–421

```
421 Возвращает static_object<T>::get()
```

<a id="sym-1629477"></a>

## boost::input_iterator_archetype::input_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 425 · function

```
boost::input_iterator_archetype::input_iterator_archetype()
```

AST · строки 425–425

```
425 Пустое тело функции.
```

<a id="sym-1629478"></a>

## boost::input_iterator_archetype::input_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 426 · function

```
boost::input_iterator_archetype::input_iterator_archetype(const self &)
```

AST · строки 426–426

```
426 Пустое тело функции.
```

<a id="sym-1629479"></a>

## boost::input_iterator_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 427 · function

```
self & boost::input_iterator_archetype::operator =(const self &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 427–427

```
427 Возвращает *this
```

<a id="sym-1629480"></a>

## boost::input_iterator_archetype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 428 · function

```
bool boost::input_iterator_archetype::operator ==(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 428–428

```
428 Возвращает true
```

<a id="sym-1629481"></a>

## boost::input_iterator_archetype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 429 · function

```
bool boost::input_iterator_archetype::operator !=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 429–429

```
429 Возвращает true
```

<a id="sym-1629482"></a>

## boost::input_iterator_archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 430 · function

```
reference boost::input_iterator_archetype::operator *() const
```

Возвращает результат reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–430

```
430 Возвращает reference()
```

<a id="sym-1629483"></a>

## boost::input_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 431 · function

```
self & boost::input_iterator_archetype::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 431–431

```
431 Возвращает *this
```

<a id="sym-1629484"></a>

## boost::input_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 432 · function

```
self boost::input_iterator_archetype::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 432–432

```
432 Возвращает *this
```

<a id="sym-1629485"></a>

## boost::input_iterator_archetype_no_proxy::input_iterator_archetype_no_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 446 · function

```
boost::input_iterator_archetype_no_proxy::input_iterator_archetype_no_proxy()
```

AST · строки 446–446

```
446 Пустое тело функции.
```

<a id="sym-1629486"></a>

## boost::input_iterator_archetype_no_proxy::input_iterator_archetype_no_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 447 · function

```
boost::input_iterator_archetype_no_proxy::input_iterator_archetype_no_proxy(const self &)
```

AST · строки 447–447

```
447 Пустое тело функции.
```

<a id="sym-1629487"></a>

## boost::input_iterator_archetype_no_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 448 · function

```
self & boost::input_iterator_archetype_no_proxy::operator =(const self &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 448–448

```
448 Возвращает *this
```

<a id="sym-1629488"></a>

## boost::input_iterator_archetype_no_proxy::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 449 · function

```
bool boost::input_iterator_archetype_no_proxy::operator ==(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 449–449

```
449 Возвращает true
```

<a id="sym-1629489"></a>

## boost::input_iterator_archetype_no_proxy::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 450 · function

```
bool boost::input_iterator_archetype_no_proxy::operator !=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 450–450

```
450 Возвращает true
```

<a id="sym-1629490"></a>

## boost::input_iterator_archetype_no_proxy::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 451 · function

```
reference boost::input_iterator_archetype_no_proxy::operator *() const
```

AST · строки 451–451

```
451 Возвращает static_object<T>::get()
```

<a id="sym-1629491"></a>

## boost::input_iterator_archetype_no_proxy::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 452 · function

```
self & boost::input_iterator_archetype_no_proxy::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 452–452

```
452 Возвращает *this
```

<a id="sym-1629492"></a>

## boost::input_iterator_archetype_no_proxy::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 453 · function

```
self boost::input_iterator_archetype_no_proxy::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 453–453

```
453 Возвращает *this
```

<a id="sym-1629493"></a>

## boost::output_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 458 · function

```
output_proxy & boost::output_proxy::operator =(const T &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 458–458

```
458 Возвращает *this
```

<a id="sym-1629494"></a>

## boost::output_iterator_archetype::output_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 472 · function

```
boost::output_iterator_archetype::output_iterator_archetype(detail::dummy_constructor)
```

AST · строки 472–472

```
472 Пустое тело функции.
```

<a id="sym-1629495"></a>

## boost::output_iterator_archetype::output_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 473 · function

```
boost::output_iterator_archetype::output_iterator_archetype(const self &)
```

AST · строки 473–473

```
473 Пустое тело функции.
```

<a id="sym-1629496"></a>

## boost::output_iterator_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 474 · function

```
self & boost::output_iterator_archetype::operator =(const self &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 474–474

```
474 Возвращает *this
```

<a id="sym-1629497"></a>

## boost::output_iterator_archetype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 475 · function

```
bool boost::output_iterator_archetype::operator ==(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 475–475

```
475 Возвращает true
```

<a id="sym-1629498"></a>

## boost::output_iterator_archetype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 476 · function

```
bool boost::output_iterator_archetype::operator !=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 476–476

```
476 Возвращает true
```

<a id="sym-1629499"></a>

## boost::output_iterator_archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 477 · function

```
reference boost::output_iterator_archetype::operator *() const
```

AST · строки 477–477

```
477 Возвращает output_proxy<T>()
```

<a id="sym-1629500"></a>

## boost::output_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 478 · function

```
self & boost::output_iterator_archetype::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 478–478

```
478 Возвращает *this
```

<a id="sym-1629501"></a>

## boost::output_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 479 · function

```
self boost::output_iterator_archetype::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 479–479

```
479 Возвращает *this
```

<a id="sym-1629502"></a>

## boost::output_iterator_archetype::output_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 481 · function

```
boost::output_iterator_archetype::output_iterator_archetype()
```

AST · строки 481–481

```
481 Пустое тело функции.
```

<a id="sym-1629503"></a>

## boost::input_output_iterator_archetype::reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 494 · function

```
reference & boost::input_output_iterator_archetype::reference::operator =(const T &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 494–494

```
494 Возвращает *this
```

<a id="sym-1629504"></a>

## boost::input_output_iterator_archetype::reference::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 495 · function

```
boost::input_output_iterator_archetype::reference::operator value_type()
```

Границы Ctags · строки 495–495

```
495 Возвращает static_object<T>::get()
```

<a id="sym-1629505"></a>

## boost::input_output_iterator_archetype::input_output_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 499 · function

```
boost::input_output_iterator_archetype::input_output_iterator_archetype()
```

AST · строки 499–499

```
499 Пустое тело функции.
```

<a id="sym-1629506"></a>

## boost::input_output_iterator_archetype::input_output_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 500 · function

```
boost::input_output_iterator_archetype::input_output_iterator_archetype(const self &)
```

AST · строки 500–500

```
500 Пустое тело функции.
```

<a id="sym-1629507"></a>

## boost::input_output_iterator_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 501 · function

```
self & boost::input_output_iterator_archetype::operator =(const self &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 501–501

```
501 Возвращает *this
```

<a id="sym-1629508"></a>

## boost::input_output_iterator_archetype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 502 · function

```
bool boost::input_output_iterator_archetype::operator ==(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 502–502

```
502 Возвращает true
```

<a id="sym-1629509"></a>

## boost::input_output_iterator_archetype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 503 · function

```
bool boost::input_output_iterator_archetype::operator !=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 503–503

```
503 Возвращает true
```

<a id="sym-1629510"></a>

## boost::input_output_iterator_archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 504 · function

```
reference boost::input_output_iterator_archetype::operator *() const
```

Возвращает результат reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–504

```
504 Возвращает reference()
```

<a id="sym-1629511"></a>

## boost::input_output_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 505 · function

```
self & boost::input_output_iterator_archetype::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 505–505

```
505 Возвращает *this
```

<a id="sym-1629512"></a>

## boost::input_output_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 506 · function

```
self boost::input_output_iterator_archetype::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 506–506

```
506 Возвращает *this
```

<a id="sym-1629513"></a>

## boost::forward_iterator_archetype::forward_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 520 · function

```
boost::forward_iterator_archetype::forward_iterator_archetype()
```

AST · строки 520–520

```
520 Пустое тело функции.
```

<a id="sym-1629514"></a>

## boost::forward_iterator_archetype::forward_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 521 · function

```
boost::forward_iterator_archetype::forward_iterator_archetype(const self &)
```

AST · строки 521–521

```
521 Пустое тело функции.
```

<a id="sym-1629515"></a>

## boost::forward_iterator_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 522 · function

```
self & boost::forward_iterator_archetype::operator =(const self &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 522–522

```
522 Возвращает *this
```

<a id="sym-1629516"></a>

## boost::forward_iterator_archetype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 523 · function

```
bool boost::forward_iterator_archetype::operator ==(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 523–523

```
523 Возвращает true
```

<a id="sym-1629517"></a>

## boost::forward_iterator_archetype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 524 · function

```
bool boost::forward_iterator_archetype::operator !=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 524–524

```
524 Возвращает true
```

<a id="sym-1629518"></a>

## boost::forward_iterator_archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 525 · function

```
reference boost::forward_iterator_archetype::operator *() const
```

AST · строки 525–525

```
525 Возвращает static_object<T>::get()
```

<a id="sym-1629519"></a>

## boost::forward_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 526 · function

```
self & boost::forward_iterator_archetype::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 526–526

```
526 Возвращает *this
```

<a id="sym-1629520"></a>

## boost::forward_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 527 · function

```
self boost::forward_iterator_archetype::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 527–527

```
527 Возвращает *this
```

<a id="sym-1629521"></a>

## boost::mutable_forward_iterator_archetype::mutable_forward_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 541 · function

```
boost::mutable_forward_iterator_archetype::mutable_forward_iterator_archetype()
```

AST · строки 541–541

```
541 Пустое тело функции.
```

<a id="sym-1629522"></a>

## boost::mutable_forward_iterator_archetype::mutable_forward_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 542 · function

```
boost::mutable_forward_iterator_archetype::mutable_forward_iterator_archetype(const self &)
```

AST · строки 542–542

```
542 Пустое тело функции.
```

<a id="sym-1629523"></a>

## boost::mutable_forward_iterator_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 543 · function

```
self & boost::mutable_forward_iterator_archetype::operator =(const self &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 543–543

```
543 Возвращает *this
```

<a id="sym-1629524"></a>

## boost::mutable_forward_iterator_archetype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 544 · function

```
bool boost::mutable_forward_iterator_archetype::operator ==(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 544–544

```
544 Возвращает true
```

<a id="sym-1629525"></a>

## boost::mutable_forward_iterator_archetype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 545 · function

```
bool boost::mutable_forward_iterator_archetype::operator !=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 545–545

```
545 Возвращает true
```

<a id="sym-1629526"></a>

## boost::mutable_forward_iterator_archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 546 · function

```
reference boost::mutable_forward_iterator_archetype::operator *() const
```

AST · строки 546–546

```
546 Возвращает static_object<T>::get()
```

<a id="sym-1629527"></a>

## boost::mutable_forward_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 547 · function

```
self & boost::mutable_forward_iterator_archetype::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 547–547

```
547 Возвращает *this
```

<a id="sym-1629528"></a>

## boost::mutable_forward_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 548 · function

```
self boost::mutable_forward_iterator_archetype::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 548–548

```
548 Возвращает *this
```

<a id="sym-1629529"></a>

## boost::bidirectional_iterator_archetype::bidirectional_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 562 · function

```
boost::bidirectional_iterator_archetype::bidirectional_iterator_archetype()
```

AST · строки 562–562

```
562 Пустое тело функции.
```

<a id="sym-1629530"></a>

## boost::bidirectional_iterator_archetype::bidirectional_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 563 · function

```
boost::bidirectional_iterator_archetype::bidirectional_iterator_archetype(const self &)
```

AST · строки 563–563

```
563 Пустое тело функции.
```

<a id="sym-1629531"></a>

## boost::bidirectional_iterator_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 564 · function

```
self & boost::bidirectional_iterator_archetype::operator =(const self &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 564–564

```
564 Возвращает *this
```

<a id="sym-1629532"></a>

## boost::bidirectional_iterator_archetype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 565 · function

```
bool boost::bidirectional_iterator_archetype::operator ==(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 565–565

```
565 Возвращает true
```

<a id="sym-1629533"></a>

## boost::bidirectional_iterator_archetype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 566 · function

```
bool boost::bidirectional_iterator_archetype::operator !=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 566–566

```
566 Возвращает true
```

<a id="sym-1629534"></a>

## boost::bidirectional_iterator_archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 567 · function

```
reference boost::bidirectional_iterator_archetype::operator *() const
```

AST · строки 567–567

```
567 Возвращает static_object<T>::get()
```

<a id="sym-1629535"></a>

## boost::bidirectional_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 568 · function

```
self & boost::bidirectional_iterator_archetype::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 568–568

```
568 Возвращает *this
```

<a id="sym-1629536"></a>

## boost::bidirectional_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 569 · function

```
self boost::bidirectional_iterator_archetype::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 569–569

```
569 Возвращает *this
```

<a id="sym-1629537"></a>

## boost::bidirectional_iterator_archetype::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 570 · function

```
self & boost::bidirectional_iterator_archetype::operator --()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 570–570

```
570 Возвращает *this
```

<a id="sym-1629538"></a>

## boost::bidirectional_iterator_archetype::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 571 · function

```
self boost::bidirectional_iterator_archetype::operator --(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 571–571

```
571 Возвращает *this
```

<a id="sym-1629539"></a>

## boost::mutable_bidirectional_iterator_archetype::mutable_bidirectional_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 585 · function

```
boost::mutable_bidirectional_iterator_archetype::mutable_bidirectional_iterator_archetype()
```

AST · строки 585–585

```
585 Пустое тело функции.
```

<a id="sym-1629540"></a>

## boost::mutable_bidirectional_iterator_archetype::mutable_bidirectional_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 586 · function

```
boost::mutable_bidirectional_iterator_archetype::mutable_bidirectional_iterator_archetype(const self &)
```

AST · строки 586–586

```
586 Пустое тело функции.
```

<a id="sym-1629541"></a>

## boost::mutable_bidirectional_iterator_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 587 · function

```
self & boost::mutable_bidirectional_iterator_archetype::operator =(const self &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 587–587

```
587 Возвращает *this
```

<a id="sym-1629542"></a>

## boost::mutable_bidirectional_iterator_archetype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 588 · function

```
bool boost::mutable_bidirectional_iterator_archetype::operator ==(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 588–588

```
588 Возвращает true
```

<a id="sym-1629543"></a>

## boost::mutable_bidirectional_iterator_archetype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 589 · function

```
bool boost::mutable_bidirectional_iterator_archetype::operator !=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 589–589

```
589 Возвращает true
```

<a id="sym-1629544"></a>

## boost::mutable_bidirectional_iterator_archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 590 · function

```
reference boost::mutable_bidirectional_iterator_archetype::operator *() const
```

AST · строки 590–590

```
590 Возвращает static_object<T>::get()
```

<a id="sym-1629545"></a>

## boost::mutable_bidirectional_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 591 · function

```
self & boost::mutable_bidirectional_iterator_archetype::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 591–591

```
591 Возвращает *this
```

<a id="sym-1629546"></a>

## boost::mutable_bidirectional_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 592 · function

```
self boost::mutable_bidirectional_iterator_archetype::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 592–592

```
592 Возвращает *this
```

<a id="sym-1629547"></a>

## boost::mutable_bidirectional_iterator_archetype::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 593 · function

```
self & boost::mutable_bidirectional_iterator_archetype::operator --()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 593–593

```
593 Возвращает *this
```

<a id="sym-1629548"></a>

## boost::mutable_bidirectional_iterator_archetype::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 594 · function

```
self boost::mutable_bidirectional_iterator_archetype::operator --(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 594–594

```
594 Возвращает *this
```

<a id="sym-1629549"></a>

## boost::random_access_iterator_archetype::random_access_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 608 · function

```
boost::random_access_iterator_archetype::random_access_iterator_archetype()
```

AST · строки 608–608

```
608 Пустое тело функции.
```

<a id="sym-1629550"></a>

## boost::random_access_iterator_archetype::random_access_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 609 · function

```
boost::random_access_iterator_archetype::random_access_iterator_archetype(const self &)
```

AST · строки 609–609

```
609 Пустое тело функции.
```

<a id="sym-1629551"></a>

## boost::random_access_iterator_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 610 · function

```
self & boost::random_access_iterator_archetype::operator =(const self &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 610–610

```
610 Возвращает *this
```

<a id="sym-1629552"></a>

## boost::random_access_iterator_archetype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 611 · function

```
bool boost::random_access_iterator_archetype::operator ==(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 611–611

```
611 Возвращает true
```

<a id="sym-1629553"></a>

## boost::random_access_iterator_archetype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 612 · function

```
bool boost::random_access_iterator_archetype::operator !=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 612–612

```
612 Возвращает true
```

<a id="sym-1629554"></a>

## boost::random_access_iterator_archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 613 · function

```
reference boost::random_access_iterator_archetype::operator *() const
```

AST · строки 613–613

```
613 Возвращает static_object<T>::get()
```

<a id="sym-1629555"></a>

## boost::random_access_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 614 · function

```
self & boost::random_access_iterator_archetype::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 614–614

```
614 Возвращает *this
```

<a id="sym-1629556"></a>

## boost::random_access_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 615 · function

```
self boost::random_access_iterator_archetype::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 615–615

```
615 Возвращает *this
```

<a id="sym-1629557"></a>

## boost::random_access_iterator_archetype::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 616 · function

```
self & boost::random_access_iterator_archetype::operator --()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 616–616

```
616 Возвращает *this
```

<a id="sym-1629558"></a>

## boost::random_access_iterator_archetype::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 617 · function

```
self boost::random_access_iterator_archetype::operator --(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 617–617

```
617 Возвращает *this
```

<a id="sym-1629559"></a>

## boost::random_access_iterator_archetype::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 618 · function

```
reference boost::random_access_iterator_archetype::operator [](difference_type) const
```

AST · строки 618–619

```
619 Возвращает static_object<T>::get()
```

<a id="sym-1629560"></a>

## boost::random_access_iterator_archetype::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 620 · function

```
self & boost::random_access_iterator_archetype::operator +=(difference_type)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 620–620

```
620 Возвращает *this
```

<a id="sym-1629561"></a>

## boost::random_access_iterator_archetype::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 621 · function

```
self & boost::random_access_iterator_archetype::operator -=(difference_type)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 621–621

```
621 Возвращает *this
```

<a id="sym-1629562"></a>

## boost::random_access_iterator_archetype::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 622 · function

```
difference_type boost::random_access_iterator_archetype::operator -(const self &) const
```

Возвращает результат difference_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–623

```
623 Возвращает difference_type()
```

<a id="sym-1629563"></a>

## boost::random_access_iterator_archetype::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 624 · function

```
self boost::random_access_iterator_archetype::operator +(difference_type) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 624–624

```
624 Возвращает *this
```

<a id="sym-1629564"></a>

## boost::random_access_iterator_archetype::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 625 · function

```
self boost::random_access_iterator_archetype::operator -(difference_type) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 625–625

```
625 Возвращает *this
```

<a id="sym-1629565"></a>

## boost::random_access_iterator_archetype::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 626 · function

```
bool boost::random_access_iterator_archetype::operator <(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 626–626

```
626 Возвращает true
```

<a id="sym-1629566"></a>

## boost::random_access_iterator_archetype::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 627 · function

```
bool boost::random_access_iterator_archetype::operator <=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 627–627

```
627 Возвращает true
```

<a id="sym-1629567"></a>

## boost::random_access_iterator_archetype::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 628 · function

```
bool boost::random_access_iterator_archetype::operator >(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 628–628

```
628 Возвращает true
```

<a id="sym-1629568"></a>

## boost::random_access_iterator_archetype::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 629 · function

```
bool boost::random_access_iterator_archetype::operator >=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 629–629

```
629 Возвращает true
```

<a id="sym-1629569"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 633 · function

```
random_access_iterator_archetype<T> boost::operator +(typename random_access_iterator_archetype<T>::difference_type,const random_access_iterator_archetype<T> & x)
```

AST · строки 633–635

```
635 Возвращает x
```

<a id="sym-1629570"></a>

## boost::mutable_random_access_iterator_archetype::mutable_random_access_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 649 · function

```
boost::mutable_random_access_iterator_archetype::mutable_random_access_iterator_archetype()
```

AST · строки 649–649

```
649 Пустое тело функции.
```

<a id="sym-1629571"></a>

## boost::mutable_random_access_iterator_archetype::mutable_random_access_iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 650 · function

```
boost::mutable_random_access_iterator_archetype::mutable_random_access_iterator_archetype(const self &)
```

AST · строки 650–650

```
650 Пустое тело функции.
```

<a id="sym-1629572"></a>

## boost::mutable_random_access_iterator_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 651 · function

```
self & boost::mutable_random_access_iterator_archetype::operator =(const self &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 651–651

```
651 Возвращает *this
```

<a id="sym-1629573"></a>

## boost::mutable_random_access_iterator_archetype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 652 · function

```
bool boost::mutable_random_access_iterator_archetype::operator ==(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 652–652

```
652 Возвращает true
```

<a id="sym-1629574"></a>

## boost::mutable_random_access_iterator_archetype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 653 · function

```
bool boost::mutable_random_access_iterator_archetype::operator !=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 653–653

```
653 Возвращает true
```

<a id="sym-1629575"></a>

## boost::mutable_random_access_iterator_archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 654 · function

```
reference boost::mutable_random_access_iterator_archetype::operator *() const
```

AST · строки 654–654

```
654 Возвращает static_object<T>::get()
```

<a id="sym-1629576"></a>

## boost::mutable_random_access_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 655 · function

```
self & boost::mutable_random_access_iterator_archetype::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 655–655

```
655 Возвращает *this
```

<a id="sym-1629577"></a>

## boost::mutable_random_access_iterator_archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 656 · function

```
self boost::mutable_random_access_iterator_archetype::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 656–656

```
656 Возвращает *this
```

<a id="sym-1629578"></a>

## boost::mutable_random_access_iterator_archetype::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 657 · function

```
self & boost::mutable_random_access_iterator_archetype::operator --()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 657–657

```
657 Возвращает *this
```

<a id="sym-1629579"></a>

## boost::mutable_random_access_iterator_archetype::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 658 · function

```
self boost::mutable_random_access_iterator_archetype::operator --(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 658–658

```
658 Возвращает *this
```

<a id="sym-1629580"></a>

## boost::mutable_random_access_iterator_archetype::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 659 · function

```
reference boost::mutable_random_access_iterator_archetype::operator [](difference_type) const
```

AST · строки 659–660

```
660 Возвращает static_object<T>::get()
```

<a id="sym-1629581"></a>

## boost::mutable_random_access_iterator_archetype::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 661 · function

```
self & boost::mutable_random_access_iterator_archetype::operator +=(difference_type)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 661–661

```
661 Возвращает *this
```

<a id="sym-1629582"></a>

## boost::mutable_random_access_iterator_archetype::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 662 · function

```
self & boost::mutable_random_access_iterator_archetype::operator -=(difference_type)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 662–662

```
662 Возвращает *this
```

<a id="sym-1629583"></a>

## boost::mutable_random_access_iterator_archetype::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 663 · function

```
difference_type boost::mutable_random_access_iterator_archetype::operator -(const self &) const
```

Возвращает результат difference_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–664

```
664 Возвращает difference_type()
```

<a id="sym-1629584"></a>

## boost::mutable_random_access_iterator_archetype::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 665 · function

```
self boost::mutable_random_access_iterator_archetype::operator +(difference_type) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 665–665

```
665 Возвращает *this
```

<a id="sym-1629585"></a>

## boost::mutable_random_access_iterator_archetype::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 666 · function

```
self boost::mutable_random_access_iterator_archetype::operator -(difference_type) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 666–666

```
666 Возвращает *this
```

<a id="sym-1629586"></a>

## boost::mutable_random_access_iterator_archetype::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 667 · function

```
bool boost::mutable_random_access_iterator_archetype::operator <(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 667–667

```
667 Возвращает true
```

<a id="sym-1629587"></a>

## boost::mutable_random_access_iterator_archetype::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 668 · function

```
bool boost::mutable_random_access_iterator_archetype::operator <=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 668–668

```
668 Возвращает true
```

<a id="sym-1629588"></a>

## boost::mutable_random_access_iterator_archetype::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 669 · function

```
bool boost::mutable_random_access_iterator_archetype::operator >(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 669–669

```
669 Возвращает true
```

<a id="sym-1629589"></a>

## boost::mutable_random_access_iterator_archetype::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 670 · function

```
bool boost::mutable_random_access_iterator_archetype::operator >=(const self &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 670–670

```
670 Возвращает true
```

<a id="sym-1629590"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_archetype.hpp, строка 674 · function

```
mutable_random_access_iterator_archetype<T> boost::operator +(typename mutable_random_access_iterator_archetype<T>::difference_type,const mutable_random_access_iterator_archetype<T> & x)
```

AST · строки 674–677

```
677 Возвращает x
```

<a id="sym-1629591"></a>

## boost::function_requires

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check.hpp, строка 48 · function

```
void boost::function_requires(Model * =0)
```

Границы Ctags · строки 48–51

```
50 Вызывает BOOST_CONCEPT_ASSERT((Model))
```

<a id="sym-1629592"></a>

## boost::ignore_unused_variable_warning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check.hpp, строка 52 · function

```
void boost::ignore_unused_variable_warning(T const &)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1629593"></a>

## boost::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check.hpp, строка 72 · function

```
boost::BOOST_CONCEPT_USAGE(Integer)
```

Передаёт управление x.error_type_must_be_an_integer_type без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает x.error_type_must_be_an_integer_type()
```

<a id="sym-1629594"></a>

## boost::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check.hpp, строка 98 · function

```
boost::BOOST_CONCEPT_USAGE(SignedInteger)
```

Передаёт управление x.error_type_must_be_a_signed_integer_type без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–100

```
99 Вызывает x.error_type_must_be_a_signed_integer_type()
```

<a id="sym-1629595"></a>

## boost::concept_check_failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check/general.hpp, строка 28 · function

```
void boost::concept_check_failed()
```

AST · строки 28–31

```
30 Вызывает ((Model*)0)->~Model()
```

<a id="sym-1629596"></a>

## boost::constraint_check_failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check/general.hpp, строка 43 · function

```
void boost::constraint_check_failed()
```

AST · строки 43–46

```
45 Вызывает ((Model*)0)->constraints()
```

<a id="sym-1629597"></a>

## boost::concept_checking::has_constraints_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check/has_constraints.hpp, строка 18 · prototype

```
yes boost::concept_checking::has_constraints_(Model *,wrap_constraints<Model,& Model::constraints> * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629598"></a>

## boost::concept_checking::has_constraints_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check/has_constraints.hpp, строка 19 · prototype

```
no boost::concept_checking::has_constraints_(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629599"></a>

## boost::concept_checking::has_constraints::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check/has_constraints.hpp, строка 24 · prototype

```
boost::concept_checking::has_constraints::BOOST_STATIC_CONSTANT(bool,value=sizeof (concept_checking::has_constraints_ ((Model *)0))==1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1629600"></a>

## boost::concept_checking::concept_check_::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check/msvc.hpp, строка 20 · function

```
void boost::concept_checking::concept_check_::failed(Model * x)
```

AST · строки 20–23

```
22 Вызывает x->~Model()
```

<a id="sym-1629601"></a>

## boost::concept_checking::constraint_check::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check/msvc.hpp, строка 34 · function

```
void boost::concept_checking::constraint_check::failed(Model * x)
```

Передаёт управление x->constraints без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает x->constraints()
```

<a id="sym-1629602"></a>

## boost::concept_check_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/concept_check/msvc.hpp, строка 80 · prototype

```
concept_check<Model> boost::concept_check_(void (*)(Model))
```

Реализация для этой записи пока не установлена.

<a id="sym-1629603"></a>

## __builtin_expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/compiler/xlcpp_zos.hpp, строка 171 · prototype

```
long __builtin_expect(long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629604"></a>

## std::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/detail/suffix.hpp, строка 390 · function

```
const _Tp & min std::BOOST_PREVENT_MACRO_SUBSTITUTION(const _Tp & __a,const _Tp & __b)
```

Границы Ctags · строки 390–392

```
391 Возвращает __b < __a ? __b : __a
```

<a id="sym-1629605"></a>

## std::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/detail/suffix.hpp, строка 394 · function

```
const _Tp & max std::BOOST_PREVENT_MACRO_SUBSTITUTION(const _Tp & __a,const _Tp & __b)
```

Границы Ctags · строки 394–396

```
395 Возвращает __a < __b ? __b : __a
```

<a id="sym-1629606"></a>

## getrlimit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/platform/vxworks.hpp, строка 217 · function

```
int getrlimit(int resource,struct rlimit * rlp)
```

Возвращает результат getprlimit с аргументами 0, 0, resource, rlp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
218 Возвращает getprlimit(0, 0, resource, rlp)
```

<a id="sym-1629607"></a>

## setrlimit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/platform/vxworks.hpp, строка 221 · function

```
int setrlimit(int resource,const struct rlimit * rlp)
```

AST · строки 221–223

```
222 Возвращает setprlimit(0, 0, resource, const_cast<struct rlimit*>(rlp))
```

<a id="sym-1629608"></a>

## truncate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/platform/vxworks.hpp, строка 227 · function

```
int truncate(const char * p,off_t l)
```

AST · строки 227–239

```
228 Объявляет — int fd = open(p, O_WRONLY);
229 Если (fd == -1)
230   Записывает в errno значение EACCES
231   Возвращает -1
233 Если (ftruncate(fd, l) == -1)
234   Вызывает close(fd)
235   Записывает в errno значение EACCES
236   Возвращает -1
238 Возвращает close(fd)
```

<a id="sym-1629609"></a>

## symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/platform/vxworks.hpp, строка 248 · function

```
int symlink(const char * path1 ___unused,const char * path2 ___unused)
```

AST · строки 248–252

```
250 Записывает в errno значение EACCES
251 Возвращает -1
```

<a id="sym-1629610"></a>

## readlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/platform/vxworks.hpp, строка 254 · function

```
ssize_t readlink(const char * path1 ___unused,char * path2 ___unused,size_t size ___unused)
```

AST · строки 254–258

```
256 Записывает в errno значение EACCES
257 Возвращает -1
```

<a id="sym-1629611"></a>

## gettimeofday

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/platform/vxworks.hpp, строка 262 · function

```
int gettimeofday(struct timeval * tv,void *)
```

AST · строки 262–268

```
263 Объявляет — struct timespec ts;
264 Вызывает clock_gettime(CLOCK_MONOTONIC, &ts)
265 Записывает в tv->tv_sec значение ts.tv_sec
266 Записывает в tv->tv_usec значение ts.tv_nsec / 1000
267 Возвращает 0
```

<a id="sym-1629612"></a>

## times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/platform/vxworks.hpp, строка 300 · function

```
clock_t times(struct tms * t)
```

AST · строки 300–310

```
301 Объявляет — struct timespec ts;
302 Вызывает clock_gettime(CLOCK_THREAD_CPUTIME_ID, &ts)
303 Объявляет — clock_t ticks(static_cast<clock_t>(static_cast<double>(ts.tv_sec) * CLOCKS_PER_SEC + static_cast<double>(ts.tv_nsec) * CLOCKS_PER_SEC / 1000000.0));
305 Записывает в t->tms_utime значение ticks/2U
306 Записывает в t->tms_stime значение ticks/2U
307 Записывает в t->tms_cutime значение 0
308 Записывает в t->tms_cstime значение 0
309 Возвращает ticks
```

<a id="sym-1629613"></a>

## bzero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/platform/vxworks.hpp, строка 321 · prototype

```
void bzero(void *,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629614"></a>

## lstat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/platform/vxworks.hpp, строка 347 · function

```
int lstat(p,b)
```

Возвращает результат stat с аргументами p, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает stat(p, b)
```

<a id="sym-1629615"></a>

## gets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/config/stdlib/libstdcpp3.hpp, строка 212 · prototype

```
char * gets(char * __s)
```

Комментарий исходника

```
libstdc++ does not define this function as it's deprecated in C++11, but clang still looks for it,
defining it here is a terrible cludge, but should get things working:
```

<a id="sym-1629616"></a>

## boost::container::adaptive_pool::BOOST_CONTAINER_DOCIGN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 79 · prototype

```
boost::container::adaptive_pool::BOOST_CONTAINER_DOCIGN(BOOST_CONTAINER_STATIC_ASSERT ((Version<=2)))
```

[Одноимённые определения макроса](macros.md#macro-64)

<a id="sym-1629617"></a>

## boost::container::adaptive_pool::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 122 · prototype

```
adaptive_pool & boost::container::adaptive_pool::operator =(const adaptive_pool<T2,N2,F2,O2,Version2> &)
```

Комментарий исходника

```
!Not assignable from related adaptive_pool
```

<a id="sym-1629618"></a>

## boost::container::adaptive_pool::adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 129 · function

```
boost::container::adaptive_pool::adaptive_pool()
```

Границы Ctags · строки 129–130

```
130 Пустое тело функции.
```

<a id="sym-1629619"></a>

## boost::container::adaptive_pool::adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 133 · function

```
boost::container::adaptive_pool::adaptive_pool(const adaptive_pool &)
```

AST · строки 133–134

```
134 Пустое тело функции.
```

<a id="sym-1629620"></a>

## boost::container::adaptive_pool::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 137 · function

```
adaptive_pool & boost::container::adaptive_pool::operator =(const adaptive_pool &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 137–138

```
138 Возвращает *this
```

<a id="sym-1629621"></a>

## boost::container::adaptive_pool::adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 142 · function

```
boost::container::adaptive_pool::adaptive_pool(const adaptive_pool<T2,NodesPerBlock,MaxFreeBlocks,OverheadPercent BOOST_CONTAINER_DOCIGN (BOOST_MOVE_I Version)> &)
```

AST · строки 142–145

```
145 Пустое тело функции.
```

<a id="sym-1629622"></a>

## boost::container::adaptive_pool::~adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 148 · function

```
boost::container::adaptive_pool::~adaptive_pool()
```

AST · строки 148–149

```
149 Пустое тело функции.
```

<a id="sym-1629623"></a>

## boost::container::adaptive_pool::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 153 · function

```
size_type boost::container::adaptive_pool::max_size() const
```

Границы Ctags · строки 153–154

```
154 Возвращает size_type(-1)/(2u*sizeof(T))
```

<a id="sym-1629624"></a>

## boost::container::adaptive_pool::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 158 · function

```
pointer boost::container::adaptive_pool::allocate(size_type count,const void * =0)
```

AST · строки 158–172

```
160 Если (BOOST_UNLIKELY(count > size_type(-1)/(2u*sizeof(T))))
161   Вызывает boost::container::throw_bad_alloc()
163 Если (Version == 1 && count == 1)
164   Операция — typedef typename dtl::shared_adaptive_node_pool <sizeof(T), NodesPerBlock, MaxFreeBlocks, OverheadPercent> shared_pool_t;
166   Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
167   Возвращает pointer(static_cast<T*>(singleton_t::instance().allocate_node()))
169 Иначе
170   Возвращает static_cast<pointer>(dlmalloc_malloc(count*sizeof(T)))
```

<a id="sym-1629625"></a>

## boost::container::adaptive_pool::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 176 · function

```
void boost::container::adaptive_pool::deallocate(const pointer & ptr,size_type count)
```

AST · строки 176–188

```
178 Операция — (void)count
179 Если (Version == 1 && count == 1)
180   Операция — typedef dtl::shared_adaptive_node_pool <sizeof(T), NodesPerBlock, MaxFreeBlocks, OverheadPercent> shared_pool_t;
182   Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
183   Вызывает singleton_t::instance().deallocate_node(ptr)
185 Иначе
186   Вызывает dlmalloc_free(ptr)
```

<a id="sym-1629626"></a>

## boost::container::adaptive_pool::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 190 · function

```
pointer boost::container::adaptive_pool::allocation_command(allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 190–199

```
195 Объявляет — pointer ret = this->priv_allocation_command(command, limit_size, prefer_in_recvd_out_size, reuse);
196 Если (BOOST_UNLIKELY(!ret && !(command & BOOST_CONTAINER_NOTHROW_ALLOCATION)))
197   Вызывает boost::container::throw_bad_alloc()
198 Возвращает ret
```

<a id="sym-1629627"></a>

## boost::container::adaptive_pool::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 203 · function

```
size_type boost::container::adaptive_pool::size(pointer p) const
```

Возвращает результат dlmalloc_size с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203–204

```
204 Возвращает dlmalloc_size(p)
```

<a id="sym-1629628"></a>

## boost::container::adaptive_pool::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 209 · function

```
pointer boost::container::adaptive_pool::allocate_one()
```

AST · строки 209–215

```
211 Операция — typedef dtl::shared_adaptive_node_pool <sizeof(T), NodesPerBlock, MaxFreeBlocks, OverheadPercent> shared_pool_t;
213 Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
214 Возвращает (pointer)singleton_t::instance().allocate_node()
```

<a id="sym-1629629"></a>

## boost::container::adaptive_pool::allocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 219 · function

```
void boost::container::adaptive_pool::allocate_individual(std::size_t num_elements,multiallocation_chain & chain)
```

AST · строки 219–229

```
221 Операция — typedef dtl::shared_adaptive_node_pool <sizeof(T), NodesPerBlock, MaxFreeBlocks, OverheadPercent> shared_pool_t;
223 Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
224 Вызывает singleton_t::instance().allocate_nodes(num_elements, static_cast<typename shared_pool_t::multiallocation_chain&>(chain))
```

<a id="sym-1629630"></a>

## boost::container::adaptive_pool::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 234 · function

```
void boost::container::adaptive_pool::deallocate_one(pointer p)
```

AST · строки 234–240

```
236 Операция — typedef dtl::shared_adaptive_node_pool <sizeof(T), NodesPerBlock, MaxFreeBlocks, OverheadPercent> shared_pool_t;
238 Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
239 Вызывает singleton_t::instance().deallocate_node(p)
```

<a id="sym-1629631"></a>

## boost::container::adaptive_pool::deallocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 242 · function

```
void boost::container::adaptive_pool::deallocate_individual(multiallocation_chain & chain)
```

AST · строки 242–250

```
244 Операция — typedef dtl::shared_adaptive_node_pool <sizeof(T), NodesPerBlock, MaxFreeBlocks, OverheadPercent> shared_pool_t;
246 Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
249 Вызывает singleton_t::instance().deallocate_nodes(chain)
```

<a id="sym-1629632"></a>

## boost::container::adaptive_pool::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 254 · function

```
void boost::container::adaptive_pool::allocate_many(size_type elem_size,std::size_t n_elements,multiallocation_chain & chain)
```

AST · строки 254–271

```
256 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
266 Если (BOOST_UNLIKELY(!dlmalloc_multialloc_nodes ( n_elements, elem_size*sizeof(T), BOOST_CONTAINER_DL_MULTIALLOC_DEFAULT_CONTIGUOUS , move_detail::force_ptr<dlmalloc_memchain *>(&chain))))
269   Вызывает boost::container::throw_bad_alloc()
```

<a id="sym-1629633"></a>

## boost::container::adaptive_pool::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 275 · function

```
void boost::container::adaptive_pool::allocate_many(const size_type * elem_sizes,size_type n_elements,multiallocation_chain & chain)
```

AST · строки 275–292

```
277 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
287 Если (BOOST_UNLIKELY(!dlmalloc_multialloc_arrays ( n_elements, elem_sizes, sizeof(T), BOOST_CONTAINER_DL_MULTIALLOC_DEFAULT_CONTIGUOUS , move_detail::force_ptr<dlmalloc_memchain *>(&chain))))
290   Вызывает boost::container::throw_bad_alloc()
```

<a id="sym-1629634"></a>

## boost::container::adaptive_pool::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 294 · function

```
void boost::container::adaptive_pool::deallocate_many(multiallocation_chain & chain)
```

AST · строки 294–302

```
301 Вызывает dlmalloc_multidealloc(move_detail::force_ptr<dlmalloc_memchain *>(&chain))
```

<a id="sym-1629635"></a>

## boost::container::adaptive_pool::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 305 · function

```
void boost::container::adaptive_pool::deallocate_free_blocks()
```

Границы Ctags · строки 305–311

```
307 Операция — typedef dtl::shared_adaptive_node_pool <sizeof(T), NodesPerBlock, MaxFreeBlocks, OverheadPercent> shared_pool_t;
309 Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
310 Вызывает singleton_t::instance().deallocate_free_blocks()
```

<a id="sym-1629636"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 315 · function

```
void boost::container::swap(adaptive_pool &,adaptive_pool &)
```

Границы Ctags · строки 315–316

```
316 Пустое тело функции.
```

<a id="sym-1629637"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 320 · function

```
bool boost::container::operator ==(const adaptive_pool &,const adaptive_pool &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 320–321

```
321 Возвращает true
```

<a id="sym-1629638"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 325 · function

```
bool boost::container::operator !=(const adaptive_pool &,const adaptive_pool &)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 325–326

```
326 Возвращает false
```

<a id="sym-1629639"></a>

## boost::container::adaptive_pool::priv_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 329 · function

```
pointer boost::container::adaptive_pool::priv_allocation_command(allocation_type command,std::size_t limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse_ptr)
```

AST · строки 329–348

```
333 Объявляет — std::size_t const preferred_size = prefer_in_recvd_out_size;
334 Объявляет — dlmalloc_command_ret_t ret = {0 , 0};
335 Если (BOOST_UNLIKELY(limit_size > this->max_size() || preferred_size > this->max_size()))
336   Возвращает pointer()
338 Объявляет — std::size_t l_size = limit_size*sizeof(T);
339 Объявляет — std::size_t p_size = preferred_size*sizeof(T);
340 Объявляет — std::size_t r_size;
342 Объявляет — void* reuse_ptr_void = reuse_ptr;
343 Записывает в ret значение dlmalloc_allocation_command(command, sizeof(T), l_size, p_size, &r_size, reuse_ptr_void)
344 Записывает в reuse_ptr значение ret.second ? static_cast<T*>(reuse_ptr_void) : 0
346 Записывает в prefer_in_recvd_out_size значение r_size/sizeof(T)
347 Возвращает (pointer)ret.first
```

<a id="sym-1629640"></a>

## boost::container::private_adaptive_pool::BOOST_CONTAINER_DOCIGN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 392 · prototype

```
boost::container::private_adaptive_pool::BOOST_CONTAINER_DOCIGN(BOOST_CONTAINER_STATIC_ASSERT ((Version<=2)))
```

[Одноимённые определения макроса](macros.md#macro-64)

<a id="sym-1629641"></a>

## boost::container::private_adaptive_pool::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 439 · prototype

```
private_adaptive_pool & boost::container::private_adaptive_pool::operator =(const private_adaptive_pool<T2,N2,F2,O2,Version2> &)
```

Комментарий исходника

```
!Not assignable from related private_adaptive_pool
```

<a id="sym-1629642"></a>

## boost::container::private_adaptive_pool::private_adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 445 · function

```
boost::container::private_adaptive_pool::private_adaptive_pool()
```

Границы Ctags · строки 445–446

```
446 Пустое тело функции.
```

<a id="sym-1629643"></a>

## boost::container::private_adaptive_pool::private_adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 449 · function

```
boost::container::private_adaptive_pool::private_adaptive_pool(const private_adaptive_pool &)
```

AST · строки 449–450

```
450 Пустое тело функции.
```

<a id="sym-1629644"></a>

## boost::container::private_adaptive_pool::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 453 · function

```
private_adaptive_pool & boost::container::private_adaptive_pool::operator =(const private_adaptive_pool &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 453–454

```
454 Возвращает *this
```

<a id="sym-1629645"></a>

## boost::container::private_adaptive_pool::private_adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 458 · function

```
boost::container::private_adaptive_pool::private_adaptive_pool(const private_adaptive_pool<T2,NodesPerBlock,MaxFreeBlocks,OverheadPercent BOOST_CONTAINER_DOCIGN (BOOST_MOVE_I Version)> &)
```

AST · строки 458–461

```
461 Пустое тело функции.
```

<a id="sym-1629646"></a>

## boost::container::private_adaptive_pool::~private_adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 464 · function

```
boost::container::private_adaptive_pool::~private_adaptive_pool()
```

AST · строки 464–465

```
465 Пустое тело функции.
```

<a id="sym-1629647"></a>

## boost::container::private_adaptive_pool::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 469 · function

```
size_type boost::container::private_adaptive_pool::max_size() const
```

Границы Ctags · строки 469–470

```
470 Возвращает size_type(-1)/(2u*sizeof(T))
```

<a id="sym-1629648"></a>

## boost::container::private_adaptive_pool::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 474 · function

```
pointer boost::container::private_adaptive_pool::allocate(size_type count,const void * =0)
```

AST · строки 474–485

```
476 Если (BOOST_UNLIKELY(count > size_type(-1)/(2u*sizeof(T))))
477   Вызывает boost::container::throw_bad_alloc()
479 Если (Version == 1 && count == 1)
480   Возвращает pointer(static_cast<T*>(m_pool.allocate_node()))
482 Иначе
483   Возвращает static_cast<pointer>(dlmalloc_malloc(count*sizeof(T)))
```

<a id="sym-1629649"></a>

## boost::container::private_adaptive_pool::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 489 · function

```
void boost::container::private_adaptive_pool::deallocate(const pointer & ptr,size_type count)
```

AST · строки 489–498

```
491 Операция — (void)count
492 Если (Version == 1 && count == 1)
493   Вызывает m_pool.deallocate_node(ptr)
495 Иначе
496   Вызывает dlmalloc_free(ptr)
```

<a id="sym-1629650"></a>

## boost::container::private_adaptive_pool::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 500 · function

```
pointer boost::container::private_adaptive_pool::allocation_command(allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 500–509

```
505 Объявляет — pointer ret = this->priv_allocation_command(command, limit_size, prefer_in_recvd_out_size, reuse);
506 Если (BOOST_UNLIKELY(!ret && !(command & BOOST_CONTAINER_NOTHROW_ALLOCATION)))
507   Вызывает boost::container::throw_bad_alloc()
508 Возвращает ret
```

<a id="sym-1629651"></a>

## boost::container::private_adaptive_pool::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 513 · function

```
size_type boost::container::private_adaptive_pool::size(pointer p) const
```

Возвращает результат dlmalloc_size с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 513–514

```
514 Возвращает dlmalloc_size(p)
```

<a id="sym-1629652"></a>

## boost::container::private_adaptive_pool::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 519 · function

```
pointer boost::container::private_adaptive_pool::allocate_one()
```

AST · строки 519–522

```
521 Возвращает (pointer)m_pool.allocate_node()
```

<a id="sym-1629653"></a>

## boost::container::private_adaptive_pool::allocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 526 · function

```
void boost::container::private_adaptive_pool::allocate_individual(std::size_t num_elements,multiallocation_chain & chain)
```

AST · строки 526–529

```
528 Вызывает m_pool.allocate_nodes(num_elements, static_cast<typename pool_t::multiallocation_chain&>(chain))
```

<a id="sym-1629654"></a>

## boost::container::private_adaptive_pool::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 534 · function

```
void boost::container::private_adaptive_pool::deallocate_one(pointer p)
```

Передаёт управление m_pool.deallocate_node с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 534–537

```
536 Вызывает m_pool.deallocate_node(p)
```

<a id="sym-1629655"></a>

## boost::container::private_adaptive_pool::deallocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 539 · function

```
void boost::container::private_adaptive_pool::deallocate_individual(multiallocation_chain & chain)
```

Передаёт управление m_pool.deallocate_nodes с аргументами chain. Сам вызов записан как отдельная инструкция.

AST · строки 539–542

```
541 Вызывает m_pool.deallocate_nodes(chain)
```

<a id="sym-1629656"></a>

## boost::container::private_adaptive_pool::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 546 · function

```
void boost::container::private_adaptive_pool::allocate_many(size_type elem_size,std::size_t n_elements,multiallocation_chain & chain)
```

AST · строки 546–554

```
548 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
549 Если (BOOST_UNLIKELY(!dlmalloc_multialloc_nodes ( n_elements, elem_size*sizeof(T), BOOST_CONTAINER_DL_MULTIALLOC_DEFAULT_CONTIGUOUS , move_detail::force_ptr<dlmalloc_memchain *>(&chain))))
552   Вызывает boost::container::throw_bad_alloc()
```

<a id="sym-1629657"></a>

## boost::container::private_adaptive_pool::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 558 · function

```
void boost::container::private_adaptive_pool::allocate_many(const size_type * elem_sizes,size_type n_elements,multiallocation_chain & chain)
```

AST · строки 558–566

```
560 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
561 Если (BOOST_UNLIKELY(!dlmalloc_multialloc_arrays (n_elements, elem_sizes, sizeof(T), BOOST_CONTAINER_DL_MULTIALLOC_DEFAULT_CONTIGUOUS , move_detail::force_ptr<dlmalloc_memchain *>(&chain))))
564   Вызывает boost::container::throw_bad_alloc()
```

<a id="sym-1629658"></a>

## boost::container::private_adaptive_pool::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 568 · function

```
void boost::container::private_adaptive_pool::deallocate_many(multiallocation_chain & chain)
```

AST · строки 568–571

```
570 Вызывает dlmalloc_multidealloc(move_detail::force_ptr<dlmalloc_memchain *>(&chain))
```

<a id="sym-1629659"></a>

## boost::container::private_adaptive_pool::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 574 · function

```
void boost::container::private_adaptive_pool::deallocate_free_blocks()
```

Передаёт управление m_pool.deallocate_free_blocks без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 574–577

```
576 Вызывает m_pool.deallocate_free_blocks()
```

<a id="sym-1629660"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 581 · function

```
void boost::container::swap(private_adaptive_pool &,private_adaptive_pool &)
```

Границы Ctags · строки 581–582

```
582 Пустое тело функции.
```

<a id="sym-1629661"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 586 · function

```
bool boost::container::operator ==(const private_adaptive_pool &,const private_adaptive_pool &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 586–587

```
587 Возвращает true
```

<a id="sym-1629662"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 591 · function

```
bool boost::container::operator !=(const private_adaptive_pool &,const private_adaptive_pool &)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 591–592

```
592 Возвращает false
```

<a id="sym-1629663"></a>

## boost::container::private_adaptive_pool::priv_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/adaptive_pool.hpp, строка 595 · function

```
pointer boost::container::private_adaptive_pool::priv_allocation_command(allocation_type command,std::size_t limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse_ptr)
```

AST · строки 595–614

```
599 Объявляет — std::size_t const preferred_size = prefer_in_recvd_out_size;
600 Объявляет — dlmalloc_command_ret_t ret = {0 , 0};
601 Если (BOOST_UNLIKELY(limit_size > this->max_size() || preferred_size > this->max_size()))
602   Возвращает pointer()
604 Объявляет — std::size_t l_size = limit_size*sizeof(T);
605 Объявляет — std::size_t p_size = preferred_size*sizeof(T);
606 Объявляет — std::size_t r_size;
608 Объявляет — void* reuse_ptr_void = reuse_ptr;
609 Записывает в ret значение dlmalloc_allocation_command(command, sizeof(T), l_size, p_size, &r_size, reuse_ptr_void)
610 Записывает в reuse_ptr значение ret.second ? static_cast<T*>(reuse_ptr_void) : 0
612 Записывает в prefer_in_recvd_out_size значение r_size/sizeof(T)
613 Возвращает (pointer)ret.first
```

<a id="sym-1629664"></a>

## boost::container::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 76 · function

```
boost::container::allocator::allocator()
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-1629665"></a>

## boost::container::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 81 · function

```
boost::container::allocator::allocator(const allocator &)
```

AST · строки 81–82

```
82 Пустое тело функции.
```

<a id="sym-1629666"></a>

## boost::container::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 87 · function

```
boost::container::allocator::allocator(const allocator<T2,Version,AllocationDisableMask> &)
```

AST · строки 87–88

```
88 Пустое тело функции.
```

<a id="sym-1629667"></a>

## boost::container::allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 116 · prototype

```
allocator & boost::container::allocator::operator =(const allocator<T2,Version2,AllocationDisableMask2> &)
```

Комментарий исходника

```
Not assignable from related allocator
```

<a id="sym-1629668"></a>

## boost::container::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 160 · function

```
boost::container::allocator::allocator()
```

Границы Ctags · строки 160–161

```
161 Пустое тело функции.
```

<a id="sym-1629669"></a>

## boost::container::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 165 · function

```
boost::container::allocator::allocator(const allocator &)
```

AST · строки 165–166

```
166 Пустое тело функции.
```

<a id="sym-1629670"></a>

## boost::container::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 171 · function

```
boost::container::allocator::allocator(const allocator<T2,Version,AllocationDisableMask> &)
```

AST · строки 171–176

```
176 Пустое тело функции.
```

<a id="sym-1629671"></a>

## boost::container::allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 182 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD pointer boost::container::allocator::allocate(size_type count,const void * hint=0)
```

AST · строки 182–191

```
184 Операция — (void)hint
185 Если (count > size_type(-1)/(2u*sizeof(T)))
186   Вызывает boost::container::throw_bad_alloc()
187 Объявляет — void *ret = dlmalloc_malloc(count*sizeof(T));
188 Если (!ret)
189   Вызывает boost::container::throw_bad_alloc()
190 Возвращает static_cast<pointer>(ret)
```

<a id="sym-1629672"></a>

## boost::container::allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 195 · function

```
void boost::container::allocator::deallocate(pointer ptr,size_type)
```

Передаёт управление dlmalloc_free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 195–196

```
196 Вызывает dlmalloc_free(ptr)
```

<a id="sym-1629673"></a>

## boost::container::allocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 200 · function

```
size_type boost::container::allocator::max_size() const
```

Границы Ctags · строки 200–201

```
201 Возвращает size_type(-1)/(2u*sizeof(T))
```

<a id="sym-1629674"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 205 · function

```
void boost::container::swap(self_t &,self_t &)
```

Границы Ctags · строки 205–206

```
206 Пустое тело функции.
```

<a id="sym-1629675"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 211 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator ==(const allocator &,const allocator &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 211–212

```
212 Возвращает true
```

<a id="sym-1629676"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 217 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const allocator &,const allocator &)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 217–218

```
218 Возвращает false
```

<a id="sym-1629677"></a>

## boost::container::allocator::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 224 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD pointer boost::container::allocator::allocation_command(allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 224–236

```
229 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
230 Объявляет — const allocation_type mask(AllocationDisableMask);
231 Обновляет command операцией &= с ~mask
232 Объявляет — pointer ret = this->priv_allocation_command(command, limit_size, prefer_in_recvd_out_size, reuse);
233 Если (!ret && !(command & BOOST_CONTAINER_NOTHROW_ALLOCATION))
234   Вызывает boost::container::throw_bad_alloc()
235 Возвращает ret
```

<a id="sym-1629678"></a>

## boost::container::allocator::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 243 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::allocator::size(pointer p) const
```

Границы Ctags · строки 243–247

```
245 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
246 Возвращает dlmalloc_size(p)
```

<a id="sym-1629679"></a>

## boost::container::allocator::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 253 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD pointer boost::container::allocator::allocate_one()
```

AST · строки 253–257

```
255 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
256 Возвращает this->allocate(1)
```

<a id="sym-1629680"></a>

## boost::container::allocator::allocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 262 · function

```
void boost::container::allocator::allocate_individual(std::size_t num_elements,multiallocation_chain & chain)
```

AST · строки 262–266

```
264 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
265 Вызывает this->allocate_many(1, num_elements, chain)
```

<a id="sym-1629681"></a>

## boost::container::allocator::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 272 · function

```
void boost::container::allocator::deallocate_one(pointer p)
```

AST · строки 272–276

```
274 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
275 Возвращает this->deallocate(p, 1)
```

<a id="sym-1629682"></a>

## boost::container::allocator::deallocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 281 · function

```
void boost::container::allocator::deallocate_individual(multiallocation_chain & chain)
```

AST · строки 281–285

```
283 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
284 Возвращает this->deallocate_many(chain)
```

<a id="sym-1629683"></a>

## boost::container::allocator::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 290 · function

```
void boost::container::allocator::allocate_many(size_type elem_size,std::size_t n_elements,multiallocation_chain & chain)
```

AST · строки 290–307

```
292 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
293 Объявляет — dlmalloc_memchain ch;
294 Вызывает BOOST_CONTAINER_MEMCHAIN_INIT(&ch)
295 Если (!dlmalloc_multialloc_nodes(n_elements, elem_size*sizeof(T), BOOST_CONTAINER_DL_MULTIALLOC_DEFAULT_CONTIGUOUS, &ch))
296   Вызывает boost::container::throw_bad_alloc()
298 Вызывает chain.incorporate_after(chain.before_begin() ,(T*)BOOST_CONTAINER_MEMCHAIN_FIRSTMEM(&ch) ,(T*)BOOST_CONTAINER_MEMCHAIN_LASTMEM(&ch) ,BOOST_CONTAINER_MEMCHAIN_SIZE(&ch) )
```

<a id="sym-1629684"></a>

## boost::container::allocator::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 312 · function

```
void boost::container::allocator::allocate_many(const size_type * elem_sizes,size_type n_elements,multiallocation_chain & chain)
```

AST · строки 312–329

```
314 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
315 Объявляет — dlmalloc_memchain ch;
316 Вызывает BOOST_CONTAINER_MEMCHAIN_INIT(&ch)
317 Если (!dlmalloc_multialloc_arrays(n_elements, elem_sizes, sizeof(T), BOOST_CONTAINER_DL_MULTIALLOC_DEFAULT_CONTIGUOUS, &ch))
318   Вызывает boost::container::throw_bad_alloc()
320 Вызывает chain.incorporate_after(chain.before_begin() ,(T*)BOOST_CONTAINER_MEMCHAIN_FIRSTMEM(&ch) ,(T*)BOOST_CONTAINER_MEMCHAIN_LASTMEM(&ch) ,BOOST_CONTAINER_MEMCHAIN_SIZE(&ch) )
```

<a id="sym-1629685"></a>

## boost::container::allocator::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 334 · function

```
void boost::container::allocator::deallocate_many(multiallocation_chain & chain)
```

AST с фрагментами · строки 334–343

```
336 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
337 Объявляет — dlmalloc_memchain ch;
338 Объявляет — void *beg(&*chain.begin()), *last(&*chain.last());
339 Объявляет — size_t sz(chain.size());
340 Вызывает BOOST_CONTAINER_MEMCHAIN_INIT_FROM(&ch, beg, last, sz)
341 Вызывает dlmalloc_multidealloc(&ch)
```

<a id="sym-1629686"></a>

## boost::container::allocator::priv_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator.hpp, строка 347 · function

```
pointer boost::container::allocator::priv_allocation_command(allocation_type command,std::size_t limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse_ptr)
```

AST · строки 347–367

```
352 Объявляет — std::size_t const preferred_size = prefer_in_recvd_out_size;
353 Объявляет — dlmalloc_command_ret_t ret = {0 , 0};
354 Если ((limit_size > this->max_size()) || (preferred_size > this->max_size()))
355   Возвращает pointer()
357 Объявляет — std::size_t l_size = limit_size*sizeof(T);
358 Объявляет — std::size_t p_size = preferred_size*sizeof(T);
359 Объявляет — std::size_t r_size;
361 Объявляет — void* reuse_ptr_void = reuse_ptr;
362 Записывает в ret значение dlmalloc_allocation_command(command, sizeof(T), l_size, p_size, &r_size, reuse_ptr_void)
363 Записывает в reuse_ptr значение ret.second ? static_cast<T*>(reuse_ptr_void) : 0
365 Записывает в prefer_in_recvd_out_size значение r_size/sizeof(T)
366 Возвращает (pointer)ret.first
```

<a id="sym-1629687"></a>

## boost::container::dtl::construct_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 92 · function

```
BOOST_CONTAINER_FORCEINLINE void boost::container::dtl::construct_type(T * p,BOOST_FWD_REF (Args)...args)
```

Границы Ctags · строки 92–95

```
94 Операция — ::new((void*)p, boost_container_new_t()) T(::boost::forward<Args>(args)...)
```

<a id="sym-1629688"></a>

## boost::container::dtl::construct_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 99 · function

```
dtl::enable_if<dtl::is_pair<Pair>,void>::type boost::container::dtl::construct_type(Pair * p,try_emplace_t,BOOST_FWD_REF (KeyType)k,BOOST_FWD_REF (Args)...args)
```

AST с фрагментами · строки 99–112

```
102 Вызывает construct_type(dtl::addressof(p->first), ::boost::forward<KeyType>(k))
103 Операция — BOOST_CONTAINER_TRY{ construct_type(dtl::addressof(p->second), ::boost::forward<Args>(args)...)
```

<a id="sym-1629689"></a>

## boost::container::dtl::construct_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 153 · function

```
dtl::enable_if<dtl::is_pair<T>,void>::type boost::container::dtl::construct_type(T * p)
```

AST с фрагментами · строки 153–165

```
155 Вызывает dtl::construct_type(dtl::addressof(p->first))
156 Операция — BOOST_CONTAINER_TRY{ dtl::construct_type(dtl::addressof(p->second))
```

<a id="sym-1629690"></a>

## boost::container::dtl::construct_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 173 · function

```
dtl::enable_if_c<dtl::is_pair<T>::value,void>::type boost::container::dtl::construct_type(T * p,U & u)
```

AST с фрагментами · строки 173–185

```
175 Вызывает dtl::construct_type(dtl::addressof(p->first), u.first)
176 Операция — BOOST_CONTAINER_TRY{ dtl::construct_type(dtl::addressof(p->second), u.second)
```

<a id="sym-1629691"></a>

## boost::container::dtl::construct_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 193 · function

```
boost::container::dtl::construct_type(T * p,BOOST_RV_REF (U)u)
```

AST с фрагментами · строки 193–205

```
195 Вызывает dtl::construct_type(dtl::addressof(p->first), ::boost::move(u.first))
196 Операция — BOOST_CONTAINER_TRY{ dtl::construct_type(dtl::addressof(p->second), ::boost::move(u.second))
```

<a id="sym-1629692"></a>

## boost::container::dtl::construct_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 210 · function

```
dtl::enable_if<dtl::is_pair<T>,void>::type boost::container::dtl::construct_type(T * p,BOOST_FWD_REF (U)x,BOOST_FWD_REF (V)y)
```

AST с фрагментами · строки 210–222

```
212 Вызывает dtl::construct_type(dtl::addressof(p->first), ::boost::forward<U>(x))
213 Операция — BOOST_CONTAINER_TRY{ dtl::construct_type(dtl::addressof(p->second), ::boost::forward<V>(y))
```

<a id="sym-1629693"></a>

## boost::container::allocator_traits::rebind_alloc::rebind_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 415 · function

```
boost::container::allocator_traits::rebind_alloc::rebind_alloc(BOOST_FWD_REF (Args)...args)
```

Границы Ctags · строки 415–415

```
415 Пустое тело функции.
```

<a id="sym-1629694"></a>

## boost::container::allocator_traits::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 440 · function

```
pointer boost::container::allocator_traits::allocate(Allocator & a,size_type n)
```

Возвращает результат a.allocate с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–441

```
441 Возвращает a.allocate(n)
```

<a id="sym-1629695"></a>

## boost::container::allocator_traits::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 446 · function

```
void boost::container::allocator_traits::deallocate(Allocator & a,pointer p,size_type n)
```

Передаёт управление a.deallocate с аргументами p, n. Сам вызов записан как отдельная инструкция.

AST · строки 446–447

```
447 Вызывает a.deallocate(p, n)
```

<a id="sym-1629696"></a>

## boost::container::allocator_traits::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 451 · function

```
pointer boost::container::allocator_traits::allocate(Allocator & a,size_type n,const_void_pointer p)
```

AST · строки 451–458

```
453 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_allocate <Allocator, const size_type, const const_void_pointer>::value;
456 Объявляет — dtl::bool_<value> flag;
457 Возвращает allocator_traits::priv_allocate(flag, a, n, p)
```

<a id="sym-1629697"></a>

## boost::container::allocator_traits::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 463 · function

```
void boost::container::allocator_traits::destroy(Allocator & a,T * p)
```

AST · строки 463–471

```
465 Операция — typedef T* destroy_pointer;
466 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_destroy <Allocator, const destroy_pointer>::value;
469 Объявляет — dtl::bool_<value> flag;
470 Вызывает allocator_traits::priv_destroy(flag, a, p)
```

<a id="sym-1629698"></a>

## boost::container::allocator_traits::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 475 · function

```
size_type boost::container::allocator_traits::max_size(const Allocator & a)
```

AST с фрагментами · строки 475–480

```
477 Объявляет — const bool value = allocator_traits_detail::has_max_size<Allocator, size_type (Allocator::*)() const>::value;
478 Объявляет — dtl::bool_<value> flag;
479 Возвращает allocator_traits::priv_max_size(flag, a)
```

<a id="sym-1629699"></a>

## boost::container::allocator_traits::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 484 · function

```
boost::container::allocator_traits::BOOST_CONTAINER_DOC1ST(Allocator,typename dtl::if_c<allocator_traits_detail::has_select_on_container_copy_construction<Allocator BOOST_MOVE_I Allocator (Allocator::*)()const>::value BOOST_MOVE_I Allocator BOOST_MOVE_I const Allocator &>::type)
```

Границы Ctags с фрагментами · строки 484–494

```
490 Объявляет — const bool value = allocator_traits_detail::has_select_on_container_copy_construction <Allocator, Allocator (Allocator::*)() const>::value;
492 Объявляет — dtl::bool_<value> flag;
493 Возвращает allocator_traits::priv_select_on_container_copy_construction(flag, a)
```

<a id="sym-1629700"></a>

## boost::container::allocator_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 500 · function

```
void boost::container::allocator_traits::construct(Allocator & a,T * p,BOOST_FWD_REF (Args)...args)
```

Границы Ctags с фрагментами · строки 500–509

```
502 Объявляет — BOOST_STATIC_CONSTEXPR bool value = ::boost::move_detail::and_ < dtl::is_not_std_allocator<Allocator> , boost::container::dtl::has_member_function_callable_with_construct < Allocator, T*, Args... > >::value;
507 Объявляет — dtl::bool_<value> flag;
508 Вызывает allocator_traits::priv_construct(flag, a, p, ::boost::forward<Args>(args)...)
```

<a id="sym-1629701"></a>

## boost::container::allocator_traits::storage_is_unpropagable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 514 · function

```
bool boost::container::allocator_traits::storage_is_unpropagable(const Allocator & a,pointer p)
```

AST · строки 514–518

```
516 Объявляет — dtl::bool_<is_partially_propagable::value> flag;
517 Возвращает allocator_traits::priv_storage_is_unpropagable(flag, a, p)
```

<a id="sym-1629702"></a>

## boost::container::allocator_traits::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 522 · function

```
bool boost::container::allocator_traits::equal(const Allocator & a,const Allocator & b)
```

AST · строки 522–526

```
524 Объявляет — dtl::bool_<is_always_equal::value> flag;
525 Возвращает allocator_traits::priv_equal(flag, a, b)
```

<a id="sym-1629703"></a>

## boost::container::allocator_traits::priv_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 530 · function

```
pointer boost::container::allocator_traits::priv_allocate(dtl::true_type,Allocator & a,size_type n,const_void_pointer p)
```

Возвращает результат a.allocate с аргументами n, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–531

```
531 Возвращает a.allocate(n, p)
```

<a id="sym-1629704"></a>

## boost::container::allocator_traits::priv_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 533 · function

```
pointer boost::container::allocator_traits::priv_allocate(dtl::false_type,Allocator & a,size_type n,const_void_pointer)
```

Возвращает результат a.allocate с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–534

```
534 Возвращает a.allocate(n)
```

<a id="sym-1629705"></a>

## boost::container::allocator_traits::priv_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 537 · function

```
void boost::container::allocator_traits::priv_destroy(dtl::true_type,Allocator & a,T * p)
```

Передаёт управление a.destroy с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 537–538

```
538 Вызывает a.destroy(p)
```

<a id="sym-1629706"></a>

## boost::container::allocator_traits::priv_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 541 · function

```
void boost::container::allocator_traits::priv_destroy(dtl::false_type,Allocator &,T * p)
```

AST · строки 541–542

```
542 Вызывает p->~T()
542 Операция — (void)p
```

<a id="sym-1629707"></a>

## boost::container::allocator_traits::priv_max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 544 · function

```
size_type boost::container::allocator_traits::priv_max_size(dtl::true_type,const Allocator & a)
```

Возвращает результат a.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–545

```
545 Возвращает a.max_size()
```

<a id="sym-1629708"></a>

## boost::container::allocator_traits::priv_max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 547 · function

```
size_type boost::container::allocator_traits::priv_max_size(dtl::false_type,const Allocator &)
```

AST · строки 547–548

```
548 Возвращает size_type(-1)/sizeof(value_type)
```

<a id="sym-1629709"></a>

## boost::container::allocator_traits::priv_select_on_container_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 550 · function

```
Allocator boost::container::allocator_traits::priv_select_on_container_copy_construction(dtl::true_type,const Allocator & a)
```

Возвращает результат a.select_on_container_copy_construction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–551

```
551 Возвращает a.select_on_container_copy_construction()
```

<a id="sym-1629710"></a>

## boost::container::allocator_traits::priv_select_on_container_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 553 · function

```
const Allocator & boost::container::allocator_traits::priv_select_on_container_copy_construction(dtl::false_type,const Allocator & a)
```

Границы Ctags · строки 553–554

```
554 Возвращает a
```

<a id="sym-1629711"></a>

## boost::container::allocator_traits::priv_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 558 · function

```
void boost::container::allocator_traits::priv_construct(dtl::true_type,Allocator & a,T * p,BOOST_FWD_REF (Args)...args)
```

Границы Ctags · строки 558–559

```
559 Вызывает a.construct( p, ::boost::forward<Args>(args)...)
```

<a id="sym-1629712"></a>

## boost::container::allocator_traits::priv_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 562 · function

```
void boost::container::allocator_traits::priv_construct(dtl::false_type,Allocator &,T * p,BOOST_FWD_REF (Args)...args)
```

AST · строки 562–563

```
563 Вызывает dtl::construct_type(p, ::boost::forward<Args>(args)...)
```

<a id="sym-1629713"></a>

## boost::container::allocator_traits::BOOST_MOVE_ITERATE_0TO8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 596 · function

```
boost::container::allocator_traits::BOOST_MOVE_ITERATE_0TO8(BOOST_CONTAINER_ALLOCATOR_TRAITS_PRIV_CONSTRUCT_IMPL)
```

Границы Ctags · строки 596–603

```
603 Операция — ::new((void*)p, boost_container_new_t()) T
```

<a id="sym-1629714"></a>

## boost::container::allocator_traits::priv_storage_is_unpropagable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 605 · function

```
bool boost::container::allocator_traits::priv_storage_is_unpropagable(dtl::true_type,const Allocator & a,pointer p)
```

Возвращает результат a.storage_is_unpropagable с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–606

```
606 Возвращает a.storage_is_unpropagable(p)
```

<a id="sym-1629715"></a>

## boost::container::allocator_traits::priv_storage_is_unpropagable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 608 · function

```
bool boost::container::allocator_traits::priv_storage_is_unpropagable(dtl::false_type,const Allocator &,pointer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 608–609

```
609 Возвращает false
```

<a id="sym-1629716"></a>

## boost::container::allocator_traits::priv_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 611 · function

```
bool boost::container::allocator_traits::priv_equal(dtl::true_type,const Allocator &,const Allocator &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 611–612

```
612 Возвращает true
```

<a id="sym-1629717"></a>

## boost::container::allocator_traits::priv_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/allocator_traits.hpp, строка 614 · function

```
bool boost::container::allocator_traits::priv_equal(dtl::false_type,const Allocator & a,const Allocator & b)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 614–615

```
615 Возвращает a == b
```

<a id="sym-1629718"></a>

## boost::container::container_detail_really_deep_namespace::dummy::dummy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/container_fwd.hpp, строка 374 · function

```
boost::container::container_detail_really_deep_namespace::dummy::dummy()
```

AST · строки 374–379

```
376 Операция — (void)ordered_range
377 Операция — (void)ordered_unique_range
378 Операция — (void)default_init
```

<a id="sym-1629719"></a>

## boost::container::dtl::deque_iterator::get_cur

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 149 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD Pointer boost::container::dtl::deque_iterator::get_cur() const
```

AST · строки 149–149

```
149 Возвращает m_cur
```

<a id="sym-1629720"></a>

## boost::container::dtl::deque_iterator::get_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 150 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD Pointer boost::container::dtl::deque_iterator::get_first() const
```

AST · строки 150–150

```
150 Возвращает m_first
```

<a id="sym-1629721"></a>

## boost::container::dtl::deque_iterator::get_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 151 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD Pointer boost::container::dtl::deque_iterator::get_last() const
```

AST · строки 151–151

```
151 Возвращает m_last
```

<a id="sym-1629722"></a>

## boost::container::dtl::deque_iterator::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 152 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD index_pointer boost::container::dtl::deque_iterator::get_node() const
```

AST · строки 152–152

```
152 Возвращает m_node
```

<a id="sym-1629723"></a>

## boost::container::dtl::deque_iterator::deque_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 154 · function

```
boost::container::dtl::deque_iterator::deque_iterator(val_alloc_ptr x,index_pointer y,difference_type block_size)
```

AST · строки 154–156

```
155 Инициализирует — : m_cur(x), m_first(*y), m_last(*y + block_size), m_node(y)
156 Пустое тело функции.
```

<a id="sym-1629724"></a>

## boost::container::dtl::deque_iterator::deque_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 158 · function

```
boost::container::dtl::deque_iterator::deque_iterator(val_alloc_ptr x,index_pointer y,size_type block_size)
```

AST · строки 158–160

```
159 Инициализирует — : m_cur(x), m_first(*y), m_last(*y + difference_type(block_size)), m_node(y)
160 Пустое тело функции.
```

<a id="sym-1629725"></a>

## boost::container::dtl::deque_iterator::deque_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 162 · function

```
boost::container::dtl::deque_iterator::deque_iterator()
```

AST · строки 162–164

```
163 Инициализирует — : m_cur(), m_first(), m_last(), m_node()
164 Пустое тело функции.
```

<a id="sym-1629726"></a>

## boost::container::dtl::deque_iterator::deque_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 166 · function

```
boost::container::dtl::deque_iterator::deque_iterator(const deque_iterator & x)
```

AST · строки 166–168

```
167 Инициализирует — : m_cur(x.get_cur()), m_first(x.get_first()), m_last(x.get_last()), m_node(x.get_node())
168 Пустое тело функции.
```

<a id="sym-1629727"></a>

## boost::container::dtl::deque_iterator::deque_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 170 · function

```
boost::container::dtl::deque_iterator::deque_iterator(const nonconst_iterator & x)
```

AST · строки 170–172

```
171 Инициализирует — : m_cur(x.get_cur()), m_first(x.get_first()), m_last(x.get_last()), m_node(x.get_node())
172 Пустое тело функции.
```

<a id="sym-1629728"></a>

## boost::container::dtl::deque_iterator::deque_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 174 · function

```
boost::container::dtl::deque_iterator::deque_iterator(Pointer cur,Pointer first,Pointer last,index_pointer node)
```

AST · строки 174–176

```
175 Инициализирует — : m_cur(cur), m_first(first), m_last(last), m_node(node)
176 Пустое тело функции.
```

<a id="sym-1629729"></a>

## boost::container::dtl::deque_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 178 · function

```
deque_iterator & boost::container::dtl::deque_iterator::operator =(const deque_iterator & x)
```

Границы Ctags · строки 178–179

```
179 Записывает в m_cur значение x.get_cur()
179 Записывает в m_first значение x.get_first()
179 Записывает в m_last значение x.get_last()
179 Записывает в m_node значение x.get_node()
179 Возвращает *this
```

<a id="sym-1629730"></a>

## boost::container::dtl::deque_iterator::unconst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 181 · function

```
deque_iterator<Pointer,false> boost::container::dtl::deque_iterator::unconst() const
```

Границы Ctags · строки 181–184

```
183 Возвращает deque_iterator<Pointer, false>(this->get_cur(), this->get_first(), this->get_last(), this->get_node())
```

<a id="sym-1629731"></a>

## boost::container::dtl::deque_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 186 · function

```
reference boost::container::dtl::deque_iterator::operator *() const
```

Границы Ctags · строки 186–187

```
187 Возвращает *this->m_cur
```

<a id="sym-1629732"></a>

## boost::container::dtl::deque_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 189 · function

```
pointer boost::container::dtl::deque_iterator::operator ->() const
```

Границы Ctags · строки 189–190

```
190 Возвращает this->m_cur
```

<a id="sym-1629733"></a>

## boost::container::dtl::deque_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 192 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD difference_type boost::container::dtl::deque_iterator::operator -(const deque_iterator & x) const
```

AST · строки 192–201

```
194 Если (!this->m_cur && !x.m_cur)
195   Возвращает 0
197 Объявляет — const difference_type block_size = m_last - m_first;
198 Вызывает BOOST_ASSERT(block_size)
199 Возвращает block_size * (this->m_node - x.m_node - 1) + (this->m_cur - this->m_first) + (x.m_last - x.m_cur)
```

<a id="sym-1629734"></a>

## boost::container::dtl::deque_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 203 · function

```
deque_iterator & boost::container::dtl::deque_iterator::operator ++()
```

Границы Ctags · строки 203–214

```
205 Вызывает BOOST_ASSERT(!!m_cur)
206 Операция — ++this->m_cur
207 Если (this->m_cur == this->m_last)
208   Объявляет — const difference_type block_size = m_last - m_first;
209   Вызывает BOOST_ASSERT(block_size)
210   Вызывает this->priv_set_node(this->m_node + 1, block_size)
211   Записывает в this->m_cur значение this->m_first
213 Возвращает *this
```

<a id="sym-1629735"></a>

## boost::container::dtl::deque_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 216 · function

```
deque_iterator boost::container::dtl::deque_iterator::operator ++(int)
```

Границы Ctags · строки 216–221

```
218 Объявляет — deque_iterator tmp(*this);
219 Операция — ++*this
220 Возвращает tmp
```

<a id="sym-1629736"></a>

## boost::container::dtl::deque_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 223 · function

```
deque_iterator & boost::container::dtl::deque_iterator::operator --()
```

Границы Ctags · строки 223–234

```
225 Вызывает BOOST_ASSERT(!!m_cur)
226 Если (this->m_cur == this->m_first)
227   Объявляет — const difference_type block_size = m_last - m_first;
228   Вызывает BOOST_ASSERT(block_size)
229   Вызывает this->priv_set_node(this->m_node - 1, block_size)
230   Записывает в this->m_cur значение this->m_last
232 Операция — --this->m_cur
233 Возвращает *this
```

<a id="sym-1629737"></a>

## boost::container::dtl::deque_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 236 · function

```
deque_iterator boost::container::dtl::deque_iterator::operator --(int)
```

Границы Ctags · строки 236–241

```
238 Объявляет — deque_iterator tmp(*this);
239 Операция — --*this
240 Возвращает tmp
```

<a id="sym-1629738"></a>

## boost::container::dtl::deque_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 243 · function

```
deque_iterator & boost::container::dtl::deque_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 243–262

```
245 Если (!n)
246   Возвращает *this
247 Вызывает BOOST_ASSERT(!!m_cur)
248 Объявляет — const difference_type offset = n + (this->m_cur - this->m_first);
249 Объявляет — const difference_type block_size = m_last - m_first;
250 Вызывает BOOST_ASSERT(block_size)
251 Если (offset >= 0 && offset < block_size)
252   Обновляет this->m_cur операцией += с difference_type(n)
253 Иначе
254   Объявляет — const difference_type node_offset = offset > 0 ? (offset / block_size) : (-difference_type((-offset - 1) / block_size) - 1);
257   Вызывает this->priv_set_node(this->m_node + node_offset, size_type(block_size))
258   Записывает в this->m_cur значение this->m_first + (offset - node_offset * block_size)
261 Возвращает *this
```

<a id="sym-1629739"></a>

## boost::container::dtl::deque_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 265 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD deque_iterator boost::container::dtl::deque_iterator::operator +(difference_type n) const
```

AST · строки 265–266

```
266 Объявляет — deque_iterator tmp(*this);
266 Возвращает tmp += n
```

<a id="sym-1629740"></a>

## boost::container::dtl::deque_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 269 · function

```
deque_iterator & boost::container::dtl::deque_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 269–270

```
270 Возвращает *this += -n
```

<a id="sym-1629741"></a>

## boost::container::dtl::deque_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 273 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD deque_iterator boost::container::dtl::deque_iterator::operator -(difference_type n) const
```

AST · строки 273–274

```
274 Объявляет — deque_iterator tmp(*this);
274 Возвращает tmp -= n
```

<a id="sym-1629742"></a>

## boost::container::dtl::deque_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 277 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::dtl::deque_iterator::operator [](difference_type n) const
```

AST · строки 277–278

```
278 Возвращает *(*this + n)
```

<a id="sym-1629743"></a>

## boost::container::dtl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 282 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator ==(const deque_iterator & l,const deque_iterator & r)
```

Результат определяет оператор == для левого операнда l.m_cur и правого операнда r.m_cur.

Границы Ctags · строки 282–283

```
283 Возвращает l.m_cur == r.m_cur
```

<a id="sym-1629744"></a>

## boost::container::dtl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 286 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator !=(const deque_iterator & l,const deque_iterator & r)
```

Результат определяет оператор != для левого операнда l.m_cur и правого операнда r.m_cur.

Границы Ctags · строки 286–287

```
287 Возвращает l.m_cur != r.m_cur
```

<a id="sym-1629745"></a>

## boost::container::dtl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 290 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator <(const deque_iterator & l,const deque_iterator & r)
```

Границы Ctags · строки 290–291

```
291 Возвращает (l.m_node == r.m_node) ? (l.m_cur < r.m_cur) : (l.m_node < r.m_node)
```

<a id="sym-1629746"></a>

## boost::container::dtl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 294 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator >(const deque_iterator & l,const deque_iterator & r)
```

Результат определяет оператор < для левого операнда r и правого операнда l.

Границы Ctags · строки 294–295

```
295 Возвращает r < l
```

<a id="sym-1629747"></a>

## boost::container::dtl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 298 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator <=(const deque_iterator & l,const deque_iterator & r)
```

Границы Ctags · строки 298–299

```
299 Возвращает !(r < l)
```

<a id="sym-1629748"></a>

## boost::container::dtl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 302 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator >=(const deque_iterator & l,const deque_iterator & r)
```

Границы Ctags · строки 302–303

```
303 Возвращает !(l < r)
```

<a id="sym-1629749"></a>

## boost::container::dtl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 306 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD deque_iterator boost::container::dtl::operator +(difference_type n,deque_iterator x)
```

AST · строки 306–307

```
307 Возвращает x += n
```

<a id="sym-1629750"></a>

## boost::container::dtl::deque_iterator::priv_set_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 309 · function

```
void boost::container::dtl::deque_iterator::priv_set_node(index_pointer new_node,size_type block_size)
```

AST · строки 309–310

```
310 Возвращает this->priv_set_node(new_node, difference_type(block_size))
```

<a id="sym-1629751"></a>

## boost::container::dtl::deque_iterator::priv_set_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 312 · function

```
void boost::container::dtl::deque_iterator::priv_set_node(index_pointer new_node,difference_type block_size)
```

AST · строки 312–317

```
314 Записывает в this->m_node значение new_node
315 Записывает в this->m_first значение *new_node
316 Записывает в this->m_last значение this->m_first + block_size
```

<a id="sym-1629752"></a>

## boost::container::deque_base::get_block_ssize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 816 · function

```
BOOST_CONSTEXPR val_alloc_diff boost::container::deque_base::get_block_ssize()
```

AST · строки 816–817

```
817 Возвращает val_alloc_diff((get_block_size()))
```

<a id="sym-1629753"></a>

## boost::container::deque_base::get_block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 819 · function

```
BOOST_CONSTEXPR size_type boost::container::deque_base::get_block_size()
```

Границы Ctags · строки 819–820

```
820 Возвращает deque_block_size<val_alloc_val, options_type::block_bytes, options_type::block_size>::value
```

<a id="sym-1629754"></a>

## boost::container::deque_base::priv_allocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 825 · function

```
val_alloc_ptr boost::container::deque_base::priv_allocate_node()
```

AST · строки 825–826

```
826 Возвращает this->alloc().allocate(get_block_size())
```

<a id="sym-1629755"></a>

## boost::container::deque_base::priv_deallocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 828 · function

```
void boost::container::deque_base::priv_deallocate_node(val_alloc_ptr p)
```

AST · строки 828–829

```
829 Вызывает this->alloc().deallocate(p, get_block_size())
```

<a id="sym-1629756"></a>

## boost::container::deque_base::priv_allocate_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 831 · function

```
ptr_alloc_ptr boost::container::deque_base::priv_allocate_map(size_type n)
```

AST · строки 831–832

```
832 Возвращает this->ptr_alloc().allocate(n)
```

<a id="sym-1629757"></a>

## boost::container::deque_base::priv_deallocate_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 834 · function

```
void boost::container::deque_base::priv_deallocate_map(ptr_alloc_ptr p,size_type n)
```

AST · строки 834–835

```
835 Вызывает this->ptr_alloc().deallocate(p, n)
```

<a id="sym-1629758"></a>

## boost::container::deque_base::deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 837 · function

```
boost::container::deque_base::deque_base(size_type num_elements,const allocator_type & a)
```

AST · строки 837–839

```
838 Инициализирует — : members_(a)
839 Вызывает this->priv_initialize_map(num_elements)
```

<a id="sym-1629759"></a>

## boost::container::deque_base::deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 841 · function

```
boost::container::deque_base::deque_base(const allocator_type & a)
```

AST · строки 841–843

```
842 Инициализирует — : members_(a)
843 Пустое тело функции.
```

<a id="sym-1629760"></a>

## boost::container::deque_base::deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 845 · function

```
boost::container::deque_base::deque_base()
```

AST · строки 845–847

```
846 Инициализирует — : members_()
847 Пустое тело функции.
```

<a id="sym-1629761"></a>

## boost::container::deque_base::deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 849 · function

```
boost::container::deque_base::deque_base(BOOST_RV_REF (deque_base)x)
```

AST · строки 849–852

```
850 Инициализирует — : members_( boost::move(x.ptr_alloc()) , boost::move(x.alloc()) )
852 Пустое тело функции.
```

<a id="sym-1629762"></a>

## boost::container::deque_base::~deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 854 · function

```
boost::container::deque_base::~deque_base()
```

AST · строки 854–860

```
856 Если (this->members_.m_map)
857   Вызывает this->priv_destroy_nodes(this->members_.m_start.m_node, this->members_.m_finish.m_node + 1)
858   Вызывает this->priv_deallocate_map(this->members_.m_map, this->members_.m_map_size)
```

<a id="sym-1629763"></a>

## boost::container::deque_base::deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 863 · prototype

```
boost::container::deque_base::deque_base(const deque_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629764"></a>

## boost::container::deque_base::swap_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 867 · function

```
void boost::container::deque_base::swap_members(deque_base & x)
```

AST · строки 867–873

```
869 Вызывает ::boost::adl_move_swap(this->members_.m_start, x.members_.m_start)
870 Вызывает ::boost::adl_move_swap(this->members_.m_finish, x.members_.m_finish)
871 Вызывает ::boost::adl_move_swap(this->members_.m_map, x.members_.m_map)
872 Вызывает ::boost::adl_move_swap(this->members_.m_map_size, x.members_.m_map_size)
```

<a id="sym-1629765"></a>

## boost::container::deque_base::priv_initialize_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 875 · function

```
void boost::container::deque_base::priv_initialize_map(size_type num_elements)
```

AST с фрагментами · строки 875–902

```
878 Объявляет — size_type num_nodes = num_elements / get_block_size() + 1;
880 Записывает в this->members_.m_map_size значение dtl::max_value((size_type) InitialMapSize, num_nodes + 2)
881 Записывает в this->members_.m_map значение this->priv_allocate_map(this->members_.m_map_size)
883 Объявляет — ptr_alloc_ptr nstart = this->members_.m_map + difference_type(this->members_.m_map_size - num_nodes) / 2;
884 Объявляет — ptr_alloc_ptr nfinish = nstart + difference_type(num_nodes);
886 Операция — BOOST_CONTAINER_TRY { this->priv_create_nodes(nstart, nfinish)
```

<a id="sym-1629766"></a>

## boost::container::deque_base::priv_create_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 904 · function

```
void boost::container::deque_base::priv_create_nodes(ptr_alloc_ptr nstart,ptr_alloc_ptr nfinish)
```

AST файла с фрагментами · строки 904–1194

```
906 Объявляет — ptr_alloc_ptr cur = nstart;
907 Операция — BOOST_CONTAINER_TRY { for (; cur < nfinish; ++cur) *cur = this->priv_allocate_node(); } BOOST_CONTAINER_CATCH(...){ this->priv_destroy_nodes(nstart, cur); BOOST_CONTAINER_RETHROW } BOOST_CONTAINER_CATCH_END } void priv_destroy_nodes(ptr_alloc_ptr nstart, ptr_alloc_ptr nfinish) BOOST_NOEXCEPT_OR_NOTHROW { for (ptr_alloc_ptr n = nstart; n < nfinish; ++n) this->priv_deallocate_node(*n); } void priv_clear_map() BOOST_NOEXCEPT_OR_NOTHROW { if (this->members_.m_map) { this->priv_destroy_nodes(this->members_.m_start.m_node, this->members_.m_finish.m_node + 1); this->priv_deallocate_map(this->members_.m_map, this->members_.m_map_size); this->members_.m_map = 0; this->members_.m_map_size = 0; this->members_.m_start = iterator(); this->members_.m_finish = this->members_.m_start; } } enum { InitialMapSize = 8 }; protected: struct members_holder : public ptr_alloc_t , public allocator_type { members_holder() : map_allocator_type(), allocator_type() , m_map(0), m_map_size(0) , m_start(), m_finish(m_start) {} explicit members_holder(const allocator_type &a) : map_allocator_type(a), allocator_type(a) , m_map(0), m_map_size(0) , m_start(), m_finish(m_start) {} template<class ValAllocConvertible, class PtrAllocConvertible> members_holder(BOOST_FWD_REF(PtrAllocConvertible) pa, BOOST_FWD_REF(ValAllocConvertible) va) : map_allocator_type(boost::forward<PtrAllocConvertible>(pa)) , allocator_type (boost::forward<ValAllocConvertible>(va)) , m_map(0), m_map_size(0) , m_start(), m_finish(m_start) {} ptr_alloc_ptr m_map; val_alloc_size m_map_size; iterator m_start; iterator m_finish; } members_; inline ptr_alloc_t &ptr_alloc() BOOST_NOEXCEPT_OR_NOTHROW { return members_; } inline const ptr_alloc_t &ptr_alloc() const BOOST_NOEXCEPT_OR_NOTHROW { return members_; } inline allocator_type &alloc() BOOST_NOEXCEPT_OR_NOTHROW { return members_; } inline const allocator_type &alloc() const BOOST_NOEXCEPT_OR_NOTHROW { return members_; } }; #endif //#ifndef BOOST_CONTAINER_DOXYGEN_INVOKED #ifdef BOOST_CONTAINER_DOXYGEN_INVOKED //! A double-ended queue is a sequence that supports random access to elements, constant time insertion //! and removal of elements at the end of the sequence, and linear time insertion and removal of elements in the middle. //! //! \tparam T The type of object that is stored in the deque //! \tparam A The allocator used for all internal memory management, use void //! for the default allocator //! \tparam Options A type produced from \c boost::container::deque_options. template <class T, class Allocator = void, class Options = void> #else template <class T, class Allocator, class Options> #endif class deque : protected deque_base<typename real_allocator<T, Allocator>::type, Options> { #ifndef BOOST_CONTAINER_DOXYGEN_INVOKED private: typedef deque_base<typename real_allocator<T, Allocator>::type, Options> Base; #endif //#ifndef BOOST_CONTAINER_DOXYGEN_INVOKED typedef typename real_allocator<T, Allocator>::type ValAllocator; typedef constant_iterator<T> c_it; public: ////////////////////////////////////////////// // // types // ////////////////////////////////////////////// typedef T value_type; typedef ValAllocator allocator_type; typedef typename ::boost::container::allocator_traits<ValAllocator>::pointer pointer; typedef typename ::boost::container::allocator_traits<ValAllocator>::const_pointer const_pointer; typedef typename ::boost::container::allocator_traits<ValAllocator>::reference reference; typedef typename ::boost::container::allocator_traits<ValAllocator>::const_reference const_reference; typedef typename ::boost::container::allocator_traits<ValAllocator>::size_type size_type; typedef typename ::boost::container::allocator_traits<ValAllocator>::difference_type difference_type; typedef BOOST_CONTAINER_IMPDEF(allocator_type) stored_allocator_type; typedef BOOST_CONTAINER_IMPDEF(typename Base::iterator) iterator; typedef BOOST_CONTAINER_IMPDEF(typename Base::const_iterator) const_iterator; typedef BOOST_CONTAINER_IMPDEF(boost::container::reverse_iterator<iterator>) reverse_iterator; typedef BOOST_CONTAINER_IMPDEF(boost::container::reverse_iterator<const_iterator>) const_reverse_iterator; #ifndef BOOST_CONTAINER_DOXYGEN_INVOKED private: // Internal typedefs //`allocator_type::value_type` must match container's `value type`. If this
   //assertion fails, please review your allocator definition. 
   BOOST_CONTAINER_STATIC_ASSERT((dtl::is_same<value_type, typename allocator_traits<ValAllocator>::value_type>::value));

   BOOST_COPYABLE_AND_MOVABLE(deque)
   typedef typename Base::ptr_alloc_ptr index_pointer;
   typedef allocator_traits<ValAllocator>                  allocator_traits_type;

   #endif   //#ifndef BOOST_CONTAINER_DOXYGEN_INVOKED

   using Base::get_block_ssize;

   public:

   using Base::get_block_size;


   //////////////////////////////////////////////
   //
   //          construct/copy/destroy
   //
   //////////////////////////////////////////////

   //! <b>Effects</b>: Default constructors a deque.
   //!
   //! <b>Throws</b>: If allocator_type's default constructor throws. //! //! <b>Complexity</b>: Constant. inline deque() BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<ValAllocator>::value) : Base() {} //! <b>Effects</b>: Constructs a deque taking the allocator as parameter. //! //! <b>Throws</b>: Nothing //! //! <b>Complexity</b>: Constant. inline explicit deque(const allocator_type& a) BOOST_NOEXCEPT_OR_NOTHROW : Base(a) {} //! <b>Effects</b>: Constructs a deque //! and inserts n value initialized values. //! //! <b>Throws</b>: If allocator_type's default constructor
   //!   throws or T's value initialization throws. //! //! <b>Complexity</b>: Linear to n. inline explicit deque(size_type n) : Base(n, allocator_type()) { dtl::insert_value_initialized_n_proxy<ValAllocator> proxy; proxy.uninitialized_copy_n_and_update(this->alloc(), this->begin(), n); //deque_base will deallocate in case of exception... } //! <b>Effects</b>: Constructs a deque //! and inserts n default initialized values. //! //! <b>Throws</b>: If allocator_type's default constructor
   //!   throws or T's default initialization or copy constructor throws. //! //! <b>Complexity</b>: Linear to n. //! //! <b>Note</b>: Non-standard extension inline deque(size_type n, default_init_t) : Base(n, allocator_type()) { dtl::insert_default_initialized_n_proxy<ValAllocator> proxy; proxy.uninitialized_copy_n_and_update(this->alloc(), this->begin(), n); //deque_base will deallocate in case of exception... } //! <b>Effects</b>: Constructs a deque that will use a copy of allocator a //! and inserts n value initialized values. //! //! <b>Throws</b>: If allocator_type's default constructor
   //!   throws or T's value initialization throws. //! //! <b>Complexity</b>: Linear to n. inline explicit deque(size_type n, const allocator_type &a) : Base(n, a) { dtl::insert_value_initialized_n_proxy<ValAllocator> proxy; proxy.uninitialized_copy_n_and_update(this->alloc(), this->begin(), n); //deque_base will deallocate in case of exception... } //! <b>Effects</b>: Constructs a deque that will use a copy of allocator a //! and inserts n default initialized values. //! //! <b>Throws</b>: If allocator_type's default constructor
   //!   throws or T's default initialization or copy constructor throws. //! //! <b>Complexity</b>: Linear to n. //! //! <b>Note</b>: Non-standard extension inline deque(size_type n, default_init_t, const allocator_type &a) : Base(n, a) { dtl::insert_default_initialized_n_proxy<ValAllocator> proxy; proxy.uninitialized_copy_n_and_update(this->alloc(), this->begin(), n); //deque_base will deallocate in case of exception... } //! <b>Effects</b>: Constructs a deque that will use a copy of allocator a //! and inserts n copies of value. //! //! <b>Throws</b>: If allocator_type's default constructor
   //!   throws or T's copy constructor throws. //! //! <b>Complexity</b>: Linear to n. inline deque(size_type n, const value_type& value) : Base(n, allocator_type()) { this->priv_fill_initialize(value); } //! <b>Effects</b>: Constructs a deque that will use a copy of allocator a //! and inserts n copies of value. //! //! <b>Throws</b>: If allocator_type's default constructor
   //!   throws or T's copy constructor throws. //! //! <b>Complexity</b>: Linear to n. inline deque(size_type n, const value_type& value, const allocator_type& a) : Base(n, a) { this->priv_fill_initialize(value); } //! <b>Effects</b>: Constructs a deque that will use a copy of allocator a //! and inserts a copy of the range [first, last) in the deque. //! //! <b>Throws</b>: If allocator_type's default constructor
   //!   throws or T's constructor taking a dereferenced InIt throws. //! //! <b>Complexity</b>: Linear to the range [first, last). template <class InIt> inline deque(InIt first, InIt last #if !defined(BOOST_CONTAINER_DOXYGEN_INVOKED) , typename dtl::disable_if_convertible <InIt, size_type>::type * = 0 #endif ) : Base(allocator_type()) { this->priv_range_initialize(first, last); } //! <b>Effects</b>: Constructs a deque that will use a copy of allocator a //! and inserts a copy of the range [first, last) in the deque. //! //! <b>Throws</b>: If allocator_type's default constructor
   //!   throws or T's constructor taking a dereferenced InIt throws. //! //! <b>Complexity</b>: Linear to the range [first, last). template <class InIt> inline deque(InIt first, InIt last, const allocator_type& a #if !defined(BOOST_CONTAINER_DOXYGEN_INVOKED) , typename dtl::disable_if_convertible <InIt, size_type>::type * = 0 #endif ) : Base(a) { this->priv_range_initialize(first, last)
```

<a id="sym-1629767"></a>

## boost::container::deque_base::priv_destroy_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 918 · function

```
void boost::container::deque_base::priv_destroy_nodes(ptr_alloc_ptr nstart,ptr_alloc_ptr nfinish)
```

AST · строки 918–922

```
920 Цикл — for (ptr_alloc_ptr n = nstart; n < nfinish; ++n)
921   Вызывает this->priv_deallocate_node(*n)
```

<a id="sym-1629768"></a>

## boost::container::deque_base::priv_clear_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 924 · function

```
void boost::container::deque_base::priv_clear_map()
```

Границы Ctags · строки 924–934

```
926 Если (this->members_.m_map)
927   Вызывает this->priv_destroy_nodes(this->members_.m_start.m_node, this->members_.m_finish.m_node + 1)
928   Вызывает this->priv_deallocate_map(this->members_.m_map, this->members_.m_map_size)
929   Записывает в this->members_.m_map значение 0
930   Записывает в this->members_.m_map_size значение 0
931   Записывает в this->members_.m_start значение iterator()
932   Записывает в this->members_.m_finish значение this->members_.m_start
```

<a id="sym-1629769"></a>

## boost::container::deque_base::members_holder::members_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 943 · function

```
boost::container::deque_base::members_holder::members_holder()
```

AST · строки 943–947

```
944 Инициализирует — : map_allocator_type(), allocator_type() , m_map(0), m_map_size(0) , m_start(), m_finish(m_start)
947 Пустое тело функции.
```

<a id="sym-1629770"></a>

## boost::container::deque_base::members_holder::members_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 949 · function

```
boost::container::deque_base::members_holder::members_holder(const allocator_type & a)
```

AST · строки 949–953

```
950 Инициализирует — : map_allocator_type(a), allocator_type(a) , m_map(0), m_map_size(0) , m_start(), m_finish(m_start)
953 Пустое тело функции.
```

<a id="sym-1629771"></a>

## boost::container::deque_base::members_holder::members_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 956 · function

```
boost::container::deque_base::members_holder::members_holder(BOOST_FWD_REF (PtrAllocConvertible)pa,BOOST_FWD_REF (ValAllocConvertible)va)
```

Границы Ctags · строки 956–961

```
961 Пустое тело функции.
```

<a id="sym-1629772"></a>

## boost::container::deque_base::ptr_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 969 · function

```
ptr_alloc_t & boost::container::deque_base::ptr_alloc()
```

Границы Ctags · строки 969–970

```
970 Возвращает members_
```

<a id="sym-1629773"></a>

## boost::container::deque_base::ptr_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 972 · function

```
const ptr_alloc_t & boost::container::deque_base::ptr_alloc() const
```

Границы Ctags · строки 972–973

```
973 Возвращает members_
```

<a id="sym-1629774"></a>

## boost::container::deque_base::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 975 · function

```
allocator_type & boost::container::deque_base::alloc()
```

Границы Ctags · строки 975–976

```
976 Возвращает members_
```

<a id="sym-1629775"></a>

## boost::container::deque_base::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 978 · function

```
const allocator_type & boost::container::deque_base::alloc() const
```

Границы Ctags · строки 978–979

```
979 Возвращает members_
```

<a id="sym-1629776"></a>

## boost::container::deque::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1059 · function

```
deque () boost::container::deque::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<ValAllocator>::value)
```

AST · строки 1059–1061

```
1060 Инициализирует — : Base()
1061 Пустое тело функции.
```

<a id="sym-1629777"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1068 · function

```
boost::container::deque::deque(const allocator_type & a)
```

AST · строки 1068–1070

```
1069 Инициализирует — : Base(a)
1070 Пустое тело функции.
```

<a id="sym-1629778"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1079 · function

```
boost::container::deque::deque(size_type n)
```

AST · строки 1079–1085

```
1080 Инициализирует — : Base(n, allocator_type())
1082 Объявляет — dtl::insert_value_initialized_n_proxy<ValAllocator> proxy;
1083 Вызывает proxy.uninitialized_copy_n_and_update(this->alloc(), this->begin(), n)
```

<a id="sym-1629779"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1096 · function

```
boost::container::deque::deque(size_type n,default_init_t)
```

AST · строки 1096–1102

```
1097 Инициализирует — : Base(n, allocator_type())
1099 Объявляет — dtl::insert_default_initialized_n_proxy<ValAllocator> proxy;
1100 Вызывает proxy.uninitialized_copy_n_and_update(this->alloc(), this->begin(), n)
```

<a id="sym-1629780"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1111 · function

```
boost::container::deque::deque(size_type n,const allocator_type & a)
```

AST · строки 1111–1117

```
1112 Инициализирует — : Base(n, a)
1114 Объявляет — dtl::insert_value_initialized_n_proxy<ValAllocator> proxy;
1115 Вызывает proxy.uninitialized_copy_n_and_update(this->alloc(), this->begin(), n)
```

<a id="sym-1629781"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1128 · function

```
boost::container::deque::deque(size_type n,default_init_t,const allocator_type & a)
```

AST · строки 1128–1134

```
1129 Инициализирует — : Base(n, a)
1131 Объявляет — dtl::insert_default_initialized_n_proxy<ValAllocator> proxy;
1132 Вызывает proxy.uninitialized_copy_n_and_update(this->alloc(), this->begin(), n)
```

<a id="sym-1629782"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1143 · function

```
boost::container::deque::deque(size_type n,const value_type & value)
```

AST · строки 1143–1145

```
1144 Инициализирует — : Base(n, allocator_type())
1145 Вызывает this->priv_fill_initialize(value)
```

<a id="sym-1629783"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1154 · function

```
boost::container::deque::deque(size_type n,const value_type & value,const allocator_type & a)
```

AST · строки 1154–1156

```
1155 Инициализирует — : Base(n, a)
1156 Вызывает this->priv_fill_initialize(value)
```

<a id="sym-1629784"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1166 · function

```
boost::container::deque::deque(InIt first,InIt last,typename dtl::disable_if_convertible<InIt,size_type>::type * =0)
```

Передаёт управление this->priv_range_initialize с аргументами first, last. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1166–1175

```
1174 Вызывает this->priv_range_initialize(first, last)
```

<a id="sym-1629785"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1185 · function

```
boost::container::deque::deque(InIt first,InIt last,const allocator_type & a,typename dtl::disable_if_convertible<InIt,size_type>::type * =0)
```

Передаёт управление this->priv_range_initialize с аргументами first, last. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1185–1194

```
1193 Вызывает this->priv_range_initialize(first, last)
```

<a id="sym-1629786"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1204 · function

```
boost::container::deque::deque(std::initializer_list<value_type> il,const allocator_type & a=allocator_type ())
```

AST · строки 1204–1208

```
1205 Инициализирует — : Base(a)
1207 Вызывает this->priv_range_initialize(il.begin(), il.end())
```

<a id="sym-1629787"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1216 · function

```
boost::container::deque::deque(const deque & x)
```

AST · строки 1216–1224

```
1217 Инициализирует — : Base(allocator_traits_type::select_on_container_copy_construction(x.alloc()))
1219 Если (x.size())
1220   Вызывает this->priv_initialize_map(x.size())
1221   Вызывает boost::container::uninitialized_copy_alloc (this->alloc(), x.begin(), x.end(), this->members_.m_start)
```

<a id="sym-1629788"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1231 · function

```
boost::container::deque::deque(BOOST_RV_REF (deque)x)
```

Передаёт управление this->swap_members с аргументами x. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1231–1233

```
1233 Вызывает this->swap_members(x)
```

<a id="sym-1629789"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1243 · function

```
boost::container::deque::deque(const deque & x,const allocator_type & a)
```

AST · строки 1243–1251

```
1244 Инициализирует — : Base(a)
1246 Если (x.size())
1247   Вызывает this->priv_initialize_map(x.size())
1248   Вызывает boost::container::uninitialized_copy_alloc (this->alloc(), x.begin(), x.end(), this->members_.m_start)
```

<a id="sym-1629790"></a>

## boost::container::deque::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1260 · function

```
boost::container::deque::deque(BOOST_RV_REF (deque)x,const allocator_type & a)
```

Границы Ctags · строки 1260–1274

```
1263 Если (x.alloc() == a)
1264   Вызывает this->swap_members(x)
1266 Иначе
1267   Если (x.size())
1268     Вызывает this->priv_initialize_map(x.size())
1269     Вызывает boost::container::uninitialized_copy_alloc ( this->alloc(), boost::make_move_iterator(x.begin()) , boost::make_move_iterator(x.end()), this->members_.m_start)
```

<a id="sym-1629791"></a>

## boost::container::deque::~deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1282 · function

```
boost::container::deque::~deque()
```

Передаёт управление this->priv_destroy_range с аргументами this->members_.m_start, this->members_.m_finish. Сам вызов записан как отдельная инструкция.

AST · строки 1282–1285

```
1284 Вызывает this->priv_destroy_range(this->members_.m_start, this->members_.m_finish)
```

<a id="sym-1629792"></a>

## boost::container::deque::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1295 · function

```
deque & boost::container::deque::operator =(BOOST_COPY_ASSIGN_REF (deque)x)
```

Границы Ctags · строки 1295–1311

```
1297 Если (BOOST_LIKELY(&x != this))
1298   Объявляет — allocator_type &this_alloc = this->alloc();
1299   Объявляет — const allocator_type &x_alloc = x.alloc();
1300   Объявляет — dtl::bool_<allocator_traits_type:: propagate_on_container_copy_assignment::value> flag;
1302   Если (flag && this_alloc != x_alloc)
1303     Вызывает this->clear()
1304     Вызывает this->shrink_to_fit()
1306   Вызывает dtl::assign_alloc(this->alloc(), x.alloc(), flag)
1307   Вызывает dtl::assign_alloc(this->ptr_alloc(), x.ptr_alloc(), flag)
1308   Вызывает this->assign(x.cbegin(), x.cend())
1310 Возвращает *this
```

<a id="sym-1629793"></a>

## boost::container::deque::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1321 · function

```
deque & boost::container::deque::operator =(BOOST_RV_REF (deque)x)
```

Границы Ctags · строки 1321–1335

```
1325 Если (BOOST_LIKELY(this != &x))
1328   Объявляет — const bool can_steal_resources_alloc = allocator_traits_type::propagate_on_container_move_assignment::value || allocator_traits_type::is_always_equal::value;
1331   Объявляет — dtl::bool_<can_steal_resources_alloc> flag;
1332   Вызывает this->priv_move_assign(boost::move(x), flag)
1334 Возвращает *this
```

<a id="sym-1629794"></a>

## boost::container::deque::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1346 · function

```
deque & boost::container::deque::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 1346–1350

```
1348 Вызывает this->assign(il.begin(), il.end())
1349 Возвращает *this
```

<a id="sym-1629795"></a>

## boost::container::deque::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1358 · function

```
void boost::container::deque::assign(size_type n,const T & val)
```

AST · строки 1358–1361

```
1360 Вызывает this->assign(c_it(val, n), c_it())
```

<a id="sym-1629796"></a>

## boost::container::deque::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1370 · function

```
void boost::container::deque::assign(InIt first,InIt last,typename dtl::disable_if_or<void,dtl::is_convertible<InIt,size_type>,dtl::is_not_input_iterator<InIt>>::type * =0)
```

Границы Ctags · строки 1370–1390

```
1380 Объявляет — iterator cur = this->begin();
1381 Цикл — for ( ; first != last && cur != end(); ++cur, ++first)
1382   Записывает в *cur значение *first
1384 Если (first == last)
1385   Вызывает this->erase(cur, this->cend())
1387 Иначе
1388   Вызывает this->insert(this->cend(), first, last)
```

<a id="sym-1629797"></a>

## boost::container::deque::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1394 · function

```
void boost::container::deque::assign(FwdIt first,FwdIt last,typename dtl::disable_if_or<void,dtl::is_convertible<FwdIt,size_type>,dtl::is_input_iterator<FwdIt>>::type * =0)
```

AST · строки 1394–1412

```
1402 Объявляет — const size_type len = boost::container::iterator_udistance(first, last);
1403 Если (len > size())
1404   Объявляет — FwdIt mid = first;
1405   Вызывает boost::container::iterator_uadvance(mid, this->size())
1406   Вызывает boost::container::copy(first, mid, begin())
1407   Вызывает this->insert(this->cend(), mid, last)
1409 Иначе
1410   Вызывает this->erase(boost::container::copy(first, last, this->begin()), cend())
```

<a id="sym-1629798"></a>

## boost::container::deque::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1422 · function

```
void boost::container::deque::assign(std::initializer_list<value_type> il)
```

AST · строки 1422–1423

```
1423 Вызывает this->assign(il.begin(), il.end())
```

<a id="sym-1629799"></a>

## boost::container::deque::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1432 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::deque::get_allocator() const
```

Возвращает результат Base::alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1432–1433

```
1433 Возвращает Base::alloc()
```

<a id="sym-1629800"></a>

## boost::container::deque::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1443 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const stored_allocator_type & boost::container::deque::get_stored_allocator() const
```

Возвращает результат Base::alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1443–1444

```
1444 Возвращает Base::alloc()
```

<a id="sym-1629801"></a>

## boost::container::deque::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1460 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stored_allocator_type & boost::container::deque::get_stored_allocator()
```

Возвращает результат Base::alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1460–1461

```
1461 Возвращает Base::alloc()
```

<a id="sym-1629802"></a>

## boost::container::deque::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1469 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::deque::begin()
```

Границы Ctags · строки 1469–1470

```
1470 Возвращает this->members_.m_start
```

<a id="sym-1629803"></a>

## boost::container::deque::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1478 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::deque::begin() const
```

Границы Ctags · строки 1478–1479

```
1479 Возвращает this->members_.m_start
```

<a id="sym-1629804"></a>

## boost::container::deque::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1487 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::deque::end()
```

Границы Ctags · строки 1487–1488

```
1488 Возвращает this->members_.m_finish
```

<a id="sym-1629805"></a>

## boost::container::deque::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1496 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::deque::end() const
```

Границы Ctags · строки 1496–1497

```
1497 Возвращает this->members_.m_finish
```

<a id="sym-1629806"></a>

## boost::container::deque::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1506 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::deque::rbegin()
```

Возвращает результат reverse_iterator с аргументами this->members_.m_finish. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1506–1507

```
1507 Возвращает reverse_iterator(this->members_.m_finish)
```

<a id="sym-1629807"></a>

## boost::container::deque::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1516 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::deque::rbegin() const
```

Возвращает результат const_reverse_iterator с аргументами this->members_.m_finish. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1516–1517

```
1517 Возвращает const_reverse_iterator(this->members_.m_finish)
```

<a id="sym-1629808"></a>

## boost::container::deque::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1526 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::deque::rend()
```

Возвращает результат reverse_iterator с аргументами this->members_.m_start. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1526–1527

```
1527 Возвращает reverse_iterator(this->members_.m_start)
```

<a id="sym-1629809"></a>

## boost::container::deque::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1536 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::deque::rend() const
```

Возвращает результат const_reverse_iterator с аргументами this->members_.m_start. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1536–1537

```
1537 Возвращает const_reverse_iterator(this->members_.m_start)
```

<a id="sym-1629810"></a>

## boost::container::deque::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1545 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::deque::cbegin() const
```

Границы Ctags · строки 1545–1546

```
1546 Возвращает this->members_.m_start
```

<a id="sym-1629811"></a>

## boost::container::deque::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1554 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::deque::cend() const
```

Границы Ctags · строки 1554–1555

```
1555 Возвращает this->members_.m_finish
```

<a id="sym-1629812"></a>

## boost::container::deque::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1564 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::deque::crbegin() const
```

Возвращает результат const_reverse_iterator с аргументами this->members_.m_finish. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1564–1565

```
1565 Возвращает const_reverse_iterator(this->members_.m_finish)
```

<a id="sym-1629813"></a>

## boost::container::deque::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1574 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::deque::crend() const
```

Возвращает результат const_reverse_iterator с аргументами this->members_.m_start. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1574–1575

```
1575 Возвращает const_reverse_iterator(this->members_.m_start)
```

<a id="sym-1629814"></a>

## boost::container::deque::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1589 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::deque::empty() const
```

Результат определяет оператор == для левого операнда this->members_.m_finish и правого операнда this->members_.m_start.

Границы Ctags · строки 1589–1590

```
1590 Возвращает this->members_.m_finish == this->members_.m_start
```

<a id="sym-1629815"></a>

## boost::container::deque::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1598 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::deque::size() const
```

Возвращает результат size_type с аргументами this->members_.m_finish - this->members_.m_start. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1598–1599

```
1599 Возвращает size_type(this->members_.m_finish - this->members_.m_start)
```

<a id="sym-1629816"></a>

## boost::container::deque::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1607 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::deque::max_size() const
```

Границы Ctags · строки 1607–1608

```
1608 Возвращает allocator_traits_type::max_size(this->alloc())
```

<a id="sym-1629817"></a>

## boost::container::deque::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1616 · function

```
void boost::container::deque::resize(size_type new_size)
```

AST · строки 1616–1626

```
1618 Объявляет — const size_type len = size();
1619 Если (new_size < len)
1620   Вызывает this->priv_erase_last_n(len - new_size)
1621 Иначе
1622   Объявляет — const size_type n = new_size - this->size();
1623   Объявляет — dtl::insert_value_initialized_n_proxy<ValAllocator> proxy;
1624   Вызывает priv_insert_back_aux_impl(n, proxy)
```

<a id="sym-1629818"></a>

## boost::container::deque::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1636 · function

```
void boost::container::deque::resize(size_type new_size,default_init_t)
```

AST · строки 1636–1646

```
1638 Объявляет — const size_type len = size();
1639 Если (new_size < len)
1640   Вызывает this->priv_erase_last_n(len - new_size)
1641 Иначе
1642   Объявляет — const size_type n = new_size - this->size();
1643   Объявляет — dtl::insert_default_initialized_n_proxy<ValAllocator> proxy;
1644   Вызывает priv_insert_back_aux_impl(n, proxy)
```

<a id="sym-1629819"></a>

## boost::container::deque::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1654 · function

```
void boost::container::deque::resize(size_type new_size,const value_type & x)
```

AST · строки 1654–1661

```
1656 Объявляет — const size_type len = size();
1657 Если (new_size < len)
1658   Вызывает this->erase(this->members_.m_start + difference_type(new_size), this->members_.m_finish)
1659 Иначе
1660   Вызывает this->insert(this->members_.m_finish, new_size - len, x)
```

<a id="sym-1629820"></a>

## boost::container::deque::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1669 · function

```
void boost::container::deque::shrink_to_fit()
```

AST · строки 1669–1678

```
1675 Если (this->empty())
1676   Вызывает this->priv_clear_map()
```

<a id="sym-1629821"></a>

## boost::container::deque::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1695 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::deque::front()
```

Границы Ctags · строки 1695–1699

```
1697 Вызывает BOOST_ASSERT(!this->empty())
1698 Возвращает *this->members_.m_start
```

<a id="sym-1629822"></a>

## boost::container::deque::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1710 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::deque::front() const
```

Границы Ctags · строки 1710–1714

```
1712 Вызывает BOOST_ASSERT(!this->empty())
1713 Возвращает *this->members_.m_start
```

<a id="sym-1629823"></a>

## boost::container::deque::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1725 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::deque::back()
```

Границы Ctags · строки 1725–1729

```
1727 Вызывает BOOST_ASSERT(!this->empty())
1728 Возвращает *(end()-1)
```

<a id="sym-1629824"></a>

## boost::container::deque::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1740 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::deque::back() const
```

Границы Ctags · строки 1740–1744

```
1742 Вызывает BOOST_ASSERT(!this->empty())
1743 Возвращает *(cend()-1)
```

<a id="sym-1629825"></a>

## boost::container::deque::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1755 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::deque::operator [](size_type n)
```

Границы Ctags · строки 1755–1759

```
1757 Вызывает BOOST_ASSERT(this->size() > n)
1758 Возвращает this->members_.m_start[difference_type(n)]
```

<a id="sym-1629826"></a>

## boost::container::deque::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1770 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::deque::operator [](size_type n) const
```

AST · строки 1770–1774

```
1772 Вызывает BOOST_ASSERT(this->size() > n)
1773 Возвращает this->members_.m_start[difference_type(n)]
```

<a id="sym-1629827"></a>

## boost::container::deque::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1788 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::deque::nth(size_type n)
```

Границы Ctags · строки 1788–1792

```
1790 Вызывает BOOST_ASSERT(this->size() >= n)
1791 Возвращает iterator(this->begin()+difference_type(n))
```

<a id="sym-1629828"></a>

## boost::container::deque::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1806 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::deque::nth(size_type n) const
```

Границы Ctags · строки 1806–1810

```
1808 Вызывает BOOST_ASSERT(this->size() >= n)
1809 Возвращает const_iterator(this->cbegin()+difference_type(n))
```

<a id="sym-1629829"></a>

## boost::container::deque::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1823 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::deque::index_of(iterator p)
```

Возвращает результат this->priv_index_of с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1823–1827

```
1826 Возвращает this->priv_index_of(p)
```

<a id="sym-1629830"></a>

## boost::container::deque::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1840 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::deque::index_of(const_iterator p) const
```

Возвращает результат this->priv_index_of с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1840–1844

```
1843 Возвращает this->priv_index_of(p)
```

<a id="sym-1629831"></a>

## boost::container::deque::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1855 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::deque::at(size_type n)
```

AST · строки 1855–1859

```
1857 Вызывает this->priv_throw_if_out_of_range(n)
1858 Возвращает (*this)[n]
```

<a id="sym-1629832"></a>

## boost::container::deque::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1870 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::deque::at(size_type n) const
```

AST · строки 1870–1874

```
1872 Вызывает this->priv_throw_if_out_of_range(n)
1873 Возвращает (*this)[n]
```

<a id="sym-1629833"></a>

## boost::container::deque::emplace_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1893 · function

```
reference boost::container::deque::emplace_front(BOOST_FWD_REF (Args)...args)
```

AST · строки 1893–1908

```
1895 Если (this->priv_push_front_simple_available())
1896   Объявляет — reference r = *this->priv_push_front_simple_pos();
1897   Вызывает allocator_traits_type::construct ( this->alloc() , this->priv_push_front_simple_pos() , boost::forward<Args>(args)...)
1901   Вызывает this->priv_push_front_simple_commit()
1902   Возвращает r
1904 Иначе
1905   Операция — typedef dtl::insert_nonmovable_emplace_proxy<ValAllocator, Args...> type;
1906   Возвращает *this->priv_insert_front_aux_impl(1, type(boost::forward<Args>(args)...))
```

<a id="sym-1629834"></a>

## boost::container::deque::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1919 · function

```
reference boost::container::deque::emplace_back(BOOST_FWD_REF (Args)...args)
```

AST · строки 1919–1934

```
1921 Если (this->priv_push_back_simple_available())
1922   Объявляет — reference r = *this->priv_push_back_simple_pos();
1923   Вызывает allocator_traits_type::construct ( this->alloc() , this->priv_push_back_simple_pos() , boost::forward<Args>(args)...)
1927   Вызывает this->priv_push_back_simple_commit()
1928   Возвращает r
1930 Иначе
1931   Операция — typedef dtl::insert_nonmovable_emplace_proxy<ValAllocator, Args...> type;
1932   Возвращает *this->priv_insert_back_aux_impl(1, type(boost::forward<Args>(args)...))
```

<a id="sym-1629835"></a>

## boost::container::deque::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 1946 · function

```
iterator boost::container::deque::emplace(const_iterator p,BOOST_FWD_REF (Args)...args)
```

AST · строки 1946–1961

```
1948 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(p))
1949 Если (p == this->cbegin())
1950   Вызывает this->emplace_front(boost::forward<Args>(args)...)
1951   Возвращает this->begin()
1953 Иначе
1953   Если (p == this->cend())
1954     Вызывает this->emplace_back(boost::forward<Args>(args)...)
1955     Возвращает (this->end()-1)
1957   Иначе
1958     Операция — typedef dtl::insert_emplace_proxy<ValAllocator, Args...> type;
1959     Возвращает this->priv_insert_aux_impl(p, 1, type(boost::forward<Args>(args)...))
```

<a id="sym-1629836"></a>

## boost::container::deque::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2019 · prototype

```
boost::container::deque::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_DEQUE_EMPLACE_CODE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1629837"></a>

## boost::container::deque::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2039 · prototype

```
void boost::container::deque::push_front(T && x)
```

Комментарий исходника

```
! <b>Effects</b>: Constructs a new element in the front of the deque
!   and moves the resources of x to this new element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: Amortized constant time.
```

<a id="sym-1629838"></a>

## boost::container::deque::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2051 · prototype

```
void boost::container::deque::push_back(const T & x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a copy of x at the end of the deque.
!
! <b>Throws</b>: If memory allocation throws or
!   T's copy constructor throws.
!
! <b>Complexity</b>: Amortized constant time.
```

<a id="sym-1629839"></a>

## boost::container::deque::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2059 · prototype

```
void boost::container::deque::push_back(T && x)
```

Комментарий исходника

```
! <b>Effects</b>: Constructs a new element in the end of the deque
!   and moves the resources of x to this new element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: Amortized constant time.
```

<a id="sym-1629840"></a>

## boost::container::deque::BOOST_MOVE_CONVERSION_AWARE_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2061 · prototype

```
boost::container::deque::BOOST_MOVE_CONVERSION_AWARE_CATCH(push_back,T,void,priv_push_back)
```

[Одноимённые определения макроса](macros.md#macro-106)

<a id="sym-1629841"></a>

## boost::container::deque::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2088 · prototype

```
iterator boost::container::deque::insert(const_iterator p,T && x)
```

Комментарий исходника

```
! <b>Requires</b>: p must be a valid iterator of *this.
!
! <b>Effects</b>: Insert a new element before p with x's resources.
!
! <b>Returns</b>: an iterator to the inserted element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: If p is end(), amortized constant time
!   Linear time otherwise.
```

<a id="sym-1629842"></a>

## boost::container::deque::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2102 · function

```
iterator boost::container::deque::insert(const_iterator pos,size_type n,const value_type & x)
```

AST · строки 2102–2106

```
2105 Возвращает this->insert(pos, c_it(x, n), c_it())
```

<a id="sym-1629843"></a>

## boost::container::deque::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2119 · function

```
iterator boost::container::deque::insert(const_iterator pos,InIt first,InIt last,typename dtl::disable_if_or<void,dtl::is_convertible<InIt,size_type>,dtl::is_not_input_iterator<InIt>>::type * =0)
```

Границы Ctags · строки 2119–2138

```
2129 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(pos))
2130 Объявляет — size_type n = 0;
2131 Объявляет — iterator it(pos.unconst());
2132 Цикл — for(;first != last; ++first, ++n)
2133   Записывает в it значение this->emplace(it, *first)
2134   Операция — ++it
2136 Обновляет it операцией -= с difference_type(n)
2137 Возвращает it
```

<a id="sym-1629844"></a>

## boost::container::deque::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2151 · function

```
iterator boost::container::deque::insert(const_iterator pos,std::initializer_list<value_type> il)
```

AST · строки 2151–2155

```
2154 Возвращает insert(pos, il.begin(), il.end())
```

<a id="sym-1629845"></a>

## boost::container::deque::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2160 · function

```
iterator boost::container::deque::insert(const_iterator p,FwdIt first,FwdIt last,typename dtl::disable_if_or<void,dtl::is_convertible<FwdIt,size_type>,dtl::is_input_iterator<FwdIt>>::type * =0)
```

Границы Ctags · строки 2160–2173

```
2170 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(p))
2171 Объявляет — dtl::insert_range_proxy<ValAllocator, FwdIt> proxy(first);
2172 Возвращает priv_insert_aux_impl(p, boost::container::iterator_udistance(first, last), proxy)
```

<a id="sym-1629846"></a>

## boost::container::deque::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2181 · function

```
void boost::container::deque::pop_front()
```

Границы Ctags · строки 2181–2193

```
2183 Вызывает BOOST_ASSERT(!this->empty())
2184 Если (this->members_.m_start.m_cur != this->members_.m_start.get_last() - 1)
2185   Вызывает allocator_traits_type::destroy ( this->alloc() , boost::movelib::to_raw_pointer(this->members_.m_start.m_cur) )
2189   Операция — ++this->members_.m_start.m_cur
2191 Иначе
2192   Вызывает this->priv_pop_front_aux()
```

<a id="sym-1629847"></a>

## boost::container::deque::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2200 · function

```
void boost::container::deque::pop_back()
```

Границы Ctags · строки 2200–2212

```
2202 Вызывает BOOST_ASSERT(!this->empty())
2203 Если (this->members_.m_finish.m_cur != this->members_.m_finish.get_first())
2204   Операция — --this->members_.m_finish.m_cur
2205   Вызывает allocator_traits_type::destroy ( this->alloc() , boost::movelib::to_raw_pointer(this->members_.m_finish.m_cur) )
2210 Иначе
2211   Вызывает this->priv_pop_back_aux()
```

<a id="sym-1629848"></a>

## boost::container::deque::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2222 · function

```
iterator boost::container::deque::erase(const_iterator pos)
```

AST · строки 2222–2237

```
2224 Вызывает BOOST_ASSERT(this->priv_in_range(pos))
2225 Объявляет — iterator next = pos.unconst();
2226 Операция — ++next
2227 Объявляет — size_type index = size_type(pos - this->members_.m_start);
2228 Если (index < (this->size()/2))
2229   Вызывает boost::container::move_backward(this->begin(), pos.unconst(), next)
2230   Вызывает pop_front()
2232 Иначе
2233   Вызывает boost::container::move(next, this->end(), pos.unconst())
2234   Вызывает pop_back()
2236 Возвращает this->members_.m_start + difference_type(index)
```

<a id="sym-1629849"></a>

## boost::container::deque::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2247 · function

```
iterator boost::container::deque::erase(const_iterator first,const_iterator last)
```

AST · строки 2247–2274

```
2249 Вызывает BOOST_ASSERT(first == last || (first < last && this->priv_in_range(first) && this->priv_in_range_or_end(last)))
2251 Если (first == this->members_.m_start && last == this->members_.m_finish)
2252   Вызывает this->clear()
2253   Возвращает this->members_.m_finish
2255 Иначе
2256   Объявляет — const size_type n = static_cast<size_type>(last - first);
2257   Объявляет — const size_type elems_before = static_cast<size_type>(first - this->members_.m_start);
2258   Если (elems_before < (this->size() - n) - elems_before)
2259     Вызывает boost::container::move_backward(begin(), first.unconst(), last.unconst())
2260     Объявляет — iterator new_start = this->members_.m_start + difference_type(n);
2261     Вызывает this->priv_destroy_range(this->members_.m_start, new_start)
2262     Вызывает this->priv_destroy_nodes(this->members_.m_start.m_node, new_start.m_node)
2263     Записывает в this->members_.m_start значение new_start
2265   Иначе
2266     Вызывает boost::container::move(last.unconst(), end(), first.unconst())
2267     Объявляет — iterator new_finish = this->members_.m_finish - difference_type(n);
2268     Вызывает this->priv_destroy_range(new_finish, this->members_.m_finish)
2269     Вызывает this->priv_destroy_nodes(new_finish.m_node + 1, this->members_.m_finish.m_node + 1)
2270     Записывает в this->members_.m_finish значение new_finish
2272   Возвращает this->members_.m_start + difference_type(elems_before)
```

<a id="sym-1629850"></a>

## boost::container::deque::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2281 · function

```
void boost::container::deque::swap(deque & x)
```

Границы Ctags · строки 2281–2289

```
2285 Вызывает this->swap_members(x)
2286 Объявляет — dtl::bool_<allocator_traits_type::propagate_on_container_swap::value> flag;
2287 Вызывает dtl::swap_alloc(this->alloc(), x.alloc(), flag)
2288 Вызывает dtl::swap_alloc(this->ptr_alloc(), x.ptr_alloc(), flag)
```

<a id="sym-1629851"></a>

## boost::container::deque::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2296 · function

```
void boost::container::deque::clear()
```

Границы Ctags · строки 2296–2317

```
2298 Если (this->members_.m_finish != this->members_.m_start)
2300   Цикл — for (index_pointer node = this->members_.m_start.m_node + 1; node < this->members_.m_finish.m_node; ++node)
2303     Вызывает this->priv_destroy_range(*node, *node + get_block_ssize())
2304     Вызывает this->priv_deallocate_node(*node)
2307   Если (this->members_.m_start.m_node != this->members_.m_finish.m_node)
2308     Вызывает this->priv_destroy_range(this->members_.m_start.m_cur, this->members_.m_start.get_last())
2309     Вызывает this->priv_destroy_range(this->members_.m_finish.get_first(), this->members_.m_finish.m_cur)
2310     Вызывает this->priv_deallocate_node(this->members_.m_finish.get_first())
2312   Иначе
2313     Вызывает this->priv_destroy_range(this->members_.m_start.m_cur, this->members_.m_finish.m_cur)
2315   Записывает в this->members_.m_finish значение this->members_.m_start
```

<a id="sym-1629852"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2323 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator ==(const deque & x,const deque & y)
```

AST · строки 2323–2324

```
2324 Возвращает x.size() == y.size() && ::boost::container::algo_equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1629853"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2330 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const deque & x,const deque & y)
```

AST · строки 2330–2331

```
2331 Возвращает !(x == y)
```

<a id="sym-1629854"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2337 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <(const deque & x,const deque & y)
```

AST · строки 2337–2338

```
2338 Возвращает ::boost::container::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1629855"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2344 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >(const deque & x,const deque & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 2344–2345

```
2345 Возвращает y < x
```

<a id="sym-1629856"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2351 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <=(const deque & x,const deque & y)
```

AST · строки 2351–2352

```
2352 Возвращает !(y < x)
```

<a id="sym-1629857"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2358 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >=(const deque & x,const deque & y)
```

AST · строки 2358–2359

```
2359 Возвращает !(x < y)
```

<a id="sym-1629858"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2364 · function

```
void boost::container::swap(deque & x,deque & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2364–2366

```
2366 Вызывает x.swap(y)
```

<a id="sym-1629859"></a>

## boost::container::deque::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2371 · function

```
void boost::container::deque::priv_move_assign(BOOST_RV_REF (deque)x,dtl::bool_<true>)
```

AST · строки 2371–2381

```
2374 Вызывает this->clear()
2376 Объявляет — dtl::bool_<allocator_traits_type::propagate_on_container_move_assignment::value> flag;
2377 Вызывает dtl::move_alloc(this->alloc(), x.alloc(), flag)
2378 Вызывает dtl::move_alloc(this->ptr_alloc(), x.ptr_alloc(), flag)
2380 Вызывает this->swap_members(x)
```

<a id="sym-1629860"></a>

## boost::container::deque::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2383 · function

```
void boost::container::deque::priv_move_assign(BOOST_RV_REF (deque)x,dtl::bool_<false>)
```

AST · строки 2383–2393

```
2387 Если (this->alloc() == x.alloc())
2388   Вызывает this->priv_move_assign(boost::move(x), dtl::true_())
2390 Иначе
2391   Вызывает this->assign(boost::make_move_iterator(x.begin()), boost::make_move_iterator(x.end()))
```

<a id="sym-1629861"></a>

## boost::container::deque::priv_index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2395 · function

```
size_type boost::container::deque::priv_index_of(const_iterator p) const
```

AST · строки 2395–2400

```
2397 Вызывает BOOST_ASSERT(this->cbegin() <= p)
2398 Вызывает BOOST_ASSERT(p <= this->cend())
2399 Возвращает static_cast<size_type>(p - this->cbegin())
```

<a id="sym-1629862"></a>

## boost::container::deque::priv_erase_last_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2402 · function

```
void boost::container::deque::priv_erase_last_n(size_type n)
```

AST · строки 2402–2413

```
2404 Если (n == this->size())
2405   Вызывает this->clear()
2407 Иначе
2408   Объявляет — iterator new_finish = this->members_.m_finish - difference_type(n);
2409   Вызывает this->priv_destroy_range(new_finish, this->members_.m_finish)
2410   Вызывает this->priv_destroy_nodes(new_finish.m_node + 1, this->members_.m_finish.m_node + 1)
2411   Записывает в this->members_.m_finish значение new_finish
```

<a id="sym-1629863"></a>

## boost::container::deque::priv_throw_if_out_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2415 · function

```
void boost::container::deque::priv_throw_if_out_of_range(size_type n) const
```

AST · строки 2415–2419

```
2417 Если (n >= this->size())
2418   Вызывает throw_out_of_range("deque::at out of range")
```

<a id="sym-1629864"></a>

## boost::container::deque::priv_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2421 · function

```
bool boost::container::deque::priv_in_range(const_iterator pos) const
```

AST · строки 2421–2424

```
2423 Возвращает (this->begin() <= pos) && (pos < this->end())
```

<a id="sym-1629865"></a>

## boost::container::deque::priv_in_range_or_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2426 · function

```
bool boost::container::deque::priv_in_range_or_end(const_iterator pos) const
```

AST · строки 2426–2429

```
2428 Возвращает (this->begin() <= pos) && (pos <= this->end())
```

<a id="sym-1629866"></a>

## boost::container::deque::priv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2432 · function

```
iterator boost::container::deque::priv_insert(const_iterator p,BOOST_FWD_REF (U)x)
```

AST · строки 2432–2448

```
2434 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(p))
2435 Если (p == cbegin())
2436   Вызывает this->push_front(::boost::forward<U>(x))
2437   Возвращает begin()
2439 Иначе
2439   Если (p == cend())
2440     Вызывает this->push_back(::boost::forward<U>(x))
2441     Возвращает --end()
2443   Иначе
2444     Возвращает priv_insert_aux_impl ( p, (size_type)1 , dtl::get_insert_value_proxy<iterator, ValAllocator>(::boost::forward<U>(x)))
```

<a id="sym-1629867"></a>

## boost::container::deque::priv_push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2451 · function

```
void boost::container::deque::priv_push_front(BOOST_FWD_REF (U)x)
```

AST · строки 2451–2463

```
2453 Если (this->priv_push_front_simple_available())
2454   Вызывает allocator_traits_type::construct ( this->alloc(), this->priv_push_front_simple_pos(), ::boost::forward<U>(x))
2456   Вызывает this->priv_push_front_simple_commit()
2458 Иначе
2459   Вызывает priv_insert_aux_impl ( this->cbegin(), (size_type)1 , dtl::get_insert_value_proxy<iterator, ValAllocator>(::boost::forward<U>(x)))
```

<a id="sym-1629868"></a>

## boost::container::deque::priv_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2466 · function

```
void boost::container::deque::priv_push_back(BOOST_FWD_REF (U)x)
```

AST · строки 2466–2478

```
2468 Если (this->priv_push_back_simple_available())
2469   Вызывает allocator_traits_type::construct ( this->alloc(), this->priv_push_back_simple_pos(), ::boost::forward<U>(x))
2471   Вызывает this->priv_push_back_simple_commit()
2473 Иначе
2474   Вызывает priv_insert_aux_impl ( this->cend(), (size_type)1 , dtl::get_insert_value_proxy<iterator, ValAllocator>(::boost::forward<U>(x)))
```

<a id="sym-1629869"></a>

## boost::container::deque::priv_push_back_simple_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2480 · function

```
bool boost::container::deque::priv_push_back_simple_available() const
```

AST · строки 2480–2484

```
2482 Возвращает this->members_.m_map && (this->members_.m_finish.m_cur != (this->members_.m_finish.get_last() - 1))
```

<a id="sym-1629870"></a>

## boost::container::deque::priv_push_back_simple_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2486 · function

```
T * boost::container::deque::priv_push_back_simple_pos() const
```

Возвращает результат boost::movelib::to_raw_pointer с аргументами this->members_.m_finish.m_cur. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2486–2489

```
2488 Возвращает boost::movelib::to_raw_pointer(this->members_.m_finish.m_cur)
```

<a id="sym-1629871"></a>

## boost::container::deque::priv_push_back_simple_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2491 · function

```
void boost::container::deque::priv_push_back_simple_commit()
```

AST · строки 2491–2494

```
2493 Операция — ++this->members_.m_finish.m_cur
```

<a id="sym-1629872"></a>

## boost::container::deque::priv_push_front_simple_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2496 · function

```
bool boost::container::deque::priv_push_front_simple_available() const
```

AST · строки 2496–2500

```
2498 Возвращает this->members_.m_map && (this->members_.m_start.m_cur != this->members_.m_start.get_first())
```

<a id="sym-1629873"></a>

## boost::container::deque::priv_push_front_simple_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2502 · function

```
T * boost::container::deque::priv_push_front_simple_pos() const
```

AST · строки 2502–2503

```
2503 Возвращает boost::movelib::to_raw_pointer(this->members_.m_start.m_cur) - 1
```

<a id="sym-1629874"></a>

## boost::container::deque::priv_push_front_simple_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2505 · function

```
void boost::container::deque::priv_push_front_simple_commit()
```

AST · строки 2505–2506

```
2506 Операция — --this->members_.m_start.m_cur
```

<a id="sym-1629875"></a>

## boost::container::deque::priv_destroy_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2508 · function

```
void boost::container::deque::priv_destroy_range(iterator p,iterator p2)
```

AST с фрагментами · строки 2508–2516

```
2510 Операция — (void)p
2510 Операция — (void)p2
2511 Вызывает BOOST_IF_CONSTEXPR(!Base::traits_t::trivial_dctr)
2512 Цикл — for(;p != p2; ++p)
2513   Вызывает allocator_traits_type::destroy(this->alloc(), boost::movelib::iterator_to_raw_pointer(p))
```

<a id="sym-1629876"></a>

## boost::container::deque::priv_destroy_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2518 · function

```
void boost::container::deque::priv_destroy_range(pointer p,pointer p2)
```

AST с фрагментами · строки 2518–2526

```
2520 Операция — (void)p
2520 Операция — (void)p2
2521 Вызывает BOOST_IF_CONSTEXPR(!Base::traits_t::trivial_dctr)
2522 Цикл — for(;p != p2; ++p)
2523   Вызывает allocator_traits_type::destroy(this->alloc(), boost::movelib::iterator_to_raw_pointer(p))
```

<a id="sym-1629877"></a>

## boost::container::deque::priv_insert_middle_aux_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2529 · function

```
iterator boost::container::deque::priv_insert_middle_aux_impl(const_iterator p,const size_type elemsbefore,const size_type length,const size_type n,InsertProxy proxy)
```

AST с фрагментами · строки 2529–2620

```
2531 Если (!this->members_.m_map)
2532   Вызывает this->priv_initialize_map(0)
2533   Записывает в p значение this->cbegin()
2536 Объявляет — iterator pos(p.unconst());
2537 Объявляет — const size_type pos_n = size_type(p - this->cbegin());
2539 Если (elemsbefore < length / 2)
2540   Объявляет — const iterator new_start = this->priv_reserve_elements_at_front(n);
2541   Объявляет — const iterator old_start = this->members_.m_start;
2542   Записывает в pos значение this->members_.m_start + difference_type(elemsbefore)
2543   Если (elemsbefore >= n)
2544     Объявляет — const iterator start_n = this->members_.m_start + difference_type(n);
2545     Операция — BOOST_CONTAINER_TRY { ::boost::container::uninitialized_move_alloc (this->alloc(), this->members_.m_start, start_n, new_start)
2549   Вложенное определение — BOOST_CONTAINER_CATCH(...) {
2553   Объявляет — BOOST_CONTAINER_CATCH_END this->members_.m_start = new_start;
2555   Вызывает boost::container::move(start_n, pos, old_start)
2556   Вызывает proxy.copy_n_and_update(this->alloc(), pos - difference_type(n), n)
2558 Иначе
2559   Объявляет — const size_type mid_count = n - elemsbefore;
2560   Объявляет — const iterator mid_start = old_start - difference_type(mid_count);
2561   Операция — BOOST_CONTAINER_TRY { proxy.uninitialized_copy_n_and_update(this->alloc(), mid_start, mid_count)
2563   Записывает в this->members_.m_start значение mid_start
2564   Вызывает ::boost::container::uninitialized_move_alloc(this->alloc(), old_start, pos, new_start)
2566 Вложенное определение — BOOST_CONTAINER_CATCH(...) {
2570 Объявляет — BOOST_CONTAINER_CATCH_END this->members_.m_start = new_start;
2572 Вызывает proxy.copy_n_and_update(this->alloc(), old_start, elemsbefore)
```

<a id="sym-1629878"></a>

## boost::container::deque::priv_insert_aux_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2623 · function

```
iterator boost::container::deque::priv_insert_aux_impl(const_iterator p,size_type n,InsertProxy proxy)
```

AST · строки 2623–2638

```
2625 Объявляет — iterator pos(p.unconst());
2626 Объявляет — const size_type elemsbefore = static_cast<size_type>(pos - this->members_.m_start);
2627 Объявляет — const size_type length = this->size();
2629 Если (!elemsbefore)
2630   Возвращает this->priv_insert_front_aux_impl(n, proxy)
2632 Иначе
2632   Если (elemsbefore == length)
2633     Возвращает this->priv_insert_back_aux_impl(n, proxy)
2635   Иначе
2636     Возвращает this->priv_insert_middle_aux_impl(p, elemsbefore, length, n, proxy)
```

<a id="sym-1629879"></a>

## boost::container::deque::priv_insert_back_aux_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2641 · function

```
iterator boost::container::deque::priv_insert_back_aux_impl(size_type n,InsertProxy proxy)
```

AST с фрагментами · строки 2641–2658

```
2643 Если (!this->members_.m_map)
2644   Вызывает this->priv_initialize_map(0)
2647 Объявляет — iterator new_finish = this->priv_reserve_elements_at_back(n);
2648 Операция — BOOST_CONTAINER_TRY{ proxy.uninitialized_copy_n_and_update(this->alloc(), this->members_.m_finish, n)
```

<a id="sym-1629880"></a>

## boost::container::deque::priv_insert_front_aux_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2661 · function

```
iterator boost::container::deque::priv_insert_front_aux_impl(size_type n,InsertProxy proxy)
```

AST с фрагментами · строки 2661–2679

```
2663 Если (!this->members_.m_map)
2664   Вызывает this->priv_initialize_map(0)
2667 Объявляет — iterator new_start = this->priv_reserve_elements_at_front(n);
2668 Операция — BOOST_CONTAINER_TRY{ proxy.uninitialized_copy_n_and_update(this->alloc(), new_start, n)
```

<a id="sym-1629881"></a>

## boost::container::deque::priv_fill_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2681 · function

```
iterator boost::container::deque::priv_fill_insert(const_iterator pos,size_type n,const value_type & x)
```

AST · строки 2681–2684

```
2683 Возвращает this->insert(pos, c_it(x, n), c_it())
```

<a id="sym-1629882"></a>

## boost::container::deque::priv_fill_initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2688 · function

```
void boost::container::deque::priv_fill_initialize(const value_type & value)
```

AST с фрагментами · строки 2688–2704

```
2690 Объявляет — index_pointer cur = this->members_.m_start.m_node;
2691 Операция — BOOST_CONTAINER_TRY { for ( ; cur < this->members_.m_finish.m_node; ++cur){ boost::container::uninitialized_fill_alloc (this->alloc(), *cur, *cur + get_block_ssize(), value); } boost::container::uninitialized_fill_alloc (this->alloc(), this->members_.m_finish.get_first(), this->members_.m_finish.m_cur, value)
```

<a id="sym-1629883"></a>

## boost::container::deque::priv_range_initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2707 · function

```
void boost::container::deque::priv_range_initialize(InIt first,InIt last,typename iterator_enable_if_tag<InIt,std::input_iterator_tag>::type * =0)
```

AST с фрагментами · строки 2707–2719

```
2709 Вызывает this->priv_initialize_map(0)
2710 Операция — BOOST_CONTAINER_TRY { for ( ; first != last; ++first) this->emplace_back(*first)
```

<a id="sym-1629884"></a>

## boost::container::deque::priv_range_initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2722 · function

```
void boost::container::deque::priv_range_initialize(FwdIt first,FwdIt last,typename iterator_disable_if_tag<FwdIt,std::input_iterator_tag>::type * =0)
```

AST с фрагментами · строки 2722–2743

```
2724 Объявляет — size_type n = 0;
2725 Записывает в n значение boost::container::iterator_udistance(first, last)
2726 Вызывает this->priv_initialize_map(n)
2728 Объявляет — index_pointer cur_node = this->members_.m_start.m_node;
2729 Операция — BOOST_CONTAINER_TRY { for (; cur_node < this->members_.m_finish.m_node; ++cur_node) { FwdIt mid = first; boost::container::iterator_uadvance(mid, get_block_size()); ::boost::container::uninitialized_copy_alloc(this->alloc(), first, mid, *cur_node); first = mid; } ::boost::container::uninitialized_copy_alloc(this->alloc(), first, last, this->members_.m_finish.get_first())
```

<a id="sym-1629885"></a>

## boost::container::deque::priv_pop_back_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2746 · function

```
void boost::container::deque::priv_pop_back_aux()
```

Границы Ctags · строки 2746–2755

```
2748 Вызывает this->priv_deallocate_node(this->members_.m_finish.get_first())
2749 Вызывает this->members_.m_finish.priv_set_node(this->members_.m_finish.m_node - 1, get_block_size())
2750 Записывает в this->members_.m_finish.m_cur значение this->members_.m_finish.get_last() - 1
2751 Вызывает allocator_traits_type::destroy ( this->alloc() , boost::movelib::to_raw_pointer(this->members_.m_finish.m_cur) )
```

<a id="sym-1629886"></a>

## boost::container::deque::priv_pop_front_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2761 · function

```
void boost::container::deque::priv_pop_front_aux()
```

Границы Ctags · строки 2761–2770

```
2763 Вызывает allocator_traits_type::destroy ( this->alloc() , boost::movelib::to_raw_pointer(this->members_.m_start.m_cur) )
2767 Вызывает this->priv_deallocate_node(this->members_.m_start.get_first())
2768 Вызывает this->members_.m_start.priv_set_node(this->members_.m_start.m_node + 1, get_block_size())
2769 Записывает в this->members_.m_start.m_cur значение this->members_.m_start.get_first()
```

<a id="sym-1629887"></a>

## boost::container::deque::priv_reserve_elements_at_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2772 · function

```
iterator boost::container::deque::priv_reserve_elements_at_front(size_type n)
```

AST с фрагментами · строки 2772–2795

```
2774 Объявляет — size_type vacancies = size_type(this->members_.m_start.m_cur - this->members_.m_start.get_first());
2775 Если (n > vacancies)
2776   Объявляет — size_type new_elems = n-vacancies;
2777   Объявляет — size_type new_nodes = (new_elems + get_block_size() - 1u) / get_block_size();
2778   Объявляет — size_type s = (size_type)(this->members_.m_start.m_node - this->members_.m_map);
2779   Если (new_nodes > s)
2780     Вызывает this->priv_reallocate_map(new_nodes, true)
2782   Объявляет — size_type i = 1;
2783   Операция — BOOST_CONTAINER_TRY { for (; i <= new_nodes; ++i) *(this->members_.m_start.m_node - difference_type(i)) = this->priv_allocate_node()
2787 Вложенное определение — BOOST_CONTAINER_CATCH(...) {
2794 Возвращает this->members_.m_start - difference_type(n)
```

<a id="sym-1629888"></a>

## boost::container::deque::priv_reserve_elements_at_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2797 · function

```
iterator boost::container::deque::priv_reserve_elements_at_back(size_type n)
```

AST с фрагментами · строки 2797–2820

```
2799 Объявляет — size_type vacancies = size_type(this->members_.m_finish.get_last() - this->members_.m_finish.m_cur - 1);
2800 Если (n > vacancies)
2801   Объявляет — size_type new_elems = size_type(n - vacancies);
2802   Объявляет — size_type new_nodes = size_type(new_elems + get_block_size() - 1u)/get_block_size();
2803   Объявляет — size_type s = (size_type)(this->members_.m_map_size - size_type(this->members_.m_finish.m_node - this->members_.m_map));
2804   Если (new_nodes + 1 > s)
2805     Вызывает this->priv_reallocate_map(new_nodes, false)
2807   Объявляет — size_type i = 1;
2808   Операция — BOOST_CONTAINER_TRY { for (; i <= new_nodes; ++i) *(this->members_.m_finish.m_node + difference_type(i)) = this->priv_allocate_node()
2812 Вложенное определение — BOOST_CONTAINER_CATCH(...) {
2819 Возвращает this->members_.m_finish + difference_type(n)
```

<a id="sym-1629889"></a>

## boost::container::deque::priv_reallocate_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2822 · function

```
void boost::container::deque::priv_reallocate_map(size_type nodes_to_add,bool add_at_front)
```

AST · строки 2822–2853

```
2824 Объявляет — size_type old_num_nodes = size_type(this->members_.m_finish.m_node - this->members_.m_start.m_node + 1);
2825 Объявляет — size_type new_num_nodes = old_num_nodes + nodes_to_add;
2827 Объявляет — index_pointer new_nstart;
2828 Если (this->members_.m_map_size > 2 * new_num_nodes)
2829   Записывает в new_nstart значение this->members_.m_map + difference_type(this->members_.m_map_size - new_num_nodes) / 2 + difference_type(add_at_front ? nodes_to_add : 0u)
2831   Если (new_nstart < this->members_.m_start.m_node)
2832     Вызывает boost::container::move(this->members_.m_start.m_node, this->members_.m_finish.m_node + 1, new_nstart)
2833   Иначе
2834     Вызывает boost::container::move_backward (this->members_.m_start.m_node, this->members_.m_finish.m_node + 1, new_nstart + difference_type(old_num_nodes))
2837 Иначе
2838   Объявляет — size_type new_map_size = this->members_.m_map_size + dtl::max_value(this->members_.m_map_size, nodes_to_add) + 2;
2841   Объявляет — index_pointer new_map = this->priv_allocate_map(new_map_size);
2842   Записывает в new_nstart значение new_map + difference_type(new_map_size - new_num_nodes) / 2 + difference_type(add_at_front ? nodes_to_add : 0u)
2844   Вызывает boost::container::move(this->members_.m_start.m_node, this->members_.m_finish.m_node + 1, new_nstart)
2845   Вызывает this->priv_deallocate_map(this->members_.m_map, this->members_.m_map_size)
2847   Записывает в this->members_.m_map значение new_map
2848   Записывает в this->members_.m_map_size значение new_map_size
2851 Вызывает this->members_.m_start.priv_set_node(new_nstart, get_block_size())
2852 Вызывает this->members_.m_finish.priv_set_node(new_nstart + difference_type(old_num_nodes - 1u), get_block_size())
```

<a id="sym-1629890"></a>

## boost::container::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2859 · prototype

```
boost::container::deque(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629891"></a>

## boost::container::deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/deque.hpp, строка 2861 · prototype

```
boost::container::deque(InputIterator,InputIterator,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629892"></a>

## boost::container::dtl::private_adaptive_node_pool::private_adaptive_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool.hpp, строка 75 · prototype

```
boost::container::dtl::private_adaptive_node_pool::private_adaptive_node_pool(const private_adaptive_node_pool &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1629893"></a>

## boost::container::dtl::private_adaptive_node_pool::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool.hpp, строка 76 · prototype

```
private_adaptive_node_pool & boost::container::dtl::private_adaptive_node_pool::operator =(const private_adaptive_node_pool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629894"></a>

## boost::container::dtl::private_adaptive_node_pool::private_adaptive_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool.hpp, строка 82 · function

```
boost::container::dtl::private_adaptive_node_pool::private_adaptive_node_pool()
```

AST · строки 82–84

```
83 Инициализирует — : base_t(0)
84 Пустое тело функции.
```

<a id="sym-1629895"></a>

## boost::container::dtl::shared_adaptive_node_pool::shared_adaptive_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool.hpp, строка 107 · function

```
boost::container::dtl::shared_adaptive_node_pool::shared_adaptive_node_pool()
```

AST · строки 107–108

```
108 Инициализирует — : private_node_allocator_t()
108 Пустое тело функции.
```

<a id="sym-1629896"></a>

## boost::container::dtl::shared_adaptive_node_pool::~shared_adaptive_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool.hpp, строка 111 · function

```
boost::container::dtl::shared_adaptive_node_pool::~shared_adaptive_node_pool()
```

AST · строки 111–112

```
112 Пустое тело функции.
```

<a id="sym-1629897"></a>

## boost::container::dtl::shared_adaptive_node_pool::allocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool.hpp, строка 115 · function

```
void * boost::container::dtl::shared_adaptive_node_pool::allocate_node()
```

AST · строки 115–121

```
118 Объявляет — scoped_lock<default_mutex> guard(mutex_);
120 Возвращает private_node_allocator_t::allocate_node()
```

<a id="sym-1629898"></a>

## boost::container::dtl::shared_adaptive_node_pool::deallocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool.hpp, строка 124 · function

```
void boost::container::dtl::shared_adaptive_node_pool::deallocate_node(void * ptr)
```

AST · строки 124–130

```
127 Объявляет — scoped_lock<default_mutex> guard(mutex_);
129 Вызывает private_node_allocator_t::deallocate_node(ptr)
```

<a id="sym-1629899"></a>

## boost::container::dtl::shared_adaptive_node_pool::allocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool.hpp, строка 134 · function

```
void boost::container::dtl::shared_adaptive_node_pool::allocate_nodes(const std::size_t n,multiallocation_chain & chain)
```

AST · строки 134–140

```
137 Объявляет — scoped_lock<default_mutex> guard(mutex_);
139 Возвращает private_node_allocator_t::allocate_nodes(n, chain)
```

<a id="sym-1629900"></a>

## boost::container::dtl::shared_adaptive_node_pool::deallocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool.hpp, строка 142 · function

```
void boost::container::dtl::shared_adaptive_node_pool::deallocate_nodes(multiallocation_chain & chain)
```

AST · строки 142–148

```
145 Объявляет — scoped_lock<default_mutex> guard(mutex_);
147 Вызывает private_node_allocator_t::deallocate_nodes(chain)
```

<a id="sym-1629901"></a>

## boost::container::dtl::shared_adaptive_node_pool::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool.hpp, строка 151 · function

```
void boost::container::dtl::shared_adaptive_node_pool::deallocate_free_blocks()
```

AST · строки 151–157

```
154 Объявляет — scoped_lock<default_mutex> guard(mutex_);
156 Вызывает private_node_allocator_t::deallocate_free_blocks()
```

<a id="sym-1629902"></a>

## boost::container::dtl::hdr_offset_holder_t::hdr_offset_holder_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 64 · function

```
boost::container::dtl::hdr_offset_holder_t::hdr_offset_holder_t(size_type offset=0)
```

AST · строки 64–66

```
65 Инициализирует — : hdr_offset(offset)
66 Пустое тело функции.
```

<a id="sym-1629903"></a>

## boost::container::dtl::less_func::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 76 · function

```
bool boost::container::dtl::less_func::less(SizeType,SizeType,const void *,const void *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–77

```
77 Возвращает true
```

<a id="sym-1629904"></a>

## boost::container::dtl::less_func::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 83 · function

```
bool boost::container::dtl::less_func::less(SizeType ls,SizeType rs,const void *,const void *)
```

Результат определяет оператор < для левого операнда ls и правого операнда rs.

AST · строки 83–84

```
84 Возвращает ls < rs
```

<a id="sym-1629905"></a>

## boost::container::dtl::less_func::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 90 · function

```
bool boost::container::dtl::less_func::less(SizeType,SizeType,const void * la,const void * ra)
```

Результат определяет оператор < для левого операнда la и правого операнда ra.

AST · строки 90–91

```
91 Возвращает la < ra
```

<a id="sym-1629906"></a>

## boost::container::dtl::less_func::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 97 · function

```
bool boost::container::dtl::less_func::less(SizeType ls,SizeType rs,const void * la,const void * ra)
```

AST · строки 97–98

```
98 Возвращает (ls < rs) || ((ls == rs) && (la < ra))
```

<a id="sym-1629907"></a>

## boost::container::dtl::block_container_traits::reinsert_was_used

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 117 · function

```
void boost::container::dtl::block_container_traits::reinsert_was_used(Container & container,typename Container::reference v,bool)
```

AST · строки 117–139

```
119 Операция — typedef typename Container::const_iterator const_block_iterator;
120 Операция — typedef typename Container::iterator block_iterator;
121 Операция — typedef typename Container::value_compare value_compare;
123 Объявляет — const block_iterator this_block(Container::s_iterator_to(v));
124 Объявляет — const const_block_iterator cendit(container.cend());
125 Объявляет — block_iterator next_block(this_block);
127 Если (++next_block != cendit && value_compare()(*next_block, v))
128   Объявляет — const_block_iterator next2_block(next_block);
130   Если (++next2_block == cendit || !value_compare()(*next2_block, v))
131     Вызывает v.swap_nodes(*next_block)
132     Вызывает BOOST_ASSERT(++next_block == this_block)
134   Иначе
135     Вызывает container.erase(this_block)
136     Вызывает container.insert(v)
```

<a id="sym-1629908"></a>

## boost::container::dtl::block_container_traits::insert_was_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 142 · function

```
void boost::container::dtl::block_container_traits::insert_was_empty(Container & container,typename Container::value_type & v,bool)
```

Передаёт управление container.insert с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает container.insert(v)
```

<a id="sym-1629909"></a>

## boost::container::dtl::block_container_traits::erase_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 148 · function

```
void boost::container::dtl::block_container_traits::erase_first(Container & container)
```

AST · строки 148–151

```
150 Вызывает container.erase(container.cbegin())
```

<a id="sym-1629910"></a>

## boost::container::dtl::block_container_traits::erase_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 154 · function

```
void boost::container::dtl::block_container_traits::erase_last(Container & container)
```

AST · строки 154–157

```
156 Вызывает container.erase(--container.cend())
```

<a id="sym-1629911"></a>

## boost::container::dtl::block_container_traits::reinsert_was_used

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 175 · function

```
void boost::container::dtl::block_container_traits::reinsert_was_used(Container & container,typename Container::value_type & v,bool is_full)
```

AST · строки 175–181

```
177 Если (is_full)
178   Вызывает container.erase(Container::s_iterator_to(v))
179   Вызывает container.push_back(v)
```

<a id="sym-1629912"></a>

## boost::container::dtl::block_container_traits::insert_was_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 184 · function

```
void boost::container::dtl::block_container_traits::insert_was_empty(Container & container,typename Container::value_type & v,bool is_full)
```

AST · строки 184–192

```
186 Если (is_full)
187   Вызывает container.push_back(v)
189 Иначе
190   Вызывает container.push_front(v)
```

<a id="sym-1629913"></a>

## boost::container::dtl::block_container_traits::erase_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 195 · function

```
void boost::container::dtl::block_container_traits::erase_first(Container & container)
```

Передаёт управление container.pop_front без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает container.pop_front()
```

<a id="sym-1629914"></a>

## boost::container::dtl::block_container_traits::erase_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 201 · function

```
void boost::container::dtl::block_container_traits::erase_last(Container & container)
```

Передаёт управление container.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает container.pop_back()
```

<a id="sym-1629915"></a>

## boost::container::dtl::adaptive_pool_types::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 229 · function

```
bool boost::container::dtl::adaptive_pool_types::operator <(const block_info_t & l,const block_info_t & r)
```

AST · строки 229–233

```
231 Возвращает less_func<SizeType, order_flags>:: less(l.free_nodes.size(), r.free_nodes.size(), &l , &r)
```

<a id="sym-1629916"></a>

## boost::container::dtl::adaptive_pool_types::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 235 · function

```
bool boost::container::dtl::adaptive_pool_types::operator ==(const block_info_t & l,const block_info_t & r)
```

AST · строки 235–236

```
236 Возвращает &l == &r
```

<a id="sym-1629917"></a>

## boost::container::dtl::candidate_power_of_2_rt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 367 · function

```
void boost::container::dtl::candidate_power_of_2_rt(std::size_t initial_alignment,std::size_t real_node_size,std::size_t payload_per_allocation,std::size_t min_elements_per_block,std::size_t hdr_size,std::size_t hdr_offset_size,std::size_t overhead_percent,std::size_t & alignment,std::size_t & num_subblocks,std::size_t & real_num_node)
```

AST · строки 367–415

```
378 Объявляет — bool overhead_satisfied = false;
379 Объявляет — std::size_t num_b_subblock = 0;
380 Объявляет — std::size_t total_nodes = 0;
382 Цикл с условием — while(!overhead_satisfied)
384   Объявляет — std::size_t hdr_subblock_elements_alone = (initial_alignment - hdr_size - payload_per_allocation)/real_node_size;
385   Объявляет — std::size_t hdr_subblock_elements_first = (initial_alignment - hdr_size - payload_per_allocation)/real_node_size;
386   Объявляет — std::size_t elements_per_b_subblock_mid = (initial_alignment - hdr_offset_size)/real_node_size;
387   Объявляет — std::size_t elements_per_b_subblock_end = (initial_alignment - hdr_offset_size - payload_per_allocation)/real_node_size;
389   Записывает в num_b_subblock значение hdr_subblock_elements_alone >= min_elements_per_block ? 0 : ( ((hdr_subblock_elements_first + elements_per_b_subblock_end) >= min_elements_per_block) ? 1 : 2 + (min_elements_per_block - hdr_subblock_elements_first - elements_per_b_subblock_end - 1)/elements_per_b_subblock_mid )
398   Объявляет — std::size_t num_b_subblock_mid = (num_b_subblock > 1) ? (num_b_subblock - 1) : 0;
400   Записывает в total_nodes значение (num_b_subblock == 0) ? hdr_subblock_elements_alone : ( (num_b_subblock == 1) ? (hdr_subblock_elements_first + elements_per_b_subblock_end) : (hdr_subblock_elements_first + num_b_subblock_mid*elements_per_b_subblock_mid + elements_per_b_subblock_end) )
407   Объявляет — std::size_t total_data = total_nodes*real_node_size;
408   Объявляет — std::size_t total_size = initial_alignment*(num_b_subblock+1);
409   Записывает в overhead_satisfied значение (total_size - total_data)*100/total_size < overhead_percent
410   Записывает в initial_alignment значение initial_alignment << std::size_t(!overhead_satisfied)
412 Записывает в alignment значение initial_alignment
413 Записывает в num_subblocks значение num_b_subblock+1
414 Записывает в real_num_node значение total_nodes
```

<a id="sym-1629918"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::block_destroyer::block_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 470 · function

```
boost::container::dtl::private_adaptive_node_pool_impl_common::block_destroyer::block_destroyer(const this_type * impl,multiallocation_chain & chain,const size_type num_subblocks,const size_type real_block_alignment,const size_type real_num_node)
```

AST · строки 470–472

```
471 Инициализирует — : mp_impl(impl), m_chain(chain), m_num_subblocks(num_subblocks), m_real_block_alignment(real_block_alignment), m_real_num_node(real_num_node)
472 Пустое тело функции.
```

<a id="sym-1629919"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::block_destroyer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 474 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::block_destroyer::operator ()(typename block_container_t::pointer to_deallocate)
```

AST · строки 474–475

```
475 Возвращает this->do_destroy(to_deallocate, IsAlignOnly())
```

<a id="sym-1629920"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::block_destroyer::do_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 478 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::block_destroyer::do_destroy(typename block_container_t::pointer to_deallocate,AlignOnlyTrue)
```

AST · строки 478–482

```
480 Вызывает BOOST_ASSERT(to_deallocate->free_nodes.size() == m_real_num_node)
481 Вызывает m_chain.push_back(to_deallocate)
```

<a id="sym-1629921"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::block_destroyer::do_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 484 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::block_destroyer::do_destroy(typename block_container_t::pointer to_deallocate,AlignOnlyFalse)
```

AST · строки 484–491

```
486 Вызывает BOOST_ASSERT(to_deallocate->free_nodes.size() == m_real_num_node)
487 Вызывает BOOST_ASSERT(0 == to_deallocate->hdr_offset)
488 Объявляет — hdr_offset_holder *hdr_off_holder = mp_impl->priv_first_subblock_from_block(boost::movelib::to_raw_pointer(to_deallocate), m_num_subblocks, m_real_block_alignment);
490 Вызывает m_chain.push_back(hdr_off_holder)
```

<a id="sym-1629922"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 502 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_invariants(const size_type real_num_node,const size_type num_subblocks,const size_type real_block_alignment) const
```

AST · строки 502–551

```
504 Операция — (void)real_num_node
504 Операция — (void)num_subblocks
504 Операция — (void)real_block_alignment
505 Ветка препроцессора — #ifdef BOOST_CONTAINER_ADAPTIVE_NODE_POOL_CHECK_INVARIANTS
507   Вызывает BOOST_ASSERT(m_block_container.size() >= m_totally_free_blocks)
509   Объявляет — const const_block_iterator itend(m_block_container.cend());
510   Объявляет — const const_block_iterator itbeg(m_block_container.cbegin());
513   Объявляет — const_block_iterator it(itbeg);
514   Объявляет — size_type total_free_nodes = 0;
515   Объявляет — size_type total_free_blocks = 0u;
516   Цикл — for(; it != itend; ++it)
517     Если (it != itbeg)
519       Объявляет — const_block_iterator prev(it);
520       Операция — --prev
521       Вызывает BOOST_ASSERT(!(m_block_container.key_comp()(*it, *prev)))
522       Операция — (void)prev
522       Операция — (void)it
526     Объявляет — const size_type free_nodes = it->free_nodes.size();
527     Вызывает BOOST_ASSERT(free_nodes <= real_num_node)
528     Вызывает BOOST_ASSERT(free_nodes != 0)
531     Обновляет total_free_nodes операцией += с free_nodes
532     Обновляет total_free_blocks операцией += с it->free_nodes.size() == real_num_node
534     Если (!AlignOnly)
536       Объявляет — hdr_offset_holder *hdr_off_holder = this->priv_first_subblock_from_block(const_cast<block_info_t *>(&*it), num_subblocks, real_block_alignment);
537       Цикл — for (size_type i = 0, max = num_subblocks; i < max; ++i)
538         Объявляет — const size_type offset = size_type(reinterpret_cast<char*>(const_cast<block_info_t *>(&*it)) - reinterpret_cast<char*>(hdr_off_holder));
539         Операция — (void)offset
540         Вызывает BOOST_ASSERT(hdr_off_holder->hdr_offset == offset)
541         Вызывает BOOST_ASSERT(0 == (reinterpret_cast<std::size_t>(hdr_off_holder) & (real_block_alignment - 1)))
542         Вызывает BOOST_ASSERT(0 == (hdr_off_holder->hdr_offset & (real_block_alignment - 1)))
543         Записывает в hdr_off_holder значение move_detail::force_ptr<hdr_offset_holder *>(reinterpret_cast<char*>(hdr_off_holder) + real_block_alignment)
547   Вызывает BOOST_ASSERT(total_free_blocks == m_totally_free_blocks)
548   Вызывает BOOST_ASSERT(total_free_nodes >= m_totally_free_blocks*real_num_node)
```

<a id="sym-1629923"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 553 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_deallocate_free_blocks(const size_type max_free_blocks,const size_type real_num_node,const size_type num_subblocks,const size_type real_block_alignment)
```

AST · строки 553–559

```
556 Если (m_totally_free_blocks > max_free_blocks)
557   Вызывает this->priv_deallocate_free_blocks_impl(max_free_blocks, real_num_node, num_subblocks, real_block_alignment)
```

<a id="sym-1629924"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_first_subblock_from_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 561 · function

```
hdr_offset_holder * boost::container::dtl::private_adaptive_node_pool_impl_common::priv_first_subblock_from_block(block_info_t * block,const size_type num_subblocks,const size_type real_block_alignment) const
```

AST · строки 561–562

```
562 Возвращает this->priv_first_subblock_from_block(block, num_subblocks, real_block_alignment, IsAlignOnly())
```

<a id="sym-1629925"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_first_subblock_from_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 564 · function

```
hdr_offset_holder * boost::container::dtl::private_adaptive_node_pool_impl_common::priv_first_subblock_from_block(block_info_t * block,const size_type num_subblocks,const size_type real_block_alignment,AlignOnlyFalse) const
```

AST · строки 564–572

```
566 Объявляет — hdr_offset_holder *const hdr_off_holder = move_detail::force_ptr<hdr_offset_holder*> (reinterpret_cast<char*>(block) - (num_subblocks-1)*real_block_alignment);
568 Вызывает BOOST_ASSERT(hdr_off_holder->hdr_offset == size_type(reinterpret_cast<char*>(block) - reinterpret_cast<char*>(hdr_off_holder)))
569 Вызывает BOOST_ASSERT(0 == ((std::size_t)hdr_off_holder & (real_block_alignment - 1)))
570 Вызывает BOOST_ASSERT(0 == (hdr_off_holder->hdr_offset & (real_block_alignment - 1)))
571 Возвращает hdr_off_holder
```

<a id="sym-1629926"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_first_subblock_from_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 574 · function

```
hdr_offset_holder * boost::container::dtl::private_adaptive_node_pool_impl_common::priv_first_subblock_from_block(block_info_t * block,const size_type num_subblocks,const size_type real_block_alignment,AlignOnlyTrue) const
```

AST · строки 574–578

```
576 Операция — (void)num_subblocks
576 Операция — (void)real_block_alignment
577 Возвращает move_detail::force_ptr<hdr_offset_holder*>(block)
```

<a id="sym-1629927"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_deallocate_free_blocks_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 580 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_deallocate_free_blocks_impl(const size_type max_free_blocks,const size_type real_num_node,const size_type num_subblocks,const size_type real_block_alignment)
```

AST · строки 580–621

```
583 Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
587 Объявляет — multiallocation_chain chain;
589 Если (Flags & adaptive_pool_flag::size_ordered)
590   Объявляет — const_block_iterator it = m_block_container.cend();
591   Операция — --it
592   Объявляет — size_type totally_free_blocks = m_totally_free_blocks;
594   Цикл — for( ; totally_free_blocks > max_free_blocks; --totally_free_blocks)
595     Вызывает BOOST_ASSERT(it->free_nodes.size() == real_num_node)
596     Объявляет — void *addr = priv_first_subblock_from_block(const_cast<block_info_t*>(&*it), num_subblocks, real_block_alignment);
597     Операция — --it
598     Вызывает block_container_traits_t::erase_last(m_block_container)
599     Вызывает chain.push_front(void_pointer(addr))
602 Иначе
603   Объявляет — const_block_iterator it = m_block_container.cend();
604   Объявляет — size_type totally_free_blocks = m_totally_free_blocks;
606   Цикл с условием — while(totally_free_blocks > max_free_blocks)
607     Операция — --it
608     Если (it->free_nodes.size() == real_num_node)
609       Объявляет — void *addr = priv_first_subblock_from_block(const_cast<block_info_t*>(&*it), num_subblocks, real_block_alignment);
610       Записывает в it значение m_block_container.erase(it)
611       Вызывает chain.push_front(void_pointer(addr))
612       Операция — --totally_free_blocks
616 Вызывает BOOST_ASSERT((m_totally_free_blocks - max_free_blocks) == chain.size())
617 Записывает в m_totally_free_blocks значение max_free_blocks
619 Вызывает this->mp_segment_mngr_base->deallocate_many(chain)
620 Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
```

<a id="sym-1629928"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_fill_chain_remaining_to_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 623 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_fill_chain_remaining_to_block(multiallocation_chain & chain,size_type target_elem_in_chain,block_info_t & c_info,char * mem_address,size_type max_node_in_mem,const size_type real_node_size)
```

AST · строки 623–640

```
628 Вызывает BOOST_ASSERT(chain.size() <= target_elem_in_chain)
631 Объявляет — const size_type left = target_elem_in_chain - chain.size();
632 Объявляет — const size_type add_to_chain = (max_node_in_mem < left) ? max_node_in_mem : left;
633 Объявляет — char *free_mem_address = static_cast<char *>(boost::movelib::to_raw_pointer (chain.incorporate_after(chain.last(), void_pointer(mem_address), real_node_size, add_to_chain)));
636 Если (const size_type free = max_node_in_mem - add_to_chain)
637   Объявляет — free_nodes_t & free_nodes = c_info.free_nodes;
638   Вызывает free_nodes.incorporate_after(free_nodes.last(), void_pointer(free_mem_address), real_node_size, free)
```

<a id="sym-1629929"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_append_from_new_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 643 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_append_from_new_blocks(size_type min_elements,multiallocation_chain & chain,const size_type max_free_blocks,const size_type real_block_alignment,const size_type real_node_size,const size_type real_num_node,const size_type num_subblocks,AlignOnlyTrue)
```

AST · строки 643–677

```
649 Операция — (void)num_subblocks
650 Вызывает BOOST_ASSERT(m_block_container.empty())
651 Вызывает BOOST_ASSERT(min_elements > 0)
652 Объявляет — const size_type n = (min_elements - 1)/real_num_node + 1;
653 Объявляет — const size_type real_block_size = real_block_alignment - PayloadPerAllocation;
654 Объявляет — const size_type target_elem_in_chain = chain.size() + min_elements;
655 Цикл — for(size_type i = 0; i != n; ++i)
658   Объявляет — char *mem_address = static_cast<char*> (mp_segment_mngr_base->allocate_aligned(real_block_size, real_block_alignment));
660   Если (!mem_address)
663     Вызывает this->priv_deallocate_nodes(chain, max_free_blocks, real_num_node, num_subblocks, real_block_alignment)
664     Вызывает throw_bad_alloc()
666   Объявляет — block_info_t &c_info = *new(mem_address, boost_container_new_t())block_info_t();
667   Обновляет mem_address операцией += с HdrSize
668   Вызывает this->priv_fill_chain_remaining_to_block(chain, target_elem_in_chain, c_info, mem_address, real_num_node, real_node_size)
669   Объявляет — const size_type free_nodes = c_info.free_nodes.size();
670   Если (free_nodes)
671     Объявляет — const bool is_full = free_nodes == real_num_node;
672     Вызывает BOOST_ASSERT(free_nodes < real_num_node)
673     Обновляет m_totally_free_blocks операцией += с static_cast<size_type>(is_full)
674     Вызывает block_container_traits_t::insert_was_empty(m_block_container, c_info, is_full)
```

<a id="sym-1629930"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_append_from_new_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 679 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_append_from_new_blocks(size_type min_elements,multiallocation_chain & chain,const size_type max_free_blocks,const size_type real_block_alignment,const size_type real_node_size,const size_type real_num_node,const size_type num_subblocks,AlignOnlyFalse)
```

AST · строки 679–726

```
685 Вызывает BOOST_ASSERT(m_block_container.empty())
686 Вызывает BOOST_ASSERT(min_elements > 0)
687 Объявляет — const size_type n = (min_elements - 1)/real_num_node + 1;
688 Объявляет — const size_type real_block_size = real_block_alignment*num_subblocks - PayloadPerAllocation;
689 Объявляет — const size_type elements_per_subblock_mid = (real_block_alignment - HdrOffsetSize)/real_node_size;
690 Объявляет — const size_type elements_per_subblock_end = (real_block_alignment - HdrOffsetSize - PayloadPerAllocation) / real_node_size;
691 Объявляет — const size_type hdr_subblock_elements = (real_block_alignment - HdrSize - PayloadPerAllocation)/real_node_size;
692 Объявляет — const size_type target_elem_in_chain = chain.size() + min_elements;
694 Цикл — for(size_type i = 0; i != n; ++i)
697   Объявляет — char *mem_address = static_cast<char*> (mp_segment_mngr_base->allocate_aligned(real_block_size, real_block_alignment));
699   Если (!mem_address)
702     Вызывает this->priv_deallocate_nodes(chain, max_free_blocks, real_num_node, num_subblocks, real_block_alignment)
703     Вызывает throw_bad_alloc()
706   Объявляет — char *hdr_addr = mem_address + real_block_alignment*(num_subblocks-1);
707   Объявляет — block_info_t &c_info = *new(hdr_addr, boost_container_new_t())block_info_t();
709   Вызывает BOOST_ASSERT(static_cast<void*>(&static_cast<hdr_offset_holder&>(c_info).hdr_offset) == static_cast<void*>(&c_info))
710   Операция — (void)c_info
711   Цикл — for( size_type subblock = 0, maxsubblock = num_subblocks - 1 ; subblock < maxsubblock ; ++subblock, mem_address += real_block_alignment)
715     Операция — new(mem_address, boost_container_new_t()) hdr_offset_holder(size_type(hdr_addr - mem_address))
716     Объявляет — const size_type elements_per_subblock = (subblock != (maxsubblock - 1)) ? elements_per_subblock_mid : elements_per_subblock_end;
717     Вызывает this->priv_fill_chain_remaining_to_block (chain, target_elem_in_chain, c_info, mem_address + HdrOffsetSize, elements_per_subblock, real_node_size)
720   Вызывает this->priv_fill_chain_remaining_to_block (chain, target_elem_in_chain, c_info, hdr_addr + HdrSize, hdr_subblock_elements, real_node_size)
722   Обновляет m_totally_free_blocks операцией += с static_cast<size_type>(c_info.free_nodes.size() == real_num_node)
723   Если (c_info.free_nodes.size())
724     Вызывает m_block_container.push_front(c_info)
```

<a id="sym-1629931"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_allocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 729 · function

```
void * boost::container::dtl::private_adaptive_node_pool_impl_common::priv_allocate_node(const size_type max_free_blocks,const size_type real_block_alignment,const size_type real_node_size,const size_type real_num_node,const size_type num_subblocks)
```

AST · строки 729–755

```
732 Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
734 Если (!m_block_container.empty())
736   Объявляет — free_nodes_t &free_nodes = m_block_container.begin()->free_nodes;
737   Вызывает BOOST_ASSERT(!free_nodes.empty())
738   Объявляет — const size_type free_nodes_count = free_nodes.size();
739   Объявляет — void *first_node = boost::movelib::to_raw_pointer(free_nodes.pop_front());
740   Если (free_nodes.empty())
741     Вызывает block_container_traits_t::erase_first(m_block_container)
743   Обновляет m_totally_free_blocks операцией -= с static_cast<size_type>(free_nodes_count == real_num_node)
744   Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
745   Возвращает first_node
747 Иначе
748   Объявляет — multiallocation_chain chain;
749   Вызывает this->priv_append_from_new_blocks (1, chain, max_free_blocks, real_block_alignment, real_node_size, real_num_node, num_subblocks, IsAlignOnly())
751   Объявляет — void *node = boost::movelib::to_raw_pointer(chain.pop_front());
752   Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
753   Возвращает node
```

<a id="sym-1629932"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_allocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 757 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_allocate_nodes(const size_type n,multiallocation_chain & chain,const size_type max_free_blocks,const size_type real_block_alignment,const size_type real_node_size,const size_type real_num_node,const size_type num_subblocks)
```

AST с фрагментами · строки 757–809

```
761 Объявляет — size_type i = 0;
762 Операция — BOOST_CONTAINER_TRY{ this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
764 Цикл с условием — while(i != n)
766   Если (m_block_container.empty())
767     Вызывает this->priv_append_from_new_blocks (n - i, chain, max_free_blocks, real_block_alignment, real_node_size, real_num_node, num_subblocks, IsAlignOnly())
769     Вызывает BOOST_ASSERT(m_block_container.empty() || (++m_block_container.cbegin() == m_block_container.cend()))
770     Вызывает BOOST_ASSERT(chain.size() == n)
771     Выходит из ближайшего цикла или switch — break;
773   Объявляет — free_nodes_t &free_nodes = m_block_container.begin()->free_nodes;
774   Объявляет — const size_type free_nodes_count_before = free_nodes.size();
775   Обновляет m_totally_free_blocks операцией -= с static_cast<size_type>(free_nodes_count_before == real_num_node)
776   Объявляет — const size_type num_left = n-i;
777   Объявляет — const size_type num_elems = (num_left < free_nodes_count_before) ? num_left : free_nodes_count_before;
778   Операция — typedef typename free_nodes_t::iterator free_nodes_iterator;
780   Если (num_left < free_nodes_count_before)
781     Объявляет — const free_nodes_iterator it_bbeg(free_nodes.before_begin());
782     Объявляет — free_nodes_iterator it_bend(it_bbeg);
783     Цикл — for(size_type j = 0; j != num_elems; ++j)
784       Операция — ++it_bend
786     Объявляет — free_nodes_iterator it_end = it_bend;
786     Операция — ++it_end
787     Объявляет — free_nodes_iterator it_beg = it_bbeg;
787     Операция — ++it_beg
788     Вызывает free_nodes.erase_after(it_bbeg, it_end, num_elems)
789     Вызывает chain.incorporate_after(chain.last(), &*it_beg, &*it_bend, num_elems)
791     Вызывает BOOST_ASSERT(!free_nodes.empty())
793   Иначе
794     Объявляет — const free_nodes_iterator it_beg(free_nodes.begin()), it_bend(free_nodes.last());
795     Вызывает free_nodes.clear()
796     Вызывает chain.incorporate_after(chain.last(), &*it_beg, &*it_bend, num_elems)
797     Вызывает block_container_traits_t::erase_first(m_block_container)
799   Обновляет i операцией += с num_elems
```

<a id="sym-1629933"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_deallocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 812 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_deallocate_node(void * pElem,const size_type max_free_blocks,const size_type real_num_node,const size_type num_subblocks,const size_type real_block_alignment)
```

AST · строки 812–828

```
816 Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
817 Объявляет — block_info_t &block_info = *this->priv_block_from_node(pElem, real_block_alignment);
818 Объявляет — const size_type prev_free_nodes = block_info.free_nodes.size();
819 Вызывает BOOST_ASSERT(block_info.free_nodes.size() < real_num_node)
822 Вызывает block_info.free_nodes.push_back(void_pointer(pElem))
825 Вызывает this->priv_reinsert_block(block_info, prev_free_nodes == 0, real_num_node)
826 Вызывает this->priv_deallocate_free_blocks(max_free_blocks, real_num_node, num_subblocks, real_block_alignment)
827 Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
```

<a id="sym-1629934"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_deallocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 830 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_deallocate_nodes(multiallocation_chain & nodes,const size_type max_free_blocks,const size_type real_num_node,const size_type num_subblocks,const size_type real_block_alignment)
```

AST · строки 830–882

```
834 Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
839 Объявляет — block_info_t *prev_block_info = 0;
843 Объявляет — bool prev_block_was_empty = false;
844 Операция — typedef typename free_nodes_t::iterator free_nodes_iterator;
846 Объявляет — const free_nodes_iterator itbb(nodes.before_begin()), ite(nodes.end());
847 Объявляет — free_nodes_iterator itf(nodes.begin()), itbf(itbb);
848 Объявляет — size_type splice_node_count = size_type(-1);
849 Цикл с условием — while(itf != ite)
850   Объявляет — void *pElem = boost::movelib::to_raw_pointer(boost::movelib::iterator_to_raw_pointer(itf));
851   Объявляет — block_info_t &block_info = *this->priv_block_from_node(pElem, real_block_alignment);
852   Вызывает BOOST_ASSERT(block_info.free_nodes.size() < real_num_node)
853   Операция — ++splice_node_count
856   Если (&block_info != prev_block_info)
857     Если (prev_block_info)
858       Объявляет — free_nodes_iterator it(itbb);
858       Операция — ++it
859       Вызывает nodes.erase_after(itbb, itf, splice_node_count)
860       Вызывает prev_block_info->free_nodes.incorporate_after(prev_block_info->free_nodes.last(), &*it, &*itbf, splice_node_count)
861       Вызывает this->priv_reinsert_block(*prev_block_info, prev_block_was_empty, real_num_node)
862       Записывает в splice_node_count значение 0
865     Записывает в prev_block_was_empty значение block_info.free_nodes.empty()
866     Записывает в prev_block_info значение &block_info
868   Записывает в itbf значение itf
869   Операция — ++itf
872 Если (prev_block_info)
874   Объявляет — const free_nodes_iterator itfirst(nodes.begin()), itlast(nodes.last());
875   Объявляет — const size_type splice_node_count = nodes.size();
876   Вызывает nodes.clear()
877   Вызывает prev_block_info->free_nodes.incorporate_after(prev_block_info->free_nodes.last(), &*itfirst, &*itlast, splice_node_count)
878   Вызывает this->priv_reinsert_block(*prev_block_info, prev_block_was_empty, real_num_node)
879   Вызывает this->priv_deallocate_free_blocks(max_free_blocks, real_num_node, num_subblocks, real_block_alignment)
881 Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
```

<a id="sym-1629935"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_reinsert_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 884 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_reinsert_block(block_info_t & prev_block_info,const bool prev_block_was_empty,const size_type real_num_node)
```

AST · строки 884–898

```
887 Объявляет — const size_type this_block_free_nodes = prev_block_info.free_nodes.size();
888 Объявляет — const bool is_full = this_block_free_nodes == real_num_node;
891 Обновляет m_totally_free_blocks операцией += с static_cast<size_type>(is_full)
892 Если (prev_block_was_empty)
893   Вызывает block_container_traits_t::insert_was_empty(m_block_container, prev_block_info, is_full)
895 Иначе
896   Вызывает block_container_traits_t::reinsert_was_used(m_block_container, prev_block_info, is_full)
```

<a id="sym-1629936"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_block_from_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 900 · function

```
block_info_t * boost::container::dtl::private_adaptive_node_pool_impl_common::priv_block_from_node(void * node,const size_type real_block_alignment,AlignOnlyFalse) const
```

AST · строки 900–910

```
902 Объявляет — hdr_offset_holder *hdr_off_holder = reinterpret_cast<hdr_offset_holder*>((std::size_t)node & size_type(~(real_block_alignment - 1)));
904 Вызывает BOOST_ASSERT(0 == ((std::size_t)hdr_off_holder & (real_block_alignment - 1)))
905 Вызывает BOOST_ASSERT(0 == (hdr_off_holder->hdr_offset & (real_block_alignment - 1)))
906 Объявляет — block_info_t *block = move_detail::force_ptr<block_info_t *> (reinterpret_cast<char*>(hdr_off_holder) + hdr_off_holder->hdr_offset);
908 Вызывает BOOST_ASSERT(block->hdr_offset == 0)
909 Возвращает block
```

<a id="sym-1629937"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_block_from_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 912 · function

```
block_info_t * boost::container::dtl::private_adaptive_node_pool_impl_common::priv_block_from_node(void * node,const size_type real_block_alignment,AlignOnlyTrue) const
```

AST · строки 912–915

```
914 Возвращает (block_info_t *)((std::size_t)node & std::size_t(~(real_block_alignment - 1)))
```

<a id="sym-1629938"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_block_from_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 917 · function

```
block_info_t * boost::container::dtl::private_adaptive_node_pool_impl_common::priv_block_from_node(void * node,const size_type real_block_alignment) const
```

AST · строки 917–918

```
918 Возвращает this->priv_block_from_node(node, real_block_alignment, IsAlignOnly())
```

<a id="sym-1629939"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::priv_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 921 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::priv_clear(const size_type num_subblocks,const size_type real_block_alignment,const size_type real_num_node)
```

AST · строки 921–941

```
923 Ветка препроцессора — #ifndef NDEBUG
924   Объявляет — block_iterator it = m_block_container.begin();
925   Объявляет — block_iterator itend = m_block_container.end();
926   Объявляет — size_type n_free_nodes = 0;
927   Цикл — for(; it != itend; ++it)
929     Вызывает BOOST_ASSERT(it->free_nodes.size() == real_num_node)
930     Операция — ++n_free_nodes
932   Вызывает BOOST_ASSERT(n_free_nodes == m_totally_free_blocks)
935 Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
936 Объявляет — multiallocation_chain chain;
937 Вызывает m_block_container.clear_and_dispose(block_destroyer(this, chain, num_subblocks, real_block_alignment, real_num_node))
938 Вызывает this->mp_segment_mngr_base->deallocate_many(chain)
939 Записывает в m_totally_free_blocks значение 0
940 Вызывает this->priv_invariants(real_num_node, num_subblocks, real_block_alignment)
```

<a id="sym-1629940"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::private_adaptive_node_pool_impl_common

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 944 · function

```
boost::container::dtl::private_adaptive_node_pool_impl_common::private_adaptive_node_pool_impl_common(segment_manager_base_type * segment_mngr_base)
```

AST · строки 944–949

```
946 Инициализирует — : mp_segment_mngr_base(segment_mngr_base) , m_block_container() , m_totally_free_blocks(0)
949 Пустое тело функции.
```

<a id="sym-1629941"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::num_free_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 951 · function

```
size_type boost::container::dtl::private_adaptive_node_pool_impl_common::num_free_nodes()
```

AST · строки 951–960

```
953 Операция — typedef typename block_container_t::const_iterator citerator;
954 Объявляет — size_type count = 0;
955 Объявляет — citerator it (m_block_container.begin()), itend(m_block_container.end());
956 Цикл — for(; it != itend; ++it)
957   Обновляет count операцией += с it->free_nodes.size()
959 Возвращает count
```

<a id="sym-1629942"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 962 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_common::swap(private_adaptive_node_pool_impl_common & other)
```

AST · строки 962–967

```
964 Вызывает std::swap(mp_segment_mngr_base, other.mp_segment_mngr_base)
965 Вызывает std::swap(m_totally_free_blocks, other.m_totally_free_blocks)
966 Вызывает m_block_container.swap(other.m_block_container)
```

<a id="sym-1629943"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_common::get_segment_manager_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 970 · function

```
segment_manager_base_type * boost::container::dtl::private_adaptive_node_pool_impl_common::get_segment_manager_base() const
```

Возвращает результат boost::movelib::to_raw_pointer с аргументами mp_segment_mngr_base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–971

```
971 Возвращает boost::movelib::to_raw_pointer(mp_segment_mngr_base)
```

<a id="sym-1629944"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::private_adaptive_node_pool_impl_ct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1039 · prototype

```
boost::container::dtl::private_adaptive_node_pool_impl_ct::private_adaptive_node_pool_impl_ct()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1629945"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::private_adaptive_node_pool_impl_ct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1040 · prototype

```
boost::container::dtl::private_adaptive_node_pool_impl_ct::private_adaptive_node_pool_impl_ct(const private_adaptive_node_pool_impl_ct &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629946"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1041 · prototype

```
private_adaptive_node_pool_impl_ct & boost::container::dtl::private_adaptive_node_pool_impl_ct::operator =(const private_adaptive_node_pool_impl_ct &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629947"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::private_adaptive_node_pool_impl_ct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1075 · function

```
boost::container::dtl::private_adaptive_node_pool_impl_ct::private_adaptive_node_pool_impl_ct(typename base_t::segment_manager_base_type * segment_mngr_base)
```

AST · строки 1075–1078

```
1077 Инициализирует — : base_t(segment_mngr_base)
1078 Пустое тело функции.
```

<a id="sym-1629948"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::~private_adaptive_node_pool_impl_ct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1081 · function

```
boost::container::dtl::private_adaptive_node_pool_impl_ct::~private_adaptive_node_pool_impl_ct()
```

Передаёт управление this->priv_clear с аргументами NumSubBlocks, data_t::alignment, RealNumNode. Сам вызов записан как отдельная инструкция.

AST · строки 1081–1082

```
1082 Вызывает this->priv_clear(NumSubBlocks, data_t::alignment, RealNumNode)
```

<a id="sym-1629949"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::get_real_num_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1084 · function

```
size_type boost::container::dtl::private_adaptive_node_pool_impl_ct::get_real_num_node() const
```

AST · строки 1084–1085

```
1085 Возвращает RealNumNode
```

<a id="sym-1629950"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::allocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1088 · function

```
void * boost::container::dtl::private_adaptive_node_pool_impl_ct::allocate_node()
```

AST · строки 1088–1092

```
1090 Возвращает this->priv_allocate_node (MaxFreeBlocks, data_t::alignment, RealNodeSize, RealNumNode, NumSubBlocks)
```

<a id="sym-1629951"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::allocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1096 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_ct::allocate_nodes(const size_type n,multiallocation_chain & chain)
```

AST · строки 1096–1100

```
1098 Вызывает this->priv_allocate_nodes (n, chain, MaxFreeBlocks, data_t::alignment, RealNodeSize, RealNumNode, NumSubBlocks)
```

<a id="sym-1629952"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::deallocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1103 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_ct::deallocate_node(void * pElem)
```

Передаёт управление this->priv_deallocate_node с аргументами pElem, MaxFreeBlocks, RealNumNode, NumSubBlocks, RealBlockAlignment. Сам вызов записан как отдельная инструкция.

AST · строки 1103–1106

```
1105 Вызывает this->priv_deallocate_node(pElem, MaxFreeBlocks, RealNumNode, NumSubBlocks, RealBlockAlignment)
```

<a id="sym-1629953"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::deallocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1109 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_ct::deallocate_nodes(multiallocation_chain & nodes)
```

Передаёт управление this->priv_deallocate_nodes с аргументами nodes, MaxFreeBlocks, RealNumNode, NumSubBlocks, data_t::alignment. Сам вызов записан как отдельная инструкция.

AST · строки 1109–1112

```
1111 Вызывает this->priv_deallocate_nodes(nodes, MaxFreeBlocks, RealNumNode, NumSubBlocks, data_t::alignment)
```

<a id="sym-1629954"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1114 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_ct::deallocate_free_blocks()
```

Передаёт управление this->priv_deallocate_free_blocks с аргументами 0, RealNumNode, NumSubBlocks, data_t::alignment. Сам вызов записан как отдельная инструкция.

AST · строки 1114–1115

```
1115 Вызывает this->priv_deallocate_free_blocks(0, RealNumNode, NumSubBlocks, data_t::alignment)
```

<a id="sym-1629955"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_ct::deallocate_free_chunks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1118 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_ct::deallocate_free_chunks()
```

Передаёт управление this->priv_deallocate_free_blocks с аргументами 0, RealNumNode, NumSubBlocks, data_t::alignment. Сам вызов записан как отдельная инструкция.

AST · строки 1118–1119

```
1119 Вызывает this->priv_deallocate_free_blocks(0, RealNumNode, NumSubBlocks, data_t::alignment)
```

<a id="sym-1629956"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt_data::private_adaptive_node_pool_impl_rt_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1132 · function

```
boost::container::dtl::private_adaptive_node_pool_impl_rt_data::private_adaptive_node_pool_impl_rt_data(size_type max_free_blocks,size_type real_node_size)
```

AST · строки 1132–1135

```
1133 Инициализирует — : m_max_free_blocks(max_free_blocks), m_real_node_size(real_node_size) , m_real_block_alignment(), m_num_subblocks(), m_real_num_node()
1135 Пустое тело функции.
```

<a id="sym-1629957"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::private_adaptive_node_pool_impl_rt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1158 · prototype

```
boost::container::dtl::private_adaptive_node_pool_impl_rt::private_adaptive_node_pool_impl_rt()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1629958"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::private_adaptive_node_pool_impl_rt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1159 · prototype

```
boost::container::dtl::private_adaptive_node_pool_impl_rt::private_adaptive_node_pool_impl_rt(const private_adaptive_node_pool_impl_rt &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629959"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1160 · prototype

```
private_adaptive_node_pool_impl_rt & boost::container::dtl::private_adaptive_node_pool_impl_rt::operator =(const private_adaptive_node_pool_impl_rt &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1629960"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::private_adaptive_node_pool_impl_rt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1183 · function

```
boost::container::dtl::private_adaptive_node_pool_impl_rt::private_adaptive_node_pool_impl_rt(segment_manager_base_type * segment_mngr_base,size_type node_size,size_type nodes_per_block,size_type max_free_blocks,unsigned char overhead_percent)
```

AST · строки 1183–1209

```
1190 Инициализирует — : data_t(max_free_blocks, lcm(node_size, size_type(alignment_of<void_pointer>::value))) , impl_t(segment_mngr_base)
1193 Если (AlignOnly)
1194   Записывает в this->m_real_block_alignment значение upper_power_of_2(HdrSize + this->m_real_node_size*nodes_per_block)
1195   Записывает в this->m_real_num_node значение (this->m_real_block_alignment - PayloadPerAllocation - HdrSize)/this->m_real_node_size
1197 Иначе
1198   Вызывает candidate_power_of_2_rt ( upper_power_of_2(HdrSize + PayloadPerAllocation + this->m_real_node_size) , this->m_real_node_size , PayloadPerAllocation , nodes_per_block , HdrSize , HdrOffsetSize , overhead_percent , this->m_real_block_alignment , this->m_num_subblocks , this->m_real_num_node)
```

<a id="sym-1629961"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::~private_adaptive_node_pool_impl_rt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1212 · function

```
boost::container::dtl::private_adaptive_node_pool_impl_rt::~private_adaptive_node_pool_impl_rt()
```

Передаёт управление this->priv_clear с аргументами this->m_num_subblocks, this->m_real_block_alignment, this->m_real_num_node. Сам вызов записан как отдельная инструкция.

AST · строки 1212–1213

```
1213 Вызывает this->priv_clear(this->m_num_subblocks, this->m_real_block_alignment, this->m_real_num_node)
```

<a id="sym-1629962"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::get_real_num_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1215 · function

```
size_type boost::container::dtl::private_adaptive_node_pool_impl_rt::get_real_num_node() const
```

AST · строки 1215–1216

```
1216 Возвращает this->m_real_num_node
```

<a id="sym-1629963"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::allocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1219 · function

```
void * boost::container::dtl::private_adaptive_node_pool_impl_rt::allocate_node()
```

AST · строки 1219–1223

```
1221 Возвращает this->priv_allocate_node (this->m_max_free_blocks, this->m_real_block_alignment, this->m_real_node_size, this->m_real_num_node, this->m_num_subblocks)
```

<a id="sym-1629964"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::allocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1227 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_rt::allocate_nodes(const size_type n,multiallocation_chain & chain)
```

AST · строки 1227–1232

```
1230 Вызывает this->priv_allocate_nodes (n, chain, this->m_max_free_blocks, this->m_real_block_alignment, this->m_real_node_size, this->m_real_num_node, this->m_num_subblocks)
```

<a id="sym-1629965"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::deallocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1235 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_rt::deallocate_node(void * pElem)
```

Передаёт управление this->priv_deallocate_node с аргументами pElem, this->m_max_free_blocks, this->m_real_num_node, this->m_num_subblocks, this->m_real_block_alignment. Сам вызов записан как отдельная инструкция.

AST · строки 1235–1238

```
1237 Вызывает this->priv_deallocate_node(pElem, this->m_max_free_blocks, this->m_real_num_node, this->m_num_subblocks, this->m_real_block_alignment)
```

<a id="sym-1629966"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::deallocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1241 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_rt::deallocate_nodes(multiallocation_chain & nodes)
```

Передаёт управление this->priv_deallocate_nodes с аргументами nodes, this->m_max_free_blocks, this->m_real_num_node, this->m_num_subblocks, this->m_real_block_alignment. Сам вызов записан как отдельная инструкция.

AST · строки 1241–1244

```
1243 Вызывает this->priv_deallocate_nodes(nodes, this->m_max_free_blocks, this->m_real_num_node, this->m_num_subblocks, this->m_real_block_alignment)
```

<a id="sym-1629967"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1246 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_rt::deallocate_free_blocks()
```

Передаёт управление this->priv_deallocate_free_blocks с аргументами 0, this->m_real_num_node, this->m_num_subblocks, this->m_real_block_alignment. Сам вызов записан как отдельная инструкция.

AST · строки 1246–1247

```
1247 Вызывает this->priv_deallocate_free_blocks(0, this->m_real_num_node, this->m_num_subblocks, this->m_real_block_alignment)
```

<a id="sym-1629968"></a>

## boost::container::dtl::private_adaptive_node_pool_impl_rt::deallocate_free_chunks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/adaptive_node_pool_impl.hpp, строка 1250 · function

```
void boost::container::dtl::private_adaptive_node_pool_impl_rt::deallocate_free_chunks()
```

Передаёт управление this->priv_deallocate_free_blocks с аргументами 0, this->m_real_num_node, this->m_num_subblocks, this->m_real_block_alignment. Сам вызов записан как отдельная инструкция.

AST · строки 1250–1251

```
1251 Вызывает this->priv_deallocate_free_blocks(0, this->m_real_num_node, this->m_num_subblocks, this->m_real_block_alignment)
```

<a id="sym-1629969"></a>

## boost::container::dtl::move_insert_range_proxy::move_insert_range_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 53 · function

```
boost::container::dtl::move_insert_range_proxy::move_insert_range_proxy(FwdIt first)
```

AST · строки 53–55

```
54 Инициализирует — : first_(first)
55 Пустое тело функции.
```

<a id="sym-1629970"></a>

## boost::container::dtl::move_insert_range_proxy::uninitialized_copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 58 · function

```
void boost::container::dtl::move_insert_range_proxy::uninitialized_copy_n_and_update(Allocator & a,Iterator p,std::size_t n)
```

AST · строки 58–62

```
60 Записывает в this->first_ значение ::boost::container::uninitialized_move_alloc_n_source (a, this->first_, n, p)
```

<a id="sym-1629971"></a>

## boost::container::dtl::move_insert_range_proxy::copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 65 · function

```
void boost::container::dtl::move_insert_range_proxy::copy_n_and_update(Allocator &,Iterator p,std::size_t n)
```

AST · строки 65–68

```
67 Записывает в this->first_ значение ::boost::container::move_n_source(this->first_, n, p)
```

<a id="sym-1629972"></a>

## boost::container::dtl::insert_range_proxy::insert_range_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 79 · function

```
boost::container::dtl::insert_range_proxy::insert_range_proxy(FwdIt first)
```

AST · строки 79–81

```
80 Инициализирует — : first_(first)
81 Пустое тело функции.
```

<a id="sym-1629973"></a>

## boost::container::dtl::insert_range_proxy::uninitialized_copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 84 · function

```
void boost::container::dtl::insert_range_proxy::uninitialized_copy_n_and_update(Allocator & a,Iterator p,std::size_t n)
```

AST · строки 84–87

```
86 Записывает в this->first_ значение ::boost::container::uninitialized_copy_alloc_n_source(a, this->first_, n, p)
```

<a id="sym-1629974"></a>

## boost::container::dtl::insert_range_proxy::copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 90 · function

```
void boost::container::dtl::insert_range_proxy::copy_n_and_update(Allocator &,Iterator p,std::size_t n)
```

AST · строки 90–93

```
92 Записывает в this->first_ значение ::boost::container::copy_n_source(this->first_, n, p)
```

<a id="sym-1629975"></a>

## boost::container::dtl::insert_n_copies_proxy::insert_n_copies_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 104 · function

```
boost::container::dtl::insert_n_copies_proxy::insert_n_copies_proxy(const value_type & v)
```

AST · строки 104–106

```
105 Инициализирует — : v_(v)
106 Пустое тело функции.
```

<a id="sym-1629976"></a>

## boost::container::dtl::insert_n_copies_proxy::uninitialized_copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 109 · function

```
void boost::container::dtl::insert_n_copies_proxy::uninitialized_copy_n_and_update(Allocator & a,Iterator p,std::size_t n) const
```

Передаёт управление boost::container::uninitialized_fill_alloc_n с аргументами a, v_, n, p. Сам вызов записан как отдельная инструкция.

AST · строки 109–110

```
110 Вызывает boost::container::uninitialized_fill_alloc_n(a, v_, n, p)
```

<a id="sym-1629977"></a>

## boost::container::dtl::insert_n_copies_proxy::copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 113 · function

```
void boost::container::dtl::insert_n_copies_proxy::copy_n_and_update(Allocator &,Iterator p,std::size_t n) const
```

AST · строки 113–120

```
115 Цикл с условием — while (n)
116   Операция — --n
117   Записывает в *p значение v_
118   Операция — ++p
```

<a id="sym-1629978"></a>

## boost::container::dtl::insert_value_initialized_n_proxy::uninitialized_copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 133 · function

```
void boost::container::dtl::insert_value_initialized_n_proxy::uninitialized_copy_n_and_update(Allocator & a,Iterator p,std::size_t n) const
```

Передаёт управление boost::container::uninitialized_value_init_alloc_n с аргументами a, n, p. Сам вызов записан как отдельная инструкция.

AST · строки 133–134

```
134 Вызывает boost::container::uninitialized_value_init_alloc_n(a, n, p)
```

<a id="sym-1629979"></a>

## boost::container::dtl::insert_value_initialized_n_proxy::copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 137 · function

```
void boost::container::dtl::insert_value_initialized_n_proxy::copy_n_and_update(Allocator & a,Iterator p,std::size_t n) const
```

AST · строки 137–148

```
139 Цикл с условием — while (n)
140   Операция — --n
141   Объявляет — storage_t v;
142   Вызывает alloc_traits::construct(a, (value_type*)&v)
143   Объявляет — value_type *vp = move_detail::launder_cast<value_type *>(&v);
144   Объявляет — value_destructor<Allocator> on_exit(a, *vp);
144   Операция — (void)on_exit
145   Записывает в *p значение ::boost::move(*vp)
146   Операция — ++p
```

<a id="sym-1629980"></a>

## boost::container::dtl::insert_default_initialized_n_proxy::uninitialized_copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 159 · function

```
void boost::container::dtl::insert_default_initialized_n_proxy::uninitialized_copy_n_and_update(Allocator & a,Iterator p,std::size_t n) const
```

Передаёт управление boost::container::uninitialized_default_init_alloc_n с аргументами a, n, p. Сам вызов записан как отдельная инструкция.

AST · строки 159–160

```
160 Вызывает boost::container::uninitialized_default_init_alloc_n(a, n, p)
```

<a id="sym-1629981"></a>

## boost::container::dtl::insert_default_initialized_n_proxy::copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 163 · function

```
void boost::container::dtl::insert_default_initialized_n_proxy::copy_n_and_update(Allocator & a,Iterator p,std::size_t n) const
```

AST · строки 163–176

```
165 Если (!is_pod<value_type>::value)
166   Цикл с условием — while (n)
167     Операция — --n
168     Объявляет — typename dtl::aligned_storage<sizeof(value_type), dtl::alignment_of<value_type>::value>::type v;
169     Вызывает alloc_traits::construct(a, (value_type*)&v, default_init)
170     Объявляет — value_type *vp = move_detail::launder_cast<value_type *>(&v);
171     Объявляет — value_destructor<Allocator> on_exit(a, *vp);
171     Операция — (void)on_exit
172     Записывает в *p значение ::boost::move(*vp)
173     Операция — ++p
```

<a id="sym-1629982"></a>

## boost::container::dtl::insert_copy_proxy::insert_copy_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 187 · function

```
boost::container::dtl::insert_copy_proxy::insert_copy_proxy(const value_type & v)
```

AST · строки 187–189

```
188 Инициализирует — : v_(v)
189 Пустое тело функции.
```

<a id="sym-1629983"></a>

## boost::container::dtl::insert_copy_proxy::uninitialized_copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 192 · function

```
void boost::container::dtl::insert_copy_proxy::uninitialized_copy_n_and_update(Allocator & a,Iterator p,std::size_t n) const
```

AST · строки 192–196

```
194 Вызывает BOOST_ASSERT(n == 1)
194 Операция — (void)n
195 Вызывает alloc_traits::construct( a, boost::movelib::iterator_to_raw_pointer(p), v_)
```

<a id="sym-1629984"></a>

## boost::container::dtl::insert_copy_proxy::copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 199 · function

```
void boost::container::dtl::insert_copy_proxy::copy_n_and_update(Allocator &,Iterator p,std::size_t n) const
```

AST · строки 199–203

```
201 Вызывает BOOST_ASSERT(n == 1)
201 Операция — (void)n
202 Записывает в *p значение v_
```

<a id="sym-1629985"></a>

## boost::container::dtl::insert_move_proxy::insert_move_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 217 · function

```
boost::container::dtl::insert_move_proxy::insert_move_proxy(value_type & v)
```

AST · строки 217–219

```
218 Инициализирует — : v_(v)
219 Пустое тело функции.
```

<a id="sym-1629986"></a>

## boost::container::dtl::insert_move_proxy::uninitialized_copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 222 · function

```
void boost::container::dtl::insert_move_proxy::uninitialized_copy_n_and_update(Allocator & a,Iterator p,std::size_t n) const
```

AST · строки 222–226

```
224 Вызывает BOOST_ASSERT(n == 1)
224 Операция — (void)n
225 Вызывает alloc_traits::construct( a, boost::movelib::iterator_to_raw_pointer(p), ::boost::move(v_) )
```

<a id="sym-1629987"></a>

## boost::container::dtl::insert_move_proxy::copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 229 · function

```
void boost::container::dtl::insert_move_proxy::copy_n_and_update(Allocator &,Iterator p,std::size_t n) const
```

AST · строки 229–233

```
231 Вызывает BOOST_ASSERT(n == 1)
231 Операция — (void)n
232 Записывает в *p значение ::boost::move(v_)
```

<a id="sym-1629988"></a>

## boost::container::dtl::get_insert_value_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 239 · function

```
insert_move_proxy<Allocator> boost::container::dtl::get_insert_value_proxy(BOOST_RV_REF (typename boost::container::iterator_traits<It>::value_type)v)
```

AST · строки 239–242

```
241 Возвращает insert_move_proxy<Allocator>(v)
```

<a id="sym-1629989"></a>

## boost::container::dtl::get_insert_value_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 245 · function

```
insert_copy_proxy<Allocator> boost::container::dtl::get_insert_value_proxy(const typename boost::container::iterator_traits<It>::value_type & v)
```

AST · строки 245–248

```
247 Возвращает insert_copy_proxy<Allocator>(v)
```

<a id="sym-1629990"></a>

## boost::container::dtl::insert_nonmovable_emplace_proxy::insert_nonmovable_emplace_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 270 · function

```
boost::container::dtl::insert_nonmovable_emplace_proxy::insert_nonmovable_emplace_proxy(BOOST_FWD_REF (Args)...args)
```

AST · строки 270–272

```
271 Инициализирует — : args_(args...)
272 Пустое тело функции.
```

<a id="sym-1629991"></a>

## boost::container::dtl::insert_nonmovable_emplace_proxy::uninitialized_copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 275 · function

```
void boost::container::dtl::insert_nonmovable_emplace_proxy::uninitialized_copy_n_and_update(Allocator & a,Iterator p,std::size_t n)
```

AST · строки 275–276

```
276 Вызывает this->priv_uninitialized_copy_some_and_update(a, index_tuple_t(), p, n)
```

<a id="sym-1629992"></a>

## boost::container::dtl::insert_nonmovable_emplace_proxy::priv_uninitialized_copy_some_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 280 · function

```
void boost::container::dtl::insert_nonmovable_emplace_proxy::priv_uninitialized_copy_some_and_update(Allocator & a,const index_tuple<IdxPack...> &,Iterator p,std::size_t n)
```

AST · строки 280–284

```
282 Вызывает BOOST_ASSERT(n == 1)
282 Операция — (void)n
283 Вызывает alloc_traits::construct( a, boost::movelib::iterator_to_raw_pointer(p), ::boost::forward<Args>(get<IdxPack>(this->args_))... )
```

<a id="sym-1629993"></a>

## boost::container::dtl::insert_emplace_proxy::insert_emplace_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 301 · function

```
boost::container::dtl::insert_emplace_proxy::insert_emplace_proxy(BOOST_FWD_REF (Args)...args)
```

AST · строки 301–303

```
302 Инициализирует — : base_t(::boost::forward<Args>(args)...)
303 Пустое тело функции.
```

<a id="sym-1629994"></a>

## boost::container::dtl::insert_emplace_proxy::copy_n_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 306 · function

```
void boost::container::dtl::insert_emplace_proxy::copy_n_and_update(Allocator & a,Iterator p,std::size_t n)
```

AST · строки 306–307

```
307 Вызывает this->priv_copy_some_and_update(a, index_tuple_t(), p, n)
```

<a id="sym-1629995"></a>

## boost::container::dtl::insert_emplace_proxy::priv_copy_some_and_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 312 · function

```
void boost::container::dtl::insert_emplace_proxy::priv_copy_some_and_update(Allocator & a,const index_tuple<IdxPack...> &,Iterator p,std::size_t n)
```

AST с фрагментами · строки 312–327

```
314 Вызывает BOOST_ASSERT(n ==1)
314 Операция — (void)n
315 Объявляет — typename dtl::aligned_storage<sizeof(value_type), dtl::alignment_of<value_type>::value>::type v;
316 Вызывает alloc_traits::construct(a, (value_type*)&v, ::boost::forward<Args>(get<IdxPack>(this->args_))...)
317 Объявляет — value_type *vp = move_detail::launder_cast<value_type *>(&v);
318 Операция — BOOST_CONTAINER_TRY{ *p = ::boost::move(*vp)
```

<a id="sym-1629996"></a>

## boost::container::dtl::insert_emplace_proxy::insert_emplace_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 337 · function

```
boost::container::dtl::insert_emplace_proxy::insert_emplace_proxy(typename boost::container::allocator_traits<Allocator>::value_type && v)
```

AST · строки 337–339

```
338 Инициализирует — : insert_move_proxy<Allocator>(v)
339 Пустое тело функции.
```

<a id="sym-1629997"></a>

## boost::container::dtl::insert_emplace_proxy::insert_emplace_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 354 · function

```
boost::container::dtl::insert_emplace_proxy::insert_emplace_proxy(const typename boost::container::allocator_traits<Allocator>::value_type & v)
```

AST · строки 354–356

```
355 Инициализирует — : insert_copy_proxy<Allocator>(v)
356 Пустое тело функции.
```

<a id="sym-1629998"></a>

## boost::container::dtl::insert_emplace_proxy::insert_emplace_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 365 · function

```
boost::container::dtl::insert_emplace_proxy::insert_emplace_proxy(const typename boost::container::allocator_traits<Allocator>::value_type & v)
```

AST · строки 365–367

```
366 Инициализирует — : insert_copy_proxy<Allocator>(v)
367 Пустое тело функции.
```

<a id="sym-1629999"></a>

## boost::container::dtl::insert_emplace_proxy::insert_emplace_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 378 · function

```
boost::container::dtl::insert_emplace_proxy::insert_emplace_proxy(const typename boost::container::allocator_traits<Allocator>::value_type & v)
```

AST · строки 378–380

```
379 Инициализирует — : insert_copy_proxy<Allocator>(v)
380 Пустое тело функции.
```

<a id="sym-1630000"></a>

## boost::container::dtl::insert_emplace_proxy_arg1::insert_emplace_proxy_arg1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 465 · function

```
boost::container::dtl::insert_emplace_proxy_arg1::insert_emplace_proxy_arg1(typename boost::container::allocator_traits<Allocator>::value_type & v)
```

AST · строки 465–467

```
466 Инициализирует — : insert_move_proxy<Allocator>(v)
467 Пустое тело функции.
```

