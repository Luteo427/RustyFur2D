# Записи 1807001–1808000

[По модулям](README.md) · [Предыдущий том](symbols-1807.md) · [Следующий том](symbols-1809.md)

<a id="sym-1807001"></a>

## test_shuffling_as_value

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_shuffling.cpp, строка 134 · function

```
void test_shuffling_as_value()
```

AST · строки 134–177

```
136 Объявляет — Tensor<float, 4, DataLayout> tensor(2,3,5,7);
137 Вызывает tensor.setRandom()
138 Объявляет — array<ptrdiff_t, 4> shuffles;
139 Записывает в shuffles[2] значение 0
140 Записывает в shuffles[3] значение 1
141 Записывает в shuffles[1] значение 2
142 Записывает в shuffles[0] значение 3
143 Объявляет — Tensor<float, 4, DataLayout> shuffle(5,7,3,2);
144 Записывает в shuffle.shuffle(shuffles) значение tensor
146 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(0), 5)
147 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(1), 7)
148 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(2), 3)
149 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(3), 2)
151 Цикл — for (int i = 0; i < 2; ++i)
152   Цикл — for (int j = 0; j < 3; ++j)
153     Цикл — for (int k = 0; k < 5; ++k)
154       Цикл — for (int l = 0; l < 7; ++l)
155         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), shuffle(k,l,j,i))
161 Объявляет — array<ptrdiff_t, 4> no_shuffle;
162 Записывает в no_shuffle[0] значение 0
163 Записывает в no_shuffle[1] значение 1
164 Записывает в no_shuffle[2] значение 2
165 Записывает в no_shuffle[3] значение 3
166 Объявляет — Tensor<float, 4, DataLayout> shuffle2(5,7,3,2);
167 Записывает в shuffle2.shuffle(shuffles) значение tensor.shuffle(no_shuffle)
168 Цикл — for (int i = 0; i < 5; ++i)
169   Цикл — for (int j = 0; j < 7; ++j)
170     Цикл — for (int k = 0; k < 3; ++k)
171       Цикл — for (int l = 0; l < 2; ++l)
172         Вызывает VERIFY_IS_EQUAL(shuffle2(i,j,k,l), shuffle(i,j,k,l))
```

<a id="sym-1807002"></a>

## test_shuffle_unshuffle

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_shuffling.cpp, строка 181 · function

```
void test_shuffle_unshuffle()
```

AST · строки 181–215

```
183 Объявляет — Tensor<float, 4, DataLayout> tensor(2,3,5,7);
184 Вызывает tensor.setRandom()
187 Объявляет — array<ptrdiff_t, 4> shuffles;
188 Цикл — for (int i = 0; i < 4; ++i)
189   Записывает в shuffles[i] значение i
191 Объявляет — array<ptrdiff_t, 4> shuffles_inverse;
192 Цикл — for (int i = 0; i < 4; ++i)
193   Объявляет — const ptrdiff_t index = internal::random<ptrdiff_t>(i, 3);
194   Записывает в shuffles_inverse[shuffles[index]] значение i
195   Вызывает std::swap(shuffles[i], shuffles[index])
198 Объявляет — Tensor<float, 4, DataLayout> shuffle;
199 Записывает в shuffle значение tensor.shuffle(shuffles).shuffle(shuffles_inverse)
201 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(0), 2)
202 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(1), 3)
203 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(2), 5)
204 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(3), 7)
206 Цикл — for (int i = 0; i < 2; ++i)
207   Цикл — for (int j = 0; j < 3; ++j)
208     Цикл — for (int k = 0; k < 5; ++k)
209       Цикл — for (int l = 0; l < 7; ++l)
210         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), shuffle(i,j,k,l))
```

<a id="sym-1807003"></a>

## test_empty_shuffling

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_shuffling.cpp, строка 219 · function

```
void test_empty_shuffling()
```

AST · строки 219–268

```
221 Объявляет — Tensor<float, 4, DataLayout> tensor(2,3,0,7);
222 Вызывает tensor.setRandom()
223 Объявляет — array<ptrdiff_t, 4> shuffles;
224 Записывает в shuffles[0] значение 0
225 Записывает в shuffles[1] значение 1
226 Записывает в shuffles[2] значение 2
227 Записывает в shuffles[3] значение 3
229 Объявляет — Tensor<float, 4, DataLayout> no_shuffle;
230 Записывает в no_shuffle значение tensor.shuffle(shuffles)
232 Вызывает VERIFY_IS_EQUAL(no_shuffle.dimension(0), 2)
233 Вызывает VERIFY_IS_EQUAL(no_shuffle.dimension(1), 3)
234 Вызывает VERIFY_IS_EQUAL(no_shuffle.dimension(2), 0)
235 Вызывает VERIFY_IS_EQUAL(no_shuffle.dimension(3), 7)
237 Цикл — for (int i = 0; i < 2; ++i)
238   Цикл — for (int j = 0; j < 3; ++j)
239     Цикл — for (int k = 0; k < 0; ++k)
240       Цикл — for (int l = 0; l < 7; ++l)
241         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), no_shuffle(i,j,k,l))
247 Записывает в shuffles[0] значение 2
248 Записывает в shuffles[1] значение 3
249 Записывает в shuffles[2] значение 1
250 Записывает в shuffles[3] значение 0
251 Объявляет — Tensor<float, 4, DataLayout> shuffle;
252 Записывает в shuffle значение tensor.shuffle(shuffles)
254 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(0), 0)
255 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(1), 7)
256 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(2), 3)
257 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(3), 2)
259 Цикл — for (int i = 0; i < 2; ++i)
260   Цикл — for (int j = 0; j < 3; ++j)
261     Цикл — for (int k = 0; k < 0; ++k)
262       Цикл — for (int l = 0; l < 7; ++l)
263         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), shuffle(k,l,j,i))
```

<a id="sym-1807004"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_shuffling.cpp, строка 271 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_shuffling)
```

AST · строки 271–283

```
273 Вызывает CALL_SUBTEST(test_simple_shuffling<ColMajor>())
274 Вызывает CALL_SUBTEST(test_simple_shuffling<RowMajor>())
275 Вызывает CALL_SUBTEST(test_expr_shuffling<ColMajor>())
276 Вызывает CALL_SUBTEST(test_expr_shuffling<RowMajor>())
277 Вызывает CALL_SUBTEST(test_shuffling_as_value<ColMajor>())
278 Вызывает CALL_SUBTEST(test_shuffling_as_value<RowMajor>())
279 Вызывает CALL_SUBTEST(test_shuffle_unshuffle<ColMajor>())
280 Вызывает CALL_SUBTEST(test_shuffle_unshuffle<RowMajor>())
281 Вызывает CALL_SUBTEST(test_empty_shuffling<ColMajor>())
282 Вызывает CALL_SUBTEST(test_empty_shuffling<RowMajor>())
```

<a id="sym-1807005"></a>

## test_simple_shuffling_sycl

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_shuffling_sycl.cpp, строка 30 · function

```
void test_simple_shuffling_sycl(const Eigen::SyclDevice & sycl_device)
```

AST · строки 30–104

```
31 Объявляет — IndexType sizeDim1 = 2;
32 Объявляет — IndexType sizeDim2 = 3;
33 Объявляет — IndexType sizeDim3 = 5;
34 Объявляет — IndexType sizeDim4 = 7;
35 Объявляет — array<IndexType, 4> tensorRange = {{sizeDim1, sizeDim2, sizeDim3, sizeDim4}};
36 Объявляет — Tensor<DataType, 4, DataLayout, IndexType> tensor(tensorRange);
37 Объявляет — Tensor<DataType, 4, DataLayout, IndexType> no_shuffle(tensorRange);
38 Вызывает tensor.setRandom()
40 Объявляет — const size_t buffSize = tensor.size() * sizeof(DataType);
41 Объявляет — array<IndexType, 4> shuffles;
42 Записывает в shuffles[0] значение 0
43 Записывает в shuffles[1] значение 1
44 Записывает в shuffles[2] значение 2
45 Записывает в shuffles[3] значение 3
46 Объявляет — DataType* gpu_data1 = static_cast<DataType*>(sycl_device.allocate(buffSize));
47 Объявляет — DataType* gpu_data2 = static_cast<DataType*>(sycl_device.allocate(buffSize));
49 Объявляет — TensorMap<Tensor<DataType, 4, DataLayout, IndexType>> gpu1(gpu_data1, tensorRange);
51 Объявляет — TensorMap<Tensor<DataType, 4, DataLayout, IndexType>> gpu2(gpu_data2, tensorRange);
54 Вызывает sycl_device.memcpyHostToDevice(gpu_data1, tensor.data(), buffSize)
56 Записывает в gpu2.device(sycl_device) значение gpu1.shuffle(shuffles)
57 Вызывает sycl_device.memcpyDeviceToHost(no_shuffle.data(), gpu_data2, buffSize)
58 Вызывает sycl_device.synchronize()
60 Вызывает VERIFY_IS_EQUAL(no_shuffle.dimension(0), sizeDim1)
61 Вызывает VERIFY_IS_EQUAL(no_shuffle.dimension(1), sizeDim2)
62 Вызывает VERIFY_IS_EQUAL(no_shuffle.dimension(2), sizeDim3)
63 Вызывает VERIFY_IS_EQUAL(no_shuffle.dimension(3), sizeDim4)
65 Цикл — for (IndexType i = 0; i < sizeDim1; ++i)
66   Цикл — for (IndexType j = 0; j < sizeDim2; ++j)
67     Цикл — for (IndexType k = 0; k < sizeDim3; ++k)
68       Цикл — for (IndexType l = 0; l < sizeDim4; ++l)
69         Вызывает VERIFY_IS_EQUAL(tensor(i, j, k, l), no_shuffle(i, j, k, l))
75 Записывает в shuffles[0] значение 2
76 Записывает в shuffles[1] значение 3
77 Записывает в shuffles[2] значение 1
78 Записывает в shuffles[3] значение 0
79 Объявляет — array<IndexType, 4> tensorrangeShuffle = { {sizeDim3, sizeDim4, sizeDim2, sizeDim1}};
81 Объявляет — Tensor<DataType, 4, DataLayout, IndexType> shuffle(tensorrangeShuffle);
82 Объявляет — DataType* gpu_data3 = static_cast<DataType*>(sycl_device.allocate(buffSize));
83 Объявляет — TensorMap<Tensor<DataType, 4, DataLayout, IndexType>> gpu3( gpu_data3, tensorrangeShuffle);
86 Записывает в gpu3.device(sycl_device) значение gpu1.shuffle(shuffles)
87 Вызывает sycl_device.memcpyDeviceToHost(shuffle.data(), gpu_data3, buffSize)
88 Вызывает sycl_device.synchronize()
90 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(0), sizeDim3)
91 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(1), sizeDim4)
92 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(2), sizeDim2)
93 Вызывает VERIFY_IS_EQUAL(shuffle.dimension(3), sizeDim1)
95 Цикл — for (IndexType i = 0; i < sizeDim1; ++i)
96   Цикл — for (IndexType j = 0; j < sizeDim2; ++j)
97     Цикл — for (IndexType k = 0; k < sizeDim3; ++k)
98       Цикл — for (IndexType l = 0; l < sizeDim4; ++l)
99         Вызывает VERIFY_IS_EQUAL(tensor(i, j, k, l), shuffle(k, l, j, i))
```

<a id="sym-1807006"></a>

## sycl_shuffling_test_per_device

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_shuffling_sycl.cpp, строка 107 · function

```
void sycl_shuffling_test_per_device(dev_Selector s)
```

AST · строки 107–112

```
108 Объявляет — QueueInterface queueInterface(s);
109 Объявляет — auto sycl_device = Eigen::SyclDevice(&queueInterface);
110 Вызывает test_simple_shuffling_sycl<DataType, RowMajor, int64_t>(sycl_device)
111 Вызывает test_simple_shuffling_sycl<DataType, ColMajor, int64_t>(sycl_device)
```

<a id="sym-1807007"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_shuffling_sycl.cpp, строка 113 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_shuffling_sycl)
```

AST · строки 113–117

```
114 Перебор — for (const auto& device : Eigen::get_sycl_supported_devices())
115   Вызывает CALL_SUBTEST(sycl_shuffling_test_per_device<float>(device))
```

<a id="sym-1807008"></a>

## test_0d

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_simple.cpp, строка 17 · function

```
void test_0d()
```

AST · строки 17–44

```
19 Объявляет — Tensor<int, 0> scalar1;
20 Объявляет — Tensor<int, 0, RowMajor> scalar2;
21 Объявляет — Tensor<int, 0> scalar3;
22 Объявляет — Tensor<int, 0, RowMajor> scalar4;
24 Вызывает scalar3.resize()
25 Вызывает scalar4.resize()
27 Записывает в scalar1() значение 7
28 Записывает в scalar2() значение 13
29 Вызывает scalar3.setValues(17)
30 Вызывает scalar4.setZero()
32 Вызывает VERIFY_IS_EQUAL(scalar1.rank(), 0)
33 Вызывает VERIFY_IS_EQUAL(scalar1.size(), 1)
35 Вызывает VERIFY_IS_EQUAL(scalar1(), 7)
36 Вызывает VERIFY_IS_EQUAL(scalar2(), 13)
37 Вызывает VERIFY_IS_EQUAL(scalar3(), 17)
38 Вызывает VERIFY_IS_EQUAL(scalar4(), 0)
40 Объявляет — Tensor<int, 0> scalar5(scalar1);
42 Вызывает VERIFY_IS_EQUAL(scalar5(), 7)
43 Вызывает VERIFY_IS_EQUAL(scalar5.data()[0], 7)
```

<a id="sym-1807009"></a>

## test_1d

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_simple.cpp, строка 46 · function

```
void test_1d()
```

AST · строки 46–111

```
48 Объявляет — Tensor<int, 1> vec1(6);
49 Объявляет — Tensor<int, 1, RowMajor> vec2(6);
50 Объявляет — Tensor<int, 1> vec3;
51 Объявляет — Tensor<int, 1, RowMajor> vec4;
53 Вызывает vec3.resize(6)
54 Вызывает vec4.resize(6)
56 Записывает в vec1(0) значение 4
56 Записывает в vec2(0) значение 0
56 Записывает в vec3(0) значение 5
57 Записывает в vec1(1) значение 8
57 Записывает в vec2(1) значение 1
57 Записывает в vec3(1) значение 4
58 Записывает в vec1(2) значение 15
58 Записывает в vec2(2) значение 2
58 Записывает в vec3(2) значение 3
59 Записывает в vec1(3) значение 16
59 Записывает в vec2(3) значение 3
59 Записывает в vec3(3) значение 2
60 Записывает в vec1(4) значение 23
60 Записывает в vec2(4) значение 4
60 Записывает в vec3(4) значение 1
61 Записывает в vec1(5) значение 42
61 Записывает в vec2(5) значение 5
61 Записывает в vec3(5) значение 0
62 Вызывает vec4.setZero()
64 Вызывает VERIFY_IS_EQUAL((vec1.rank()), 1)
65 Вызывает VERIFY_IS_EQUAL((vec1.size()), 6)
66 Вызывает VERIFY_IS_EQUAL((vec1.dimensions()[0]), 6)
68 Вызывает VERIFY_IS_EQUAL((vec1[0]), 4)
69 Вызывает VERIFY_IS_EQUAL((vec1[1]), 8)
70 Вызывает VERIFY_IS_EQUAL((vec1[2]), 15)
71 Вызывает VERIFY_IS_EQUAL((vec1[3]), 16)
72 Вызывает VERIFY_IS_EQUAL((vec1[4]), 23)
73 Вызывает VERIFY_IS_EQUAL((vec1[5]), 42)
75 Вызывает VERIFY_IS_EQUAL((vec2[0]), 0)
76 Вызывает VERIFY_IS_EQUAL((vec2[1]), 1)
77 Вызывает VERIFY_IS_EQUAL((vec2[2]), 2)
78 Вызывает VERIFY_IS_EQUAL((vec2[3]), 3)
79 Вызывает VERIFY_IS_EQUAL((vec2[4]), 4)
80 Вызывает VERIFY_IS_EQUAL((vec2[5]), 5)
82 Вызывает VERIFY_IS_EQUAL((vec3[0]), 5)
83 Вызывает VERIFY_IS_EQUAL((vec3[1]), 4)
84 Вызывает VERIFY_IS_EQUAL((vec3[2]), 3)
85 Вызывает VERIFY_IS_EQUAL((vec3[3]), 2)
86 Вызывает VERIFY_IS_EQUAL((vec3[4]), 1)
87 Вызывает VERIFY_IS_EQUAL((vec3[5]), 0)
89 Вызывает VERIFY_IS_EQUAL((vec4[0]), 0)
90 Вызывает VERIFY_IS_EQUAL((vec4[1]), 0)
91 Вызывает VERIFY_IS_EQUAL((vec4[2]), 0)
92 Вызывает VERIFY_IS_EQUAL((vec4[3]), 0)
93 Вызывает VERIFY_IS_EQUAL((vec4[4]), 0)
94 Вызывает VERIFY_IS_EQUAL((vec4[5]), 0)
96 Объявляет — Tensor<int, 1> vec5(vec1);
98 Вызывает VERIFY_IS_EQUAL((vec5(0)), 4)
99 Вызывает VERIFY_IS_EQUAL((vec5(1)), 8)
100 Вызывает VERIFY_IS_EQUAL((vec5(2)), 15)
101 Вызывает VERIFY_IS_EQUAL((vec5(3)), 16)
102 Вызывает VERIFY_IS_EQUAL((vec5(4)), 23)
103 Вызывает VERIFY_IS_EQUAL((vec5(5)), 42)
105 Вызывает VERIFY_IS_EQUAL((vec5.data()[0]), 4)
106 Вызывает VERIFY_IS_EQUAL((vec5.data()[1]), 8)
107 Вызывает VERIFY_IS_EQUAL((vec5.data()[2]), 15)
108 Вызывает VERIFY_IS_EQUAL((vec5.data()[3]), 16)
109 Вызывает VERIFY_IS_EQUAL((vec5.data()[4]), 23)
110 Вызывает VERIFY_IS_EQUAL((vec5.data()[5]), 42)
```

<a id="sym-1807010"></a>

## test_2d

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_simple.cpp, строка 113 · function

```
void test_2d()
```

AST · строки 113–155

```
115 Объявляет — Tensor<int, 2> mat1(2,3);
116 Объявляет — Tensor<int, 2, RowMajor> mat2(2,3);
118 Записывает в mat1(0,0) значение 0
119 Записывает в mat1(0,1) значение 1
120 Записывает в mat1(0,2) значение 2
121 Записывает в mat1(1,0) значение 3
122 Записывает в mat1(1,1) значение 4
123 Записывает в mat1(1,2) значение 5
125 Записывает в mat2(0,0) значение 0
126 Записывает в mat2(0,1) значение 1
127 Записывает в mat2(0,2) значение 2
128 Записывает в mat2(1,0) значение 3
129 Записывает в mat2(1,1) значение 4
130 Записывает в mat2(1,2) значение 5
132 Вызывает VERIFY_IS_EQUAL((mat1.rank()), 2)
133 Вызывает VERIFY_IS_EQUAL((mat1.size()), 6)
134 Вызывает VERIFY_IS_EQUAL((mat1.dimensions()[0]), 2)
135 Вызывает VERIFY_IS_EQUAL((mat1.dimensions()[1]), 3)
137 Вызывает VERIFY_IS_EQUAL((mat2.rank()), 2)
138 Вызывает VERIFY_IS_EQUAL((mat2.size()), 6)
139 Вызывает VERIFY_IS_EQUAL((mat2.dimensions()[0]), 2)
140 Вызывает VERIFY_IS_EQUAL((mat2.dimensions()[1]), 3)
142 Вызывает VERIFY_IS_EQUAL((mat1.data()[0]), 0)
143 Вызывает VERIFY_IS_EQUAL((mat1.data()[1]), 3)
144 Вызывает VERIFY_IS_EQUAL((mat1.data()[2]), 1)
145 Вызывает VERIFY_IS_EQUAL((mat1.data()[3]), 4)
146 Вызывает VERIFY_IS_EQUAL((mat1.data()[4]), 2)
147 Вызывает VERIFY_IS_EQUAL((mat1.data()[5]), 5)
149 Вызывает VERIFY_IS_EQUAL((mat2.data()[0]), 0)
150 Вызывает VERIFY_IS_EQUAL((mat2.data()[1]), 1)
151 Вызывает VERIFY_IS_EQUAL((mat2.data()[2]), 2)
152 Вызывает VERIFY_IS_EQUAL((mat2.data()[3]), 3)
153 Вызывает VERIFY_IS_EQUAL((mat2.data()[4]), 4)
154 Вызывает VERIFY_IS_EQUAL((mat2.data()[5]), 5)
```

<a id="sym-1807011"></a>

## test_3d

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_simple.cpp, строка 157 · function

```
void test_3d()
```

AST · строки 157–273

```
159 Объявляет — Tensor<int, 3> epsilon(3,3,3);
160 Вызывает epsilon.setZero()
161 Записывает в epsilon(0,1,2) значение epsilon(2,0,1) = epsilon(1,2,0) = 1
162 Записывает в epsilon(2,1,0) значение epsilon(0,2,1) = epsilon(1,0,2) = -1
164 Вызывает VERIFY_IS_EQUAL((epsilon.size()), 27)
165 Вызывает VERIFY_IS_EQUAL((epsilon.dimensions()[0]), 3)
166 Вызывает VERIFY_IS_EQUAL((epsilon.dimensions()[1]), 3)
167 Вызывает VERIFY_IS_EQUAL((epsilon.dimensions()[2]), 3)
169 Вызывает VERIFY_IS_EQUAL((epsilon(0,0,0)), 0)
170 Вызывает VERIFY_IS_EQUAL((epsilon(0,0,1)), 0)
171 Вызывает VERIFY_IS_EQUAL((epsilon(0,0,2)), 0)
172 Вызывает VERIFY_IS_EQUAL((epsilon(0,1,0)), 0)
173 Вызывает VERIFY_IS_EQUAL((epsilon(0,1,1)), 0)
174 Вызывает VERIFY_IS_EQUAL((epsilon(0,2,0)), 0)
175 Вызывает VERIFY_IS_EQUAL((epsilon(0,2,2)), 0)
176 Вызывает VERIFY_IS_EQUAL((epsilon(1,0,0)), 0)
177 Вызывает VERIFY_IS_EQUAL((epsilon(1,0,1)), 0)
178 Вызывает VERIFY_IS_EQUAL((epsilon(1,1,0)), 0)
179 Вызывает VERIFY_IS_EQUAL((epsilon(1,1,1)), 0)
180 Вызывает VERIFY_IS_EQUAL((epsilon(1,1,2)), 0)
181 Вызывает VERIFY_IS_EQUAL((epsilon(1,2,1)), 0)
182 Вызывает VERIFY_IS_EQUAL((epsilon(1,2,2)), 0)
183 Вызывает VERIFY_IS_EQUAL((epsilon(2,0,0)), 0)
184 Вызывает VERIFY_IS_EQUAL((epsilon(2,0,2)), 0)
185 Вызывает VERIFY_IS_EQUAL((epsilon(2,1,1)), 0)
186 Вызывает VERIFY_IS_EQUAL((epsilon(2,1,2)), 0)
187 Вызывает VERIFY_IS_EQUAL((epsilon(2,2,0)), 0)
188 Вызывает VERIFY_IS_EQUAL((epsilon(2,2,1)), 0)
189 Вызывает VERIFY_IS_EQUAL((epsilon(2,2,2)), 0)
191 Вызывает VERIFY_IS_EQUAL((epsilon(0,1,2)), 1)
192 Вызывает VERIFY_IS_EQUAL((epsilon(2,0,1)), 1)
193 Вызывает VERIFY_IS_EQUAL((epsilon(1,2,0)), 1)
194 Вызывает VERIFY_IS_EQUAL((epsilon(2,1,0)), -1)
195 Вызывает VERIFY_IS_EQUAL((epsilon(0,2,1)), -1)
196 Вызывает VERIFY_IS_EQUAL((epsilon(1,0,2)), -1)
198 Объявляет — array<Eigen::DenseIndex, 3> dims;
199 Записывает в dims[0] значение 2
200 Записывает в dims[1] значение 3
201 Записывает в dims[2] значение 4
202 Объявляет — Tensor<int, 3> t1(dims);
203 Объявляет — Tensor<int, 3, RowMajor> t2(dims);
205 Вызывает VERIFY_IS_EQUAL((t1.size()), 24)
206 Вызывает VERIFY_IS_EQUAL((t1.dimensions()[0]), 2)
207 Вызывает VERIFY_IS_EQUAL((t1.dimensions()[1]), 3)
208 Вызывает VERIFY_IS_EQUAL((t1.dimensions()[2]), 4)
210 Вызывает VERIFY_IS_EQUAL((t2.size()), 24)
211 Вызывает VERIFY_IS_EQUAL((t2.dimensions()[0]), 2)
212 Вызывает VERIFY_IS_EQUAL((t2.dimensions()[1]), 3)
213 Вызывает VERIFY_IS_EQUAL((t2.dimensions()[2]), 4)
215 Цикл — for (int i = 0; i < 2; i++)
216   Цикл — for (int j = 0; j < 3; j++)
217     Цикл — for (int k = 0; k < 4; k++)
218       Записывает в t1(i, j, k) значение 100 * i + 10 * j + k
219       Записывает в t2(i, j, k) значение 100 * i + 10 * j + k
224 Вызывает VERIFY_IS_EQUAL((t1.data()[0]), 0)
225 Вызывает VERIFY_IS_EQUAL((t1.data()[1]), 100)
226 Вызывает VERIFY_IS_EQUAL((t1.data()[2]), 10)
227 Вызывает VERIFY_IS_EQUAL((t1.data()[3]), 110)
228 Вызывает VERIFY_IS_EQUAL((t1.data()[4]), 20)
229 Вызывает VERIFY_IS_EQUAL((t1.data()[5]), 120)
230 Вызывает VERIFY_IS_EQUAL((t1.data()[6]), 1)
231 Вызывает VERIFY_IS_EQUAL((t1.data()[7]), 101)
232 Вызывает VERIFY_IS_EQUAL((t1.data()[8]), 11)
233 Вызывает VERIFY_IS_EQUAL((t1.data()[9]), 111)
234 Вызывает VERIFY_IS_EQUAL((t1.data()[10]), 21)
235 Вызывает VERIFY_IS_EQUAL((t1.data()[11]), 121)
236 Вызывает VERIFY_IS_EQUAL((t1.data()[12]), 2)
237 Вызывает VERIFY_IS_EQUAL((t1.data()[13]), 102)
238 Вызывает VERIFY_IS_EQUAL((t1.data()[14]), 12)
239 Вызывает VERIFY_IS_EQUAL((t1.data()[15]), 112)
240 Вызывает VERIFY_IS_EQUAL((t1.data()[16]), 22)
241 Вызывает VERIFY_IS_EQUAL((t1.data()[17]), 122)
242 Вызывает VERIFY_IS_EQUAL((t1.data()[18]), 3)
243 Вызывает VERIFY_IS_EQUAL((t1.data()[19]), 103)
244 Вызывает VERIFY_IS_EQUAL((t1.data()[20]), 13)
245 Вызывает VERIFY_IS_EQUAL((t1.data()[21]), 113)
246 Вызывает VERIFY_IS_EQUAL((t1.data()[22]), 23)
247 Вызывает VERIFY_IS_EQUAL((t1.data()[23]), 123)
249 Вызывает VERIFY_IS_EQUAL((t2.data()[0]), 0)
250 Вызывает VERIFY_IS_EQUAL((t2.data()[1]), 1)
251 Вызывает VERIFY_IS_EQUAL((t2.data()[2]), 2)
252 Вызывает VERIFY_IS_EQUAL((t2.data()[3]), 3)
253 Вызывает VERIFY_IS_EQUAL((t2.data()[4]), 10)
254 Вызывает VERIFY_IS_EQUAL((t2.data()[5]), 11)
255 Вызывает VERIFY_IS_EQUAL((t2.data()[6]), 12)
256 Вызывает VERIFY_IS_EQUAL((t2.data()[7]), 13)
257 Вызывает VERIFY_IS_EQUAL((t2.data()[8]), 20)
258 Вызывает VERIFY_IS_EQUAL((t2.data()[9]), 21)
259 Вызывает VERIFY_IS_EQUAL((t2.data()[10]), 22)
260 Вызывает VERIFY_IS_EQUAL((t2.data()[11]), 23)
261 Вызывает VERIFY_IS_EQUAL((t2.data()[12]), 100)
262 Вызывает VERIFY_IS_EQUAL((t2.data()[13]), 101)
263 Вызывает VERIFY_IS_EQUAL((t2.data()[14]), 102)
264 Вызывает VERIFY_IS_EQUAL((t2.data()[15]), 103)
265 Вызывает VERIFY_IS_EQUAL((t2.data()[16]), 110)
266 Вызывает VERIFY_IS_EQUAL((t2.data()[17]), 111)
267 Вызывает VERIFY_IS_EQUAL((t2.data()[18]), 112)
268 Вызывает VERIFY_IS_EQUAL((t2.data()[19]), 113)
269 Вызывает VERIFY_IS_EQUAL((t2.data()[20]), 120)
270 Вызывает VERIFY_IS_EQUAL((t2.data()[21]), 121)
271 Вызывает VERIFY_IS_EQUAL((t2.data()[22]), 122)
272 Вызывает VERIFY_IS_EQUAL((t2.data()[23]), 123)
```

<a id="sym-1807012"></a>

## test_simple_assign

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_simple.cpp, строка 275 · function

```
void test_simple_assign()
```

AST · строки 275–293

```
277 Объявляет — Tensor<int, 3> epsilon(3,3,3);
278 Вызывает epsilon.setZero()
279 Записывает в epsilon(0,1,2) значение epsilon(2,0,1) = epsilon(1,2,0) = 1
280 Записывает в epsilon(2,1,0) значение epsilon(0,2,1) = epsilon(1,0,2) = -1
282 Объявляет — Tensor<int, 3> e2(3,3,3);
283 Вызывает e2.setZero()
284 Вызывает VERIFY_IS_EQUAL((e2(1,2,0)), 0)
286 Записывает в e2 значение epsilon
287 Вызывает VERIFY_IS_EQUAL((e2(1,2,0)), 1)
288 Вызывает VERIFY_IS_EQUAL((e2(0,1,2)), 1)
289 Вызывает VERIFY_IS_EQUAL((e2(2,0,1)), 1)
290 Вызывает VERIFY_IS_EQUAL((e2(2,1,0)), -1)
291 Вызывает VERIFY_IS_EQUAL((e2(0,2,1)), -1)
292 Вызывает VERIFY_IS_EQUAL((e2(1,0,2)), -1)
```

<a id="sym-1807013"></a>

## test_resize

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_simple.cpp, строка 295 · function

```
void test_resize()
```

AST · строки 295–317

```
297 Объявляет — Tensor<int, 3> epsilon;
298 Вызывает epsilon.resize(2,3,7)
299 Вызывает VERIFY_IS_EQUAL(epsilon.dimension(0), 2)
300 Вызывает VERIFY_IS_EQUAL(epsilon.dimension(1), 3)
301 Вызывает VERIFY_IS_EQUAL(epsilon.dimension(2), 7)
302 Вызывает VERIFY_IS_EQUAL(epsilon.size(), 2*3*7)
304 Объявляет — const int* old_data = epsilon.data();
305 Вызывает epsilon.resize(3,2,7)
306 Вызывает VERIFY_IS_EQUAL(epsilon.dimension(0), 3)
307 Вызывает VERIFY_IS_EQUAL(epsilon.dimension(1), 2)
308 Вызывает VERIFY_IS_EQUAL(epsilon.dimension(2), 7)
309 Вызывает VERIFY_IS_EQUAL(epsilon.size(), 2*3*7)
310 Вызывает VERIFY_IS_EQUAL(epsilon.data(), old_data)
312 Вызывает epsilon.resize(3,5,7)
313 Вызывает VERIFY_IS_EQUAL(epsilon.dimension(0), 3)
314 Вызывает VERIFY_IS_EQUAL(epsilon.dimension(1), 5)
315 Вызывает VERIFY_IS_EQUAL(epsilon.dimension(2), 7)
316 Вызывает VERIFY_IS_EQUAL(epsilon.size(), 3*5*7)
```

<a id="sym-1807014"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_simple.cpp, строка 319 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_simple)
```

AST · строки 319–327

```
321 Вызывает CALL_SUBTEST(test_0d())
322 Вызывает CALL_SUBTEST(test_1d())
323 Вызывает CALL_SUBTEST(test_2d())
324 Вызывает CALL_SUBTEST(test_3d())
325 Вызывает CALL_SUBTEST(test_simple_assign())
326 Вызывает CALL_SUBTEST(test_resize())
```

<a id="sym-1807015"></a>

## test_simple_striding

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_striding.cpp, строка 17 · function

```
void test_simple_striding()
```

AST · строки 17–66

```
19 Объявляет — Tensor<float, 4, DataLayout> tensor(2,3,5,7);
20 Вызывает tensor.setRandom()
21 Объявляет — array<ptrdiff_t, 4> strides;
22 Записывает в strides[0] значение 1
23 Записывает в strides[1] значение 1
24 Записывает в strides[2] значение 1
25 Записывает в strides[3] значение 1
27 Объявляет — Tensor<float, 4, DataLayout> no_stride;
28 Записывает в no_stride значение tensor.stride(strides)
30 Вызывает VERIFY_IS_EQUAL(no_stride.dimension(0), 2)
31 Вызывает VERIFY_IS_EQUAL(no_stride.dimension(1), 3)
32 Вызывает VERIFY_IS_EQUAL(no_stride.dimension(2), 5)
33 Вызывает VERIFY_IS_EQUAL(no_stride.dimension(3), 7)
35 Цикл — for (int i = 0; i < 2; ++i)
36   Цикл — for (int j = 0; j < 3; ++j)
37     Цикл — for (int k = 0; k < 5; ++k)
38       Цикл — for (int l = 0; l < 7; ++l)
39         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), no_stride(i,j,k,l))
45 Записывает в strides[0] значение 2
46 Записывает в strides[1] значение 4
47 Записывает в strides[2] значение 2
48 Записывает в strides[3] значение 3
49 Объявляет — Tensor<float, 4, DataLayout> stride;
50 Записывает в stride значение tensor.stride(strides)
52 Вызывает VERIFY_IS_EQUAL(stride.dimension(0), 1)
53 Вызывает VERIFY_IS_EQUAL(stride.dimension(1), 1)
54 Вызывает VERIFY_IS_EQUAL(stride.dimension(2), 3)
55 Вызывает VERIFY_IS_EQUAL(stride.dimension(3), 3)
57 Цикл — for (int i = 0; i < 1; ++i)
58   Цикл — for (int j = 0; j < 1; ++j)
59     Цикл — for (int k = 0; k < 3; ++k)
60       Цикл — for (int l = 0; l < 3; ++l)
61         Вызывает VERIFY_IS_EQUAL(tensor(2*i,4*j,2*k,3*l), stride(i,j,k,l))
```

<a id="sym-1807016"></a>

## test_striding_as_lvalue

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_striding.cpp, строка 70 · function

```
void test_striding_as_lvalue()
```

AST · строки 70–110

```
72 Объявляет — Tensor<float, 4, DataLayout> tensor(2,3,5,7);
73 Вызывает tensor.setRandom()
74 Объявляет — array<ptrdiff_t, 4> strides;
75 Записывает в strides[0] значение 2
76 Записывает в strides[1] значение 4
77 Записывает в strides[2] значение 2
78 Записывает в strides[3] значение 3
80 Объявляет — Tensor<float, 4, DataLayout> result(3, 12, 10, 21);
81 Записывает в result.stride(strides) значение tensor
83 Цикл — for (int i = 0; i < 2; ++i)
84   Цикл — for (int j = 0; j < 3; ++j)
85     Цикл — for (int k = 0; k < 5; ++k)
86       Цикл — for (int l = 0; l < 7; ++l)
87         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), result(2*i,4*j,2*k,3*l))
93 Объявляет — array<ptrdiff_t, 4> no_strides;
94 Записывает в no_strides[0] значение 1
95 Записывает в no_strides[1] значение 1
96 Записывает в no_strides[2] значение 1
97 Записывает в no_strides[3] значение 1
98 Объявляет — Tensor<float, 4, DataLayout> result2(3, 12, 10, 21);
99 Записывает в result2.stride(strides) значение tensor.stride(no_strides)
101 Цикл — for (int i = 0; i < 2; ++i)
102   Цикл — for (int j = 0; j < 3; ++j)
103     Цикл — for (int k = 0; k < 5; ++k)
104       Цикл — for (int l = 0; l < 7; ++l)
105         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), result2(2*i,4*j,2*k,3*l))
```

<a id="sym-1807017"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_striding.cpp, строка 113 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_striding)
```

AST · строки 113–119

```
115 Вызывает CALL_SUBTEST(test_simple_striding<ColMajor>())
116 Вызывает CALL_SUBTEST(test_simple_striding<RowMajor>())
117 Вызывает CALL_SUBTEST(test_striding_as_lvalue<ColMajor>())
118 Вызывает CALL_SUBTEST(test_striding_as_lvalue<RowMajor>())
```

<a id="sym-1807018"></a>

## test_simple_striding

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_striding_sycl.cpp, строка 34 · function

```
void test_simple_striding(const Eigen::SyclDevice & sycl_device)
```

AST · строки 34–113

```
37 Объявляет — Eigen::array<IndexType, 4> tensor_dims = {{2,3,5,7}};
38 Объявляет — Eigen::array<IndexType, 4> stride_dims = {{1,1,3,3}};
41 Объявляет — Tensor<DataType, 4, DataLayout, IndexType> tensor(tensor_dims);
42 Объявляет — Tensor<DataType, 4, DataLayout,IndexType> no_stride(tensor_dims);
43 Объявляет — Tensor<DataType, 4, DataLayout,IndexType> stride(stride_dims);
46 Объявляет — std::size_t tensor_bytes = tensor.size() * sizeof(DataType);
47 Объявляет — std::size_t no_stride_bytes = no_stride.size() * sizeof(DataType);
48 Объявляет — std::size_t stride_bytes = stride.size() * sizeof(DataType);
49 Объявляет — DataType * d_tensor = static_cast<DataType*>(sycl_device.allocate(tensor_bytes));
50 Объявляет — DataType * d_no_stride = static_cast<DataType*>(sycl_device.allocate(no_stride_bytes));
51 Объявляет — DataType * d_stride = static_cast<DataType*>(sycl_device.allocate(stride_bytes));
53 Объявляет — Eigen::TensorMap<Eigen::Tensor<DataType, 4, DataLayout, IndexType> > gpu_tensor(d_tensor, tensor_dims);
54 Объявляет — Eigen::TensorMap<Eigen::Tensor<DataType, 4, DataLayout, IndexType> > gpu_no_stride(d_no_stride, tensor_dims);
55 Объявляет — Eigen::TensorMap<Eigen::Tensor<DataType, 4, DataLayout, IndexType> > gpu_stride(d_stride, stride_dims);
58 Вызывает tensor.setRandom()
59 Объявляет — array<IndexType, 4> strides;
60 Записывает в strides[0] значение 1
61 Записывает в strides[1] значение 1
62 Записывает в strides[2] значение 1
63 Записывает в strides[3] значение 1
64 Вызывает sycl_device.memcpyHostToDevice(d_tensor, tensor.data(), tensor_bytes)
65 Записывает в gpu_no_stride.device(sycl_device) значение gpu_tensor.stride(strides)
66 Вызывает sycl_device.memcpyDeviceToHost(no_stride.data(), d_no_stride, no_stride_bytes)
70 Вызывает VERIFY_IS_EQUAL(no_stride.dimension(0), 2)
71 Вызывает VERIFY_IS_EQUAL(no_stride.dimension(1), 3)
72 Вызывает VERIFY_IS_EQUAL(no_stride.dimension(2), 5)
73 Вызывает VERIFY_IS_EQUAL(no_stride.dimension(3), 7)
75 Цикл — for (IndexType i = 0; i < 2; ++i)
76   Цикл — for (IndexType j = 0; j < 3; ++j)
77     Цикл — for (IndexType k = 0; k < 5; ++k)
78       Цикл — for (IndexType l = 0; l < 7; ++l)
79         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), no_stride(i,j,k,l))
85 Записывает в strides[0] значение 2
86 Записывает в strides[1] значение 4
87 Записывает в strides[2] значение 2
88 Записывает в strides[3] значение 3
92 Записывает в gpu_stride.device(sycl_device) значение gpu_tensor.stride(strides)
93 Вызывает sycl_device.memcpyDeviceToHost(stride.data(), d_stride, stride_bytes)
95 Вызывает VERIFY_IS_EQUAL(stride.dimension(0), 1)
96 Вызывает VERIFY_IS_EQUAL(stride.dimension(1), 1)
97 Вызывает VERIFY_IS_EQUAL(stride.dimension(2), 3)
98 Вызывает VERIFY_IS_EQUAL(stride.dimension(3), 3)
100 Цикл — for (IndexType i = 0; i < 1; ++i)
101   Цикл — for (IndexType j = 0; j < 1; ++j)
102     Цикл — for (IndexType k = 0; k < 3; ++k)
103       Цикл — for (IndexType l = 0; l < 3; ++l)
104         Вызывает VERIFY_IS_EQUAL(tensor(2*i,4*j,2*k,3*l), stride(i,j,k,l))
110 Вызывает sycl_device.deallocate(d_tensor)
111 Вызывает sycl_device.deallocate(d_no_stride)
112 Вызывает sycl_device.deallocate(d_stride)
```

<a id="sym-1807019"></a>

## test_striding_as_lvalue

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_striding_sycl.cpp, строка 116 · function

```
void test_striding_as_lvalue(const Eigen::SyclDevice & sycl_device)
```

AST · строки 116–187

```
119 Объявляет — Eigen::array<IndexType, 4> tensor_dims = {{2,3,5,7}};
120 Объявляет — Eigen::array<IndexType, 4> stride_dims = {{3,12,10,21}};
123 Объявляет — Tensor<DataType, 4, DataLayout, IndexType> tensor(tensor_dims);
124 Объявляет — Tensor<DataType, 4, DataLayout,IndexType> no_stride(stride_dims);
125 Объявляет — Tensor<DataType, 4, DataLayout,IndexType> stride(stride_dims);
128 Объявляет — std::size_t tensor_bytes = tensor.size() * sizeof(DataType);
129 Объявляет — std::size_t no_stride_bytes = no_stride.size() * sizeof(DataType);
130 Объявляет — std::size_t stride_bytes = stride.size() * sizeof(DataType);
132 Объявляет — DataType * d_tensor = static_cast<DataType*>(sycl_device.allocate(tensor_bytes));
133 Объявляет — DataType * d_no_stride = static_cast<DataType*>(sycl_device.allocate(no_stride_bytes));
134 Объявляет — DataType * d_stride = static_cast<DataType*>(sycl_device.allocate(stride_bytes));
136 Объявляет — Eigen::TensorMap<Eigen::Tensor<DataType, 4, DataLayout, IndexType> > gpu_tensor(d_tensor, tensor_dims);
137 Объявляет — Eigen::TensorMap<Eigen::Tensor<DataType, 4, DataLayout, IndexType> > gpu_no_stride(d_no_stride, stride_dims);
138 Объявляет — Eigen::TensorMap<Eigen::Tensor<DataType, 4, DataLayout, IndexType> > gpu_stride(d_stride, stride_dims);
141 Вызывает tensor.setRandom()
142 Объявляет — array<IndexType, 4> strides;
143 Записывает в strides[0] значение 2
144 Записывает в strides[1] значение 4
145 Записывает в strides[2] значение 2
146 Записывает в strides[3] значение 3
150 Вызывает sycl_device.memcpyHostToDevice(d_tensor, tensor.data(), tensor_bytes)
151 Записывает в gpu_stride.stride(strides).device(sycl_device) значение gpu_tensor
152 Вызывает sycl_device.memcpyDeviceToHost(stride.data(), d_stride, stride_bytes)
154 Цикл — for (IndexType i = 0; i < 2; ++i)
155   Цикл — for (IndexType j = 0; j < 3; ++j)
156     Цикл — for (IndexType k = 0; k < 5; ++k)
157       Цикл — for (IndexType l = 0; l < 7; ++l)
158         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), stride(2*i,4*j,2*k,3*l))
164 Объявляет — array<IndexType, 4> no_strides;
165 Записывает в no_strides[0] значение 1
166 Записывает в no_strides[1] значение 1
167 Записывает в no_strides[2] значение 1
168 Записывает в no_strides[3] значение 1
172 Записывает в gpu_no_stride.stride(strides).device(sycl_device) значение gpu_tensor.stride(no_strides)
173 Вызывает sycl_device.memcpyDeviceToHost(no_stride.data(), d_no_stride, no_stride_bytes)
175 Цикл — for (IndexType i = 0; i < 2; ++i)
176   Цикл — for (IndexType j = 0; j < 3; ++j)
177     Цикл — for (IndexType k = 0; k < 5; ++k)
178       Цикл — for (IndexType l = 0; l < 7; ++l)
179         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), no_stride(2*i,4*j,2*k,3*l))
184 Вызывает sycl_device.deallocate(d_tensor)
185 Вызывает sycl_device.deallocate(d_no_stride)
186 Вызывает sycl_device.deallocate(d_stride)
```

<a id="sym-1807020"></a>

## tensorStridingPerDevice

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_striding_sycl.cpp, строка 190 · function

```
void tensorStridingPerDevice(Dev_selector & s)
```

AST · строки 190–197

```
191 Объявляет — QueueInterface queueInterface(s);
192 Объявляет — auto sycl_device=Eigen::SyclDevice(&queueInterface);
193 Вызывает test_simple_striding<float, ColMajor, int64_t>(sycl_device)
194 Вызывает test_simple_striding<float, RowMajor, int64_t>(sycl_device)
195 Вызывает test_striding_as_lvalue<float, ColMajor, int64_t>(sycl_device)
196 Вызывает test_striding_as_lvalue<float, RowMajor, int64_t>(sycl_device)
```

<a id="sym-1807021"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_striding_sycl.cpp, строка 199 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_striding_sycl)
```

AST · строки 199–203

```
200 Перебор — for (const auto& device :Eigen::get_sycl_supported_devices())
201   Вызывает CALL_SUBTEST(tensorStridingPerDevice(device))
```

<a id="sym-1807022"></a>

## test_comparison_sugar

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sugar.cpp, строка 8 · function

```
void test_comparison_sugar()
```

AST с фрагментами · строки 8–33

```
11 Объявляет — Tensor<int, 3> t(6, 7, 5);
13 Вызывает t.setRandom()
15 Записывает в t(0,0,0) значение 0
17 Объявляет — Tensor<bool,0> b;
19 Операция — #define TEST_TENSOR_EQUAL(e1, e2) \ b = ((e1) == (e2)).all(); \ VERIFY(b())
23 Операция — #define TEST_OP(op) TEST_TENSOR_EQUAL(t op 0, t op t.constant(0))
25 Операция — TEST_OP(==); TEST_OP(!=)
27 Операция — TEST_OP
28 Вызывает TEST_OP(>=)
29 Вызывает TEST_OP(<)
30 Вызывает TEST_OP(>)
31 Операция — #undef TEST_OP
32 Операция — #undef TEST_TENSOR_EQUAL
```

<a id="sym-1807023"></a>

## test_scalar_sugar_add_mul

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sugar.cpp, строка 36 · function

```
void test_scalar_sugar_add_mul()
```

AST · строки 36–54

```
37 Объявляет — Tensor<float, 3> A(6, 7, 5);
38 Объявляет — Tensor<float, 3> B(6, 7, 5);
39 Вызывает A.setRandom()
40 Вызывает B.setRandom()
42 Объявляет — const float alpha = 0.43f;
43 Объявляет — const float beta = 0.21f;
44 Объявляет — const float gamma = 0.14f;
46 Объявляет — Tensor<float, 3> R = A.constant(gamma) + A * A.constant(alpha) + B * B.constant(beta);
47 Объявляет — Tensor<float, 3> S = A * alpha + B * beta + gamma;
48 Объявляет — Tensor<float, 3> T = gamma + alpha * A + beta * B;
50 Цикл — for (int i = 0; i < 6*7*5; ++i)
51   Вызывает VERIFY_IS_APPROX(R(i), S(i))
52   Вызывает VERIFY_IS_APPROX(R(i), T(i))
```

<a id="sym-1807024"></a>

## test_scalar_sugar_sub_div

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sugar.cpp, строка 56 · function

```
void test_scalar_sugar_sub_div()
```

AST · строки 56–74

```
57 Объявляет — Tensor<float, 3> A(6, 7, 5);
58 Объявляет — Tensor<float, 3> B(6, 7, 5);
59 Вызывает A.setRandom()
60 Вызывает B.setRandom()
62 Объявляет — const float alpha = 0.43f;
63 Объявляет — const float beta = 0.21f;
64 Объявляет — const float gamma = 0.14f;
65 Объявляет — const float delta = 0.32f;
67 Объявляет — Tensor<float, 3> R = A.constant(gamma) - A / A.constant(alpha) - B.constant(beta) / B - A.constant(delta);
69 Объявляет — Tensor<float, 3> S = gamma - A / alpha - beta / B - delta;
71 Цикл — for (int i = 0; i < 6*7*5; ++i)
72   Вызывает VERIFY_IS_APPROX(R(i), S(i))
```

<a id="sym-1807025"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sugar.cpp, строка 76 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_sugar)
```

AST · строки 76–81

```
78 Вызывает CALL_SUBTEST(test_comparison_sugar())
79 Вызывает CALL_SUBTEST(test_scalar_sugar_add_mul())
80 Вызывает CALL_SUBTEST(test_scalar_sugar_sub_div())
```

<a id="sym-1807026"></a>

## test_sycl_mem_transfers

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sycl.cpp, строка 31 · function

```
void test_sycl_mem_transfers(const Eigen::SyclDevice & sycl_device)
```

AST · строки 31–67

```
32 Объявляет — IndexType sizeDim1 = 5;
33 Объявляет — IndexType sizeDim2 = 5;
34 Объявляет — IndexType sizeDim3 = 1;
35 Объявляет — array<IndexType, 3> tensorRange = {{sizeDim1, sizeDim2, sizeDim3}};
36 Объявляет — Tensor<DataType, 3, DataLayout, IndexType> in1(tensorRange);
37 Объявляет — Tensor<DataType, 3, DataLayout, IndexType> out1(tensorRange);
38 Объявляет — Tensor<DataType, 3, DataLayout, IndexType> out2(tensorRange);
39 Объявляет — Tensor<DataType, 3, DataLayout, IndexType> out3(tensorRange);
41 Записывает в in1 значение in1.random()
43 Объявляет — DataType* gpu_data1 = static_cast<DataType*>(sycl_device.allocate(in1.size()*sizeof(DataType)));
44 Объявляет — DataType* gpu_data2 = static_cast<DataType*>(sycl_device.allocate(out1.size()*sizeof(DataType)));
46 Объявляет — TensorMap<Tensor<DataType, 3, DataLayout, IndexType>> gpu1(gpu_data1, tensorRange);
47 Объявляет — TensorMap<Tensor<DataType, 3, DataLayout, IndexType>> gpu2(gpu_data2, tensorRange);
49 Вызывает sycl_device.memcpyHostToDevice(gpu_data1, in1.data(),(in1.size())*sizeof(DataType))
50 Вызывает sycl_device.memcpyHostToDevice(gpu_data2, in1.data(),(in1.size())*sizeof(DataType))
51 Записывает в gpu1.device(sycl_device) значение gpu1 * 3.14f
52 Записывает в gpu2.device(sycl_device) значение gpu2 * 2.7f
53 Вызывает sycl_device.memcpyDeviceToHost(out1.data(), gpu_data1,(out1.size())*sizeof(DataType))
54 Вызывает sycl_device.memcpyDeviceToHost(out2.data(), gpu_data1,(out2.size())*sizeof(DataType))
55 Вызывает sycl_device.memcpyDeviceToHost(out3.data(), gpu_data2,(out3.size())*sizeof(DataType))
56 Вызывает sycl_device.synchronize()
58 Цикл — for (IndexType i = 0; i < in1.size(); ++i)
60   Вызывает VERIFY_IS_APPROX(out1(i), in1(i) * 3.14f)
61   Вызывает VERIFY_IS_APPROX(out2(i), in1(i) * 3.14f)
62   Вызывает VERIFY_IS_APPROX(out3(i), in1(i) * 2.7f)
65 Вызывает sycl_device.deallocate(gpu_data1)
66 Вызывает sycl_device.deallocate(gpu_data2)
```

<a id="sym-1807027"></a>

## test_sycl_mem_sync

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sycl.cpp, строка 70 · function

```
void test_sycl_mem_sync(const Eigen::SyclDevice & sycl_device)
```

AST · строки 70–95

```
71 Объявляет — IndexType size = 20;
72 Объявляет — array<IndexType, 1> tensorRange = {{size}};
73 Объявляет — Tensor<DataType, 1, DataLayout, IndexType> in1(tensorRange);
74 Объявляет — Tensor<DataType, 1, DataLayout, IndexType> in2(tensorRange);
75 Объявляет — Tensor<DataType, 1, DataLayout, IndexType> out(tensorRange);
77 Записывает в in1 значение in1.random()
78 Записывает в in2 значение in1
80 Объявляет — DataType* gpu_data = static_cast<DataType*>(sycl_device.allocate(in1.size()*sizeof(DataType)));
82 Объявляет — TensorMap<Tensor<DataType, 1, DataLayout, IndexType>> gpu1(gpu_data, tensorRange);
83 Вызывает sycl_device.memcpyHostToDevice(gpu_data, in1.data(),(in1.size())*sizeof(DataType))
84 Вызывает sycl_device.synchronize()
85 Вызывает in1.setZero()
87 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_data, out.size()*sizeof(DataType))
88 Вызывает sycl_device.synchronize()
90 Цикл — for (IndexType i = 0; i < in1.size(); ++i)
91   Вызывает VERIFY_IS_APPROX(out(i), in2(i))
94 Вызывает sycl_device.deallocate(gpu_data)
```

<a id="sym-1807028"></a>

## test_sycl_mem_sync_offsets

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sycl.cpp, строка 98 · function

```
void test_sycl_mem_sync_offsets(const Eigen::SyclDevice & sycl_device)
```

AST · строки 98–149

```
99 Операция — using tensor_type = Tensor<DataType, 1, DataLayout, IndexType>;
100 Объявляет — IndexType full_size = 32;
101 Объявляет — IndexType half_size = full_size / 2;
102 Объявляет — array<IndexType, 1> tensorRange = {{full_size}};
103 Объявляет — tensor_type in1(tensorRange);
104 Объявляет — tensor_type out(tensorRange);
106 Объявляет — DataType* gpu_data = static_cast<DataType*>(sycl_device.allocate(full_size * sizeof(DataType)));
107 Объявляет — TensorMap<tensor_type> gpu1(gpu_data, tensorRange);
109 Записывает в in1 значение in1.random()
111 Вызывает sycl_device.memcpyHostToDevice(gpu_data, in1.data(), full_size * sizeof(DataType))
112 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_data + half_size, half_size * sizeof(DataType))
113 Вызывает sycl_device.memcpyDeviceToHost(out.data() + half_size, gpu_data, half_size * sizeof(DataType))
115 Цикл — for (IndexType i = 0; i < half_size; ++i)
116   Вызывает VERIFY_IS_APPROX(out(i), in1(i + half_size))
117   Вызывает VERIFY_IS_APPROX(out(i + half_size), in1(i))
120 Записывает в in1 значение in1.random()
121 Вызывает out.setZero()
123 Вызывает sycl_device.memcpyHostToDevice(gpu_data + half_size, in1.data(), half_size * sizeof(DataType))
124 Вызывает sycl_device.memcpyHostToDevice(gpu_data, in1.data() + half_size, half_size * sizeof(DataType))
125 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_data, full_size * sizeof(DataType))
127 Цикл — for (IndexType i = 0; i < half_size; ++i)
128   Вызывает VERIFY_IS_APPROX(out(i), in1(i + half_size))
129   Вызывает VERIFY_IS_APPROX(out(i + half_size), in1(i))
132 Записывает в in1 значение in1.random()
133 Вызывает out.setZero()
134 Объявляет — DataType* gpu_data_out = static_cast<DataType*>(sycl_device.allocate(full_size * sizeof(DataType)));
135 Объявляет — TensorMap<tensor_type> gpu2(gpu_data_out, tensorRange);
137 Вызывает sycl_device.memcpyHostToDevice(gpu_data, in1.data(), full_size * sizeof(DataType))
138 Вызывает sycl_device.memcpy(gpu_data_out + half_size, gpu_data, half_size * sizeof(DataType))
139 Вызывает sycl_device.memcpy(gpu_data_out, gpu_data + half_size, half_size * sizeof(DataType))
140 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_data_out, full_size * sizeof(DataType))
142 Цикл — for (IndexType i = 0; i < half_size; ++i)
143   Вызывает VERIFY_IS_APPROX(out(i), in1(i + half_size))
144   Вызывает VERIFY_IS_APPROX(out(i + half_size), in1(i))
147 Вызывает sycl_device.deallocate(gpu_data_out)
148 Вызывает sycl_device.deallocate(gpu_data)
```

<a id="sym-1807029"></a>

## test_sycl_memset_offsets

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sycl.cpp, строка 152 · function

```
void test_sycl_memset_offsets(const Eigen::SyclDevice & sycl_device)
```

AST · строки 152–177

```
153 Операция — using tensor_type = Tensor<DataType, 1, DataLayout, IndexType>;
154 Объявляет — IndexType full_size = 32;
155 Объявляет — IndexType half_size = full_size / 2;
156 Объявляет — array<IndexType, 1> tensorRange = {{full_size}};
157 Объявляет — tensor_type cpu_out(tensorRange);
158 Объявляет — tensor_type out(tensorRange);
160 Вызывает cpu_out.setZero()
162 Вызывает std::memset(cpu_out.data(), 0, half_size * sizeof(DataType))
163 Вызывает std::memset(cpu_out.data() + half_size, 1, half_size * sizeof(DataType))
165 Объявляет — DataType* gpu_data = static_cast<DataType*>(sycl_device.allocate(full_size * sizeof(DataType)));
166 Объявляет — TensorMap<tensor_type> gpu1(gpu_data, tensorRange);
168 Вызывает sycl_device.memset(gpu_data, 0, half_size * sizeof(DataType))
169 Вызывает sycl_device.memset(gpu_data + half_size, 1, half_size * sizeof(DataType))
170 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_data, full_size * sizeof(DataType))
172 Цикл — for (IndexType i = 0; i < full_size; ++i)
173   Вызывает VERIFY_IS_APPROX(out(i), cpu_out(i))
176 Вызывает sycl_device.deallocate(gpu_data)
```

<a id="sym-1807030"></a>

## test_sycl_computations

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sycl.cpp, строка 180 · function

```
void test_sycl_computations(const Eigen::SyclDevice & sycl_device)
```

AST · строки 180–314

```
182 Объявляет — IndexType sizeDim1 = 100;
183 Объявляет — IndexType sizeDim2 = 10;
184 Объявляет — IndexType sizeDim3 = 20;
185 Объявляет — array<IndexType, 3> tensorRange = {{sizeDim1, sizeDim2, sizeDim3}};
186 Объявляет — Tensor<DataType, 3,DataLayout, IndexType> in1(tensorRange);
187 Объявляет — Tensor<DataType, 3,DataLayout, IndexType> in2(tensorRange);
188 Объявляет — Tensor<DataType, 3,DataLayout, IndexType> in3(tensorRange);
189 Объявляет — Tensor<DataType, 3,DataLayout, IndexType> out(tensorRange);
191 Записывает в in2 значение in2.random()
192 Записывает в in3 значение in3.random()
194 Объявляет — DataType * gpu_in1_data = static_cast<DataType*>(sycl_device.allocate(in1.size()*sizeof(DataType)));
195 Объявляет — DataType * gpu_in2_data = static_cast<DataType*>(sycl_device.allocate(in2.size()*sizeof(DataType)));
196 Объявляет — DataType * gpu_in3_data = static_cast<DataType*>(sycl_device.allocate(in3.size()*sizeof(DataType)));
197 Объявляет — DataType * gpu_out_data = static_cast<DataType*>(sycl_device.allocate(out.size()*sizeof(DataType)));
199 Объявляет — TensorMap<Tensor<DataType, 3, DataLayout, IndexType>> gpu_in1(gpu_in1_data, tensorRange);
200 Объявляет — TensorMap<Tensor<DataType, 3, DataLayout, IndexType>> gpu_in2(gpu_in2_data, tensorRange);
201 Объявляет — TensorMap<Tensor<DataType, 3, DataLayout, IndexType>> gpu_in3(gpu_in3_data, tensorRange);
202 Объявляет — TensorMap<Tensor<DataType, 3, DataLayout, IndexType>> gpu_out(gpu_out_data, tensorRange);
205 Записывает в gpu_in1.device(sycl_device) значение gpu_in1.constant(1.2f)
206 Вызывает sycl_device.memcpyDeviceToHost(in1.data(), gpu_in1_data ,(in1.size())*sizeof(DataType))
207 Вызывает sycl_device.synchronize()
209 Цикл — for (IndexType i = 0; i < sizeDim1; ++i)
210   Цикл — for (IndexType j = 0; j < sizeDim2; ++j)
211     Цикл — for (IndexType k = 0; k < sizeDim3; ++k)
212       Вызывает VERIFY_IS_APPROX(in1(i,j,k), 1.2f)
216 Вызывает printf("a=1.2f Test passed\n")
219 Записывает в gpu_out.device(sycl_device) значение gpu_in1 * 1.2f
220 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_out_data ,(out.size())*sizeof(DataType))
221 Вызывает sycl_device.synchronize()
223 Цикл — for (IndexType i = 0; i < sizeDim1; ++i)
224   Цикл — for (IndexType j = 0; j < sizeDim2; ++j)
225     Цикл — for (IndexType k = 0; k < sizeDim3; ++k)
226       Вызывает VERIFY_IS_APPROX(out(i,j,k), in1(i,j,k) * 1.2f)
231 Вызывает printf("a=b*1.2f Test Passed\n")
234 Вызывает sycl_device.memcpyHostToDevice(gpu_in2_data, in2.data(),(in2.size())*sizeof(DataType))
235 Записывает в gpu_out.device(sycl_device) значение gpu_in1 * gpu_in2
236 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_out_data,(out.size())*sizeof(DataType))
237 Вызывает sycl_device.synchronize()
239 Цикл — for (IndexType i = 0; i < sizeDim1; ++i)
240   Цикл — for (IndexType j = 0; j < sizeDim2; ++j)
241     Цикл — for (IndexType k = 0; k < sizeDim3; ++k)
242       Вызывает VERIFY_IS_APPROX(out(i,j,k), in1(i,j,k) * in2(i,j,k))
248 Вызывает printf("c=a*b Test Passed\n")
251 Записывает в gpu_out.device(sycl_device) значение gpu_in1 + gpu_in2
252 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_out_data,(out.size())*sizeof(DataType))
253 Вызывает sycl_device.synchronize()
254 Цикл — for (IndexType i = 0; i < sizeDim1; ++i)
255   Цикл — for (IndexType j = 0; j < sizeDim2; ++j)
256     Цикл — for (IndexType k = 0; k < sizeDim3; ++k)
257       Вызывает VERIFY_IS_APPROX(out(i,j,k), in1(i,j,k) + in2(i,j,k))
263 Вызывает printf("c=a+b Test Passed\n")
266 Записывает в gpu_out.device(sycl_device) значение gpu_in1 * gpu_in1
267 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_out_data,(out.size())*sizeof(DataType))
268 Вызывает sycl_device.synchronize()
269 Цикл — for (IndexType i = 0; i < sizeDim1; ++i)
270   Цикл — for (IndexType j = 0; j < sizeDim2; ++j)
271     Цикл — for (IndexType k = 0; k < sizeDim3; ++k)
272       Вызывает VERIFY_IS_APPROX(out(i,j,k), in1(i,j,k) * in1(i,j,k))
278 Вызывает printf("c= a*a Test Passed\n")
281 Записывает в gpu_out.device(sycl_device) значение gpu_in1 * gpu_in1.constant(3.14f) + gpu_in2 * gpu_in2.constant(2.7f)
282 Вызывает sycl_device.memcpyDeviceToHost(out.data(),gpu_out_data,(out.size())*sizeof(DataType))
283 Вызывает sycl_device.synchronize()
284 Цикл — for (IndexType i = 0; i < sizeDim1; ++i)
285   Цикл — for (IndexType j = 0; j < sizeDim2; ++j)
286     Цикл — for (IndexType k = 0; k < sizeDim3; ++k)
287       Вызывает VERIFY_IS_APPROX(out(i,j,k), in1(i,j,k) * 3.14f + in2(i,j,k) * 2.7f)
293 Вызывает printf("a*3.14f + b*2.7f Test Passed\n")
296 Вызывает sycl_device.memcpyHostToDevice(gpu_in3_data, in3.data(),(in3.size())*sizeof(DataType))
297 Записывает в gpu_out.device(sycl_device) значение (gpu_in1 > gpu_in1.constant(0.5f)).select(gpu_in2, gpu_in3)
298 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_out_data,(out.size())*sizeof(DataType))
299 Вызывает sycl_device.synchronize()
300 Цикл — for (IndexType i = 0; i < sizeDim1; ++i)
301   Цикл — for (IndexType j = 0; j < sizeDim2; ++j)
302     Цикл — for (IndexType k = 0; k < sizeDim3; ++k)
303       Вызывает VERIFY_IS_APPROX(out(i, j, k), (in1(i, j, k) > 0.5f) ? in2(i, j, k) : in3(i, j, k))
309 Вызывает printf("d= (a>0.5? b:c) Test Passed\n")
310 Вызывает sycl_device.deallocate(gpu_in1_data)
311 Вызывает sycl_device.deallocate(gpu_in2_data)
312 Вызывает sycl_device.deallocate(gpu_in3_data)
313 Вызывает sycl_device.deallocate(gpu_out_data)
```

<a id="sym-1807031"></a>

## test_sycl_cast

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sycl.cpp, строка 316 · function

```
void test_sycl_cast(const Eigen::SyclDevice & sycl_device)
```

AST · строки 316–341

```
317 Объявляет — IndexType size = 20;
318 Объявляет — array<IndexType, 1> tensorRange = {{size}};
319 Объявляет — Tensor<Scalar1, 1, DataLayout, IndexType> in(tensorRange);
320 Объявляет — Tensor<Scalar2, 1, DataLayout, IndexType> out(tensorRange);
321 Объявляет — Tensor<Scalar2, 1, DataLayout, IndexType> out_host(tensorRange);
323 Записывает в in значение in.random()
325 Объявляет — Scalar1* gpu_in_data = static_cast<Scalar1*>(sycl_device.allocate(in.size()*sizeof(Scalar1)));
326 Объявляет — Scalar2 * gpu_out_data = static_cast<Scalar2*>(sycl_device.allocate(out.size()*sizeof(Scalar2)));
328 Объявляет — TensorMap<Tensor<Scalar1, 1, DataLayout, IndexType>> gpu_in(gpu_in_data, tensorRange);
329 Объявляет — TensorMap<Tensor<Scalar2, 1, DataLayout, IndexType>> gpu_out(gpu_out_data, tensorRange);
330 Вызывает sycl_device.memcpyHostToDevice(gpu_in_data, in.data(),(in.size())*sizeof(Scalar1))
331 Записывает в gpu_out.device(sycl_device) значение gpu_in. template cast<Scalar2>()
332 Вызывает sycl_device.memcpyDeviceToHost(out.data(), gpu_out_data, out.size()*sizeof(Scalar2))
333 Записывает в out_host значение in. template cast<Scalar2>()
334 Цикл — for(IndexType i=0; i< size; i++)
336   Вызывает VERIFY_IS_APPROX(out(i), out_host(i))
338 Вызывает printf("cast Test Passed\n")
339 Вызывает sycl_device.deallocate(gpu_in_data)
340 Вызывает sycl_device.deallocate(gpu_out_data)
```

<a id="sym-1807032"></a>

## sycl_computing_test_per_device

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sycl.cpp, строка 342 · function

```
void sycl_computing_test_per_device(dev_Selector s)
```

AST · строки 342–355

```
343 Объявляет — QueueInterface queueInterface(s);
344 Объявляет — auto sycl_device = Eigen::SyclDevice(&queueInterface);
345 Вызывает test_sycl_mem_transfers<DataType, RowMajor, int64_t>(sycl_device)
346 Вызывает test_sycl_computations<DataType, RowMajor, int64_t>(sycl_device)
347 Вызывает test_sycl_mem_sync<DataType, RowMajor, int64_t>(sycl_device)
348 Вызывает test_sycl_mem_sync_offsets<DataType, RowMajor, int64_t>(sycl_device)
349 Вызывает test_sycl_memset_offsets<DataType, RowMajor, int64_t>(sycl_device)
350 Вызывает test_sycl_mem_transfers<DataType, ColMajor, int64_t>(sycl_device)
351 Вызывает test_sycl_computations<DataType, ColMajor, int64_t>(sycl_device)
352 Вызывает test_sycl_mem_sync<DataType, ColMajor, int64_t>(sycl_device)
353 Вызывает test_sycl_cast<DataType, int, RowMajor, int64_t>(sycl_device)
354 Вызывает test_sycl_cast<DataType, int, ColMajor, int64_t>(sycl_device)
```

<a id="sym-1807033"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_sycl.cpp, строка 357 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_sycl)
```

AST · строки 357–361

```
358 Перебор — for (const auto& device :Eigen::get_sycl_supported_devices())
359   Вызывает CALL_SUBTEST(sycl_computing_test_per_device<float>(device))
```

<a id="sym-1807034"></a>

## isDynGroup

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 36 · function

```
bool isDynGroup(StaticSGroup<Sym...> const & dummy)
```

AST · строки 36–40

```
38 Операция — (void)dummy
39 Возвращает false
```

<a id="sym-1807035"></a>

## isDynGroup

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 42 · function

```
bool isDynGroup(DynamicSGroup const & dummy)
```

AST · строки 42–46

```
44 Операция — (void)dummy
45 Возвращает true
```

<a id="sym-1807036"></a>

## checkIdx::doCheck_

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 51 · function

```
int checkIdx::doCheck_(ArrType e,int flags,int dummy,std::set<uint64_t> & found,std::map<uint64_t,int> const & expected)
```

AST · строки 51–70

```
54 Объявляет — uint64_t value = e[0];
55 Цикл — for (std::size_t i = 1; i < e.size(); i++)
56   Записывает в value значение value * 10 + e[i]
59 Объявляет — auto it = expected.find(value);
60 Вызывает VERIFY((it != expected.end()))
61 Вызывает VERIFY_IS_EQUAL(it->second, flags)
66 Объявляет — auto p = found.insert(value);
67 Вызывает VERIFY((p.second))
69 Возвращает dummy
```

<a id="sym-1807037"></a>

## checkIdx::run

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 72 · function

```
int checkIdx::run(std::vector<int> e,int flags,int dummy,std::set<uint64_t> & found,std::map<uint64_t,int> const & expected)
```

Возвращает результат doCheck_ с аргументами e, flags, dummy, found, expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает doCheck_(e, flags, dummy, found, expected)
```

<a id="sym-1807038"></a>

## checkIdx::run

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 78 · function

```
int checkIdx::run(std::array<int,N> e,int flags,int dummy,std::set<uint64_t> & found,std::map<uint64_t,int> const & expected)
```

Возвращает результат doCheck_ с аргументами e, flags, dummy, found, expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает doCheck_(e, flags, dummy, found, expected)
```

<a id="sym-1807039"></a>

## test_symgroups_static

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 84 · function

```
void test_symgroups_static()
```

AST · строки 84–107

```
86 Объявляет — std::array<int, 7> identity{{0,1,2,3,4,5,6}};
89 Объявляет — StaticSGroup< AntiSymmetry<0,1>, Hermiticity<0,2> > group;
94 Объявляет — std::set<uint64_t> found;
95 Объявляет — std::map<uint64_t, int> expected;
96 Записывает в expected[ 123456] значение 0
97 Записывает в expected[1023456] значение NegationFlag
98 Записывает в expected[2103456] значение ConjugationFlag
99 Записывает в expected[1203456] значение ConjugationFlag | NegationFlag
100 Записывает в expected[2013456] значение ConjugationFlag | NegationFlag
101 Записывает в expected[ 213456] значение ConjugationFlag
103 Вызывает VERIFY_IS_EQUAL(group.size(), 6u)
104 Вызывает VERIFY_IS_EQUAL(group.globalFlags(), GlobalImagFlag)
105 Вызывает group.apply<checkIdx, int>(identity, 0, found, expected)
106 Вызывает VERIFY_IS_EQUAL(found.size(), 6u)
```

<a id="sym-1807040"></a>

## test_symgroups_dynamic

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 109 · function

```
void test_symgroups_dynamic()
```

AST · строки 109–136

```
111 Объявляет — std::vector<int> identity;
112 Цикл — for (int i = 0; i <= 6; i++)
113   Вызывает identity.push_back(i)
116 Объявляет — DynamicSGroup group;
117 Вызывает group.add(0,1,NegationFlag)
118 Вызывает group.add(0,2,ConjugationFlag)
120 Вызывает VERIFY_IS_EQUAL(group.size(), 6u)
121 Вызывает VERIFY_IS_EQUAL(group.globalFlags(), GlobalImagFlag)
123 Объявляет — std::set<uint64_t> found;
124 Объявляет — std::map<uint64_t, int> expected;
125 Записывает в expected[ 123456] значение 0
126 Записывает в expected[1023456] значение NegationFlag
127 Записывает в expected[2103456] значение ConjugationFlag
128 Записывает в expected[1203456] значение ConjugationFlag | NegationFlag
129 Записывает в expected[2013456] значение ConjugationFlag | NegationFlag
130 Записывает в expected[ 213456] значение ConjugationFlag
132 Вызывает VERIFY_IS_EQUAL(group.size(), 6u)
133 Вызывает VERIFY_IS_EQUAL(group.globalFlags(), GlobalImagFlag)
134 Вызывает group.apply<checkIdx, int>(identity, 0, found, expected)
135 Вызывает VERIFY_IS_EQUAL(found.size(), 6u)
```

<a id="sym-1807041"></a>

## test_symgroups_selection

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 138 · function

```
void test_symgroups_selection()
```

AST · строки 138–656

```
140 Объявляет — std::array<int, 7> identity7{{0,1,2,3,4,5,6}};
141 Объявляет — std::array<int, 10> identity10{{0,1,2,3,4,5,6,7,8,9}};
146 Объявляет — SGroup< AntiSymmetry<0,1>, Hermiticity<0,2> > group;
151 Объявляет — std::set<uint64_t> found;
152 Объявляет — std::map<uint64_t, int> expected;
153 Записывает в expected[ 123456] значение 0
154 Записывает в expected[1023456] значение NegationFlag
155 Записывает в expected[2103456] значение ConjugationFlag
156 Записывает в expected[1203456] значение ConjugationFlag | NegationFlag
157 Записывает в expected[2013456] значение ConjugationFlag | NegationFlag
158 Записывает в expected[ 213456] значение ConjugationFlag
160 Вызывает VERIFY(!isDynGroup(group))
161 Вызывает VERIFY_IS_EQUAL(group.size(), 6u)
162 Вызывает VERIFY_IS_EQUAL(group.globalFlags(), GlobalImagFlag)
163 Вызывает group.apply<checkIdx, int>(identity7, 0, found, expected)
164 Вызывает VERIFY_IS_EQUAL(found.size(), 6u)
171 Объявляет — SGroup< Symmetry<0,1>, Symmetry<2,3>, Symmetry<4,5>, Symmetry<6,7>, Symmetry<8,9> > group;
179 Объявляет — std::set<uint64_t> found;
180 Объявляет — std::map<uint64_t, int> expected;
181 Записывает в expected[ 123456789] значение 0
181 Записывает в expected[ 123456798] значение 0
181 Записывает в expected[ 123457689] значение 0
181 Записывает в expected[ 123457698] значение 0
182 Записывает в expected[ 123546789] значение 0
182 Записывает в expected[ 123546798] значение 0
182 Записывает в expected[ 123547689] значение 0
182 Записывает в expected[ 123547698] значение 0
183 Записывает в expected[ 132456789] значение 0
183 Записывает в expected[ 132456798] значение 0
183 Записывает в expected[ 132457689] значение 0
183 Записывает в expected[ 132457698] значение 0
184 Записывает в expected[ 132546789] значение 0
184 Записывает в expected[ 132546798] значение 0
184 Записывает в expected[ 132547689] значение 0
184 Записывает в expected[ 132547698] значение 0
185 Записывает в expected[1023456789] значение 0
185 Записывает в expected[1023456798] значение 0
185 Записывает в expected[1023457689] значение 0
185 Записывает в expected[1023457698] значение 0
186 Записывает в expected[1023546789] значение 0
186 Записывает в expected[1023546798] значение 0
186 Записывает в expected[1023547689] значение 0
186 Записывает в expected[1023547698] значение 0
187 Записывает в expected[1032456789] значение 0
187 Записывает в expected[1032456798] значение 0
187 Записывает в expected[1032457689] значение 0
187 Записывает в expected[1032457698] значение 0
188 Записывает в expected[1032546789] значение 0
188 Записывает в expected[1032546798] значение 0
188 Записывает в expected[1032547689] значение 0
188 Записывает в expected[1032547698] значение 0
190 Вызывает VERIFY(isDynGroup(group))
191 Вызывает VERIFY_IS_EQUAL(group.size(), 32u)
192 Вызывает VERIFY_IS_EQUAL(group.globalFlags(), 0)
193 Вызывает group.apply<checkIdx, int>(identity10, 0, found, expected)
194 Вызывает VERIFY_IS_EQUAL(found.size(), 32u)
198 Вызывает found.clear()
199 Объявляет — StaticSGroup< Symmetry<0,1>, Symmetry<2,3>, Symmetry<4,5>, Symmetry<6,7>, Symmetry<8,9> > group_static;
206 Вызывает VERIFY_IS_EQUAL(group_static.size(), 32u)
207 Вызывает VERIFY_IS_EQUAL(group_static.globalFlags(), 0)
208 Вызывает group_static.apply<checkIdx, int>(identity10, 0, found, expected)
209 Вызывает VERIFY_IS_EQUAL(found.size(), 32u)
214 Объявляет — SGroup< Symmetry<0,1>, Symmetry<1,2>, Symmetry<2,3>, Symmetry<3,4>, Symmetry<4,5>, Symmetry<5,6> > group;
223 Объявляет — std::set<uint64_t> found;
224 Объявляет — uint64_t pre_expected[5040] = { 123456, 1023456, 213456, 2013456, 1203456, 2103456, 132456, 1032456, 312456, 3012456, 1302456, 3102456, 231456, 2031456, 321456, 3021456, 2301456, 3201456, 1230456, 2130456, 1320456, 3120456, 2310456, 3210456, 124356, 1024356, 214356, 2014356, 1204356, 2104356, 142356, 1042356, 412356, 4012356, 1402356, 4102356, 241356, 2041356, 421356, 4021356, 2401356, 4201356, 1240356, 2140356, 1420356, 4120356, 2410356, 4210356, 134256, 1034256, 314256, 3014256, 1304256, 3104256, 143256, 1043256, 413256, 4013256, 1403256, 4103256, 341256, 3041256, 431256, 4031256, 3401256, 4301256, 1340256, 3140256, 1430256, 4130256, 3410256, 4310256, 234156, 2034156, 324156, 3024156, 2304156, 3204156, 243156, 2043156, 423156, 4023156, 2403156, 4203156, 342156, 3042156, 432156, 4032156, 3402156, 4302156, 2340156, 3240156, 2430156, 4230156, 3420156, 4320156, 1234056, 2134056, 1324056, 3124056, 2314056, 3214056, 1243056, 2143056, 1423056, 4123056, 2413056, 4213056, 1342056, 3142056, 1432056, 4132056, 3412056, 4312056, 2341056, 3241056, 2431056, 4231056, 3421056, 4321056, 123546, 1023546, 213546, 2013546, 1203546, 2103546, 132546, 1032546, 312546, 3012546, 1302546, 3102546, 231546, 2031546, 321546, 3021546, 2301546, 3201546, 1230546, 2130546, 1320546, 3120546, 2310546, 3210546, 125346, 1025346, 215346, 2015346, 1205346, 2105346, 152346, 1052346, 512346, 5012346, 1502346, 5102346, 251346, 2051346, 521346, 5021346, 2501346, 5201346, 1250346, 2150346, 1520346, 5120346, 2510346, 5210346, 135246, 1035246, 315246, 3015246, 1305246, 3105246, 153246, 1053246, 513246, 5013246, 1503246, 5103246, 351246, 3051246, 531246, 5031246, 3501246, 5301246, 1350246, 3150246, 1530246, 5130246, 3510246, 5310246, 235146, 2035146, 325146, 3025146, 2305146, 3205146, 253146, 2053146, 523146, 5023146, 2503146, 5203146, 352146, 3052146, 532146, 5032146, 3502146, 5302146, 2350146, 3250146, 2530146, 5230146, 3520146, 5320146, 1235046, 2135046, 1325046, 3125046, 2315046, 3215046, 1253046, 2153046, 1523046, 5123046, 2513046, 5213046, 1352046, 3152046, 1532046, 5132046, 3512046, 5312046, 2351046, 3251046, 2531046, 5231046, 3521046, 5321046, 124536, 1024536, 214536, 2014536, 1204536, 2104536, 142536, 1042536, 412536, 4012536, 1402536, 4102536, 241536, 2041536, 421536, 4021536, 2401536, 4201536, 1240536, 2140536, 1420536, 4120536, 2410536, 4210536, 125436, 1025436, 215436, 2015436, 1205436, 2105436, 152436, 1052436, 512436, 5012436, 1502436, 5102436, 251436, 2051436, 521436, 5021436, 2501436, 5201436, 1250436, 2150436, 1520436, 5120436, 2510436, 5210436, 145236, 1045236, 415236, 4015236, 1405236, 4105236, 154236, 1054236, 514236, 5014236, 1504236, 5104236, 451236, 4051236, 541236, 5041236, 4501236, 5401236, 1450236, 4150236, 1540236, 5140236, 4510236, 5410236, 245136, 2045136, 425136, 4025136, 2405136, 4205136, 254136, 2054136, 524136, 5024136, 2504136, 5204136, 452136, 4052136, 542136, 5042136, 4502136, 5402136, 2450136, 4250136, 2540136, 5240136, 4520136, 5420136, 1245036, 2145036, 1425036, 4125036, 2415036, 4215036, 1254036, 2154036, 1524036, 5124036, 2514036, 5214036, 1452036, 4152036, 1542036, 5142036, 4512036, 5412036, 2451036, 4251036, 2541036, 5241036, 4521036, 5421036, 134526, 1034526, 314526, 3014526, 1304526, 3104526, 143526, 1043526, 413526, 4013526, 1403526, 4103526, 341526, 3041526, 431526, 4031526, 3401526, 4301526, 1340526, 3140526, 1430526, 4130526, 3410526, 4310526, 135426, 1035426, 315426, 3015426, 1305426, 3105426, 153426, 1053426, 513426, 5013426, 1503426, 5103426, 351426, 3051426, 531426, 5031426, 3501426, 5301426, 1350426, 3150426, 1530426, 5130426, 3510426, 5310426, 145326, 1045326, 415326, 4015326, 1405326, 4105326, 154326, 1054326, 514326, 5014326, 1504326, 5104326, 451326, 4051326, 541326, 5041326, 4501326, 5401326, 1450326, 4150326, 1540326, 5140326, 4510326, 5410326, 345126, 3045126, 435126, 4035126, 3405126, 4305126, 354126, 3054126, 534126, 5034126, 3504126, 5304126, 453126, 4053126, 543126, 5043126, 4503126, 5403126, 3450126, 4350126, 3540126, 5340126, 4530126, 5430126, 1345026, 3145026, 1435026, 4135026, 3415026, 4315026, 1354026, 3154026, 1534026, 5134026, 3514026, 5314026, 1453026, 4153026, 1543026, 5143026, 4513026, 5413026, 3451026, 4351026, 3541026, 5341026, 4531026, 5431026, 234516, 2034516, 324516, 3024516, 2304516, 3204516, 243516, 2043516, 423516, 4023516, 2403516, 4203516, 342516, 3042516, 432516, 4032516, 3402516, 4302516, 2340516, 3240516, 2430516, 4230516, 3420516, 4320516, 235416, 2035416, 325416, 3025416, 2305416, 3205416, 253416, 2053416, 523416, 5023416, 2503416, 5203416, 352416, 3052416, 532416, 5032416, 3502416, 5302416, 2350416, 3250416, 2530416, 5230416, 3520416, 5320416, 245316, 2045316, 425316, 4025316, 2405316, 4205316, 254316, 2054316, 524316, 5024316, 2504316, 5204316, 452316, 4052316, 542316, 5042316, 4502316, 5402316, 2450316, 4250316, 2540316, 5240316, 4520316, 5420316, 345216, 3045216, 435216, 4035216, 3405216, 4305216, 354216, 3054216, 534216, 5034216, 3504216, 5304216, 453216, 4053216, 543216, 5043216, 4503216, 5403216, 3450216, 4350216, 3540216, 5340216, 4530216, 5430216, 2345016, 3245016, 2435016, 4235016, 3425016, 4325016, 2354016, 3254016, 2534016, 5234016, 3524016, 5324016, 2453016, 4253016, 2543016, 5243016, 4523016, 5423016, 3452016, 4352016, 3542016, 5342016, 4532016, 5432016, 1234506, 2134506, 1324506, 3124506, 2314506, 3214506, 1243506, 2143506, 1423506, 4123506, 2413506, 4213506, 1342506, 3142506, 1432506, 4132506, 3412506, 4312506, 2341506, 3241506, 2431506, 4231506, 3421506, 4321506, 1235406, 2135406, 1325406, 3125406, 2315406, 3215406, 1253406, 2153406, 1523406, 5123406, 2513406, 5213406, 1352406, 3152406, 1532406, 5132406, 3512406, 5312406, 2351406, 3251406, 2531406, 5231406, 3521406, 5321406, 1245306, 2145306, 1425306, 4125306, 2415306, 4215306, 1254306, 2154306, 1524306, 5124306, 2514306, 5214306, 1452306, 4152306, 1542306, 5142306, 4512306, 5412306, 2451306, 4251306, 2541306, 5241306, 4521306, 5421306, 1345206, 3145206, 1435206, 4135206, 3415206, 4315206, 1354206, 3154206, 1534206, 5134206, 3514206, 5314206, 1453206, 4153206, 1543206, 5143206, 4513206, 5413206, 3451206, 4351206, 3541206, 5341206, 4531206, 5431206, 2345106, 3245106, 2435106, 4235106, 3425106, 4325106, 2354106, 3254106, 2534106, 5234106, 3524106, 5324106, 2453106, 4253106, 2543106, 5243106, 4523106, 5423106, 3452106, 4352106, 3542106, 5342106, 4532106, 5432106, 123465, 1023465, 213465, 2013465, 1203465, 2103465, 132465, 1032465, 312465, 3012465, 1302465, 3102465, 231465, 2031465, 321465, 3021465, 2301465, 3201465, 1230465, 2130465, 1320465, 3120465, 2310465, 3210465, 124365, 1024365, 214365, 2014365, 1204365, 2104365, 142365, 1042365, 412365, 4012365, 1402365, 4102365, 241365, 2041365, 421365, 4021365, 2401365, 4201365, 1240365, 2140365, 1420365, 4120365, 2410365, 4210365, 134265, 1034265, 314265, 3014265, 1304265, 3104265, 143265, 1043265, 413265, 4013265, 1403265, 4103265, 341265, 3041265, 431265, 4031265, 3401265, 4301265, 1340265, 3140265, 1430265, 4130265, 3410265, 4310265, 234165, 2034165, 324165, 3024165, 2304165, 3204165, 243165, 2043165, 423165, 4023165, 2403165, 4203165, 342165, 3042165, 432165, 4032165, 3402165, 4302165, 2340165, 3240165, 2430165, 4230165, 3420165, 4320165, 1234065, 2134065, 1324065, 3124065, 2314065, 3214065, 1243065, 2143065, 1423065, 4123065, 2413065, 4213065, 1342065, 3142065, 1432065, 4132065, 3412065, 4312065, 2341065, 3241065, 2431065, 4231065, 3421065, 4321065, 123645, 1023645, 213645, 2013645, 1203645, 2103645, 132645, 1032645, 312645, 3012645, 1302645, 3102645, 231645, 2031645, 321645, 3021645, 2301645, 3201645, 1230645, 2130645, 1320645, 3120645, 2310645, 3210645, 126345, 1026345, 216345, 2016345, 1206345, 2106345, 162345, 1062345, 612345, 6012345, 1602345, 6102345, 261345, 2061345, 621345, 6021345, 2601345, 6201345, 1260345, 2160345, 1620345, 6120345, 2610345, 6210345, 136245, 1036245, 316245, 3016245, 1306245, 3106245, 163245, 1063245, 613245, 6013245, 1603245, 6103245, 361245, 3061245, 631245, 6031245, 3601245, 6301245, 1360245, 3160245, 1630245, 6130245, 3610245, 6310245, 236145, 2036145, 326145, 3026145, 2306145, 3206145, 263145, 2063145, 623145, 6023145, 2603145, 6203145, 362145, 3062145, 632145, 6032145, 3602145, 6302145, 2360145, 3260145, 2630145, 6230145, 3620145, 6320145, 1236045, 2136045, 1326045, 3126045, 2316045, 3216045, 1263045, 2163045, 1623045, 6123045, 2613045, 6213045, 1362045, 3162045, 1632045, 6132045, 3612045, 6312045, 2361045, 3261045, 2631045, 6231045, 3621045, 6321045, 124635, 1024635, 214635, 2014635, 1204635, 2104635, 142635, 1042635, 412635, 4012635, 1402635, 4102635, 241635, 2041635, 421635, 4021635, 2401635, 4201635, 1240635, 2140635, 1420635, 4120635, 2410635, 4210635, 126435, 1026435, 216435, 2016435, 1206435, 2106435, 162435, 1062435, 612435, 6012435, 1602435, 6102435, 261435, 2061435, 621435, 6021435, 2601435, 6201435, 1260435, 2160435, 1620435, 6120435, 2610435, 6210435, 146235, 1046235, 416235, 4016235, 1406235, 4106235, 164235, 1064235, 614235, 6014235, 1604235, 6104235, 461235, 4061235, 641235, 6041235, 4601235, 6401235, 1460235, 4160235, 1640235, 6140235, 4610235, 6410235, 246135, 2046135, 426135, 4026135, 2406135, 4206135, 264135, 2064135, 624135, 6024135, 2604135, 6204135, 462135, 4062135, 642135, 6042135, 4602135, 6402135, 2460135, 4260135, 2640135, 6240135, 4620135, 6420135, 1246035, 2146035, 1426035, 4126035, 2416035, 4216035, 1264035, 2164035, 1624035, 6124035, 2614035, 6214035, 1462035, 4162035, 1642035, 6142035, 4612035, 6412035, 2461035, 4261035, 2641035, 6241035, 4621035, 6421035, 134625, 1034625, 314625, 3014625, 1304625, 3104625, 143625, 1043625, 413625, 4013625, 1403625, 4103625, 341625, 3041625, 431625, 4031625, 3401625, 4301625, 1340625, 3140625, 1430625, 4130625, 3410625, 4310625, 136425, 1036425, 316425, 3016425, 1306425, 3106425, 163425, 1063425, 613425, 6013425, 1603425, 6103425, 361425, 3061425, 631425, 6031425, 3601425, 6301425, 1360425, 3160425, 1630425, 6130425, 3610425, 6310425, 146325, 1046325, 416325, 4016325, 1406325, 4106325, 164325, 1064325, 614325, 6014325, 1604325, 6104325, 461325, 4061325, 641325, 6041325, 4601325, 6401325, 1460325, 4160325, 1640325, 6140325, 4610325, 6410325, 346125, 3046125, 436125, 4036125, 3406125, 4306125, 364125, 3064125, 634125, 6034125, 3604125, 6304125, 463125, 4063125, 643125, 6043125, 4603125, 6403125, 3460125, 4360125, 3640125, 6340125, 4630125, 6430125, 1346025, 3146025, 1436025, 4136025, 3416025, 4316025, 1364025, 3164025, 1634025, 6134025, 3614025, 6314025, 1463025, 4163025, 1643025, 6143025, 4613025, 6413025, 3461025, 4361025, 3641025, 6341025, 4631025, 6431025, 234615, 2034615, 324615, 3024615, 2304615, 3204615, 243615, 2043615, 423615, 4023615, 2403615, 4203615, 342615, 3042615, 432615, 4032615, 3402615, 4302615, 2340615, 3240615, 2430615, 4230615, 3420615, 4320615, 236415, 2036415, 326415, 3026415, 2306415, 3206415, 263415, 2063415, 623415, 6023415, 2603415, 6203415, 362415, 3062415, 632415, 6032415, 3602415, 6302415, 2360415, 3260415, 2630415, 6230415, 3620415, 6320415, 246315, 2046315, 426315, 4026315, 2406315, 4206315, 264315, 2064315, 624315, 6024315, 2604315, 6204315, 462315, 4062315, 642315, 6042315, 4602315, 6402315, 2460315, 4260315, 2640315, 6240315, 4620315, 6420315, 346215, 3046215, 436215, 4036215, 3406215, 4306215, 364215, 3064215, 634215, 6034215, 3604215, 6304215, 463215, 4063215, 643215, 6043215, 4603215, 6403215, 3460215, 4360215, 3640215, 6340215, 4630215, 6430215, 2346015, 3246015, 2436015, 4236015, 3426015, 4326015, 2364015, 3264015, 2634015, 6234015, 3624015, 6324015, 2463015, 4263015, 2643015, 6243015, 4623015, 6423015, 3462015, 4362015, 3642015, 6342015, 4632015, 6432015, 1234605, 2134605, 1324605, 3124605, 2314605, 3214605, 1243605, 2143605, 1423605, 4123605, 2413605, 4213605, 1342605, 3142605, 1432605, 4132605, 3412605, 4312605, 2341605, 3241605, 2431605, 4231605, 3421605, 4321605, 1236405, 2136405, 1326405, 3126405, 2316405, 3216405, 1263405, 2163405, 1623405, 6123405, 2613405, 6213405, 1362405, 3162405, 1632405, 6132405, 3612405, 6312405, 2361405, 3261405, 2631405, 6231405, 3621405, 6321405, 1246305, 2146305, 1426305, 4126305, 2416305, 4216305, 1264305, 2164305, 1624305, 6124305, 2614305, 6214305, 1462305, 4162305, 1642305, 6142305, 4612305, 6412305, 2461305, 4261305, 2641305, 6241305, 4621305, 6421305, 1346205, 3146205, 1436205, 4136205, 3416205, 4316205, 1364205, 3164205, 1634205, 6134205, 3614205, 6314205, 1463205, 4163205, 1643205, 6143205, 4613205, 6413205, 3461205, 4361205, 3641205, 6341205, 4631205, 6431205, 2346105, 3246105, 2436105, 4236105, 3426105, 4326105, 2364105, 3264105, 2634105, 6234105, 3624105, 6324105, 2463105, 4263105, 2643105, 6243105, 4623105, 6423105, 3462105, 4362105, 3642105, 6342105, 4632105, 6432105, 123564, 1023564, 213564, 2013564, 1203564, 2103564, 132564, 1032564, 312564, 3012564, 1302564, 3102564, 231564, 2031564, 321564, 3021564, 2301564, 3201564, 1230564, 2130564, 1320564, 3120564, 2310564, 3210564, 125364, 1025364, 215364, 2015364, 1205364, 2105364, 152364, 1052364, 512364, 5012364, 1502364, 5102364, 251364, 2051364, 521364, 5021364, 2501364, 5201364, 1250364, 2150364, 1520364, 5120364, 2510364, 5210364, 135264, 1035264, 315264, 3015264, 1305264, 3105264, 153264, 1053264, 513264, 5013264, 1503264, 5103264, 351264, 3051264, 531264, 5031264, 3501264, 5301264, 1350264, 3150264, 1530264, 5130264, 3510264, 5310264, 235164, 2035164, 325164, 3025164, 2305164, 3205164, 253164, 2053164, 523164, 5023164, 2503164, 5203164, 352164, 3052164, 532164, 5032164, 3502164, 5302164, 2350164, 3250164, 2530164, 5230164, 3520164, 5320164, 1235064, 2135064, 1325064, 3125064, 2315064, 3215064, 1253064, 2153064, 1523064, 5123064, 2513064, 5213064, 1352064, 3152064, 1532064, 5132064, 3512064, 5312064, 2351064, 3251064, 2531064, 5231064, 3521064, 5321064, 123654, 1023654, 213654, 2013654, 1203654, 2103654, 132654, 1032654, 312654, 3012654, 1302654, 3102654, 231654, 2031654, 321654, 3021654, 2301654, 3201654, 1230654, 2130654, 1320654, 3120654, 2310654, 3210654, 126354, 1026354, 216354, 2016354, 1206354, 2106354, 162354, 1062354, 612354, 6012354, 1602354, 6102354, 261354, 2061354, 621354, 6021354, 2601354, 6201354, 1260354, 2160354, 1620354, 6120354, 2610354, 6210354, 136254, 1036254, 316254, 3016254, 1306254, 3106254, 163254, 1063254, 613254, 6013254, 1603254, 6103254, 361254, 3061254, 631254, 6031254, 3601254, 6301254, 1360254, 3160254, 1630254, 6130254, 3610254, 6310254, 236154, 2036154, 326154, 3026154, 2306154, 3206154, 263154, 2063154, 623154, 6023154, 2603154, 6203154, 362154, 3062154, 632154, 6032154, 3602154, 6302154, 2360154, 3260154, 2630154, 6230154, 3620154, 6320154, 1236054, 2136054, 1326054, 3126054, 2316054, 3216054, 1263054, 2163054, 1623054, 6123054, 2613054, 6213054, 1362054, 3162054, 1632054, 6132054, 3612054, 6312054, 2361054, 3261054, 2631054, 6231054, 3621054, 6321054, 125634, 1025634, 215634, 2015634, 1205634, 2105634, 152634, 1052634, 512634, 5012634, 1502634, 5102634, 251634, 2051634, 521634, 5021634, 2501634, 5201634, 1250634, 2150634, 1520634, 5120634, 2510634, 5210634, 126534, 1026534, 216534, 2016534, 1206534, 2106534, 162534, 1062534, 612534, 6012534, 1602534, 6102534, 261534, 2061534, 621534, 6021534, 2601534, 6201534, 1260534, 2160534, 1620534, 6120534, 2610534, 6210534, 156234, 1056234, 516234, 5016234, 1506234, 5106234, 165234, 1065234, 615234, 6015234, 1605234, 6105234, 561234, 5061234, 651234, 6051234, 5601234, 6501234, 1560234, 5160234, 1650234, 6150234, 5610234, 6510234, 256134, 2056134, 526134, 5026134, 2506134, 5206134, 265134, 2065134, 625134, 6025134, 2605134, 6205134, 562134, 5062134, 652134, 6052134, 5602134, 6502134, 2560134, 5260134, 2650134, 6250134, 5620134, 6520134, 1256034, 2156034, 1526034, 5126034, 2516034, 5216034, 1265034, 2165034, 1625034, 6125034, 2615034, 6215034, 1562034, 5162034, 1652034, 6152034, 5612034, 6512034, 2561034, 5261034, 2651034, 6251034, 5621034, 6521034, 135624, 1035624, 315624, 3015624, 1305624, 3105624, 153624, 1053624, 513624, 5013624, 1503624, 5103624, 351624, 3051624, 531624, 5031624, 3501624, 5301624, 1350624, 3150624, 1530624, 5130624, 3510624, 5310624, 136524, 1036524, 316524, 3016524, 1306524, 3106524, 163524, 1063524, 613524, 6013524, 1603524, 6103524, 361524, 3061524, 631524, 6031524, 3601524, 6301524, 1360524, 3160524, 1630524, 6130524, 3610524, 6310524, 156324, 1056324, 516324, 5016324, 1506324, 5106324, 165324, 1065324, 615324, 6015324, 1605324, 6105324, 561324, 5061324, 651324, 6051324, 5601324, 6501324, 1560324, 5160324, 1650324, 6150324, 5610324, 6510324, 356124, 3056124, 536124, 5036124, 3506124, 5306124, 365124, 3065124, 635124, 6035124, 3605124, 6305124, 563124, 5063124, 653124, 6053124, 5603124, 6503124, 3560124, 5360124, 3650124, 6350124, 5630124, 6530124, 1356024, 3156024, 1536024, 5136024, 3516024, 5316024, 1365024, 3165024, 1635024, 6135024, 3615024, 6315024, 1563024, 5163024, 1653024, 6153024, 5613024, 6513024, 3561024, 5361024, 3651024, 6351024, 5631024, 6531024, 235614, 2035614, 325614, 3025614, 2305614, 3205614, 253614, 2053614, 523614, 5023614, 2503614, 5203614, 352614, 3052614, 532614, 5032614, 3502614, 5302614, 2350614, 3250614, 2530614, 5230614, 3520614, 5320614, 236514, 2036514, 326514, 3026514, 2306514, 3206514, 263514, 2063514, 623514, 6023514, 2603514, 6203514, 362514, 3062514, 632514, 6032514, 3602514, 6302514, 2360514, 3260514, 2630514, 6230514, 3620514, 6320514, 256314, 2056314, 526314, 5026314, 2506314, 5206314, 265314, 2065314, 625314, 6025314, 2605314, 6205314, 562314, 5062314, 652314, 6052314, 5602314, 6502314, 2560314, 5260314, 2650314, 6250314, 5620314, 6520314, 356214, 3056214, 536214, 5036214, 3506214, 5306214, 365214, 3065214, 635214, 6035214, 3605214, 6305214, 563214, 5063214, 653214, 6053214, 5603214, 6503214, 3560214, 5360214, 3650214, 6350214, 5630214, 6530214, 2356014, 3256014, 2536014, 5236014, 3526014, 5326014, 2365014, 3265014, 2635014, 6235014, 3625014, 6325014, 2563014, 5263014, 2653014, 6253014, 5623014, 6523014, 3562014, 5362014, 3652014, 6352014, 5632014, 6532014, 1235604, 2135604, 1325604, 3125604, 2315604, 3215604, 1253604, 2153604, 1523604, 5123604, 2513604, 5213604, 1352604, 3152604, 1532604, 5132604, 3512604, 5312604, 2351604, 3251604, 2531604, 5231604, 3521604, 5321604, 1236504, 2136504, 1326504, 3126504, 2316504, 3216504, 1263504, 2163504, 1623504, 6123504, 2613504, 6213504, 1362504, 3162504, 1632504, 6132504, 3612504, 6312504, 2361504, 3261504, 2631504, 6231504, 3621504, 6321504, 1256304, 2156304, 1526304, 5126304, 2516304, 5216304, 1265304, 2165304, 1625304, 6125304, 2615304, 6215304, 1562304, 5162304, 1652304, 6152304, 5612304, 6512304, 2561304, 5261304, 2651304, 6251304, 5621304, 6521304, 1356204, 3156204, 1536204, 5136204, 3516204, 5316204, 1365204, 3165204, 1635204, 6135204, 3615204, 6315204, 1563204, 5163204, 1653204, 6153204, 5613204, 6513204, 3561204, 5361204, 3651204, 6351204, 5631204, 6531204, 2356104, 3256104, 2536104, 5236104, 3526104, 5326104, 2365104, 3265104, 2635104, 6235104, 3625104, 6325104, 2563104, 5263104, 2653104, 6253104, 5623104, 6523104, 3562104, 5362104, 3652104, 6352104, 5632104, 6532104, 124563, 1024563, 214563, 2014563, 1204563, 2104563, 142563, 1042563, 412563, 4012563, 1402563, 4102563, 241563, 2041563, 421563, 4021563, 2401563, 4201563, 1240563, 2140563, 1420563, 4120563, 2410563, 4210563, 125463, 1025463, 215463, 2015463, 1205463, 2105463, 152463, 1052463, 512463, 5012463, 1502463, 5102463, 251463, 2051463, 521463, 5021463, 2501463, 5201463, 1250463, 2150463, 1520463, 5120463, 2510463, 5210463, 145263, 1045263, 415263, 4015263, 1405263, 4105263, 154263, 1054263, 514263, 5014263, 1504263, 5104263, 451263, 4051263, 541263, 5041263, 4501263, 5401263, 1450263, 4150263, 1540263, 5140263, 4510263, 5410263, 245163, 2045163, 425163, 4025163, 2405163, 4205163, 254163, 2054163, 524163, 5024163, 2504163, 5204163, 452163, 4052163, 542163, 5042163, 4502163, 5402163, 2450163, 4250163, 2540163, 5240163, 4520163, 5420163, 1245063, 2145063, 1425063, 4125063, 2415063, 4215063, 1254063, 2154063, 1524063, 5124063, 2514063, 5214063, 1452063, 4152063, 1542063, 5142063, 4512063, 5412063, 2451063, 4251063, 2541063, 5241063, 4521063, 5421063, 124653, 1024653, 214653, 2014653, 1204653, 2104653, 142653, 1042653, 412653, 4012653, 1402653, 4102653, 241653, 2041653, 421653, 4021653, 2401653, 4201653, 1240653, 2140653, 1420653, 4120653, 2410653, 4210653, 126453, 1026453, 216453, 2016453, 1206453, 2106453, 162453, 1062453, 612453, 6012453, 1602453, 6102453, 261453, 2061453, 621453, 6021453, 2601453, 6201453, 1260453, 2160453, 1620453, 6120453, 2610453, 6210453, 146253, 1046253, 416253, 4016253, 1406253, 4106253, 164253, 1064253, 614253, 6014253, 1604253, 6104253, 461253, 4061253, 641253, 6041253, 4601253, 6401253, 1460253, 4160253, 1640253, 6140253, 4610253, 6410253, 246153, 2046153, 426153, 4026153, 2406153, 4206153, 264153, 2064153, 624153, 6024153, 2604153, 6204153, 462153, 4062153, 642153, 6042153, 4602153, 6402153, 2460153, 4260153, 2640153, 6240153, 4620153, 6420153, 1246053, 2146053, 1426053, 4126053, 2416053, 4216053, 1264053, 2164053, 1624053, 6124053, 2614053, 6214053, 1462053, 4162053, 1642053, 6142053, 4612053, 6412053, 2461053, 4261053, 2641053, 6241053, 4621053, 6421053, 125643, 1025643, 215643, 2015643, 1205643, 2105643, 152643, 1052643, 512643, 5012643, 1502643, 5102643, 251643, 2051643, 521643, 5021643, 2501643, 5201643, 1250643, 2150643, 1520643, 5120643, 2510643, 5210643, 126543, 1026543, 216543, 2016543, 1206543, 2106543, 162543, 1062543, 612543, 6012543, 1602543, 6102543, 261543, 2061543, 621543, 6021543, 2601543, 6201543, 1260543, 2160543, 1620543, 6120543, 2610543, 6210543, 156243, 1056243, 516243, 5016243, 1506243, 5106243, 165243, 1065243, 615243, 6015243, 1605243, 6105243, 561243, 5061243, 651243, 6051243, 5601243, 6501243, 1560243, 5160243, 1650243, 6150243, 5610243, 6510243, 256143, 2056143, 526143, 5026143, 2506143, 5206143, 265143, 2065143, 625143, 6025143, 2605143, 6205143, 562143, 5062143, 652143, 6052143, 5602143, 6502143, 2560143, 5260143, 2650143, 6250143, 5620143, 6520143, 1256043, 2156043, 1526043, 5126043, 2516043, 5216043, 1265043, 2165043, 1625043, 6125043, 2615043, 6215043, 1562043, 5162043, 1652043, 6152043, 5612043, 6512043, 2561043, 5261043, 2651043, 6251043, 5621043, 6521043, 145623, 1045623, 415623, 4015623, 1405623, 4105623, 154623, 1054623, 514623, 5014623, 1504623, 5104623, 451623, 4051623, 541623, 5041623, 4501623, 5401623, 1450623, 4150623, 1540623, 5140623, 4510623, 5410623, 146523, 1046523, 416523, 4016523, 1406523, 4106523, 164523, 1064523, 614523, 6014523, 1604523, 6104523, 461523, 4061523, 641523, 6041523, 4601523, 6401523, 1460523, 4160523, 1640523, 6140523, 4610523, 6410523, 156423, 1056423, 516423, 5016423, 1506423, 5106423, 165423, 1065423, 615423, 6015423, 1605423, 6105423, 561423, 5061423, 651423, 6051423, 5601423, 6501423, 1560423, 5160423, 1650423, 6150423, 5610423, 6510423, 456123, 4056123, 546123, 5046123, 4506123, 5406123, 465123, 4065123, 645123, 6045123, 4605123, 6405123, 564123, 5064123, 654123, 6054123, 5604123, 6504123, 4560123, 5460123, 4650123, 6450123, 5640123, 6540123, 1456023, 4156023, 1546023, 5146023, 4516023, 5416023, 1465023, 4165023, 1645023, 6145023, 4615023, 6415023, 1564023, 5164023, 1654023, 6154023, 5614023, 6514023, 4561023, 5461023, 4651023, 6451023, 5641023, 6541023, 245613, 2045613, 425613, 4025613, 2405613, 4205613, 254613, 2054613, 524613, 5024613, 2504613, 5204613, 452613, 4052613, 542613, 5042613, 4502613, 5402613, 2450613, 4250613, 2540613, 5240613, 4520613, 5420613, 246513, 2046513, 426513, 4026513, 2406513, 4206513, 264513, 2064513, 624513, 6024513, 2604513, 6204513, 462513, 4062513, 642513, 6042513, 4602513, 6402513, 2460513, 4260513, 2640513, 6240513, 4620513, 6420513, 256413, 2056413, 526413, 5026413, 2506413, 5206413, 265413, 2065413, 625413, 6025413, 2605413, 6205413, 562413, 5062413, 652413, 6052413, 5602413, 6502413, 2560413, 5260413, 2650413, 6250413, 5620413, 6520413, 456213, 4056213, 546213, 5046213, 4506213, 5406213, 465213, 4065213, 645213, 6045213, 4605213, 6405213, 564213, 5064213, 654213, 6054213, 5604213, 6504213, 4560213, 5460213, 4650213, 6450213, 5640213, 6540213, 2456013, 4256013, 2546013, 5246013, 4526013, 5426013, 2465013, 4265013, 2645013, 6245013, 4625013, 6425013, 2564013, 5264013, 2654013, 6254013, 5624013, 6524013, 4562013, 5462013, 4652013, 6452013, 5642013, 6542013, 1245603, 2145603, 1425603, 4125603, 2415603, 4215603, 1254603, 2154603, 1524603, 5124603, 2514603, 5214603, 1452603, 4152603, 1542603, 5142603, 4512603, 5412603, 2451603, 4251603, 2541603, 5241603, 4521603, 5421603, 1246503, 2146503, 1426503, 4126503, 2416503, 4216503, 1264503, 2164503, 1624503, 6124503, 2614503, 6214503, 1462503, 4162503, 1642503, 6142503, 4612503, 6412503, 2461503, 4261503, 2641503, 6241503, 4621503, 6421503, 1256403, 2156403, 1526403, 5126403, 2516403, 5216403, 1265403, 2165403, 1625403, 6125403, 2615403, 6215403, 1562403, 5162403, 1652403, 6152403, 5612403, 6512403, 2561403, 5261403, 2651403, 6251403, 5621403, 6521403, 1456203, 4156203, 1546203, 5146203, 4516203, 5416203, 1465203, 4165203, 1645203, 6145203, 4615203, 6415203, 1564203, 5164203, 1654203, 6154203, 5614203, 6514203, 4561203, 5461203, 4651203, 6451203, 5641203, 6541203, 2456103, 4256103, 2546103, 5246103, 4526103, 5426103, 2465103, 4265103, 2645103, 6245103, 4625103, 6425103, 2564103, 5264103, 2654103, 6254103, 5624103, 6524103, 4562103, 5462103, 4652103, 6452103, 5642103, 6542103, 134562, 1034562, 314562, 3014562, 1304562, 3104562, 143562, 1043562, 413562, 4013562, 1403562, 4103562, 341562, 3041562, 431562, 4031562, 3401562, 4301562, 1340562, 3140562, 1430562, 4130562, 3410562, 4310562, 135462, 1035462, 315462, 3015462, 1305462, 3105462, 153462, 1053462, 513462, 5013462, 1503462, 5103462, 351462, 3051462, 531462, 5031462, 3501462, 5301462, 1350462, 3150462, 1530462, 5130462, 3510462, 5310462, 145362, 1045362, 415362, 4015362, 1405362, 4105362, 154362, 1054362, 514362, 5014362, 1504362, 5104362, 451362, 4051362, 541362, 5041362, 4501362, 5401362, 1450362, 4150362, 1540362, 5140362, 4510362, 5410362, 345162, 3045162, 435162, 4035162, 3405162, 4305162, 354162, 3054162, 534162, 5034162, 3504162, 5304162, 453162, 4053162, 543162, 5043162, 4503162, 5403162, 3450162, 4350162, 3540162, 5340162, 4530162, 5430162, 1345062, 3145062, 1435062, 4135062, 3415062, 4315062, 1354062, 3154062, 1534062, 5134062, 3514062, 5314062, 1453062, 4153062, 1543062, 5143062, 4513062, 5413062, 3451062, 4351062, 3541062, 5341062, 4531062, 5431062, 134652, 1034652, 314652, 3014652, 1304652, 3104652, 143652, 1043652, 413652, 4013652, 1403652, 4103652, 341652, 3041652, 431652, 4031652, 3401652, 4301652, 1340652, 3140652, 1430652, 4130652, 3410652, 4310652, 136452, 1036452, 316452, 3016452, 1306452, 3106452, 163452, 1063452, 613452, 6013452, 1603452, 6103452, 361452, 3061452, 631452, 6031452, 3601452, 6301452, 1360452, 3160452, 1630452, 6130452, 3610452, 6310452, 146352, 1046352, 416352, 4016352, 1406352, 4106352, 164352, 1064352, 614352, 6014352, 1604352, 6104352, 461352, 4061352, 641352, 6041352, 4601352, 6401352, 1460352, 4160352, 1640352, 6140352, 4610352, 6410352, 346152, 3046152, 436152, 4036152, 3406152, 4306152, 364152, 3064152, 634152, 6034152, 3604152, 6304152, 463152, 4063152, 643152, 6043152, 4603152, 6403152, 3460152, 4360152, 3640152, 6340152, 4630152, 6430152, 1346052, 3146052, 1436052, 4136052, 3416052, 4316052, 1364052, 3164052, 1634052, 6134052, 3614052, 6314052, 1463052, 4163052, 1643052, 6143052, 4613052, 6413052, 3461052, 4361052, 3641052, 6341052, 4631052, 6431052, 135642, 1035642, 315642, 3015642, 1305642, 3105642, 153642, 1053642, 513642, 5013642, 1503642, 5103642, 351642, 3051642, 531642, 5031642, 3501642, 5301642, 1350642, 3150642, 1530642, 5130642, 3510642, 5310642, 136542, 1036542, 316542, 3016542, 1306542, 3106542, 163542, 1063542, 613542, 6013542, 1603542, 6103542, 361542, 3061542, 631542, 6031542, 3601542, 6301542, 1360542, 3160542, 1630542, 6130542, 3610542, 6310542, 156342, 1056342, 516342, 5016342, 1506342, 5106342, 165342, 1065342, 615342, 6015342, 1605342, 6105342, 561342, 5061342, 651342, 6051342, 5601342, 6501342, 1560342, 5160342, 1650342, 6150342, 5610342, 6510342, 356142, 3056142, 536142, 5036142, 3506142, 5306142, 365142, 3065142, 635142, 6035142, 3605142, 6305142, 563142, 5063142, 653142, 6053142, 5603142, 6503142, 3560142, 5360142, 3650142, 6350142, 5630142, 6530142, 1356042, 3156042, 1536042, 5136042, 3516042, 5316042, 1365042, 3165042, 1635042, 6135042, 3615042, 6315042, 1563042, 5163042, 1653042, 6153042, 5613042, 6513042, 3561042, 5361042, 3651042, 6351042, 5631042, 6531042, 145632, 1045632, 415632, 4015632, 1405632, 4105632, 154632, 1054632, 514632, 5014632, 1504632, 5104632, 451632, 4051632, 541632, 5041632, 4501632, 5401632, 1450632, 4150632, 1540632, 5140632, 4510632, 5410632, 146532, 1046532, 416532, 4016532, 1406532, 4106532, 164532, 1064532, 614532, 6014532, 1604532, 6104532, 461532, 4061532, 641532, 6041532, 4601532, 6401532, 1460532, 4160532, 1640532, 6140532, 4610532, 6410532, 156432, 1056432, 516432, 5016432, 1506432, 5106432, 165432, 1065432, 615432, 6015432, 1605432, 6105432, 561432, 5061432, 651432, 6051432, 5601432, 6501432, 1560432, 5160432, 1650432, 6150432, 5610432, 6510432, 456132, 4056132, 546132, 5046132, 4506132, 5406132, 465132, 4065132, 645132, 6045132, 4605132, 6405132, 564132, 5064132, 654132, 6054132, 5604132, 6504132, 4560132, 5460132, 4650132, 6450132, 5640132, 6540132, 1456032, 4156032, 1546032, 5146032, 4516032, 5416032, 1465032, 4165032, 1645032, 6145032, 4615032, 6415032, 1564032, 5164032, 1654032, 6154032, 5614032, 6514032, 4561032, 5461032, 4651032, 6451032, 5641032, 6541032, 345612, 3045612, 435612, 4035612, 3405612, 4305612, 354612, 3054612, 534612, 5034612, 3504612, 5304612, 453612, 4053612, 543612, 5043612, 4503612, 5403612, 3450612, 4350612, 3540612, 5340612, 4530612, 5430612, 346512, 3046512, 436512, 4036512, 3406512, 4306512, 364512, 3064512, 634512, 6034512, 3604512, 6304512, 463512, 4063512, 643512, 6043512, 4603512, 6403512, 3460512, 4360512, 3640512, 6340512, 4630512, 6430512, 356412, 3056412, 536412, 5036412, 3506412, 5306412, 365412, 3065412, 635412, 6035412, 3605412, 6305412, 563412, 5063412, 653412, 6053412, 5603412, 6503412, 3560412, 5360412, 3650412, 6350412, 5630412, 6530412, 456312, 4056312, 546312, 5046312, 4506312, 5406312, 465312, 4065312, 645312, 6045312, 4605312, 6405312, 564312, 5064312, 654312, 6054312, 5604312, 6504312, 4560312, 5460312, 4650312, 6450312, 5640312, 6540312, 3456012, 4356012, 3546012, 5346012, 4536012, 5436012, 3465012, 4365012, 3645012, 6345012, 4635012, 6435012, 3564012, 5364012, 3654012, 6354012, 5634012, 6534012, 4563012, 5463012, 4653012, 6453012, 5643012, 6543012, 1345602, 3145602, 1435602, 4135602, 3415602, 4315602, 1354602, 3154602, 1534602, 5134602, 3514602, 5314602, 1453602, 4153602, 1543602, 5143602, 4513602, 5413602, 3451602, 4351602, 3541602, 5341602, 4531602, 5431602, 1346502, 3146502, 1436502, 4136502, 3416502, 4316502, 1364502, 3164502, 1634502, 6134502, 3614502, 6314502, 1463502, 4163502, 1643502, 6143502, 4613502, 6413502, 3461502, 4361502, 3641502, 6341502, 4631502, 6431502, 1356402, 3156402, 1536402, 5136402, 3516402, 5316402, 1365402, 3165402, 1635402, 6135402, 3615402, 6315402, 1563402, 5163402, 1653402, 6153402, 5613402, 6513402, 3561402, 5361402, 3651402, 6351402, 5631402, 6531402, 1456302, 4156302, 1546302, 5146302, 4516302, 5416302, 1465302, 4165302, 1645302, 6145302, 4615302, 6415302, 1564302, 5164302, 1654302, 6154302, 5614302, 6514302, 4561302, 5461302, 4651302, 6451302, 5641302, 6541302, 3456102, 4356102, 3546102, 5346102, 4536102, 5436102, 3465102, 4365102, 3645102, 6345102, 4635102, 6435102, 3564102, 5364102, 3654102, 6354102, 5634102, 6534102, 4563102, 5463102, 4653102, 6453102, 5643102, 6543102, 234561, 2034561, 324561, 3024561, 2304561, 3204561, 243561, 2043561, 423561, 4023561, 2403561, 4203561, 342561, 3042561, 432561, 4032561, 3402561, 4302561, 2340561, 3240561, 2430561, 4230561, 3420561, 4320561, 235461, 2035461, 325461, 3025461, 2305461, 3205461, 253461, 2053461, 523461, 5023461, 2503461, 5203461, 352461, 3052461, 532461, 5032461, 3502461, 5302461, 2350461, 3250461, 2530461, 5230461, 3520461, 5320461, 245361, 2045361, 425361, 4025361, 2405361, 4205361, 254361, 2054361, 524361, 5024361, 2504361, 5204361, 452361, 4052361, 542361, 5042361, 4502361, 5402361, 2450361, 4250361, 2540361, 5240361, 4520361, 5420361, 345261, 3045261, 435261, 4035261, 3405261, 4305261, 354261, 3054261, 534261, 5034261, 3504261, 5304261, 453261, 4053261, 543261, 5043261, 4503261, 5403261, 3450261, 4350261, 3540261, 5340261, 4530261, 5430261, 2345061, 3245061, 2435061, 4235061, 3425061, 4325061, 2354061, 3254061, 2534061, 5234061, 3524061, 5324061, 2453061, 4253061, 2543061, 5243061, 4523061, 5423061, 3452061, 4352061, 3542061, 5342061, 4532061, 5432061, 234651, 2034651, 324651, 3024651, 2304651, 3204651, 243651, 2043651, 423651, 4023651, 2403651, 4203651, 342651, 3042651, 432651, 4032651, 3402651, 4302651, 2340651, 3240651, 2430651, 4230651, 3420651, 4320651, 236451, 2036451, 326451, 3026451, 2306451, 3206451, 263451, 2063451, 623451, 6023451, 2603451, 6203451, 362451, 3062451, 632451, 6032451, 3602451, 6302451, 2360451, 3260451, 2630451, 6230451, 3620451, 6320451, 246351, 2046351, 426351, 4026351, 2406351, 4206351, 264351, 2064351, 624351, 6024351, 2604351, 6204351, 462351, 4062351, 642351, 6042351, 4602351, 6402351, 2460351, 4260351, 2640351, 6240351, 4620351, 6420351, 346251, 3046251, 436251, 4036251, 3406251, 4306251, 364251, 3064251, 634251, 6034251, 3604251, 6304251, 463251, 4063251, 643251, 6043251, 4603251, 6403251, 3460251, 4360251, 3640251, 6340251, 4630251, 6430251, 2346051, 3246051, 2436051, 4236051, 3426051, 4326051, 2364051, 3264051, 2634051, 6234051, 3624051, 6324051, 2463051, 4263051, 2643051, 6243051, 4623051, 6423051, 3462051, 4362051, 3642051, 6342051, 4632051, 6432051, 235641, 2035641, 325641, 3025641, 2305641, 3205641, 253641, 2053641, 523641, 5023641, 2503641, 5203641, 352641, 3052641, 532641, 5032641, 3502641, 5302641, 2350641, 3250641, 2530641, 5230641, 3520641, 5320641, 236541, 2036541, 326541, 3026541, 2306541, 3206541, 263541, 2063541, 623541, 6023541, 2603541, 6203541, 362541, 3062541, 632541, 6032541, 3602541, 6302541, 2360541, 3260541, 2630541, 6230541, 3620541, 6320541, 256341, 2056341, 526341, 5026341, 2506341, 5206341, 265341, 2065341, 625341, 6025341, 2605341, 6205341, 562341, 5062341, 652341, 6052341, 5602341, 6502341, 2560341, 5260341, 2650341, 6250341, 5620341, 6520341, 356241, 3056241, 536241, 5036241, 3506241, 5306241, 365241, 3065241, 635241, 6035241, 3605241, 6305241, 563241, 5063241, 653241, 6053241, 5603241, 6503241, 3560241, 5360241, 3650241, 6350241, 5630241, 6530241, 2356041, 3256041, 2536041, 5236041, 3526041, 5326041, 2365041, 3265041, 2635041, 6235041, 3625041, 6325041, 2563041, 5263041, 2653041, 6253041, 5623041, 6523041, 3562041, 5362041, 3652041, 6352041, 5632041, 6532041, 245631, 2045631, 425631, 4025631, 2405631, 4205631, 254631, 2054631, 524631, 5024631, 2504631, 5204631, 452631, 4052631, 542631, 5042631, 4502631, 5402631, 2450631, 4250631, 2540631, 5240631, 4520631, 5420631, 246531, 2046531, 426531, 4026531, 2406531, 4206531, 264531, 2064531, 624531, 6024531, 2604531, 6204531, 462531, 4062531, 642531, 6042531, 4602531, 6402531, 2460531, 4260531, 2640531, 6240531, 4620531, 6420531, 256431, 2056431, 526431, 5026431, 2506431, 5206431, 265431, 2065431, 625431, 6025431, 2605431, 6205431, 562431, 5062431, 652431, 6052431, 5602431, 6502431, 2560431, 5260431, 2650431, 6250431, 5620431, 6520431, 456231, 4056231, 546231, 5046231, 4506231, 5406231, 465231, 4065231, 645231, 6045231, 4605231, 6405231, 564231, 5064231, 654231, 6054231, 5604231, 6504231, 4560231, 5460231, 4650231, 6450231, 5640231, 6540231, 2456031, 4256031, 2546031, 5246031, 4526031, 5426031, 2465031, 4265031, 2645031, 6245031, 4625031, 6425031, 2564031, 5264031, 2654031, 6254031, 5624031, 6524031, 4562031, 5462031, 4652031, 6452031, 5642031, 6542031, 345621, 3045621, 435621, 4035621, 3405621, 4305621, 354621, 3054621, 534621, 5034621, 3504621, 5304621, 453621, 4053621, 543621, 5043621, 4503621, 5403621, 3450621, 4350621, 3540621, 5340621, 4530621, 5430621, 346521, 3046521, 436521, 4036521, 3406521, 4306521, 364521, 3064521, 634521, 6034521, 3604521, 6304521, 463521, 4063521, 643521, 6043521, 4603521, 6403521, 3460521, 4360521, 3640521, 6340521, 4630521, 6430521, 356421, 3056421, 536421, 5036421, 3506421, 5306421, 365421, 3065421, 635421, 6035421, 3605421, 6305421, 563421, 5063421, 653421, 6053421, 5603421, 6503421, 3560421, 5360421, 3650421, 6350421, 5630421, 6530421, 456321, 4056321, 546321, 5046321, 4506321, 5406321, 465321, 4065321, 645321, 6045321, 4605321, 6405321, 564321, 5064321, 654321, 6054321, 5604321, 6504321, 4560321, 5460321, 4650321, 6450321, 5640321, 6540321, 3456021, 4356021, 3546021, 5346021, 4536021, 5436021, 3465021, 4365021, 3645021, 6345021, 4635021, 6435021, 3564021, 5364021, 3654021, 6354021, 5634021, 6534021, 4563021, 5463021, 4653021, 6453021, 5643021, 6543021, 2345601, 3245601, 2435601, 4235601, 3425601, 4325601, 2354601, 3254601, 2534601, 5234601, 3524601, 5324601, 2453601, 4253601, 2543601, 5243601, 4523601, 5423601, 3452601, 4352601, 3542601, 5342601, 4532601, 5432601, 2346501, 3246501, 2436501, 4236501, 3426501, 4326501, 2364501, 3264501, 2634501, 6234501, 3624501, 6324501, 2463501, 4263501, 2643501, 6243501, 4623501, 6423501, 3462501, 4362501, 3642501, 6342501, 4632501, 6432501, 2356401, 3256401, 2536401, 5236401, 3526401, 5326401, 2365401, 3265401, 2635401, 6235401, 3625401, 6325401, 2563401, 5263401, 2653401, 6253401, 5623401, 6523401, 3562401, 5362401, 3652401, 6352401, 5632401, 6532401, 2456301, 4256301, 2546301, 5246301, 4526301, 5426301, 2465301, 4265301, 2645301, 6245301, 4625301, 6425301, 2564301, 5264301, 2654301, 6254301, 5624301, 6524301, 4562301, 5462301, 4652301, 6452301, 5642301, 6542301, 3456201, 4356201, 3546201, 5346201, 4536201, 5436201, 3465201, 4365201, 3645201, 6345201, 4635201, 6435201, 3564201, 5364201, 3654201, 6354201, 5634201, 6534201, 4563201, 5463201, 4653201, 6453201, 5643201, 6543201, 1234560, 2134560, 1324560, 3124560, 2314560, 3214560, 1243560, 2143560, 1423560, 4123560, 2413560, 4213560, 1342560, 3142560, 1432560, 4132560, 3412560, 4312560, 2341560, 3241560, 2431560, 4231560, 3421560, 4321560, 1235460, 2135460, 1325460, 3125460, 2315460, 3215460, 1253460, 2153460, 1523460, 5123460, 2513460, 5213460, 1352460, 3152460, 1532460, 5132460, 3512460, 5312460, 2351460, 3251460, 2531460, 5231460, 3521460, 5321460, 1245360, 2145360, 1425360, 4125360, 2415360, 4215360, 1254360, 2154360, 1524360, 5124360, 2514360, 5214360, 1452360, 4152360, 1542360, 5142360, 4512360, 5412360, 2451360, 4251360, 2541360, 5241360, 4521360, 5421360, 1345260, 3145260, 1435260, 4135260, 3415260, 4315260, 1354260, 3154260, 1534260, 5134260, 3514260, 5314260, 1453260, 4153260, 1543260, 5143260, 4513260, 5413260, 3451260, 4351260, 3541260, 5341260, 4531260, 5431260, 2345160, 3245160, 2435160, 4235160, 3425160, 4325160, 2354160, 3254160, 2534160, 5234160, 3524160, 5324160, 2453160, 4253160, 2543160, 5243160, 4523160, 5423160, 3452160, 4352160, 3542160, 5342160, 4532160, 5432160, 1234650, 2134650, 1324650, 3124650, 2314650, 3214650, 1243650, 2143650, 1423650, 4123650, 2413650, 4213650, 1342650, 3142650, 1432650, 4132650, 3412650, 4312650, 2341650, 3241650, 2431650, 4231650, 3421650, 4321650, 1236450, 2136450, 1326450, 3126450, 2316450, 3216450, 1263450, 2163450, 1623450, 6123450, 2613450, 6213450, 1362450, 3162450, 1632450, 6132450, 3612450, 6312450, 2361450, 3261450, 2631450, 6231450, 3621450, 6321450, 1246350, 2146350, 1426350, 4126350, 2416350, 4216350, 1264350, 2164350, 1624350, 6124350, 2614350, 6214350, 1462350, 4162350, 1642350, 6142350, 4612350, 6412350, 2461350, 4261350, 2641350, 6241350, 4621350, 6421350, 1346250, 3146250, 1436250, 4136250, 3416250, 4316250, 1364250, 3164250, 1634250, 6134250, 3614250, 6314250, 1463250, 4163250, 1643250, 6143250, 4613250, 6413250, 3461250, 4361250, 3641250, 6341250, 4631250, 6431250, 2346150, 3246150, 2436150, 4236150, 3426150, 4326150, 2364150, 3264150, 2634150, 6234150, 3624150, 6324150, 2463150, 4263150, 2643150, 6243150, 4623150, 6423150, 3462150, 4362150, 3642150, 6342150, 4632150, 6432150, 1235640, 2135640, 1325640, 3125640, 2315640, 3215640, 1253640, 2153640, 1523640, 5123640, 2513640, 5213640, 1352640, 3152640, 1532640, 5132640, 3512640, 5312640, 2351640, 3251640, 2531640, 5231640, 3521640, 5321640, 1236540, 2136540, 1326540, 3126540, 2316540, 3216540, 1263540, 2163540, 1623540, 6123540, 2613540, 6213540, 1362540, 3162540, 1632540, 6132540, 3612540, 6312540, 2361540, 3261540, 2631540, 6231540, 3621540, 6321540, 1256340, 2156340, 1526340, 5126340, 2516340, 5216340, 1265340, 2165340, 1625340, 6125340, 2615340, 6215340, 1562340, 5162340, 1652340, 6152340, 5612340, 6512340, 2561340, 5261340, 2651340, 6251340, 5621340, 6521340, 1356240, 3156240, 1536240, 5136240, 3516240, 5316240, 1365240, 3165240, 1635240, 6135240, 3615240, 6315240, 1563240, 5163240, 1653240, 6153240, 5613240, 6513240, 3561240, 5361240, 3651240, 6351240, 5631240, 6531240, 2356140, 3256140, 2536140, 5236140, 3526140, 5326140, 2365140, 3265140, 2635140, 6235140, 3625140, 6325140, 2563140, 5263140, 2653140, 6253140, 5623140, 6523140, 3562140, 5362140, 3652140, 6352140, 5632140, 6532140, 1245630, 2145630, 1425630, 4125630, 2415630, 4215630, 1254630, 2154630, 1524630, 5124630, 2514630, 5214630, 1452630, 4152630, 1542630, 5142630, 4512630, 5412630, 2451630, 4251630, 2541630, 5241630, 4521630, 5421630, 1246530, 2146530, 1426530, 4126530, 2416530, 4216530, 1264530, 2164530, 1624530, 6124530, 2614530, 6214530, 1462530, 4162530, 1642530, 6142530, 4612530, 6412530, 2461530, 4261530, 2641530, 6241530, 4621530, 6421530, 1256430, 2156430, 1526430, 5126430, 2516430, 5216430, 1265430, 2165430, 1625430, 6125430, 2615430, 6215430, 1562430, 5162430, 1652430, 6152430, 5612430, 6512430, 2561430, 5261430, 2651430, 6251430, 5621430, 6521430, 1456230, 4156230, 1546230, 5146230, 4516230, 5416230, 1465230, 4165230, 1645230, 6145230, 4615230, 6415230, 1564230, 5164230, 1654230, 6154230, 5614230, 6514230, 4561230, 5461230, 4651230, 6451230, 5641230, 6541230, 2456130, 4256130, 2546130, 5246130, 4526130, 5426130, 2465130, 4265130, 2645130, 6245130, 4625130, 6425130, 2564130, 5264130, 2654130, 6254130, 5624130, 6524130, 4562130, 5462130, 4652130, 6452130, 5642130, 6542130, 1345620, 3145620, 1435620, 4135620, 3415620, 4315620, 1354620, 3154620, 1534620, 5134620, 3514620, 5314620, 1453620, 4153620, 1543620, 5143620, 4513620, 5413620, 3451620, 4351620, 3541620, 5341620, 4531620, 5431620, 1346520, 3146520, 1436520, 4136520, 3416520, 4316520, 1364520, 3164520, 1634520, 6134520, 3614520, 6314520, 1463520, 4163520, 1643520, 6143520, 4613520, 6413520, 3461520, 4361520, 3641520, 6341520, 4631520, 6431520, 1356420, 3156420, 1536420, 5136420, 3516420, 5316420, 1365420, 3165420, 1635420, 6135420, 3615420, 6315420, 1563420, 5163420, 1653420, 6153420, 5613420, 6513420, 3561420, 5361420, 3651420, 6351420, 5631420, 6531420, 1456320, 4156320, 1546320, 5146320, 4516320, 5416320, 1465320, 4165320, 1645320, 6145320, 4615320, 6415320, 1564320, 5164320, 1654320, 6154320, 5614320, 6514320, 4561320, 5461320, 4651320, 6451320, 5641320, 6541320, 3456120, 4356120, 3546120, 5346120, 4536120, 5436120, 3465120, 4365120, 3645120, 6345120, 4635120, 6435120, 3564120, 5364120, 3654120, 6354120, 5634120, 6534120, 4563120, 5463120, 4653120, 6453120, 5643120, 6543120, 2345610, 3245610, 2435610, 4235610, 3425610, 4325610, 2354610, 3254610, 2534610, 5234610, 3524610, 5324610, 2453610, 4253610, 2543610, 5243610, 4523610, 5423610, 3452610, 4352610, 3542610, 5342610, 4532610, 5432610, 2346510, 3246510, 2436510, 4236510, 3426510, 4326510, 2364510, 3264510, 2634510, 6234510, 3624510, 6324510, 2463510, 4263510, 2643510, 6243510, 4623510, 6423510, 3462510, 4362510, 3642510, 6342510, 4632510, 6432510, 2356410, 3256410, 2536410, 5236410, 3526410, 5326410, 2365410, 3265410, 2635410, 6235410, 3625410, 6325410, 2563410, 5263410, 2653410, 6253410, 5623410, 6523410, 3562410, 5362410, 3652410, 6352410, 5632410, 6532410, 2456310, 4256310, 2546310, 5246310, 4526310, 5426310, 2465310, 4265310, 2645310, 6245310, 4625310, 6425310, 2564310, 5264310, 2654310, 6254310, 5624310, 6524310, 4562310, 5462310, 4652310, 6452310, 5642310, 6542310, 3456210, 4356210, 3546210, 5346210, 4536210, 5436210, 3465210, 4365210, 3645210, 6345210, 4635210, 6435210, 3564210, 5364210, 3654210, 6354210, 5634210, 6534210, 4563210, 5463210, 4653210, 6453210, 5643210, 6543210 };
646 Объявляет — std::map<uint64_t, int> expected;
647 Цикл — for (std::size_t i = 0; i < 5040; i++)
648   Записывает в expected[pre_expected[i]] значение 0
650 Вызывает VERIFY(isDynGroup(group))
651 Вызывает VERIFY_IS_EQUAL(group.size(), 5040u)
652 Вызывает VERIFY_IS_EQUAL(group.globalFlags(), 0)
653 Вызывает group.apply<checkIdx, int>(identity7, 0, found, expected)
654 Вызывает VERIFY_IS_EQUAL(found.size(), 5040u)
```

<a id="sym-1807042"></a>

## test_tensor_epsilon

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 658 · function

```
void test_tensor_epsilon()
```

AST · строки 658–673

```
660 Объявляет — SGroup<AntiSymmetry<0,1>, AntiSymmetry<1,2>> sym;
661 Объявляет — Tensor<int, 3> epsilon(3,3,3);
663 Вызывает epsilon.setZero()
664 Записывает в sym(epsilon, 0, 1, 2) значение 1
666 Цикл — for (int i = 0; i < 3; i++)
667   Цикл — for (int j = 0; j < 3; j++)
668     Цикл — for (int k = 0; k < 3; k++)
669       Вызывает VERIFY_IS_EQUAL((epsilon(i,j,k)), (- (j - i) * (k - j) * (i - k) / 2) )
```

<a id="sym-1807043"></a>

## test_tensor_sym

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 675 · function

```
void test_tensor_sym()
```

AST · строки 675–702

```
677 Объявляет — SGroup<Symmetry<0,1>, Symmetry<2,3>> sym;
678 Объявляет — Tensor<int, 4> t(10,10,10,10);
680 Вызывает t.setZero()
682 Цикл — for (int l = 0; l < 10; l++)
683   Цикл — for (int k = l; k < 10; k++)
684     Цикл — for (int j = 0; j < 10; j++)
685       Цикл — for (int i = j; i < 10; i++)
686         Записывает в sym(t, i, j, k, l) значение (i + j) * (k + l)
692 Цикл — for (int l = 0; l < 10; l++)
693   Цикл — for (int k = 0; k < 10; k++)
694     Цикл — for (int j = 0; j < 10; j++)
695       Цикл — for (int i = 0; i < 10; i++)
696         Вызывает VERIFY_IS_EQUAL((t(i, j, k, l)), ((i + j) * (k + l)))
```

<a id="sym-1807044"></a>

## test_tensor_asym

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 704 · function

```
void test_tensor_asym()
```

AST · строки 704–739

```
706 Объявляет — SGroup<AntiSymmetry<0,1>, AntiSymmetry<2,3>> sym;
707 Объявляет — Tensor<int, 4> t(10,10,10,10);
709 Вызывает t.setZero()
711 Цикл — for (int l = 0; l < 10; l++)
712   Цикл — for (int k = l + 1; k < 10; k++)
713     Цикл — for (int j = 0; j < 10; j++)
714       Цикл — for (int i = j + 1; i < 10; i++)
715         Записывает в sym(t, i, j, k, l) значение ((i * j) + (k * l))
721 Цикл — for (int l = 0; l < 10; l++)
722   Цикл — for (int k = 0; k < 10; k++)
723     Цикл — for (int j = 0; j < 10; j++)
724       Цикл — for (int i = 0; i < 10; i++)
725         Если (i < j && k < l)
726           Вызывает VERIFY_IS_EQUAL((t(i, j, k, l)), (((i * j) + (k * l))))
727         Иначе
727           Если (i > j && k > l)
728             Вызывает VERIFY_IS_EQUAL((t(i, j, k, l)), (((i * j) + (k * l))))
729           Иначе
729             Если (i < j && k > l)
730               Вызывает VERIFY_IS_EQUAL((t(i, j, k, l)), (- ((i * j) + (k * l))))
731             Иначе
731               Если (i > j && k < l)
732                 Вызывает VERIFY_IS_EQUAL((t(i, j, k, l)), (- ((i * j) + (k * l))))
733               Иначе
734                 Вызывает VERIFY_IS_EQUAL((t(i, j, k, l)), 0)
```

<a id="sym-1807045"></a>

## test_tensor_dynsym

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 741 · function

```
void test_tensor_dynsym()
```

AST · строки 741–769

```
743 Объявляет — DynamicSGroup sym;
744 Вызывает sym.addSymmetry(0,1)
745 Вызывает sym.addSymmetry(2,3)
746 Объявляет — Tensor<int, 4> t(10,10,10,10);
748 Вызывает t.setZero()
750 Цикл — for (int l = 0; l < 10; l++)
751   Цикл — for (int k = l; k < 10; k++)
752     Цикл — for (int j = 0; j < 10; j++)
753       Цикл — for (int i = j; i < 10; i++)
754         Записывает в sym(t, i, j, k, l) значение (i + j) * (k + l)
760 Цикл — for (int l = 0; l < 10; l++)
761   Цикл — for (int k = 0; k < 10; k++)
762     Цикл — for (int j = 0; j < 10; j++)
763       Цикл — for (int i = 0; i < 10; i++)
764         Вызывает VERIFY_IS_EQUAL((t(i, j, k, l)), ((i + j) * (k + l)))
```

<a id="sym-1807046"></a>

## test_tensor_randacc

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 771 · function

```
void test_tensor_randacc()
```

AST · строки 771–802

```
773 Объявляет — SGroup<Symmetry<0,1>, Symmetry<2,3>> sym;
774 Объявляет — Tensor<int, 4> t(10,10,10,10);
776 Вызывает t.setZero()
780 Цикл — for (int n = 0; n < 1000000; n++)
781   Объявляет — int i = rand() % 10;
782   Объявляет — int j = rand() % 10;
783   Объявляет — int k = rand() % 10;
784   Объявляет — int l = rand() % 10;
786   Если (i < j)
787     Вызывает std::swap(i, j)
788   Если (k < l)
789     Вызывает std::swap(k, l)
790   Записывает в sym(t, i, j, k, l) значение (i + j) * (k + l)
793 Цикл — for (int l = 0; l < 10; l++)
794   Цикл — for (int k = 0; k < 10; k++)
795     Цикл — for (int j = 0; j < 10; j++)
796       Цикл — for (int i = 0; i < 10; i++)
797         Вызывает VERIFY_IS_EQUAL((t(i, j, k, l)), ((i + j) * (k + l)))
```

<a id="sym-1807047"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_symmetry.cpp, строка 804 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_symmetry)
```

AST · строки 804–814

```
806 Вызывает CALL_SUBTEST(test_symgroups_static())
807 Вызывает CALL_SUBTEST(test_symgroups_dynamic())
808 Вызывает CALL_SUBTEST(test_symgroups_selection())
809 Вызывает CALL_SUBTEST(test_tensor_epsilon())
810 Вызывает CALL_SUBTEST(test_tensor_sym())
811 Вызывает CALL_SUBTEST(test_tensor_asym())
812 Вызывает CALL_SUBTEST(test_tensor_dynsym())
813 Вызывает CALL_SUBTEST(test_tensor_randacc())
```

<a id="sym-1807048"></a>

## Counter::Counter

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 17 · prototype

```
Counter::Counter()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1807049"></a>

## Counter::inc

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 19 · function

```
void Counter::inc()
```

AST · строки 19–23

```
21 Вызывает VERIFY_IS_EQUAL(std::this_thread::get_id(), created_by)
22 Операция — counter_value++
```

<a id="sym-1807050"></a>

## Counter::value

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 24 · function

```
int Counter::value()
```

AST · строки 24–24

```
24 Возвращает counter_value
```

<a id="sym-1807051"></a>

## InitCounter::operator ()

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 31 · function

```
void InitCounter::operator ()(Counter & counter)
```

AST · строки 31–33

```
32 Записывает в counter.created_by значение std::this_thread::get_id()
```

<a id="sym-1807052"></a>

## test_simple_thread_local

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 36 · function

```
void test_simple_thread_local()
```

AST · строки 36–58

```
37 Объявляет — int num_threads = internal::random<int>(4, 32);
38 Объявляет — Eigen::ThreadPool thread_pool(num_threads);
39 Объявляет — Eigen::ThreadLocal<Counter, InitCounter> counter(num_threads, InitCounter());
41 Объявляет — int num_tasks = 3 * num_threads;
42 Объявляет — Eigen::Barrier barrier(num_tasks);
44 Цикл — for (int i = 0; i < num_tasks; ++i)
45   Вызывает thread_pool.Schedule([&counter, &barrier]() { Counter& local = counter.local(); local.inc(); std::this_thread::sleep_for(std::chrono::milliseconds(100)); barrier.Notify(); })
54 Вызывает barrier.Wait()
56 Вызывает counter.ForEach( [](std::thread::id, Counter& cnt) { VERIFY_IS_EQUAL(cnt.value(), 3); })
```

<a id="sym-1807053"></a>

## test_simple_thread_local::__anonc5c5823e0102

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 45 · function

```
test_simple_thread_local::__anonc5c5823e0102()
```

Лямбда AST · строки 45–51

```
45 Захват лямбды — [&counter, &barrier]
46 Объявляет — Counter& local = counter.local();
47 Вызывает local.inc()
49 Вызывает std::this_thread::sleep_for(std::chrono::milliseconds(100))
50 Вызывает barrier.Notify()
```

<a id="sym-1807054"></a>

## test_simple_thread_local::__anonc5c5823e0202

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 57 · function

```
test_simple_thread_local::__anonc5c5823e0202(std::thread::id, Counter& cnt)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Вызывает VERIFY_IS_EQUAL(cnt.value(), 3)
```

<a id="sym-1807055"></a>

## test_zero_sized_thread_local

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 60 · function

```
void test_zero_sized_thread_local()
```

AST · строки 60–73

```
61 Объявляет — Eigen::ThreadLocal<Counter, InitCounter> counter(0, InitCounter());
63 Объявляет — Counter& local = counter.local();
64 Вызывает local.inc()
66 Объявляет — int total = 0;
67 Вызывает counter.ForEach([&total](std::thread::id, Counter& cnt) { total += cnt.value(); VERIFY_IS_EQUAL(cnt.value(), 1); })
72 Вызывает VERIFY_IS_EQUAL(total, 1)
```

<a id="sym-1807056"></a>

## test_zero_sized_thread_local::__anonc5c5823e0302

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 67 · function

```
test_zero_sized_thread_local::__anonc5c5823e0302(std::thread::id, Counter& cnt)
```

Лямбда AST · строки 67–70

```
67 Захват лямбды — [&total]
68 Обновляет total операцией += с cnt.value()
69 Вызывает VERIFY_IS_EQUAL(cnt.value(), 1)
```

<a id="sym-1807057"></a>

## test_large_number_of_tasks_no_spill

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 76 · function

```
void test_large_number_of_tasks_no_spill()
```

AST · строки 76–107

```
77 Объявляет — int num_threads = internal::random<int>(4, 32);
78 Объявляет — Eigen::ThreadPool thread_pool(num_threads);
79 Объявляет — Eigen::ThreadLocal<Counter, InitCounter> counter(num_threads, InitCounter());
81 Объявляет — int num_tasks = 10000;
82 Объявляет — Eigen::Barrier barrier(num_tasks);
84 Цикл — for (int i = 0; i < num_tasks; ++i)
85   Вызывает thread_pool.Schedule([&counter, &barrier]() { Counter& local = counter.local(); local.inc(); barrier.Notify(); })
92 Вызывает barrier.Wait()
94 Объявляет — int total = 0;
95 Объявляет — std::unordered_set<std::thread::id> unique_threads;
97 Вызывает counter.ForEach([&](std::thread::id id, Counter& cnt) { total += cnt.value(); unique_threads.insert(id); })
102 Вызывает VERIFY_IS_EQUAL(total, num_tasks)
105 Вызывает VERIFY_IS_EQUAL( unique_threads.size() <= (static_cast<size_t>(num_threads + 1)), true)
```

<a id="sym-1807058"></a>

## test_large_number_of_tasks_no_spill::__anonc5c5823e0402

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 85 · function

```
test_large_number_of_tasks_no_spill::__anonc5c5823e0402()
```

Лямбда AST · строки 85–89

```
85 Захват лямбды — [&counter, &barrier]
86 Объявляет — Counter& local = counter.local();
87 Вызывает local.inc()
88 Вызывает barrier.Notify()
```

<a id="sym-1807059"></a>

## test_large_number_of_tasks_no_spill::__anonc5c5823e0502

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 97 · function

```
test_large_number_of_tasks_no_spill::__anonc5c5823e0502(std::thread::id id, Counter& cnt)
```

Лямбда AST · строки 97–100

```
97 Захват лямбды — [&]
98 Обновляет total операцией += с cnt.value()
99 Вызывает unique_threads.insert(id)
```

<a id="sym-1807060"></a>

## test_large_number_of_tasks_with_spill

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 111 · function

```
void test_large_number_of_tasks_with_spill()
```

AST · строки 111–142

```
112 Объявляет — int num_threads = internal::random<int>(4, 32);
113 Объявляет — Eigen::ThreadPool thread_pool(num_threads);
114 Объявляет — Eigen::ThreadLocal<Counter, InitCounter> counter(1, InitCounter());
116 Объявляет — int num_tasks = 10000;
117 Объявляет — Eigen::Barrier barrier(num_tasks);
119 Цикл — for (int i = 0; i < num_tasks; ++i)
120   Вызывает thread_pool.Schedule([&counter, &barrier]() { Counter& local = counter.local(); local.inc(); barrier.Notify(); })
127 Вызывает barrier.Wait()
129 Объявляет — int total = 0;
130 Объявляет — std::unordered_set<std::thread::id> unique_threads;
132 Вызывает counter.ForEach([&](std::thread::id id, Counter& cnt) { total += cnt.value(); unique_threads.insert(id); })
137 Вызывает VERIFY_IS_EQUAL(total, num_tasks)
140 Вызывает VERIFY_IS_EQUAL( unique_threads.size() <= (static_cast<size_t>(num_threads + 1)), true)
```

<a id="sym-1807061"></a>

## test_large_number_of_tasks_with_spill::__anonc5c5823e0602

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 120 · function

```
test_large_number_of_tasks_with_spill::__anonc5c5823e0602()
```

Лямбда AST · строки 120–124

```
120 Захват лямбды — [&counter, &barrier]
121 Объявляет — Counter& local = counter.local();
122 Вызывает local.inc()
123 Вызывает barrier.Notify()
```

<a id="sym-1807062"></a>

## test_large_number_of_tasks_with_spill::__anonc5c5823e0702

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 132 · function

```
test_large_number_of_tasks_with_spill::__anonc5c5823e0702(std::thread::id id, Counter& cnt)
```

Лямбда AST · строки 132–135

```
132 Захват лямбды — [&]
133 Обновляет total операцией += с cnt.value()
134 Вызывает unique_threads.insert(id)
```

<a id="sym-1807063"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_local.cpp, строка 144 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_thread_local)
```

AST · строки 144–149

```
145 Вызывает CALL_SUBTEST(test_simple_thread_local())
146 Вызывает CALL_SUBTEST(test_zero_sized_thread_local())
147 Вызывает CALL_SUBTEST(test_large_number_of_tasks_no_spill())
148 Вызывает CALL_SUBTEST(test_large_number_of_tasks_with_spill())
```

<a id="sym-1807064"></a>

## TestAllocator::~TestAllocator

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 21 · function

```
TestAllocator::~TestAllocator()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1807065"></a>

## TestAllocator::allocate

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 22 · function

```
EIGEN_DEVICE_FUNC void * TestAllocator::allocate(size_t num_bytes) const
```

AST · строки 22–25

```
23 Операция — const_cast<TestAllocator*>(this)->alloc_count_++
24 Возвращает internal::aligned_malloc(num_bytes)
```

<a id="sym-1807066"></a>

## TestAllocator::deallocate

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 26 · function

```
EIGEN_DEVICE_FUNC void TestAllocator::deallocate(void * buffer) const
```

Границы Ctags · строки 26–29

```
27 Операция — const_cast<TestAllocator*>(this)->dealloc_count_++
28 Вызывает internal::aligned_free(buffer)
```

<a id="sym-1807067"></a>

## TestAllocator::alloc_count

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 31 · function

```
int TestAllocator::alloc_count() const
```

AST · строки 31–31

```
31 Возвращает alloc_count_
```

<a id="sym-1807068"></a>

## TestAllocator::dealloc_count

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 32 · function

```
int TestAllocator::dealloc_count() const
```

AST · строки 32–32

```
32 Возвращает dealloc_count_
```

<a id="sym-1807069"></a>

## test_multithread_elementwise

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 39 · function

```
void test_multithread_elementwise()
```

AST · строки 39–59

```
41 Объявляет — Tensor<float, 3> in1(200, 30, 70);
42 Объявляет — Tensor<float, 3> in2(200, 30, 70);
43 Объявляет — Tensor<double, 3> out(200, 30, 70);
45 Вызывает in1.setRandom()
46 Вызывает in2.setRandom()
48 Объявляет — Eigen::ThreadPool tp(internal::random<int>(3, 11));
49 Объявляет — Eigen::ThreadPoolDevice thread_pool_device(&tp, internal::random<int>(3, 11));
50 Записывает в out.device(thread_pool_device) значение (in1 + in2 * 3.14f).cast<double>()
52 Цикл — for (int i = 0; i < 200; ++i)
53   Цикл — for (int j = 0; j < 30; ++j)
54     Цикл — for (int k = 0; k < 70; ++k)
55       Вызывает VERIFY_IS_APPROX(out(i, j, k), static_cast<double>(in1(i, j, k) + in2(i, j, k) * 3.14f))
```

<a id="sym-1807070"></a>

## test_async_multithread_elementwise

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 61 · function

```
void test_async_multithread_elementwise()
```

AST · строки 61–84

```
63 Объявляет — Tensor<float, 3> in1(200, 30, 70);
64 Объявляет — Tensor<float, 3> in2(200, 30, 70);
65 Объявляет — Tensor<double, 3> out(200, 30, 70);
67 Вызывает in1.setRandom()
68 Вызывает in2.setRandom()
70 Объявляет — Eigen::ThreadPool tp(internal::random<int>(3, 11));
71 Объявляет — Eigen::ThreadPoolDevice thread_pool_device(&tp, internal::random<int>(3, 11));
73 Объявляет — Eigen::Barrier b(1);
74 Записывает в out.device(thread_pool_device, [&b]() { b.Notify(); }) значение (in1 + in2 * 3.14f).cast<double>()
75 Вызывает b.Wait()
77 Цикл — for (int i = 0; i < 200; ++i)
78   Цикл — for (int j = 0; j < 30; ++j)
79     Цикл — for (int k = 0; k < 70; ++k)
80       Вызывает VERIFY_IS_APPROX(out(i, j, k), static_cast<double>(in1(i, j, k) + in2(i, j, k) * 3.14f))
```

<a id="sym-1807071"></a>

## test_async_multithread_elementwise::__anon30c0ac4d0102

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 74 · function

```
test_async_multithread_elementwise::__anon30c0ac4d0102()
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [&b]
74 Вызывает b.Notify()
```

<a id="sym-1807072"></a>

## test_multithread_compound_assignment

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 86 · function

```
void test_multithread_compound_assignment()
```

AST · строки 86–107

```
88 Объявляет — Tensor<float, 3> in1(2,3,7);
89 Объявляет — Tensor<float, 3> in2(2,3,7);
90 Объявляет — Tensor<float, 3> out(2,3,7);
92 Вызывает in1.setRandom()
93 Вызывает in2.setRandom()
95 Объявляет — Eigen::ThreadPool tp(internal::random<int>(3, 11));
96 Объявляет — Eigen::ThreadPoolDevice thread_pool_device(&tp, internal::random<int>(3, 11));
97 Записывает в out.device(thread_pool_device) значение in1
98 Обновляет out.device(thread_pool_device) операцией += с in2 * 3.14f
100 Цикл — for (int i = 0; i < 2; ++i)
101   Цикл — for (int j = 0; j < 3; ++j)
102     Цикл — for (int k = 0; k < 7; ++k)
103       Вызывает VERIFY_IS_APPROX(out(i,j,k), in1(i,j,k) + in2(i,j,k) * 3.14f)
```

<a id="sym-1807073"></a>

## test_multithread_contraction

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 110 · function

```
void test_multithread_contraction()
```

AST · строки 110–147

```
112 Объявляет — Tensor<float, 4, DataLayout> t_left(30, 50, 37, 31);
113 Объявляет — Tensor<float, 5, DataLayout> t_right(37, 31, 70, 2, 10);
114 Объявляет — Tensor<float, 5, DataLayout> t_result(30, 50, 70, 2, 10);
116 Вызывает t_left.setRandom()
117 Вызывает t_right.setRandom()
120 Операция — typedef Tensor<float, 1>::DimensionPair DimPair;
121 Объявляет — Eigen::array<DimPair, 2> dims({{DimPair(2, 0), DimPair(3, 1)}});
123 Операция — typedef Map<Matrix<float, Dynamic, Dynamic, DataLayout>> MapXf;
124 Объявляет — MapXf m_left(t_left.data(), 1500, 1147);
125 Объявляет — MapXf m_right(t_right.data(), 1147, 1400);
126 Объявляет — Matrix<float, Dynamic, Dynamic, DataLayout> m_result(1500, 1400);
128 Объявляет — Eigen::ThreadPool tp(4);
129 Объявляет — Eigen::ThreadPoolDevice thread_pool_device(&tp, 4);
132 Записывает в t_result.device(thread_pool_device) значение t_left.contract(t_right, dims)
133 Записывает в m_result значение m_left * m_right
135 Цикл — for (ptrdiff_t i = 0; i < t_result.size(); i++)
136   Вызывает VERIFY(&t_result.data()[i] != &m_result.data()[i])
137   Если (fabsf(t_result(i) - m_result(i)) < 1e-4f)
138     Переходит к следующей итерации — continue;
140   Если (Eigen::internal::isApprox(t_result(i), m_result(i), 1e-4f))
141     Переходит к следующей итерации — continue;
143   Операция — std::cout << "mismatch detected at index " << i << ": " << t_result(i) << " vs " << m_result(i) << std::endl
145   Вызывает assert(false)
```

<a id="sym-1807074"></a>

## test_contraction_corner_cases

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 150 · function

```
void test_contraction_corner_cases()
```

AST · строки 150–234

```
152 Объявляет — Tensor<float, 2, DataLayout> t_left(32, 500);
153 Объявляет — Tensor<float, 2, DataLayout> t_right(32, 28*28);
154 Объявляет — Tensor<float, 2, DataLayout> t_result(500, 28*28);
156 Записывает в t_left значение (t_left.constant(-0.5f) + t_left.random()) * 2.0f
157 Записывает в t_right значение (t_right.constant(-0.6f) + t_right.random()) * 2.0f
158 Записывает в t_result значение t_result.constant(NAN)
161 Операция — typedef Tensor<float, 1>::DimensionPair DimPair;
162 Объявляет — Eigen::array<DimPair, 1> dims{{DimPair(0, 0)}};
164 Операция — typedef Map<Matrix<float, Dynamic, Dynamic, DataLayout>> MapXf;
165 Объявляет — MapXf m_left(t_left.data(), 32, 500);
166 Объявляет — MapXf m_right(t_right.data(), 32, 28*28);
167 Объявляет — Matrix<float, Dynamic, Dynamic, DataLayout> m_result(500, 28*28);
169 Объявляет — Eigen::ThreadPool tp(12);
170 Объявляет — Eigen::ThreadPoolDevice thread_pool_device(&tp, 12);
173 Записывает в t_result.device(thread_pool_device) значение t_left.contract(t_right, dims)
174 Записывает в m_result значение m_left.transpose() * m_right
176 Цикл — for (ptrdiff_t i = 0; i < t_result.size(); i++)
177   Вызывает assert(!(numext::isnan)(t_result.data()[i]))
178   Если (fabsf(t_result.data()[i] - m_result.data()[i]) >= 1e-4f)
179     Операция — std::cout << "mismatch detected at index " << i << " : " << t_result.data()[i] << " vs " << m_result.data()[i] << std::endl
180     Вызывает assert(false)
184 Вызывает t_left.resize(32, 1)
185 Записывает в t_left значение (t_left.constant(-0.5f) + t_left.random()) * 2.0f
186 Вызывает t_result.resize (1, 28*28)
187 Записывает в t_result значение t_result.constant(NAN)
188 Записывает в t_result.device(thread_pool_device) значение t_left.contract(t_right, dims)
189 Операция — new(&m_left) MapXf(t_left.data(), 32, 1)
190 Записывает в m_result значение m_left.transpose() * m_right
191 Цикл — for (ptrdiff_t i = 0; i < t_result.size(); i++)
192   Вызывает assert(!(numext::isnan)(t_result.data()[i]))
193   Если (fabsf(t_result.data()[i] - m_result.data()[i]) >= 1e-4f)
194     Операция — std::cout << "mismatch detected: " << t_result.data()[i] << " vs " << m_result.data()[i] << std::endl
195     Вызывает assert(false)
199 Вызывает t_left.resize(32, 500)
200 Вызывает t_right.resize(32, 4)
201 Записывает в t_left значение (t_left.constant(-0.5f) + t_left.random()) * 2.0f
202 Записывает в t_right значение (t_right.constant(-0.6f) + t_right.random()) * 2.0f
203 Вызывает t_result.resize (500, 4)
204 Записывает в t_result значение t_result.constant(NAN)
205 Записывает в t_result.device(thread_pool_device) значение t_left.contract(t_right, dims)
206 Операция — new(&m_left) MapXf(t_left.data(), 32, 500)
207 Операция — new(&m_right) MapXf(t_right.data(), 32, 4)
208 Записывает в m_result значение m_left.transpose() * m_right
209 Цикл — for (ptrdiff_t i = 0; i < t_result.size(); i++)
210   Вызывает assert(!(numext::isnan)(t_result.data()[i]))
211   Если (fabsf(t_result.data()[i] - m_result.data()[i]) >= 1e-4f)
212     Операция — std::cout << "mismatch detected: " << t_result.data()[i] << " vs " << m_result.data()[i] << std::endl
213     Вызывает assert(false)
217 Вызывает t_left.resize(32, 1)
218 Вызывает t_right.resize(32, 4)
219 Записывает в t_left значение (t_left.constant(-0.5f) + t_left.random()) * 2.0f
220 Записывает в t_right значение (t_right.constant(-0.6f) + t_right.random()) * 2.0f
221 Вызывает t_result.resize (1, 4)
222 Записывает в t_result значение t_result.constant(NAN)
223 Записывает в t_result.device(thread_pool_device) значение t_left.contract(t_right, dims)
224 Операция — new(&m_left) MapXf(t_left.data(), 32, 1)
225 Операция — new(&m_right) MapXf(t_right.data(), 32, 4)
226 Записывает в m_result значение m_left.transpose() * m_right
227 Цикл — for (ptrdiff_t i = 0; i < t_result.size(); i++)
228   Вызывает assert(!(numext::isnan)(t_result.data()[i]))
229   Если (fabsf(t_result.data()[i] - m_result.data()[i]) >= 1e-4f)
230     Операция — std::cout << "mismatch detected: " << t_result.data()[i] << " vs " << m_result.data()[i] << std::endl
231     Вызывает assert(false)
```

<a id="sym-1807075"></a>

## test_multithread_contraction_agrees_with_singlethread

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 237 · function

```
void test_multithread_contraction_agrees_with_singlethread()
```

AST · строки 237–276

```
238 Объявляет — int contract_size = internal::random<int>(1, 5000);
240 Объявляет — Tensor<float, 3, DataLayout> left(internal::random<int>(1, 80), contract_size, internal::random<int>(1, 100));
244 Объявляет — Tensor<float, 4, DataLayout> right(internal::random<int>(1, 25), internal::random<int>(1, 37), contract_size, internal::random<int>(1, 51));
249 Вызывает left.setRandom()
250 Вызывает right.setRandom()
253 Обновляет left операцией += с left.constant(1.5f)
254 Обновляет right операцией += с right.constant(1.5f)
256 Операция — typedef Tensor<float, 1>::DimensionPair DimPair;
257 Объявляет — Eigen::array<DimPair, 1> dims({{DimPair(1, 2)}});
259 Объявляет — Eigen::ThreadPool tp(internal::random<int>(2, 11));
260 Объявляет — Eigen::ThreadPoolDevice thread_pool_device(&tp, internal::random<int>(2, 11));
262 Объявляет — Tensor<float, 5, DataLayout> st_result;
263 Записывает в st_result значение left.contract(right, dims)
265 Объявляет — Tensor<float, 5, DataLayout> tp_result(st_result.dimensions());
266 Записывает в tp_result.device(thread_pool_device) значение left.contract(right, dims)
268 Вызывает VERIFY(dimensions_match(st_result.dimensions(), tp_result.dimensions()))
269 Цикл — for (ptrdiff_t i = 0; i < st_result.size(); i++)
272   Если (numext::abs(st_result.data()[i] - tp_result.data()[i]) >= 1e-4f)
273     Вызывает VERIFY_IS_APPROX(st_result.data()[i], tp_result.data()[i])
```

<a id="sym-1807076"></a>

## SqrtOutputKernel::operator ()

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 281 · function

```
EIGEN_ALWAYS_INLINE void SqrtOutputKernel::operator ()(const internal::blas_data_mapper<Scalar,Index,ColMajor> & output_mapper,const TensorContractionParams &,Index,Index,Index num_rows,Index num_cols) const
```

AST · строки 281–290

```
285 Цикл — for (int i = 0; i < num_rows; ++i)
286   Цикл — for (int j = 0; j < num_cols; ++j)
287     Записывает в output_mapper(i, j) значение std::sqrt(output_mapper(i, j))
```

<a id="sym-1807077"></a>

## test_multithread_contraction_with_output_kernel

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 294 · function

```
void test_multithread_contraction_with_output_kernel()
```

AST · строки 294–331

```
295 Операция — typedef Tensor<float, 1>::DimensionPair DimPair;
297 Объявляет — const int num_threads = internal::random<int>(2, 11);
298 Объявляет — ThreadPool threads(num_threads);
299 Объявляет — Eigen::ThreadPoolDevice device(&threads, num_threads);
301 Объявляет — Tensor<float, 4, DataLayout> t_left(30, 50, 8, 31);
302 Объявляет — Tensor<float, 5, DataLayout> t_right(8, 31, 7, 20, 10);
303 Объявляет — Tensor<float, 5, DataLayout> t_result(30, 50, 7, 20, 10);
305 Вызывает t_left.setRandom()
306 Вызывает t_right.setRandom()
308 Вызывает t_result.setRandom()
311 Обновляет t_left операцией += с t_left.constant(1.0f)
312 Обновляет t_right операцией += с t_right.constant(1.0f)
314 Операция — typedef Map<Eigen::Matrix<float, Dynamic, Dynamic, DataLayout>> MapXf;
315 Объявляет — MapXf m_left(t_left.data(), 1500, 248);
316 Объявляет — MapXf m_right(t_right.data(), 248, 1400);
317 Объявляет — Eigen::Matrix<float, Dynamic, Dynamic, DataLayout> m_result(1500, 1400);
320 Объявляет — Eigen::array<DimPair, 2> dims({{DimPair(2, 0), DimPair(3, 1)}});
323 Записывает в t_result.device(device) значение t_left.contract(t_right, dims, SqrtOutputKernel())
325 Записывает в m_result значение m_left * m_right
327 Цикл — for (Index i = 0; i < t_result.dimensions().TotalSize(); i++)
328   Вызывает VERIFY(&t_result.data()[i] != &m_result.data()[i])
329   Вызывает VERIFY_IS_APPROX(t_result.data()[i], std::sqrt(m_result.data()[i]))
```

<a id="sym-1807078"></a>

## test_async_multithread_contraction_agrees_with_singlethread

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 334 · function

```
void test_async_multithread_contraction_agrees_with_singlethread()
```

AST · строки 334–377

```
336 Объявляет — int contract_size = internal::random<int>(100, 500);
338 Объявляет — Tensor<float, 3, DataLayout> left(internal::random<int>(10, 40), contract_size, internal::random<int>(10, 40));
342 Объявляет — Tensor<float, 4, DataLayout> right( internal::random<int>(1, 20), internal::random<int>(1, 20), contract_size, internal::random<int>(1, 20));
346 Вызывает left.setRandom()
347 Вызывает right.setRandom()
350 Обновляет left операцией += с left.constant(1.5f)
351 Обновляет right операцией += с right.constant(1.5f)
353 Операция — typedef Tensor<float, 1>::DimensionPair DimPair;
354 Объявляет — Eigen::array<DimPair, 1> dims({{DimPair(1, 2)}});
356 Объявляет — Eigen::ThreadPool tp(internal::random<int>(2, 11));
357 Объявляет — Eigen::ThreadPoolDevice thread_pool_device(&tp, internal::random<int>(8, 32));
359 Объявляет — Tensor<float, 5, DataLayout> st_result;
360 Записывает в st_result значение left.contract(right, dims)
362 Объявляет — Tensor<float, 5, DataLayout> tp_result(st_result.dimensions());
364 Объявляет — Eigen::Barrier barrier(1);
365 Записывает в tp_result.device(thread_pool_device, [&barrier]() { barrier.Notify(); }) значение left.contract(right, dims)
367 Вызывает barrier.Wait()
369 Вызывает VERIFY(dimensions_match(st_result.dimensions(), tp_result.dimensions()))
370 Цикл — for (ptrdiff_t i = 0; i < st_result.size(); i++)
373   Если (numext::abs(st_result.data()[i] - tp_result.data()[i]) >= 1e-4f)
374     Вызывает VERIFY_IS_APPROX(st_result.data()[i], tp_result.data()[i])
```

<a id="sym-1807079"></a>

## test_async_multithread_contraction_agrees_with_singlethread::__anon30c0ac4d0202

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 365 · function

```
test_async_multithread_contraction_agrees_with_singlethread::__anon30c0ac4d0202()
```

Лямбда AST · строки 365–365

```
365 Захват лямбды — [&barrier]
365 Вызывает barrier.Notify()
```

<a id="sym-1807080"></a>

## test_sharded_by_inner_dim_contraction

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 381 · function

```
void test_sharded_by_inner_dim_contraction()
```

AST · строки 381–417

```
383 Операция — typedef Tensor<float, 1>::DimensionPair DimPair;
385 Объявляет — const int num_threads = internal::random<int>(4, 16);
386 Объявляет — ThreadPool threads(num_threads);
387 Объявляет — Eigen::ThreadPoolDevice device(&threads, num_threads);
389 Объявляет — Tensor<float, 2, DataLayout> t_left(2, 10000);
390 Объявляет — Tensor<float, 2, DataLayout> t_right(10000, 10);
391 Объявляет — Tensor<float, 2, DataLayout> t_result(2, 10);
393 Вызывает t_left.setRandom()
394 Вызывает t_right.setRandom()
396 Вызывает t_result.setRandom()
399 Обновляет t_left операцией += с t_left.constant(1.0f)
400 Обновляет t_right операцией += с t_right.constant(1.0f)
402 Операция — typedef Map<Eigen::Matrix<float, Dynamic, Dynamic, DataLayout>> MapXf;
403 Объявляет — MapXf m_left(t_left.data(), 2, 10000);
404 Объявляет — MapXf m_right(t_right.data(), 10000, 10);
405 Объявляет — Eigen::Matrix<float, Dynamic, Dynamic, DataLayout> m_result(2, 10);
408 Объявляет — Eigen::array<DimPair, 1> dims({{DimPair(1, 0)}});
411 Записывает в t_result.device(device) значение t_left.contract(t_right, dims)
412 Записывает в m_result значение m_left * m_right
414 Цикл — for (Index i = 0; i < t_result.dimensions().TotalSize(); i++)
415   Вызывает VERIFY_IS_APPROX(t_result.data()[i], m_result.data()[i])
```

<a id="sym-1807081"></a>

## test_sharded_by_inner_dim_contraction_with_output_kernel

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 421 · function

```
void test_sharded_by_inner_dim_contraction_with_output_kernel()
```

AST · строки 421–457

```
423 Операция — typedef Tensor<float, 1>::DimensionPair DimPair;
425 Объявляет — const int num_threads = internal::random<int>(4, 16);
426 Объявляет — ThreadPool threads(num_threads);
427 Объявляет — Eigen::ThreadPoolDevice device(&threads, num_threads);
429 Объявляет — Tensor<float, 2, DataLayout> t_left(2, 10000);
430 Объявляет — Tensor<float, 2, DataLayout> t_right(10000, 10);
431 Объявляет — Tensor<float, 2, DataLayout> t_result(2, 10);
433 Вызывает t_left.setRandom()
434 Вызывает t_right.setRandom()
436 Вызывает t_result.setRandom()
439 Обновляет t_left операцией += с t_left.constant(1.0f)
440 Обновляет t_right операцией += с t_right.constant(1.0f)
442 Операция — typedef Map<Eigen::Matrix<float, Dynamic, Dynamic, DataLayout>> MapXf;
443 Объявляет — MapXf m_left(t_left.data(), 2, 10000);
444 Объявляет — MapXf m_right(t_right.data(), 10000, 10);
445 Объявляет — Eigen::Matrix<float, Dynamic, Dynamic, DataLayout> m_result(2, 10);
448 Объявляет — Eigen::array<DimPair, 1> dims({{DimPair(1, 0)}});
451 Записывает в t_result.device(device) значение t_left.contract(t_right, dims, SqrtOutputKernel())
452 Записывает в m_result значение m_left * m_right
454 Цикл — for (Index i = 0; i < t_result.dimensions().TotalSize(); i++)
455   Вызывает VERIFY_IS_APPROX(t_result.data()[i], std::sqrt(m_result.data()[i]))
```

<a id="sym-1807082"></a>

## test_async_sharded_by_inner_dim_contraction

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 461 · function

```
void test_async_sharded_by_inner_dim_contraction()
```

AST · строки 461–501

```
463 Операция — typedef Tensor<float, 1>::DimensionPair DimPair;
465 Объявляет — const int num_threads = internal::random<int>(4, 16);
466 Объявляет — ThreadPool threads(num_threads);
467 Объявляет — Eigen::ThreadPoolDevice device(&threads, num_threads);
469 Объявляет — Tensor<float, 2, DataLayout> t_left(2, 10000);
470 Объявляет — Tensor<float, 2, DataLayout> t_right(10000, 10);
471 Объявляет — Tensor<float, 2, DataLayout> t_result(2, 10);
473 Вызывает t_left.setRandom()
474 Вызывает t_right.setRandom()
476 Вызывает t_result.setRandom()
479 Обновляет t_left операцией += с t_left.constant(1.0f)
480 Обновляет t_right операцией += с t_right.constant(1.0f)
482 Операция — typedef Map<Eigen::Matrix<float, Dynamic, Dynamic, DataLayout>> MapXf;
483 Объявляет — MapXf m_left(t_left.data(), 2, 10000);
484 Объявляет — MapXf m_right(t_right.data(), 10000, 10);
485 Объявляет — Eigen::Matrix<float, Dynamic, Dynamic, DataLayout> m_result(2, 10);
488 Объявляет — Eigen::array<DimPair, 1> dims({{DimPair(1, 0)}});
491 Объявляет — Eigen::Barrier barrier(1);
492 Записывает в t_result.device(device, [&barrier]() { barrier.Notify(); }) значение t_left.contract(t_right, dims)
494 Вызывает barrier.Wait()
496 Записывает в m_result значение m_left * m_right
498 Цикл — for (Index i = 0; i < t_result.dimensions().TotalSize(); i++)
499   Вызывает VERIFY_IS_APPROX(t_result.data()[i], m_result.data()[i])
```

<a id="sym-1807083"></a>

## test_async_sharded_by_inner_dim_contraction::__anon30c0ac4d0302

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 492 · function

```
test_async_sharded_by_inner_dim_contraction::__anon30c0ac4d0302()
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — [&barrier]
492 Вызывает barrier.Notify()
```

<a id="sym-1807084"></a>

## test_async_sharded_by_inner_dim_contraction_with_output_kernel

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 505 · function

```
void test_async_sharded_by_inner_dim_contraction_with_output_kernel()
```

AST · строки 505–544

```
507 Операция — typedef Tensor<float, 1>::DimensionPair DimPair;
509 Объявляет — const int num_threads = internal::random<int>(4, 16);
510 Объявляет — ThreadPool threads(num_threads);
511 Объявляет — Eigen::ThreadPoolDevice device(&threads, num_threads);
513 Объявляет — Tensor<float, 2, DataLayout> t_left(2, 10000);
514 Объявляет — Tensor<float, 2, DataLayout> t_right(10000, 10);
515 Объявляет — Tensor<float, 2, DataLayout> t_result(2, 10);
517 Вызывает t_left.setRandom()
518 Вызывает t_right.setRandom()
520 Вызывает t_result.setRandom()
523 Обновляет t_left операцией += с t_left.constant(1.0f)
524 Обновляет t_right операцией += с t_right.constant(1.0f)
526 Операция — typedef Map<Eigen::Matrix<float, Dynamic, Dynamic, DataLayout>> MapXf;
527 Объявляет — MapXf m_left(t_left.data(), 2, 10000);
528 Объявляет — MapXf m_right(t_right.data(), 10000, 10);
529 Объявляет — Eigen::Matrix<float, Dynamic, Dynamic, DataLayout> m_result(2, 10);
532 Объявляет — Eigen::array<DimPair, 1> dims({{DimPair(1, 0)}});
535 Объявляет — Eigen::Barrier barrier(1);
536 Записывает в t_result.device(device, [&barrier]() { barrier.Notify(); }) значение t_left.contract(t_right, dims, SqrtOutputKernel())
538 Вызывает barrier.Wait()
539 Записывает в m_result значение m_left * m_right
541 Цикл — for (Index i = 0; i < t_result.dimensions().TotalSize(); i++)
542   Вызывает VERIFY_IS_APPROX(t_result.data()[i], std::sqrt(m_result.data()[i]))
```

<a id="sym-1807085"></a>

## test_async_sharded_by_inner_dim_contraction_with_output_kernel::__anon30c0ac4d0402

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 536 · function

```
test_async_sharded_by_inner_dim_contraction_with_output_kernel::__anon30c0ac4d0402()
```

Лямбда AST · строки 536–536

```
536 Захват лямбды — [&barrier]
536 Вызывает barrier.Notify()
```

<a id="sym-1807086"></a>

## test_full_contraction

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 547 · function

```
void test_full_contraction()
```

AST · строки 547–580

```
548 Объявляет — int contract_size1 = internal::random<int>(1, 500);
549 Объявляет — int contract_size2 = internal::random<int>(1, 500);
551 Объявляет — Tensor<float, 2, DataLayout> left(contract_size1, contract_size2);
553 Объявляет — Tensor<float, 2, DataLayout> right(contract_size1, contract_size2);
555 Вызывает left.setRandom()
556 Вызывает right.setRandom()
559 Обновляет left операцией += с left.constant(1.5f)
560 Обновляет right операцией += с right.constant(1.5f)
562 Операция — typedef Tensor<float, 2>::DimensionPair DimPair;
563 Объявляет — Eigen::array<DimPair, 2> dims({{DimPair(0, 0), DimPair(1, 1)}});
565 Объявляет — Eigen::ThreadPool tp(internal::random<int>(2, 11));
566 Объявляет — Eigen::ThreadPoolDevice thread_pool_device(&tp, internal::random<int>(2, 11));
568 Объявляет — Tensor<float, 0, DataLayout> st_result;
569 Записывает в st_result значение left.contract(right, dims)
571 Объявляет — Tensor<float, 0, DataLayout> tp_result;
572 Записывает в tp_result.device(thread_pool_device) значение left.contract(right, dims)
574 Вызывает VERIFY(dimensions_match(st_result.dimensions(), tp_result.dimensions()))
577 Если (numext::abs(st_result() - tp_result()) >= 1e-4f)
578   Вызывает VERIFY_IS_APPROX(st_result(), tp_result())
```

<a id="sym-1807087"></a>

## test_multithreaded_reductions

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 583 · function

```
void test_multithreaded_reductions()
```

AST · строки 583–602

```
584 Объявляет — const int num_threads = internal::random<int>(3, 11);
585 Объявляет — ThreadPool thread_pool(num_threads);
586 Объявляет — Eigen::ThreadPoolDevice thread_pool_device(&thread_pool, num_threads);
588 Объявляет — const int num_rows = internal::random<int>(13, 732);
589 Объявляет — const int num_cols = internal::random<int>(13, 732);
590 Объявляет — Tensor<float, 2, DataLayout> t1(num_rows, num_cols);
591 Вызывает t1.setRandom()
593 Объявляет — Tensor<float, 0, DataLayout> full_redux;
594 Записывает в full_redux значение t1.sum()
596 Объявляет — Tensor<float, 0, DataLayout> full_redux_tp;
597 Записывает в full_redux_tp.device(thread_pool_device) значение t1.sum()
601 Вызывает VERIFY_IS_APPROX(full_redux(), full_redux_tp())
```

<a id="sym-1807088"></a>

## test_memcpy

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 605 · function

```
void test_memcpy()
```

AST · строки 605–621

```
607 Цикл — for (int i = 0; i < 5; ++i)
608   Объявляет — const int num_threads = internal::random<int>(3, 11);
609   Объявляет — Eigen::ThreadPool tp(num_threads);
610   Объявляет — Eigen::ThreadPoolDevice thread_pool_device(&tp, num_threads);
612   Объявляет — const int size = internal::random<int>(13, 7632);
613   Объявляет — Tensor<float, 1> t1(size);
614   Вызывает t1.setRandom()
615   Объявляет — std::vector<float> result(size);
616   Вызывает thread_pool_device.memcpy(&result[0], t1.data(), size*sizeof(float))
617   Цикл — for (int j = 0; j < size; j++)
618     Вызывает VERIFY_IS_EQUAL(t1(j), result[j])
```

<a id="sym-1807089"></a>

## test_multithread_random

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 624 · function

```
void test_multithread_random()
```

AST · строки 624–630

```
626 Объявляет — Eigen::ThreadPool tp(2);
627 Объявляет — Eigen::ThreadPoolDevice device(&tp, 2);
628 Объявляет — Tensor<float, 1> t(1 << 20);
629 Записывает в t.device(device) значение t.random<Eigen::internal::NormalRandomGenerator<float>>()
```

<a id="sym-1807090"></a>

## test_multithread_shuffle

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 633 · function

```
void test_multithread_shuffle(Allocator * allocator)
```

AST · строки 633–655

```
635 Объявляет — Tensor<float, 4, DataLayout> tensor(17,5,7,11);
636 Вызывает tensor.setRandom()
638 Объявляет — const int num_threads = internal::random<int>(2, 11);
639 Объявляет — ThreadPool threads(num_threads);
640 Объявляет — Eigen::ThreadPoolDevice device(&threads, num_threads, allocator);
642 Объявляет — Tensor<float, 4, DataLayout> shuffle(7,5,11,17);
643 Объявляет — array<ptrdiff_t, 4> shuffles = {{2,1,3,0}};
644 Записывает в shuffle.device(device) значение tensor.shuffle(shuffles)
646 Цикл — for (int i = 0; i < 17; ++i)
647   Цикл — for (int j = 0; j < 5; ++j)
648     Цикл — for (int k = 0; k < 7; ++k)
649       Цикл — for (int l = 0; l < 11; ++l)
650         Вызывает VERIFY_IS_EQUAL(tensor(i,j,k,l), shuffle(k,j,l,i))
```

<a id="sym-1807091"></a>

## test_threadpool_allocate

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 657 · function

```
void test_threadpool_allocate(TestAllocator * allocator)
```

AST · строки 657–671

```
659 Объявляет — const int num_threads = internal::random<int>(2, 11);
660 Объявляет — const int num_allocs = internal::random<int>(2, 11);
661 Объявляет — ThreadPool threads(num_threads);
662 Объявляет — Eigen::ThreadPoolDevice device(&threads, num_threads, allocator);
664 Цикл — for (int a = 0; a < num_allocs; ++a)
665   Объявляет — void* ptr = device.allocate(512);
666   Вызывает device.deallocate(ptr)
668 Вызывает VERIFY(allocator != NULL)
669 Вызывает VERIFY_IS_EQUAL(allocator->alloc_count(), num_allocs)
670 Вызывает VERIFY_IS_EQUAL(allocator->dealloc_count(), num_allocs)
```

<a id="sym-1807092"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_thread_pool.cpp, строка 673 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_thread_pool)
```

AST · строки 673–721

```
675 Вызывает CALL_SUBTEST_1(test_multithread_elementwise())
676 Вызывает CALL_SUBTEST_1(test_async_multithread_elementwise())
677 Вызывает CALL_SUBTEST_1(test_multithread_compound_assignment())
679 Вызывает CALL_SUBTEST_2(test_multithread_contraction<ColMajor>())
680 Вызывает CALL_SUBTEST_2(test_multithread_contraction<RowMajor>())
682 Вызывает CALL_SUBTEST_3(test_multithread_contraction_agrees_with_singlethread<ColMajor>())
683 Вызывает CALL_SUBTEST_3(test_multithread_contraction_agrees_with_singlethread<RowMajor>())
684 Вызывает CALL_SUBTEST_3(test_multithread_contraction_with_output_kernel<ColMajor>())
685 Вызывает CALL_SUBTEST_3(test_multithread_contraction_with_output_kernel<RowMajor>())
687 Вызывает CALL_SUBTEST_4(test_async_multithread_contraction_agrees_with_singlethread<ColMajor>())
688 Вызывает CALL_SUBTEST_4(test_async_multithread_contraction_agrees_with_singlethread<RowMajor>())
691 Вызывает CALL_SUBTEST_5(test_sharded_by_inner_dim_contraction<ColMajor>())
692 Вызывает CALL_SUBTEST_5(test_sharded_by_inner_dim_contraction<RowMajor>())
693 Вызывает CALL_SUBTEST_5(test_sharded_by_inner_dim_contraction_with_output_kernel<ColMajor>())
694 Вызывает CALL_SUBTEST_5(test_sharded_by_inner_dim_contraction_with_output_kernel<RowMajor>())
696 Вызывает CALL_SUBTEST_6(test_async_sharded_by_inner_dim_contraction<ColMajor>())
697 Вызывает CALL_SUBTEST_6(test_async_sharded_by_inner_dim_contraction<RowMajor>())
698 Вызывает CALL_SUBTEST_6(test_async_sharded_by_inner_dim_contraction_with_output_kernel<ColMajor>())
699 Вызывает CALL_SUBTEST_6(test_async_sharded_by_inner_dim_contraction_with_output_kernel<RowMajor>())
702 Вызывает CALL_SUBTEST_7(test_contraction_corner_cases<ColMajor>())
703 Вызывает CALL_SUBTEST_7(test_contraction_corner_cases<RowMajor>())
705 Вызывает CALL_SUBTEST_8(test_full_contraction<ColMajor>())
706 Вызывает CALL_SUBTEST_8(test_full_contraction<RowMajor>())
708 Вызывает CALL_SUBTEST_9(test_multithreaded_reductions<ColMajor>())
709 Вызывает CALL_SUBTEST_9(test_multithreaded_reductions<RowMajor>())
711 Вызывает CALL_SUBTEST_10(test_memcpy())
712 Вызывает CALL_SUBTEST_10(test_multithread_random())
714 Объявляет — TestAllocator test_allocator;
715 Вызывает CALL_SUBTEST_11(test_multithread_shuffle<ColMajor>(NULL))
716 Вызывает CALL_SUBTEST_11(test_multithread_shuffle<RowMajor>(&test_allocator))
717 Вызывает CALL_SUBTEST_11(test_threadpool_allocate(&test_allocator))
```

<a id="sym-1807093"></a>

## test_0D_trace

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_trace.cpp, строка 18 · function

```
void test_0D_trace()
```

AST · строки 18–24

```
19 Объявляет — Tensor<float, 0, DataLayout> tensor;
20 Вызывает tensor.setRandom()
21 Объявляет — array<ptrdiff_t, 0> dims;
22 Объявляет — Tensor<float, 0, DataLayout> result = tensor.trace(dims);
23 Вызывает VERIFY_IS_EQUAL(result(), tensor())
```

<a id="sym-1807094"></a>

## test_all_dimensions_trace

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_trace.cpp, строка 28 · function

```
void test_all_dimensions_trace()
```

AST · строки 28–49

```
29 Объявляет — Tensor<float, 3, DataLayout> tensor1(5, 5, 5);
30 Вызывает tensor1.setRandom()
31 Объявляет — Tensor<float, 0, DataLayout> result1 = tensor1.trace();
32 Вызывает VERIFY_IS_EQUAL(result1.rank(), 0)
33 Объявляет — float sum = 0.0f;
34 Цикл — for (int i = 0; i < 5; ++i)
35   Обновляет sum операцией += с tensor1(i, i, i)
37 Вызывает VERIFY_IS_EQUAL(result1(), sum)
39 Объявляет — Tensor<float, 5, DataLayout> tensor2(7, 7, 7, 7, 7);
40 Вызывает tensor2.setRandom()
41 Объявляет — array<ptrdiff_t, 5> dims = { { 2, 1, 0, 3, 4 } };
42 Объявляет — Tensor<float, 0, DataLayout> result2 = tensor2.trace(dims);
43 Вызывает VERIFY_IS_EQUAL(result2.rank(), 0)
44 Записывает в sum значение 0.0f
45 Цикл — for (int i = 0; i < 7; ++i)
46   Обновляет sum операцией += с tensor2(i, i, i, i, i)
48 Вызывает VERIFY_IS_EQUAL(result2(), sum)
```

<a id="sym-1807095"></a>

## test_simple_trace

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_trace.cpp, строка 53 · function

```
void test_simple_trace()
```

AST · строки 53–137

```
54 Объявляет — Tensor<float, 3, DataLayout> tensor1(3, 5, 3);
55 Вызывает tensor1.setRandom()
56 Объявляет — array<ptrdiff_t, 2> dims1 = { { 0, 2 } };
57 Объявляет — Tensor<float, 1, DataLayout> result1 = tensor1.trace(dims1);
58 Вызывает VERIFY_IS_EQUAL(result1.rank(), 1)
59 Вызывает VERIFY_IS_EQUAL(result1.dimension(0), 5)
60 Объявляет — float sum = 0.0f;
61 Цикл — for (int i = 0; i < 5; ++i)
62   Записывает в sum значение 0.0f
63   Цикл — for (int j = 0; j < 3; ++j)
64     Обновляет sum операцией += с tensor1(j, i, j)
66   Вызывает VERIFY_IS_EQUAL(result1(i), sum)
69 Объявляет — Tensor<float, 4, DataLayout> tensor2(5, 5, 7, 7);
70 Вызывает tensor2.setRandom()
71 Объявляет — array<ptrdiff_t, 2> dims2 = { { 2, 3 } };
72 Объявляет — Tensor<float, 2, DataLayout> result2 = tensor2.trace(dims2);
73 Вызывает VERIFY_IS_EQUAL(result2.rank(), 2)
74 Вызывает VERIFY_IS_EQUAL(result2.dimension(0), 5)
75 Вызывает VERIFY_IS_EQUAL(result2.dimension(1), 5)
76 Цикл — for (int i = 0; i < 5; ++i)
77   Цикл — for (int j = 0; j < 5; ++j)
78     Записывает в sum значение 0.0f
79     Цикл — for (int k = 0; k < 7; ++k)
80       Обновляет sum операцией += с tensor2(i, j, k, k)
82     Вызывает VERIFY_IS_EQUAL(result2(i, j), sum)
86 Объявляет — array<ptrdiff_t, 2> dims3 = { { 1, 0 } };
87 Объявляет — Tensor<float, 2, DataLayout> result3 = tensor2.trace(dims3);
88 Вызывает VERIFY_IS_EQUAL(result3.rank(), 2)
89 Вызывает VERIFY_IS_EQUAL(result3.dimension(0), 7)
90 Вызывает VERIFY_IS_EQUAL(result3.dimension(1), 7)
91 Цикл — for (int i = 0; i < 7; ++i)
92   Цикл — for (int j = 0; j < 7; ++j)
93     Записывает в sum значение 0.0f
94     Цикл — for (int k = 0; k < 5; ++k)
95       Обновляет sum операцией += с tensor2(k, k, i, j)
97     Вызывает VERIFY_IS_EQUAL(result3(i, j), sum)
101 Объявляет — Tensor<float, 5, DataLayout> tensor3(3, 7, 3, 7, 3);
102 Вызывает tensor3.setRandom()
103 Объявляет — array<ptrdiff_t, 3> dims4 = { { 0, 2, 4 } };
104 Объявляет — Tensor<float, 2, DataLayout> result4 = tensor3.trace(dims4);
105 Вызывает VERIFY_IS_EQUAL(result4.rank(), 2)
106 Вызывает VERIFY_IS_EQUAL(result4.dimension(0), 7)
107 Вызывает VERIFY_IS_EQUAL(result4.dimension(1), 7)
108 Цикл — for (int i = 0; i < 7; ++i)
109   Цикл — for (int j = 0; j < 7; ++j)
110     Записывает в sum значение 0.0f
111     Цикл — for (int k = 0; k < 3; ++k)
112       Обновляет sum операцией += с tensor3(k, i, k, j, k)
114     Вызывает VERIFY_IS_EQUAL(result4(i, j), sum)
118 Объявляет — Tensor<float, 5, DataLayout> tensor4(3, 7, 4, 7, 5);
119 Вызывает tensor4.setRandom()
120 Объявляет — array<ptrdiff_t, 2> dims5 = { { 1, 3 } };
121 Объявляет — Tensor<float, 3, DataLayout> result5 = tensor4.trace(dims5);
122 Вызывает VERIFY_IS_EQUAL(result5.rank(), 3)
123 Вызывает VERIFY_IS_EQUAL(result5.dimension(0), 3)
124 Вызывает VERIFY_IS_EQUAL(result5.dimension(1), 4)
125 Вызывает VERIFY_IS_EQUAL(result5.dimension(2), 5)
126 Цикл — for (int i = 0; i < 3; ++i)
127   Цикл — for (int j = 0; j < 4; ++j)
128     Цикл — for (int k = 0; k < 5; ++k)
129       Записывает в sum значение 0.0f
130       Цикл — for (int l = 0; l < 7; ++l)
131         Обновляет sum операцией += с tensor4(i, l, j, l, k)
133       Вызывает VERIFY_IS_EQUAL(result5(i, j, k), sum)
```

<a id="sym-1807096"></a>

## test_trace_in_expr

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_trace.cpp, строка 141 · function

```
void test_trace_in_expr()
```

AST · строки 141–160

```
142 Объявляет — Tensor<float, 4, DataLayout> tensor(2, 3, 5, 3);
143 Вызывает tensor.setRandom()
144 Объявляет — array<ptrdiff_t, 2> dims = { { 1, 3 } };
145 Объявляет — Tensor<float, 2, DataLayout> result(2, 5);
146 Записывает в result значение result.constant(1.0f) - tensor.trace(dims)
147 Вызывает VERIFY_IS_EQUAL(result.rank(), 2)
148 Вызывает VERIFY_IS_EQUAL(result.dimension(0), 2)
149 Вызывает VERIFY_IS_EQUAL(result.dimension(1), 5)
150 Объявляет — float sum = 0.0f;
151 Цикл — for (int i = 0; i < 2; ++i)
152   Цикл — for (int j = 0; j < 5; ++j)
153     Записывает в sum значение 0.0f
154     Цикл — for (int k = 0; k < 3; ++k)
155       Обновляет sum операцией += с tensor(i, k, j, k)
157     Вызывает VERIFY_IS_EQUAL(result(i, j), 1.0f - sum)
```

<a id="sym-1807097"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_trace.cpp, строка 163 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_trace)
```

AST · строки 163–172

```
164 Вызывает CALL_SUBTEST(test_0D_trace<ColMajor>())
165 Вызывает CALL_SUBTEST(test_0D_trace<RowMajor>())
166 Вызывает CALL_SUBTEST(test_all_dimensions_trace<ColMajor>())
167 Вызывает CALL_SUBTEST(test_all_dimensions_trace<RowMajor>())
168 Вызывает CALL_SUBTEST(test_simple_trace<ColMajor>())
169 Вызывает CALL_SUBTEST(test_simple_trace<RowMajor>())
170 Вызывает CALL_SUBTEST(test_trace_in_expr<ColMajor>())
171 Вызывает CALL_SUBTEST(test_trace_in_expr<RowMajor>())
```

<a id="sym-1807098"></a>

## VERIFY_EQUAL

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_uint128.cpp, строка 27 · function

```
void VERIFY_EQUAL(TensorUInt128<uint64_t,uint64_t> actual,uint128_t expected)
```

AST · строки 27–37

```
28 Объявляет — bool matchl = actual.lower() == static_cast<uint64_t>(expected);
29 Объявляет — bool matchh = actual.upper() == static_cast<uint64_t>(expected >> 64);
30 Если (!matchl || !matchh)
31   Объявляет — const char* testname = g_test_stack.back().c_str();
32   Операция — std::cerr << "Test " << testname << " failed in " << __FILE__ << " (" << __LINE__ << ")" << std::endl
35   Вызывает abort()
```

<a id="sym-1807099"></a>

## test_add

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_uint128.cpp, строка 40 · function

```
void test_add()
```

AST · строки 40–57

```
41 Объявляет — uint64_t incr = internal::random<uint64_t>(1, 9999999999);
42 Цикл — for (uint64_t i1 = 0; i1 < 100; ++i1)
43   Цикл — for (uint64_t i2 = 1; i2 < 100 * incr; i2 += incr)
44     Объявляет — TensorUInt128<uint64_t, uint64_t> i(i1, i2);
45     Объявляет — uint128_t a = (static_cast<uint128_t>(i1) << 64) + static_cast<uint128_t>(i2);
46     Цикл — for (uint64_t j1 = 0; j1 < 100; ++j1)
47       Цикл — for (uint64_t j2 = 1; j2 < 100 * incr; j2 += incr)
48         Объявляет — TensorUInt128<uint64_t, uint64_t> j(j1, j2);
49         Объявляет — uint128_t b = (static_cast<uint128_t>(j1) << 64) + static_cast<uint128_t>(j2);
50         Объявляет — TensorUInt128<uint64_t, uint64_t> actual = i + j;
51         Объявляет — uint128_t expected = a + b;
52         Вызывает VERIFY_EQUAL(actual, expected)
```

<a id="sym-1807100"></a>

## test_sub

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_uint128.cpp, строка 59 · function

```
void test_sub()
```

AST · строки 59–76

```
60 Объявляет — uint64_t incr = internal::random<uint64_t>(1, 9999999999);
61 Цикл — for (uint64_t i1 = 0; i1 < 100; ++i1)
62   Цикл — for (uint64_t i2 = 1; i2 < 100 * incr; i2 += incr)
63     Объявляет — TensorUInt128<uint64_t, uint64_t> i(i1, i2);
64     Объявляет — uint128_t a = (static_cast<uint128_t>(i1) << 64) + static_cast<uint128_t>(i2);
65     Цикл — for (uint64_t j1 = 0; j1 < 100; ++j1)
66       Цикл — for (uint64_t j2 = 1; j2 < 100 * incr; j2 += incr)
67         Объявляет — TensorUInt128<uint64_t, uint64_t> j(j1, j2);
68         Объявляет — uint128_t b = (static_cast<uint128_t>(j1) << 64) + static_cast<uint128_t>(j2);
69         Объявляет — TensorUInt128<uint64_t, uint64_t> actual = i - j;
70         Объявляет — uint128_t expected = a - b;
71         Вызывает VERIFY_EQUAL(actual, expected)
```

<a id="sym-1807101"></a>

## test_mul

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_uint128.cpp, строка 78 · function

```
void test_mul()
```

AST · строки 78–95

```
79 Объявляет — uint64_t incr = internal::random<uint64_t>(1, 9999999999);
80 Цикл — for (uint64_t i1 = 0; i1 < 100; ++i1)
81   Цикл — for (uint64_t i2 = 1; i2 < 100 * incr; i2 += incr)
82     Объявляет — TensorUInt128<uint64_t, uint64_t> i(i1, i2);
83     Объявляет — uint128_t a = (static_cast<uint128_t>(i1) << 64) + static_cast<uint128_t>(i2);
84     Цикл — for (uint64_t j1 = 0; j1 < 100; ++j1)
85       Цикл — for (uint64_t j2 = 1; j2 < 100 * incr; j2 += incr)
86         Объявляет — TensorUInt128<uint64_t, uint64_t> j(j1, j2);
87         Объявляет — uint128_t b = (static_cast<uint128_t>(j1) << 64) + static_cast<uint128_t>(j2);
88         Объявляет — TensorUInt128<uint64_t, uint64_t> actual = i * j;
89         Объявляет — uint128_t expected = a * b;
90         Вызывает VERIFY_EQUAL(actual, expected)
```

<a id="sym-1807102"></a>

## test_div

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_uint128.cpp, строка 97 · function

```
void test_div()
```

AST · строки 97–114

```
98 Объявляет — uint64_t incr = internal::random<uint64_t>(1, 9999999999);
99 Цикл — for (uint64_t i1 = 0; i1 < 100; ++i1)
100   Цикл — for (uint64_t i2 = 1; i2 < 100 * incr; i2 += incr)
101     Объявляет — TensorUInt128<uint64_t, uint64_t> i(i1, i2);
102     Объявляет — uint128_t a = (static_cast<uint128_t>(i1) << 64) + static_cast<uint128_t>(i2);
103     Цикл — for (uint64_t j1 = 0; j1 < 100; ++j1)
104       Цикл — for (uint64_t j2 = 1; j2 < 100 * incr; j2 += incr)
105         Объявляет — TensorUInt128<uint64_t, uint64_t> j(j1, j2);
106         Объявляет — uint128_t b = (static_cast<uint128_t>(j1) << 64) + static_cast<uint128_t>(j2);
107         Объявляет — TensorUInt128<uint64_t, uint64_t> actual = i / j;
108         Объявляет — uint128_t expected = a / b;
109         Вызывает VERIFY_EQUAL(actual, expected)
```

<a id="sym-1807103"></a>

## test_misc1

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_uint128.cpp, строка 116 · function

```
void test_misc1()
```

AST · строки 116–129

```
117 Объявляет — uint64_t incr = internal::random<uint64_t>(1, 9999999999);
118 Цикл — for (uint64_t i2 = 1; i2 < 100 * incr; i2 += incr)
119   Объявляет — TensorUInt128<static_val<0>, uint64_t> i(0, i2);
120   Объявляет — uint128_t a = static_cast<uint128_t>(i2);
121   Цикл — for (uint64_t j2 = 1; j2 < 100 * incr; j2 += incr)
122     Объявляет — TensorUInt128<static_val<0>, uint64_t> j(0, j2);
123     Объявляет — uint128_t b = static_cast<uint128_t>(j2);
124     Объявляет — uint64_t actual = (i * j).upper();
125     Объявляет — uint64_t expected = (a * b) >> 64;
126     Вызывает VERIFY_IS_EQUAL(actual, expected)
```

<a id="sym-1807104"></a>

## test_misc2

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_uint128.cpp, строка 131 · function

```
void test_misc2()
```

AST · строки 131–143

```
132 Объявляет — int64_t incr = internal::random<int64_t>(1, 100);
133 Цикл — for (int64_t log_div = 0; log_div < 63; ++log_div)
134   Цикл — for (int64_t divider = 1; divider <= 1000000 * incr; divider += incr)
135     Объявляет — uint64_t expected = (static_cast<uint128_t>(1) << (64+log_div)) / static_cast<uint128_t>(divider) - (static_cast<uint128_t>(1) << 64) + 1;
136     Объявляет — uint64_t shift = 1ULL << log_div;
138     Объявляет — TensorUInt128<uint64_t, uint64_t> result = (TensorUInt128<uint64_t, static_val<0> >(shift, 0) / TensorUInt128<static_val<0>, uint64_t>(divider) - TensorUInt128<static_val<1>, static_val<0> >(1, 0) + TensorUInt128<static_val<0>, static_val<1> >(1));
139     Объявляет — uint64_t actual = static_cast<uint64_t>(result);
140     Вызывает VERIFY_IS_EQUAL(actual, expected)
```

<a id="sym-1807105"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_uint128.cpp, строка 147 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_uint128)
```

AST · строки 147–160

```
149 Ветка препроцессора — #ifdef EIGEN_NO_INT128
151   Завершает вызов без значения
152   Ветка препроцессора — #else
153     Вызывает CALL_SUBTEST_1(test_add())
154     Вызывает CALL_SUBTEST_2(test_sub())
155     Вызывает CALL_SUBTEST_3(test_mul())
156     Вызывает CALL_SUBTEST_4(test_div())
157     Вызывает CALL_SUBTEST_5(test_misc1())
158     Вызывает CALL_SUBTEST_6(test_misc2())
```

<a id="sym-1807106"></a>

## test_single_voxel_patch

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_volume_patch.cpp, строка 7 · function

```
void test_single_voxel_patch()
```

AST · строки 7–36

```
9 Объявляет — Tensor<float, 5> tensor(4,2,3,5,7);
10 Вызывает tensor.setRandom()
11 Объявляет — Tensor<float, 5, RowMajor> tensor_row_major = tensor.swap_layout();
13 Объявляет — Tensor<float, 6> single_voxel_patch;
14 Записывает в single_voxel_patch значение tensor.extract_volume_patches(1, 1, 1)
15 Вызывает VERIFY_IS_EQUAL(single_voxel_patch.dimension(0), 4)
16 Вызывает VERIFY_IS_EQUAL(single_voxel_patch.dimension(1), 1)
17 Вызывает VERIFY_IS_EQUAL(single_voxel_patch.dimension(2), 1)
18 Вызывает VERIFY_IS_EQUAL(single_voxel_patch.dimension(3), 1)
19 Вызывает VERIFY_IS_EQUAL(single_voxel_patch.dimension(4), 2 * 3 * 5)
20 Вызывает VERIFY_IS_EQUAL(single_voxel_patch.dimension(5), 7)
22 Объявляет — Tensor<float, 6, RowMajor> single_voxel_patch_row_major;
23 Записывает в single_voxel_patch_row_major значение tensor_row_major.extract_volume_patches(1, 1, 1)
24 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(0), 7)
25 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(1), 2 * 3 * 5)
26 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(2), 1)
27 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(3), 1)
28 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(4), 1)
29 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(5), 4)
31 Цикл — for (int i = 0; i < tensor.size(); ++i)
32   Вызывает VERIFY_IS_EQUAL(tensor.data()[i], single_voxel_patch.data()[i])
33   Вызывает VERIFY_IS_EQUAL(tensor_row_major.data()[i], single_voxel_patch_row_major.data()[i])
34   Вызывает VERIFY_IS_EQUAL(tensor.data()[i], tensor_row_major.data()[i])
```

<a id="sym-1807107"></a>

## test_entire_volume_patch

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_volume_patch.cpp, строка 39 · function

```
void test_entire_volume_patch()
```

AST · строки 39–106

```
41 Объявляет — const int depth = 4;
42 Объявляет — const int patch_z = 2;
43 Объявляет — const int patch_y = 3;
44 Объявляет — const int patch_x = 5;
45 Объявляет — const int batch = 7;
47 Объявляет — Tensor<float, 5> tensor(depth, patch_z, patch_y, patch_x, batch);
48 Вызывает tensor.setRandom()
49 Объявляет — Tensor<float, 5, RowMajor> tensor_row_major = tensor.swap_layout();
51 Объявляет — Tensor<float, 6> entire_volume_patch;
52 Записывает в entire_volume_patch значение tensor.extract_volume_patches(patch_z, patch_y, patch_x)
53 Вызывает VERIFY_IS_EQUAL(entire_volume_patch.dimension(0), depth)
54 Вызывает VERIFY_IS_EQUAL(entire_volume_patch.dimension(1), patch_z)
55 Вызывает VERIFY_IS_EQUAL(entire_volume_patch.dimension(2), patch_y)
56 Вызывает VERIFY_IS_EQUAL(entire_volume_patch.dimension(3), patch_x)
57 Вызывает VERIFY_IS_EQUAL(entire_volume_patch.dimension(4), patch_z * patch_y * patch_x)
58 Вызывает VERIFY_IS_EQUAL(entire_volume_patch.dimension(5), batch)
60 Объявляет — Tensor<float, 6, RowMajor> entire_volume_patch_row_major;
61 Записывает в entire_volume_patch_row_major значение tensor_row_major.extract_volume_patches(patch_z, patch_y, patch_x)
62 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(0), batch)
63 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(1), patch_z * patch_y * patch_x)
64 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(2), patch_x)
65 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(3), patch_y)
66 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(4), patch_z)
67 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(5), depth)
69 Объявляет — const int dz = patch_z - 1;
70 Объявляет — const int dy = patch_y - 1;
71 Объявляет — const int dx = patch_x - 1;
73 Объявляет — const int forward_pad_z = dz / 2;
74 Объявляет — const int forward_pad_y = dy / 2;
75 Объявляет — const int forward_pad_x = dx / 2;
77 Цикл — for (int pz = 0; pz < patch_z; pz++)
78   Цикл — for (int py = 0; py < patch_y; py++)
79     Цикл — for (int px = 0; px < patch_x; px++)
80       Объявляет — const int patchId = pz + patch_z * (py + px * patch_y);
81       Цикл — for (int z = 0; z < patch_z; z++)
82         Цикл — for (int y = 0; y < patch_y; y++)
83           Цикл — for (int x = 0; x < patch_x; x++)
84             Цикл — for (int b = 0; b < batch; b++)
85               Цикл — for (int d = 0; d < depth; d++)
86                 Объявляет — float expected = 0.0f;
87                 Объявляет — float expected_row_major = 0.0f;
88                 Объявляет — const int eff_z = z - forward_pad_z + pz;
89                 Объявляет — const int eff_y = y - forward_pad_y + py;
90                 Объявляет — const int eff_x = x - forward_pad_x + px;
91                 Если (eff_z >= 0 && eff_y >= 0 && eff_x >= 0 && eff_z < patch_z && eff_y < patch_y && eff_x < patch_x)
93                   Записывает в expected значение tensor(d, eff_z, eff_y, eff_x, b)
94                   Записывает в expected_row_major значение tensor_row_major(b, eff_x, eff_y, eff_z, d)
96                 Вызывает VERIFY_IS_EQUAL(entire_volume_patch(d, z, y, x, patchId, b), expected)
97                 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major(b, patchId, x, y, z, d), expected_row_major)
```

<a id="sym-1807108"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_volume_patch.cpp, строка 108 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_volume_patch)
```

AST · строки 108–112

```
110 Вызывает CALL_SUBTEST(test_single_voxel_patch())
111 Вызывает CALL_SUBTEST(test_entire_volume_patch())
```

<a id="sym-1807109"></a>

## test_single_voxel_patch_sycl

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_volume_patch_sycl.cpp, строка 27 · function

```
void test_single_voxel_patch_sycl(const Eigen::SyclDevice & sycl_device)
```

AST · строки 27–95

```
30 Объявляет — IndexType sizeDim0 = 4;
31 Объявляет — IndexType sizeDim1 = 2;
32 Объявляет — IndexType sizeDim2 = 3;
33 Объявляет — IndexType sizeDim3 = 5;
34 Объявляет — IndexType sizeDim4 = 7;
35 Объявляет — array<IndexType, 5> tensorColMajorRange = {{sizeDim0, sizeDim1, sizeDim2, sizeDim3, sizeDim4}};
36 Объявляет — array<IndexType, 5> tensorRowMajorRange = {{sizeDim4, sizeDim3, sizeDim2, sizeDim1, sizeDim0}};
37 Объявляет — Tensor<DataType, 5, DataLayout,IndexType> tensor_col_major(tensorColMajorRange);
38 Объявляет — Tensor<DataType, 5, RowMajor,IndexType> tensor_row_major(tensorRowMajorRange);
39 Вызывает tensor_col_major.setRandom()
42 Объявляет — DataType* gpu_data_col_major = static_cast<DataType*>(sycl_device.allocate(tensor_col_major.size()*sizeof(DataType)));
43 Объявляет — DataType* gpu_data_row_major = static_cast<DataType*>(sycl_device.allocate(tensor_row_major.size()*sizeof(DataType)));
44 Объявляет — TensorMap<Tensor<DataType, 5, ColMajor, IndexType>> gpu_col_major(gpu_data_col_major, tensorColMajorRange);
45 Объявляет — TensorMap<Tensor<DataType, 5, RowMajor, IndexType>> gpu_row_major(gpu_data_row_major, tensorRowMajorRange);
47 Вызывает sycl_device.memcpyHostToDevice(gpu_data_col_major, tensor_col_major.data(),(tensor_col_major.size())*sizeof(DataType))
48 Записывает в gpu_row_major.device(sycl_device) значение gpu_col_major.swap_layout()
52 Объявляет — array<IndexType, 6> patchColMajorTensorRange={{sizeDim0,1, 1, 1, sizeDim1*sizeDim2*sizeDim3, sizeDim4}};
53 Объявляет — Tensor<DataType, 6, DataLayout,IndexType> single_voxel_patch_col_major(patchColMajorTensorRange);
54 Объявляет — size_t patchTensorBuffSize =single_voxel_patch_col_major.size()*sizeof(DataType);
55 Объявляет — DataType* gpu_data_single_voxel_patch_col_major = static_cast<DataType*>(sycl_device.allocate(patchTensorBuffSize));
56 Объявляет — TensorMap<Tensor<DataType, 6, DataLayout,IndexType>> gpu_single_voxel_patch_col_major(gpu_data_single_voxel_patch_col_major, patchColMajorTensorRange);
57 Записывает в gpu_single_voxel_patch_col_major.device(sycl_device) значение gpu_col_major.extract_volume_patches(1, 1, 1)
58 Вызывает sycl_device.memcpyDeviceToHost(single_voxel_patch_col_major.data(), gpu_data_single_voxel_patch_col_major, patchTensorBuffSize)
61 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_col_major.dimension(0), 4)
62 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_col_major.dimension(1), 1)
63 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_col_major.dimension(2), 1)
64 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_col_major.dimension(3), 1)
65 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_col_major.dimension(4), 2 * 3 * 5)
66 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_col_major.dimension(5), 7)
68 Объявляет — array<IndexType, 6> patchRowMajorTensorRange={{sizeDim4, sizeDim1*sizeDim2*sizeDim3, 1, 1, 1, sizeDim0}};
69 Объявляет — Tensor<DataType, 6, RowMajor,IndexType> single_voxel_patch_row_major(patchRowMajorTensorRange);
70 Записывает в patchTensorBuffSize значение single_voxel_patch_row_major.size()*sizeof(DataType)
71 Объявляет — DataType* gpu_data_single_voxel_patch_row_major = static_cast<DataType*>(sycl_device.allocate(patchTensorBuffSize));
72 Объявляет — TensorMap<Tensor<DataType, 6, RowMajor,IndexType>> gpu_single_voxel_patch_row_major(gpu_data_single_voxel_patch_row_major, patchRowMajorTensorRange);
73 Записывает в gpu_single_voxel_patch_row_major.device(sycl_device) значение gpu_row_major.extract_volume_patches(1, 1, 1)
74 Вызывает sycl_device.memcpyDeviceToHost(single_voxel_patch_row_major.data(), gpu_data_single_voxel_patch_row_major, patchTensorBuffSize)
76 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(0), 7)
77 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(1), 2 * 3 * 5)
78 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(2), 1)
79 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(3), 1)
80 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(4), 1)
81 Вызывает VERIFY_IS_EQUAL(single_voxel_patch_row_major.dimension(5), 4)
83 Вызывает sycl_device.memcpyDeviceToHost(tensor_row_major.data(), gpu_data_row_major, (tensor_col_major.size())*sizeof(DataType))
84 Цикл — for (IndexType i = 0; i < tensor_col_major.size(); ++i)
85   Вызывает VERIFY_IS_EQUAL(tensor_col_major.data()[i], single_voxel_patch_col_major.data()[i])
86   Вызывает VERIFY_IS_EQUAL(tensor_row_major.data()[i], single_voxel_patch_row_major.data()[i])
87   Вызывает VERIFY_IS_EQUAL(tensor_col_major.data()[i], tensor_row_major.data()[i])
91 Вызывает sycl_device.deallocate(gpu_data_col_major)
92 Вызывает sycl_device.deallocate(gpu_data_row_major)
93 Вызывает sycl_device.deallocate(gpu_data_single_voxel_patch_col_major)
94 Вызывает sycl_device.deallocate(gpu_data_single_voxel_patch_row_major)
```

<a id="sym-1807110"></a>

## test_entire_volume_patch_sycl

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_volume_patch_sycl.cpp, строка 98 · function

```
void test_entire_volume_patch_sycl(const Eigen::SyclDevice & sycl_device)
```

AST · строки 98–206

```
100 Объявляет — const int depth = 4;
101 Объявляет — const int patch_z = 2;
102 Объявляет — const int patch_y = 3;
103 Объявляет — const int patch_x = 5;
104 Объявляет — const int batch = 7;
106 Объявляет — array<IndexType, 5> tensorColMajorRange = {{depth, patch_z, patch_y, patch_x, batch}};
107 Объявляет — array<IndexType, 5> tensorRowMajorRange = {{batch, patch_x, patch_y, patch_z, depth}};
108 Объявляет — Tensor<DataType, 5, DataLayout,IndexType> tensor_col_major(tensorColMajorRange);
109 Объявляет — Tensor<DataType, 5, RowMajor,IndexType> tensor_row_major(tensorRowMajorRange);
110 Вызывает tensor_col_major.setRandom()
113 Объявляет — DataType* gpu_data_col_major = static_cast<DataType*>(sycl_device.allocate(tensor_col_major.size()*sizeof(DataType)));
114 Объявляет — DataType* gpu_data_row_major = static_cast<DataType*>(sycl_device.allocate(tensor_row_major.size()*sizeof(DataType)));
115 Объявляет — TensorMap<Tensor<DataType, 5, ColMajor, IndexType>> gpu_col_major(gpu_data_col_major, tensorColMajorRange);
116 Объявляет — TensorMap<Tensor<DataType, 5, RowMajor, IndexType>> gpu_row_major(gpu_data_row_major, tensorRowMajorRange);
118 Вызывает sycl_device.memcpyHostToDevice(gpu_data_col_major, tensor_col_major.data(),(tensor_col_major.size())*sizeof(DataType))
119 Записывает в gpu_row_major.device(sycl_device) значение gpu_col_major.swap_layout()
120 Вызывает sycl_device.memcpyDeviceToHost(tensor_row_major.data(), gpu_data_row_major, (tensor_col_major.size())*sizeof(DataType))
124 Объявляет — array<IndexType, 6> patchColMajorTensorRange={{depth,patch_z, patch_y, patch_x, patch_z*patch_y*patch_x, batch}};
125 Объявляет — Tensor<DataType, 6, DataLayout,IndexType> entire_volume_patch_col_major(patchColMajorTensorRange);
126 Объявляет — size_t patchTensorBuffSize =entire_volume_patch_col_major.size()*sizeof(DataType);
127 Объявляет — DataType* gpu_data_entire_volume_patch_col_major = static_cast<DataType*>(sycl_device.allocate(patchTensorBuffSize));
128 Объявляет — TensorMap<Tensor<DataType, 6, DataLayout,IndexType>> gpu_entire_volume_patch_col_major(gpu_data_entire_volume_patch_col_major, patchColMajorTensorRange);
129 Записывает в gpu_entire_volume_patch_col_major.device(sycl_device) значение gpu_col_major.extract_volume_patches(patch_z, patch_y, patch_x)
130 Вызывает sycl_device.memcpyDeviceToHost(entire_volume_patch_col_major.data(), gpu_data_entire_volume_patch_col_major, patchTensorBuffSize)
139 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_col_major.dimension(0), depth)
140 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_col_major.dimension(1), patch_z)
141 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_col_major.dimension(2), patch_y)
142 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_col_major.dimension(3), patch_x)
143 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_col_major.dimension(4), patch_z * patch_y * patch_x)
144 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_col_major.dimension(5), batch)
149 Объявляет — array<IndexType, 6> patchRowMajorTensorRange={{batch,patch_z*patch_y*patch_x, patch_x, patch_y, patch_z, depth}};
150 Объявляет — Tensor<DataType, 6, RowMajor,IndexType> entire_volume_patch_row_major(patchRowMajorTensorRange);
151 Записывает в patchTensorBuffSize значение entire_volume_patch_row_major.size()*sizeof(DataType)
152 Объявляет — DataType* gpu_data_entire_volume_patch_row_major = static_cast<DataType*>(sycl_device.allocate(patchTensorBuffSize));
153 Объявляет — TensorMap<Tensor<DataType, 6, RowMajor,IndexType>> gpu_entire_volume_patch_row_major(gpu_data_entire_volume_patch_row_major, patchRowMajorTensorRange);
154 Записывает в gpu_entire_volume_patch_row_major.device(sycl_device) значение gpu_row_major.extract_volume_patches(patch_z, patch_y, patch_x)
155 Вызывает sycl_device.memcpyDeviceToHost(entire_volume_patch_row_major.data(), gpu_data_entire_volume_patch_row_major, patchTensorBuffSize)
158 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(0), batch)
159 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(1), patch_z * patch_y * patch_x)
160 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(2), patch_x)
161 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(3), patch_y)
162 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(4), patch_z)
163 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major.dimension(5), depth)
165 Объявляет — const int dz = patch_z - 1;
166 Объявляет — const int dy = patch_y - 1;
167 Объявляет — const int dx = patch_x - 1;
169 Объявляет — const int forward_pad_z = dz / 2;
170 Объявляет — const int forward_pad_y = dy / 2;
171 Объявляет — const int forward_pad_x = dx / 2;
173 Цикл — for (int pz = 0; pz < patch_z; pz++)
174   Цикл — for (int py = 0; py < patch_y; py++)
175     Цикл — for (int px = 0; px < patch_x; px++)
176       Объявляет — const int patchId = pz + patch_z * (py + px * patch_y);
177       Цикл — for (int z = 0; z < patch_z; z++)
178         Цикл — for (int y = 0; y < patch_y; y++)
179           Цикл — for (int x = 0; x < patch_x; x++)
180             Цикл — for (int b = 0; b < batch; b++)
181               Цикл — for (int d = 0; d < depth; d++)
182                 Объявляет — float expected = 0.0f;
183                 Объявляет — float expected_row_major = 0.0f;
184                 Объявляет — const int eff_z = z - forward_pad_z + pz;
185                 Объявляет — const int eff_y = y - forward_pad_y + py;
186                 Объявляет — const int eff_x = x - forward_pad_x + px;
187                 Если (eff_z >= 0 && eff_y >= 0 && eff_x >= 0 && eff_z < patch_z && eff_y < patch_y && eff_x < patch_x)
189                   Записывает в expected значение tensor_col_major(d, eff_z, eff_y, eff_x, b)
190                   Записывает в expected_row_major значение tensor_row_major(b, eff_x, eff_y, eff_z, d)
192                 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_col_major(d, z, y, x, patchId, b), expected)
193                 Вызывает VERIFY_IS_EQUAL(entire_volume_patch_row_major(b, patchId, x, y, z, d), expected_row_major)
202 Вызывает sycl_device.deallocate(gpu_data_col_major)
203 Вызывает sycl_device.deallocate(gpu_data_row_major)
204 Вызывает sycl_device.deallocate(gpu_data_entire_volume_patch_col_major)
205 Вызывает sycl_device.deallocate(gpu_data_entire_volume_patch_row_major)
```

<a id="sym-1807111"></a>

## sycl_tensor_volume_patch_test_per_device

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_volume_patch_sycl.cpp, строка 210 · function

```
void sycl_tensor_volume_patch_test_per_device(dev_Selector s)
```

AST · строки 210–216

```
211 Объявляет — QueueInterface queueInterface(s);
212 Объявляет — auto sycl_device = Eigen::SyclDevice(&queueInterface);
213 Операция — std::cout << "Running on " << s.template get_info<cl::sycl::info::device::name>() << std::endl
214 Вызывает test_single_voxel_patch_sycl<DataType, int64_t>(sycl_device)
215 Вызывает test_entire_volume_patch_sycl<DataType, int64_t>(sycl_device)
```

<a id="sym-1807112"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/cxx11_tensor_volume_patch_sycl.cpp, строка 217 · function

```
EIGEN_DECLARE_TEST(cxx11_tensor_volume_patch_sycl)
```

AST · строки 217–222

```
219 Перебор — for (const auto& device :Eigen::get_sycl_supported_devices())
220   Вызывает CALL_SUBTEST(sycl_tensor_volume_patch_test_per_device<float>(device))
```

<a id="sym-1807113"></a>

## test_dgmres_T

Source/ThirdParty/Eigen/unsupported/test/dgmres.cpp, строка 14 · function

```
void test_dgmres_T()
```

AST · строки 14–25

```
16 Объявляет — DGMRES<SparseMatrix<T>, DiagonalPreconditioner<T> > dgmres_colmajor_diag;
17 Объявляет — DGMRES<SparseMatrix<T>, IdentityPreconditioner > dgmres_colmajor_I;
18 Объявляет — DGMRES<SparseMatrix<T>, IncompleteLUT<T> > dgmres_colmajor_ilut;
21 Вызывает CALL_SUBTEST( check_sparse_square_solving(dgmres_colmajor_diag) )
23 Вызывает CALL_SUBTEST( check_sparse_square_solving(dgmres_colmajor_ilut) )
```

<a id="sym-1807114"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/dgmres.cpp, строка 27 · function

```
EIGEN_DECLARE_TEST(dgmres)
```

AST · строки 27–31

```
29 Вызывает CALL_SUBTEST_1(test_dgmres_T<double>())
30 Вызывает CALL_SUBTEST_2(test_dgmres_T<std::complex<double> >())
```

<a id="sym-1807115"></a>

## foo

Source/ThirdParty/Eigen/unsupported/test/forward_adolc.cpp, строка 17 · function

```
EIGEN_DONT_INLINE typename Vector::Scalar foo(const Vector & p)
```

Границы Ctags · строки 17–21

```
19 Операция — typedef typename Vector::Scalar Scalar;
20 Возвращает (p-Vector(Scalar(-1),Scalar(1.))).norm() + (p.array().sqrt().abs() * p.array().sin()).sum() + p.dot(p)
```

<a id="sym-1807116"></a>

## TestFunc1::TestFunc1

Source/ThirdParty/Eigen/unsupported/test/forward_adolc.cpp, строка 37 · function

```
TestFunc1::TestFunc1()
```

AST · строки 37–37

```
37 Инициализирует — : m_inputs(InputsAtCompileTime), m_values(ValuesAtCompileTime)
37 Пустое тело функции.
```

<a id="sym-1807117"></a>

## TestFunc1::TestFunc1

Source/ThirdParty/Eigen/unsupported/test/forward_adolc.cpp, строка 38 · function

```
TestFunc1::TestFunc1(int inputs_,int values_)
```

AST · строки 38–38

```
38 Инициализирует — : m_inputs(inputs_), m_values(values_)
38 Пустое тело функции.
```

<a id="sym-1807118"></a>

## TestFunc1::inputs

Source/ThirdParty/Eigen/unsupported/test/forward_adolc.cpp, строка 40 · function

```
int TestFunc1::inputs() const
```

AST · строки 40–40

```
40 Возвращает m_inputs
```

<a id="sym-1807119"></a>

## TestFunc1::values

Source/ThirdParty/Eigen/unsupported/test/forward_adolc.cpp, строка 41 · function

```
int TestFunc1::values() const
```

AST · строки 41–41

```
41 Возвращает m_values
```

<a id="sym-1807120"></a>

## TestFunc1::operator () 

Source/ThirdParty/Eigen/unsupported/test/forward_adolc.cpp, строка 44 · function

```
void TestFunc1::operator () (const Matrix<T,InputsAtCompileTime,1> & x,Matrix<T,ValuesAtCompileTime,1> * _v) const
```

AST · строки 44–61

```
46 Объявляет — Matrix<T,ValuesAtCompileTime,1>& v = *_v;
48 Записывает в v[0] значение 2 * x[0] * x[0] + x[0] * x[1]
49 Записывает в v[1] значение 3 * x[1] * x[0] + 0.5 * x[1] * x[1]
50 Если (inputs()>2)
52   Обновляет v[0] операцией += с 0.5 * x[2]
53   Обновляет v[1] операцией += с x[2]
55 Если (values()>2)
57   Записывает в v[2] значение 3 * x[1] * x[0] * x[0]
59 Если (inputs()>2 && values()>2)
60   Обновляет v[2] операцией *= с x[2]
```

<a id="sym-1807121"></a>

## TestFunc1::operator () 

Source/ThirdParty/Eigen/unsupported/test/forward_adolc.cpp, строка 63 · function

```
void TestFunc1::operator () (const InputType & x,ValueType * v,JacobianType * _j) const
```

AST · строки 63–96

```
65 Вызывает (*this)(x, v)
67 Если (_j)
69   Объявляет — JacobianType& j = *_j;
71   Записывает в j(0,0) значение 4 * x[0] + x[1]
72   Записывает в j(1,0) значение 3 * x[1]
74   Записывает в j(0,1) значение x[0]
75   Записывает в j(1,1) значение 3 * x[0] + 2 * 0.5 * x[1]
77   Если (inputs()>2)
79     Записывает в j(0,2) значение 0.5
80     Записывает в j(1,2) значение 1
82   Если (values()>2)
84     Записывает в j(2,0) значение 3 * x[1] * 2 * x[0]
85     Записывает в j(2,1) значение 3 * x[0] * x[0]
87   Если (inputs()>2 && values()>2)
89     Обновляет j(2,0) операцией *= с x[2]
90     Обновляет j(2,1) операцией *= с x[2]
92     Записывает в j(2,2) значение 3 * x[1] * x[0] * x[0]
93     Записывает в j(2,2) значение 3 * x[1] * x[0] * x[0]
```

<a id="sym-1807122"></a>

## adolc_forward_jacobian

Source/ThirdParty/Eigen/unsupported/test/forward_adolc.cpp, строка 99 · function

```
void adolc_forward_jacobian(const Func & f)
```

AST · строки 99–120

```
101 Объявляет — typename Func::InputType x = Func::InputType::Random(f.inputs());
102 Объявляет — typename Func::ValueType y(f.values()), yref(f.values());
103 Объявляет — typename Func::JacobianType j(f.values(),f.inputs()), jref(f.values(),f.inputs());
105 Вызывает jref.setZero()
106 Вызывает yref.setZero()
107 Вызывает f(x,&yref,&jref)
111 Вызывает j.setZero()
112 Вызывает y.setZero()
113 Объявляет — AdolcForwardJacobian<Func> autoj(f);
114 Вызывает autoj(x, &y, &j)
118 Вызывает VERIFY_IS_APPROX(y, yref)
119 Вызывает VERIFY_IS_APPROX(j, jref)
```

<a id="sym-1807123"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/forward_adolc.cpp, строка 122 · function

```
EIGEN_DECLARE_TEST(forward_adolc)
```

AST · строки 122–141

```
124 Вызывает adtl::setNumDir(NUMBER_DIRECTIONS)
126 Цикл — for(int i = 0; i < g_repeat; i++)
127   Вызывает CALL_SUBTEST(( adolc_forward_jacobian(TestFunc1<double,2,2>()) ))
128   Вызывает CALL_SUBTEST(( adolc_forward_jacobian(TestFunc1<double,2,3>()) ))
129   Вызывает CALL_SUBTEST(( adolc_forward_jacobian(TestFunc1<double,3,2>()) ))
130   Вызывает CALL_SUBTEST(( adolc_forward_jacobian(TestFunc1<double,3,3>()) ))
131   Вызывает CALL_SUBTEST(( adolc_forward_jacobian(TestFunc1<double>(3,3)) ))
136 Объявляет — Matrix<adtl::adouble,2,1> x;
137 Вызывает foo(x)
138 Объявляет — Matrix<adtl::adouble,Dynamic,Dynamic> A(4,4);
138 Операция — ;
139 Вызывает A.selfadjointView<Lower>().eigenvalues()
```

<a id="sym-1807124"></a>

## test_gmres_T

Source/ThirdParty/Eigen/unsupported/test/gmres.cpp, строка 14 · function

```
void test_gmres_T()
```

AST · строки 14–25

```
16 Объявляет — GMRES<SparseMatrix<T>, DiagonalPreconditioner<T> > gmres_colmajor_diag;
17 Объявляет — GMRES<SparseMatrix<T>, IdentityPreconditioner > gmres_colmajor_I;
18 Объявляет — GMRES<SparseMatrix<T>, IncompleteLUT<T> > gmres_colmajor_ilut;
21 Вызывает CALL_SUBTEST( check_sparse_square_solving(gmres_colmajor_diag) )
23 Вызывает CALL_SUBTEST( check_sparse_square_solving(gmres_colmajor_ilut) )
```

<a id="sym-1807125"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/gmres.cpp, строка 27 · function

```
EIGEN_DECLARE_TEST(gmres)
```

AST · строки 27–31

```
29 Вызывает CALL_SUBTEST_1(test_gmres_T<double>())
30 Вызывает CALL_SUBTEST_2(test_gmres_T<std::complex<double> >())
```

<a id="sym-1807126"></a>

## test_idrs_T

Source/ThirdParty/Eigen/unsupported/test/idrs.cpp, строка 14 · function

```
void test_idrs_T()
```

AST · строки 14–21

```
16 Объявляет — IDRS<SparseMatrix<T>, DiagonalPreconditioner<T> > idrs_colmajor_diag;
17 Объявляет — IDRS<SparseMatrix<T>, IncompleteLUT<T> > idrs_colmajor_ilut;
19 Вызывает CALL_SUBTEST( check_sparse_square_solving(idrs_colmajor_diag) )
20 Вызывает CALL_SUBTEST( check_sparse_square_solving(idrs_colmajor_ilut) )
```

<a id="sym-1807127"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/idrs.cpp, строка 23 · function

```
EIGEN_DECLARE_TEST(idrs)
```

AST · строки 23–27

```
25 Вызывает CALL_SUBTEST_1(test_idrs_T<double>())
26 Вызывает CALL_SUBTEST_2(test_idrs_T<std::complex<double> >())
```

<a id="sym-1807128"></a>

## check_dimension

Source/ThirdParty/Eigen/unsupported/test/kronecker_product.cpp, строка 20 · function

```
void check_dimension(const MatrixType & ab,const int rows,const int cols)
```

AST · строки 20–24

```
22 Вызывает VERIFY_IS_EQUAL(ab.rows(), rows)
23 Вызывает VERIFY_IS_EQUAL(ab.cols(), cols)
```

<a id="sym-1807129"></a>

## check_kronecker_product

Source/ThirdParty/Eigen/unsupported/test/kronecker_product.cpp, строка 28 · function

```
void check_kronecker_product(const MatrixType & ab)
```

AST · строки 28–69

```
30 Вызывает VERIFY_IS_EQUAL(ab.rows(), 6)
31 Вызывает VERIFY_IS_EQUAL(ab.cols(), 6)
32 Вызывает VERIFY_IS_EQUAL(ab.nonZeros(), 36)
33 Вызывает VERIFY_IS_APPROX(ab.coeff(0,0), -0.4017367630386106)
34 Вызывает VERIFY_IS_APPROX(ab.coeff(0,1), 0.1056863433932735)
35 Вызывает VERIFY_IS_APPROX(ab.coeff(0,2), -0.7255206194554212)
36 Вызывает VERIFY_IS_APPROX(ab.coeff(0,3), 0.1908653336744706)
37 Вызывает VERIFY_IS_APPROX(ab.coeff(0,4), 0.350864567234111)
38 Вызывает VERIFY_IS_APPROX(ab.coeff(0,5), -0.0923032108308013)
39 Вызывает VERIFY_IS_APPROX(ab.coeff(1,0), 0.415417514804677)
40 Вызывает VERIFY_IS_APPROX(ab.coeff(1,1), -0.2369227701722048)
41 Вызывает VERIFY_IS_APPROX(ab.coeff(1,2), 0.7502275131458511)
42 Вызывает VERIFY_IS_APPROX(ab.coeff(1,3), -0.4278731019742696)
43 Вызывает VERIFY_IS_APPROX(ab.coeff(1,4), -0.3628129162264507)
44 Вызывает VERIFY_IS_APPROX(ab.coeff(1,5), 0.2069210808481275)
45 Вызывает VERIFY_IS_APPROX(ab.coeff(2,0), 0.05465890160863986)
46 Вызывает VERIFY_IS_APPROX(ab.coeff(2,1), -0.2634092511419858)
47 Вызывает VERIFY_IS_APPROX(ab.coeff(2,2), 0.09871180285793758)
48 Вызывает VERIFY_IS_APPROX(ab.coeff(2,3), -0.4757066334017702)
49 Вызывает VERIFY_IS_APPROX(ab.coeff(2,4), -0.04773740823058334)
50 Вызывает VERIFY_IS_APPROX(ab.coeff(2,5), 0.2300535609645254)
51 Вызывает VERIFY_IS_APPROX(ab.coeff(3,0), -0.8172945853260133)
52 Вызывает VERIFY_IS_APPROX(ab.coeff(3,1), 0.2150086428359221)
53 Вызывает VERIFY_IS_APPROX(ab.coeff(3,2), 0.5825113847292743)
54 Вызывает VERIFY_IS_APPROX(ab.coeff(3,3), -0.1532433770097174)
55 Вызывает VERIFY_IS_APPROX(ab.coeff(3,4), -0.329383387282399)
56 Вызывает VERIFY_IS_APPROX(ab.coeff(3,5), 0.08665207912033064)
57 Вызывает VERIFY_IS_APPROX(ab.coeff(4,0), 0.8451267514863225)
58 Вызывает VERIFY_IS_APPROX(ab.coeff(4,1), -0.481996458918977)
59 Вызывает VERIFY_IS_APPROX(ab.coeff(4,2), -0.6023482390791535)
60 Вызывает VERIFY_IS_APPROX(ab.coeff(4,3), 0.3435339347164565)
61 Вызывает VERIFY_IS_APPROX(ab.coeff(4,4), 0.3406002157428891)
62 Вызывает VERIFY_IS_APPROX(ab.coeff(4,5), -0.1942526344200915)
63 Вызывает VERIFY_IS_APPROX(ab.coeff(5,0), 0.1111982482925399)
64 Вызывает VERIFY_IS_APPROX(ab.coeff(5,1), -0.5358806424754169)
65 Вызывает VERIFY_IS_APPROX(ab.coeff(5,2), -0.07925446559335647)
66 Вызывает VERIFY_IS_APPROX(ab.coeff(5,3), 0.3819388757769038)
67 Вызывает VERIFY_IS_APPROX(ab.coeff(5,4), 0.04481475387219876)
68 Вызывает VERIFY_IS_APPROX(ab.coeff(5,5), -0.2159688616158057)
```

<a id="sym-1807130"></a>

## check_sparse_kronecker_product

Source/ThirdParty/Eigen/unsupported/test/kronecker_product.cpp, строка 73 · function

```
void check_sparse_kronecker_product(const MatrixType & ab)
```

AST · строки 73–84

```
75 Вызывает VERIFY_IS_EQUAL(ab.rows(), 12)
76 Вызывает VERIFY_IS_EQUAL(ab.cols(), 10)
77 Вызывает VERIFY_IS_EQUAL(ab.nonZeros(), 3*2)
78 Вызывает VERIFY_IS_APPROX(ab.coeff(3,0), -0.04)
79 Вызывает VERIFY_IS_APPROX(ab.coeff(5,1), 0.05)
80 Вызывает VERIFY_IS_APPROX(ab.coeff(0,6), -0.08)
81 Вызывает VERIFY_IS_APPROX(ab.coeff(2,7), 0.10)
82 Вызывает VERIFY_IS_APPROX(ab.coeff(6,8), 0.12)
83 Вызывает VERIFY_IS_APPROX(ab.coeff(8,9), -0.15)
```

<a id="sym-1807131"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/kronecker_product.cpp, строка 87 · function

```
EIGEN_DECLARE_TEST(kronecker_product)
```

AST · строки 87–233

```
91 Объявляет — Matrix<double, 2, 3> DM_a;
92 Объявляет — SparseMatrix<double> SM_a(2,3);
93 Записывает в SM_a.insert(0,0) значение DM_a.coeffRef(0,0) = -0.4461540300782201
94 Записывает в SM_a.insert(0,1) значение DM_a.coeffRef(0,1) = -0.8057364375283049
95 Записывает в SM_a.insert(0,2) значение DM_a.coeffRef(0,2) = 0.3896572459516341
96 Записывает в SM_a.insert(1,0) значение DM_a.coeffRef(1,0) = -0.9076572187376921
97 Записывает в SM_a.insert(1,1) значение DM_a.coeffRef(1,1) = 0.6469156566545853
98 Записывает в SM_a.insert(1,2) значение DM_a.coeffRef(1,2) = -0.3658010398782789
100 Объявляет — MatrixXd DM_b(3,2);
101 Объявляет — SparseMatrix<double> SM_b(3,2);
102 Записывает в SM_b.insert(0,0) значение DM_b.coeffRef(0,0) = 0.9004440976767099
103 Записывает в SM_b.insert(0,1) значение DM_b.coeffRef(0,1) = -0.2368830858139832
104 Записывает в SM_b.insert(1,0) значение DM_b.coeffRef(1,0) = -0.9311078389941825
105 Записывает в SM_b.insert(1,1) значение DM_b.coeffRef(1,1) = 0.5310335762980047
106 Записывает в SM_b.insert(2,0) значение DM_b.coeffRef(2,0) = -0.1225112806872035
107 Записывает в SM_b.insert(2,1) значение DM_b.coeffRef(2,1) = 0.5903998022741264
109 Объявляет — SparseMatrix<double,RowMajor> SM_row_a(SM_a), SM_row_b(SM_b);
112 Объявляет — Matrix<double, 6, 6> DM_fix_ab = kroneckerProduct(DM_a.topLeftCorner<2,3>(),DM_b);
114 Вызывает CALL_SUBTEST(check_kronecker_product(DM_fix_ab))
115 Вызывает CALL_SUBTEST(check_kronecker_product(kroneckerProduct(DM_a.topLeftCorner<2,3>(),DM_b)))
117 Цикл — for(int i=0;i<DM_fix_ab.rows();++i)
118   Цикл — for(int j=0;j<DM_fix_ab.cols();++j)
119     Вызывает VERIFY_IS_APPROX(kroneckerProduct(DM_a,DM_b).coeff(i,j), DM_fix_ab(i,j))
122 Объявляет — MatrixXd DM_block_ab(10,15);
123 Записывает в DM_block_ab.block<6,6>(2,5) значение kroneckerProduct(DM_a,DM_b)
124 Вызывает CALL_SUBTEST(check_kronecker_product(DM_block_ab.block<6,6>(2,5)))
127 Объявляет — MatrixXd DM_ab = kroneckerProduct(DM_a,DM_b);
128 Вызывает CALL_SUBTEST(check_kronecker_product(DM_ab))
129 Вызывает CALL_SUBTEST(check_kronecker_product(kroneckerProduct(DM_a,DM_b)))
132 Объявляет — SparseMatrix<double> SM_ab = kroneckerProduct(SM_a,DM_b);
133 Вызывает CALL_SUBTEST(check_kronecker_product(SM_ab))
134 Объявляет — SparseMatrix<double,RowMajor> SM_ab2 = kroneckerProduct(SM_a,DM_b);
135 Вызывает CALL_SUBTEST(check_kronecker_product(SM_ab2))
136 Вызывает CALL_SUBTEST(check_kronecker_product(kroneckerProduct(SM_a,DM_b)))
139 Вызывает SM_ab.setZero()
140 Записывает в SM_ab.insert(0,0) значение 37.0
141 Записывает в SM_ab значение kroneckerProduct(DM_a,SM_b)
142 Вызывает CALL_SUBTEST(check_kronecker_product(SM_ab))
143 Вызывает SM_ab2.setZero()
144 Записывает в SM_ab2.insert(0,0) значение 37.0
145 Записывает в SM_ab2 значение kroneckerProduct(DM_a,SM_b)
146 Вызывает CALL_SUBTEST(check_kronecker_product(SM_ab2))
147 Вызывает CALL_SUBTEST(check_kronecker_product(kroneckerProduct(DM_a,SM_b)))
150 Вызывает SM_ab.resize(2,33)
151 Записывает в SM_ab.insert(0,0) значение 37.0
152 Записывает в SM_ab значение kroneckerProduct(SM_a,SM_b)
153 Вызывает CALL_SUBTEST(check_kronecker_product(SM_ab))
154 Вызывает SM_ab2.resize(5,11)
155 Записывает в SM_ab2.insert(0,0) значение 37.0
156 Записывает в SM_ab2 значение kroneckerProduct(SM_a,SM_b)
157 Вызывает CALL_SUBTEST(check_kronecker_product(SM_ab2))
158 Вызывает CALL_SUBTEST(check_kronecker_product(kroneckerProduct(SM_a,SM_b)))
161 Вызывает SM_a.resize(4,5)
162 Вызывает SM_b.resize(3,2)
163 Вызывает SM_a.resizeNonZeros(0)
164 Вызывает SM_b.resizeNonZeros(0)
165 Записывает в SM_a.insert(1,0) значение -0.1
166 Записывает в SM_a.insert(0,3) значение -0.2
167 Записывает в SM_a.insert(2,4) значение 0.3
168 Вызывает SM_a.finalize()
170 Записывает в SM_b.insert(0,0) значение 0.4
171 Записывает в SM_b.insert(2,1) значение -0.5
172 Вызывает SM_b.finalize()
173 Вызывает SM_ab.resize(1,1)
174 Записывает в SM_ab.insert(0,0) значение 37.0
175 Записывает в SM_ab значение kroneckerProduct(SM_a,SM_b)
176 Вызывает CALL_SUBTEST(check_sparse_kronecker_product(SM_ab))
179 Объявляет — MatrixXd DM_a2(2,1);
180 Объявляет — MatrixXd DM_b2(5,4);
181 Объявляет — MatrixXd DM_ab2 = kroneckerProduct(DM_a2,DM_b2);
182 Вызывает CALL_SUBTEST(check_dimension(DM_ab2,2*5,1*4))
183 Вызывает DM_a2.resize(10,9)
184 Вызывает DM_b2.resize(4,8)
185 Записывает в DM_ab2 значение kroneckerProduct(DM_a2,DM_b2)
186 Вызывает CALL_SUBTEST(check_dimension(DM_ab2,10*4,9*8))
188 Цикл — for(int i = 0; i < g_repeat; i++)
190   Объявляет — double density = Eigen::internal::random<double>(0.01,0.5);
191   Объявляет — int ra = Eigen::internal::random<int>(1,50);
192   Объявляет — int ca = Eigen::internal::random<int>(1,50);
193   Объявляет — int rb = Eigen::internal::random<int>(1,50);
194   Объявляет — int cb = Eigen::internal::random<int>(1,50);
195   Объявляет — SparseMatrix<float,ColMajor> sA(ra,ca), sB(rb,cb), sC;
196   Объявляет — SparseMatrix<float,RowMajor> sC2;
197   Объявляет — MatrixXf dA(ra,ca), dB(rb,cb), dC;
198   Вызывает initSparse(density, dA, sA)
199   Вызывает initSparse(density, dB, sB)
201   Записывает в sC значение kroneckerProduct(sA,sB)
202   Записывает в dC значение kroneckerProduct(dA,dB)
203   Вызывает VERIFY_IS_APPROX(MatrixXf(sC),dC)
205   Записывает в sC значение kroneckerProduct(sA.transpose(),sB)
206   Записывает в dC значение kroneckerProduct(dA.transpose(),dB)
207   Вызывает VERIFY_IS_APPROX(MatrixXf(sC),dC)
209   Записывает в sC значение kroneckerProduct(sA.transpose(),sB.transpose())
210   Записывает в dC значение kroneckerProduct(dA.transpose(),dB.transpose())
211   Вызывает VERIFY_IS_APPROX(MatrixXf(sC),dC)
213   Записывает в sC значение kroneckerProduct(sA,sB.transpose())
214   Записывает в dC значение kroneckerProduct(dA,dB.transpose())
215   Вызывает VERIFY_IS_APPROX(MatrixXf(sC),dC)
217   Записывает в sC2 значение kroneckerProduct(sA,sB)
218   Записывает в dC значение kroneckerProduct(dA,dB)
219   Вызывает VERIFY_IS_APPROX(MatrixXf(sC2),dC)
221   Записывает в sC2 значение kroneckerProduct(dA,sB)
222   Записывает в dC значение kroneckerProduct(dA,dB)
223   Вызывает VERIFY_IS_APPROX(MatrixXf(sC2),dC)
225   Записывает в sC2 значение kroneckerProduct(sA,dB)
226   Записывает в dC значение kroneckerProduct(dA,dB)
227   Вызывает VERIFY_IS_APPROX(MatrixXf(sC2),dC)
229   Записывает в sC2 значение kroneckerProduct(2*sA,sB)
230   Записывает в dC значение kroneckerProduct(2*dA,dB)
231   Вызывает VERIFY_IS_APPROX(MatrixXf(sC2),dC)
```

<a id="sym-1807132"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/kronecker_product.cpp, строка 243 · function

```
EIGEN_DECLARE_TEST(kronecker_product)
```

AST · строки 243–250

```
245 Объявляет — MatrixXd a(2,2), b(3,3), c;
246 Вызывает a.setRandom()
247 Вызывает b.setRandom()
248 Записывает в c значение kroneckerProduct(a,b)
249 Вызывает VERIFY_IS_APPROX(c.block(3,3,3,3), a(1,1)*b)
```

<a id="sym-1807133"></a>

## lmder_functor::lmder_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 31 · function

```
lmder_functor::lmder_functor(void)
```

AST · строки 31–31

```
31 Инициализирует — : DenseFunctor<double>(3,15)
31 Пустое тело функции.
```

<a id="sym-1807134"></a>

## lmder_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 32 · function

```
int lmder_functor::operator ()(const VectorXd & x,VectorXd & fvec) const
```

AST · строки 32–46

```
34 Объявляет — double tmp1, tmp2, tmp3;
35 Объявляет — static const double y[15] = {1.4e-1, 1.8e-1, 2.2e-1, 2.5e-1, 2.9e-1, 3.2e-1, 3.5e-1, 3.9e-1, 3.7e-1, 5.8e-1, 7.3e-1, 9.6e-1, 1.34, 2.1, 4.39};
38 Цикл — for (int i = 0; i < values(); i++)
40   Записывает в tmp1 значение i+1
41   Записывает в tmp2 значение 16 - i - 1
42   Записывает в tmp3 значение (i>=8)? tmp2 : tmp1
43   Записывает в fvec[i] значение y[i] - (x[0] + tmp1/(x[1]*tmp2 + x[2]*tmp3))
45 Возвращает 0
```

<a id="sym-1807135"></a>

## lmder_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 48 · function

```
int lmder_functor::df(const VectorXd & x,MatrixXd & fjac) const
```

AST · строки 48–62

```
50 Объявляет — double tmp1, tmp2, tmp3, tmp4;
51 Цикл — for (int i = 0; i < values(); i++)
53   Записывает в tmp1 значение i+1
54   Записывает в tmp2 значение 16 - i - 1
55   Записывает в tmp3 значение (i>=8)? tmp2 : tmp1
56   Записывает в tmp4 значение (x[1]*tmp2 + x[2]*tmp3)
56   Записывает в tmp4 значение tmp4*tmp4
57   Записывает в fjac(i,0) значение -1
58   Записывает в fjac(i,1) значение tmp1*tmp2/tmp4
59   Записывает в fjac(i,2) значение tmp1*tmp3/tmp4
61 Возвращает 0
```

<a id="sym-1807136"></a>

## testLmder1

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 65 · function

```
void testLmder1()
```

AST · строки 65–91

```
67 Объявляет — int n=3, info;
69 Объявляет — VectorXd x;
72 Вызывает x.setConstant(n, 1.)
75 Объявляет — lmder_functor functor;
76 Объявляет — LevenbergMarquardt<lmder_functor> lm(functor);
77 Записывает в info значение lm.lmder1(x)
80 Вызывает VERIFY_IS_EQUAL(info, 1)
81 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 6)
82 Вызывает VERIFY_IS_EQUAL(lm.njev(), 5)
85 Вызывает VERIFY_IS_APPROX(lm.fvec().blueNorm(), 0.09063596)
88 Объявляет — VectorXd x_ref(n);
89 Операция — x_ref << 0.08241058, 1.133037, 2.343695
90 Вызывает VERIFY_IS_APPROX(x, x_ref)
```

<a id="sym-1807137"></a>

## testLmder

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 93 · function

```
void testLmder()
```

AST · строки 93–139

```
95 Объявляет — const int m=15, n=3;
96 Объявляет — int info;
97 Объявляет — double fnorm, covfac;
98 Объявляет — VectorXd x;
101 Вызывает x.setConstant(n, 1.)
104 Объявляет — lmder_functor functor;
105 Объявляет — LevenbergMarquardt<lmder_functor> lm(functor);
106 Записывает в info значение lm.minimize(x)
109 Вызывает VERIFY_IS_EQUAL(info, 1)
110 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 6)
111 Вызывает VERIFY_IS_EQUAL(lm.njev(), 5)
114 Записывает в fnorm значение lm.fvec().blueNorm()
115 Вызывает VERIFY_IS_APPROX(fnorm, 0.09063596)
118 Объявляет — VectorXd x_ref(n);
119 Операция — x_ref << 0.08241058, 1.133037, 2.343695
120 Вызывает VERIFY_IS_APPROX(x, x_ref)
123 Записывает в covfac значение fnorm*fnorm/(m-n)
124 Вызывает internal::covar(lm.matrixR(), lm.permutation().indices())
126 Объявляет — MatrixXd cov_ref(n,n);
127 Операция — cov_ref << 0.0001531202, 0.002869941, -0.002656662, 0.002869941, 0.09480935, -0.09098995, -0.002656662, -0.09098995, 0.08778727
134 Объявляет — MatrixXd cov;
135 Записывает в cov значение covfac*lm.matrixR().topLeftCorner<n,n>()
136 Вызывает VERIFY_IS_APPROX( cov, cov_ref)
```

<a id="sym-1807138"></a>

## lmdif_functor::lmdif_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 143 · function

```
lmdif_functor::lmdif_functor(void)
```

AST · строки 143–143

```
143 Инициализирует — : DenseFunctor<double>(3,15)
143 Пустое тело функции.
```

<a id="sym-1807139"></a>

## lmdif_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 144 · function

```
int lmdif_functor::operator ()(const VectorXd & x,VectorXd & fvec) const
```

AST · строки 144–163

```
146 Объявляет — int i;
147 Объявляет — double tmp1,tmp2,tmp3;
148 Объявляет — static const double y[15]={1.4e-1,1.8e-1,2.2e-1,2.5e-1,2.9e-1,3.2e-1,3.5e-1,3.9e-1, 3.7e-1,5.8e-1,7.3e-1,9.6e-1,1.34e0,2.1e0,4.39e0};
151 Вызывает assert(x.size()==3)
152 Вызывает assert(fvec.size()==15)
153 Цикл — for (i=0; i<15; i++)
155   Записывает в tmp1 значение i+1
156   Записывает в tmp2 значение 15 - i
157   Записывает в tmp3 значение tmp1
159   Если (i >= 8)
159     Записывает в tmp3 значение tmp2
160   Записывает в fvec[i] значение y[i] - (x[0] + tmp1/(x[1]*tmp2 + x[2]*tmp3))
162 Возвращает 0
```

<a id="sym-1807140"></a>

## testLmdif1

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 166 · function

```
void testLmdif1()
```

AST · строки 166–194

```
168 Объявляет — const int n=3;
169 Объявляет — int info;
171 Объявляет — VectorXd x(n), fvec(15);
174 Вызывает x.setConstant(n, 1.)
177 Объявляет — lmdif_functor functor;
178 Объявляет — DenseIndex nfev;
179 Записывает в info значение LevenbergMarquardt<lmdif_functor>::lmdif1(functor, x, &nfev)
182 Вызывает VERIFY_IS_EQUAL(info, 1)
186 Вызывает functor(x, fvec)
187 Вызывает VERIFY_IS_APPROX(fvec.blueNorm(), 0.09063596)
190 Объявляет — VectorXd x_ref(n);
191 Операция — x_ref << 0.0824106, 1.1330366, 2.3436947
192 Вызывает VERIFY_IS_APPROX(x, x_ref)
```

<a id="sym-1807141"></a>

## testLmdif

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 196 · function

```
void testLmdif()
```

AST · строки 196–242

```
198 Объявляет — const int m=15, n=3;
199 Объявляет — int info;
200 Объявляет — double fnorm, covfac;
201 Объявляет — VectorXd x(n);
204 Вызывает x.setConstant(n, 1.)
207 Объявляет — lmdif_functor functor;
208 Объявляет — NumericalDiff<lmdif_functor> numDiff(functor);
209 Объявляет — LevenbergMarquardt<NumericalDiff<lmdif_functor> > lm(numDiff);
210 Записывает в info значение lm.minimize(x)
213 Вызывает VERIFY_IS_EQUAL(info, 1)
217 Записывает в fnorm значение lm.fvec().blueNorm()
218 Вызывает VERIFY_IS_APPROX(fnorm, 0.09063596)
221 Объявляет — VectorXd x_ref(n);
222 Операция — x_ref << 0.08241058, 1.133037, 2.343695
223 Вызывает VERIFY_IS_APPROX(x, x_ref)
226 Записывает в covfac значение fnorm*fnorm/(m-n)
227 Вызывает internal::covar(lm.matrixR(), lm.permutation().indices())
229 Объявляет — MatrixXd cov_ref(n,n);
230 Операция — cov_ref << 0.0001531202, 0.002869942, -0.002656662, 0.002869942, 0.09480937, -0.09098997, -0.002656662, -0.09098997, 0.08778729
237 Объявляет — MatrixXd cov;
238 Записывает в cov значение covfac*lm.matrixR().topLeftCorner<n,n>()
239 Вызывает VERIFY_IS_APPROX( cov, cov_ref)
```

<a id="sym-1807142"></a>

## chwirut2_functor::chwirut2_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 246 · function

```
chwirut2_functor::chwirut2_functor(void)
```

AST · строки 246–246

```
246 Инициализирует — : DenseFunctor<double>(3,54)
246 Пустое тело функции.
```

<a id="sym-1807143"></a>

## chwirut2_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 249 · function

```
int chwirut2_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 249–260

```
251 Объявляет — int i;
253 Вызывает assert(b.size()==3)
254 Вызывает assert(fvec.size()==54)
255 Цикл — for(i=0; i<54; i++)
256   Объявляет — double x = m_x[i];
257   Записывает в fvec[i] значение exp(-b[0]*x)/(b[1]+b[2]*x) - m_y[i]
259 Возвращает 0
```

<a id="sym-1807144"></a>

## chwirut2_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 261 · function

```
int chwirut2_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 261–275

```
263 Вызывает assert(b.size()==3)
264 Вызывает assert(fjac.rows()==54)
265 Вызывает assert(fjac.cols()==3)
266 Цикл — for(int i=0; i<54; i++)
267   Объявляет — double x = m_x[i];
268   Объявляет — double factor = 1./(b[1]+b[2]*x);
269   Объявляет — double e = exp(-b[0]*x);
270   Записывает в fjac(i,0) значение -x*e*factor
271   Записывает в fjac(i,1) значение -e*factor*factor
272   Записывает в fjac(i,2) значение -x*e*factor*factor
274 Возвращает 0
```

<a id="sym-1807145"></a>

## testNistChwirut2

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 281 · function

```
void testNistChwirut2(void)
```

AST · строки 281–328

```
283 Объявляет — const int n=3;
284 Объявляет — LevenbergMarquardtSpace::Status info;
286 Объявляет — VectorXd x(n);
291 Операция — x<< 0.1, 0.01, 0.02
293 Объявляет — chwirut2_functor functor;
294 Объявляет — LevenbergMarquardt<chwirut2_functor> lm(functor);
295 Записывает в info значение lm.minimize(x)
298 Вызывает VERIFY_IS_EQUAL(info, 1)
300 Вызывает VERIFY_IS_EQUAL(lm.njev(), 8)
302 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 5.1304802941E+02)
304 Вызывает VERIFY_IS_APPROX(x[0], 1.6657666537E-01)
305 Вызывает VERIFY_IS_APPROX(x[1], 5.1653291286E-03)
306 Вызывает VERIFY_IS_APPROX(x[2], 1.2150007096E-02)
311 Операция — x<< 0.15, 0.008, 0.010
313 Вызывает lm.resetParameters()
314 Вызывает lm.setFtol(1.E6*NumTraits<double>::epsilon())
315 Вызывает lm.setXtol(1.E6*NumTraits<double>::epsilon())
316 Записывает в info значение lm.minimize(x)
319 Вызывает VERIFY_IS_EQUAL(info, 1)
321 Вызывает VERIFY_IS_EQUAL(lm.njev(), 6)
323 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 5.1304802941E+02)
325 Вызывает VERIFY_IS_APPROX(x[0], 1.6657666537E-01)
326 Вызывает VERIFY_IS_APPROX(x[1], 5.1653291286E-03)
327 Вызывает VERIFY_IS_APPROX(x[2], 1.2150007096E-02)
```

<a id="sym-1807146"></a>

## misra1a_functor::misra1a_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 333 · function

```
misra1a_functor::misra1a_functor(void)
```

AST · строки 333–333

```
333 Инициализирует — : DenseFunctor<double>(2,14)
333 Пустое тело функции.
```

<a id="sym-1807147"></a>

## misra1a_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 336 · function

```
int misra1a_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 336–344

```
338 Вызывает assert(b.size()==2)
339 Вызывает assert(fvec.size()==14)
340 Цикл — for(int i=0; i<14; i++)
341   Записывает в fvec[i] значение b[0]*(1.-exp(-b[1]*m_x[i])) - m_y[i]
343 Возвращает 0
```

<a id="sym-1807148"></a>

## misra1a_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 345 · function

```
int misra1a_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 345–355

```
347 Вызывает assert(b.size()==2)
348 Вызывает assert(fjac.rows()==14)
349 Вызывает assert(fjac.cols()==2)
350 Цикл — for(int i=0; i<14; i++)
351   Записывает в fjac(i,0) значение (1.-exp(-b[1]*m_x[i]))
352   Записывает в fjac(i,1) значение (b[0]*m_x[i]*exp(-b[1]*m_x[i]))
354 Возвращает 0
```

<a id="sym-1807149"></a>

## testNistMisra1a

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 361 · function

```
void testNistMisra1a(void)
```

AST · строки 361–403

```
363 Объявляет — const int n=2;
364 Объявляет — int info;
366 Объявляет — VectorXd x(n);
371 Операция — x<< 500., 0.0001
373 Объявляет — misra1a_functor functor;
374 Объявляет — LevenbergMarquardt<misra1a_functor> lm(functor);
375 Записывает в info значение lm.minimize(x)
378 Вызывает VERIFY_IS_EQUAL(info, 1)
379 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 19)
380 Вызывает VERIFY_IS_EQUAL(lm.njev(), 15)
382 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 1.2455138894E-01)
384 Вызывает VERIFY_IS_APPROX(x[0], 2.3894212918E+02)
385 Вызывает VERIFY_IS_APPROX(x[1], 5.5015643181E-04)
390 Операция — x<< 250., 0.0005
392 Записывает в info значение lm.minimize(x)
395 Вызывает VERIFY_IS_EQUAL(info, 1)
396 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 5)
397 Вызывает VERIFY_IS_EQUAL(lm.njev(), 4)
399 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 1.2455138894E-01)
401 Вызывает VERIFY_IS_APPROX(x[0], 2.3894212918E+02)
402 Вызывает VERIFY_IS_APPROX(x[1], 5.5015643181E-04)
```

<a id="sym-1807150"></a>

## hahn1_functor::hahn1_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 407 · function

```
hahn1_functor::hahn1_functor(void)
```

AST · строки 407–407

```
407 Инициализирует — : DenseFunctor<double>(7,236)
407 Пустое тело функции.
```

<a id="sym-1807151"></a>

## hahn1_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 409 · function

```
int hahn1_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 409–425

```
411 Объявляет — static const double m_y[236] = { .591E0 , 1.547E0 , 2.902E0 , 2.894E0 , 4.703E0 , 6.307E0 , 7.03E0 , 7.898E0 , 9.470E0 , 9.484E0 , 10.072E0 , 10.163E0 , 11.615E0 , 12.005E0 , 12.478E0 , 12.982E0 , 12.970E0 , 13.926E0 , 14.452E0 , 14.404E0 , 15.190E0 , 15.550E0 , 15.528E0 , 15.499E0 , 16.131E0 , 16.438E0 , 16.387E0 , 16.549E0 , 16.872E0 , 16.830E0 , 16.926E0 , 16.907E0 , 16.966E0 , 17.060E0 , 17.122E0 , 17.311E0 , 17.355E0 , 17.668E0 , 17.767E0 , 17.803E0 , 17.765E0 , 17.768E0 , 17.736E0 , 17.858E0 , 17.877E0 , 17.912E0 , 18.046E0 , 18.085E0 , 18.291E0 , 18.357E0 , 18.426E0 , 18.584E0 , 18.610E0 , 18.870E0 , 18.795E0 , 19.111E0 , .367E0 , .796E0 , 0.892E0 , 1.903E0 , 2.150E0 , 3.697E0 , 5.870E0 , 6.421E0 , 7.422E0 , 9.944E0 , 11.023E0 , 11.87E0 , 12.786E0 , 14.067E0 , 13.974E0 , 14.462E0 , 14.464E0 , 15.381E0 , 15.483E0 , 15.59E0 , 16.075E0 , 16.347E0 , 16.181E0 , 16.915E0 , 17.003E0 , 16.978E0 , 17.756E0 , 17.808E0 , 17.868E0 , 18.481E0 , 18.486E0 , 19.090E0 , 16.062E0 , 16.337E0 , 16.345E0 , 16.388E0 , 17.159E0 , 17.116E0 , 17.164E0 , 17.123E0 , 17.979E0 , 17.974E0 , 18.007E0 , 17.993E0 , 18.523E0 , 18.669E0 , 18.617E0 , 19.371E0 , 19.330E0 , 0.080E0 , 0.248E0 , 1.089E0 , 1.418E0 , 2.278E0 , 3.624E0 , 4.574E0 , 5.556E0 , 7.267E0 , 7.695E0 , 9.136E0 , 9.959E0 , 9.957E0 , 11.600E0 , 13.138E0 , 13.564E0 , 13.871E0 , 13.994E0 , 14.947E0 , 15.473E0 , 15.379E0 , 15.455E0 , 15.908E0 , 16.114E0 , 17.071E0 , 17.135E0 , 17.282E0 , 17.368E0 , 17.483E0 , 17.764E0 , 18.185E0 , 18.271E0 , 18.236E0 , 18.237E0 , 18.523E0 , 18.627E0 , 18.665E0 , 19.086E0 , 0.214E0 , 0.943E0 , 1.429E0 , 2.241E0 , 2.951E0 , 3.782E0 , 4.757E0 , 5.602E0 , 7.169E0 , 8.920E0 , 10.055E0 , 12.035E0 , 12.861E0 , 13.436E0 , 14.167E0 , 14.755E0 , 15.168E0 , 15.651E0 , 15.746E0 , 16.216E0 , 16.445E0 , 16.965E0 , 17.121E0 , 17.206E0 , 17.250E0 , 17.339E0 , 17.793E0 , 18.123E0 , 18.49E0 , 18.566E0 , 18.645E0 , 18.706E0 , 18.924E0 , 19.1E0 , 0.375E0 , 0.471E0 , 1.504E0 , 2.204E0 , 2.813E0 , 4.765E0 , 9.835E0 , 10.040E0 , 11.946E0 , 12.596E0 , 13.303E0 , 13.922E0 , 14.440E0 , 14.951E0 , 15.627E0 , 15.639E0 , 15.814E0 , 16.315E0 , 16.334E0 , 16.430E0 , 16.423E0 , 17.024E0 , 17.009E0 , 17.165E0 , 17.134E0 , 17.349E0 , 17.576E0 , 17.848E0 , 18.090E0 , 18.276E0 , 18.404E0 , 18.519E0 , 19.133E0 , 19.074E0 , 19.239E0 , 19.280E0 , 19.101E0 , 19.398E0 , 19.252E0 , 19.89E0 , 20.007E0 , 19.929E0 , 19.268E0 , 19.324E0 , 20.049E0 , 20.107E0 , 20.062E0 , 20.065E0 , 19.286E0 , 19.972E0 , 20.088E0 , 20.743E0 , 20.83E0 , 20.935E0 , 21.035E0 , 20.93E0 , 21.074E0 , 21.085E0 , 20.935E0 };
418 Вызывает assert(b.size()==7)
419 Вызывает assert(fvec.size()==236)
420 Цикл — for(int i=0; i<236; i++)
421   Объявляет — double x=m_x[i], xx=x*x, xxx=xx*x;
422   Записывает в fvec[i] значение (b[0]+b[1]*x+b[2]*xx+b[3]*xxx) / (1.+b[4]*x+b[5]*xx+b[6]*xxx) - m_y[i]
424 Возвращает 0
```

<a id="sym-1807152"></a>

## hahn1_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 427 · function

```
int hahn1_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 427–445

```
429 Вызывает assert(b.size()==7)
430 Вызывает assert(fjac.rows()==236)
431 Вызывает assert(fjac.cols()==7)
432 Цикл — for(int i=0; i<236; i++)
433   Объявляет — double x=m_x[i], xx=x*x, xxx=xx*x;
434   Объявляет — double fact = 1./(1.+b[4]*x+b[5]*xx+b[6]*xxx);
435   Записывает в fjac(i,0) значение 1.*fact
436   Записывает в fjac(i,1) значение x*fact
437   Записывает в fjac(i,2) значение xx*fact
438   Записывает в fjac(i,3) значение xxx*fact
439   Записывает в fact значение - (b[0]+b[1]*x+b[2]*xx+b[3]*xxx) * fact * fact
440   Записывает в fjac(i,4) значение x*fact
441   Записывает в fjac(i,5) значение xx*fact
442   Записывает в fjac(i,6) значение xxx*fact
444 Возвращает 0
```

<a id="sym-1807153"></a>

## testNistHahn1

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 452 · function

```
void testNistHahn1(void)
```

AST · строки 452–505

```
454 Объявляет — const int n=7;
455 Объявляет — int info;
457 Объявляет — VectorXd x(n);
462 Операция — x<< 10., -1., .05, -.00001, -.05, .001, -.000001
464 Объявляет — hahn1_functor functor;
465 Объявляет — LevenbergMarquardt<hahn1_functor> lm(functor);
466 Записывает в info значение lm.minimize(x)
469 Вызывает VERIFY_IS_EQUAL(info, 1)
470 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 11)
471 Вызывает VERIFY_IS_EQUAL(lm.njev(), 10)
473 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 1.5324382854E+00)
475 Вызывает VERIFY_IS_APPROX(x[0], 1.0776351733E+00)
476 Вызывает VERIFY_IS_APPROX(x[1],-1.2269296921E-01)
477 Вызывает VERIFY_IS_APPROX(x[2], 4.0863750610E-03)
478 Вызывает VERIFY_IS_APPROX(x[3],-1.426264e-06)
479 Вызывает VERIFY_IS_APPROX(x[4],-5.7609940901E-03)
480 Вызывает VERIFY_IS_APPROX(x[5], 2.4053735503E-04)
481 Вызывает VERIFY_IS_APPROX(x[6],-1.2314450199E-07)
486 Операция — x<< .1, -.1, .005, -.000001, -.005, .0001, -.0000001
488 Записывает в info значение lm.minimize(x)
491 Вызывает VERIFY_IS_EQUAL(info, 1)
493 Вызывает VERIFY_IS_EQUAL(lm.njev(), 10)
495 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 1.5324382854E+00)
497 Вызывает VERIFY_IS_APPROX(x[0], 1.077640)
498 Вызывает VERIFY_IS_APPROX(x[1], -0.1226933)
499 Вызывает VERIFY_IS_APPROX(x[2], 0.004086383)
500 Вызывает VERIFY_IS_APPROX(x[3], -1.426277e-06)
501 Вызывает VERIFY_IS_APPROX(x[4],-5.7609940901E-03)
502 Вызывает VERIFY_IS_APPROX(x[5], 0.00024053772)
503 Вызывает VERIFY_IS_APPROX(x[6], -1.231450e-07)
```

<a id="sym-1807154"></a>

## misra1d_functor::misra1d_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 509 · function

```
misra1d_functor::misra1d_functor(void)
```

AST · строки 509–509

```
509 Инициализирует — : DenseFunctor<double>(2,14)
509 Пустое тело функции.
```

<a id="sym-1807155"></a>

## misra1d_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 512 · function

```
int misra1d_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 512–520

```
514 Вызывает assert(b.size()==2)
515 Вызывает assert(fvec.size()==14)
516 Цикл — for(int i=0; i<14; i++)
517   Записывает в fvec[i] значение b[0]*b[1]*x[i]/(1.+b[1]*x[i]) - y[i]
519 Возвращает 0
```

<a id="sym-1807156"></a>

## misra1d_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 521 · function

```
int misra1d_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 521–532

```
523 Вызывает assert(b.size()==2)
524 Вызывает assert(fjac.rows()==14)
525 Вызывает assert(fjac.cols()==2)
526 Цикл — for(int i=0; i<14; i++)
527   Объявляет — double den = 1.+b[1]*x[i];
528   Записывает в fjac(i,0) значение b[1]*x[i] / den
529   Записывает в fjac(i,1) значение b[0]*x[i]*(den-b[1]*x[i])/den/den
531 Возвращает 0
```

<a id="sym-1807157"></a>

## testNistMisra1d

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 538 · function

```
void testNistMisra1d(void)
```

AST · строки 538–580

```
540 Объявляет — const int n=2;
541 Объявляет — int info;
543 Объявляет — VectorXd x(n);
548 Операция — x<< 500., 0.0001
550 Объявляет — misra1d_functor functor;
551 Объявляет — LevenbergMarquardt<misra1d_functor> lm(functor);
552 Записывает в info значение lm.minimize(x)
555 Вызывает VERIFY_IS_EQUAL(info, 1)
556 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 9)
557 Вызывает VERIFY_IS_EQUAL(lm.njev(), 7)
559 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 5.6419295283E-02)
561 Вызывает VERIFY_IS_APPROX(x[0], 4.3736970754E+02)
562 Вызывает VERIFY_IS_APPROX(x[1], 3.0227324449E-04)
567 Операция — x<< 450., 0.0003
569 Записывает в info значение lm.minimize(x)
572 Вызывает VERIFY_IS_EQUAL(info, 1)
573 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 4)
574 Вызывает VERIFY_IS_EQUAL(lm.njev(), 3)
576 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 5.6419295283E-02)
578 Вызывает VERIFY_IS_APPROX(x[0], 4.3736970754E+02)
579 Вызывает VERIFY_IS_APPROX(x[1], 3.0227324449E-04)
```

<a id="sym-1807158"></a>

## lanczos1_functor::lanczos1_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 585 · function

```
lanczos1_functor::lanczos1_functor(void)
```

AST · строки 585–585

```
585 Инициализирует — : DenseFunctor<double>(6,24)
585 Пустое тело функции.
```

<a id="sym-1807159"></a>

## lanczos1_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 588 · function

```
int lanczos1_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 588–595

```
590 Вызывает assert(b.size()==6)
591 Вызывает assert(fvec.size()==24)
592 Цикл — for(int i=0; i<24; i++)
593   Записывает в fvec[i] значение b[0]*exp(-b[1]*x[i]) + b[2]*exp(-b[3]*x[i]) + b[4]*exp(-b[5]*x[i]) - y[i]
594 Возвращает 0
```

<a id="sym-1807160"></a>

## lanczos1_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 596 · function

```
int lanczos1_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 596–610

```
598 Вызывает assert(b.size()==6)
599 Вызывает assert(fjac.rows()==24)
600 Вызывает assert(fjac.cols()==6)
601 Цикл — for(int i=0; i<24; i++)
602   Записывает в fjac(i,0) значение exp(-b[1]*x[i])
603   Записывает в fjac(i,1) значение -b[0]*x[i]*exp(-b[1]*x[i])
604   Записывает в fjac(i,2) значение exp(-b[3]*x[i])
605   Записывает в fjac(i,3) значение -b[2]*x[i]*exp(-b[3]*x[i])
606   Записывает в fjac(i,4) значение exp(-b[5]*x[i])
607   Записывает в fjac(i,5) значение -b[4]*x[i]*exp(-b[5]*x[i])
609 Возвращает 0
```

<a id="sym-1807161"></a>

## testNistLanczos1

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 616 · function

```
void testNistLanczos1(void)
```

AST · строки 616–667

```
618 Объявляет — const int n=6;
619 Объявляет — LevenbergMarquardtSpace::Status info;
621 Объявляет — VectorXd x(n);
626 Операция — x<< 1.2, 0.3, 5.6, 5.5, 6.5, 7.6
628 Объявляет — lanczos1_functor functor;
629 Объявляет — LevenbergMarquardt<lanczos1_functor> lm(functor);
630 Записывает в info значение lm.minimize(x)
633 Вызывает VERIFY_IS_EQUAL(info, LevenbergMarquardtSpace::RelativeErrorTooSmall)
634 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 79)
635 Вызывает VERIFY_IS_EQUAL(lm.njev(), 72)
637 Вызывает VERIFY(lm.fvec().squaredNorm() <= 1.4307867721E-25)
639 Вызывает VERIFY_IS_APPROX(x[0], 9.5100000027E-02)
640 Вызывает VERIFY_IS_APPROX(x[1], 1.0000000001E+00)
641 Вызывает VERIFY_IS_APPROX(x[2], 8.6070000013E-01)
642 Вызывает VERIFY_IS_APPROX(x[3], 3.0000000002E+00)
643 Вызывает VERIFY_IS_APPROX(x[4], 1.5575999998E+00)
644 Вызывает VERIFY_IS_APPROX(x[5], 5.0000000001E+00)
649 Операция — x<< 0.5, 0.7, 3.6, 4.2, 4., 6.3
651 Записывает в info значение lm.minimize(x)
654 Вызывает VERIFY_IS_EQUAL(info, LevenbergMarquardtSpace::RelativeErrorTooSmall)
655 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 9)
656 Вызывает VERIFY_IS_EQUAL(lm.njev(), 8)
658 Вызывает VERIFY(lm.fvec().squaredNorm() <= 1.4307867721E-25)
660 Вызывает VERIFY_IS_APPROX(x[0], 9.5100000027E-02)
661 Вызывает VERIFY_IS_APPROX(x[1], 1.0000000001E+00)
662 Вызывает VERIFY_IS_APPROX(x[2], 8.6070000013E-01)
663 Вызывает VERIFY_IS_APPROX(x[3], 3.0000000002E+00)
664 Вызывает VERIFY_IS_APPROX(x[4], 1.5575999998E+00)
665 Вызывает VERIFY_IS_APPROX(x[5], 5.0000000001E+00)
```

<a id="sym-1807162"></a>

## rat42_functor::rat42_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 671 · function

```
rat42_functor::rat42_functor(void)
```

AST · строки 671–671

```
671 Инициализирует — : DenseFunctor<double>(3,9)
671 Пустое тело функции.
```

<a id="sym-1807163"></a>

## rat42_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 674 · function

```
int rat42_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 674–682

```
676 Вызывает assert(b.size()==3)
677 Вызывает assert(fvec.size()==9)
678 Цикл — for(int i=0; i<9; i++)
679   Записывает в fvec[i] значение b[0] / (1.+exp(b[1]-b[2]*x[i])) - y[i]
681 Возвращает 0
```

<a id="sym-1807164"></a>

## rat42_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 684 · function

```
int rat42_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 684–696

```
686 Вызывает assert(b.size()==3)
687 Вызывает assert(fjac.rows()==9)
688 Вызывает assert(fjac.cols()==3)
689 Цикл — for(int i=0; i<9; i++)
690   Объявляет — double e = exp(b[1]-b[2]*x[i]);
691   Записывает в fjac(i,0) значение 1./(1.+e)
692   Записывает в fjac(i,1) значение -b[0]*e/(1.+e)/(1.+e)
693   Записывает в fjac(i,2) значение +b[0]*e*x[i]/(1.+e)/(1.+e)
695 Возвращает 0
```

<a id="sym-1807165"></a>

## testNistRat42

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 702 · function

```
void testNistRat42(void)
```

AST · строки 702–746

```
704 Объявляет — const int n=3;
705 Объявляет — LevenbergMarquardtSpace::Status info;
707 Объявляет — VectorXd x(n);
712 Операция — x<< 100., 1., 0.1
714 Объявляет — rat42_functor functor;
715 Объявляет — LevenbergMarquardt<rat42_functor> lm(functor);
716 Записывает в info значение lm.minimize(x)
719 Вызывает VERIFY_IS_EQUAL(info, LevenbergMarquardtSpace::RelativeReductionTooSmall)
720 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 10)
721 Вызывает VERIFY_IS_EQUAL(lm.njev(), 8)
723 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 8.0565229338E+00)
725 Вызывает VERIFY_IS_APPROX(x[0], 7.2462237576E+01)
726 Вызывает VERIFY_IS_APPROX(x[1], 2.6180768402E+00)
727 Вызывает VERIFY_IS_APPROX(x[2], 6.7359200066E-02)
732 Операция — x<< 75., 2.5, 0.07
734 Записывает в info значение lm.minimize(x)
737 Вызывает VERIFY_IS_EQUAL(info, LevenbergMarquardtSpace::RelativeReductionTooSmall)
738 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 6)
739 Вызывает VERIFY_IS_EQUAL(lm.njev(), 5)
741 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 8.0565229338E+00)
743 Вызывает VERIFY_IS_APPROX(x[0], 7.2462237576E+01)
744 Вызывает VERIFY_IS_APPROX(x[1], 2.6180768402E+00)
745 Вызывает VERIFY_IS_APPROX(x[2], 6.7359200066E-02)
```

<a id="sym-1807166"></a>

## MGH10_functor::MGH10_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 750 · function

```
MGH10_functor::MGH10_functor(void)
```

AST · строки 750–750

```
750 Инициализирует — : DenseFunctor<double>(3,16)
750 Пустое тело функции.
```

<a id="sym-1807167"></a>

## MGH10_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 753 · function

```
int MGH10_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 753–760

```
755 Вызывает assert(b.size()==3)
756 Вызывает assert(fvec.size()==16)
757 Цикл — for(int i=0; i<16; i++)
758   Записывает в fvec[i] значение b[0] * exp(b[1]/(x[i]+b[2])) - y[i]
759 Возвращает 0
```

<a id="sym-1807168"></a>

## MGH10_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 761 · function

```
int MGH10_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 761–774

```
763 Вызывает assert(b.size()==3)
764 Вызывает assert(fjac.rows()==16)
765 Вызывает assert(fjac.cols()==3)
766 Цикл — for(int i=0; i<16; i++)
767   Объявляет — double factor = 1./(x[i]+b[2]);
768   Объявляет — double e = exp(b[1]*factor);
769   Записывает в fjac(i,0) значение e
770   Записывает в fjac(i,1) значение b[0]*factor*e
771   Записывает в fjac(i,2) значение -b[1]*b[0]*factor*factor*e
773 Возвращает 0
```

<a id="sym-1807169"></a>

## testNistMGH10

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 780 · function

```
void testNistMGH10(void)
```

AST · строки 780–841

```
782 Объявляет — const int n=3;
783 Объявляет — LevenbergMarquardtSpace::Status info;
785 Объявляет — VectorXd x(n);
790 Операция — x<< 2., 400000., 25000.
792 Объявляет — MGH10_functor functor;
793 Объявляет — LevenbergMarquardt<MGH10_functor> lm(functor);
794 Записывает в info значение lm.minimize(x)
795 Операция — ++g_test_level
796 Вызывает VERIFY_IS_EQUAL(info, LevenbergMarquardtSpace::RelativeReductionTooSmall)
797 Операция — --g_test_level
801 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 8.7945855171E+01)
803 Вызывает VERIFY_IS_APPROX(x[0], 5.6096364710E-03)
804 Вызывает VERIFY_IS_APPROX(x[1], 6.1813463463E+03)
805 Вызывает VERIFY_IS_APPROX(x[2], 3.4522363462E+02)
809 Операция — ++g_test_level
810 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 284 )
811 Вызывает VERIFY_IS_EQUAL(lm.njev(), 249 )
812 Операция — --g_test_level
813 Вызывает VERIFY(lm.nfev() < 284 * LM_EVAL_COUNT_TOL)
814 Вызывает VERIFY(lm.njev() < 249 * LM_EVAL_COUNT_TOL)
819 Операция — x<< 0.02, 4000., 250.
821 Записывает в info значение lm.minimize(x)
822 Операция — ++g_test_level
823 Вызывает VERIFY_IS_EQUAL(info, LevenbergMarquardtSpace::RelativeReductionTooSmall)
825 Операция — --g_test_level
828 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 8.7945855171E+01)
830 Вызывает VERIFY_IS_APPROX(x[0], 5.6096364710E-03)
831 Вызывает VERIFY_IS_APPROX(x[1], 6.1813463463E+03)
832 Вызывает VERIFY_IS_APPROX(x[2], 3.4522363462E+02)
835 Операция — ++g_test_level
836 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 126)
837 Вызывает VERIFY_IS_EQUAL(lm.njev(), 116)
838 Операция — --g_test_level
839 Вызывает VERIFY(lm.nfev() < 126 * LM_EVAL_COUNT_TOL)
840 Вызывает VERIFY(lm.njev() < 116 * LM_EVAL_COUNT_TOL)
```

<a id="sym-1807170"></a>

## BoxBOD_functor::BoxBOD_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 846 · function

```
BoxBOD_functor::BoxBOD_functor(void)
```

AST · строки 846–846

```
846 Инициализирует — : DenseFunctor<double>(2,6)
846 Пустое тело функции.
```

<a id="sym-1807171"></a>

## BoxBOD_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 848 · function

```
int BoxBOD_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 848–856

```
850 Объявляет — static const double y[6] = { 109., 149., 149., 191., 213., 224. };
851 Вызывает assert(b.size()==2)
852 Вызывает assert(fvec.size()==6)
853 Цикл — for(int i=0; i<6; i++)
854   Записывает в fvec[i] значение b[0]*(1.-exp(-b[1]*x[i])) - y[i]
855 Возвращает 0
```

<a id="sym-1807172"></a>

## BoxBOD_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 857 · function

```
int BoxBOD_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 857–868

```
859 Вызывает assert(b.size()==2)
860 Вызывает assert(fjac.rows()==6)
861 Вызывает assert(fjac.cols()==2)
862 Цикл — for(int i=0; i<6; i++)
863   Объявляет — double e = exp(-b[1]*x[i]);
864   Записывает в fjac(i,0) значение 1.-e
865   Записывает в fjac(i,1) значение b[0]*x[i]*e
867 Возвращает 0
```

<a id="sym-1807173"></a>

## testNistBoxBOD

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 873 · function

```
void testNistBoxBOD(void)
```

AST · строки 873–926

```
875 Объявляет — const int n=2;
876 Объявляет — int info;
878 Объявляет — VectorXd x(n);
883 Операция — x<< 1., 1.
885 Объявляет — BoxBOD_functor functor;
886 Объявляет — LevenbergMarquardt<BoxBOD_functor> lm(functor);
887 Вызывает lm.setFtol(1.E6*NumTraits<double>::epsilon())
888 Вызывает lm.setXtol(1.E6*NumTraits<double>::epsilon())
889 Вызывает lm.setFactor(10)
890 Записывает в info значение lm.minimize(x)
893 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 1.1680088766E+03)
895 Вызывает VERIFY_IS_APPROX(x[0], 2.1380940889E+02)
896 Вызывает VERIFY_IS_APPROX(x[1], 5.4723748542E-01)
899 Вызывает VERIFY_IS_EQUAL(info, 1)
900 Вызывает VERIFY(lm.nfev() < 31)
901 Вызывает VERIFY(lm.njev() < 25)
906 Операция — x<< 100., 0.75
908 Вызывает lm.resetParameters()
909 Вызывает lm.setFtol(NumTraits<double>::epsilon())
910 Вызывает lm.setXtol( NumTraits<double>::epsilon())
911 Записывает в info значение lm.minimize(x)
914 Вызывает VERIFY_IS_EQUAL(info, 1)
915 Операция — ++g_test_level
916 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 16 )
917 Вызывает VERIFY_IS_EQUAL(lm.njev(), 15 )
918 Операция — --g_test_level
919 Вызывает VERIFY(lm.nfev() < 16 * LM_EVAL_COUNT_TOL)
920 Вызывает VERIFY(lm.njev() < 15 * LM_EVAL_COUNT_TOL)
922 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 1.1680088766E+03)
924 Вызывает VERIFY_IS_APPROX(x[0], 2.1380940889E+02)
925 Вызывает VERIFY_IS_APPROX(x[1], 5.4723748542E-01)
```

<a id="sym-1807174"></a>

## MGH17_functor::MGH17_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 930 · function

```
MGH17_functor::MGH17_functor(void)
```

AST · строки 930–930

```
930 Инициализирует — : DenseFunctor<double>(5,33)
930 Пустое тело функции.
```

<a id="sym-1807175"></a>

## MGH17_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 933 · function

```
int MGH17_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 933–940

```
935 Вызывает assert(b.size()==5)
936 Вызывает assert(fvec.size()==33)
937 Цикл — for(int i=0; i<33; i++)
938   Записывает в fvec[i] значение b[0] + b[1]*exp(-b[3]*x[i]) + b[2]*exp(-b[4]*x[i]) - y[i]
939 Возвращает 0
```

<a id="sym-1807176"></a>

## MGH17_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 941 · function

```
int MGH17_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 941–954

```
943 Вызывает assert(b.size()==5)
944 Вызывает assert(fjac.rows()==33)
945 Вызывает assert(fjac.cols()==5)
946 Цикл — for(int i=0; i<33; i++)
947   Записывает в fjac(i,0) значение 1.
948   Записывает в fjac(i,1) значение exp(-b[3]*x[i])
949   Записывает в fjac(i,2) значение exp(-b[4]*x[i])
950   Записывает в fjac(i,3) значение -x[i]*b[1]*exp(-b[3]*x[i])
951   Записывает в fjac(i,4) значение -x[i]*b[2]*exp(-b[4]*x[i])
953 Возвращает 0
```

<a id="sym-1807177"></a>

## testNistMGH17

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 960 · function

```
void testNistMGH17(void)
```

AST · строки 960–1013

```
962 Объявляет — const int n=5;
963 Объявляет — int info;
965 Объявляет — VectorXd x(n);
970 Операция — x<< 50., 150., -100., 1., 2.
972 Объявляет — MGH17_functor functor;
973 Объявляет — LevenbergMarquardt<MGH17_functor> lm(functor);
974 Вызывает lm.setFtol(NumTraits<double>::epsilon())
975 Вызывает lm.setXtol(NumTraits<double>::epsilon())
976 Вызывает lm.setMaxfev(1000)
977 Записывает в info значение lm.minimize(x)
980 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 5.4648946975E-05)
982 Вызывает VERIFY_IS_APPROX(x[0], 3.7541005211E-01)
983 Вызывает VERIFY_IS_APPROX(x[1], 1.9358469127E+00)
984 Вызывает VERIFY_IS_APPROX(x[2], -1.4646871366E+00)
985 Вызывает VERIFY_IS_APPROX(x[3], 1.2867534640E-02)
986 Вызывает VERIFY_IS_APPROX(x[4], 2.2122699662E-02)
990 Вызывает VERIFY(lm.nfev() < 700 )
991 Вызывает VERIFY(lm.njev() < 600 )
996 Операция — x<< 0.5 ,1.5 ,-1 ,0.01 ,0.02
998 Вызывает lm.resetParameters()
999 Записывает в info значение lm.minimize(x)
1002 Вызывает VERIFY_IS_EQUAL(info, 1)
1003 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 18)
1004 Вызывает VERIFY_IS_EQUAL(lm.njev(), 15)
1006 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 5.4648946975E-05)
1008 Вызывает VERIFY_IS_APPROX(x[0], 3.7541005211E-01)
1009 Вызывает VERIFY_IS_APPROX(x[1], 1.9358469127E+00)
1010 Вызывает VERIFY_IS_APPROX(x[2], -1.4646871366E+00)
1011 Вызывает VERIFY_IS_APPROX(x[3], 1.2867534640E-02)
1012 Вызывает VERIFY_IS_APPROX(x[4], 2.2122699662E-02)
```

<a id="sym-1807178"></a>

## MGH09_functor::MGH09_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1017 · function

```
MGH09_functor::MGH09_functor(void)
```

AST · строки 1017–1017

```
1017 Инициализирует — : DenseFunctor<double>(4,11)
1017 Пустое тело функции.
```

<a id="sym-1807179"></a>

## MGH09_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1020 · function

```
int MGH09_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 1020–1029

```
1022 Вызывает assert(b.size()==4)
1023 Вызывает assert(fvec.size()==11)
1024 Цикл — for(int i=0; i<11; i++)
1025   Объявляет — double x = _x[i], xx=x*x;
1026   Записывает в fvec[i] значение b[0]*(xx+x*b[1])/(xx+x*b[2]+b[3]) - y[i]
1028 Возвращает 0
```

<a id="sym-1807180"></a>

## MGH09_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1030 · function

```
int MGH09_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 1030–1044

```
1032 Вызывает assert(b.size()==4)
1033 Вызывает assert(fjac.rows()==11)
1034 Вызывает assert(fjac.cols()==4)
1035 Цикл — for(int i=0; i<11; i++)
1036   Объявляет — double x = _x[i], xx=x*x;
1037   Объявляет — double factor = 1./(xx+x*b[2]+b[3]);
1038   Записывает в fjac(i,0) значение (xx+x*b[1]) * factor
1039   Записывает в fjac(i,1) значение b[0]*x* factor
1040   Записывает в fjac(i,2) значение - b[0]*(xx+x*b[1]) * x * factor * factor
1041   Записывает в fjac(i,3) значение - b[0]*(xx+x*b[1]) * factor * factor
1043 Возвращает 0
```

<a id="sym-1807181"></a>

## testNistMGH09

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1050 · function

```
void testNistMGH09(void)
```

AST · строки 1050–1098

```
1052 Объявляет — const int n=4;
1053 Объявляет — int info;
1055 Объявляет — VectorXd x(n);
1060 Операция — x<< 25., 39, 41.5, 39.
1062 Объявляет — MGH09_functor functor;
1063 Объявляет — LevenbergMarquardt<MGH09_functor> lm(functor);
1064 Вызывает lm.setMaxfev(1000)
1065 Записывает в info значение lm.minimize(x)
1068 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 3.0750560385E-04)
1070 Вызывает VERIFY_IS_APPROX(x[0], 0.1928077089)
1071 Вызывает VERIFY_IS_APPROX(x[1], 0.19126423573)
1072 Вызывает VERIFY_IS_APPROX(x[2], 0.12305309914)
1073 Вызывает VERIFY_IS_APPROX(x[3], 0.13605395375)
1075 Вызывает VERIFY_IS_EQUAL(info, 1)
1076 Вызывает VERIFY(lm.nfev() < 510 )
1077 Вызывает VERIFY(lm.njev() < 400 )
1082 Операция — x<< 0.25, 0.39, 0.415, 0.39
1084 Вызывает lm.resetParameters()
1085 Записывает в info значение lm.minimize(x)
1088 Вызывает VERIFY_IS_EQUAL(info, 1)
1089 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 18)
1090 Вызывает VERIFY_IS_EQUAL(lm.njev(), 16)
1092 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 3.0750560385E-04)
1094 Вызывает VERIFY_IS_APPROX(x[0], 0.19280781)
1095 Вызывает VERIFY_IS_APPROX(x[1], 0.19126265)
1096 Вызывает VERIFY_IS_APPROX(x[2], 0.12305280)
1097 Вызывает VERIFY_IS_APPROX(x[3], 0.13605322)
```

<a id="sym-1807182"></a>

## Bennett5_functor::Bennett5_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1104 · function

```
Bennett5_functor::Bennett5_functor(void)
```

AST · строки 1104–1104

```
1104 Инициализирует — : DenseFunctor<double>(3,154)
1104 Пустое тело функции.
```

<a id="sym-1807183"></a>

## Bennett5_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1107 · function

```
int Bennett5_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 1107–1114

```
1109 Вызывает assert(b.size()==3)
1110 Вызывает assert(fvec.size()==154)
1111 Цикл — for(int i=0; i<154; i++)
1112   Записывает в fvec[i] значение b[0]* pow(b[1]+x[i],-1./b[2]) - y[i]
1113 Возвращает 0
```

<a id="sym-1807184"></a>

## Bennett5_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1115 · function

```
int Bennett5_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 1115–1127

```
1117 Вызывает assert(b.size()==3)
1118 Вызывает assert(fjac.rows()==154)
1119 Вызывает assert(fjac.cols()==3)
1120 Цикл — for(int i=0; i<154; i++)
1121   Объявляет — double e = pow(b[1]+x[i],-1./b[2]);
1122   Записывает в fjac(i,0) значение e
1123   Записывает в fjac(i,1) значение - b[0]*e/b[2]/(b[1]+x[i])
1124   Записывает в fjac(i,2) значение b[0]*e*log(b[1]+x[i])/b[2]/b[2]
1126 Возвращает 0
```

<a id="sym-1807185"></a>

## testNistBennett5

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1136 · function

```
void testNistBennett5(void)
```

AST · строки 1136–1181

```
1138 Объявляет — const int n=3;
1139 Объявляет — int info;
1141 Объявляет — VectorXd x(n);
1146 Операция — x<< -2000., 50., 0.8
1148 Объявляет — Bennett5_functor functor;
1149 Объявляет — LevenbergMarquardt<Bennett5_functor> lm(functor);
1150 Вызывает lm.setMaxfev(1000)
1151 Записывает в info значение lm.minimize(x)
1154 Вызывает VERIFY_IS_EQUAL(info, 1)
1155 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 758)
1156 Вызывает VERIFY_IS_EQUAL(lm.njev(), 744)
1158 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 5.2404744073E-04)
1160 Вызывает VERIFY_IS_APPROX(x[0], -2.5235058043E+03)
1161 Вызывает VERIFY_IS_APPROX(x[1], 4.6736564644E+01)
1162 Вызывает VERIFY_IS_APPROX(x[2], 9.3218483193E-01)
1166 Операция — x<< -1500., 45., 0.85
1168 Вызывает lm.resetParameters()
1169 Записывает в info значение lm.minimize(x)
1172 Вызывает VERIFY_IS_EQUAL(info, 1)
1173 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 203)
1174 Вызывает VERIFY_IS_EQUAL(lm.njev(), 192)
1176 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 5.2404744073E-04)
1178 Вызывает VERIFY_IS_APPROX(x[0], -2523.3007865)
1179 Вызывает VERIFY_IS_APPROX(x[1], 46.735705771)
1180 Вызывает VERIFY_IS_APPROX(x[2], 0.93219881891)
```

<a id="sym-1807186"></a>

## thurber_functor::thurber_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1185 · function

```
thurber_functor::thurber_functor(void)
```

AST · строки 1185–1185

```
1185 Инициализирует — : DenseFunctor<double>(7,37)
1185 Пустое тело функции.
```

<a id="sym-1807187"></a>

## thurber_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1188 · function

```
int thurber_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 1188–1198

```
1191 Вызывает assert(b.size()==7)
1192 Вызывает assert(fvec.size()==37)
1193 Цикл — for(int i=0; i<37; i++)
1194   Объявляет — double x=_x[i], xx=x*x, xxx=xx*x;
1195   Записывает в fvec[i] значение (b[0]+b[1]*x+b[2]*xx+b[3]*xxx) / (1.+b[4]*x+b[5]*xx+b[6]*xxx) - _y[i]
1197 Возвращает 0
```

<a id="sym-1807188"></a>

## thurber_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1199 · function

```
int thurber_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 1199–1217

```
1201 Вызывает assert(b.size()==7)
1202 Вызывает assert(fjac.rows()==37)
1203 Вызывает assert(fjac.cols()==7)
1204 Цикл — for(int i=0; i<37; i++)
1205   Объявляет — double x=_x[i], xx=x*x, xxx=xx*x;
1206   Объявляет — double fact = 1./(1.+b[4]*x+b[5]*xx+b[6]*xxx);
1207   Записывает в fjac(i,0) значение 1.*fact
1208   Записывает в fjac(i,1) значение x*fact
1209   Записывает в fjac(i,2) значение xx*fact
1210   Записывает в fjac(i,3) значение xxx*fact
1211   Записывает в fact значение - (b[0]+b[1]*x+b[2]*xx+b[3]*xxx) * fact * fact
1212   Записывает в fjac(i,4) значение x*fact
1213   Записывает в fjac(i,5) значение xx*fact
1214   Записывает в fjac(i,6) значение xxx*fact
1216 Возвращает 0
```

<a id="sym-1807189"></a>

## testNistThurber

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1223 · function

```
void testNistThurber(void)
```

AST · строки 1223–1280

```
1225 Объявляет — const int n=7;
1226 Объявляет — int info;
1228 Объявляет — VectorXd x(n);
1233 Операция — x<< 1000 ,1000 ,400 ,40 ,0.7,0.3,0.0
1235 Объявляет — thurber_functor functor;
1236 Объявляет — LevenbergMarquardt<thurber_functor> lm(functor);
1237 Вызывает lm.setFtol(1.E4*NumTraits<double>::epsilon())
1238 Вызывает lm.setXtol(1.E4*NumTraits<double>::epsilon())
1239 Записывает в info значение lm.minimize(x)
1242 Вызывает VERIFY_IS_EQUAL(info, 1)
1243 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 39)
1244 Вызывает VERIFY_IS_EQUAL(lm.njev(), 36)
1246 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 5.6427082397E+03)
1248 Вызывает VERIFY_IS_APPROX(x[0], 1.2881396800E+03)
1249 Вызывает VERIFY_IS_APPROX(x[1], 1.4910792535E+03)
1250 Вызывает VERIFY_IS_APPROX(x[2], 5.8323836877E+02)
1251 Вызывает VERIFY_IS_APPROX(x[3], 7.5416644291E+01)
1252 Вызывает VERIFY_IS_APPROX(x[4], 9.6629502864E-01)
1253 Вызывает VERIFY_IS_APPROX(x[5], 3.9797285797E-01)
1254 Вызывает VERIFY_IS_APPROX(x[6], 4.9727297349E-02)
1259 Операция — x<< 1300 ,1500 ,500 ,75 ,1 ,0.4 ,0.05
1261 Вызывает lm.resetParameters()
1262 Вызывает lm.setFtol(1.E4*NumTraits<double>::epsilon())
1263 Вызывает lm.setXtol(1.E4*NumTraits<double>::epsilon())
1264 Записывает в info значение lm.minimize(x)
1267 Вызывает VERIFY_IS_EQUAL(info, 1)
1268 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 29)
1269 Вызывает VERIFY_IS_EQUAL(lm.njev(), 28)
1271 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 5.6427082397E+03)
1273 Вызывает VERIFY_IS_APPROX(x[0], 1.2881396800E+03)
1274 Вызывает VERIFY_IS_APPROX(x[1], 1.4910792535E+03)
1275 Вызывает VERIFY_IS_APPROX(x[2], 5.8323836877E+02)
1276 Вызывает VERIFY_IS_APPROX(x[3], 7.5416644291E+01)
1277 Вызывает VERIFY_IS_APPROX(x[4], 9.6629502864E-01)
1278 Вызывает VERIFY_IS_APPROX(x[5], 3.9797285797E-01)
1279 Вызывает VERIFY_IS_APPROX(x[6], 4.9727297349E-02)
```

<a id="sym-1807190"></a>

## rat43_functor::rat43_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1284 · function

```
rat43_functor::rat43_functor(void)
```

AST · строки 1284–1284

```
1284 Инициализирует — : DenseFunctor<double>(4,15)
1284 Пустое тело функции.
```

<a id="sym-1807191"></a>

## rat43_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1287 · function

```
int rat43_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 1287–1294

```
1289 Вызывает assert(b.size()==4)
1290 Вызывает assert(fvec.size()==15)
1291 Цикл — for(int i=0; i<15; i++)
1292   Записывает в fvec[i] значение b[0] * pow(1.+exp(b[1]-b[2]*x[i]),-1./b[3]) - y[i]
1293 Возвращает 0
```

<a id="sym-1807192"></a>

## rat43_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1295 · function

```
int rat43_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 1295–1309

```
1297 Вызывает assert(b.size()==4)
1298 Вызывает assert(fjac.rows()==15)
1299 Вызывает assert(fjac.cols()==4)
1300 Цикл — for(int i=0; i<15; i++)
1301   Объявляет — double e = exp(b[1]-b[2]*x[i]);
1302   Объявляет — double power = -1./b[3];
1303   Записывает в fjac(i,0) значение pow(1.+e, power)
1304   Записывает в fjac(i,1) значение power*b[0]*e*pow(1.+e, power-1.)
1305   Записывает в fjac(i,2) значение -power*b[0]*e*x[i]*pow(1.+e, power-1.)
1306   Записывает в fjac(i,3) значение b[0]*power*power*log(1.+e)*pow(1.+e, power)
1308 Возвращает 0
```

<a id="sym-1807193"></a>

## testNistRat43

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1315 · function

```
void testNistRat43(void)
```

AST · строки 1315–1366

```
1317 Объявляет — const int n=4;
1318 Объявляет — int info;
1320 Объявляет — VectorXd x(n);
1325 Операция — x<< 100., 10., 1., 1.
1327 Объявляет — rat43_functor functor;
1328 Объявляет — LevenbergMarquardt<rat43_functor> lm(functor);
1329 Вызывает lm.setFtol(1.E6*NumTraits<double>::epsilon())
1330 Вызывает lm.setXtol(1.E6*NumTraits<double>::epsilon())
1331 Записывает в info значение lm.minimize(x)
1334 Вызывает VERIFY_IS_EQUAL(info, 1)
1335 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 27)
1336 Вызывает VERIFY_IS_EQUAL(lm.njev(), 20)
1338 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 8.7864049080E+03)
1340 Вызывает VERIFY_IS_APPROX(x[0], 6.9964151270E+02)
1341 Вызывает VERIFY_IS_APPROX(x[1], 5.2771253025E+00)
1342 Вызывает VERIFY_IS_APPROX(x[2], 7.5962938329E-01)
1343 Вызывает VERIFY_IS_APPROX(x[3], 1.2792483859E+00)
1348 Операция — x<< 700., 5., 0.75, 1.3
1350 Вызывает lm.resetParameters()
1351 Вызывает lm.setFtol(1.E5*NumTraits<double>::epsilon())
1352 Вызывает lm.setXtol(1.E5*NumTraits<double>::epsilon())
1353 Записывает в info значение lm.minimize(x)
1356 Вызывает VERIFY_IS_EQUAL(info, 1)
1357 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 9)
1358 Вызывает VERIFY_IS_EQUAL(lm.njev(), 8)
1360 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 8.7864049080E+03)
1362 Вызывает VERIFY_IS_APPROX(x[0], 6.9964151270E+02)
1363 Вызывает VERIFY_IS_APPROX(x[1], 5.2771253025E+00)
1364 Вызывает VERIFY_IS_APPROX(x[2], 7.5962938329E-01)
1365 Вызывает VERIFY_IS_APPROX(x[3], 1.2792483859E+00)
```

<a id="sym-1807194"></a>

## eckerle4_functor::eckerle4_functor

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1372 · function

```
eckerle4_functor::eckerle4_functor(void)
```

AST · строки 1372–1372

```
1372 Инициализирует — : DenseFunctor<double>(3,35)
1372 Пустое тело функции.
```

<a id="sym-1807195"></a>

## eckerle4_functor::operator ()

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1375 · function

```
int eckerle4_functor::operator ()(const VectorXd & b,VectorXd & fvec)
```

AST · строки 1375–1382

```
1377 Вызывает assert(b.size()==3)
1378 Вызывает assert(fvec.size()==35)
1379 Цикл — for(int i=0; i<35; i++)
1380   Записывает в fvec[i] значение b[0]/b[1] * exp(-0.5*(x[i]-b[2])*(x[i]-b[2])/(b[1]*b[1])) - y[i]
1381 Возвращает 0
```

<a id="sym-1807196"></a>

## eckerle4_functor::df

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1383 · function

```
int eckerle4_functor::df(const VectorXd & b,MatrixXd & fjac)
```

AST · строки 1383–1396

```
1385 Вызывает assert(b.size()==3)
1386 Вызывает assert(fjac.rows()==35)
1387 Вызывает assert(fjac.cols()==3)
1388 Цикл — for(int i=0; i<35; i++)
1389   Объявляет — double b12 = b[1]*b[1];
1390   Объявляет — double e = exp(-0.5*(x[i]-b[2])*(x[i]-b[2])/b12);
1391   Записывает в fjac(i,0) значение e / b[1]
1392   Записывает в fjac(i,1) значение ((x[i]-b[2])*(x[i]-b[2])/b12-1.) * b[0]*e/b12
1393   Записывает в fjac(i,2) значение (x[i]-b[2])*e*b[0]/b[1]/b12
1395 Возвращает 0
```

<a id="sym-1807197"></a>

## testNistEckerle4

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1402 · function

```
void testNistEckerle4(void)
```

AST · строки 1402–1446

```
1404 Объявляет — const int n=3;
1405 Объявляет — int info;
1407 Объявляет — VectorXd x(n);
1412 Операция — x<< 1., 10., 500.
1414 Объявляет — eckerle4_functor functor;
1415 Объявляет — LevenbergMarquardt<eckerle4_functor> lm(functor);
1416 Записывает в info значение lm.minimize(x)
1419 Вызывает VERIFY_IS_EQUAL(info, 1)
1420 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 18)
1421 Вызывает VERIFY_IS_EQUAL(lm.njev(), 15)
1423 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 1.4635887487E-03)
1425 Вызывает VERIFY_IS_APPROX(x[0], 1.5543827178)
1426 Вызывает VERIFY_IS_APPROX(x[1], 4.0888321754)
1427 Вызывает VERIFY_IS_APPROX(x[2], 4.5154121844E+02)
1432 Операция — x<< 1.5, 5., 450.
1434 Записывает в info значение lm.minimize(x)
1437 Вызывает VERIFY_IS_EQUAL(info, 1)
1438 Вызывает VERIFY_IS_EQUAL(lm.nfev(), 7)
1439 Вызывает VERIFY_IS_EQUAL(lm.njev(), 6)
1441 Вызывает VERIFY_IS_APPROX(lm.fvec().squaredNorm(), 1.4635887487E-03)
1443 Вызывает VERIFY_IS_APPROX(x[0], 1.5543827178)
1444 Вызывает VERIFY_IS_APPROX(x[1], 4.0888321754)
1445 Вызывает VERIFY_IS_APPROX(x[2], 4.5154121844E+02)
```

<a id="sym-1807198"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/levenberg_marquardt.cpp, строка 1448 · function

```
EIGEN_DECLARE_TEST(levenberg_marquardt)
```

AST · строки 1448–1477

```
1451 Вызывает CALL_SUBTEST(testLmder1())
1452 Вызывает CALL_SUBTEST(testLmder())
1453 Вызывает CALL_SUBTEST(testLmdif1())
1456 Вызывает CALL_SUBTEST(testLmdif())
1459 Вызывает CALL_SUBTEST(testNistMisra1a())
1460 Вызывает CALL_SUBTEST(testNistChwirut2())
1463 Вызывает CALL_SUBTEST(testNistHahn1())
1464 Вызывает CALL_SUBTEST(testNistMisra1d())
1465 Вызывает CALL_SUBTEST(testNistMGH17())
1466 Вызывает CALL_SUBTEST(testNistLanczos1())
1469 Вызывает CALL_SUBTEST(testNistRat42())
1470 Вызывает CALL_SUBTEST(testNistMGH10())
1471 Вызывает CALL_SUBTEST(testNistBoxBOD())
1473 Вызывает CALL_SUBTEST(testNistBennett5())
1474 Вызывает CALL_SUBTEST(testNistThurber())
1475 Вызывает CALL_SUBTEST(testNistRat43())
1476 Вызывает CALL_SUBTEST(testNistEckerle4())
```

<a id="sym-1807199"></a>

## binom

Source/ThirdParty/Eigen/unsupported/test/matrix_exponential.cpp, строка 12 · function

```
double binom(int n,int k)
```

AST · строки 12–18

```
14 Объявляет — double res = 1;
15 Цикл — for (int i=0; i<k; i++)
16   Записывает в res значение res * (n-k+i+1) / (i+1)
17 Возвращает res
```

<a id="sym-1807200"></a>

## expfn

Source/ThirdParty/Eigen/unsupported/test/matrix_exponential.cpp, строка 21 · function

```
T expfn(T x,int)
```

Возвращает результат std::exp с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает std::exp(x)
```

<a id="sym-1807201"></a>

## test2dRotation

Source/ThirdParty/Eigen/unsupported/test/matrix_exponential.cpp, строка 27 · function

```
void test2dRotation(double tol)
```

AST · строки 27–46

```
29 Объявляет — Matrix<T,2,2> A, B, C;
30 Объявляет — T angle;
32 Операция — A << 0, 1, -1, 0
33 Цикл — for (int i=0; i<=20; i++)
35   Записывает в angle значение static_cast<T>(pow(10, i / 5. - 2))
36   Операция — B << std::cos(angle), std::sin(angle), -std::sin(angle), std::cos(angle)
38   Записывает в C значение (angle*A).matrixFunction(expfn)
39   Операция — std::cout << "test2dRotation: i = " << i << "   error funm = " << relerr(C, B)
40   Вызывает VERIFY(C.isApprox(B, static_cast<T>(tol)))
42   Записывает в C значение (angle*A).exp()
43   Операция — std::cout << "   error expm = " << relerr(C, B) << "\n"
44   Вызывает VERIFY(C.isApprox(B, static_cast<T>(tol)))
```

<a id="sym-1807202"></a>

## test2dHyperbolicRotation

Source/ThirdParty/Eigen/unsupported/test/matrix_exponential.cpp, строка 49 · function

```
void test2dHyperbolicRotation(double tol)
```

AST · строки 49–71

```
51 Объявляет — Matrix<std::complex<T>,2,2> A, B, C;
52 Объявляет — std::complex<T> imagUnit(0,1);
53 Объявляет — T angle, ch, sh;
55 Цикл — for (int i=0; i<=20; i++)
57   Записывает в angle значение static_cast<T>((i-10) / 2.0)
58   Записывает в ch значение std::cosh(angle)
59   Записывает в sh значение std::sinh(angle)
60   Операция — A << 0, angle*imagUnit, -angle*imagUnit, 0
61   Операция — B << ch, sh*imagUnit, -sh*imagUnit, ch
63   Записывает в C значение A.matrixFunction(expfn)
64   Операция — std::cout << "test2dHyperbolicRotation: i = " << i << "   error funm = " << relerr(C, B)
65   Вызывает VERIFY(C.isApprox(B, static_cast<T>(tol)))
67   Записывает в C значение A.exp()
68   Операция — std::cout << "   error expm = " << relerr(C, B) << "\n"
69   Вызывает VERIFY(C.isApprox(B, static_cast<T>(tol)))
```

<a id="sym-1807203"></a>

## testPascal

Source/ThirdParty/Eigen/unsupported/test/matrix_exponential.cpp, строка 74 · function

```
void testPascal(double tol)
```

AST · строки 74–95

```
76 Цикл — for (int size=1; size<20; size++)
78   Объявляет — Matrix<T,Dynamic,Dynamic> A(size,size), B(size,size), C(size,size);
79   Вызывает A.setZero()
80   Цикл — for (int i=0; i<size-1; i++)
81     Записывает в A(i+1,i) значение static_cast<T>(i+1)
82   Вызывает B.setZero()
83   Цикл — for (int i=0; i<size; i++)
84     Цикл — for (int j=0; j<=i; j++)
85       Записывает в B(i,j) значение static_cast<T>(binom(i,j))
87   Записывает в C значение A.matrixFunction(expfn)
88   Операция — std::cout << "testPascal: size = " << size << "   error funm = " << relerr(C, B)
89   Вызывает VERIFY(C.isApprox(B, static_cast<T>(tol)))
91   Записывает в C значение A.exp()
92   Операция — std::cout << "   error expm = " << relerr(C, B) << "\n"
93   Вызывает VERIFY(C.isApprox(B, static_cast<T>(tol)))
```

<a id="sym-1807204"></a>

## randomTest

Source/ThirdParty/Eigen/unsupported/test/matrix_exponential.cpp, строка 98 · function

```
void randomTest(const MatrixType & m,double tol)
```

AST · строки 98–120

```
103 Объявляет — typename MatrixType::Index rows = m.rows();
104 Объявляет — typename MatrixType::Index cols = m.cols();
105 Объявляет — MatrixType m1(rows, cols), m2(rows, cols), identity = MatrixType::Identity(rows, cols);
107 Операция — typedef typename NumTraits<typename internal::traits<MatrixType>::Scalar>::Real RealScalar;
109 Цикл — for(int i = 0; i < g_repeat; i++)
110   Записывает в m1 значение MatrixType::Random(rows, cols)
112   Записывает в m2 значение m1.matrixFunction(expfn) * (-m1).matrixFunction(expfn)
113   Операция — std::cout << "randomTest: error funm = " << relerr(identity, m2)
114   Вызывает VERIFY(identity.isApprox(m2, static_cast<RealScalar>(tol)))
116   Записывает в m2 значение m1.exp() * (-m1).exp()
117   Операция — std::cout << "   error expm = " << relerr(identity, m2) << "\n"
118   Вызывает VERIFY(identity.isApprox(m2, static_cast<RealScalar>(tol)))
```

<a id="sym-1807205"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/matrix_exponential.cpp, строка 122 · function

```
EIGEN_DECLARE_TEST(matrix_exponential)
```

AST · строки 122–141

```
124 Вызывает CALL_SUBTEST_2(test2dRotation<double>(1e-13))
125 Вызывает CALL_SUBTEST_1(test2dRotation<float>(2e-5))
126 Вызывает CALL_SUBTEST_8(test2dRotation<long double>(1e-13))
127 Вызывает CALL_SUBTEST_2(test2dHyperbolicRotation<double>(1e-14))
128 Вызывает CALL_SUBTEST_1(test2dHyperbolicRotation<float>(1e-5))
129 Вызывает CALL_SUBTEST_8(test2dHyperbolicRotation<long double>(1e-14))
130 Вызывает CALL_SUBTEST_6(testPascal<float>(1e-6))
131 Вызывает CALL_SUBTEST_5(testPascal<double>(1e-15))
132 Вызывает CALL_SUBTEST_2(randomTest(Matrix2d(), 1e-13))
133 Вызывает CALL_SUBTEST_7(randomTest(Matrix<double,3,3,RowMajor>(), 1e-13))
134 Вызывает CALL_SUBTEST_3(randomTest(Matrix4cd(), 1e-13))
135 Вызывает CALL_SUBTEST_4(randomTest(MatrixXd(8,8), 1e-13))
136 Вызывает CALL_SUBTEST_1(randomTest(Matrix2f(), 1e-4))
137 Вызывает CALL_SUBTEST_5(randomTest(Matrix3cf(), 1e-4))
138 Вызывает CALL_SUBTEST_1(randomTest(Matrix4f(), 1e-4))
139 Вызывает CALL_SUBTEST_6(randomTest(MatrixXf(8,8), 1e-4))
140 Вызывает CALL_SUBTEST_9(randomTest(Matrix<long double,Dynamic,Dynamic>(7,7), 1e-13))
```

<a id="sym-1807206"></a>

## test_isApprox_abs

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 18 · function

```
bool test_isApprox_abs(const Type1 & a,const Type2 & b)
```

AST · строки 18–21

```
20 Возвращает ((a-b).array().abs() < test_precision<typename Type1::RealScalar>()).all()
```

<a id="sym-1807207"></a>

## randomMatrixWithRealEivals

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 26 · function

```
MatrixType randomMatrixWithRealEivals(const Index size)
```

AST · строки 26–38

```
28 Операция — typedef typename MatrixType::Scalar Scalar;
29 Операция — typedef typename MatrixType::RealScalar RealScalar;
30 Объявляет — MatrixType diag = MatrixType::Zero(size, size);
31 Цикл — for (Index i = 0; i < size; ++i)
32   Записывает в diag(i, i) значение Scalar(RealScalar(internal::random<int>(0,2))) + internal::random<Scalar>() * Scalar(RealScalar(0.01))
35 Объявляет — MatrixType A = MatrixType::Random(size, size);
36 Объявляет — HouseholderQR<MatrixType> QRofA(A);
37 Возвращает QRofA.householderQ().inverse() * diag * QRofA.householderQ()
```

<a id="sym-1807208"></a>

## randomMatrixWithImagEivals::run

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 44 · prototype

```
MatrixType randomMatrixWithImagEivals::run(const Index size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1808.md#sym-1807209) · [вариант 2](symbols-1808.md#sym-1807210)

Комментарий исходника

```
Returns a matrix with eigenvalues clustered around 0 and +/- i.
```

<a id="sym-1807209"></a>

## randomMatrixWithImagEivals::run

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 51 · function

```
MatrixType randomMatrixWithImagEivals::run(const Index size)
```

AST · строки 51–71

```
53 Операция — typedef typename MatrixType::Scalar Scalar;
54 Объявляет — MatrixType diag = MatrixType::Zero(size, size);
55 Объявляет — Index i = 0;
56 Цикл с условием — while (i < size)
57   Объявляет — Index randomInt = internal::random<Index>(-1, 1);
58   Если (randomInt == 0 || i == size-1)
59     Записывает в diag(i, i) значение internal::random<Scalar>() * Scalar(0.01)
60     Операция — ++i
61   Иначе
62     Объявляет — Scalar alpha = Scalar(randomInt) + internal::random<Scalar>() * Scalar(0.01);
63     Записывает в diag(i, i+1) значение alpha
64     Записывает в diag(i+1, i) значение -alpha
65     Обновляет i операцией += с 2
68 Объявляет — MatrixType A = MatrixType::Random(size, size);
69 Объявляет — HouseholderQR<MatrixType> QRofA(A);
70 Возвращает QRofA.householderQ().inverse() * diag * QRofA.householderQ()
```

<a id="sym-1807210"></a>

## randomMatrixWithImagEivals::run

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 78 · function

```
MatrixType randomMatrixWithImagEivals::run(const Index size)
```

AST · строки 78–91

```
80 Операция — typedef typename MatrixType::Scalar Scalar;
81 Операция — typedef typename MatrixType::RealScalar RealScalar;
82 Объявляет — const Scalar imagUnit(0, 1);
83 Объявляет — MatrixType diag = MatrixType::Zero(size, size);
84 Цикл — for (Index i = 0; i < size; ++i)
85   Записывает в diag(i, i) значение Scalar(RealScalar(internal::random<Index>(-1, 1))) * imagUnit + internal::random<Scalar>() * Scalar(RealScalar(0.01))
88 Объявляет — MatrixType A = MatrixType::Random(size, size);
89 Объявляет — HouseholderQR<MatrixType> QRofA(A);
90 Возвращает QRofA.householderQ().inverse() * diag * QRofA.householderQ()
```

<a id="sym-1807211"></a>

## testMatrixExponential

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 96 · function

```
void testMatrixExponential(const MatrixType & A)
```

AST · строки 96–103

```
98 Операция — typedef typename internal::traits<MatrixType>::Scalar Scalar;
99 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
100 Операция — typedef std::complex<RealScalar> ComplexScalar;
102 Вызывает VERIFY_IS_APPROX(A.exp(), A.matrixFunction(internal::stem_function_exp<ComplexScalar>))
```

<a id="sym-1807212"></a>

## testMatrixLogarithm

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 106 · function

```
void testMatrixLogarithm(const MatrixType & A)
```

AST · строки 106–122

```
108 Операция — typedef typename internal::traits<MatrixType>::Scalar Scalar;
109 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
111 Объявляет — MatrixType scaledA;
112 Объявляет — RealScalar maxImagPartOfSpectrum = A.eigenvalues().imag().cwiseAbs().maxCoeff();
113 Если (maxImagPartOfSpectrum >= RealScalar(0.9L * EIGEN_PI))
114   Записывает в scaledA значение A * RealScalar(0.9L * EIGEN_PI) / maxImagPartOfSpectrum
115 Иначе
116   Записывает в scaledA значение A
119 Объявляет — MatrixType expA = scaledA.exp();
120 Объявляет — MatrixType logExpA = expA.log();
121 Вызывает VERIFY_IS_APPROX(logExpA, scaledA)
```

<a id="sym-1807213"></a>

## testHyperbolicFunctions

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 125 · function

```
void testHyperbolicFunctions(const MatrixType & A)
```

AST · строки 125–131

```
129 Вызывает VERIFY_IS_APPROX_ABS(A.sinh(), (A.exp() - (-A).exp()) / 2)
130 Вызывает VERIFY_IS_APPROX_ABS(A.cosh(), (A.exp() + (-A).exp()) / 2)
```

<a id="sym-1807214"></a>

## testGonioFunctions

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 134 · function

```
void testGonioFunctions(const MatrixType & A)
```

AST · строки 134–155

```
136 Операция — typedef typename MatrixType::Scalar Scalar;
137 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
138 Операция — typedef std::complex<RealScalar> ComplexScalar;
139 Операция — typedef Matrix<ComplexScalar, MatrixType::RowsAtCompileTime, MatrixType::ColsAtCompileTime, MatrixType::Options> ComplexMatrix;
142 Объявляет — ComplexScalar imagUnit(0,1);
143 Объявляет — ComplexScalar two(2,0);
145 Объявляет — ComplexMatrix Ac = A.template cast<ComplexScalar>();
147 Объявляет — ComplexMatrix exp_iA = (imagUnit * Ac).exp();
148 Объявляет — ComplexMatrix exp_miA = (-imagUnit * Ac).exp();
150 Объявляет — ComplexMatrix sinAc = A.sin().template cast<ComplexScalar>();
151 Вызывает VERIFY_IS_APPROX_ABS(sinAc, (exp_iA - exp_miA) / (two*imagUnit))
153 Объявляет — ComplexMatrix cosAc = A.cos().template cast<ComplexScalar>();
154 Вызывает VERIFY_IS_APPROX_ABS(cosAc, (exp_iA + exp_miA) / 2)
```

<a id="sym-1807215"></a>

## testMatrix

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 158 · function

```
void testMatrix(const MatrixType & A)
```

AST · строки 158–164

```
160 Вызывает testMatrixExponential(A)
161 Вызывает testMatrixLogarithm(A)
162 Вызывает testHyperbolicFunctions(A)
163 Вызывает testGonioFunctions(A)
```

<a id="sym-1807216"></a>

## testMatrixType

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 167 · function

```
void testMatrixType(const MatrixType & m)
```

AST · строки 167–178

```
172 Объявляет — const Index size = m.rows();
173 Цикл — for (int i = 0; i < g_repeat; i++)
174   Вызывает testMatrix(MatrixType::Random(size, size).eval())
175   Вызывает testMatrix(randomMatrixWithRealEivals<MatrixType>(size))
176   Вызывает testMatrix(randomMatrixWithImagEivals<MatrixType>::run(size))
```

<a id="sym-1807217"></a>

## testMapRef

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 181 · function

```
void testMapRef(const MatrixType & A)
```

AST · строки 181–210

```
185 Объявляет — Index size = A.rows();
186 Объявляет — MatrixType X;
186 Вызывает X.setRandom(size, size)
187 Объявляет — MatrixType Y(size,size);
188 Объявляет — Ref< MatrixType> R(Y);
189 Объявляет — Ref<const MatrixType> Rc(X);
190 Объявляет — Map< MatrixType> M(Y.data(), size, size);
191 Объявляет — Map<const MatrixType> Mc(X.data(), size, size);
193 Записывает в X значение X*X
194 Записывает в Y значение X.sqrt()
195 Записывает в R значение Rc.sqrt()
196 Записывает в M значение Mc.sqrt()
197 Записывает в Y значение X.exp()
198 Записывает в R значение Rc.exp()
199 Записывает в M значение Mc.exp()
200 Записывает в X значение Y
201 Записывает в Y значение X.log()
202 Записывает в R значение Rc.log()
203 Записывает в M значение Mc.log()
205 Записывает в Y значение X.cos() + Rc.cos() + Mc.cos()
206 Записывает в Y значение X.sin() + Rc.sin() + Mc.sin()
208 Записывает в Y значение X.cosh() + Rc.cosh() + Mc.cosh()
209 Записывает в Y значение X.sinh() + Rc.sinh() + Mc.sinh()
```

<a id="sym-1807218"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/matrix_function.cpp, строка 213 · function

```
EIGEN_DECLARE_TEST(matrix_function)
```

AST · строки 213–227

```
215 Вызывает CALL_SUBTEST_1(testMatrixType(Matrix<float,1,1>()))
216 Вызывает CALL_SUBTEST_2(testMatrixType(Matrix3cf()))
217 Вызывает CALL_SUBTEST_3(testMatrixType(MatrixXf(8,8)))
218 Вызывает CALL_SUBTEST_4(testMatrixType(Matrix2d()))
219 Вызывает CALL_SUBTEST_5(testMatrixType(Matrix<double,5,5,RowMajor>()))
220 Вызывает CALL_SUBTEST_6(testMatrixType(Matrix4cd()))
221 Вызывает CALL_SUBTEST_7(testMatrixType(MatrixXd(13,13)))
223 Вызывает CALL_SUBTEST_1(testMapRef(Matrix<float,1,1>()))
224 Вызывает CALL_SUBTEST_2(testMapRef(Matrix3cf()))
225 Вызывает CALL_SUBTEST_3(testMapRef(MatrixXf(8,8)))
226 Вызывает CALL_SUBTEST_7(testMapRef(MatrixXd(13,13)))
```

<a id="sym-1807219"></a>

## processTriangularMatrix::run

Source/ThirdParty/Eigen/unsupported/test/matrix_functions.h, строка 17 · function

```
void processTriangularMatrix::run(MatrixType &,MatrixType &,const MatrixType &)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-1807220"></a>

## processTriangularMatrix::run

Source/ThirdParty/Eigen/unsupported/test/matrix_functions.h, строка 25 · function

```
void processTriangularMatrix::run(MatrixType & m,MatrixType & T,const MatrixType & U)
```

AST · строки 25–36

```
27 Объявляет — const Index size = m.cols();
29 Цикл — for (Index i=0; i < size; ++i)
30   Если (i == size - 1 || T.coeff(i+1,i) == 0)
31     Записывает в T.coeffRef(i,i) значение std::abs(T.coeff(i,i))
32   Иначе
33     Операция — ++i
35 Записывает в m значение U * T * U.transpose()
```

<a id="sym-1807221"></a>

## generateTestMatrix::run

Source/ThirdParty/Eigen/unsupported/test/matrix_functions.h, строка 45 · function

```
void generateTestMatrix::run(MatrixType & result,typename MatrixType::Index size)
```

AST · строки 45–51

```
47 Записывает в result значение MatrixType::Random(size, size)
48 Объявляет — RealSchur<MatrixType> schur(result);
49 Объявляет — MatrixType T = schur.matrixT();
50 Вызывает processTriangularMatrix<MatrixType>::run(result, T, schur.matrixU())
```

<a id="sym-1807222"></a>

## generateTestMatrix::run

Source/ThirdParty/Eigen/unsupported/test/matrix_functions.h, строка 57 · function

```
void generateTestMatrix::run(MatrixType & result,typename MatrixType::Index size)
```

AST · строки 57–60

```
59 Записывает в result значение MatrixType::Random(size, size)
```

<a id="sym-1807223"></a>

## relerr

Source/ThirdParty/Eigen/unsupported/test/matrix_functions.h, строка 64 · function

```
Derived::RealScalar relerr(const MatrixBase<Derived> & A,const MatrixBase<OtherDerived> & B)
```

AST · строки 64–67

```
66 Возвращает std::sqrt((A - B).cwiseAbs2().sum() / (std::min)(A.cwiseAbs2().sum(), B.cwiseAbs2().sum()))
```

<a id="sym-1807224"></a>

## test2dRotation

Source/ThirdParty/Eigen/unsupported/test/matrix_power.cpp, строка 13 · function

```
void test2dRotation(const T & tol)
```

AST · строки 13–31

```
15 Объявляет — Matrix<T,2,2> A, B, C;
16 Объявляет — T angle, c, s;
18 Операция — A << 0, 1, -1, 0
19 Объявляет — MatrixPower<Matrix<T,2,2> > Apow(A);
21 Цикл — for (int i=0; i<=20; ++i)
22   Записывает в angle значение std::pow(T(10), T(i-10) / T(5.))
23   Записывает в c значение std::cos(angle)
24   Записывает в s значение std::sin(angle)
25   Операция — B << c, s, -s, c
27   Записывает в C значение Apow(std::ldexp(angle,1) / T(EIGEN_PI))
28   Операция — std::cout << "test2dRotation: i = " << i << "   error powerm = " << relerr(C,B) << '\n'
29   Вызывает VERIFY(C.isApprox(B, tol))
```

<a id="sym-1807225"></a>

## test2dHyperbolicRotation

Source/ThirdParty/Eigen/unsupported/test/matrix_power.cpp, строка 34 · function

```
void test2dHyperbolicRotation(const T & tol)
```

AST · строки 34–53

```
36 Объявляет — Matrix<std::complex<T>,2,2> A, B, C;
37 Объявляет — T angle, ch = std::cosh((T)1);
38 Объявляет — std::complex<T> ish(0, std::sinh((T)1));
40 Операция — A << ch, ish, -ish, ch
41 Объявляет — MatrixPower<Matrix<std::complex<T>,2,2> > Apow(A);
43 Цикл — for (int i=0; i<=20; ++i)
44   Записывает в angle значение std::ldexp(static_cast<T>(i-10), -1)
45   Записывает в ch значение std::cosh(angle)
46   Записывает в ish значение std::complex<T>(0, std::sinh(angle))
47   Операция — B << ch, ish, -ish, ch
49   Записывает в C значение Apow(angle)
50   Операция — std::cout << "test2dHyperbolicRotation: i = " << i << "   error powerm = " << relerr(C,B) << '\n'
51   Вызывает VERIFY(C.isApprox(B, tol))
```

<a id="sym-1807226"></a>

## test3dRotation

Source/ThirdParty/Eigen/unsupported/test/matrix_power.cpp, строка 56 · function

```
void test3dRotation(const T & tol)
```

AST · строки 56–67

```
58 Объявляет — Matrix<T,3,1> v;
59 Объявляет — T angle;
61 Цикл — for (int i=0; i<=20; ++i)
62   Записывает в v значение Matrix<T,3,1>::Random()
63   Вызывает v.normalize()
64   Записывает в angle значение std::pow(T(10), T(i-10) / T(5.))
65   Вызывает VERIFY(AngleAxis<T>(angle, v).matrix().isApprox(AngleAxis<T>(1,v).matrix().pow(angle), tol))
```

<a id="sym-1807227"></a>

## testGeneral

Source/ThirdParty/Eigen/unsupported/test/matrix_power.cpp, строка 70 · function

```
void testGeneral(const MatrixType & m,const typename MatrixType::RealScalar & tol)
```

AST · строки 70–97

```
72 Операция — typedef typename MatrixType::RealScalar RealScalar;
73 Объявляет — MatrixType m1, m2, m3, m4, m5;
74 Объявляет — RealScalar x, y;
76 Цикл — for (int i=0; i < g_repeat; ++i)
77   Вызывает generateTestMatrix<MatrixType>::run(m1, m.rows())
78   Объявляет — MatrixPower<MatrixType> mpow(m1);
80   Записывает в x значение internal::random<RealScalar>()
81   Записывает в y значение internal::random<RealScalar>()
82   Записывает в m2 значение mpow(x)
83   Записывает в m3 значение mpow(y)
85   Записывает в m4 значение mpow(x+y)
86   Записывает в m5.noalias() значение m2 * m3
87   Вызывает VERIFY(m4.isApprox(m5, tol))
89   Записывает в m4 значение mpow(x*y)
90   Записывает в m5 значение m2.pow(y)
91   Вызывает VERIFY(m4.isApprox(m5, tol))
93   Записывает в m4 значение (std::abs(x) * m1).pow(y)
94   Записывает в m5 значение std::pow(std::abs(x), y) * m3
95   Вызывает VERIFY(m4.isApprox(m5, tol))
```

<a id="sym-1807228"></a>

## testSingular

Source/ThirdParty/Eigen/unsupported/test/matrix_power.cpp, строка 100 · function

```
void testSingular(const MatrixType & m_const,const typename MatrixType::RealScalar & tol)
```

AST · строки 100–130

```
104 Объявляет — MatrixType& m = const_cast<MatrixType&>(m_const);
106 Объявляет — const int IsComplex = NumTraits<typename internal::traits<MatrixType>::Scalar>::IsComplex;
107 Операция — typedef typename internal::conditional<IsComplex, TriangularView<MatrixType,Upper>, const MatrixType&>::type TriangularType;
108 Объявляет — typename internal::conditional< IsComplex, ComplexSchur<MatrixType>, RealSchur<MatrixType> >::type schur;
109 Объявляет — MatrixType T;
111 Цикл — for (int i=0; i < g_repeat; ++i)
112   Вызывает m.setRandom()
113   Вызывает m.col(0).fill(0)
115   Вызывает schur.compute(m)
116   Записывает в T значение schur.matrixT()
117   Объявляет — const MatrixType& U = schur.matrixU();
118   Вызывает processTriangularMatrix<MatrixType>::run(m, T, U)
119   Объявляет — MatrixPower<MatrixType> mpow(m);
121   Записывает в T значение T.sqrt()
122   Вызывает VERIFY(mpow(0.5L).isApprox(U * (TriangularType(T) * U.adjoint()), tol))
124   Записывает в T значение T.sqrt()
125   Вызывает VERIFY(mpow(0.25L).isApprox(U * (TriangularType(T) * U.adjoint()), tol))
127   Записывает в T значение T.sqrt()
128   Вызывает VERIFY(mpow(0.125L).isApprox(U * (TriangularType(T) * U.adjoint()), tol))
```

<a id="sym-1807229"></a>

## testLogThenExp

Source/ThirdParty/Eigen/unsupported/test/matrix_power.cpp, строка 133 · function

```
void testLogThenExp(const MatrixType & m_const,const typename MatrixType::RealScalar & tol)
```

AST · строки 133–147

```
137 Объявляет — MatrixType& m = const_cast<MatrixType&>(m_const);
139 Операция — typedef typename MatrixType::Scalar Scalar;
140 Объявляет — Scalar x;
142 Цикл — for (int i=0; i < g_repeat; ++i)
143   Вызывает generateTestMatrix<MatrixType>::run(m, m.rows())
144   Записывает в x значение internal::random<Scalar>()
145   Вызывает VERIFY(m.pow(x).isApprox((x * m.log()).exp(), tol))
```

<a id="sym-1807230"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/matrix_power.cpp, строка 153 · function

```
EIGEN_DECLARE_TEST(matrix_power)
```

AST · строки 153–204

```
155 Вызывает CALL_SUBTEST_2(test2dRotation<double>(1e-13))
156 Вызывает CALL_SUBTEST_1(test2dRotation<float>(2e-5f))
157 Вызывает CALL_SUBTEST_9(test2dRotation<long double>(1e-13L))
158 Вызывает CALL_SUBTEST_2(test2dHyperbolicRotation<double>(1e-14))
159 Вызывает CALL_SUBTEST_1(test2dHyperbolicRotation<float>(1e-5f))
160 Вызывает CALL_SUBTEST_9(test2dHyperbolicRotation<long double>(1e-14L))
162 Вызывает CALL_SUBTEST_10(test3dRotation<double>(1e-13))
163 Вызывает CALL_SUBTEST_11(test3dRotation<float>(1e-5f))
164 Вызывает CALL_SUBTEST_12(test3dRotation<long double>(1e-13L))
166 Вызывает CALL_SUBTEST_2(testGeneral(Matrix2d(), 1e-13))
167 Вызывает CALL_SUBTEST_7(testGeneral(Matrix3dRowMajor(), 1e-13))
168 Вызывает CALL_SUBTEST_3(testGeneral(Matrix4cd(), 1e-13))
169 Вызывает CALL_SUBTEST_4(testGeneral(MatrixXd(8,8), 2e-12))
170 Вызывает CALL_SUBTEST_1(testGeneral(Matrix2f(), 1e-4f))
171 Вызывает CALL_SUBTEST_5(testGeneral(Matrix3cf(), 1e-4f))
172 Вызывает CALL_SUBTEST_8(testGeneral(Matrix4f(), 1e-4f))
173 Вызывает CALL_SUBTEST_6(testGeneral(MatrixXf(2,2), 1e-3f))
174 Вызывает CALL_SUBTEST_9(testGeneral(MatrixXe(7,7), 1e-13L))
175 Вызывает CALL_SUBTEST_10(testGeneral(Matrix3d(), 1e-13))
176 Вызывает CALL_SUBTEST_11(testGeneral(Matrix3f(), 1e-4f))
177 Вызывает CALL_SUBTEST_12(testGeneral(Matrix3e(), 1e-13L))
179 Вызывает CALL_SUBTEST_2(testSingular(Matrix2d(), 1e-13))
180 Вызывает CALL_SUBTEST_7(testSingular(Matrix3dRowMajor(), 1e-13))
181 Вызывает CALL_SUBTEST_3(testSingular(Matrix4cd(), 1e-13))
182 Вызывает CALL_SUBTEST_4(testSingular(MatrixXd(8,8), 2e-12))
183 Вызывает CALL_SUBTEST_1(testSingular(Matrix2f(), 1e-4f))
184 Вызывает CALL_SUBTEST_5(testSingular(Matrix3cf(), 1e-4f))
185 Вызывает CALL_SUBTEST_8(testSingular(Matrix4f(), 1e-4f))
186 Вызывает CALL_SUBTEST_6(testSingular(MatrixXf(2,2), 1e-3f))
187 Вызывает CALL_SUBTEST_9(testSingular(MatrixXe(7,7), 1e-13L))
188 Вызывает CALL_SUBTEST_10(testSingular(Matrix3d(), 1e-13))
189 Вызывает CALL_SUBTEST_11(testSingular(Matrix3f(), 1e-4f))
190 Вызывает CALL_SUBTEST_12(testSingular(Matrix3e(), 1e-13L))
192 Вызывает CALL_SUBTEST_2(testLogThenExp(Matrix2d(), 1e-13))
193 Вызывает CALL_SUBTEST_7(testLogThenExp(Matrix3dRowMajor(), 1e-13))
194 Вызывает CALL_SUBTEST_3(testLogThenExp(Matrix4cd(), 1e-13))
195 Вызывает CALL_SUBTEST_4(testLogThenExp(MatrixXd(8,8), 2e-12))
196 Вызывает CALL_SUBTEST_1(testLogThenExp(Matrix2f(), 1e-4f))
197 Вызывает CALL_SUBTEST_5(testLogThenExp(Matrix3cf(), 1e-4f))
198 Вызывает CALL_SUBTEST_8(testLogThenExp(Matrix4f(), 1e-4f))
199 Вызывает CALL_SUBTEST_6(testLogThenExp(MatrixXf(2,2), 1e-3f))
200 Вызывает CALL_SUBTEST_9(testLogThenExp(MatrixXe(7,7), 1e-13L))
201 Вызывает CALL_SUBTEST_10(testLogThenExp(Matrix3d(), 1e-13))
202 Вызывает CALL_SUBTEST_11(testLogThenExp(Matrix3f(), 1e-4f))
203 Вызывает CALL_SUBTEST_12(testLogThenExp(Matrix3e(), 1e-13L))
```

<a id="sym-1807231"></a>

## testMatrixSqrt

Source/ThirdParty/Eigen/unsupported/test/matrix_square_root.cpp, строка 13 · function

```
void testMatrixSqrt(const MatrixType & m)
```

AST · строки 13–19

```
15 Объявляет — MatrixType A;
16 Вызывает generateTestMatrix<MatrixType>::run(A, m.rows())
17 Объявляет — MatrixType sqrtA = A.sqrt();
18 Вызывает VERIFY_IS_APPROX(sqrtA * sqrtA, A)
```

<a id="sym-1807232"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/matrix_square_root.cpp, строка 21 · function

```
EIGEN_DECLARE_TEST(matrix_square_root)
```

AST · строки 21–31

```
23 Цикл — for (int i = 0; i < g_repeat; i++)
24   Вызывает CALL_SUBTEST_1(testMatrixSqrt(Matrix3cf()))
25   Вызывает CALL_SUBTEST_2(testMatrixSqrt(MatrixXcd(12,12)))
26   Вызывает CALL_SUBTEST_3(testMatrixSqrt(Matrix4f()))
27   Вызывает CALL_SUBTEST_4(testMatrixSqrt(Matrix<double,Dynamic,Dynamic,RowMajor>(9, 9)))
28   Вызывает CALL_SUBTEST_5(testMatrixSqrt(Matrix<float,1,1>()))
29   Вызывает CALL_SUBTEST_5(testMatrixSqrt(Matrix<std::complex<float>,1,1>()))
```

<a id="sym-1807233"></a>

## test_minres_T

Source/ThirdParty/Eigen/unsupported/test/minres.cpp, строка 15 · function

```
void test_minres_T()
```

AST · строки 15–37

```
18 Объявляет — MINRES<SparseMatrix<T>, Lower, IdentityPreconditioner > minres_colmajor_lower_I;
19 Объявляет — MINRES<SparseMatrix<T>, Upper, IdentityPreconditioner > minres_colmajor_upper_I;
22 Объявляет — MINRES<SparseMatrix<T>, Lower, DiagonalPreconditioner<T> > minres_colmajor_lower_diag;
23 Объявляет — MINRES<SparseMatrix<T>, Upper, DiagonalPreconditioner<T> > minres_colmajor_upper_diag;
24 Объявляет — MINRES<SparseMatrix<T>, Lower|Upper, DiagonalPreconditioner<T> > minres_colmajor_uplo_diag;
27 Вызывает CALL_SUBTEST( check_sparse_spd_solving(minres_colmajor_lower_I) )
28 Вызывает CALL_SUBTEST( check_sparse_spd_solving(minres_colmajor_upper_I) )
30 Вызывает CALL_SUBTEST( check_sparse_spd_solving(minres_colmajor_lower_diag) )
31 Вызывает CALL_SUBTEST( check_sparse_spd_solving(minres_colmajor_upper_diag) )
32 Вызывает CALL_SUBTEST( check_sparse_spd_solving(minres_colmajor_uplo_diag) )
```

<a id="sym-1807234"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/minres.cpp, строка 39 · function

```
EIGEN_DECLARE_TEST(minres)
```

AST · строки 39–44

```
41 Вызывает CALL_SUBTEST_1(test_minres_T<double>())
```

<a id="sym-1807235"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/mpreal_support.cpp, строка 11 · function

```
EIGEN_DECLARE_TEST(mpreal_support)
```

AST · строки 11–66

```
14 Вызывает mpreal::set_default_prec(256)
15 Операция — typedef Matrix<mpreal,Eigen::Dynamic,Eigen::Dynamic> MatrixXmp;
16 Операция — typedef Matrix<std::complex<mpreal>,Eigen::Dynamic,Eigen::Dynamic> MatrixXcmp;
18 Операция — std::cerr << "epsilon =         " << NumTraits<mpreal>::epsilon() << "\n"
19 Операция — std::cerr << "dummy_precision = " << NumTraits<mpreal>::dummy_precision() << "\n"
20 Операция — std::cerr << "highest =         " << NumTraits<mpreal>::highest() << "\n"
21 Операция — std::cerr << "lowest =          " << NumTraits<mpreal>::lowest() << "\n"
22 Операция — std::cerr << "digits10 =        " << NumTraits<mpreal>::digits10() << "\n"
24 Цикл — for(int i = 0; i < g_repeat; i++)
25   Объявляет — int s = Eigen::internal::random<int>(1,100);
26   Объявляет — MatrixXmp A = MatrixXmp::Random(s,s);
27   Объявляет — MatrixXmp B = MatrixXmp::Random(s,s);
28   Объявляет — MatrixXmp S = A.adjoint() * A;
29   Объявляет — MatrixXmp X;
30   Объявляет — MatrixXcmp Ac = MatrixXcmp::Random(s,s);
31   Объявляет — MatrixXcmp Bc = MatrixXcmp::Random(s,s);
32   Объявляет — MatrixXcmp Sc = Ac.adjoint() * Ac;
33   Объявляет — MatrixXcmp Xc;
36   Вызывает VERIFY_IS_APPROX(A.real(), A)
37   Вызывает VERIFY(Eigen::internal::isApprox(A.array().abs2().sum(), A.squaredNorm()))
38   Вызывает VERIFY_IS_APPROX(A.array().exp(), exp(A.array()))
39   Вызывает VERIFY_IS_APPROX(A.array().abs2().sqrt(), A.array().abs())
40   Вызывает VERIFY_IS_APPROX(A.array().sin(), sin(A.array()))
41   Вызывает VERIFY_IS_APPROX(A.array().cos(), cos(A.array()))
44   Записывает в X значение S.selfadjointView<Lower>().llt().solve(B)
45   Вызывает VERIFY_IS_APPROX((S.selfadjointView<Lower>()*X).eval(),B)
47   Записывает в Xc значение Sc.selfadjointView<Lower>().llt().solve(Bc)
48   Вызывает VERIFY_IS_APPROX((Sc.selfadjointView<Lower>()*Xc).eval(),Bc)
51   Записывает в X значение A.lu().solve(B)
52   Вызывает VERIFY_IS_APPROX((A*X).eval(),B)
55   Объявляет — SelfAdjointEigenSolver<MatrixXmp> eig(S);
56   Вызывает VERIFY_IS_EQUAL(eig.info(), Success)
57   Вызывает VERIFY( (S.selfadjointView<Lower>() * eig.eigenvectors()).isApprox(eig.eigenvectors() * eig.eigenvalues().asDiagonal(), NumTraits<mpreal>::dummy_precision()*1e3) )
61 Объявляет — MatrixXmp A(8,3);
61 Вызывает A.setRandom()
63 Объявляет — std::stringstream stream;
64 Операция — stream << A
```

<a id="sym-1807236"></a>

## printProgramInfoLog

Source/ThirdParty/Eigen/unsupported/test/openglsupport.cpp, строка 66 · function

```
void printProgramInfoLog(GLuint objectID)
```

AST · строки 66–79

```
68 Объявляет — int infologLength, charsWritten;
69 Объявляет — GLchar *infoLog;
70 Вызывает glGetProgramiv(objectID, GL_INFO_LOG_LENGTH, &infologLength)
71 Если (infologLength > 0)
73   Записывает в infoLog значение new GLchar[infologLength]
74   Вызывает glGetProgramInfoLog(objectID, infologLength, &charsWritten, infoLog)
75   Если (charsWritten > 0)
76     Операция — std::cerr << "Program info : \n" << infoLog << std::endl
77   Операция — delete[] infoLog
```

<a id="sym-1807237"></a>

## printShaderInfoLog

Source/ThirdParty/Eigen/unsupported/test/openglsupport.cpp, строка 81 · function

```
void printShaderInfoLog(GLuint objectID)
```

AST · строки 81–94

```
83 Объявляет — int infologLength, charsWritten;
84 Объявляет — GLchar *infoLog;
85 Вызывает glGetShaderiv(objectID, GL_INFO_LOG_LENGTH, &infologLength)
86 Если (infologLength > 0)
88   Записывает в infoLog значение new GLchar[infologLength]
89   Вызывает glGetShaderInfoLog(objectID, infologLength, &charsWritten, infoLog)
90   Если (charsWritten > 0)
91     Операция — std::cerr << "Shader info : \n" << infoLog << std::endl
92   Операция — delete[] infoLog
```

<a id="sym-1807238"></a>

## createProgram

Source/ThirdParty/Eigen/unsupported/test/openglsupport.cpp, строка 96 · function

```
GLint createProgram(const char * vtx,const char * frg,bool print_errors=true)
```

AST · строки 96–155

```
98 Объявляет — GLint prg_id = glCreateProgram();
99 Объявляет — GLint vtx_id = glCreateShader(GL_VERTEX_SHADER);
100 Объявляет — GLint frg_id = glCreateShader(GL_FRAGMENT_SHADER);
101 Объявляет — GLint ok;
103 Вызывает glShaderSource(vtx_id, 1, &vtx, 0)
104 Вызывает glCompileShader(vtx_id)
105 Вызывает glGetShaderiv(vtx_id, GL_COMPILE_STATUS, &ok)
106 Если (!ok)
108   Если (print_errors)
110     Операция — std::cerr << "vtx compilation failed\n"
111     Операция — std::cerr << "Source:\n" << vtx << "\n"
112     Вызывает printShaderInfoLog(vtx_id)
114   Вызывает glDeleteShader(vtx_id)
115   Возвращает GL_ZERO
118 Вызывает glShaderSource(frg_id, 1, &frg, 0)
119 Вызывает glCompileShader(frg_id)
120 Вызывает glGetShaderiv(frg_id, GL_COMPILE_STATUS, &ok)
121 Если (!ok)
123   Если (print_errors)
125     Операция — std::cerr << "frg compilation failed.\n"
126     Операция — std::cerr << "Source:\n" << frg << "\n"
127     Вызывает printShaderInfoLog(frg_id)
129   Вызывает glDeleteShader(vtx_id)
130   Вызывает glDeleteShader(frg_id)
131   Возвращает GL_ZERO
134 Вызывает glAttachShader(prg_id, vtx_id)
135 Вызывает glAttachShader(prg_id, frg_id)
136 Вызывает glLinkProgram(prg_id)
139 Вызывает glDeleteShader(vtx_id)
140 Вызывает glDeleteShader(frg_id)
141 Вызывает glGetProgramiv(prg_id, GL_LINK_STATUS, &ok)
142 Если (!ok)
144   Если (print_errors)
146     Операция — std::cerr << "linking failed.\n"
147     Вызывает printProgramInfoLog(prg_id)
149   Вызывает glDeleteProgram(prg_id)
150   Возвращает GL_ZERO
153 Вызывает glUseProgram(prg_id)
154 Возвращает prg_id
```

<a id="sym-1807239"></a>

## createProgram

Source/ThirdParty/Eigen/unsupported/test/openglsupport.cpp, строка 157 · function

```
GLint createProgram(const std::string & vtx,const std::string & frg,bool print_errors=true)
```

AST · строки 157–160

```
159 Возвращает createProgram(vtx.c_str(), frg.c_str(), print_errors)
```

<a id="sym-1807240"></a>

## getGlslVersionString

Source/ThirdParty/Eigen/unsupported/test/openglsupport.cpp, строка 162 · function

```
std::string getGlslVersionString(int gl_major_version,int gl_minor_version)
```

AST · строки 162–209

```
164 Выбор ветви — switch (gl_major_version)
166   Ветка 2
167     Выбор ветви — switch (gl_minor_version)
169       Ветка 0
170         Возвращает "#version 110"
171       Ветка 1
172         Возвращает "#version 120"
174     Выходит из ближайшего цикла или switch — break;
175   Ветка 3
176     Выбор ветви — switch (gl_minor_version)
178       Ветка 0
179         Возвращает "#version 130"
180       Ветка 1
181         Возвращает "#version 140"
182       Ветка 2
183         Возвращает "#version 150"
184       Ветка 3
185         Возвращает "#version 330"
187     Выходит из ближайшего цикла или switch — break;
188   Ветка 4
189     Выбор ветви — switch (gl_minor_version)
191       Ветка 0
192         Возвращает "#version 400"
193       Ветка 1
194         Возвращает "#version 410"
195       Ветка 2
196         Возвращает "#version 420"
197       Ветка 3
198         Возвращает "#version 430"
199       Ветка 4
200         Возвращает "#version 440"
201       Ветка 5
202         Возвращает "#version 450"
203       Ветка 6
204         Возвращает "#version 460"
206     Выходит из ближайшего цикла или switch — break;
208 Возвращает ""
```

<a id="sym-1807241"></a>

## find_and_replace

Source/ThirdParty/Eigen/unsupported/test/openglsupport.cpp, строка 211 · function

```
void find_and_replace(std::string & str,const std::string & find,const std::string & replace)
```

AST · строки 211–223

```
216 Объявляет — size_t loc = 0;
217 Объявляет — size_t flen = find.length();
218 Объявляет — size_t rlen = replace.length();
219 Цикл с условием — while ( (loc = str.find(find, loc)) != std::string::npos)
220   Вызывает str.replace(loc, flen, replace)
221   Обновляет loc операцией += с rlen
```

<a id="sym-1807242"></a>

## format

Source/ThirdParty/Eigen/unsupported/test/openglsupport.cpp, строка 226 · function

```
std::string format(const std::string & str,const std::vector<std::string> & find,const std::vector<std::string> & replace)
```

AST · строки 226–236

```
231 Объявляет — std::string out = str;
232 Цикл — for (std::size_t i=0; i<find.size(); ++i)
233   Вызывает find_and_replace(out, find[i], replace[i])
235 Возвращает out
```

<a id="sym-1807243"></a>

## openglsupport_test_loop

Source/ThirdParty/Eigen/unsupported/test/openglsupport.cpp, строка 240 · function

```
void openglsupport_test_loop()
```

AST с фрагментами · строки 240–557

```
243 Объявляет — const GLubyte* gl_version_string = glGetString(GL_VERSION);
244 Операция — std::cerr << "GL version: " << gl_version_string << std::endl
245 Операция — std::cerr << "GLSL version: " << glGetString(GL_SHADING_LANGUAGE_VERSION) << std::endl
248 Объявляет — GLint gl_major_version = gl_version_string[0] - '0';
249 Объявляет — GLint gl_minor_version = gl_version_string[2] - '0';
250 Объявляет — bool legacy_gl = gl_major_version < 3 || (gl_major_version == 3 && gl_minor_version < 2);
253 Если (legacy_gl)
256   Объявляет — Vector3f v3f;
257   Объявляет — Matrix3f rot;
258   Вызывает glBegin(GL_POINTS)
260   Вызывает glVertex(v3f)
261   Вызывает glVertex(2*v3f+v3f)
262   Вызывает glVertex(rot*v3f)
264   Вызывает glEnd()
267   Объявляет — Matrix4f mf44;
267   Вызывает mf44.setRandom()
268   Вызывает VERIFY_MATRIX(glLoadMatrix(mf44), mf44)
269   Вызывает VERIFY_MATRIX(glMultMatrix(mf44), mf44)
270   Объявляет — Matrix4d md44;
270   Вызывает md44.setRandom()
271   Вызывает VERIFY_MATRIX(glLoadMatrix(md44), md44)
272   Вызывает VERIFY_MATRIX(glMultMatrix(md44), md44)
275   Объявляет — Quaterniond qd(AngleAxisd(internal::random<double>(), Vector3d::Random()));
276   Вызывает VERIFY_MATRIX(glRotate(qd), Projective3d(qd).matrix())
278   Объявляет — Quaternionf qf(AngleAxisf(internal::random<double>(), Vector3f::Random()));
279   Вызывает VERIFY_MATRIX(glRotate(qf), Projective3f(qf).matrix())
282   Объявляет — Transform<float,3,AffineCompact> acf3;
282   Вызывает acf3.matrix().setRandom()
283   Вызывает VERIFY_MATRIX(glLoadMatrix(acf3), Projective3f(acf3).matrix())
284   Вызывает VERIFY_MATRIX(glMultMatrix(acf3), Projective3f(acf3).matrix())
286   Объявляет — Transform<float,3,Affine> af3(acf3);
287   Вызывает VERIFY_MATRIX(glLoadMatrix(af3), Projective3f(af3).matrix())
288   Вызывает VERIFY_MATRIX(glMultMatrix(af3), Projective3f(af3).matrix())
290   Объявляет — Transform<float,3,Projective> pf3;
290   Вызывает pf3.matrix().setRandom()
291   Вызывает VERIFY_MATRIX(glLoadMatrix(pf3), Projective3f(pf3).matrix())
292   Вызывает VERIFY_MATRIX(glMultMatrix(pf3), Projective3f(pf3).matrix())
294   Объявляет — Transform<double,3,AffineCompact> acd3;
294   Вызывает acd3.matrix().setRandom()
295   Вызывает VERIFY_MATRIX(glLoadMatrix(acd3), Projective3d(acd3).matrix())
296   Вызывает VERIFY_MATRIX(glMultMatrix(acd3), Projective3d(acd3).matrix())
298   Объявляет — Transform<double,3,Affine> ad3(acd3);
299   Вызывает VERIFY_MATRIX(glLoadMatrix(ad3), Projective3d(ad3).matrix())
300   Вызывает VERIFY_MATRIX(glMultMatrix(ad3), Projective3d(ad3).matrix())
302   Объявляет — Transform<double,3,Projective> pd3;
302   Вызывает pd3.matrix().setRandom()
303   Вызывает VERIFY_MATRIX(glLoadMatrix(pd3), Projective3d(pd3).matrix())
304   Вызывает VERIFY_MATRIX(glMultMatrix(pd3), Projective3d(pd3).matrix())
308   Объявляет — Vector2f vf2;
308   Вызывает vf2.setRandom()
308   Объявляет — Vector3f vf23;
308   Операция — vf23 << vf2, 0
309   Вызывает VERIFY_MATRIX(glTranslate(vf2), Projective3f(Translation3f(vf23)).matrix())
310   Объявляет — Vector2d vd2;
310   Вызывает vd2.setRandom()
310   Объявляет — Vector3d vd23;
310   Операция — vd23 << vd2, 0
311   Вызывает VERIFY_MATRIX(glTranslate(vd2), Projective3d(Translation3d(vd23)).matrix())
313   Объявляет — Vector3f vf3;
313   Вызывает vf3.setRandom()
314   Вызывает VERIFY_MATRIX(glTranslate(vf3), Projective3f(Translation3f(vf3)).matrix())
315   Объявляет — Vector3d vd3;
315   Вызывает vd3.setRandom()
316   Вызывает VERIFY_MATRIX(glTranslate(vd3), Projective3d(Translation3d(vd3)).matrix())
318   Объявляет — Translation<float,3> tf3;
318   Вызывает tf3.vector().setRandom()
319   Вызывает VERIFY_MATRIX(glTranslate(tf3), Projective3f(tf3).matrix())
321   Объявляет — Translation<double,3> td3;
321   Вызывает td3.vector().setRandom()
322   Вызывает VERIFY_MATRIX(glTranslate(td3), Projective3d(td3).matrix())
327   Объявляет — Vector2f vf2;
327   Вызывает vf2.setRandom()
327   Объявляет — Vector3f vf23;
327   Операция — vf23 << vf2, 1
328   Вызывает VERIFY_MATRIX(glScale(vf2), Projective3f(Scaling(vf23)).matrix())
329   Объявляет — Vector2d vd2;
329   Вызывает vd2.setRandom()
329   Объявляет — Vector3d vd23;
329   Операция — vd23 << vd2, 1
330   Вызывает VERIFY_MATRIX(glScale(vd2), Projective3d(Scaling(vd23)).matrix())
332   Объявляет — Vector3f vf3;
332   Вызывает vf3.setRandom()
333   Вызывает VERIFY_MATRIX(glScale(vf3), Projective3f(Scaling(vf3)).matrix())
334   Объявляет — Vector3d vd3;
334   Вызывает vd3.setRandom()
335   Вызывает VERIFY_MATRIX(glScale(vd3), Projective3d(Scaling(vd3)).matrix())
337   Объявляет — UniformScaling<float> usf(internal::random<float>());
338   Вызывает VERIFY_MATRIX(glScale(usf), Projective3f(usf).matrix())
340   Объявляет — UniformScaling<double> usd(internal::random<double>());
341   Вызывает VERIFY_MATRIX(glScale(usd), Projective3d(usd).matrix())
343 Иначе
344   Операция — std::cerr << "Warning: fixed-function pipeline was not tested.\n"
353 Объявляет — std::vector<std::string> glsl_vars;
354 Вызывает glsl_vars.push_back("${GLSL_VERSION}")
355 Вызывает glsl_vars.push_back("${FRAG_OUTPUT_DECLARATION}")
356 Вызывает glsl_vars.push_back("${FRAG_OUTPUT_VARIABLE}")
358 Объявляет — std::vector<std::string> glsl_vals;
359 Вызывает glsl_vals.push_back(getGlslVersionString(gl_major_version, gl_minor_version))
360 Если (gl_major_version >= 3)
361   Вызывает glsl_vals.push_back("out vec4 fragColor;")
362   Вызывает glsl_vals.push_back("fragColor")
363 Иначе
364   Вызывает glsl_vals.push_back("")
365   Вызывает glsl_vals.push_back("gl_FragColor")
371 Объявляет — std::string vtx = format( "${GLSL_VERSION}\n" "void main(void) {\n" "  gl_Position = vec4(0,0,0,1);\n" "}\n", glsl_vars, glsl_vals);
378 Ветка препроцессора — #ifdef GL_VERSION_2_0
379   Если (GLEW_VERSION_2_0 && GL_VERSION_2_0)
381     Объявляет — std::string frg = format( "${GLSL_VERSION}\n" "uniform vec2 v2f;\n" "uniform vec3 v3f;\n" "uniform vec4 v4f;\n" "uniform ivec2 v2i;\n" "uniform ivec3 v3i;\n" "uniform ivec4 v4i;\n" "uniform mat2 m2f;\n" "uniform mat3 m3f;\n" "uniform mat4 m4f;\n" "${FRAG_OUTPUT_DECLARATION}\n" "void main(void) { \n" "  ${FRAG_OUTPUT_VARIABLE} = vec4(v2f[0]+v3f[0]+v4f[0])+vec4(v2i[0]+v3i[0]+v4i[0])+vec4(m2f[0][0]+m3f[0][0]+m4f[0][0]);\n" "}\n", glsl_vars, glsl_vals);
398     Объявляет — GLint prg_id = createProgram(vtx, frg);
399     Вызывает VERIFY(prg_id > 0 && "Failed to create program.")
400     Вызывает VERIFY_UNIFORM(fv, v2f, Vector2f)
401     Вызывает VERIFY_UNIFORM(fv, v3f, Vector3f)
402     Вызывает VERIFY_UNIFORM(fv, v4f, Vector4f)
403     Вызывает VERIFY_UNIFORMi(v2i, Vector2i)
404     Вызывает VERIFY_UNIFORMi(v3i, Vector3i)
405     Вызывает VERIFY_UNIFORMi(v4i, Vector4i)
406     Вызывает VERIFY_UNIFORM(fv, m2f, Matrix2f)
407     Вызывает VERIFY_UNIFORM(fv, m3f, Matrix3f)
408     Вызывает VERIFY_UNIFORM(fv, m4f, Matrix4f)
409     Вызывает glDeleteProgram(prg_id)
411   Фрагмент с неоднозначным синтаксисом — else
413 Операция — std::cerr << "Warning: opengl 2.0 was not tested.\n"
415 Ветка препроцессора — #ifdef GL_VERSION_2_1
416   Если (GLEW_VERSION_2_1 && GL_VERSION_2_1 && (gl_major_version > 2 || (gl_major_version == 2 && gl_minor_version >= 1)))
419     Объявляет — std::string frg = format( "${GLSL_VERSION}\n" "uniform mat2x3 m23f;\n" "uniform mat3x2 m32f;\n" "uniform mat2x4 m24f;\n" "uniform mat4x2 m42f;\n" "uniform mat3x4 m34f;\n" "uniform mat4x3 m43f;\n" "${FRAG_OUTPUT_DECLARATION}\n" "void main(void) {\n" "  ${FRAG_OUTPUT_VARIABLE} = vec4(m23f[0][0]+m32f[0][0]+m24f[0][0]+m42f[0][0]+m34f[0][0]+m43f[0][0]);\n" "}\n", glsl_vars, glsl_vals);
433     Объявляет — GLint prg_id = createProgram(vtx, frg);
434     Вызывает VERIFY(prg_id > 0 && "Failed to create program.")
435     Операция — typedef Matrix<float,2,3> Matrix23f;
436     Операция — typedef Matrix<float,3,2> Matrix32f;
437     Операция — typedef Matrix<float,2,4> Matrix24f;
438     Операция — typedef Matrix<float,4,2> Matrix42f;
439     Операция — typedef Matrix<float,3,4> Matrix34f;
440     Операция — typedef Matrix<float,4,3> Matrix43f;
442     Вызывает VERIFY_UNIFORM(fv, m23f, Matrix23f)
443     Вызывает VERIFY_UNIFORM(fv, m32f, Matrix32f)
444     Вызывает VERIFY_UNIFORM(fv, m24f, Matrix24f)
445     Вызывает VERIFY_UNIFORM(fv, m42f, Matrix42f)
446     Вызывает VERIFY_UNIFORM(fv, m34f, Matrix34f)
447     Вызывает VERIFY_UNIFORM(fv, m43f, Matrix43f)
448     Вызывает glDeleteProgram(prg_id)
450   Фрагмент с неоднозначным синтаксисом — else
452 Операция — std::cerr << "Warning: opengl 2.1 was not tested.\n"
454 Ветка препроцессора — #ifdef GL_VERSION_3_0
455   Если (GLEW_VERSION_3_0 && GL_VERSION_3_0 && gl_major_version >= 3)
457     Объявляет — std::string frg = format( "${GLSL_VERSION}\n" "uniform uvec2 v2ui;\n" "uniform uvec3 v3ui;\n" "uniform uvec4 v4ui;\n" "${FRAG_OUTPUT_DECLARATION}\n" "void main(void) {\n" "  ${FRAG_OUTPUT_VARIABLE} = vec4(v2ui[0]+v3ui[0]+v4ui[0]);\n" "}\n", glsl_vars, glsl_vals);
468     Объявляет — GLint prg_id = createProgram(vtx, frg);
469     Вызывает VERIFY(prg_id > 0 && "Failed to create program.")
470     Операция — typedef Matrix<unsigned int,2,1> Vector2ui;
471     Операция — typedef Matrix<unsigned int,3,1> Vector3ui;
472     Операция — typedef Matrix<unsigned int,4,1> Vector4ui;
474     Вызывает VERIFY_UNIFORMi(v2ui, Vector2ui)
475     Вызывает VERIFY_UNIFORMi(v3ui, Vector3ui)
476     Вызывает VERIFY_UNIFORMi(v4ui, Vector4ui)
477     Вызывает glDeleteProgram(prg_id)
479   Фрагмент с неоднозначным синтаксисом — else
481 Операция — std::cerr << "Warning: opengl 3.0 was not tested.\n"
484 Объявляет — bool has_fp64_native = (gl_major_version == 4 && gl_minor_version >= 1);
485 Объявляет — bool has_fp64_extension = false;
486 Ветка препроцессора — #ifdef GLEW_ARB_gpu_shader_fp64
487   Если (GLEW_ARB_gpu_shader_fp64)
490     Если (has_fp64_extension)
492       Объявляет — std::string frg = format( "${GLSL_VERSION}\n" "#extension GL_ARB_gpu_shader_fp64 : enable\n" "uniform dvec2 dv2;\n" "${FRAG_OUTPUT_DECLARATION}\n" "void main(void) {\n" "  ${FRAG_OUTPUT_VARIABLE} = vec4(dv2.x, dv2.y, dv2.x, dv2.y);\n" "}\n", glsl_vars, glsl_vals);
501       Объявляет — GLint prg_id = createProgram(vtx, frg, /*print_errors=*/false);
502       Если (prg_id)
504         Записывает в has_fp64_extension значение true
505         Вызывает glDeleteProgram(prg_id)
511 Если ( has_fp64_native || has_fp64_extension )
513   Объявляет — std::vector<std::string> glsl_vars_with_extension = glsl_vars;
514   Вызывает glsl_vars_with_extension.push_back("${GLSL_EXTENSIONS}")
515   Объявляет — std::vector<std::string> glsl_vals_with_extension = glsl_vals;
516   Если (has_fp64_extension)
518     Вызывает glsl_vals_with_extension.push_back("#extension GL_ARB_gpu_shader_fp64 : enable")
520   Иначе
522     Вызывает glsl_vals_with_extension.push_back("")
525   Объявляет — std::string frg = format( "${GLSL_VERSION}\n" "${GLSL_EXTENSIONS}\n" "uniform dvec2 v2d;\n" "uniform dvec3 v3d;\n" "uniform dvec4 v4d;\n" "${FRAG_OUTPUT_DECLARATION}\n" "void main(void) {\n" "  ${FRAG_OUTPUT_VARIABLE} = vec4(v2d[0]+v3d[0]+v4d[0]);\n" "}\n", glsl_vars_with_extension, glsl_vals_with_extension);
537   Объявляет — GLint prg_id = createProgram(vtx,frg);
538   Вызывает VERIFY(prg_id > 0 && "Failed to create program.")
539   Вызывает VERIFY_UNIFORM(dv, v2d, Vector2d)
540   Вызывает VERIFY_UNIFORM(dv, v3d, Vector3d)
541   Вызывает VERIFY_UNIFORM(dv, v4d, Vector4d)
542   Вызывает glDeleteProgram(prg_id)
544 Иначе
545   Операция — std::cerr << "Warning: dvec (fp64) was not tested.\n"
550 Ветка препроцессора — #ifdef FREEGLUT
551   Вызывает glutLeaveMainLoop()
553   Вызывает glutPostRedisplay()
554   Ветка препроцессора — #else
555     Вызывает exit(0)
```

<a id="sym-1807244"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/openglsupport.cpp, строка 559 · function

```
EIGEN_DECLARE_TEST(openglsupport)
```

AST · строки 559–600

```
561 Объявляет — int argc = 0;
562 Вызывает glutInit(&argc, 0)
564 Объявляет — GLint glut_display_mode = GLUT_DOUBLE | GLUT_RGB | GLUT_DEPTH;
566 Ветка препроцессора — #ifndef EIGEN_LEGACY_OPENGL
568   Ветка препроцессора — #if defined(__APPLE_CC__)
569     Обновляет glut_display_mode операцией |= с GLUT_3_2_CORE_PROFILE
570     Ветка препроцессора — #elif defined(FREEGLUT)
571       Вызывает glutInitContextVersion(3, 2)
572       Вызывает glutInitContextFlags(GLUT_FORWARD_COMPATIBLE)
573       Вызывает glutInitContextProfile(GLUT_CORE_PROFILE)
577 Вызывает glutInitDisplayMode(glut_display_mode)
578 Вызывает glutInitWindowPosition(0, 0)
579 Вызывает glutInitWindowSize(10, 10)
581 Объявляет — int window = glutCreateWindow("Eigen");
582 Если (window <= 0)
584   Операция — std::cerr << "Error: Unable to create GLUT Window.\n"
585   Вызывает exit(1)
588 Записывает в glewExperimental значение GL_TRUE
589 Если (glewInit() != GLEW_OK)
591   Операция — std::cerr << "Warning: Failed to initialize GLEW.\n"
592   Вызывает exit(1)
597 Вызывает glutDisplayFunc(openglsupport_test_loop)
598 Вызывает glutMainLoop()
599 Вызывает glutDestroyWindow(window)
```

<a id="sym-1807245"></a>

## polyder

Source/ThirdParty/Eigen/unsupported/test/polynomialsolver.cpp, строка 30 · function

```
PolynomialType polyder(const PolynomialType & p)
```

AST · строки 30–38

```
32 Операция — typedef typename PolynomialType::Scalar Scalar;
33 Объявляет — PolynomialType res(p.size());
34 Цикл — for(Index i=1; i<p.size(); ++i)
35   Записывает в res[i-1] значение p[i]*Scalar(i)
36 Записывает в res[p.size()-1] значение 0.
37 Возвращает res
```

<a id="sym-1807246"></a>

## aux_evalSolver

Source/ThirdParty/Eigen/unsupported/test/polynomialsolver.cpp, строка 41 · function

```
bool aux_evalSolver(const POLYNOMIAL & pols,SOLVER & psolve)
```

AST с фрагментами · строки 41–90

```
43 Операция — typedef typename POLYNOMIAL::Scalar Scalar;
44 Операция — typedef typename POLYNOMIAL::RealScalar RealScalar;
46 Операция — typedef typename SOLVER::RootsType RootsType;
47 Операция — typedef Matrix<RealScalar,Deg,1> EvalRootsType;
49 Объявляет — const Index deg = pols.size()-1;
52 Объявляет — SOLVER solve_constr (pols);
54 Вызывает psolve.compute( pols )
55 Объявляет — const RootsType& roots( psolve.roots() );
56 Объявляет — EvalRootsType evr( deg );
57 Объявляет — POLYNOMIAL pols_der = polyder(pols);
58 Объявляет — EvalRootsType der( deg );
59 Цикл — for( int i=0; i<roots.size(); ++i )
60   Записывает в evr[i] значение std::abs( poly_eval( pols, roots[i] ) )
61   Записывает в der[i] значение numext::maxi(RealScalar(1.), std::abs( poly_eval( pols_der, roots[i] ) ))
67 Объявляет — bool evalToZero = (evr.cwiseQuotient(der)).isZero( test_precision<Scalar>() );
68 Если ( !evalToZero )
70   Операция — cerr << "WRONG root: " << endl
71   Операция — cerr << "Polynomial: " << pols.transpose() << endl
72   Операция — cerr << "Roots found: " << roots.transpose() << endl
73   Операция — cerr << "Abs value of the polynomial at the roots: " << evr.transpose() << endl
74   Операция — cerr << endl
77 Объявляет — std::vector<RealScalar> rootModuli( roots.size() );
78 Объявляет — Map< EvalRootsType > aux( &rootModuli[0], roots.size() );
79 Записывает в aux значение roots.array().abs()
80 Вызывает std::sort( rootModuli.begin(), rootModuli.end() )
81 Объявляет — bool distinctModuli=true;
82 Цикл — for( size_t i=1; i<rootModuli.size() && distinctModuli; ++i )
84   Если ( internal::isApprox( rootModuli[i], rootModuli[i-1] ) )
85     Записывает в distinctModuli значение false
87 Вызывает VERIFY( evalToZero || !distinctModuli )
89 Возвращает distinctModuli
```

<a id="sym-1807247"></a>

## evalSolver

Source/ThirdParty/Eigen/unsupported/test/polynomialsolver.cpp, строка 99 · function

```
void evalSolver(const POLYNOMIAL & pols)
```

AST · строки 99–107

```
101 Операция — typedef typename POLYNOMIAL::Scalar Scalar;
103 Операция — typedef PolynomialSolver<Scalar, Deg > PolynomialSolverType;
105 Объявляет — PolynomialSolverType psolve;
106 Вызывает aux_evalSolver<Deg, POLYNOMIAL, PolynomialSolverType>( pols, psolve )
```

<a id="sym-1807248"></a>

## evalSolverSugarFunction

Source/ThirdParty/Eigen/unsupported/test/polynomialsolver.cpp, строка 113 · function

```
void evalSolverSugarFunction(const POLYNOMIAL & pols,const ROOTS & roots,const REAL_ROOTS & real_roots)
```

AST · строки 113–179

```
115 Объявляет — using std::sqrt;
116 Операция — typedef typename POLYNOMIAL::Scalar Scalar;
117 Операция — typedef typename POLYNOMIAL::RealScalar RealScalar;
119 Операция — typedef PolynomialSolver<Scalar, Deg > PolynomialSolverType;
121 Объявляет — PolynomialSolverType psolve;
122 Если ( aux_evalSolver<Deg, POLYNOMIAL, PolynomialSolverType>( pols, psolve ) )
129   Объявляет — std::vector< RealScalar > calc_realRoots;
130   Вызывает psolve.realRoots( calc_realRoots, test_precision<RealScalar>())
131   Вызывает VERIFY_IS_EQUAL( calc_realRoots.size() , (size_t)real_roots.size() )
133   Объявляет — const RealScalar psPrec = sqrt( test_precision<RealScalar>() );
135   Цикл — for( size_t i=0; i<calc_realRoots.size(); ++i )
137     Объявляет — bool found = false;
138     Цикл — for( size_t j=0; j<calc_realRoots.size()&& !found; ++j )
140       Если ( internal::isApprox( calc_realRoots[i], real_roots[j], psPrec ) )
141         Записывает в found значение true
143     Вызывает VERIFY( found )
147   Вызывает VERIFY( internal::isApprox( roots.array().abs().maxCoeff(), abs( psolve.greatestRoot() ), psPrec ) )
151   Вызывает VERIFY( internal::isApprox( roots.array().abs().minCoeff(), abs( psolve.smallestRoot() ), psPrec ) )
154   Объявляет — bool hasRealRoot;
156   Объявляет — RealScalar r = psolve.absGreatestRealRoot( hasRealRoot );
157   Вызывает VERIFY( hasRealRoot == (real_roots.size() > 0 ) )
158   Если ( hasRealRoot )
159     Вызывает VERIFY( internal::isApprox( real_roots.array().abs().maxCoeff(), abs(r), psPrec ) )
162   Записывает в r значение psolve.absSmallestRealRoot( hasRealRoot )
163   Вызывает VERIFY( hasRealRoot == (real_roots.size() > 0 ) )
164   Если ( hasRealRoot )
165     Вызывает VERIFY( internal::isApprox( real_roots.array().abs().minCoeff(), abs( r ), psPrec ) )
168   Записывает в r значение psolve.greatestRealRoot( hasRealRoot )
169   Вызывает VERIFY( hasRealRoot == (real_roots.size() > 0 ) )
170   Если ( hasRealRoot )
171     Вызывает VERIFY( internal::isApprox( real_roots.array().maxCoeff(), r, psPrec ) )
174   Записывает в r значение psolve.smallestRealRoot( hasRealRoot )
175   Вызывает VERIFY( hasRealRoot == (real_roots.size() > 0 ) )
176   Если ( hasRealRoot )
177     Вызывает VERIFY( internal::isApprox( real_roots.array().minCoeff(), r, psPrec ) )
```

<a id="sym-1807249"></a>

## polynomialsolver

Source/ThirdParty/Eigen/unsupported/test/polynomialsolver.cpp, строка 183 · function

```
void polynomialsolver(int deg)
```

AST · строки 183–208

```
185 Операция — typedef typename NumTraits<_Scalar>::Real RealScalar;
186 Операция — typedef internal::increment_if_fixed_size<_Deg> Dim;
187 Операция — typedef Matrix<_Scalar,Dim::ret,1> PolynomialType;
188 Операция — typedef Matrix<_Scalar,_Deg,1> EvalRootsType;
189 Операция — typedef Matrix<RealScalar,_Deg,1> RealRootsType;
191 Операция — cout << "Standard cases" << endl
192 Объявляет — PolynomialType pols = PolynomialType::Random(deg+1);
193 Вызывает evalSolver<_Deg,PolynomialType>( pols )
195 Операция — cout << "Hard cases" << endl
196 Объявляет — _Scalar multipleRoot = internal::random<_Scalar>();
197 Объявляет — EvalRootsType allRoots = EvalRootsType::Constant(deg,multipleRoot);
198 Вызывает roots_to_monicPolynomial( allRoots, pols )
199 Вызывает evalSolver<_Deg,PolynomialType>( pols )
201 Операция — cout << "Test sugar" << endl
202 Объявляет — RealRootsType realRoots = RealRootsType::Random(deg);
203 Вызывает roots_to_monicPolynomial( realRoots, pols )
204 Вызывает evalSolverSugarFunction<_Deg>( pols, realRoots.template cast <std::complex<RealScalar> >().eval(), realRoots )
```

<a id="sym-1807250"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/polynomialsolver.cpp, строка 210 · function

```
EIGEN_DECLARE_TEST(polynomialsolver)
```

AST · строки 210–232

```
212 Цикл — for(int i = 0; i < g_repeat; i++)
214   Вызывает CALL_SUBTEST_1( (polynomialsolver<float,1>(1)) )
215   Вызывает CALL_SUBTEST_2( (polynomialsolver<double,2>(2)) )
216   Вызывает CALL_SUBTEST_3( (polynomialsolver<double,3>(3)) )
217   Вызывает CALL_SUBTEST_4( (polynomialsolver<float,4>(4)) )
218   Вызывает CALL_SUBTEST_5( (polynomialsolver<double,5>(5)) )
219   Вызывает CALL_SUBTEST_6( (polynomialsolver<float,6>(6)) )
220   Вызывает CALL_SUBTEST_7( (polynomialsolver<float,7>(7)) )
221   Вызывает CALL_SUBTEST_8( (polynomialsolver<double,8>(8)) )
223   Вызывает CALL_SUBTEST_9( (polynomialsolver<float,Dynamic>( internal::random<int>(9,13) )) )
226   Вызывает CALL_SUBTEST_10((polynomialsolver<double,Dynamic>( internal::random<int>(9,13) )) )
229   Вызывает CALL_SUBTEST_11((polynomialsolver<float,Dynamic>(1)) )
230   Вызывает CALL_SUBTEST_12((polynomialsolver<std::complex<double>,Dynamic>(internal::random<int>(2,13))) )
```

<a id="sym-1807251"></a>

## realRoots_to_monicPolynomial_test

Source/ThirdParty/Eigen/unsupported/test/polynomialutils.cpp, строка 29 · function

```
void realRoots_to_monicPolynomial_test(int deg)
```

AST · строки 29–47

```
31 Операция — typedef internal::increment_if_fixed_size<_Deg> Dim;
32 Операция — typedef Matrix<_Scalar,Dim::ret,1> PolynomialType;
33 Операция — typedef Matrix<_Scalar,_Deg,1> EvalRootsType;
35 Объявляет — PolynomialType pols(deg+1);
36 Объявляет — EvalRootsType roots = EvalRootsType::Random(deg);
37 Вызывает roots_to_monicPolynomial( roots, pols )
39 Объявляет — EvalRootsType evr( deg );
40 Цикл — for( int i=0; i<roots.size(); ++i )
41   Записывает в evr[i] значение std::abs( poly_eval( pols, roots[i] ) )
43 Объявляет — bool evalToZero = evr.isZero( test_precision<_Scalar>() );
44 Если ( !evalToZero )
45   Операция — cerr << evr.transpose() << endl
46 Вызывает VERIFY( evalToZero )
```

<a id="sym-1807252"></a>

## realRoots_to_monicPolynomial_scalar

Source/ThirdParty/Eigen/unsupported/test/polynomialutils.cpp, строка 49 · function

```
void realRoots_to_monicPolynomial_scalar()
```

AST · строки 49–61

```
51 Вызывает CALL_SUBTEST_2( (realRoots_to_monicPolynomial_test<_Scalar,2>(2)) )
52 Вызывает CALL_SUBTEST_3( (realRoots_to_monicPolynomial_test<_Scalar,3>(3)) )
53 Вызывает CALL_SUBTEST_4( (realRoots_to_monicPolynomial_test<_Scalar,4>(4)) )
54 Вызывает CALL_SUBTEST_5( (realRoots_to_monicPolynomial_test<_Scalar,5>(5)) )
55 Вызывает CALL_SUBTEST_6( (realRoots_to_monicPolynomial_test<_Scalar,6>(6)) )
56 Вызывает CALL_SUBTEST_7( (realRoots_to_monicPolynomial_test<_Scalar,7>(7)) )
57 Вызывает CALL_SUBTEST_8( (realRoots_to_monicPolynomial_test<_Scalar,17>(17)) )
59 Вызывает CALL_SUBTEST_9( (realRoots_to_monicPolynomial_test<_Scalar,Dynamic>( internal::random<int>(18,26) )) )
```

<a id="sym-1807253"></a>

## CauchyBounds

Source/ThirdParty/Eigen/unsupported/test/polynomialutils.cpp, строка 67 · function

```
void CauchyBounds(int deg)
```

AST · строки 67–88

```
69 Операция — typedef internal::increment_if_fixed_size<_Deg> Dim;
70 Операция — typedef Matrix<_Scalar,Dim::ret,1> PolynomialType;
71 Операция — typedef Matrix<_Scalar,_Deg,1> EvalRootsType;
73 Объявляет — PolynomialType pols(deg+1);
74 Объявляет — EvalRootsType roots = EvalRootsType::Random(deg);
75 Вызывает roots_to_monicPolynomial( roots, pols )
76 Объявляет — _Scalar M = cauchy_max_bound( pols );
77 Объявляет — _Scalar m = cauchy_min_bound( pols );
78 Объявляет — _Scalar Max = roots.array().abs().maxCoeff();
79 Объявляет — _Scalar min = roots.array().abs().minCoeff();
80 Объявляет — bool eval = (M >= Max) && (m <= min);
81 Если ( !eval )
83   Операция — cerr << "Roots: " << roots << endl
84   Операция — cerr << "Bounds: (" << m << ", " << M << ")" << endl
85   Операция — cerr << "Min,Max: (" << min << ", " << Max << ")" << endl
87 Вызывает VERIFY( eval )
```

<a id="sym-1807254"></a>

## CauchyBounds_scalar

Source/ThirdParty/Eigen/unsupported/test/polynomialutils.cpp, строка 90 · function

```
void CauchyBounds_scalar()
```

AST · строки 90–102

```
92 Вызывает CALL_SUBTEST_2( (CauchyBounds<_Scalar,2>(2)) )
93 Вызывает CALL_SUBTEST_3( (CauchyBounds<_Scalar,3>(3)) )
94 Вызывает CALL_SUBTEST_4( (CauchyBounds<_Scalar,4>(4)) )
95 Вызывает CALL_SUBTEST_5( (CauchyBounds<_Scalar,5>(5)) )
96 Вызывает CALL_SUBTEST_6( (CauchyBounds<_Scalar,6>(6)) )
97 Вызывает CALL_SUBTEST_7( (CauchyBounds<_Scalar,7>(7)) )
98 Вызывает CALL_SUBTEST_8( (CauchyBounds<_Scalar,17>(17)) )
100 Вызывает CALL_SUBTEST_9( (CauchyBounds<_Scalar,Dynamic>( internal::random<int>(18,26) )) )
```

<a id="sym-1807255"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/polynomialutils.cpp, строка 104 · function

```
EIGEN_DECLARE_TEST(polynomialutils)
```

AST · строки 104–113

```
106 Цикл — for(int i = 0; i < g_repeat; i++)
108   Вызывает realRoots_to_monicPolynomial_scalar<double>()
109   Вызывает realRoots_to_monicPolynomial_scalar<float>()
110   Вызывает CauchyBounds_scalar<double>()
111   Вызывает CauchyBounds_scalar<float>()
```

<a id="sym-1807256"></a>

## test_random_setter

Source/ThirdParty/Eigen/unsupported/test/sparse_extra.cpp, строка 53 · function

```
bool test_random_setter(SparseMatrix<Scalar,Options> & sm,const DenseType & ref,const std::vector<Vector2i> & nonzeroCoords)
```

AST · строки 53–68

```
56 Вызывает sm.setZero()
57 Объявляет — SetterType w(sm);
58 Объявляет — std::vector<Vector2i> remaining = nonzeroCoords;
59 Цикл с условием — while(!remaining.empty())
61   Объявляет — int i = internal::random<int>(0,static_cast<int>(remaining.size())-1);
62   Записывает в w(remaining[i].x(),remaining[i].y()) значение ref.coeff(remaining[i].x(),remaining[i].y())
63   Записывает в remaining[i] значение remaining.back()
64   Вызывает remaining.pop_back()
67 Возвращает sm.isApprox(ref)
```

<a id="sym-1807257"></a>

## test_random_setter

Source/ThirdParty/Eigen/unsupported/test/sparse_extra.cpp, строка 71 · function

```
bool test_random_setter(DynamicSparseMatrix<T> & sm,const DenseType & ref,const std::vector<Vector2i> & nonzeroCoords)
```

AST · строки 71–83

```
73 Вызывает sm.setZero()
74 Объявляет — std::vector<Vector2i> remaining = nonzeroCoords;
75 Цикл с условием — while(!remaining.empty())
77   Объявляет — int i = internal::random<int>(0,static_cast<int>(remaining.size())-1);
78   Записывает в sm.coeffRef(remaining[i].x(),remaining[i].y()) значение ref.coeff(remaining[i].x(),remaining[i].y())
79   Записывает в remaining[i] значение remaining.back()
80   Вызывает remaining.pop_back()
82 Возвращает sm.isApprox(ref)
```

<a id="sym-1807258"></a>

## sparse_extra

Source/ThirdParty/Eigen/unsupported/test/sparse_extra.cpp, строка 85 · function

```
void sparse_extra(const SparseMatrixType & ref)
```

AST · строки 85–163

```
87 Объявляет — const Index rows = ref.rows();
88 Объявляет — const Index cols = ref.cols();
89 Операция — typedef typename SparseMatrixType::Scalar Scalar;
90 Операция — enum { Flags = SparseMatrixType::Flags }
92 Объявляет — double density = (std::max)(8./(rows*cols), 0.01);
93 Операция — typedef Matrix<Scalar,Dynamic,Dynamic> DenseMatrix;
94 Операция — typedef Matrix<Scalar,Dynamic,1> DenseVector;
95 Объявляет — Scalar eps = 1e-6;
97 Объявляет — SparseMatrixType m(rows, cols);
98 Объявляет — DenseMatrix refMat = DenseMatrix::Zero(rows, cols);
99 Объявляет — DenseVector vec1 = DenseVector::Random(rows);
101 Объявляет — std::vector<Vector2i> zeroCoords;
102 Объявляет — std::vector<Vector2i> nonzeroCoords;
103 Вызывает initSparse<Scalar>(density, refMat, m, 0, &zeroCoords, &nonzeroCoords)
105 Если (zeroCoords.size()==0 || nonzeroCoords.size()==0)
106   Завершает вызов без значения
109 Цикл — for (int i=0; i<(int)zeroCoords.size(); ++i)
111   Вызывает VERIFY_IS_MUCH_SMALLER_THAN( m.coeff(zeroCoords[i].x(),zeroCoords[i].y()), eps )
112   Если (internal::is_same<SparseMatrixType,SparseMatrix<Scalar,Flags> >::value)
113     Вызывает VERIFY_RAISES_ASSERT( m.coeffRef(zeroCoords[0].x(),zeroCoords[0].y()) = 5 )
115 Вызывает VERIFY_IS_APPROX(m, refMat)
117 Записывает в m.coeffRef(nonzeroCoords[0].x(), nonzeroCoords[0].y()) значение Scalar(5)
118 Записывает в refMat.coeffRef(nonzeroCoords[0].x(), nonzeroCoords[0].y()) значение Scalar(5)
120 Вызывает VERIFY_IS_APPROX(m, refMat)
138 Вызывает VERIFY(( test_random_setter<RandomSetter<SparseMatrixType, StdMapTraits> >(m,refMat,nonzeroCoords) ))
139 Ветка препроцессора — #ifdef EIGEN_UNORDERED_MAP_SUPPORT
140   Вызывает VERIFY(( test_random_setter<RandomSetter<SparseMatrixType, StdUnorderedMapTraits> >(m,refMat,nonzeroCoords) ))
142 Ветка препроцессора — #ifdef EIGEN_GOOGLEHASH_SUPPORT
143   Вызывает VERIFY(( test_random_setter<RandomSetter<SparseMatrixType, GoogleDenseHashMapTraits> >(m,refMat,nonzeroCoords) ))
144   Вызывает VERIFY(( test_random_setter<RandomSetter<SparseMatrixType, GoogleSparseHashMapTraits> >(m,refMat,nonzeroCoords) ))
```

<a id="sym-1807259"></a>

## check_marketio

Source/ThirdParty/Eigen/unsupported/test/sparse_extra.cpp, строка 167 · function

```
void check_marketio()
```

AST · строки 167–177

```
169 Операция — typedef Matrix<typename SparseMatrixType::Scalar, Dynamic, Dynamic> DenseMatrix;
170 Объявляет — Index rows = internal::random<Index>(1,100);
171 Объявляет — Index cols = internal::random<Index>(1,100);
172 Объявляет — SparseMatrixType m1, m2;
173 Записывает в m1 значение DenseMatrix::Random(rows, cols).sparseView()
174 Вызывает saveMarket(m1, "sparse_extra.mtx")
175 Вызывает loadMarket(m2, "sparse_extra.mtx")
176 Вызывает VERIFY_IS_EQUAL(DenseMatrix(m1),DenseMatrix(m2))
```

<a id="sym-1807260"></a>

## check_marketio_vector

Source/ThirdParty/Eigen/unsupported/test/sparse_extra.cpp, строка 180 · function

```
void check_marketio_vector()
```

AST · строки 180–188

```
182 Объявляет — Index size = internal::random<Index>(1,100);
183 Объявляет — VectorType v1, v2;
184 Записывает в v1 значение VectorType::Random(size)
185 Вызывает saveMarketVector(v1, "vector_extra.mtx")
186 Вызывает loadMarketVector(v2, "vector_extra.mtx")
187 Вызывает VERIFY_IS_EQUAL(v1,v2)
```

<a id="sym-1807261"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/sparse_extra.cpp, строка 190 · function

```
EIGEN_DECLARE_TEST(sparse_extra)
```

AST · строки 190–226

```
192 Цикл — for(int i = 0; i < g_repeat; i++)
193   Объявляет — int s = Eigen::internal::random<int>(1,50);
194   Вызывает CALL_SUBTEST_1( sparse_extra(SparseMatrix<double>(8, 8)) )
195   Вызывает CALL_SUBTEST_2( sparse_extra(SparseMatrix<std::complex<double> >(s, s)) )
196   Вызывает CALL_SUBTEST_1( sparse_extra(SparseMatrix<double>(s, s)) )
198   Вызывает CALL_SUBTEST_3( sparse_extra(DynamicSparseMatrix<double>(s, s)) )
202   Вызывает CALL_SUBTEST_3( (sparse_product<DynamicSparseMatrix<float, ColMajor> >()) )
203   Вызывает CALL_SUBTEST_3( (sparse_product<DynamicSparseMatrix<float, RowMajor> >()) )
205   Вызывает CALL_SUBTEST_4( (check_marketio<SparseMatrix<float,ColMajor,int> >()) )
206   Вызывает CALL_SUBTEST_4( (check_marketio<SparseMatrix<double,ColMajor,int> >()) )
207   Вызывает CALL_SUBTEST_4( (check_marketio<SparseMatrix<std::complex<float>,ColMajor,int> >()) )
208   Вызывает CALL_SUBTEST_4( (check_marketio<SparseMatrix<std::complex<double>,ColMajor,int> >()) )
209   Вызывает CALL_SUBTEST_4( (check_marketio<SparseMatrix<float,ColMajor,long int> >()) )
210   Вызывает CALL_SUBTEST_4( (check_marketio<SparseMatrix<double,ColMajor,long int> >()) )
211   Вызывает CALL_SUBTEST_4( (check_marketio<SparseMatrix<std::complex<float>,ColMajor,long int> >()) )
212   Вызывает CALL_SUBTEST_4( (check_marketio<SparseMatrix<std::complex<double>,ColMajor,long int> >()) )
215   Вызывает CALL_SUBTEST_5( (check_marketio_vector<Matrix<float,1,Dynamic> >()) )
216   Вызывает CALL_SUBTEST_5( (check_marketio_vector<Matrix<double,1,Dynamic> >()) )
217   Вызывает CALL_SUBTEST_5( (check_marketio_vector<Matrix<std::complex<float>,1,Dynamic> >()) )
218   Вызывает CALL_SUBTEST_5( (check_marketio_vector<Matrix<std::complex<double>,1,Dynamic> >()) )
219   Вызывает CALL_SUBTEST_5( (check_marketio_vector<Matrix<float,Dynamic,1> >()) )
220   Вызывает CALL_SUBTEST_5( (check_marketio_vector<Matrix<double,Dynamic,1> >()) )
221   Вызывает CALL_SUBTEST_5( (check_marketio_vector<Matrix<std::complex<float>,Dynamic,1> >()) )
222   Вызывает CALL_SUBTEST_5( (check_marketio_vector<Matrix<std::complex<double>,Dynamic,1> >()) )
224   Вызывает TEST_SET_BUT_UNUSED_VARIABLE(s)
```

<a id="sym-1807262"></a>

## operator <<

Source/ThirdParty/Eigen/unsupported/test/special_functions.cpp, строка 16 · function

```
Eigen::CommaInitializer<Derived> operator <<(Eigen::DenseBase<Derived> & dense,double v)
```

AST · строки 16–18

```
17 Возвращает (dense << static_cast<typename Derived::Scalar>(v))
```

<a id="sym-1807263"></a>

## operator ,

Source/ThirdParty/Eigen/unsupported/test/special_functions.cpp, строка 21 · function

```
Eigen::CommaInitializer<XprType> & operator ,(Eigen::CommaInitializer<XprType> & ci,double v)
```

Границы Ctags · строки 21–23

```
22 Возвращает (ci, static_cast<typename XprType::Scalar>(v))
```

<a id="sym-1807264"></a>

## verify_component_wise

Source/ThirdParty/Eigen/unsupported/test/special_functions.cpp, строка 26 · function

```
void verify_component_wise(const X & x,const Y & y)
```

AST · строки 26–37

```
28 Цикл — for(Index i=0; i<x.size(); ++i)
30   Если ((numext::isfinite)(y(i)))
31     Вызывает VERIFY_IS_APPROX( x(i), y(i) )
32   Иначе
32     Если ((numext::isnan)(y(i)))
33       Вызывает VERIFY((numext::isnan)(x(i)))
34     Иначе
35       Вызывает VERIFY_IS_EQUAL( x(i), y(i) )
```

<a id="sym-1807265"></a>

## array_special_functions

Source/ThirdParty/Eigen/unsupported/test/special_functions.cpp, строка 39 · function

```
void array_special_functions()
```

AST с фрагментами · строки 39–488

```
41 Объявляет — using std::abs;
42 Объявляет — using std::sqrt;
43 Операция — typedef typename ArrayType::Scalar Scalar;
44 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
46 Объявляет — Scalar plusinf = std::numeric_limits<Scalar>::infinity();
47 Объявляет — Scalar nan = std::numeric_limits<Scalar>::quiet_NaN();
49 Объявляет — Index rows = internal::random<Index>(1,30);
50 Объявляет — Index cols = 1;
54 Объявляет — ArrayType m1 = ArrayType::Random(rows,cols);
55 Ветка препроцессора — #if EIGEN_HAS_C99_MATH
56   Вызывает VERIFY_IS_APPROX(m1.lgamma(), lgamma(m1))
57   Вызывает VERIFY_IS_APPROX(m1.digamma(), digamma(m1))
58   Вызывает VERIFY_IS_APPROX(m1.erf(), erf(m1))
59   Вызывает VERIFY_IS_APPROX(m1.erfc(), erfc(m1))
64 Ветка препроцессора — #if EIGEN_HAS_C99_MATH
66   Если (!NumTraits<Scalar>::IsComplex)
70     Объявляет — ArrayType m1 = ArrayType::Random(rows,cols);
71     Объявляет — ArrayType m2 = ArrayType::Random(rows,cols);
79     Объявляет — ArrayType a = m1.abs() + Scalar(2);
80     Объявляет — ArrayType x = m2.abs() + Scalar(2);
81     Объявляет — ArrayType zero = ArrayType::Zero(rows, cols);
82     Объявляет — ArrayType one = ArrayType::Constant(rows, cols, Scalar(1.0));
83     Объявляет — ArrayType a_m1 = a - one;
84     Объявляет — ArrayType Gamma_a_x = Eigen::igammac(a, x) * a.lgamma().exp();
85     Объявляет — ArrayType Gamma_a_m1_x = Eigen::igammac(a_m1, x) * a_m1.lgamma().exp();
86     Объявляет — ArrayType gamma_a_x = Eigen::igamma(a, x) * a.lgamma().exp();
87     Объявляет — ArrayType gamma_a_m1_x = Eigen::igamma(a_m1, x) * a_m1.lgamma().exp();
91     Вызывает VERIFY_IS_APPROX(Eigen::igammac(a, zero), one)
94     Вызывает VERIFY_IS_APPROX(Gamma_a_x + gamma_a_x, a.lgamma().exp())
97     Вызывает VERIFY_IS_APPROX(Gamma_a_x, (a - Scalar(1)) * Gamma_a_m1_x + x.pow(a-Scalar(1)) * (-x).exp())
100     Вызывает VERIFY_IS_APPROX(gamma_a_x, (a - Scalar(1)) * gamma_a_m1_x - x.pow(a-Scalar(1)) * (-x).exp())
104     Объявляет — ArrayType m1 = ArrayType::Random(rows,cols);
105     Объявляет — ArrayType m2 = ArrayType::Random(rows,cols);
106     Объявляет — int max_exponent = std::numeric_limits<Scalar>::max_exponent10;
107     Объявляет — ArrayType a = m1.abs() * Scalar(pow(10., max_exponent - 1));
108     Объявляет — ArrayType x = m2.abs() * Scalar(pow(10., max_exponent - 1));
109     Цикл — for (int i = 0; i < a.size(); ++i)
110       Объявляет — Scalar igam = numext::igamma(a(i), x(i));
111       Вызывает VERIFY(0 <= igam)
112       Вызывает VERIFY(igam <= 1)
118     Объявляет — Scalar a_s[] = {Scalar(0), Scalar(1), Scalar(1.5), Scalar(4), Scalar(0.0001), Scalar(1000.5)};
119     Объявляет — Scalar x_s[] = {Scalar(0), Scalar(1), Scalar(1.5), Scalar(4), Scalar(0.0001), Scalar(1000.5)};
122     Объявляет — Scalar igamma_s[][6] = { {Scalar(0.0), nan, nan, nan, nan, nan}, {Scalar(0.0), Scalar(0.6321205588285578), Scalar(0.7768698398515702), Scalar(0.9816843611112658), Scalar(9.999500016666262e-05), Scalar(1.0)}, {Scalar(0.0), Scalar(0.4275932955291202), Scalar(0.608374823728911), Scalar(0.9539882943107686), Scalar(7.522076445089201e-07), Scalar(1.0)}, {Scalar(0.0), Scalar(0.01898815687615381), Scalar(0.06564245437845008), Scalar(0.5665298796332909), Scalar(4.166333347221828e-18), Scalar(1.0)}, {Scalar(0.0), Scalar(0.9999780593618628), Scalar(0.9999899967080838), Scalar(0.9999996219837988), Scalar(0.9991370418689945), Scalar(1.0)}, {Scalar(0.0), Scalar(0.0), Scalar(0.0), Scalar(0.0), Scalar(0.0), Scalar(0.5042041932513908)}};
137     Объявляет — Scalar igammac_s[][6] = { {nan, nan, nan, nan, nan, nan}, {Scalar(1.0), Scalar(0.36787944117144233), Scalar(0.22313016014842982), Scalar(0.018315638888734182), Scalar(0.9999000049998333), Scalar(0.0)}, {Scalar(1.0), Scalar(0.5724067044708798), Scalar(0.3916251762710878), Scalar(0.04601170568923136), Scalar(0.9999992477923555), Scalar(0.0)}, {Scalar(1.0), Scalar(0.9810118431238462), Scalar(0.9343575456215499), Scalar(0.4334701203667089), Scalar(1.0), Scalar(0.0)}, {Scalar(1.0), Scalar(2.1940638138146658e-05), Scalar(1.0003291916285e-05), Scalar(3.7801620118431334e-07), Scalar(0.0008629581310054535), Scalar(0.0)}, {Scalar(1.0), Scalar(1.0), Scalar(1.0), Scalar(1.0), Scalar(1.0), Scalar(0.49579580674813944)}};
153     Цикл — for (int i = 0; i < 6; ++i)
154       Цикл — for (int j = 0; j < 6; ++j)
155         Если ((std::isnan)(igamma_s[i][j]))
156           Вызывает VERIFY((std::isnan)(numext::igamma(a_s[i], x_s[j])))
157         Иначе
158           Вызывает VERIFY_IS_APPROX(numext::igamma(a_s[i], x_s[j]), igamma_s[i][j])
161         Если ((std::isnan)(igammac_s[i][j]))
162           Вызывает VERIFY((std::isnan)(numext::igammac(a_s[i], x_s[j])))
163         Иначе
164           Вызывает VERIFY_IS_APPROX(numext::igammac(a_s[i], x_s[j]), igammac_s[i][j])
174 Объявляет — ArrayType x(7), res(7), ref(7);
175 Операция — x << 0.5, 0.2, 0.8, 0.9, 0.1, 0.99, 0.01
176 Операция — ref << 0., -0.8416212335729142, 0.8416212335729142, 1.2815515655446004, -1.2815515655446004, 2.3263478740408408, -2.3263478740408408
177 Объявляет — CALL_SUBTEST( verify_component_wise(ref, ref); );
178 Вызывает CALL_SUBTEST( res = x.ndtri()
178 Вызывает verify_component_wise(res, ref)
178 Фрагмент с неоднозначным синтаксисом — )
178 Операция — ;
179 Вызывает CALL_SUBTEST( res = ndtri(x)
179 Вызывает verify_component_wise(res, ref)
179 Фрагмент с неоднозначным синтаксисом — )
179 Операция — ;
182 Фрагмент с неоднозначным синтаксисом — CALL_SUBTEST( ArrayType m1 = ArrayType::Random(32)
183 Операция — ;
184 Объявляет — using std::sqrt;
186 Объявляет — ArrayType cdf_val = (m1 / Scalar(sqrt(2.))).erf();
187 Записывает в cdf_val значение (cdf_val + Scalar(1)) / Scalar(2)
188 Вызывает verify_component_wise(cdf_val.ndtri(), m1)
188 Фрагмент с неоднозначным синтаксисом — )
188 Операция — ;
194 Объявляет — ArrayType x(10), q(10), res(10), ref(10);
195 Операция — x << 1.5, 4, 10.5, 10000.5, 3, 1, 0.9, 2, 3, 4
196 Операция — q << 2, 1.5, 3, 1.0001, -2.5, 1.2345, 1.2345, -1, -2, -3
197 Операция — ref << 1.61237534869, 0.234848505667, 1.03086757337e-5, 0.367879440865, 0.054102025820864097, plusinf, nan, plusinf, nan, plusinf
198 Объявляет — CALL_SUBTEST( verify_component_wise(ref, ref); );
199 Вызывает CALL_SUBTEST( res = x.zeta(q)
199 Вызывает verify_component_wise(res, ref)
199 Фрагмент с неоднозначным синтаксисом — )
199 Операция — ;
200 Вызывает CALL_SUBTEST( res = zeta(x,q)
200 Вызывает verify_component_wise(res, ref)
200 Фрагмент с неоднозначным синтаксисом — )
200 Операция — ;
205 Объявляет — ArrayType x(9), res(9), ref(9);
206 Операция — x << 1, 1.5, 4, -10.5, 10000.5, 0, -1, -2, -3
207 Операция — ref << -0.5772156649015329, 0.03648997397857645, 1.2561176684318, 2.398239129535781, 9.210340372392849, nan, nan, nan, nan
208 Объявляет — CALL_SUBTEST( verify_component_wise(ref, ref); );
210 Вызывает CALL_SUBTEST( res = x.digamma()
210 Вызывает verify_component_wise(res, ref)
210 Фрагмент с неоднозначным синтаксисом — )
210 Операция — ;
211 Вызывает CALL_SUBTEST( res = digamma(x)
211 Вызывает verify_component_wise(res, ref)
211 Фрагмент с неоднозначным синтаксисом — )
211 Операция — ;
214 Ветка препроцессора — #if EIGEN_HAS_C99_MATH
216   Объявляет — ArrayType n(16), x(16), res(16), ref(16);
217   Операция — n << 1, 1, 1, 1.5, 17, 31, 28, 8, 42, 147, 170, -1, 0, 1, 2, 3
218   Операция — x << 2, 3, 25.5, 1.5, 4.7, 11.8, 17.7, 30.2, 15.8, 54.1, 64, -1, -2, -3, -4, -5
219   Операция — ref << 0.644934066848, 0.394934066848, 0.0399946696496, nan, 293.334565435, 0.445487887616, -2.47810300902e-07, -8.29668781082e-09, -0.434562276666, 0.567742190178, -0.0108615497927, nan, nan, plusinf, nan, plusinf
220   Объявляет — CALL_SUBTEST( verify_component_wise(ref, ref); );
222   Если (sizeof(RealScalar)>=8)
225     Вызывает CALL_SUBTEST( res = polygamma(n,x)
225     Вызывает verify_component_wise(res, ref)
225     Фрагмент с неоднозначным синтаксисом — )
225     Операция — ;
227   Иначе
229     Вызывает CALL_SUBTEST( res = polygamma(n,x)
229     Вызывает verify_component_wise(res.head(8), ref.head(8))
229     Фрагмент с неоднозначным синтаксисом — )
229     Операция — ;
234 Ветка препроцессора — #if EIGEN_HAS_C99_MATH
245   Объявляет — ArrayType a(125);
246   Объявляет — ArrayType b(125);
247   Объявляет — ArrayType x(125);
248   Объявляет — ArrayType v(125);
249   Объявляет — ArrayType res(125);
251   Операция — a << 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 0.999, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999, 999.999
277   Операция — b << 0.0, 0.0, 0.0, 0.0, 0.0, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.999, 0.999, 0.999, 0.999, 0.999, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 999.999, 999.999, 999.999, 999.999, 999.999, 0.0, 0.0, 0.0, 0.0, 0.0, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.999, 0.999, 0.999, 0.999, 0.999, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 999.999, 999.999, 999.999, 999.999, 999.999, 0.0, 0.0, 0.0, 0.0, 0.0, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.999, 0.999, 0.999, 0.999, 0.999, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 999.999, 999.999, 999.999, 999.999, 999.999, 0.0, 0.0, 0.0, 0.0, 0.0, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.999, 0.999, 0.999, 0.999, 0.999, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 999.999, 999.999, 999.999, 999.999, 999.999, 0.0, 0.0, 0.0, 0.0, 0.0, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.03062277660168379, 0.999, 0.999, 0.999, 0.999, 0.999, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 31.62177660168379, 999.999, 999.999, 999.999, 999.999, 999.999
303   Операция — x << -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1, -0.1, 0.2, 0.5, 0.8, 1.1
314   Операция — v << nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, nan, 0.47972119876364683, 0.5, 0.5202788012363533, nan, nan, 0.9518683957740043, 0.9789663010413743, 0.9931729188073435, nan, nan, 0.999995949033062, 0.9999999999993698, 0.9999999999999999, nan, nan, 0.9999999999999999, 0.9999999999999999, 0.9999999999999999, nan, nan, nan, nan, nan, nan, nan, 0.006827081192655869, 0.0210336989586256, 0.04813160422599567, nan, nan, 0.20014344256217678, 0.5000000000000001, 0.7998565574378232, nan, nan, 0.9991401428435834, 0.999999999698403, 0.9999999999999999, nan, nan, 0.9999999999999999, 0.9999999999999999, 0.9999999999999999, nan, nan, nan, nan, nan, nan, nan, 1.0646600232370887e-25, 6.301722877826246e-13, 4.050966937974938e-06, nan, nan, 7.864342668429763e-23, 3.015969667594166e-10, 0.0008598571564165444, nan, nan, 6.031987710123844e-08, 0.5000000000000007, 0.9999999396801229, nan, nan, 0.9999999999999999, 0.9999999999999999, 0.9999999999999999, nan, nan, nan, nan, nan, nan, nan, 0.0, 7.029920380986636e-306, 2.2450728208591345e-101, nan, nan, 0.0, 9.275871147869727e-302, 1.2232913026152827e-97, nan, nan, 0.0, 3.0891393081932924e-252, 2.9303043666183996e-60, nan, nan, 2.248913486879199e-196, 0.5000000000004947, 0.9999999999999999, nan
335   Вызывает CALL_SUBTEST(res = betainc(a, b, x)
336   Вызывает verify_component_wise(res, v)
336   Фрагмент с неоднозначным синтаксисом — )
336   Операция — ;
341   Объявляет — ArrayType m1 = ArrayType::Random(32);
342   Объявляет — ArrayType m2 = ArrayType::Random(32);
343   Объявляет — ArrayType m3 = ArrayType::Random(32);
344   Объявляет — ArrayType one = ArrayType::Constant(32, Scalar(1.0));
345   Объявляет — const Scalar eps = std::numeric_limits<Scalar>::epsilon();
346   Объявляет — ArrayType a = (m1 * Scalar(4)).exp();
347   Объявляет — ArrayType b = (m2 * Scalar(4)).exp();
348   Объявляет — ArrayType x = m3.abs();
351   Фрагмент с неоднозначным синтаксисом — CALL_SUBTEST( ArrayType test = betainc(a, one, x)
352   Операция — ;
353   Объявляет — ArrayType expected = x.pow(a);
354   Вызывает verify_component_wise(test, expected)
354   Фрагмент с неоднозначным синтаксисом — )
354   Операция — ;
357   Фрагмент с неоднозначным синтаксисом — CALL_SUBTEST( ArrayType test = betainc(one, b, x)
358   Операция — ;
359   Объявляет — ArrayType expected = one - (one - x).pow(b);
360   Вызывает verify_component_wise(test, expected)
360   Фрагмент с неоднозначным синтаксисом — )
360   Операция — ;
363   Фрагмент с неоднозначным синтаксисом — CALL_SUBTEST( ArrayType test = betainc(a, b, x) + betainc(b, a, one - x)
364   Операция — ;
365   Объявляет — ArrayType expected = one;
366   Вызывает verify_component_wise(test, expected)
366   Фрагмент с неоднозначным синтаксисом — )
366   Операция — ;
369   Фрагмент с неоднозначным синтаксисом — CALL_SUBTEST( ArrayType num = x.pow(a) * (one - x).pow(b)
370   Операция — ;
371   Объявляет — ArrayType denom = a * (a.lgamma() + b.lgamma() - (a + b).lgamma()).exp();
374   Объявляет — ArrayType expected = betainc(a, b, x) - num / denom + eps;
375   Объявляет — ArrayType test = betainc(a + one, b, x) + eps;
376   Если (sizeof(Scalar) >= 8)
377     Вызывает verify_component_wise(test, expected)
378   Иначе
380     Вызывает verify_component_wise(test.head(8), expected.head(8))
381   Фрагмент с неоднозначным синтаксисом — )
381   Операция — ;
384   Фрагмент с неоднозначным синтаксисом — CALL_SUBTEST( // Add eps to rhs and lhs so that component-wise test doesn't result in // nans when both outputs are zeros. ArrayType num = x.pow(a) * (one - x).pow(b)
387   Операция — ;
388   Объявляет — ArrayType denom = b * (a.lgamma() + b.lgamma() - (a + b).lgamma()).exp();
389   Объявляет — ArrayType expected = betainc(a, b, x) + num / denom + eps;
390   Объявляет — ArrayType test = betainc(a, b + one, x) + eps;
391   Вызывает verify_component_wise(test, expected)
391   Фрагмент с неоднозначным синтаксисом — )
391   Операция — ;
422 Ветка препроцессора — #if EIGEN_HAS_C99_MATH
425   Объявляет — ArrayType a(30);
426   Объявляет — ArrayType x(30);
427   Объявляет — ArrayType res(30);
428   Объявляет — ArrayType v(30);
430   Операция — a << 0.01, 0.01, 0.01, 0.01, 0.01, 0.1, 0.1, 0.1, 0.1, 0.1, 1.0, 1.0, 1.0, 1.0, 1.0, 10.0, 10.0, 10.0, 10.0, 10.0, 100.0, 100.0, 100.0, 100.0, 100.0, 1000.0, 1000.0, 1000.0, 1000.0, 1000.0
434   Операция — x << 1.25668890405e-26, 1.17549435082e-38, 1.20938905072e-05, 1.17549435082e-38, 1.17549435082e-38, 5.66572070696e-16, 0.0132865061065, 0.0200034203853, 6.29263709118e-17, 1.37160367764e-06, 0.333412038288, 1.18135687766, 0.580629033777, 0.170631439426, 0.786686768458, 7.63873279537, 13.1944344379, 11.896042354, 10.5830172417, 10.5020942233, 92.8918587747, 95.003720371, 86.3715926467, 96.0330217672, 82.6389930677, 968.702906754, 969.463546828, 1001.79726022, 955.047416547, 1044.27458568
443   Операция — v << -32.7256441441, -36.4394150514, -9.66467612263, -36.4394150514, -36.4394150514, -1.0891900302, -2.66351229645, -2.48666868596, -0.929700494428, -3.56327722764, -0.455320135314, -0.391437214323, -0.491352055991, -0.350454834292, -0.471773162921, -0.104084440522, -0.0723646747909, -0.0992828975532, -0.121638215446, -0.122619605294, -0.0317670267286, -0.0359974812869, -0.0154359225363, -0.0375775365921, -0.00794899153653, -0.00777303219211, -0.00796085782042, -0.0125850719397, -0.00455500206958, -0.00476436993148
452   Вызывает CALL_SUBTEST(res = igamma_der_a(a, x)
452   Вызывает verify_component_wise(res, v)
452   Фрагмент с неоднозначным синтаксисом — )
452   Операция — ;
457   Объявляет — ArrayType alpha(30);
458   Объявляет — ArrayType sample(30);
459   Объявляет — ArrayType res(30);
460   Объявляет — ArrayType v(30);
462   Операция — alpha << 0.01, 0.01, 0.01, 0.01, 0.01, 0.1, 0.1, 0.1, 0.1, 0.1, 1.0, 1.0, 1.0, 1.0, 1.0, 10.0, 10.0, 10.0, 10.0, 10.0, 100.0, 100.0, 100.0, 100.0, 100.0, 1000.0, 1000.0, 1000.0, 1000.0, 1000.0
466   Операция — sample << 1.25668890405e-26, 1.17549435082e-38, 1.20938905072e-05, 1.17549435082e-38, 1.17549435082e-38, 5.66572070696e-16, 0.0132865061065, 0.0200034203853, 6.29263709118e-17, 1.37160367764e-06, 0.333412038288, 1.18135687766, 0.580629033777, 0.170631439426, 0.786686768458, 7.63873279537, 13.1944344379, 11.896042354, 10.5830172417, 10.5020942233, 92.8918587747, 95.003720371, 86.3715926467, 96.0330217672, 82.6389930677, 968.702906754, 969.463546828, 1001.79726022, 955.047416547, 1044.27458568
475   Операция — v << 7.42424742367e-23, 1.02004297287e-34, 0.0130155240738, 1.02004297287e-34, 1.02004297287e-34, 1.96505168277e-13, 0.525575786243, 0.713903991771, 2.32077561808e-14, 0.000179348049886, 0.635500453302, 1.27561284917, 0.878125852156, 0.41565819538, 1.03606488534, 0.885964824887, 1.16424049334, 1.10764479598, 1.04590810812, 1.04193666963, 0.965193152414, 0.976217589464, 0.93008035061, 0.98153216096, 0.909196397698, 0.98434963993, 0.984738050206, 1.00106492525, 0.97734200649, 1.02198794179
484   Вызывает CALL_SUBTEST(res = gamma_sample_der_alpha(alpha, sample)
485   Вызывает verify_component_wise(res, v)
485   Фрагмент с неоднозначным синтаксисом — )
485   Операция — ;
```

<a id="sym-1807266"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/special_functions.cpp, строка 490 · function

```
EIGEN_DECLARE_TEST(special_functions)
```

AST · строки 490–497

```
492 Вызывает CALL_SUBTEST_1(array_special_functions<ArrayXf>())
493 Вызывает CALL_SUBTEST_2(array_special_functions<ArrayXd>())
```

<a id="sym-1807267"></a>

## packetmath_real

Source/ThirdParty/Eigen/unsupported/test/special_packetmath.cpp, строка 15 · function

```
void packetmath_real()
```

AST с фрагментами · строки 15–123

```
17 Объявляет — using std::abs;
18 Операция — typedef internal::packet_traits<Scalar> PacketTraits;
19 Объявляет — const int PacketSize = internal::unpacket_traits<Packet>::size;
21 Объявляет — const int size = PacketSize*4;
22 Объявляет — EIGEN_ALIGN_MAX Scalar data1[PacketSize*4];
23 Объявляет — EIGEN_ALIGN_MAX Scalar data2[PacketSize*4];
24 Объявляет — EIGEN_ALIGN_MAX Scalar ref[PacketSize*4];
26 Ветка препроцессора — #if EIGEN_HAS_C99_MATH
28   Записывает в data1[0] значение std::numeric_limits<Scalar>::quiet_NaN()
29   Объявляет — test::packet_helper<internal::packet_traits<Scalar>::HasLGamma,Packet> h;
30   Вызывает h.store(data2, internal::plgamma(h.load(data1)))
31   Вызывает VERIFY((numext::isnan)(data2[0]))
33   Если (internal::packet_traits<Scalar>::HasErf)
34     Записывает в data1[0] значение std::numeric_limits<Scalar>::quiet_NaN()
35     Объявляет — test::packet_helper<internal::packet_traits<Scalar>::HasErf,Packet> h;
36     Вызывает h.store(data2, internal::perf(h.load(data1)))
37     Вызывает VERIFY((numext::isnan)(data2[0]))
40   Записывает в data1[0] значение std::numeric_limits<Scalar>::quiet_NaN()
41   Объявляет — test::packet_helper<internal::packet_traits<Scalar>::HasErfc,Packet> h;
42   Вызывает h.store(data2, internal::perfc(h.load(data1)))
43   Вызывает VERIFY((numext::isnan)(data2[0]))
46   Цикл — for (int i=0; i<size; ++i)
47     Записывает в data1[i] значение internal::random<Scalar>(Scalar(0),Scalar(1))
49   Вызывает CHECK_CWISE1_IF(internal::packet_traits<Scalar>::HasNdtri, numext::ndtri, internal::pndtri)
55 Объявляет — const int max_exponent = numext::mini(std::numeric_limits<Scalar>::max_exponent10-1, 6);
56 Цикл — for (int i=0; i<size; ++i)
58   Записывает в data1[i] значение internal::random<Scalar>(Scalar(-1),Scalar(1)) * Scalar(std::pow(Scalar(10), internal::random<Scalar>(Scalar(-max_exponent),Scalar(max_exponent))))
59   Записывает в data2[i] значение internal::random<Scalar>(Scalar(-1),Scalar(1)) * Scalar(std::pow(Scalar(10), internal::random<Scalar>(Scalar(-max_exponent),Scalar(max_exponent))))
62 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_i0e, internal::pbessel_i0e)
63 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_i1e, internal::pbessel_i1e)
64 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_j0, internal::pbessel_j0)
65 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_j1, internal::pbessel_j1)
71 Цикл — for (int i=0; i<size; ++i)
72   Записывает в data1[i] значение internal::random<Scalar>(Scalar(0.01),Scalar(1)) * Scalar(std::pow(Scalar(9), internal::random<Scalar>(Scalar(-1),Scalar(2))))
74   Записывает в data2[i] значение internal::random<Scalar>(Scalar(0.01),Scalar(1)) * Scalar(std::pow(Scalar(9), internal::random<Scalar>(Scalar(-1),Scalar(2))))
77 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_i0, internal::pbessel_i0)
78 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_i1, internal::pbessel_i1)
83 Объявляет — const int max_exponent = numext::mini(std::numeric_limits<Scalar>::max_exponent10-1, 5);
84 Цикл — for (int i=0; i<size; ++i)
86   Записывает в data1[i] значение internal::random<Scalar>(Scalar(0.01),Scalar(1)) * Scalar(std::pow(Scalar(10), internal::random<Scalar>(Scalar(-2),Scalar(max_exponent))))
87   Записывает в data2[i] значение internal::random<Scalar>(Scalar(0.01),Scalar(1)) * Scalar(std::pow(Scalar(10), internal::random<Scalar>(Scalar(-2),Scalar(max_exponent))))
94 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_y1, internal::pbessel_y1)
95 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_k0e, internal::pbessel_k0e)
96 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_k1e, internal::pbessel_k1e)
100 Цикл — for (int i=0; i<size; ++i)
101   Записывает в data1[i] значение internal::random<Scalar>(Scalar(0.01),Scalar(1)) * Scalar(std::pow(Scalar(9), internal::random<Scalar>(Scalar(-1),Scalar(2))))
103   Записывает в data2[i] значение internal::random<Scalar>(Scalar(0.01),Scalar(1)) * Scalar(std::pow(Scalar(9), internal::random<Scalar>(Scalar(-1),Scalar(2))))
106 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_k0, internal::pbessel_k0)
107 Вызывает CHECK_CWISE1_IF(PacketTraits::HasBessel, numext::bessel_k1, internal::pbessel_k1)
110 Цикл — for (int i=0; i<size; ++i)
111   Записывает в data1[i] значение internal::random<Scalar>(Scalar(0.01),Scalar(1)) * Scalar(std::pow(Scalar(10), internal::random<Scalar>(Scalar(-1),Scalar(2))))
113   Записывает в data2[i] значение internal::random<Scalar>(Scalar(0.01),Scalar(1)) * Scalar(std::pow(Scalar(10), internal::random<Scalar>(Scalar(-1),Scalar(2))))
117 Ветка препроцессора — #if EIGEN_HAS_C99_MATH && (EIGEN_COMP_CXXVER >= 11)
118   Вызывает CHECK_CWISE1_IF(internal::packet_traits<Scalar>::HasLGamma, std::lgamma, internal::plgamma)
119   Вызывает CHECK_CWISE1_IF(internal::packet_traits<Scalar>::HasErf, std::erf, internal::perf)
120   Вызывает CHECK_CWISE1_IF(internal::packet_traits<Scalar>::HasErfc, std::erfc, internal::perfc)
```

<a id="sym-1807268"></a>

## Eigen::test::runall::run

Source/ThirdParty/Eigen/unsupported/test/special_packetmath.cpp, строка 130 · function

```
void Eigen::test::runall::run()
```

AST · строки 130–132

```
131 Вызывает packetmath_real<Scalar,PacketType>()
```

<a id="sym-1807269"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/special_packetmath.cpp, строка 138 · function

```
EIGEN_DECLARE_TEST(special_packetmath)
```

AST · строки 138–149

```
140 Записывает в g_first_pass значение true
141 Цикл — for(int i = 0; i < g_repeat; i++)
143   Вызывает CALL_SUBTEST_1( test::runner<float>::run() )
144   Вызывает CALL_SUBTEST_2( test::runner<double>::run() )
145   Вызывает CALL_SUBTEST_3( test::runner<Eigen::half>::run() )
146   Вызывает CALL_SUBTEST_4( test::runner<Eigen::bfloat16>::run() )
147   Записывает в g_first_pass значение false
```

<a id="sym-1807270"></a>

## closed_spline2d

Source/ThirdParty/Eigen/unsupported/test/splines.cpp, строка 36 · function

```
Spline<double,2,Dynamic> closed_spline2d()
```

AST · строки 36–64

```
38 Объявляет — RowVectorXd knots(12);
39 Операция — knots << 0, 0, 0, 0, 0.867193179093898, 1.660330955342408, 2.605084834823134, 3.484154586374428, 4.252699478956276, 4.252699478956276, 4.252699478956276, 4.252699478956276
52 Объявляет — MatrixXd ctrls(8,2);
53 Операция — ctrls << -0.370967741935484, 0.236842105263158, -0.231401860693277, 0.442245185027632, 0.344361228532831, 0.773369994120753, 0.828990216203802, 0.106550882647595, 0.407270163678382, -1.043452922172848, -0.488467813584053, -0.390098582530090, -0.494657189446427, 0.054804824897884, -0.370967741935484, 0.236842105263158
61 Вызывает ctrls.transposeInPlace()
63 Возвращает Spline<double, 2, Dynamic>(knots, ctrls)
```

<a id="sym-1807271"></a>

## spline3d

Source/ThirdParty/Eigen/unsupported/test/splines.cpp, строка 67 · function

```
Spline<double,3,Dynamic> spline3d()
```

AST · строки 67–94

```
69 Объявляет — RowVectorXd knots(11);
70 Операция — knots << 0, 0, 0, 0.118997681558377, 0.162611735194631, 0.498364051982143, 0.655098003973841, 0.679702676853675, 1.000000000000000, 1.000000000000000, 1.000000000000000
82 Объявляет — MatrixXd ctrls(8,3);
83 Операция — ctrls << 0.959743958516081, 0.340385726666133, 0.585267750979777, 0.223811939491137, 0.751267059305653, 0.255095115459269, 0.505957051665142, 0.699076722656686, 0.890903252535799, 0.959291425205444, 0.547215529963803, 0.138624442828679, 0.149294005559057, 0.257508254123736, 0.840717255983663, 0.254282178971531, 0.814284826068816, 0.243524968724989, 0.929263623187228, 0.349983765984809, 0.196595250431208, 0.251083857976031, 0.616044676146639, 0.473288848902729
91 Вызывает ctrls.transposeInPlace()
93 Возвращает Spline<double, 3, Dynamic>(knots, ctrls)
```

<a id="sym-1807272"></a>

## eval_spline3d

Source/ThirdParty/Eigen/unsupported/test/splines.cpp, строка 97 · function

```
void eval_spline3d()
```

AST · строки 97–131

```
99 Объявляет — Spline3d spline = spline3d();
101 Объявляет — RowVectorXd u(10);
102 Операция — u << 0.351659507062997, 0.830828627896291, 0.585264091152724, 0.549723608291140, 0.917193663829810, 0.285839018820374, 0.757200229110721, 0.753729094278495, 0.380445846975357, 0.567821640725221
113 Объявляет — MatrixXd pts(10,3);
114 Операция — pts << 0.707620811535916, 0.510258911240815, 0.417485437023409, 0.603422256426978, 0.529498282727551, 0.270351549348981, 0.228364197569334, 0.423745615677815, 0.637687289287490, 0.275556796335168, 0.350856706427970, 0.684295784598905, 0.514519311047655, 0.525077224890754, 0.351628308305896, 0.724152914315666, 0.574461155457304, 0.469860285484058, 0.529365063753288, 0.613328702656816, 0.237837040141739, 0.522469395136878, 0.619099658652895, 0.237139665242069, 0.677357023849552, 0.480655768435853, 0.422227610314397, 0.247046593173758, 0.380604672404750, 0.670065791405019
124 Вызывает pts.transposeInPlace()
126 Цикл — for (int i=0; i<u.size(); ++i)
128   Объявляет — Vector3d pt = spline(u(i));
129   Вызывает VERIFY( (pt - pts.col(i)).norm() < 1e-14 )
```

<a id="sym-1807273"></a>

## eval_spline3d_onbrks

Source/ThirdParty/Eigen/unsupported/test/splines.cpp, строка 134 · function

```
void eval_spline3d_onbrks()
```

AST · строки 134–159

```
136 Объявляет — Spline3d spline = spline3d();
138 Объявляет — RowVectorXd u = spline.knots();
140 Объявляет — MatrixXd pts(11,3);
141 Операция — pts << 0.959743958516081, 0.340385726666133, 0.585267750979777, 0.959743958516081, 0.340385726666133, 0.585267750979777, 0.959743958516081, 0.340385726666133, 0.585267750979777, 0.430282980289940, 0.713074680056118, 0.720373307943349, 0.558074875553060, 0.681617921034459, 0.804417124839942, 0.407076008291750, 0.349707710518163, 0.617275937419545, 0.240037008286602, 0.738739390398014, 0.324554153129411, 0.302434111480572, 0.781162443963899, 0.240177089094644, 0.251083857976031, 0.616044676146639, 0.473288848902729, 0.251083857976031, 0.616044676146639, 0.473288848902729, 0.251083857976031, 0.616044676146639, 0.473288848902729
152 Вызывает pts.transposeInPlace()
154 Цикл — for (int i=0; i<u.size(); ++i)
156   Объявляет — Vector3d pt = spline(u(i));
157   Вызывает VERIFY( (pt - pts.col(i)).norm() < 1e-14 )
```

<a id="sym-1807274"></a>

## eval_closed_spline2d

Source/ThirdParty/Eigen/unsupported/test/splines.cpp, строка 161 · function

```
void eval_closed_spline2d()
```

AST · строки 161–199

```
163 Объявляет — Spline2d spline = closed_spline2d();
165 Объявляет — RowVectorXd u(12);
166 Операция — u << 0, 0.332457030395796, 0.356467130532952, 0.453562180176215, 0.648017921874804, 0.973770235555003, 1.882577647219307, 2.289408593930498, 3.511951429883045, 3.884149321369450, 4.236261590369414, 4.252699478956276
179 Объявляет — MatrixXd pts(12,2);
180 Операция — pts << -0.370967741935484, 0.236842105263158, -0.152576775123250, 0.448975001279334, -0.133417538277668, 0.461615613865667, -0.053199060826740, 0.507630360006299, 0.114249591147281, 0.570414135097409, 0.377810316891987, 0.560497102875315, 0.665052120135908, -0.157557441109611, 0.516006487053228, -0.559763292174825, -0.379486035348887, -0.331959640488223, -0.462034726249078, -0.039105670080824, -0.378730600917982, 0.225127015099919, -0.370967741935484, 0.236842105263158
192 Вызывает pts.transposeInPlace()
194 Цикл — for (int i=0; i<u.size(); ++i)
196   Объявляет — Vector2d pt = spline(u(i));
197   Вызывает VERIFY( (pt - pts.col(i)).norm() < 1e-14 )
```

<a id="sym-1807275"></a>

## check_global_interpolation2d

Source/ThirdParty/Eigen/unsupported/test/splines.cpp, строка 201 · function

```
void check_global_interpolation2d()
```

AST · строки 201–235

```
203 Операция — typedef Spline2d::PointType PointType;
204 Операция — typedef Spline2d::KnotVectorType KnotVectorType;
205 Операция — typedef Spline2d::ControlPointVectorType ControlPointVectorType;
207 Объявляет — ControlPointVectorType points = ControlPointVectorType::Random(2,100);
209 Объявляет — KnotVectorType chord_lengths;
210 Вызывает Eigen::ChordLengths(points, chord_lengths)
214 Объявляет — const Spline2d spline = SplineFitting<Spline2d>::Interpolate(points,3);
216 Цикл — for (Eigen::DenseIndex i=0; i<points.cols(); ++i)
218   Объявляет — PointType pt = spline( chord_lengths(i) );
219   Объявляет — PointType ref = points.col(i);
220   Вызывает VERIFY( (pt - ref).matrix().norm() < 1e-14 )
226 Объявляет — const Spline2d spline = SplineFitting<Spline2d>::Interpolate(points,3,chord_lengths);
228 Цикл — for (Eigen::DenseIndex i=0; i<points.cols(); ++i)
230   Объявляет — PointType pt = spline( chord_lengths(i) );
231   Объявляет — PointType ref = points.col(i);
232   Вызывает VERIFY( (pt - ref).matrix().norm() < 1e-14 )
```

<a id="sym-1807276"></a>

## check_global_interpolation_with_derivatives2d

Source/ThirdParty/Eigen/unsupported/test/splines.cpp, строка 237 · function

```
void check_global_interpolation_with_derivatives2d()
```

AST · строки 237–269

```
239 Операция — typedef Spline2d::PointType PointType;
240 Операция — typedef Spline2d::KnotVectorType KnotVectorType;
242 Объявляет — const Eigen::DenseIndex numPoints = 100;
243 Объявляет — const unsigned int dimension = 2;
244 Объявляет — const unsigned int degree = 3;
246 Объявляет — ArrayXXd points = ArrayXXd::Random(dimension, numPoints);
248 Объявляет — KnotVectorType knots;
249 Вызывает Eigen::ChordLengths(points, knots)
251 Объявляет — ArrayXXd derivatives = ArrayXXd::Random(dimension, numPoints);
252 Объявляет — VectorXd derivativeIndices(numPoints);
254 Цикл — for (Eigen::DenseIndex i = 0; i < numPoints; ++i)
255   Записывает в derivativeIndices(i) значение static_cast<double>(i)
257 Объявляет — const Spline2d spline = SplineFitting<Spline2d>::InterpolateWithDerivatives( points, derivatives, derivativeIndices, degree);
260 Цикл — for (Eigen::DenseIndex i = 0; i < points.cols(); ++i)
262   Объявляет — PointType point = spline(knots(i));
263   Объявляет — PointType referencePoint = points.col(i);
264   Вызывает VERIFY_IS_APPROX(point, referencePoint)
265   Объявляет — PointType derivative = spline.derivatives(knots(i), 1).col(1);
266   Объявляет — PointType referenceDerivative = derivatives.col(i);
267   Вызывает VERIFY_IS_APPROX(derivative, referenceDerivative)
```

<a id="sym-1807277"></a>

## EIGEN_DECLARE_TEST

Source/ThirdParty/Eigen/unsupported/test/splines.cpp, строка 271 · function

```
EIGEN_DECLARE_TEST(splines)
```

AST · строки 271–281

```
273 Цикл — for (int i = 0; i < g_repeat; ++i)
275   Вызывает CALL_SUBTEST( eval_spline3d() )
276   Вызывает CALL_SUBTEST( eval_spline3d_onbrks() )
277   Вызывает CALL_SUBTEST( eval_closed_spline2d() )
278   Вызывает CALL_SUBTEST( check_global_interpolation2d() )
279   Вызывает CALL_SUBTEST( check_global_interpolation_with_derivatives2d() )
```

<a id="sym-1807278"></a>

## XML_SetElementDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 174 · prototype

```
void XML_SetElementDeclHandler(XML_Parser parser,XML_ElementDeclHandler eldecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807279"></a>

## XML_SetAttlistDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 189 · prototype

```
void XML_SetAttlistDeclHandler(XML_Parser parser,XML_AttlistDeclHandler attdecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807280"></a>

## XML_SetXmlDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 205 · prototype

```
void XML_SetXmlDeclHandler(XML_Parser parser,XML_XmlDeclHandler xmldecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807281"></a>

## XML_ParserCreate

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 217 · prototype

```
XML_Parser XML_ParserCreate(const XML_Char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807282"></a>

## XML_ParserCreateNS

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 231 · prototype

```
XML_Parser XML_ParserCreateNS(const XML_Char * encoding,XML_Char namespaceSeparator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807283"></a>

## XML_ParserCreate_MM

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 243 · prototype

```
XML_Parser XML_ParserCreate_MM(const XML_Char * encoding,const XML_Memory_Handling_Suite * memsuite,const XML_Char * namespaceSeparator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807284"></a>

## XML_ParserReset

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 257 · prototype

```
XML_Bool XML_ParserReset(XML_Parser parser,const XML_Char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807285"></a>

## XML_SetEntityDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 340 · prototype

```
void XML_SetEntityDeclHandler(XML_Parser parser,XML_EntityDeclHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807286"></a>

## XML_SetElementHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 523 · prototype

```
void XML_SetElementHandler(XML_Parser parser,XML_StartElementHandler start,XML_EndElementHandler end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807287"></a>

## XML_SetStartElementHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 527 · prototype

```
void XML_SetStartElementHandler(XML_Parser parser,XML_StartElementHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807288"></a>

## XML_SetEndElementHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 530 · prototype

```
void XML_SetEndElementHandler(XML_Parser parser,XML_EndElementHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807289"></a>

## XML_SetCharacterDataHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 533 · prototype

```
void XML_SetCharacterDataHandler(XML_Parser parser,XML_CharacterDataHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807290"></a>

## XML_SetProcessingInstructionHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 537 · prototype

```
void XML_SetProcessingInstructionHandler(XML_Parser parser,XML_ProcessingInstructionHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807291"></a>

## XML_SetCommentHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 540 · prototype

```
void XML_SetCommentHandler(XML_Parser parser,XML_CommentHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807292"></a>

## XML_SetCdataSectionHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 543 · prototype

```
void XML_SetCdataSectionHandler(XML_Parser parser,XML_StartCdataSectionHandler start,XML_EndCdataSectionHandler end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807293"></a>

## XML_SetStartCdataSectionHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 548 · prototype

```
void XML_SetStartCdataSectionHandler(XML_Parser parser,XML_StartCdataSectionHandler start)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807294"></a>

## XML_SetEndCdataSectionHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 552 · prototype

```
void XML_SetEndCdataSectionHandler(XML_Parser parser,XML_EndCdataSectionHandler end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807295"></a>

## XML_SetDefaultHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 560 · prototype

```
void XML_SetDefaultHandler(XML_Parser parser,XML_DefaultHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807296"></a>

## XML_SetDefaultHandlerExpand

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 567 · prototype

```
void XML_SetDefaultHandlerExpand(XML_Parser parser,XML_DefaultHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807297"></a>

## XML_SetDoctypeDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 570 · prototype

```
void XML_SetDoctypeDeclHandler(XML_Parser parser,XML_StartDoctypeDeclHandler start,XML_EndDoctypeDeclHandler end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807298"></a>

## XML_SetStartDoctypeDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 574 · prototype

```
void XML_SetStartDoctypeDeclHandler(XML_Parser parser,XML_StartDoctypeDeclHandler start)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807299"></a>

## XML_SetEndDoctypeDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 578 · prototype

```
void XML_SetEndDoctypeDeclHandler(XML_Parser parser,XML_EndDoctypeDeclHandler end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807300"></a>

## XML_SetUnparsedEntityDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 581 · prototype

```
void XML_SetUnparsedEntityDeclHandler(XML_Parser parser,XML_UnparsedEntityDeclHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807301"></a>

## XML_SetNotationDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 585 · prototype

```
void XML_SetNotationDeclHandler(XML_Parser parser,XML_NotationDeclHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807302"></a>

## XML_SetNamespaceDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 588 · prototype

```
void XML_SetNamespaceDeclHandler(XML_Parser parser,XML_StartNamespaceDeclHandler start,XML_EndNamespaceDeclHandler end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807303"></a>

## XML_SetStartNamespaceDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 593 · prototype

```
void XML_SetStartNamespaceDeclHandler(XML_Parser parser,XML_StartNamespaceDeclHandler start)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807304"></a>

## XML_SetEndNamespaceDeclHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 597 · prototype

```
void XML_SetEndNamespaceDeclHandler(XML_Parser parser,XML_EndNamespaceDeclHandler end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807305"></a>

## XML_SetNotStandaloneHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 601 · prototype

```
void XML_SetNotStandaloneHandler(XML_Parser parser,XML_NotStandaloneHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807306"></a>

## XML_SetExternalEntityRefHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 605 · prototype

```
void XML_SetExternalEntityRefHandler(XML_Parser parser,XML_ExternalEntityRefHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807307"></a>

## XML_SetExternalEntityRefHandlerArg

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 613 · prototype

```
void XML_SetExternalEntityRefHandlerArg(XML_Parser parser,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807308"></a>

## XML_SetSkippedEntityHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 616 · prototype

```
void XML_SetSkippedEntityHandler(XML_Parser parser,XML_SkippedEntityHandler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807309"></a>

## XML_SetUnknownEncodingHandler

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 620 · prototype

```
void XML_SetUnknownEncodingHandler(XML_Parser parser,XML_UnknownEncodingHandler handler,void * encodingHandlerData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807310"></a>

## XML_DefaultCurrent

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 629 · prototype

```
void XML_DefaultCurrent(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807311"></a>

## XML_SetReturnNSTriplet

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 646 · prototype

```
void XML_SetReturnNSTriplet(XML_Parser parser,int do_nst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807312"></a>

## XML_SetUserData

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 650 · prototype

```
void XML_SetUserData(XML_Parser parser,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807313"></a>

## XML_SetEncoding

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 662 · prototype

```
enum:XML_Status XML_SetEncoding(XML_Parser parser,const XML_Char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807314"></a>

## XML_UseParserAsHandlerArg

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 669 · prototype

```
void XML_UseParserAsHandlerArg(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807315"></a>

## XML_UseForeignDTD

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 691 · prototype

```
enum:XML_Error XML_UseForeignDTD(XML_Parser parser,XML_Bool useDTD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807316"></a>

## XML_SetBase

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 702 · prototype

```
enum:XML_Status XML_SetBase(XML_Parser parser,const XML_Char * base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807317"></a>

## XML_GetBase

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 705 · prototype

```
const XML_Char * XML_GetBase(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807318"></a>

## XML_GetSpecifiedAttributeCount

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 714 · prototype

```
int XML_GetSpecifiedAttributeCount(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807319"></a>

## XML_GetIdAttributeIndex

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 723 · prototype

```
int XML_GetIdAttributeIndex(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807320"></a>

## XML_GetAttributeInfo

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 745 · prototype

```
const XML_AttrInfo * XML_GetAttributeInfo(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807321"></a>

## XML_Parse

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 758 · prototype

```
enum:XML_Status XML_Parse(XML_Parser parser,const char * s,int len,int isFinal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807322"></a>

## XML_GetBuffer

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 761 · prototype

```
void * XML_GetBuffer(XML_Parser parser,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807323"></a>

## XML_ParseBuffer

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 764 · prototype

```
enum:XML_Status XML_ParseBuffer(XML_Parser parser,int len,int isFinal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807324"></a>

## XML_StopParser

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 798 · prototype

```
enum:XML_Status XML_StopParser(XML_Parser parser,XML_Bool resumable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807325"></a>

## XML_ResumeParser

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 813 · prototype

```
enum:XML_Status XML_ResumeParser(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807326"></a>

## XML_GetParsingStatus

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 828 · prototype

```
void XML_GetParsingStatus(XML_Parser parser,XML_ParsingStatus * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807327"></a>

## XML_ExternalEntityParserCreate

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 847 · prototype

```
XML_Parser XML_ExternalEntityParserCreate(XML_Parser parser,const XML_Char * context,const XML_Char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807328"></a>

## XML_SetParamEntityParsing

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 881 · prototype

```
int XML_SetParamEntityParsing(XML_Parser parser,enum XML_ParamEntityParsing parsing)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807329"></a>

## XML_SetHashSalt

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 891 · prototype

```
int XML_SetHashSalt(XML_Parser parser,unsigned long hash_salt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807330"></a>

## XML_GetErrorCode

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 897 · prototype

```
enum:XML_Error XML_GetErrorCode(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807331"></a>

## XML_GetCurrentLineNumber

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 919 · prototype

```
XML_Size XML_GetCurrentLineNumber(XML_Parser parser)
```

Комментарий исходника

```
These functions return information about the current parse
location.  They may be called from any callback called to report
some parse event; in this case the location is the location of the
first of the sequence of characters that generated the event.  When
called from callbacks generated by declarations in the document
prologue, the location identified isn't as neatly defined, but will
be within the relevant markup.  When called outside of the callback
functions, the position indicated will be just past the last parse
event (regardless of whether there was an associated callback).

They may also be called after returning from a call to XML_Parse
or XML_ParseBuffer.  If the return value is XML_STATUS_ERROR then
the location is the location of the character at which the error
was detected; otherwise the location is the location of the last
parse event, as described above.

Note: XML_GetCurrentLineNumber and XML_GetCurrentColumnNumber
return 0 to indicate an error.
Note: XML_GetCurrentByteIndex returns -1 to indicate an error.
```

<a id="sym-1807332"></a>

## XML_GetCurrentColumnNumber

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 920 · prototype

```
XML_Size XML_GetCurrentColumnNumber(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807333"></a>

## XML_GetCurrentByteIndex

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 921 · prototype

```
XML_Index XML_GetCurrentByteIndex(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807334"></a>

## XML_GetCurrentByteCount

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 927 · prototype

```
int XML_GetCurrentByteCount(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807335"></a>

## XML_GetInputContext

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 940 · prototype

```
const char * XML_GetInputContext(XML_Parser parser,int * offset,int * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807336"></a>

## XML_FreeContentModel

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 949 · prototype

```
void XML_FreeContentModel(XML_Parser parser,XML_Content * model)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807337"></a>

## XMLPARSEAPI

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 952 · prototype

```
XMLPARSEAPI(void *)
```

[Одноимённые определения макроса](macros.md#macro-2055)

Комментарий исходника

```
Exposing the memory handling functions used in Expat
```

<a id="sym-1807338"></a>

## XML_MemRealloc

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 959 · prototype

```
XML_MemRealloc(XML_Parser parser,void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807339"></a>

## XML_MemFree

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 962 · prototype

```
void XML_MemFree(XML_Parser parser,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807340"></a>

## XML_ParserFree

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 966 · prototype

```
void XML_ParserFree(XML_Parser parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807341"></a>

## XML_ErrorString

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 970 · prototype

```
const XML_LChar * XML_ErrorString(enum XML_Error code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807342"></a>

## XML_ExpatVersion

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 974 · prototype

```
const XML_LChar * XML_ExpatVersion(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807343"></a>

## XML_ExpatVersionInfo

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 986 · prototype

```
XML_Expat_Version XML_ExpatVersionInfo(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807344"></a>

## XML_GetFeatureList

Source/ThirdParty/Expat/expat-2.2.10/lib/expat.h, строка 1011 · prototype

```
const XML_Feature * XML_GetFeatureList(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807345"></a>

## _INTERNAL_trim_to_complete_utf8_characters

Source/ThirdParty/Expat/expat-2.2.10/lib/internal.h, строка 118 · prototype

```
void _INTERNAL_trim_to_complete_utf8_characters(const char * from,const char ** fromLimRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807346"></a>

## sip_tokey

Source/ThirdParty/Expat/expat-2.2.10/lib/siphash.h, строка 153 · function

```
struct:sipkey * sip_tokey(struct sipkey * key,const void * src)
```

AST · строки 153–157

```
154 Записывает в key->k[0] значение SIP_U8TO64_LE((const unsigned char *)src)
155 Записывает в key->k[1] значение SIP_U8TO64_LE((const unsigned char *)src + 8)
156 Возвращает key
```

<a id="sym-1807347"></a>

## sip_tobin

Source/ThirdParty/Expat/expat-2.2.10/lib/siphash.h, строка 164 · function

```
void * sip_tobin(void * dst,uint64_t u64)
```

AST · строки 164–167

```
165 Вызывает SIP_U64TO8_LE((unsigned char *)dst, u64)
166 Возвращает dst
```

<a id="sym-1807348"></a>

## sip_round

Source/ThirdParty/Expat/expat-2.2.10/lib/siphash.h, строка 172 · function

```
void sip_round(struct siphash * H,const int rounds)
```

AST · строки 172–194

```
173 Объявляет — int i;
175 Цикл — for (i = 0; i < rounds; i++)
176   Обновляет H->v0 операцией += с H->v1
177   Записывает в H->v1 значение SIP_ROTL(H->v1, 13)
178   Обновляет H->v1 операцией ^= с H->v0
179   Записывает в H->v0 значение SIP_ROTL(H->v0, 32)
181   Обновляет H->v2 операцией += с H->v3
182   Записывает в H->v3 значение SIP_ROTL(H->v3, 16)
183   Обновляет H->v3 операцией ^= с H->v2
185   Обновляет H->v0 операцией += с H->v3
186   Записывает в H->v3 значение SIP_ROTL(H->v3, 21)
187   Обновляет H->v3 операцией ^= с H->v0
189   Обновляет H->v2 операцией += с H->v1
190   Записывает в H->v1 значение SIP_ROTL(H->v1, 17)
191   Обновляет H->v1 операцией ^= с H->v2
192   Записывает в H->v2 значение SIP_ROTL(H->v2, 32)
```

<a id="sym-1807349"></a>

## sip24_init

Source/ThirdParty/Expat/expat-2.2.10/lib/siphash.h, строка 197 · function

```
struct:siphash * sip24_init(struct siphash * H,const struct sipkey * key)
```

AST · строки 197–207

```
198 Записывает в H->v0 значение _SIP_ULL(0x736f6d65U, 0x70736575U) ^ key->k[0]
199 Записывает в H->v1 значение _SIP_ULL(0x646f7261U, 0x6e646f6dU) ^ key->k[1]
200 Записывает в H->v2 значение _SIP_ULL(0x6c796765U, 0x6e657261U) ^ key->k[0]
201 Записывает в H->v3 значение _SIP_ULL(0x74656462U, 0x79746573U) ^ key->k[1]
203 Записывает в H->p значение H->buf
204 Записывает в H->c значение 0
206 Возвращает H
```

<a id="sym-1807350"></a>

## sip24_update

Source/ThirdParty/Expat/expat-2.2.10/lib/siphash.h, строка 212 · function

```
struct:siphash * sip24_update(struct siphash * H,const void * src,size_t len)
```

AST · строки 212–233

```
213 Объявляет — const unsigned char *p = (const unsigned char *)src, *pe = p + len;
214 Объявляет — uint64_t m;
216 Тело цикла — do
217   Цикл с условием — while (p < pe && H->p < sip_endof(H->buf))
218     Записывает в *H->p++ значение *p++
220   Если (H->p < sip_endof(H->buf))
221     Выходит из ближайшего цикла или switch — break;
223   Записывает в m значение SIP_U8TO64_LE(H->buf)
224   Обновляет H->v3 операцией ^= с m
225   Вызывает sip_round(H, 2)
226   Обновляет H->v0 операцией ^= с m
228   Записывает в H->p значение H->buf
229   Обновляет H->c операцией += с 8
216 Условие продолжения — (p < pe)
232 Возвращает H
```

<a id="sym-1807351"></a>

## sip24_final

Source/ThirdParty/Expat/expat-2.2.10/lib/siphash.h, строка 236 · function

```
uint64_t sip24_final(struct siphash * H)
```

AST · строки 236–273

```
237 Объявляет — const char left = (char)(H->p - H->buf);
238 Объявляет — uint64_t b = (H->c + left) << 56;
240 Выбор ветви — switch (left)
241   Ветка 7
242     Обновляет b операцией |= с (uint64_t)H->buf[6] << 48
244   Ветка 6
245     Обновляет b операцией |= с (uint64_t)H->buf[5] << 40
247   Ветка 5
248     Обновляет b операцией |= с (uint64_t)H->buf[4] << 32
250   Ветка 4
251     Обновляет b операцией |= с (uint64_t)H->buf[3] << 24
253   Ветка 3
254     Обновляет b операцией |= с (uint64_t)H->buf[2] << 16
256   Ветка 2
257     Обновляет b операцией |= с (uint64_t)H->buf[1] << 8
259   Ветка 1
260     Обновляет b операцией |= с (uint64_t)H->buf[0] << 0
262   Ветка 0
263     Выходит из ближайшего цикла или switch — break;
266 Обновляет H->v3 операцией ^= с b
267 Вызывает sip_round(H, 2)
268 Обновляет H->v0 операцией ^= с b
269 Обновляет H->v2 операцией ^= с 0xff
270 Вызывает sip_round(H, 4)
272 Возвращает H->v0 ^ H->v1 ^ H->v2 ^ H->v3
```

<a id="sym-1807352"></a>

## siphash24

Source/ThirdParty/Expat/expat-2.2.10/lib/siphash.h, строка 276 · function

```
uint64_t siphash24(const void * src,size_t len,const struct sipkey * key)
```

AST · строки 276–279

```
277 Объявляет — struct siphash state = SIPHASH_INITIALIZER;
278 Возвращает sip24_final(sip24_update(sip24_init(&state, key), src, len))
```

<a id="sym-1807353"></a>

## sip24_valid

Source/ThirdParty/Expat/expat-2.2.10/lib/siphash.h, строка 293 · function

```
int sip24_valid(void)
```

AST · строки 293–378

```
295 Объявляет — static const unsigned char vectors[64][8] = { { 0x31, 0x0e, 0x0e, 0xdd, 0x47, 0xdb, 0x6f, 0x72, }, { 0xfd, 0x67, 0xdc, 0x93, 0xc5, 0x39, 0xf8, 0x74, }, { 0x5a, 0x4f, 0xa9, 0xd9, 0x09, 0x80, 0x6c, 0x0d, }, { 0x2d, 0x7e, 0xfb, 0xd7, 0x96, 0x66, 0x67, 0x85, }, { 0xb7, 0x87, 0x71, 0x27, 0xe0, 0x94, 0x27, 0xcf, }, { 0x8d, 0xa6, 0x99, 0xcd, 0x64, 0x55, 0x76, 0x18, }, { 0xce, 0xe3, 0xfe, 0x58, 0x6e, 0x46, 0xc9, 0xcb, }, { 0x37, 0xd1, 0x01, 0x8b, 0xf5, 0x00, 0x02, 0xab, }, { 0x62, 0x24, 0x93, 0x9a, 0x79, 0xf5, 0xf5, 0x93, }, { 0xb0, 0xe4, 0xa9, 0x0b, 0xdf, 0x82, 0x00, 0x9e, }, { 0xf3, 0xb9, 0xdd, 0x94, 0xc5, 0xbb, 0x5d, 0x7a, }, { 0xa7, 0xad, 0x6b, 0x22, 0x46, 0x2f, 0xb3, 0xf4, }, { 0xfb, 0xe5, 0x0e, 0x86, 0xbc, 0x8f, 0x1e, 0x75, }, { 0x90, 0x3d, 0x84, 0xc0, 0x27, 0x56, 0xea, 0x14, }, { 0xee, 0xf2, 0x7a, 0x8e, 0x90, 0xca, 0x23, 0xf7, }, { 0xe5, 0x45, 0xbe, 0x49, 0x61, 0xca, 0x29, 0xa1, }, { 0xdb, 0x9b, 0xc2, 0x57, 0x7f, 0xcc, 0x2a, 0x3f, }, { 0x94, 0x47, 0xbe, 0x2c, 0xf5, 0xe9, 0x9a, 0x69, }, { 0x9c, 0xd3, 0x8d, 0x96, 0xf0, 0xb3, 0xc1, 0x4b, }, { 0xbd, 0x61, 0x79, 0xa7, 0x1d, 0xc9, 0x6d, 0xbb, }, { 0x98, 0xee, 0xa2, 0x1a, 0xf2, 0x5c, 0xd6, 0xbe, }, { 0xc7, 0x67, 0x3b, 0x2e, 0xb0, 0xcb, 0xf2, 0xd0, }, { 0x88, 0x3e, 0xa3, 0xe3, 0x95, 0x67, 0x53, 0x93, }, { 0xc8, 0xce, 0x5c, 0xcd, 0x8c, 0x03, 0x0c, 0xa8, }, { 0x94, 0xaf, 0x49, 0xf6, 0xc6, 0x50, 0xad, 0xb8, }, { 0xea, 0xb8, 0x85, 0x8a, 0xde, 0x92, 0xe1, 0xbc, }, { 0xf3, 0x15, 0xbb, 0x5b, 0xb8, 0x35, 0xd8, 0x17, }, { 0xad, 0xcf, 0x6b, 0x07, 0x63, 0x61, 0x2e, 0x2f, }, { 0xa5, 0xc9, 0x1d, 0xa7, 0xac, 0xaa, 0x4d, 0xde, }, { 0x71, 0x65, 0x95, 0x87, 0x66, 0x50, 0xa2, 0xa6, }, { 0x28, 0xef, 0x49, 0x5c, 0x53, 0xa3, 0x87, 0xad, }, { 0x42, 0xc3, 0x41, 0xd8, 0xfa, 0x92, 0xd8, 0x32, }, { 0xce, 0x7c, 0xf2, 0x72, 0x2f, 0x51, 0x27, 0x71, }, { 0xe3, 0x78, 0x59, 0xf9, 0x46, 0x23, 0xf3, 0xa7, }, { 0x38, 0x12, 0x05, 0xbb, 0x1a, 0xb0, 0xe0, 0x12, }, { 0xae, 0x97, 0xa1, 0x0f, 0xd4, 0x34, 0xe0, 0x15, }, { 0xb4, 0xa3, 0x15, 0x08, 0xbe, 0xff, 0x4d, 0x31, }, { 0x81, 0x39, 0x62, 0x29, 0xf0, 0x90, 0x79, 0x02, }, { 0x4d, 0x0c, 0xf4, 0x9e, 0xe5, 0xd4, 0xdc, 0xca, }, { 0x5c, 0x73, 0x33, 0x6a, 0x76, 0xd8, 0xbf, 0x9a, }, { 0xd0, 0xa7, 0x04, 0x53, 0x6b, 0xa9, 0x3e, 0x0e, }, { 0x92, 0x59, 0x58, 0xfc, 0xd6, 0x42, 0x0c, 0xad, }, { 0xa9, 0x15, 0xc2, 0x9b, 0xc8, 0x06, 0x73, 0x18, }, { 0x95, 0x2b, 0x79, 0xf3, 0xbc, 0x0a, 0xa6, 0xd4, }, { 0xf2, 0x1d, 0xf2, 0xe4, 0x1d, 0x45, 0x35, 0xf9, }, { 0x87, 0x57, 0x75, 0x19, 0x04, 0x8f, 0x53, 0xa9, }, { 0x10, 0xa5, 0x6c, 0xf5, 0xdf, 0xcd, 0x9a, 0xdb, }, { 0xeb, 0x75, 0x09, 0x5c, 0xcd, 0x98, 0x6c, 0xd0, }, { 0x51, 0xa9, 0xcb, 0x9e, 0xcb, 0xa3, 0x12, 0xe6, }, { 0x96, 0xaf, 0xad, 0xfc, 0x2c, 0xe6, 0x66, 0xc7, }, { 0x72, 0xfe, 0x52, 0x97, 0x5a, 0x43, 0x64, 0xee, }, { 0x5a, 0x16, 0x45, 0xb2, 0x76, 0xd5, 0x92, 0xa1, }, { 0xb2, 0x74, 0xcb, 0x8e, 0xbf, 0x87, 0x87, 0x0a, }, { 0x6f, 0x9b, 0xb4, 0x20, 0x3d, 0xe7, 0xb3, 0x81, }, { 0xea, 0xec, 0xb2, 0xa3, 0x0b, 0x22, 0xa8, 0x7f, }, { 0x99, 0x24, 0xa4, 0x3c, 0xc1, 0x31, 0x57, 0x24, }, { 0xbd, 0x83, 0x8d, 0x3a, 0xaf, 0xbf, 0x8d, 0xb7, }, { 0x0b, 0x1a, 0x2a, 0x32, 0x65, 0xd5, 0x1a, 0xea, }, { 0x13, 0x50, 0x79, 0xa3, 0x23, 0x1c, 0xe6, 0x60, }, { 0x93, 0x2b, 0x28, 0x46, 0xe4, 0xd7, 0x06, 0x66, }, { 0xe1, 0x91, 0x5f, 0x5c, 0xb1, 0xec, 0xa4, 0x6c, }, { 0xf3, 0x25, 0x96, 0x5c, 0xa1, 0x6d, 0x62, 0x9f, }, { 0x57, 0x5f, 0xf2, 0x8e, 0x60, 0x38, 0x1b, 0xe5, }, { 0x72, 0x45, 0x06, 0xeb, 0x4c, 0x32, 0x8a, 0x95, } };
363 Объявляет — unsigned char in[64];
364 Объявляет — struct sipkey k;
365 Объявляет — size_t i;
367 Вызывает sip_tokey(&k, "\000\001\002\003\004\005\006\007\010\011" "\012\013\014\015\016\017")
370 Цикл — for (i = 0; i < sizeof in; ++i)
371   Записывает в in[i] значение (unsigned char)i
373   Если (siphash24(in, i, &k) != SIP_U8TO64_LE(vectors[i]))
374     Возвращает 0
377 Возвращает 1
```

<a id="sym-1807354"></a>

## main

Source/ThirdParty/Expat/expat-2.2.10/lib/siphash.h, строка 385 · function

```
int main(void)
```

AST · строки 385–394

```
386 Объявляет — const int ok = sip24_valid();
388 Если (ok)
389   Вызывает puts("OK")
390 Иначе
391   Вызывает puts("FAIL")
393 Возвращает ! ok
```

<a id="sym-1807355"></a>

## XmlPrologStateInit

Source/ThirdParty/Expat/expat-2.2.10/lib/xmlrole.h, строка 127 · prototype

```
void XmlPrologStateInit(PROLOG_STATE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807356"></a>

## XmlPrologStateInitExternalEntity

Source/ThirdParty/Expat/expat-2.2.10/lib/xmlrole.h, строка 129 · prototype

```
void XmlPrologStateInitExternalEntity(PROLOG_STATE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807357"></a>

## encoding::XML_Convert_Result

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 184 · prototype

```
meta:enum encoding::XML_Convert_Result(PTRCALL * utf8Convert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807358"></a>

## encoding::XML_Convert_Result

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 188 · prototype

```
meta:enum encoding::XML_Convert_Result(PTRCALL * utf16Convert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807359"></a>

## XmlParseXmlDecl

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 282 · prototype

```
int XmlParseXmlDecl(int isGeneralTextEntity,const ENCODING * enc,const char * ptr,const char * end,const char ** badPtr,const char ** versionPtr,const char ** versionEndPtr,const char ** encodingNamePtr,const ENCODING ** namedEncodingPtr,int * standalonePtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807360"></a>

## XmlInitEncoding

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 288 · prototype

```
int XmlInitEncoding(INIT_ENCODING *,const ENCODING **,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807361"></a>

## XmlGetUtf8InternalEncoding

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 289 · prototype

```
const ENCODING * XmlGetUtf8InternalEncoding(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807362"></a>

## XmlGetUtf16InternalEncoding

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 290 · prototype

```
const ENCODING * XmlGetUtf16InternalEncoding(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807363"></a>

## XmlUtf8Encode

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 291 · prototype

```
int FASTCALL XmlUtf8Encode(int charNumber,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807364"></a>

## XmlUtf16Encode

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 292 · prototype

```
int FASTCALL XmlUtf16Encode(int charNumber,unsigned short * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807365"></a>

## XmlSizeOfUnknownEncoding

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 293 · prototype

```
int XmlSizeOfUnknownEncoding(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807366"></a>

## XmlInitUnknownEncoding

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 297 · prototype

```
ENCODING * XmlInitUnknownEncoding(void * mem,int * table,CONVERTER convert,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807367"></a>

## XmlParseXmlDeclNS

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 300 · prototype

```
int XmlParseXmlDeclNS(int isGeneralTextEntity,const ENCODING * enc,const char * ptr,const char * end,const char ** badPtr,const char ** versionPtr,const char ** versionEndPtr,const char ** encodingNamePtr,const ENCODING ** namedEncodingPtr,int * standalonePtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807368"></a>

## XmlInitEncodingNS

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 306 · prototype

```
int XmlInitEncodingNS(INIT_ENCODING *,const ENCODING **,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807369"></a>

## XmlGetUtf8InternalEncodingNS

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 307 · prototype

```
const ENCODING * XmlGetUtf8InternalEncodingNS(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807370"></a>

## XmlGetUtf16InternalEncodingNS

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 308 · prototype

```
const ENCODING * XmlGetUtf16InternalEncodingNS(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807371"></a>

## XmlInitUnknownEncodingNS

Source/ThirdParty/Expat/expat-2.2.10/lib/xmltok.h, строка 309 · prototype

```
ENCODING * XmlInitUnknownEncodingNS(void * mem,int * table,CONVERTER convert,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807372"></a>

## faiss::AutoTuneCriterion::AutoTuneCriterion

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 33 · prototype

```
faiss::AutoTuneCriterion::AutoTuneCriterion(idx_t nq,idx_t nnn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807373"></a>

## faiss::AutoTuneCriterion::set_groundtruth

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 40 · prototype

```
void faiss::AutoTuneCriterion::set_groundtruth(int gt_nnn,const float * gt_D_in,const idx_t * gt_I_in)
```

Комментарий исходника

```
Initializes the gt_D and gt_I vectors. Must be called before evaluating

@param gt_D_in  size nq * gt_nnn
@param gt_I_in  size nq * gt_nnn
```

<a id="sym-1807374"></a>

## faiss::AutoTuneCriterion::evaluate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 51 · prototype

```
double faiss::AutoTuneCriterion::evaluate(const float * D,const idx_t * I) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807375"></a>

## faiss::AutoTuneCriterion::~AutoTuneCriterion

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 53 · function

```
faiss::AutoTuneCriterion::~AutoTuneCriterion()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1807376"></a>

## faiss::OneRecallAtRCriterion::OneRecallAtRCriterion

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 59 · prototype

```
faiss::OneRecallAtRCriterion::OneRecallAtRCriterion(idx_t nq,idx_t R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807377"></a>

## faiss::OneRecallAtRCriterion::evaluate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 61 · prototype

```
double faiss::OneRecallAtRCriterion::evaluate(const float * D,const idx_t * I) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807378"></a>

## faiss::OneRecallAtRCriterion::~OneRecallAtRCriterion

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 63 · function

```
faiss::OneRecallAtRCriterion::~OneRecallAtRCriterion()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1807379"></a>

## faiss::IntersectionCriterion::IntersectionCriterion

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 69 · prototype

```
faiss::IntersectionCriterion::IntersectionCriterion(idx_t nq,idx_t R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807380"></a>

## faiss::IntersectionCriterion::evaluate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 71 · prototype

```
double faiss::IntersectionCriterion::evaluate(const float * D,const idx_t * I) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807381"></a>

## faiss::IntersectionCriterion::~IntersectionCriterion

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 73 · function

```
faiss::IntersectionCriterion::~IntersectionCriterion()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1807382"></a>

## faiss::OperatingPoints::OperatingPoints

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 100 · prototype

```
faiss::OperatingPoints::OperatingPoints()
```

Комментарий исходника

```
begins with a single operating point: t=0, perf=0
```

<a id="sym-1807383"></a>

## faiss::OperatingPoints::merge_with

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 103 · prototype

```
int faiss::OperatingPoints::merge_with(const OperatingPoints & other,const std::string & prefix="")
```

Комментарий исходника

```
add operating points from other to this, with a prefix to the keys
```

<a id="sym-1807384"></a>

## faiss::OperatingPoints::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 107 · prototype

```
void faiss::OperatingPoints::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807385"></a>

## faiss::OperatingPoints::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 110 · prototype

```
bool faiss::OperatingPoints::add(double perf,double t,const std::string & key,size_t cno=0)
```

Комментарий исходника

```
add a performance measure. Return whether it is an optimal point
```

<a id="sym-1807386"></a>

## faiss::OperatingPoints::t_for_perf

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 113 · prototype

```
double faiss::OperatingPoints::t_for_perf(double perf) const
```

Комментарий исходника

```
get time required to obtain a given performance measure
```

<a id="sym-1807387"></a>

## faiss::OperatingPoints::display

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 116 · prototype

```
void faiss::OperatingPoints::display(bool only_optimal=true) const
```

Комментарий исходника

```
easy-to-read output
```

<a id="sym-1807388"></a>

## faiss::OperatingPoints::all_to_gnuplot

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 119 · prototype

```
void faiss::OperatingPoints::all_to_gnuplot(const char * fname) const
```

Комментарий исходника

```
output to a format easy to digest by gnuplot
```

<a id="sym-1807389"></a>

## faiss::OperatingPoints::optimal_to_gnuplot

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 120 · prototype

```
void faiss::OperatingPoints::optimal_to_gnuplot(const char * fname) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807390"></a>

## faiss::ParameterSpace::ParameterSpace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 154 · prototype

```
faiss::ParameterSpace::ParameterSpace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807391"></a>

## faiss::ParameterSpace::n_combinations

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 157 · prototype

```
size_t faiss::ParameterSpace::n_combinations() const
```

Комментарий исходника

```
nb of combinations, = product of values sizes
```

<a id="sym-1807392"></a>

## faiss::ParameterSpace::combination_ge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 160 · prototype

```
bool faiss::ParameterSpace::combination_ge(size_t c1,size_t c2) const
```

Комментарий исходника

```
returns whether combinations c1 >= c2 in the tuple sense
```

<a id="sym-1807393"></a>

## faiss::ParameterSpace::combination_name

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 163 · prototype

```
std::string faiss::ParameterSpace::combination_name(size_t cno) const
```

Комментарий исходника

```
get string representation of the combination
```

<a id="sym-1807394"></a>

## faiss::ParameterSpace::display

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 166 · prototype

```
void faiss::ParameterSpace::display() const
```

Комментарий исходника

```
print a description on stdout
```

<a id="sym-1807395"></a>

## faiss::ParameterSpace::add_range

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 169 · prototype

```
ParameterRange & faiss::ParameterSpace::add_range(const std::string & name)
```

Комментарий исходника

```
add a new parameter (or return it if it exists)
```

<a id="sym-1807396"></a>

## faiss::ParameterSpace::initialize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 172 · prototype

```
void faiss::ParameterSpace::initialize(const Index * index)
```

Комментарий исходника

```
initialize with reasonable parameters for the index
```

<a id="sym-1807397"></a>

## faiss::ParameterSpace::set_index_parameters

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 175 · prototype

```
void faiss::ParameterSpace::set_index_parameters(Index * index,size_t cno) const
```

Комментарий исходника

```
set a combination of parameters on an index
```

<a id="sym-1807398"></a>

## faiss::ParameterSpace::set_index_parameters

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 178 · prototype

```
void faiss::ParameterSpace::set_index_parameters(Index * index,const char * param_string) const
```

Комментарий исходника

```
set a combination of parameters described by a string
```

<a id="sym-1807399"></a>

## faiss::ParameterSpace::set_index_parameter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 181 · prototype

```
void faiss::ParameterSpace::set_index_parameter(Index * index,const std::string & name,double val) const
```

Комментарий исходника

```
set one of the parameters, returns whether setting was successful
```

<a id="sym-1807400"></a>

## faiss::ParameterSpace::update_bounds

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 188 · prototype

```
void faiss::ParameterSpace::update_bounds(size_t cno,const OperatingPoint & op,double * upper_bound_perf,double * lower_bound_t) const
```

Комментарий исходника

```
find an upper bound on the performance and a lower bound on t
for configuration cno given another operating point op
```

<a id="sym-1807401"></a>

## faiss::ParameterSpace::explore

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 200 · prototype

```
void faiss::ParameterSpace::explore(Index * index,size_t nq,const float * xq,const AutoTuneCriterion & crit,OperatingPoints * ops) const
```

Комментарий исходника

```
explore operating points
@param index   index to run on
@param xq      query vectors (size nq * index.d)
@param crit    selection criterion
@param ops     resulting operating points
```

<a id="sym-1807402"></a>

## faiss::ParameterSpace::~ParameterSpace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/AutoTune.h, строка 207 · function

```
faiss::ParameterSpace::~ParameterSpace()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1807403"></a>

## faiss::Clustering::Clustering

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 95 · prototype

```
faiss::Clustering::Clustering(int d,int k)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807404"></a>

## faiss::Clustering::Clustering

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 96 · prototype

```
faiss::Clustering::Clustering(int d,int k,const ClusteringParameters & cp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807405"></a>

## faiss::Clustering::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 104 · prototype

```
void faiss::Clustering::train(idx_t n,const float * x,faiss::Index & index,const float * x_weights=nullptr)
```

Комментарий исходника

```
run k-means training

@param x          training vectors, size n * d
@param index      index used for assignment
@param x_weights  weight associated to each vector: NULL or size n
```

<a id="sym-1807406"></a>

## faiss::Clustering::train_encoded

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 118 · prototype

```
void faiss::Clustering::train_encoded(idx_t nx,const uint8_t * x_in,const Index * codec,Index & index,const float * weights=nullptr)
```

Комментарий исходника

```
run with encoded vectors

in addition to train()'s parameters takes a codec as parameter
to decode the input vectors.

@param codec      codec used to decode the vectors (nullptr =
                  vectors are in fact floats)
```

<a id="sym-1807407"></a>

## faiss::Clustering::post_process_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 127 · prototype

```
void faiss::Clustering::post_process_centroids()
```

Комментарий исходника

```
Post-process the centroids after each centroid update.
includes optional L2 normalization and nearest integer rounding
```

<a id="sym-1807408"></a>

## faiss::Clustering::~Clustering

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 129 · function

```
faiss::Clustering::~Clustering()
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1807409"></a>

## faiss::Clustering1D::Clustering1D

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 137 · prototype

```
faiss::Clustering1D::Clustering1D(int k)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807410"></a>

## faiss::Clustering1D::Clustering1D

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 139 · prototype

```
faiss::Clustering1D::Clustering1D(int k,const ClusteringParameters & cp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807411"></a>

## faiss::Clustering1D::train_exact

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 141 · prototype

```
void faiss::Clustering1D::train_exact(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807412"></a>

## faiss::Clustering1D::~Clustering1D

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 143 · function

```
faiss::Clustering1D::~Clustering1D()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1807413"></a>

## faiss::ProgressiveDimClusteringParameters::ProgressiveDimClusteringParameters

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 150 · prototype

```
faiss::ProgressiveDimClusteringParameters::ProgressiveDimClusteringParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807414"></a>

## faiss::ProgressiveDimIndexFactory::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 156 · prototype

```
Index * faiss::ProgressiveDimIndexFactory::operator ()(int dim)
```

Комментарий исходника

```
ownership transferred to caller
```

<a id="sym-1807415"></a>

## faiss::ProgressiveDimIndexFactory::~ProgressiveDimIndexFactory

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 158 · function

```
faiss::ProgressiveDimIndexFactory::~ProgressiveDimIndexFactory()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1807416"></a>

## faiss::ProgressiveDimClustering::ProgressiveDimClustering

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 184 · prototype

```
faiss::ProgressiveDimClustering::ProgressiveDimClustering(int d,int k)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807417"></a>

## faiss::ProgressiveDimClustering::ProgressiveDimClustering

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 185 · prototype

```
faiss::ProgressiveDimClustering::ProgressiveDimClustering(int d,int k,const ProgressiveDimClusteringParameters & cp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807418"></a>

## faiss::ProgressiveDimClustering::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 190 · prototype

```
void faiss::ProgressiveDimClustering::train(idx_t n,const float * x,ProgressiveDimIndexFactory & factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807419"></a>

## faiss::ProgressiveDimClustering::~ProgressiveDimClustering

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 192 · function

```
faiss::ProgressiveDimClustering::~ProgressiveDimClustering()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1807420"></a>

## faiss::kmeans_clustering

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Clustering.h, строка 204 · prototype

```
float faiss::kmeans_clustering(size_t d,size_t n,size_t k,const float * x,float * centroids)
```

Комментарий исходника

```
simplified interface

@param d dimension of the data
@param n nb of training vectors
@param k nb of output centroids
@param x training set (size n * d)
@param centroids output centroids (size k * d)
@return final quantization error
```

<a id="sym-1807421"></a>

## faiss::ivflib::check_compatible_for_merge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 31 · prototype

```
void faiss::ivflib::check_compatible_for_merge(const Index * index1,const Index * index2)
```

Комментарий исходника

```
check if two indexes have the same parameters and are trained in
the same way, otherwise throw.
```

<a id="sym-1807422"></a>

## faiss::ivflib::extract_index_ivf

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 38 · prototype

```
const IndexIVF * faiss::ivflib::extract_index_ivf(const Index * index)
```

Комментарий исходника

```
get an IndexIVF from an index. The index may be an IndexIVF or
some wrapper class that encloses an IndexIVF

throws an exception if this is not the case.
```

<a id="sym-1807423"></a>

## faiss::ivflib::extract_index_ivf

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 39 · prototype

```
IndexIVF * faiss::ivflib::extract_index_ivf(Index * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807424"></a>

## faiss::ivflib::try_extract_index_ivf

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 42 · prototype

```
const IndexIVF * faiss::ivflib::try_extract_index_ivf(const Index * index)
```

Комментарий исходника

```
same as above but returns nullptr instead of throwing on failure
```

<a id="sym-1807425"></a>

## faiss::ivflib::try_extract_index_ivf

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 43 · prototype

```
IndexIVF * faiss::ivflib::try_extract_index_ivf(Index * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807426"></a>

## faiss::ivflib::merge_into

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 50 · prototype

```
void faiss::ivflib::merge_into(Index * index0,Index * index1,bool shift_ids)
```

Комментарий исходника

```
Merge index1 into index0. Works on IndexIVF's and IndexIVF's
 embedded in a IndexPreTransform. On output, the index1 is empty.

@param shift_ids: translate the ids from index1 to index0->prev_ntotal
```

<a id="sym-1807427"></a>

## faiss::ivflib::search_centroid

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 61 · prototype

```
void faiss::ivflib::search_centroid(Index * index,const float * x,int n,idx_t * centroid_ids)
```

Комментарий исходника

```
Returns the cluster the embeddings belong to.

@param index      Index, which should be an IVF index
                  (otherwise there are no clusters)
@param embeddings object descriptors for which the centroids should be found,
                  size num_objects * d
@param centroid_ids
                  cluster id each object belongs to, size num_objects
```

<a id="sym-1807428"></a>

## faiss::ivflib::search_and_return_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 73 · prototype

```
void faiss::ivflib::search_and_return_centroids(Index * index,size_t n,const float * xin,long k,float * distances,idx_t * labels,idx_t * query_centroid_ids,idx_t * result_centroid_ids)
```

Комментарий исходника

```
Returns the cluster the embeddings belong to.

@param index      Index, which should be an IVF index
                  (otherwise there are no clusters)
@param query_centroid_ids
                  centroid ids corresponding to the query vectors (size n)
@param result_centroid_ids
                  centroid ids corresponding to the results (size n * k)
other arguments are the same as the standard search function
```

<a id="sym-1807429"></a>

## faiss::ivflib::SlidingIndexWindow::SlidingIndexWindow

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 103 · prototype

```
faiss::ivflib::SlidingIndexWindow::SlidingIndexWindow(Index * index)
```

Комментарий исходника

```
index should be initially empty and trained
```

<a id="sym-1807430"></a>

## faiss::ivflib::SlidingIndexWindow::step

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 109 · prototype

```
void faiss::ivflib::SlidingIndexWindow::step(const Index * sub_index,bool remove_oldest)
```

Комментарий исходника

```
Add one index to the current index and remove the oldest one.

@param sub_index        slice to swap in (can be NULL)
@param remove_oldest    if true, remove the oldest slices
```

<a id="sym-1807431"></a>

## faiss::ivflib::get_invlist_range

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 113 · prototype

```
ArrayInvertedLists * faiss::ivflib::get_invlist_range(const Index * index,long i0,long i1)
```

Комментарий исходника

```
Get a subset of inverted lists [i0, i1)
```

<a id="sym-1807432"></a>

## faiss::ivflib::set_invlist_range

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 116 · prototype

```
void faiss::ivflib::set_invlist_range(Index * index,long i0,long i1,ArrayInvertedLists * src)
```

Комментарий исходника

```
Set a subset of inverted lists
```

<a id="sym-1807433"></a>

## faiss::ivflib::search_with_parameters

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 128 · prototype

```
void faiss::ivflib::search_with_parameters(const Index * index,idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const IVFSearchParameters * params,size_t * nb_dis=nullptr,double * ms_per_stage=nullptr)
```

Комментарий исходника

```
search an IndexIVF, possibly embedded in an IndexPreTransform with
given parameters. This is a way to set the nprobe and get
statdistics in a thread-safe way.

Optionally returns (if non-nullptr):
- nb_dis: number of distances computed
- ms_per_stage: [0]: preprocessing time
                [1]: coarse quantization,
                [2]: list scanning
```

<a id="sym-1807434"></a>

## faiss::ivflib::range_search_with_parameters

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 140 · prototype

```
void faiss::ivflib::range_search_with_parameters(const Index * index,idx_t n,const float * x,float radius,RangeSearchResult * result,const IVFSearchParameters * params,size_t * nb_dis=nullptr,double * ms_per_stage=nullptr)
```

Комментарий исходника

```
same as search_with_parameters but for range search
```

<a id="sym-1807435"></a>

## faiss::ivflib::ivf_residual_from_quantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 153 · prototype

```
IndexIVFResidualQuantizer * faiss::ivflib::ivf_residual_from_quantizer(const ResidualQuantizer &,int nlevel)
```

Комментарий исходника

```
Build an IndexIVFResidualQuantizer from an ResidualQuantizer, using the
nlevel first components as coarse quantizer and the rest as codes in invlists
```

<a id="sym-1807436"></a>

## faiss::ivflib::ivf_residual_add_from_flat_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 165 · prototype

```
void faiss::ivflib::ivf_residual_add_from_flat_codes(IndexIVFResidualQuantizer * ivfrq,size_t ncode,const uint8_t * codes,int64_t code_size=-1)
```

Комментарий исходника

```
add from codes. NB that the norm component is not used, so the code_size can
be provided.

@param ivfrq      index to populate with the codes
@param codes      codes to add, size (ncode, code_size)
@param code_size  override the ivfrq's code_size, useful if the norm encoding
                  is different
```

<a id="sym-1807437"></a>

## faiss::ivflib::ShardingFunction::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 172 · prototype

```
int64_t faiss::ivflib::ShardingFunction::operator ()(int64_t i,int64_t shard_count)
```

Явное объявление · строки 172–172

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1807438"></a>

## faiss::ivflib::ShardingFunction::~ShardingFunction

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 173 · prototype

```
faiss::ivflib::ShardingFunction::~ShardingFunction()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1807439"></a>

## faiss::ivflib::ShardingFunction::ShardingFunction

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 174 · function

```
faiss::ivflib::ShardingFunction::ShardingFunction()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1807440"></a>

## faiss::ivflib::ShardingFunction::ShardingFunction

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 175 · prototype

```
faiss::ivflib::ShardingFunction::ShardingFunction(const ShardingFunction &)
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1807441"></a>

## faiss::ivflib::ShardingFunction::ShardingFunction

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 176 · prototype

```
faiss::ivflib::ShardingFunction::ShardingFunction(ShardingFunction &&)
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1807442"></a>

## faiss::ivflib::ShardingFunction::operator =

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 177 · prototype

```
ShardingFunction & faiss::ivflib::ShardingFunction::operator =(const ShardingFunction &)
```

Явное объявление · строки 177–177

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1807443"></a>

## faiss::ivflib::ShardingFunction::operator =

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 178 · prototype

```
ShardingFunction & faiss::ivflib::ShardingFunction::operator =(ShardingFunction &&)
```

Явное объявление · строки 178–178

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1807444"></a>

## faiss::ivflib::DefaultShardingFunction::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 181 · prototype

```
int64_t faiss::ivflib::DefaultShardingFunction::operator ()(int64_t i,int64_t shard_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807445"></a>

## faiss::ivflib::shard_ivf_index_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 198 · prototype

```
void faiss::ivflib::shard_ivf_index_centroids(IndexIVF * index,int64_t shard_count=20,const std::string & filename_template="shard.%d.index",ShardingFunction * sharding_function=nullptr,bool generate_ids=false)
```

Комментарий исходника

```
Shards an IVF index centroids by the given sharding function, and writes
the index to the path given by filename_generator. The centroids must already
be added to the index quantizer.

@param index             The IVF index containing centroids to shard.
@param shard_count       Number of shards.
@param filename_template Template for shard filenames.
@param sharding_function The function to shard by. The default is ith vector
                         mod shard_count.
@param generate_ids      Generates ids using IndexIDMap2. If true, ids will
                         match the default ids in the unsharded index.
@return                  The number of shards written.
```

<a id="sym-1807446"></a>

## faiss::ivflib::shard_binary_ivf_index_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IVFlib.h, строка 205 · prototype

```
void faiss::ivflib::shard_binary_ivf_index_centroids(faiss::IndexBinaryIVF * index,int64_t shard_count=20,const std::string & filename_template="shard.%d.index",ShardingFunction * sharding_function=nullptr,bool generate_ids=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807447"></a>

## faiss::get_numeric_type_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 66 · function

```
size_t faiss::get_numeric_type_size(NumericType numeric_type)
```

AST · строки 66–79

```
67 Выбор ветви — switch (numeric_type)
68   Ветка NumericType::Float32
69     Возвращает 4
70   Ветка NumericType::Float16
71     Возвращает 2
72   Ветка NumericType::UInt8
73   Ветка NumericType::Int8
74     Возвращает 1
75   Ветка default
76     Вызывает FAISS_THROW_MSG( "Unknown Numeric Type. Only supports Float32, Float16")
```

<a id="sym-1807448"></a>

## faiss::SearchParameters::~SearchParameters

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 90 · function

```
faiss::SearchParameters::~SearchParameters()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1807449"></a>

## faiss::Index::Index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 115 · function

```
faiss::Index::Index(idx_t d=0,MetricType metric=METRIC_L2)
```

AST · строки 115–121

```
116 Инициализирует — : d(d), ntotal(0), verbose(false), is_trained(true), metric_type(metric), metric_arg(0)
121 Пустое тело функции.
```

<a id="sym-1807450"></a>

## faiss::Index::~Index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 123 · prototype

```
faiss::Index::~Index()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807451"></a>

## faiss::Index::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 130 · prototype

```
void faiss::Index::train(idx_t n,const float * x)
```

Комментарий исходника

```
Perform training on a representative set of vectors

@param n      nb of training vectors
@param x      training vectors, size n * d
```

<a id="sym-1807452"></a>

## faiss::Index::train_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 132 · function

```
void faiss::Index::train_ex(idx_t n,const void * x,NumericType numeric_type)
```

AST · строки 132–138

```
133 Если (numeric_type == NumericType::Float32)
134   Вызывает train(n, static_cast<const float*>(x))
135 Иначе
136   Вызывает FAISS_THROW_MSG("Index::train: unsupported numeric type")
```

<a id="sym-1807453"></a>

## faiss::Index::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 148 · prototype

```
void faiss::Index::add(idx_t n,const float * x)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807454"></a>

## faiss::Index::add_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 150 · function

```
void faiss::Index::add_ex(idx_t n,const void * x,NumericType numeric_type)
```

AST · строки 150–156

```
151 Если (numeric_type == NumericType::Float32)
152   Вызывает add(n, static_cast<const float*>(x))
153 Иначе
154   Вызывает FAISS_THROW_MSG("Index::add: unsupported numeric type")
```

<a id="sym-1807455"></a>

## faiss::Index::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 167 · prototype

```
void faiss::Index::add_with_ids(idx_t n,const float * x,const idx_t * xids)
```

Комментарий исходника

```
Same as add, but stores xids instead of sequential ids.

The default implementation fails with an assertion, as it is
not supported by all indexes.

@param n         number of vectors
@param x         input vectors, size n * d
@param xids      if non-null, ids to store for the vectors (size n)
```

<a id="sym-1807456"></a>

## faiss::Index::add_with_ids_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 168 · function

```
void faiss::Index::add_with_ids_ex(idx_t n,const void * x,NumericType numeric_type,const idx_t * xids)
```

AST · строки 168–178

```
173 Если (numeric_type == NumericType::Float32)
174   Вызывает add_with_ids(n, static_cast<const float*>(x), xids)
175 Иначе
176   Вызывает FAISS_THROW_MSG("Index::add_with_ids: unsupported numeric type")
```

<a id="sym-1807457"></a>

## faiss::Index::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 191 · prototype

```
void faiss::Index::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807458"></a>

## faiss::Index::search_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 199 · function

```
void faiss::Index::search_ex(idx_t n,const void * x,NumericType numeric_type,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

AST · строки 199–217

```
207 Если (numeric_type == NumericType::Float32)
208   Вызывает search(n, static_cast<const float*>(x), k, distances, labels, params)
214 Иначе
215   Вызывает FAISS_THROW_MSG("Index::search: unsupported numeric type")
```

<a id="sym-1807459"></a>

## faiss::Index::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 230 · prototype

```
void faiss::Index::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
query n vectors of dimension d to the index.

return all vectors with distance < radius. Note that many
indexes do not implement the range_search (only the k-NN search
is mandatory).

@param n           number of vectors
@param x           input vectors to search, size n * d
@param radius      search radius
@param result      result table
```

<a id="sym-1807460"></a>

## faiss::Index::assign

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 246 · prototype

```
void faiss::Index::assign(idx_t n,const float * x,idx_t * labels,idx_t k=1) const
```

Комментарий исходника

```
return the indexes of the k vectors closest to the query x.

This function is identical as search but only return labels of
neighbors.
@param n           number of vectors
@param x           input vectors to search, size n * d
@param labels      output labels of the NNs, size n*k
@param k           number of nearest neighbours
```

<a id="sym-1807461"></a>

## faiss::Index::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 250 · prototype

```
void faiss::Index::reset()
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807462"></a>

## faiss::Index::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 255 · prototype

```
size_t faiss::Index::remove_ids(const IDSelector & sel)
```

Комментарий исходника

```
removes IDs from the index. Not supported by all
indexes. Returns the number of elements removed.
```

<a id="sym-1807463"></a>

## faiss::Index::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 263 · prototype

```
void faiss::Index::reconstruct(idx_t key,float * recons) const
```

Комментарий исходника

```
Reconstruct a stored vector (or an approximation if lossy coding)

this function may not be defined for some indexes
@param key         id of the vector to reconstruct
@param recons      reconstructed vector (size d)
```

<a id="sym-1807464"></a>

## faiss::Index::reconstruct_batch

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 273 · prototype

```
void faiss::Index::reconstruct_batch(idx_t n,const idx_t * keys,float * recons) const
```

Комментарий исходника

```
Reconstruct several stored vectors (or an approximation if lossy
coding)

this function may not be defined for some indexes
@param n           number of vectors to reconstruct
@param keys        ids of the vectors to reconstruct (size n)
@param recons      reconstructed vector (size n * d)
```

<a id="sym-1807465"></a>

## faiss::Index::reconstruct_n

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 283 · prototype

```
void faiss::Index::reconstruct_n(idx_t i0,idx_t ni,float * recons) const
```

Комментарий исходника

```
Reconstruct vectors i0 to i0 + ni - 1

this function may not be defined for some indexes
@param i0          index of the first vector in the sequence
@param ni          number of vectors in the sequence
@param recons      reconstructed vector (size ni * d)
```

<a id="sym-1807466"></a>

## faiss::Index::search_and_reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 298 · prototype

```
void faiss::Index::search_and_reconstruct(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,float * recons,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Similar to search, but also reconstructs the stored vectors (or an
approximation in the case of lossy coding) for the search results.

If there are not enough results for a query, the resulting arrays
is padded with -1s.

@param n           number of vectors
@param x           input vectors to search, size n * d
@param k           number of extracted vectors
@param distances   output pairwise distances, size n*k
@param labels      output labels of the NNs, size n*k
@param recons      reconstructed vectors size (n, k, d)
```

<a id="sym-1807467"></a>

## faiss::Index::search_subset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 321 · prototype

```
void faiss::Index::search_subset(idx_t n,const float * x,idx_t k_base,const idx_t * base_labels,idx_t k,float * distances,idx_t * labels) const
```

Комментарий исходника

```
Similar to search, but operates on a potentially different subset
of the dataset for each query.

The default implementation fails with an assertion, as it is
not supported by all indexes.

@param n           number of vectors
@param x           input vectors, size n * d
@param k_base      number of vectors to search from
@param base_labels ids of the vectors to search from
@param k           desired number of results per query
@param distances   output pairwise distances, size n*k
@param labels      output labels of the NNs, size n*k
```

<a id="sym-1807468"></a>

## faiss::Index::compute_residual

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 341 · prototype

```
void faiss::Index::compute_residual(const float * x,float * residual,idx_t key) const
```

Комментарий исходника

```
Computes a residual vector after indexing encoding.

The residual vector is the difference between a vector and the
reconstruction that can be decoded from its representation in
the index. The residual can be used for multiple-stage indexing
methods, like IndexIVF's methods.

@param x           input vector, size d
@param residual    output residual vector, size d
@param key         encoded index, as returned by search and assign
```

<a id="sym-1807469"></a>

## faiss::Index::compute_residual_n

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 357 · prototype

```
void faiss::Index::compute_residual_n(idx_t n,const float * xs,float * residuals,const idx_t * keys) const
```

Комментарий исходника

```
Computes a residual vector after indexing encoding (batch form).
Equivalent to calling compute_residual for each vector.

The residual vector is the difference between a vector and the
reconstruction that can be decoded from its representation in
the index. The residual can be used for multiple-stage indexing
methods, like IndexIVF's methods.

@param n           number of vectors
@param xs          input vectors, size (n x d)
@param residuals   output residual vectors, size (n x d)
@param keys        encoded index, as returned by search and assign
```

<a id="sym-1807470"></a>

## faiss::Index::get_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 369 · prototype

```
DistanceComputer * faiss::Index::get_distance_computer() const
```

Комментарий исходника

```
Get a DistanceComputer (defined in AuxIndexStructures) object
for this kind of index.

DistanceComputer is implemented for indexes that support random
access of their vectors.
```

<a id="sym-1807471"></a>

## faiss::Index::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 374 · prototype

```
size_t faiss::Index::sa_code_size() const
```

Комментарий исходника

```
size of the produced codes in bytes
```

<a id="sym-1807472"></a>

## faiss::Index::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 382 · prototype

```
void faiss::Index::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Комментарий исходника

```
encode a set of vectors

@param n       number of vectors
@param x       input vectors, size n * d
@param bytes   output encoded vectors, size n * sa_code_size()
```

<a id="sym-1807473"></a>

## faiss::Index::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 390 · prototype

```
void faiss::Index::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Комментарий исходника

```
decode a set of vectors

@param n       number of vectors
@param bytes   input encoded vectors, size n * sa_code_size()
@param x       output vectors, size n * d
```

<a id="sym-1807474"></a>

## faiss::Index::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 396 · prototype

```
void faiss::Index::merge_from(Index & otherIndex,idx_t add_id=0)
```

Комментарий исходника

```
moves the entries from another dataset to self.
On output, other is empty.
add_id is added to all moved ids
(for sequential ids, this would be this->ntotal)
```

<a id="sym-1807475"></a>

## faiss::Index::check_compatible_for_merge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 401 · prototype

```
void faiss::Index::check_compatible_for_merge(const Index & otherIndex) const
```

Комментарий исходника

```
check that the two indexes are compatible (ie, they are
trained in the same way and have the same
parameters). Otherwise throw.
```

<a id="sym-1807476"></a>

## faiss::Index::add_sa_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index.h, строка 408 · prototype

```
void faiss::Index::add_sa_codes(idx_t n,const uint8_t * codes,const idx_t * xids)
```

Комментарий исходника

```
Add vectors that are computed with the standalone codec

@param codes  codes to add size n * sa_code_size()
@param xids   corresponding ids, size n
```

<a id="sym-1807477"></a>

## faiss::Index2Layer::Index2Layer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index2Layer.h, строка 42 · prototype

```
faiss::Index2Layer::Index2Layer(Index * quantizer,size_t nlist,int M,int nbit=8,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807478"></a>

## faiss::Index2Layer::Index2Layer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index2Layer.h, строка 49 · prototype

```
faiss::Index2Layer::Index2Layer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807479"></a>

## faiss::Index2Layer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index2Layer.h, строка 52 · prototype

```
void faiss::Index2Layer::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807480"></a>

## faiss::Index2Layer::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index2Layer.h, строка 55 · prototype

```
void faiss::Index2Layer::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
not implemented
```

<a id="sym-1807481"></a>

## faiss::Index2Layer::get_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index2Layer.h, строка 63 · prototype

```
DistanceComputer * faiss::Index2Layer::get_distance_computer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807482"></a>

## faiss::Index2Layer::transfer_to_IVFPQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index2Layer.h, строка 66 · prototype

```
void faiss::Index2Layer::transfer_to_IVFPQ(IndexIVFPQ & other) const
```

Комментарий исходника

```
transfer the flat codes to an IVFPQ index
```

<a id="sym-1807483"></a>

## faiss::Index2Layer::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index2Layer.h, строка 69 · prototype

```
void faiss::Index2Layer::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Комментарий исходника

```
The standalone codec interface
```

<a id="sym-1807484"></a>

## faiss::Index2Layer::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/Index2Layer.h, строка 70 · prototype

```
void faiss::Index2Layer::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807485"></a>

## faiss::IndexAdditiveQuantizer::IndexAdditiveQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 31 · prototype

```
faiss::IndexAdditiveQuantizer::IndexAdditiveQuantizer(idx_t d,AdditiveQuantizer * aq,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807486"></a>

## faiss::IndexAdditiveQuantizer::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 36 · prototype

```
void faiss::IndexAdditiveQuantizer::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807487"></a>

## faiss::IndexAdditiveQuantizer::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 45 · prototype

```
void faiss::IndexAdditiveQuantizer::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Комментарий исходника

```
The standalone codec interface
```

<a id="sym-1807488"></a>

## faiss::IndexAdditiveQuantizer::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 47 · prototype

```
void faiss::IndexAdditiveQuantizer::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807489"></a>

## faiss::IndexAdditiveQuantizer::get_FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 49 · prototype

```
FlatCodesDistanceComputer * faiss::IndexAdditiveQuantizer::get_FlatCodesDistanceComputer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807490"></a>

## faiss::IndexResidualQuantizer::IndexResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 66 · prototype

```
faiss::IndexResidualQuantizer::IndexResidualQuantizer(int d,size_t M,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_decompress)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param M      number of subquantizers
@param nbits  number of bit per subvector index
```

<a id="sym-1807491"></a>

## faiss::IndexResidualQuantizer::IndexResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 73 · prototype

```
faiss::IndexResidualQuantizer::IndexResidualQuantizer(int d,const std::vector<size_t> & nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_decompress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807492"></a>

## faiss::IndexResidualQuantizer::IndexResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 79 · prototype

```
faiss::IndexResidualQuantizer::IndexResidualQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807493"></a>

## faiss::IndexResidualQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 81 · prototype

```
void faiss::IndexResidualQuantizer::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807494"></a>

## faiss::IndexLocalSearchQuantizer::IndexLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 93 · prototype

```
faiss::IndexLocalSearchQuantizer::IndexLocalSearchQuantizer(int d,size_t M,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_decompress)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param M      number of subquantizers
@param nbits  number of bit per subvector index
```

<a id="sym-1807495"></a>

## faiss::IndexLocalSearchQuantizer::IndexLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 100 · prototype

```
faiss::IndexLocalSearchQuantizer::IndexLocalSearchQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807496"></a>

## faiss::IndexLocalSearchQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 102 · prototype

```
void faiss::IndexLocalSearchQuantizer::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807497"></a>

## faiss::IndexProductResidualQuantizer::IndexProductResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 118 · prototype

```
faiss::IndexProductResidualQuantizer::IndexProductResidualQuantizer(int d,size_t nsplits,size_t Msub,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_decompress)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param nsplits  number of residual quantizers
@param Msub      number of subquantizers per RQ
@param nbits  number of bit per subvector index
```

<a id="sym-1807498"></a>

## faiss::IndexProductResidualQuantizer::IndexProductResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 126 · prototype

```
faiss::IndexProductResidualQuantizer::IndexProductResidualQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807499"></a>

## faiss::IndexProductResidualQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 128 · prototype

```
void faiss::IndexProductResidualQuantizer::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807500"></a>

## faiss::IndexProductLocalSearchQuantizer::IndexProductLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 144 · prototype

```
faiss::IndexProductLocalSearchQuantizer::IndexProductLocalSearchQuantizer(int d,size_t nsplits,size_t Msub,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_decompress)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param nsplits  number of local search quantizers
@param Msub     number of subquantizers per LSQ
@param nbits  number of bit per subvector index
```

<a id="sym-1807501"></a>

## faiss::IndexProductLocalSearchQuantizer::IndexProductLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 152 · prototype

```
faiss::IndexProductLocalSearchQuantizer::IndexProductLocalSearchQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807502"></a>

## faiss::IndexProductLocalSearchQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 154 · prototype

```
void faiss::IndexProductLocalSearchQuantizer::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807503"></a>

## faiss::AdditiveCoarseQuantizer::AdditiveCoarseQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 164 · prototype

```
faiss::AdditiveCoarseQuantizer::AdditiveCoarseQuantizer(idx_t d=0,AdditiveQuantizer * aq=nullptr,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807504"></a>

## faiss::AdditiveCoarseQuantizer::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 173 · prototype

```
void faiss::AdditiveCoarseQuantizer::add(idx_t n,const float * x)
```

Комментарий исходника

```
N/A
```

<a id="sym-1807505"></a>

## faiss::AdditiveCoarseQuantizer::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 175 · prototype

```
void faiss::AdditiveCoarseQuantizer::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807506"></a>

## faiss::AdditiveCoarseQuantizer::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 183 · prototype

```
void faiss::AdditiveCoarseQuantizer::reconstruct(idx_t key,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807507"></a>

## faiss::AdditiveCoarseQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 185 · prototype

```
void faiss::AdditiveCoarseQuantizer::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807508"></a>

## faiss::AdditiveCoarseQuantizer::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 188 · prototype

```
void faiss::AdditiveCoarseQuantizer::reset()
```

Комментарий исходника

```
N/A
```

<a id="sym-1807509"></a>

## faiss::SearchParametersResidualCoarseQuantizer::~SearchParametersResidualCoarseQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 193 · function

```
faiss::SearchParametersResidualCoarseQuantizer::~SearchParametersResidualCoarseQuantizer()
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-1807510"></a>

## faiss::ResidualCoarseQuantizer::set_beam_factor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 208 · prototype

```
void faiss::ResidualCoarseQuantizer::set_beam_factor(float new_beam_factor)
```

Комментарий исходника

```
computes centroid norms if required
```

<a id="sym-1807511"></a>

## faiss::ResidualCoarseQuantizer::ResidualCoarseQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 216 · prototype

```
faiss::ResidualCoarseQuantizer::ResidualCoarseQuantizer(int d,size_t M,size_t nbits,MetricType metric=METRIC_L2)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param M      number of subquantizers
@param nbits  number of bit per subvector index
```

<a id="sym-1807512"></a>

## faiss::ResidualCoarseQuantizer::ResidualCoarseQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 222 · prototype

```
faiss::ResidualCoarseQuantizer::ResidualCoarseQuantizer(int d,const std::vector<size_t> & nbits,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807513"></a>

## faiss::ResidualCoarseQuantizer::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 227 · prototype

```
void faiss::ResidualCoarseQuantizer::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807514"></a>

## faiss::ResidualCoarseQuantizer::initialize_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 237 · prototype

```
void faiss::ResidualCoarseQuantizer::initialize_from(const ResidualCoarseQuantizer & other)
```

Комментарий исходника

```
Copy the M first codebook levels from other. Useful to crop a
ResidualQuantizer to its first M quantizers.
```

<a id="sym-1807515"></a>

## faiss::ResidualCoarseQuantizer::ResidualCoarseQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 239 · prototype

```
faiss::ResidualCoarseQuantizer::ResidualCoarseQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807516"></a>

## faiss::LocalSearchCoarseQuantizer::LocalSearchCoarseQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 252 · prototype

```
faiss::LocalSearchCoarseQuantizer::LocalSearchCoarseQuantizer(int d,size_t M,size_t nbits,MetricType metric=METRIC_L2)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param M      number of subquantizers
@param nbits  number of bit per subvector index
```

<a id="sym-1807517"></a>

## faiss::LocalSearchCoarseQuantizer::LocalSearchCoarseQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizer.h, строка 258 · prototype

```
faiss::LocalSearchCoarseQuantizer::LocalSearchCoarseQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807518"></a>

## faiss::IndexAdditiveQuantizerFastScan::IndexAdditiveQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 40 · prototype

```
faiss::IndexAdditiveQuantizerFastScan::IndexAdditiveQuantizerFastScan(AdditiveQuantizer * aq,MetricType metric=METRIC_L2,int bbs=32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807519"></a>

## faiss::IndexAdditiveQuantizerFastScan::init

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 45 · prototype

```
void faiss::IndexAdditiveQuantizerFastScan::init(AdditiveQuantizer * aq,MetricType metric=METRIC_L2,int bbs=32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807520"></a>

## faiss::IndexAdditiveQuantizerFastScan::IndexAdditiveQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 50 · prototype

```
faiss::IndexAdditiveQuantizerFastScan::IndexAdditiveQuantizerFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807521"></a>

## faiss::IndexAdditiveQuantizerFastScan::IndexAdditiveQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 55 · prototype

```
faiss::IndexAdditiveQuantizerFastScan::IndexAdditiveQuantizerFastScan(const IndexAdditiveQuantizer & orig,int bbs=32)
```

Комментарий исходника

```
build from an existing IndexAQ
```

<a id="sym-1807522"></a>

## faiss::IndexAdditiveQuantizerFastScan::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 59 · prototype

```
void faiss::IndexAdditiveQuantizerFastScan::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807523"></a>

## faiss::IndexAdditiveQuantizerFastScan::estimate_norm_scale

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 61 · prototype

```
void faiss::IndexAdditiveQuantizerFastScan::estimate_norm_scale(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807524"></a>

## faiss::IndexAdditiveQuantizerFastScan::compute_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 63 · prototype

```
void faiss::IndexAdditiveQuantizerFastScan::compute_codes(uint8_t * codes,idx_t n,const float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807525"></a>

## faiss::IndexAdditiveQuantizerFastScan::compute_float_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 65 · prototype

```
void faiss::IndexAdditiveQuantizerFastScan::compute_float_LUT(float * lut,idx_t n,const float * x,const FastScanDistancePostProcessing & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807526"></a>

## faiss::IndexAdditiveQuantizerFastScan::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 71 · prototype

```
void faiss::IndexAdditiveQuantizerFastScan::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807527"></a>

## faiss::IndexAdditiveQuantizerFastScan::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 88 · prototype

```
void faiss::IndexAdditiveQuantizerFastScan::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Комментарий исходника

```
Decode a set of vectors.

 NOTE: The codes in the IndexAdditiveQuantizerFastScan object are non-
       contiguous. But this method requires a contiguous representation.

@param n       number of vectors
@param bytes   input encoded vectors, size n * code_size
@param x       output vectors, size n * d
```

<a id="sym-1807528"></a>

## faiss::IndexResidualQuantizerFastScan::IndexResidualQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 107 · prototype

```
faiss::IndexResidualQuantizerFastScan::IndexResidualQuantizerFastScan(int d,size_t M,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_norm_rq2x4,int bbs=32)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param M      number of subquantizers
@param nbits  number of bit per subvector index
@param metric  metric type
@param search_type AQ search type
```

<a id="sym-1807529"></a>

## faiss::IndexResidualQuantizerFastScan::IndexResidualQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 115 · prototype

```
faiss::IndexResidualQuantizerFastScan::IndexResidualQuantizerFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807530"></a>

## faiss::IndexLocalSearchQuantizerFastScan::IndexLocalSearchQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 133 · prototype

```
faiss::IndexLocalSearchQuantizerFastScan::IndexLocalSearchQuantizerFastScan(int d,size_t M,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_norm_lsq2x4,int bbs=32)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param M      number of subquantizers
@param nbits  number of bit per subvector index
@param metric  metric type
@param search_type AQ search type
```

<a id="sym-1807531"></a>

## faiss::IndexLocalSearchQuantizerFastScan::IndexLocalSearchQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 141 · prototype

```
faiss::IndexLocalSearchQuantizerFastScan::IndexLocalSearchQuantizerFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807532"></a>

## faiss::IndexProductResidualQuantizerFastScan::IndexProductResidualQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 161 · prototype

```
faiss::IndexProductResidualQuantizerFastScan::IndexProductResidualQuantizerFastScan(int d,size_t nsplits,size_t Msub,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_norm_rq2x4,int bbs=32)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param nsplits  number of residual quantizers
@param Msub     number of subquantizers per RQ
@param nbits  number of bit per subvector index
@param metric  metric type
@param search_type AQ search type
```

<a id="sym-1807533"></a>

## faiss::IndexProductResidualQuantizerFastScan::IndexProductResidualQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 170 · prototype

```
faiss::IndexProductResidualQuantizerFastScan::IndexProductResidualQuantizerFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807534"></a>

## faiss::IndexProductLocalSearchQuantizerFastScan::IndexProductLocalSearchQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 191 · prototype

```
faiss::IndexProductLocalSearchQuantizerFastScan::IndexProductLocalSearchQuantizerFastScan(int d,size_t nsplits,size_t Msub,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_norm_rq2x4,int bbs=32)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param nsplits  number of local search quantizers
@param Msub     number of subquantizers per LSQ
@param nbits  number of bit per subvector index
@param metric  metric type
@param search_type AQ search type
```

<a id="sym-1807535"></a>

## faiss::IndexProductLocalSearchQuantizerFastScan::IndexProductLocalSearchQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexAdditiveQuantizerFastScan.h, строка 200 · prototype

```
faiss::IndexProductLocalSearchQuantizerFastScan::IndexProductLocalSearchQuantizerFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807536"></a>

## faiss::IndexBinary::IndexBinary

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 45 · prototype

```
faiss::IndexBinary::IndexBinary(idx_t d=0,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807537"></a>

## faiss::IndexBinary::~IndexBinary

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 47 · prototype

```
faiss::IndexBinary::~IndexBinary()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807538"></a>

## faiss::IndexBinary::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 54 · prototype

```
void faiss::IndexBinary::train(idx_t n,const uint8_t * x)
```

Комментарий исходника

```
Perform training on a representative set of vectors.

@param n      nb of training vectors
@param x      training vectors, size n * d / 8
```

<a id="sym-1807539"></a>

## faiss::IndexBinary::train_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 55 · function

```
void faiss::IndexBinary::train_ex(idx_t n,const void * x,NumericType numeric_type)
```

AST · строки 55–61

```
56 Если (numeric_type == NumericType::UInt8)
57   Вызывает train(n, static_cast<const uint8_t*>(x))
58 Иначе
59   Вызывает FAISS_THROW_MSG("IndexBinary::train: unsupported numeric type")
```

<a id="sym-1807540"></a>

## faiss::IndexBinary::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 68 · prototype

```
void faiss::IndexBinary::add(idx_t n,const uint8_t * x)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807541"></a>

## faiss::IndexBinary::add_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 69 · function

```
void faiss::IndexBinary::add_ex(idx_t n,const void * x,NumericType numeric_type)
```

AST · строки 69–75

```
70 Если (numeric_type == NumericType::UInt8)
71   Вызывает add(n, static_cast<const uint8_t*>(x))
72 Иначе
73   Вызывает FAISS_THROW_MSG("IndexBinary::add: unsupported numeric type")
```

<a id="sym-1807542"></a>

## faiss::IndexBinary::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 84 · prototype

```
void faiss::IndexBinary::add_with_ids(idx_t n,const uint8_t * x,const idx_t * xids)
```

Комментарий исходника

```
Same as add, but stores xids instead of sequential ids.

The default implementation fails with an assertion, as it is
not supported by all indexes.

@param xids if non-null, ids to store for the vectors (size n)
```

<a id="sym-1807543"></a>

## faiss::IndexBinary::add_with_ids_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 85 · function

```
void faiss::IndexBinary::add_with_ids_ex(idx_t n,const void * x,NumericType numeric_type,const idx_t * xids)
```

AST · строки 85–96

```
90 Если (numeric_type == NumericType::UInt8)
91   Вызывает add_with_ids(n, static_cast<const uint8_t*>(x), xids)
92 Иначе
93   Вызывает FAISS_THROW_MSG( "IndexBinary::add_with_ids: unsupported numeric type")
```

<a id="sym-1807544"></a>

## faiss::IndexBinary::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 107 · prototype

```
void faiss::IndexBinary::search(idx_t n,const uint8_t * x,idx_t k,int32_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807545"></a>

## faiss::IndexBinary::search_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 114 · function

```
void faiss::IndexBinary::search_ex(idx_t n,const void * x,NumericType numeric_type,idx_t k,int32_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

AST · строки 114–132

```
122 Если (numeric_type == NumericType::UInt8)
123   Вызывает search(n, static_cast<const uint8_t*>(x), k, distances, labels, params)
129 Иначе
130   Вызывает FAISS_THROW_MSG("IndexBinary::search: unsupported numeric type")
```

<a id="sym-1807546"></a>

## faiss::IndexBinary::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 148 · prototype

```
void faiss::IndexBinary::range_search(idx_t n,const uint8_t * x,int radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Query n vectors of dimension d to the index.

return all vectors with distance < radius. Note that many indexes
do not implement the range_search (only the k-NN search is
mandatory). The distances are converted to float to reuse the
RangeSearchResult structure, but they are integer. By convention,
only distances < radius (strict comparison) are returned,
ie. radius = 0 does not return any result and 1 returns only
exact same vectors.

@param x           input vectors to search, size n * d / 8
@param radius      search radius
@param result      result table
```

<a id="sym-1807547"></a>

## faiss::IndexBinary::assign

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 162 · prototype

```
void faiss::IndexBinary::assign(idx_t n,const uint8_t * x,idx_t * labels,idx_t k=1) const
```

Комментарий исходника

```
Return the indexes of the k vectors closest to the query x.

This function is identical to search but only returns labels of
neighbors.
@param x           input vectors to search, size n * d / 8
@param labels      output labels of the NNs, size n*k
```

<a id="sym-1807548"></a>

## faiss::IndexBinary::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 165 · prototype

```
void faiss::IndexBinary::reset()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807549"></a>

## faiss::IndexBinary::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 169 · prototype

```
size_t faiss::IndexBinary::remove_ids(const IDSelector & sel)
```

Комментарий исходника

```
Removes IDs from the index. Not supported by all indexes.
```

<a id="sym-1807550"></a>

## faiss::IndexBinary::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 177 · prototype

```
void faiss::IndexBinary::reconstruct(idx_t key,uint8_t * recons) const
```

Комментарий исходника

```
Reconstruct a stored vector.

This function may not be defined for some indexes.
@param key         id of the vector to reconstruct
@param recons      reconstructed vector (size d / 8)
```

<a id="sym-1807551"></a>

## faiss::IndexBinary::reconstruct_n

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 184 · prototype

```
void faiss::IndexBinary::reconstruct_n(idx_t i0,idx_t ni,uint8_t * recons) const
```

Комментарий исходника

```
Reconstruct vectors i0 to i0 + ni - 1.

This function may not be defined for some indexes.
@param recons      reconstructed vectors (size ni * d / 8)
```

<a id="sym-1807552"></a>

## faiss::IndexBinary::search_and_reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 194 · prototype

```
void faiss::IndexBinary::search_and_reconstruct(idx_t n,const uint8_t * x,idx_t k,int32_t * distances,idx_t * labels,uint8_t * recons,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Similar to search, but also reconstructs the stored vectors (or an
approximation in the case of lossy coding) for the search results.

If there are not enough results for a query, the resulting array
is padded with -1s.

@param recons      reconstructed vectors size (n, k, d)
```

<a id="sym-1807553"></a>

## faiss::IndexBinary::display

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 204 · prototype

```
void faiss::IndexBinary::display() const
```

Комментарий исходника

```
Display the actual class name and some more info.
```

<a id="sym-1807554"></a>

## faiss::IndexBinary::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 210 · prototype

```
void faiss::IndexBinary::merge_from(IndexBinary & otherIndex,idx_t add_id=0)
```

Комментарий исходника

```
moves the entries from another dataset to self.
On output, other is empty.
add_id is added to all moved ids
(for sequential ids, this would be this->ntotal)
```

<a id="sym-1807555"></a>

## faiss::IndexBinary::check_compatible_for_merge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 215 · prototype

```
void faiss::IndexBinary::check_compatible_for_merge(const IndexBinary & otherIndex) const
```

Комментарий исходника

```
check that the two indexes are compatible (ie, they are
trained in the same way and have the same
parameters). Otherwise throw.
```

<a id="sym-1807556"></a>

## faiss::IndexBinary::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 219 · prototype

```
size_t faiss::IndexBinary::sa_code_size() const
```

Комментарий исходника

```
size of the produced codes in bytes
```

<a id="sym-1807557"></a>

## faiss::IndexBinary::add_sa_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinary.h, строка 222 · prototype

```
void faiss::IndexBinary::add_sa_codes(idx_t n,const uint8_t * codes,const idx_t * xids)
```

Комментарий исходника

```
Same as add_with_ids for IndexBinary.
```

<a id="sym-1807558"></a>

## faiss::IndexBinaryFlat::IndexBinaryFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFlat.h, строка 36 · prototype

```
faiss::IndexBinaryFlat::IndexBinaryFlat(idx_t d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807559"></a>

## faiss::IndexBinaryFlat::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFlat.h, строка 38 · prototype

```
void faiss::IndexBinaryFlat::add(idx_t n,const uint8_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807560"></a>

## faiss::IndexBinaryFlat::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFlat.h, строка 40 · prototype

```
void faiss::IndexBinaryFlat::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807561"></a>

## faiss::IndexBinaryFlat::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFlat.h, строка 42 · prototype

```
void faiss::IndexBinaryFlat::search(idx_t n,const uint8_t * x,idx_t k,int32_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807562"></a>

## faiss::IndexBinaryFlat::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFlat.h, строка 50 · prototype

```
void faiss::IndexBinaryFlat::range_search(idx_t n,const uint8_t * x,int radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807563"></a>

## faiss::IndexBinaryFlat::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFlat.h, строка 57 · prototype

```
void faiss::IndexBinaryFlat::reconstruct(idx_t key,uint8_t * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807564"></a>

## faiss::IndexBinaryFlat::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFlat.h, строка 62 · prototype

```
size_t faiss::IndexBinaryFlat::remove_ids(const IDSelector & sel)
```

Комментарий исходника

```
Remove some ids. Note that because of the indexing structure,
the semantics of this operation are different from the usual ones:
the new ids are shifted.
```

<a id="sym-1807565"></a>

## faiss::IndexBinaryFlat::IndexBinaryFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFlat.h, строка 64 · function

```
faiss::IndexBinaryFlat::IndexBinaryFlat()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1807566"></a>

## faiss::IndexBinaryFromFloat::IndexBinaryFromFloat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFromFloat.h, строка 31 · prototype

```
faiss::IndexBinaryFromFloat::IndexBinaryFromFloat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807567"></a>

## faiss::IndexBinaryFromFloat::IndexBinaryFromFloat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFromFloat.h, строка 33 · prototype

```
faiss::IndexBinaryFromFloat::IndexBinaryFromFloat(Index * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807568"></a>

## faiss::IndexBinaryFromFloat::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFromFloat.h, строка 37 · prototype

```
void faiss::IndexBinaryFromFloat::add(idx_t n,const uint8_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807569"></a>

## faiss::IndexBinaryFromFloat::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFromFloat.h, строка 39 · prototype

```
void faiss::IndexBinaryFromFloat::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807570"></a>

## faiss::IndexBinaryFromFloat::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFromFloat.h, строка 41 · prototype

```
void faiss::IndexBinaryFromFloat::search(idx_t n,const uint8_t * x,idx_t k,int32_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807571"></a>

## faiss::IndexBinaryFromFloat::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryFromFloat.h, строка 49 · prototype

```
void faiss::IndexBinaryFromFloat::train(idx_t n,const uint8_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807572"></a>

## faiss::IndexBinaryHNSW::IndexBinaryHNSW

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 43 · prototype

```
faiss::IndexBinaryHNSW::IndexBinaryHNSW()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807573"></a>

## faiss::IndexBinaryHNSW::IndexBinaryHNSW

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 44 · prototype

```
faiss::IndexBinaryHNSW::IndexBinaryHNSW(int d,int M=32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807574"></a>

## faiss::IndexBinaryHNSW::IndexBinaryHNSW

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 45 · prototype

```
faiss::IndexBinaryHNSW::IndexBinaryHNSW(IndexBinary * storage,int M=32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807575"></a>

## faiss::IndexBinaryHNSW::get_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 49 · prototype

```
DistanceComputer * faiss::IndexBinaryHNSW::get_distance_computer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807576"></a>

## faiss::IndexBinaryHNSW::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 51 · prototype

```
void faiss::IndexBinaryHNSW::add(idx_t n,const uint8_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807577"></a>

## faiss::IndexBinaryHNSW::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 54 · prototype

```
void faiss::IndexBinaryHNSW::train(idx_t n,const uint8_t * x)
```

Комментарий исходника

```
Trains the storage if needed
```

<a id="sym-1807578"></a>

## faiss::IndexBinaryHNSW::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 57 · prototype

```
void faiss::IndexBinaryHNSW::search(idx_t n,const uint8_t * x,idx_t k,int32_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
entry point for search
```

<a id="sym-1807579"></a>

## faiss::IndexBinaryHNSW::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 65 · prototype

```
void faiss::IndexBinaryHNSW::reconstruct(idx_t key,uint8_t * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807580"></a>

## faiss::IndexBinaryHNSW::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 67 · prototype

```
void faiss::IndexBinaryHNSW::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807581"></a>

## faiss::IndexBinaryHNSWCagra::IndexBinaryHNSWCagra

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 71 · prototype

```
faiss::IndexBinaryHNSWCagra::IndexBinaryHNSWCagra()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807582"></a>

## faiss::IndexBinaryHNSWCagra::IndexBinaryHNSWCagra

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 72 · prototype

```
faiss::IndexBinaryHNSWCagra::IndexBinaryHNSWCagra(int d,int M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807583"></a>

## faiss::IndexBinaryHNSWCagra::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 87 · prototype

```
void faiss::IndexBinaryHNSWCagra::add(idx_t n,const uint8_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807584"></a>

## faiss::IndexBinaryHNSWCagra::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHNSW.h, строка 90 · prototype

```
void faiss::IndexBinaryHNSWCagra::search(idx_t n,const uint8_t * x,idx_t k,int32_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
entry point for search
```

<a id="sym-1807585"></a>

## faiss::IndexBinaryHash::InvertedList::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 31 · prototype

```
void faiss::IndexBinaryHash::InvertedList::add(idx_t id,size_t code_size,const uint8_t * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807586"></a>

## faiss::IndexBinaryHash::IndexBinaryHash

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 39 · prototype

```
faiss::IndexBinaryHash::IndexBinaryHash(int d,int b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807587"></a>

## faiss::IndexBinaryHash::IndexBinaryHash

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 41 · prototype

```
faiss::IndexBinaryHash::IndexBinaryHash()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807588"></a>

## faiss::IndexBinaryHash::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 43 · prototype

```
void faiss::IndexBinaryHash::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807589"></a>

## faiss::IndexBinaryHash::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 45 · prototype

```
void faiss::IndexBinaryHash::add(idx_t n,const uint8_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807590"></a>

## faiss::IndexBinaryHash::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 47 · prototype

```
void faiss::IndexBinaryHash::add_with_ids(idx_t n,const uint8_t * x,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807591"></a>

## faiss::IndexBinaryHash::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 49 · prototype

```
void faiss::IndexBinaryHash::range_search(idx_t n,const uint8_t * x,int radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807592"></a>

## faiss::IndexBinaryHash::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 56 · prototype

```
void faiss::IndexBinaryHash::search(idx_t n,const uint8_t * x,idx_t k,int32_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807593"></a>

## faiss::IndexBinaryHash::display

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 64 · prototype

```
void faiss::IndexBinaryHash::display() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807594"></a>

## faiss::IndexBinaryHash::hashtable_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 65 · prototype

```
size_t faiss::IndexBinaryHash::hashtable_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807595"></a>

## faiss::IndexBinaryHashStats::IndexBinaryHashStats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 74 · function

```
faiss::IndexBinaryHashStats::IndexBinaryHashStats()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–76

```
75 Вызывает reset()
```

<a id="sym-1807596"></a>

## faiss::IndexBinaryHashStats::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 77 · prototype

```
void faiss::IndexBinaryHashStats::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 75](symbols-1808.md#sym-1807595)

<a id="sym-1807597"></a>

## faiss::IndexBinaryMultiHash::IndexBinaryMultiHash

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 98 · prototype

```
faiss::IndexBinaryMultiHash::IndexBinaryMultiHash(int d,int nhash,int b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807598"></a>

## faiss::IndexBinaryMultiHash::IndexBinaryMultiHash

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 100 · prototype

```
faiss::IndexBinaryMultiHash::IndexBinaryMultiHash()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807599"></a>

## faiss::IndexBinaryMultiHash::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 104 · prototype

```
void faiss::IndexBinaryMultiHash::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807600"></a>

## faiss::IndexBinaryMultiHash::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 106 · prototype

```
void faiss::IndexBinaryMultiHash::add(idx_t n,const uint8_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807601"></a>

## faiss::IndexBinaryMultiHash::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 108 · prototype

```
void faiss::IndexBinaryMultiHash::range_search(idx_t n,const uint8_t * x,int radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807602"></a>

## faiss::IndexBinaryMultiHash::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 115 · prototype

```
void faiss::IndexBinaryMultiHash::search(idx_t n,const uint8_t * x,idx_t k,int32_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807603"></a>

## faiss::IndexBinaryMultiHash::hashtable_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryHash.h, строка 123 · prototype

```
size_t faiss::IndexBinaryMultiHash::hashtable_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807604"></a>

## faiss::IndexBinaryIVF::IndexBinaryIVF

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 71 · prototype

```
faiss::IndexBinaryIVF::IndexBinaryIVF(IndexBinary * quantizer,size_t d,size_t nlist,bool own_invlists=true)
```

Комментарий исходника

```
The Inverted file takes a quantizer (an IndexBinary) on input,
which implements the function mapping a vector to a list
identifier. The pointer is borrowed: the quantizer should not
be deleted while the IndexBinaryIVF is in use.
```

<a id="sym-1807605"></a>

## faiss::IndexBinaryIVF::IndexBinaryIVF

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 77 · prototype

```
faiss::IndexBinaryIVF::IndexBinaryIVF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807606"></a>

## faiss::IndexBinaryIVF::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 81 · prototype

```
void faiss::IndexBinaryIVF::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807607"></a>

## faiss::IndexBinaryIVF::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 84 · prototype

```
void faiss::IndexBinaryIVF::train(idx_t n,const uint8_t * x)
```

Комментарий исходника

```
Trains the quantizer
```

<a id="sym-1807608"></a>

## faiss::IndexBinaryIVF::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 86 · prototype

```
void faiss::IndexBinaryIVF::add(idx_t n,const uint8_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807609"></a>

## faiss::IndexBinaryIVF::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 88 · prototype

```
void faiss::IndexBinaryIVF::add_with_ids(idx_t n,const uint8_t * x,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807610"></a>

## faiss::IndexBinaryIVF::add_core

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 96 · prototype

```
void faiss::IndexBinaryIVF::add_core(idx_t n,const uint8_t * x,const idx_t * xids,const idx_t * precomputed_idx)
```

Комментарий исходника

```
Implementation of vector addition where the vector assignments are
predefined.

@param precomputed_idx    quantization indices for the input vectors
(size n)
```

<a id="sym-1807611"></a>

## faiss::IndexBinaryIVF::search_preassigned

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 119 · prototype

```
void faiss::IndexBinaryIVF::search_preassigned(idx_t n,const uint8_t * x,idx_t k,const idx_t * assign,const int32_t * centroid_dis,int32_t * distances,idx_t * labels,bool store_pairs,const IVFSearchParameters * params=nullptr) const
```

Комментарий исходника

```
Search a set of vectors, that are pre-quantized by the IVF
 quantizer. Fill in the corresponding heaps with the query
 results. search() calls this.

@param n      nb of vectors to query
@param x      query vectors, size nx * d
@param assign coarse quantization indices, size nx * nprobe
@param centroid_dis
              distances to coarse centroids, size nx * nprobe
@param distance
              output distances, size n * k
@param labels output labels, size n * k
@param store_pairs store inv list index + inv list offset
                    instead in upper/lower 32 bit of result,
                    instead of ids (used for reranking).
@param params used to override the object's search parameters
```

<a id="sym-1807612"></a>

## faiss::IndexBinaryIVF::get_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 130 · prototype

```
BinaryInvertedListScanner * faiss::IndexBinaryIVF::get_InvertedListScanner(bool store_pairs=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807613"></a>

## faiss::IndexBinaryIVF::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 134 · prototype

```
void faiss::IndexBinaryIVF::search(idx_t n,const uint8_t * x,idx_t k,int32_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
assign the vectors, then call search_preassign
```

<a id="sym-1807614"></a>

## faiss::IndexBinaryIVF::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 142 · prototype

```
void faiss::IndexBinaryIVF::range_search(idx_t n,const uint8_t * x,int radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807615"></a>

## faiss::IndexBinaryIVF::range_search_preassigned

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 149 · prototype

```
void faiss::IndexBinaryIVF::range_search_preassigned(idx_t n,const uint8_t * x,int radius,const idx_t * assign,const int32_t * centroid_dis,RangeSearchResult * result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807616"></a>

## faiss::IndexBinaryIVF::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 157 · prototype

```
void faiss::IndexBinaryIVF::reconstruct(idx_t key,uint8_t * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807617"></a>

## faiss::IndexBinaryIVF::reconstruct_n

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 168 · prototype

```
void faiss::IndexBinaryIVF::reconstruct_n(idx_t i0,idx_t ni,uint8_t * recons) const
```

Комментарий исходника

```
Reconstruct a subset of the indexed vectors.

Overrides default implementation to bypass reconstruct() which requires
direct_map to be maintained.

@param i0     first vector to reconstruct
@param ni     nb of vectors to reconstruct
@param recons output array of reconstructed vectors, size ni * d / 8
```

<a id="sym-1807618"></a>

## faiss::IndexBinaryIVF::search_and_reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 179 · prototype

```
void faiss::IndexBinaryIVF::search_and_reconstruct(idx_t n,const uint8_t * x,idx_t k,int32_t * distances,idx_t * labels,uint8_t * recons,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Similar to search, but also reconstructs the stored vectors (or an
approximation in the case of lossy coding) for the search results.

Overrides default implementation to avoid having to maintain direct_map
and instead fetch the code offsets through the `store_pairs` flag in
search_preassigned().

@param recons      reconstructed vectors size (n, k, d / 8)
```

<a id="sym-1807619"></a>

## faiss::IndexBinaryIVF::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 195 · prototype

```
void faiss::IndexBinaryIVF::reconstruct_from_offset(idx_t list_no,idx_t offset,uint8_t * recons) const
```

Комментарий исходника

```
Reconstruct a vector given the location in terms of (inv list index +
inv list offset) instead of the id.

Useful for reconstructing when the direct_map is not maintained and
the inv list offset is computed by search_preassigned() with
`store_pairs` set.
```

<a id="sym-1807620"></a>

## faiss::IndexBinaryIVF::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 201 · prototype

```
size_t faiss::IndexBinaryIVF::remove_ids(const IDSelector & sel)
```

Комментарий исходника

```
Dataset manipulation functions
```

<a id="sym-1807621"></a>

## faiss::IndexBinaryIVF::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 203 · prototype

```
void faiss::IndexBinaryIVF::merge_from(IndexBinary & other,idx_t add_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807622"></a>

## faiss::IndexBinaryIVF::check_compatible_for_merge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 205 · prototype

```
void faiss::IndexBinaryIVF::check_compatible_for_merge(const IndexBinary & otherIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807623"></a>

## faiss::IndexBinaryIVF::get_list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 208 · function

```
size_t faiss::IndexBinaryIVF::get_list_size(size_t list_no) const
```

Возвращает результат invlists->list_size с аргументами list_no. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–210

```
209 Возвращает invlists->list_size(list_no)
```

<a id="sym-1807624"></a>

## faiss::IndexBinaryIVF::make_direct_map

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 217 · prototype

```
void faiss::IndexBinaryIVF::make_direct_map(bool new_maintain_direct_map=true)
```

Комментарий исходника

```
initialize a direct map

@param new_maintain_direct_map    if true, create a direct map,
                                  else clear it
```

<a id="sym-1807625"></a>

## faiss::IndexBinaryIVF::set_direct_map_type

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 219 · prototype

```
void faiss::IndexBinaryIVF::set_direct_map_type(DirectMap::Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807626"></a>

## faiss::IndexBinaryIVF::replace_invlists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 221 · prototype

```
void faiss::IndexBinaryIVF::replace_invlists(InvertedLists * il,bool own=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807627"></a>

## faiss::BinaryInvertedListScanner::set_query

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 226 · prototype

```
void faiss::BinaryInvertedListScanner::set_query(const uint8_t * query_vector)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807628"></a>

## faiss::BinaryInvertedListScanner::set_list

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 229 · prototype

```
void faiss::BinaryInvertedListScanner::set_list(idx_t list_no,uint8_t coarse_dis)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807629"></a>

## faiss::BinaryInvertedListScanner::distance_to_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 232 · prototype

```
uint32_t faiss::BinaryInvertedListScanner::distance_to_code(const uint8_t * code) const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807630"></a>

## faiss::BinaryInvertedListScanner::scan_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 244 · prototype

```
size_t faiss::BinaryInvertedListScanner::scan_codes(size_t n,const uint8_t * codes,const idx_t * ids,int32_t * distances,idx_t * labels,size_t k) const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807631"></a>

## faiss::BinaryInvertedListScanner::scan_codes_range

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 252 · prototype

```
void faiss::BinaryInvertedListScanner::scan_codes_range(size_t n,const uint8_t * codes,const idx_t * ids,int radius,RangeQueryResult & result) const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807632"></a>

## faiss::BinaryInvertedListScanner::~BinaryInvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexBinaryIVF.h, строка 259 · function

```
faiss::BinaryInvertedListScanner::~BinaryInvertedListScanner()
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-1807633"></a>

## faiss::IndexFastScan::init_fastscan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 68 · prototype

```
void faiss::IndexFastScan::init_fastscan(int d,size_t M,size_t nbits,MetricType metric,int bbs)
```

Комментарий исходника

```
Initialize the fast scan index

@param d         dimensionality of vectors
@param M         number of subquantizers
@param nbits     number of bits per subquantizer
@param metric    distance metric to use
@param bbs       block size for SIMD processing
```

<a id="sym-1807634"></a>

## faiss::IndexFastScan::IndexFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 75 · prototype

```
faiss::IndexFastScan::IndexFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807635"></a>

## faiss::IndexFastScan::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 77 · prototype

```
void faiss::IndexFastScan::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807636"></a>

## faiss::IndexFastScan::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 88 · prototype

```
void faiss::IndexFastScan::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Search for k nearest neighbors

@param n          number of query vectors
@param x          query vectors (n * d)
@param k          number of nearest neighbors to find
@param distances  output distances (n * k)
@param labels     output labels/indices (n * k)
@param params     optional search parameters
```

<a id="sym-1807637"></a>

## faiss::IndexFastScan::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 101 · prototype

```
void faiss::IndexFastScan::add(idx_t n,const float * x)
```

Комментарий исходника

```
Add vectors to the index

@param n  number of vectors to add
@param x  vectors to add (n * d)
```

<a id="sym-1807638"></a>

## faiss::IndexFastScan::compute_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 109 · prototype

```
void faiss::IndexFastScan::compute_codes(uint8_t * codes,idx_t n,const float * x) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807639"></a>

## faiss::IndexFastScan::compute_float_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 119 · prototype

```
void faiss::IndexFastScan::compute_float_LUT(float * lut,idx_t n,const float * x,const FastScanDistancePostProcessing & context) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807640"></a>

## faiss::IndexFastScan::make_knn_handler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 142 · prototype

```
SIMDResultHandlerToFloat * faiss::IndexFastScan::make_knn_handler(bool is_max,int impl,idx_t n,idx_t k,size_t ntotal,float * distances,idx_t * labels,const IDSelector * sel,const FastScanDistancePostProcessing & context) const
```

Комментарий исходника

```
Create a KNN handler for this index type

This method can be overridden by derived classes to provide
specialized handlers (e.g., RaBitQHeapHandler for RaBitQ indexes).
Base implementation creates standard handlers based on k and impl.

@param is_max       whether to use CMax comparator (true) or CMin (false)
@param impl         implementation number
@param n            number of queries
@param k            number of neighbors to find
@param ntotal       total number of vectors in database
@param distances    output distances array
@param labels       output labels array
@param sel          optional ID selector
@param context      processing context for distance post-processing
@return             pointer to created handler (never returns nullptr)
```

<a id="sym-1807641"></a>

## faiss::IndexFastScan::compute_quantized_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 154 · prototype

```
void faiss::IndexFastScan::compute_quantized_LUT(idx_t n,const float * x,uint8_t * lut,float * normalizers,const FastScanDistancePostProcessing & context) const
```

Комментарий исходника

```
called by search function
```

<a id="sym-1807642"></a>

## faiss::IndexFastScan::search_dispatch_implem

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 162 · prototype

```
void faiss::IndexFastScan::search_dispatch_implem(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const FastScanDistancePostProcessing & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807643"></a>

## faiss::IndexFastScan::search_implem_234

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 171 · prototype

```
void faiss::IndexFastScan::search_implem_234(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const FastScanDistancePostProcessing & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807644"></a>

## faiss::IndexFastScan::search_implem_12

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 180 · prototype

```
void faiss::IndexFastScan::search_implem_12(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,int impl,const FastScanDistancePostProcessing & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807645"></a>

## faiss::IndexFastScan::search_implem_14

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 190 · prototype

```
void faiss::IndexFastScan::search_implem_14(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,int impl,const FastScanDistancePostProcessing & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807646"></a>

## faiss::IndexFastScan::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 204 · prototype

```
void faiss::IndexFastScan::reconstruct(idx_t key,float * recons) const
```

Комментарий исходника

```
Reconstruct a vector from its code

@param key     index of vector to reconstruct
@param recons  output reconstructed vector
```

<a id="sym-1807647"></a>

## faiss::IndexFastScan::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 211 · prototype

```
size_t faiss::IndexFastScan::remove_ids(const IDSelector & sel)
```

Комментарий исходника

```
Remove vectors by ID selector

@param sel  selector defining which vectors to remove
@return     number of vectors removed
```

<a id="sym-1807648"></a>

## faiss::IndexFastScan::get_CodePacker

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 217 · prototype

```
CodePacker * faiss::IndexFastScan::get_CodePacker() const
```

Комментарий исходника

```
Get the code packer for this index

@return  pointer to the code packer
```

<a id="sym-1807649"></a>

## faiss::IndexFastScan::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 224 · prototype

```
void faiss::IndexFastScan::merge_from(Index & otherIndex,idx_t add_id=0)
```

Комментарий исходника

```
Merge another index into this one

@param otherIndex  index to merge from
@param add_id      ID offset to add to merged vectors
```

<a id="sym-1807650"></a>

## faiss::IndexFastScan::check_compatible_for_merge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 230 · prototype

```
void faiss::IndexFastScan::check_compatible_for_merge(const Index & otherIndex) const
```

Комментарий исходника

```
Check if another index is compatible for merging

@param otherIndex  index to check compatibility with
```

<a id="sym-1807651"></a>

## faiss::IndexFastScan::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 233 · function

```
size_t faiss::IndexFastScan::sa_code_size() const
```

AST · строки 233–235

```
234 Возвращает code_size
```

<a id="sym-1807652"></a>

## faiss::IndexFastScan::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 237 · function

```
void faiss::IndexFastScan::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Передаёт управление compute_codes с аргументами bytes, n, x. Сам вызов записан как отдельная инструкция.

AST · строки 237–239

```
238 Вызывает compute_codes(bytes, n, x)
```

<a id="sym-1807653"></a>

## faiss::FastScanStats::FastScanStats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 244 · function

```
faiss::FastScanStats::FastScanStats()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 244–246

```
245 Вызывает reset()
```

<a id="sym-1807654"></a>

## faiss::FastScanStats::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFastScan.h, строка 247 · function

```
void faiss::FastScanStats::reset()
```

AST · строки 247–249

```
248 Вызывает memset(this, 0, sizeof(*this))
```

<a id="sym-1807655"></a>

## faiss::IndexFlat::IndexFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 22 · prototype

```
faiss::IndexFlat::IndexFlat(idx_t d,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807656"></a>

## faiss::IndexFlat::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 26 · prototype

```
void faiss::IndexFlat::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807657"></a>

## faiss::IndexFlat::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 34 · prototype

```
void faiss::IndexFlat::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807658"></a>

## faiss::IndexFlat::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 41 · prototype

```
void faiss::IndexFlat::reconstruct(idx_t key,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807659"></a>

## faiss::IndexFlat::compute_distance_subset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 51 · prototype

```
void faiss::IndexFlat::compute_distance_subset(idx_t n,const float * x,idx_t k,float * distances,const idx_t * labels) const
```

Комментарий исходника

```
compute distance with a subset of vectors

@param x       query vectors, size n * d
@param labels  indices of the vectors that should be compared
               for each query vector, size n * k
@param distances
               corresponding output distances, size n * k
```

<a id="sym-1807660"></a>

## faiss::IndexFlat::get_xb

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 59 · function

```
float * faiss::IndexFlat::get_xb()
```

AST · строки 59–61

```
60 Возвращает (float*)codes.data()
```

<a id="sym-1807661"></a>

## faiss::IndexFlat::get_xb

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 62 · function

```
const float * faiss::IndexFlat::get_xb() const
```

AST · строки 62–64

```
63 Возвращает (const float*)codes.data()
```

<a id="sym-1807662"></a>

## faiss::IndexFlat::IndexFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 66 · function

```
faiss::IndexFlat::IndexFlat()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1807663"></a>

## faiss::IndexFlat::get_FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 68 · prototype

```
FlatCodesDistanceComputer * faiss::IndexFlat::get_FlatCodesDistanceComputer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807664"></a>

## faiss::IndexFlat::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 71 · prototype

```
void faiss::IndexFlat::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Комментарий исходника

```
The standalone codec interface (just memcopies in this case)
```

<a id="sym-1807665"></a>

## faiss::IndexFlat::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 73 · prototype

```
void faiss::IndexFlat::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807666"></a>

## faiss::IndexFlatIP::IndexFlatIP

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 77 · function

```
faiss::IndexFlatIP::IndexFlatIP(idx_t d)
```

AST · строки 77–77

```
77 Инициализирует — : IndexFlat(d, METRIC_INNER_PRODUCT)
77 Пустое тело функции.
```

<a id="sym-1807667"></a>

## faiss::IndexFlatIP::IndexFlatIP

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 78 · function

```
faiss::IndexFlatIP::IndexFlatIP()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1807668"></a>

## faiss::IndexFlatL2::IndexFlatL2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 91 · function

```
faiss::IndexFlatL2::IndexFlatL2(idx_t d)
```

AST · строки 91–91

```
91 Инициализирует — : IndexFlat(d, METRIC_L2)
91 Пустое тело функции.
```

<a id="sym-1807669"></a>

## faiss::IndexFlatL2::IndexFlatL2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 92 · function

```
faiss::IndexFlatL2::IndexFlatL2()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1807670"></a>

## faiss::IndexFlatL2::get_FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 95 · prototype

```
FlatCodesDistanceComputer * faiss::IndexFlatL2::get_FlatCodesDistanceComputer() const
```

Комментарий исходника

```
override for l2 norms cache.
```

<a id="sym-1807671"></a>

## faiss::IndexFlatL2::sync_l2norms

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 98 · prototype

```
void faiss::IndexFlatL2::sync_l2norms()
```

Комментарий исходника

```
compute L2 norms
```

<a id="sym-1807672"></a>

## faiss::IndexFlatL2::clear_l2norms

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 100 · prototype

```
void faiss::IndexFlatL2::clear_l2norms()
```

Комментарий исходника

```
clear L2 norms
```

<a id="sym-1807673"></a>

## faiss::IndexFlatPanorama::IndexFlatPanorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 115 · function

```
faiss::IndexFlatPanorama::IndexFlatPanorama(idx_t d,MetricType metric,size_t n_levels,size_t batch_size)
```

AST · строки 115–125

```
120 Инициализирует — : IndexFlat(d, metric), batch_size(batch_size), n_levels(n_levels), pano(code_size, n_levels, batch_size)
124 Вызывает FAISS_THROW_IF_NOT(metric == METRIC_L2)
```

<a id="sym-1807674"></a>

## faiss::IndexFlatPanorama::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 127 · prototype

```
void faiss::IndexFlatPanorama::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807675"></a>

## faiss::IndexFlatPanorama::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 129 · prototype

```
void faiss::IndexFlatPanorama::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807676"></a>

## faiss::IndexFlatPanorama::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 137 · prototype

```
void faiss::IndexFlatPanorama::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807677"></a>

## faiss::IndexFlatPanorama::search_subset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 144 · prototype

```
void faiss::IndexFlatPanorama::search_subset(idx_t n,const float * x,idx_t k_base,const idx_t * base_labels,idx_t k,float * distances,idx_t * labels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807678"></a>

## faiss::IndexFlatPanorama::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 153 · prototype

```
void faiss::IndexFlatPanorama::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807679"></a>

## faiss::IndexFlatPanorama::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 155 · prototype

```
void faiss::IndexFlatPanorama::reconstruct(idx_t key,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807680"></a>

## faiss::IndexFlatPanorama::reconstruct_n

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 157 · prototype

```
void faiss::IndexFlatPanorama::reconstruct_n(idx_t i,idx_t n,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807681"></a>

## faiss::IndexFlatPanorama::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 159 · prototype

```
size_t faiss::IndexFlatPanorama::remove_ids(const IDSelector & sel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807682"></a>

## faiss::IndexFlatPanorama::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 161 · prototype

```
void faiss::IndexFlatPanorama::merge_from(Index & otherIndex,idx_t add_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807683"></a>

## faiss::IndexFlatPanorama::add_sa_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 163 · prototype

```
void faiss::IndexFlatPanorama::add_sa_codes(idx_t n,const uint8_t * codes_in,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807684"></a>

## faiss::IndexFlatPanorama::permute_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 166 · prototype

```
void faiss::IndexFlatPanorama::permute_entries(const idx_t * perm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807685"></a>

## faiss::IndexFlatL2Panorama::IndexFlatL2Panorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 175 · function

```
faiss::IndexFlatL2Panorama::IndexFlatL2Panorama(idx_t d,size_t n_levels,size_t batch_size=512)
```

AST · строки 175–179

```
179 Инициализирует — : IndexFlatPanorama(d, METRIC_L2, n_levels, batch_size)
179 Пустое тело функции.
```

<a id="sym-1807686"></a>

## faiss::IndexFlat1D::IndexFlat1D

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 188 · prototype

```
faiss::IndexFlat1D::IndexFlat1D(bool continuous_update=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807687"></a>

## faiss::IndexFlat1D::update_permutation

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 192 · prototype

```
void faiss::IndexFlat1D::update_permutation()
```

Комментарий исходника

```
if not continuous_update, call this between the last add and
the first search
```

<a id="sym-1807688"></a>

## faiss::IndexFlat1D::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 194 · prototype

```
void faiss::IndexFlat1D::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807689"></a>

## faiss::IndexFlat1D::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 196 · prototype

```
void faiss::IndexFlat1D::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807690"></a>

## faiss::IndexFlat1D::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlat.h, строка 199 · prototype

```
void faiss::IndexFlat1D::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Warn: the distances returned are L1 not L2
```

<a id="sym-1807691"></a>

## faiss::IndexFlatCodes::IndexFlatCodes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 28 · prototype

```
faiss::IndexFlatCodes::IndexFlatCodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807692"></a>

## faiss::IndexFlatCodes::IndexFlatCodes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 30 · prototype

```
faiss::IndexFlatCodes::IndexFlatCodes(size_t code_size,idx_t d,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807693"></a>

## faiss::IndexFlatCodes::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 33 · prototype

```
void faiss::IndexFlatCodes::add(idx_t n,const float * x)
```

Комментарий исходника

```
default add uses sa_encode
```

<a id="sym-1807694"></a>

## faiss::IndexFlatCodes::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 35 · prototype

```
void faiss::IndexFlatCodes::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807695"></a>

## faiss::IndexFlatCodes::reconstruct_n

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 37 · prototype

```
void faiss::IndexFlatCodes::reconstruct_n(idx_t i0,idx_t ni,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807696"></a>

## faiss::IndexFlatCodes::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 39 · prototype

```
void faiss::IndexFlatCodes::reconstruct(idx_t key,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807697"></a>

## faiss::IndexFlatCodes::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 41 · prototype

```
size_t faiss::IndexFlatCodes::sa_code_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807698"></a>

## faiss::IndexFlatCodes::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 46 · prototype

```
size_t faiss::IndexFlatCodes::remove_ids(const IDSelector & sel)
```

Комментарий исходника

```
remove some ids. NB that because of the structure of the
index, the semantics of this operation are
different from the usual ones: the new ids are shifted
```

<a id="sym-1807699"></a>

## faiss::IndexFlatCodes::get_FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 52 · prototype

```
FlatCodesDistanceComputer * faiss::IndexFlatCodes::get_FlatCodesDistanceComputer() const
```

Комментарий исходника

```
a FlatCodesDistanceComputer offers a distance_to_code method

The default implementation explicitly decodes the vector with sa_decode.
```

<a id="sym-1807700"></a>

## faiss::IndexFlatCodes::get_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 54 · function

```
DistanceComputer * faiss::IndexFlatCodes::get_distance_computer() const
```

Возвращает результат get_FlatCodesDistanceComputer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает get_FlatCodesDistanceComputer()
```

<a id="sym-1807701"></a>

## faiss::IndexFlatCodes::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 59 · prototype

```
void faiss::IndexFlatCodes::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Search implemented by decoding
```

<a id="sym-1807702"></a>

## faiss::IndexFlatCodes::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 67 · prototype

```
void faiss::IndexFlatCodes::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807703"></a>

## faiss::IndexFlatCodes::get_CodePacker

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 75 · prototype

```
CodePacker * faiss::IndexFlatCodes::get_CodePacker() const
```

Комментарий исходника

```
returns a new instance of a CodePacker
```

<a id="sym-1807704"></a>

## faiss::IndexFlatCodes::check_compatible_for_merge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 77 · prototype

```
void faiss::IndexFlatCodes::check_compatible_for_merge(const Index & otherIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807705"></a>

## faiss::IndexFlatCodes::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 79 · prototype

```
void faiss::IndexFlatCodes::merge_from(Index & otherIndex,idx_t add_id=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807706"></a>

## faiss::IndexFlatCodes::add_sa_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 81 · prototype

```
void faiss::IndexFlatCodes::add_sa_codes(idx_t n,const uint8_t * x,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807707"></a>

## faiss::IndexFlatCodes::permute_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexFlatCodes.h, строка 85 · prototype

```
void faiss::IndexFlatCodes::permute_entries(const idx_t * perm)
```

Комментарий исходника

```
permute_entries. perm of size ntotal maps new to old positions
```

<a id="sym-1807708"></a>

## faiss::IndexHNSW::IndexHNSW

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 50 · prototype

```
faiss::IndexHNSW::IndexHNSW(int d=0,int M=32,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807709"></a>

## faiss::IndexHNSW::IndexHNSW

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 51 · prototype

```
faiss::IndexHNSW::IndexHNSW(Index * storage,int M=32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807710"></a>

## faiss::IndexHNSW::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 55 · prototype

```
void faiss::IndexHNSW::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807711"></a>

## faiss::IndexHNSW::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 58 · prototype

```
void faiss::IndexHNSW::train(idx_t n,const float * x)
```

Комментарий исходника

```
Trains the storage if needed
```

<a id="sym-1807712"></a>

## faiss::IndexHNSW::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 61 · prototype

```
void faiss::IndexHNSW::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
entry point for search
```

<a id="sym-1807713"></a>

## faiss::IndexHNSW::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 69 · prototype

```
void faiss::IndexHNSW::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807714"></a>

## faiss::IndexHNSW::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 76 · prototype

```
void faiss::IndexHNSW::reconstruct(idx_t key,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807715"></a>

## faiss::IndexHNSW::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 78 · prototype

```
void faiss::IndexHNSW::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807716"></a>

## faiss::IndexHNSW::shrink_level_0_neighbors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 80 · prototype

```
void faiss::IndexHNSW::shrink_level_0_neighbors(int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807717"></a>

## faiss::IndexHNSW::search_level_0

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 88 · prototype

```
void faiss::IndexHNSW::search_level_0(idx_t n,const float * x,idx_t k,const storage_idx_t * nearest,const float * nearest_d,float * distances,idx_t * labels,int nprobe=1,int search_type=1,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Perform search only on level 0, given the starting points for
each vertex.

@param search_type 1:perform one search per nprobe, 2: enqueue
                   all entry points
```

<a id="sym-1807718"></a>

## faiss::IndexHNSW::init_level_0_from_knngraph

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 101 · prototype

```
void faiss::IndexHNSW::init_level_0_from_knngraph(int k,const float * D,const idx_t * I)
```

Комментарий исходника

```
alternative graph building
```

<a id="sym-1807719"></a>

## faiss::IndexHNSW::init_level_0_from_entry_points

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 104 · prototype

```
void faiss::IndexHNSW::init_level_0_from_entry_points(int npt,const storage_idx_t * points,const storage_idx_t * nearests)
```

Комментарий исходника

```
alternative graph building
```

<a id="sym-1807720"></a>

## faiss::IndexHNSW::reorder_links

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 110 · prototype

```
void faiss::IndexHNSW::reorder_links()
```

Комментарий исходника

```
reorder links from nearest to farthest
```

<a id="sym-1807721"></a>

## faiss::IndexHNSW::link_singletons

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 112 · prototype

```
void faiss::IndexHNSW::link_singletons()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807722"></a>

## faiss::IndexHNSW::permute_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 114 · prototype

```
void faiss::IndexHNSW::permute_entries(const idx_t * perm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807723"></a>

## faiss::IndexHNSW::get_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 116 · prototype

```
DistanceComputer * faiss::IndexHNSW::get_distance_computer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807724"></a>

## faiss::IndexHNSWFlat::IndexHNSWFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 124 · prototype

```
faiss::IndexHNSWFlat::IndexHNSWFlat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807725"></a>

## faiss::IndexHNSWFlat::IndexHNSWFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 125 · prototype

```
faiss::IndexHNSWFlat::IndexHNSWFlat(int d,int M,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807726"></a>

## faiss::IndexHNSWFlatPanorama::IndexHNSWFlatPanorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 154 · prototype

```
faiss::IndexHNSWFlatPanorama::IndexHNSWFlatPanorama()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807727"></a>

## faiss::IndexHNSWFlatPanorama::IndexHNSWFlatPanorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 155 · prototype

```
faiss::IndexHNSWFlatPanorama::IndexHNSWFlatPanorama(int d,int M,int num_panorama_levels,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807728"></a>

## faiss::IndexHNSWFlatPanorama::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 161 · prototype

```
void faiss::IndexHNSWFlatPanorama::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807729"></a>

## faiss::IndexHNSWFlatPanorama::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 162 · prototype

```
void faiss::IndexHNSWFlatPanorama::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807730"></a>

## faiss::IndexHNSWFlatPanorama::permute_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 163 · prototype

```
void faiss::IndexHNSWFlatPanorama::permute_entries(const idx_t * perm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807731"></a>

## faiss::IndexHNSWFlatPanorama::get_cum_sum

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 166 · function

```
const float * faiss::IndexHNSWFlatPanorama::get_cum_sum(idx_t i) const
```

AST · строки 166–168

```
167 Возвращает cum_sums.data() + i * (num_panorama_levels + 1)
```

<a id="sym-1807732"></a>

## faiss::IndexHNSWFlatPanorama::compute_cum_sums

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 172 · prototype

```
void faiss::IndexHNSWFlatPanorama::compute_cum_sums(const float * x,float * dst_cum_sums,int d,int num_panorama_levels,int panorama_level_width)
```

Комментарий исходника

```
Compute cumulative sums for a vector (used both for database points and
queries).
```

<a id="sym-1807733"></a>

## faiss::IndexHNSWPQ::IndexHNSWPQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 188 · prototype

```
faiss::IndexHNSWPQ::IndexHNSWPQ()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807734"></a>

## faiss::IndexHNSWPQ::IndexHNSWPQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 189 · prototype

```
faiss::IndexHNSWPQ::IndexHNSWPQ(int d,int pq_m,int M,int pq_nbits=8,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807735"></a>

## faiss::IndexHNSWPQ::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 195 · prototype

```
void faiss::IndexHNSWPQ::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807736"></a>

## faiss::IndexHNSWSQ::IndexHNSWSQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 202 · prototype

```
faiss::IndexHNSWSQ::IndexHNSWSQ()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807737"></a>

## faiss::IndexHNSWSQ::IndexHNSWSQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 203 · prototype

```
faiss::IndexHNSWSQ::IndexHNSWSQ(int d,ScalarQuantizer::QuantizerType qtype,int M,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807738"></a>

## faiss::IndexHNSW2Level::IndexHNSW2Level

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 213 · prototype

```
faiss::IndexHNSW2Level::IndexHNSW2Level()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807739"></a>

## faiss::IndexHNSW2Level::IndexHNSW2Level

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 214 · prototype

```
faiss::IndexHNSW2Level::IndexHNSW2Level(Index * quantizer,size_t nlist,int m_pq,int M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807740"></a>

## faiss::IndexHNSW2Level::flip_to_ivf

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 216 · prototype

```
void faiss::IndexHNSW2Level::flip_to_ivf()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807741"></a>

## faiss::IndexHNSW2Level::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 219 · prototype

```
void faiss::IndexHNSW2Level::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
entry point for search
```

<a id="sym-1807742"></a>

## faiss::IndexHNSWCagra::IndexHNSWCagra

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 229 · prototype

```
faiss::IndexHNSWCagra::IndexHNSWCagra()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807743"></a>

## faiss::IndexHNSWCagra::IndexHNSWCagra

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 230 · prototype

```
faiss::IndexHNSWCagra::IndexHNSWCagra(int d,int M,MetricType metric=METRIC_L2,NumericType numeric_type=NumericType::Float32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807744"></a>

## faiss::IndexHNSWCagra::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 249 · prototype

```
void faiss::IndexHNSWCagra::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807745"></a>

## faiss::IndexHNSWCagra::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 252 · prototype

```
void faiss::IndexHNSWCagra::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
entry point for search
```

<a id="sym-1807746"></a>

## faiss::IndexHNSWCagra::get_numeric_type

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 260 · prototype

```
faiss::NumericType faiss::IndexHNSWCagra::get_numeric_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807747"></a>

## faiss::IndexHNSWCagra::set_numeric_type

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexHNSW.h, строка 261 · prototype

```
void faiss::IndexHNSWCagra::set_numeric_type(faiss::NumericType numeric_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807748"></a>

## faiss::IndexIDMapTemplate::IndexIDMapTemplate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 29 · prototype

```
faiss::IndexIDMapTemplate::IndexIDMapTemplate(IndexT * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807749"></a>

## faiss::IndexIDMapTemplate::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 32 · prototype

```
void faiss::IndexIDMapTemplate::add_with_ids(idx_t n,const component_t * x,const idx_t * xids)
```

Комментарий исходника

```
@param xids if non-null, ids to store for the vectors (size n)
```

<a id="sym-1807750"></a>

## faiss::IndexIDMapTemplate::add_with_ids_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 34 · prototype

```
void faiss::IndexIDMapTemplate::add_with_ids_ex(idx_t n,const void * x,NumericType numeric_type,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807751"></a>

## faiss::IndexIDMapTemplate::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 41 · prototype

```
void faiss::IndexIDMapTemplate::add(idx_t n,const component_t * x)
```

Комментарий исходника

```
this will fail. Use add_with_ids
```

<a id="sym-1807752"></a>

## faiss::IndexIDMapTemplate::add_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 42 · prototype

```
void faiss::IndexIDMapTemplate::add_ex(idx_t n,const void * x,NumericType numeric_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807753"></a>

## faiss::IndexIDMapTemplate::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 44 · prototype

```
void faiss::IndexIDMapTemplate::search(idx_t n,const component_t * x,idx_t k,distance_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807754"></a>

## faiss::IndexIDMapTemplate::search_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 51 · prototype

```
void faiss::IndexIDMapTemplate::search_ex(idx_t n,const void * x,NumericType numeric_type,idx_t k,distance_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807755"></a>

## faiss::IndexIDMapTemplate::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 60 · prototype

```
void faiss::IndexIDMapTemplate::train(idx_t n,const component_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807756"></a>

## faiss::IndexIDMapTemplate::train_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 61 · prototype

```
void faiss::IndexIDMapTemplate::train_ex(idx_t n,const void * x,NumericType numeric_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807757"></a>

## faiss::IndexIDMapTemplate::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 63 · prototype

```
void faiss::IndexIDMapTemplate::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807758"></a>

## faiss::IndexIDMapTemplate::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 66 · prototype

```
size_t faiss::IndexIDMapTemplate::remove_ids(const IDSelector & sel)
```

Комментарий исходника

```
remove ids adapted to IndexFlat
```

<a id="sym-1807759"></a>

## faiss::IndexIDMapTemplate::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 68 · prototype

```
void faiss::IndexIDMapTemplate::range_search(idx_t n,const component_t * x,distance_t radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807760"></a>

## faiss::IndexIDMapTemplate::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 75 · prototype

```
void faiss::IndexIDMapTemplate::merge_from(IndexT & otherIndex,idx_t add_id=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807761"></a>

## faiss::IndexIDMapTemplate::check_compatible_for_merge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 76 · prototype

```
void faiss::IndexIDMapTemplate::check_compatible_for_merge(const IndexT & otherIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807762"></a>

## faiss::IndexIDMapTemplate::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 78 · prototype

```
size_t faiss::IndexIDMapTemplate::sa_code_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807763"></a>

## faiss::IndexIDMapTemplate::add_sa_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 79 · prototype

```
void faiss::IndexIDMapTemplate::add_sa_codes(idx_t n,const uint8_t * x,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807764"></a>

## faiss::IndexIDMapTemplate::IndexIDMapTemplate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 82 · function

```
faiss::IndexIDMapTemplate::IndexIDMapTemplate()
```

AST · строки 82–85

```
83 Записывает в own_fields значение false
84 Записывает в index значение nullptr
```

<a id="sym-1807765"></a>

## faiss::IndexIDMap2Template::IndexIDMap2Template

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 100 · prototype

```
faiss::IndexIDMap2Template::IndexIDMap2Template(IndexT * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807766"></a>

## faiss::IndexIDMap2Template::construct_rev_map

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 103 · prototype

```
void faiss::IndexIDMap2Template::construct_rev_map()
```

Комментарий исходника

```
make the rev_map from scratch
```

<a id="sym-1807767"></a>

## faiss::IndexIDMap2Template::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 105 · prototype

```
void faiss::IndexIDMap2Template::add_with_ids(idx_t n,const component_t * x,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807768"></a>

## faiss::IndexIDMap2Template::add_with_ids_ex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 107 · prototype

```
void faiss::IndexIDMap2Template::add_with_ids_ex(idx_t n,const void * x,NumericType numeric_type,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807769"></a>

## faiss::IndexIDMap2Template::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 113 · prototype

```
size_t faiss::IndexIDMap2Template::remove_ids(const IDSelector & sel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807770"></a>

## faiss::IndexIDMap2Template::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 115 · prototype

```
void faiss::IndexIDMap2Template::reconstruct(idx_t key,component_t * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807771"></a>

## faiss::IndexIDMap2Template::check_consistency

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 118 · prototype

```
void faiss::IndexIDMap2Template::check_consistency() const
```

Комментарий исходника

```
check that the rev_map and the id_map are in sync
```

<a id="sym-1807772"></a>

## faiss::IndexIDMap2Template::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 120 · prototype

```
void faiss::IndexIDMap2Template::merge_from(IndexT & otherIndex,idx_t add_id=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807773"></a>

## faiss::IndexIDMap2Template::~IndexIDMap2Template

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 122 · function

```
faiss::IndexIDMap2Template::~IndexIDMap2Template()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1807774"></a>

## faiss::IndexIDMap2Template::IndexIDMap2Template

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 123 · function

```
faiss::IndexIDMap2Template::IndexIDMap2Template()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1807775"></a>

## faiss::IDSelectorTranslated::IDSelectorTranslated

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 134 · function

```
faiss::IDSelectorTranslated::IDSelectorTranslated(const std::vector<int64_t> & id_map,const IDSelector * sel)
```

AST · строки 134–137

```
137 Инициализирует — : id_map(id_map), sel(sel)
137 Пустое тело функции.
```

<a id="sym-1807776"></a>

## faiss::IDSelectorTranslated::IDSelectorTranslated

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 139 · function

```
faiss::IDSelectorTranslated::IDSelectorTranslated(IndexBinaryIDMap & index_idmap,const IDSelector * sel)
```

AST · строки 139–140

```
140 Инициализирует — : id_map(index_idmap.id_map), sel(sel)
140 Пустое тело функции.
```

<a id="sym-1807777"></a>

## faiss::IDSelectorTranslated::IDSelectorTranslated

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 142 · function

```
faiss::IDSelectorTranslated::IDSelectorTranslated(IndexIDMap & index_idmap,const IDSelector * sel)
```

AST · строки 142–143

```
143 Инициализирует — : id_map(index_idmap.id_map), sel(sel)
143 Пустое тело функции.
```

<a id="sym-1807778"></a>

## faiss::IDSelectorTranslated::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIDMap.h, строка 145 · function

```
bool faiss::IDSelectorTranslated::is_member(idx_t id) const
```

Возвращает результат sel->is_member с аргументами id_map[id]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–147

```
146 Возвращает sel->is_member(id_map[id])
```

<a id="sym-1807779"></a>

## faiss::Level1Quantizer::train_q1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 53 · prototype

```
void faiss::Level1Quantizer::train_q1(size_t n,const float * x,bool verbose,MetricType metric_type)
```

Комментарий исходника

```
Trains the quantizer and calls train_residual to train sub-quantizers
```

<a id="sym-1807780"></a>

## faiss::Level1Quantizer::coarse_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 60 · prototype

```
size_t faiss::Level1Quantizer::coarse_code_size() const
```

Комментарий исходника

```
compute the number of bytes required to store list ids
```

<a id="sym-1807781"></a>

## faiss::Level1Quantizer::encode_listno

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 61 · prototype

```
void faiss::Level1Quantizer::encode_listno(idx_t list_no,uint8_t * code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807782"></a>

## faiss::Level1Quantizer::decode_listno

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 62 · prototype

```
idx_t faiss::Level1Quantizer::decode_listno(const uint8_t * code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807783"></a>

## faiss::Level1Quantizer::Level1Quantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 64 · prototype

```
faiss::Level1Quantizer::Level1Quantizer(Index * quantizer,size_t nlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807784"></a>

## faiss::Level1Quantizer::Level1Quantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 66 · prototype

```
faiss::Level1Quantizer::Level1Quantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807785"></a>

## faiss::Level1Quantizer::~Level1Quantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 68 · prototype

```
faiss::Level1Quantizer::~Level1Quantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807786"></a>

## faiss::SearchParametersIVF::~SearchParametersIVF

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 78 · function

```
faiss::SearchParametersIVF::~SearchParametersIVF()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1807787"></a>

## faiss::IndexIVFInterface::IndexIVFInterface

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 92 · function

```
faiss::IndexIVFInterface::IndexIVFInterface(Index * quantizer=nullptr,size_t nlist=0)
```

AST · строки 92–93

```
93 Инициализирует — : Level1Quantizer(quantizer, nlist)
93 Пустое тело функции.
```

<a id="sym-1807788"></a>

## faiss::IndexIVFInterface::search_preassigned

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 114 · prototype

```
void faiss::IndexIVFInterface::search_preassigned(idx_t n,const float * x,idx_t k,const idx_t * assign,const float * centroid_dis,float * distances,idx_t * labels,bool store_pairs,const IVFSearchParameters * params=nullptr,IndexIVFStats * stats=nullptr) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807789"></a>

## faiss::IndexIVFInterface::range_search_preassigned

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 142 · prototype

```
void faiss::IndexIVFInterface::range_search_preassigned(idx_t nx,const float * x,float radius,const idx_t * keys,const float * coarse_dis,RangeSearchResult * result,bool store_pairs=false,const IVFSearchParameters * params=nullptr,IndexIVFStats * stats=nullptr) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807790"></a>

## faiss::IndexIVFInterface::~IndexIVFInterface

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 153 · function

```
faiss::IndexIVFInterface::~IndexIVFInterface()
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1807791"></a>

## faiss::IndexIVF::IndexIVF

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 208 · prototype

```
faiss::IndexIVF::IndexIVF(Index * quantizer,size_t d,size_t nlist,size_t code_size,MetricType metric=METRIC_L2,bool own_invlists=true)
```

Комментарий исходника

```
The Inverted file takes a quantizer (an Index) on input,
which implements the function mapping a vector to a list
identifier.
```

<a id="sym-1807792"></a>

## faiss::IndexIVF::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 216 · prototype

```
void faiss::IndexIVF::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807793"></a>

## faiss::IndexIVF::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 219 · prototype

```
void faiss::IndexIVF::train(idx_t n,const float * x)
```

Комментарий исходника

```
Trains the quantizer and calls train_encoder to train sub-quantizers
```

<a id="sym-1807794"></a>

## faiss::IndexIVF::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 222 · prototype

```
void faiss::IndexIVF::add(idx_t n,const float * x)
```

Комментарий исходника

```
Calls add_with_ids with NULL ids
```

<a id="sym-1807795"></a>

## faiss::IndexIVF::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 225 · prototype

```
void faiss::IndexIVF::add_with_ids(idx_t n,const float * x,const idx_t * xids)
```

Комментарий исходника

```
default implementation that calls encode_vectors
```

<a id="sym-1807796"></a>

## faiss::IndexIVF::add_core

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 234 · prototype

```
void faiss::IndexIVF::add_core(idx_t n,const float * x,const idx_t * xids,const idx_t * precomputed_idx,void * inverted_list_context=nullptr)
```

Комментарий исходника

```
Implementation of vector addition where the vector assignments are
predefined. The default implementation hands over the code extraction to
encode_vectors.

@param precomputed_idx    quantization indices for the input vectors
(size n)
```

<a id="sym-1807797"></a>

## faiss::IndexIVF::encode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 250 · prototype

```
void faiss::IndexIVF::encode_vectors(idx_t n,const float * x,const idx_t * list_nos,uint8_t * codes,bool include_listno=false) const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807798"></a>

## faiss::IndexIVF::decode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 265 · prototype

```
void faiss::IndexIVF::decode_vectors(idx_t n,const uint8_t * codes,const idx_t * list_nos,float * x) const
```

Комментарий исходника

```
Decodes a set of vectors as they would appear in a given set of inverted
lists (inverse of encode_vectors)

@param codes      input codes, size n * code_size
@param x          output decoded vectors
@param list_nos   input listnos, size n
```

<a id="sym-1807799"></a>

## faiss::IndexIVF::add_sa_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 276 · prototype

```
void faiss::IndexIVF::add_sa_codes(idx_t n,const uint8_t * codes,const idx_t * xids)
```

Комментарий исходника

```
Add vectors that are computed with the standalone codec

@param codes  codes to add size n * sa_code_size()
@param xids   corresponding ids, size n
```

<a id="sym-1807800"></a>

## faiss::IndexIVF::train_encoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 283 · prototype

```
void faiss::IndexIVF::train_encoder(idx_t n,const float * x,const idx_t * assign)
```

Комментарий исходника

```
Train the encoder for the vectors.

If by_residual then it is called with residuals and corresponding assign
array, otherwise x is the raw training vectors and assign=nullptr
```

<a id="sym-1807801"></a>

## faiss::IndexIVF::train_encoder_num_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 287 · prototype

```
idx_t faiss::IndexIVF::train_encoder_num_vectors() const
```

Комментарий исходника

```
can be redefined by subclasses to indicate how many training vectors
they need
```

<a id="sym-1807802"></a>

## faiss::IndexIVF::search_preassigned

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 289 · prototype

```
void faiss::IndexIVF::search_preassigned(idx_t n,const float * x,idx_t k,const idx_t * assign,const float * centroid_dis,float * distances,idx_t * labels,bool store_pairs,const IVFSearchParameters * params=nullptr,IndexIVFStats * stats=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807803"></a>

## faiss::IndexIVF::range_search_preassigned

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 301 · prototype

```
void faiss::IndexIVF::range_search_preassigned(idx_t nx,const float * x,float radius,const idx_t * keys,const float * coarse_dis,RangeSearchResult * result,bool store_pairs=false,const IVFSearchParameters * params=nullptr,IndexIVFStats * stats=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807804"></a>

## faiss::IndexIVF::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 313 · prototype

```
void faiss::IndexIVF::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
assign the vectors, then call search_preassign
```

<a id="sym-1807805"></a>

## faiss::IndexIVF::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 321 · prototype

```
void faiss::IndexIVF::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807806"></a>

## faiss::IndexIVF::get_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 334 · prototype

```
InvertedListScanner * faiss::IndexIVF::get_InvertedListScanner(bool store_pairs=false,const IDSelector * sel=nullptr,const IVFSearchParameters * params=nullptr) const
```

Комментарий исходника

```
Get a scanner for this index (store_pairs means ignore labels)

The default search implementation uses this to compute the distances.
Use sel instead of params->sel, because sel is initialized with
params->sel, but may get overridden by IndexIVF's internal logic.
```

<a id="sym-1807807"></a>

## faiss::IndexIVF::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 341 · prototype

```
void faiss::IndexIVF::reconstruct(idx_t key,float * recons) const
```

Комментарий исходника

```
reconstruct a vector. Works only if maintain_direct_map is set to 1 or 2
```

<a id="sym-1807808"></a>

## faiss::IndexIVF::update_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 351 · prototype

```
void faiss::IndexIVF::update_vectors(int nv,const idx_t * idx,const float * v)
```

Комментарий исходника

```
Update a subset of vectors.

The index must have a direct_map

@param nv     nb of vectors to update
@param idx    vector indices to update, size nv
@param v      vectors of new values, size nv*d
```

<a id="sym-1807809"></a>

## faiss::IndexIVF::reconstruct_n

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 362 · prototype

```
void faiss::IndexIVF::reconstruct_n(idx_t i0,idx_t ni,float * recons) const
```

Комментарий исходника

```
Reconstruct a subset of the indexed vectors.

Overrides default implementation to bypass reconstruct() which requires
direct_map to be maintained.

@param i0     first vector to reconstruct
@param ni     nb of vectors to reconstruct
@param recons output array of reconstructed vectors, size ni * d
```

<a id="sym-1807810"></a>

## faiss::IndexIVF::search_and_reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 373 · prototype

```
void faiss::IndexIVF::search_and_reconstruct(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,float * recons,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Similar to search, but also reconstructs the stored vectors (or an
approximation in the case of lossy coding) for the search results.

Overrides default implementation to avoid having to maintain direct_map
and instead fetch the code offsets through the `store_pairs` flag in
search_preassigned().

@param recons      reconstructed vectors size (n, k, d)
```

<a id="sym-1807811"></a>

## faiss::IndexIVF::search_and_return_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 390 · prototype

```
void faiss::IndexIVF::search_and_return_codes(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,uint8_t * recons,bool include_listno=false,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Similar to search, but also returns the codes corresponding to the
stored vectors for the search results.

@param codes      codes (n, k, code_size)
@param include_listno
                  include the list ids in the code (in this case add
                  ceil(log8(nlist)) to the code size)
```

<a id="sym-1807812"></a>

## faiss::IndexIVF::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 407 · prototype

```
void faiss::IndexIVF::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Комментарий исходника

```
Reconstruct a vector given the location in terms of (inv list index +
inv list offset) instead of the id.

Useful for reconstructing when the direct_map is not maintained and
the inv list offset is computed by search_preassigned() with
`store_pairs` set.
```

<a id="sym-1807813"></a>

## faiss::IndexIVF::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 414 · prototype

```
size_t faiss::IndexIVF::remove_ids(const IDSelector & sel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807814"></a>

## faiss::IndexIVF::check_compatible_for_merge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 416 · prototype

```
void faiss::IndexIVF::check_compatible_for_merge(const Index & otherIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807815"></a>

## faiss::IndexIVF::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 418 · prototype

```
void faiss::IndexIVF::merge_from(Index & otherIndex,idx_t add_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807816"></a>

## faiss::IndexIVF::get_CodePacker

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 421 · prototype

```
CodePacker * faiss::IndexIVF::get_CodePacker() const
```

Комментарий исходника

```
returns a new instance of a CodePacker
```

<a id="sym-1807817"></a>

## faiss::IndexIVF::copy_subset_to

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 426 · prototype

```
void faiss::IndexIVF::copy_subset_to(IndexIVF & other,InvertedLists::subset_type_t subset_type,idx_t a1,idx_t a2) const
```

Комментарий исходника

```
copy a subset of the entries index to the other index
see Invlists::copy_subset_to for the meaning of subset_type
```

<a id="sym-1807818"></a>

## faiss::IndexIVF::get_list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 434 · function

```
size_t faiss::IndexIVF::get_list_size(size_t list_no) const
```

Возвращает результат invlists->list_size с аргументами list_no. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–436

```
435 Возвращает invlists->list_size(list_no)
```

<a id="sym-1807819"></a>

## faiss::IndexIVF::check_ids_sorted

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 439 · prototype

```
bool faiss::IndexIVF::check_ids_sorted() const
```

Комментарий исходника

```
are the ids sorted?
```

<a id="sym-1807820"></a>

## faiss::IndexIVF::make_direct_map

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 446 · prototype

```
void faiss::IndexIVF::make_direct_map(bool new_maintain_direct_map=true)
```

Комментарий исходника

```
initialize a direct map

@param new_maintain_direct_map    if true, create a direct map,
                                  else clear it
```

<a id="sym-1807821"></a>

## faiss::IndexIVF::set_direct_map_type

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 448 · prototype

```
void faiss::IndexIVF::set_direct_map_type(DirectMap::Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807822"></a>

## faiss::IndexIVF::replace_invlists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 451 · prototype

```
void faiss::IndexIVF::replace_invlists(InvertedLists * il,bool own=false)
```

Комментарий исходника

```
replace the inverted lists, old one is deallocated if own_invlists
```

<a id="sym-1807823"></a>

## faiss::IndexIVF::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 454 · prototype

```
size_t faiss::IndexIVF::sa_code_size() const
```

Комментарий исходника

```
The standalone codec interface (except sa_decode that is specific)
```

<a id="sym-1807824"></a>

## faiss::IndexIVF::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 463 · prototype

```
void faiss::IndexIVF::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Комментарий исходника

```
encode a set of vectors
sa_encode will call encode_vectors with include_listno=true
@param n      nb of vectors to encode
@param x      the vectors to encode
@param bytes  output array for the codes
@return nb of bytes written to codes
```

<a id="sym-1807825"></a>

## faiss::IndexIVF::IndexIVF

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 465 · prototype

```
faiss::IndexIVF::IndexIVF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807826"></a>

## faiss::InvertedListScanner::InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 483 · function

```
faiss::InvertedListScanner::InvertedListScanner(bool store_pairs=false,const IDSelector * sel=nullptr)
```

AST · строки 483–486

```
486 Инициализирует — : store_pairs(store_pairs), sel(sel)
486 Пустое тело функции.
```

<a id="sym-1807827"></a>

## faiss::InvertedListScanner::set_query

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 492 · prototype

```
void faiss::InvertedListScanner::set_query(const float * query_vector)
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807828"></a>

## faiss::InvertedListScanner::set_list

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 495 · prototype

```
void faiss::InvertedListScanner::set_list(idx_t list_no,float coarse_dis)
```

Явное объявление · строки 495–495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807829"></a>

## faiss::InvertedListScanner::distance_to_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 498 · prototype

```
float faiss::InvertedListScanner::distance_to_code(const uint8_t * code) const
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807830"></a>

## faiss::InvertedListScanner::scan_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 512 · prototype

```
size_t faiss::InvertedListScanner::scan_codes(size_t n,const uint8_t * codes,const idx_t * ids,float * distances,idx_t * labels,size_t k) const
```

Комментарий исходника

```
scan a set of codes, compute distances to current query, and
update heap of results if necessary. Default implementation
calls distance_to_code.

@param n          number of codes to scan
@param codes      codes to scan (n * code_size)
@param ids        corresponding ids (ignored if store_pairs)
@param distances  heap distances (size k)
@param labels     heap labels (size k)
@param k          heap size
@return number of heap updates performed
```

<a id="sym-1807831"></a>

## faiss::InvertedListScanner::iterate_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 521 · prototype

```
size_t faiss::InvertedListScanner::iterate_codes(InvertedListsIterator * iterator,float * distances,idx_t * labels,size_t k,size_t & list_size) const
```

Комментарий исходника

```
same as scan_codes, using an iterator
```

<a id="sym-1807832"></a>

## faiss::InvertedListScanner::scan_codes_range

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 532 · prototype

```
void faiss::InvertedListScanner::scan_codes_range(size_t n,const uint8_t * codes,const idx_t * ids,float radius,RangeQueryResult & result) const
```

Комментарий исходника

```
scan a set of codes, compute distances to current query and
update results if distances are below radius

(default implementation fails)
```

<a id="sym-1807833"></a>

## faiss::InvertedListScanner::iterate_codes_range

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 540 · prototype

```
void faiss::InvertedListScanner::iterate_codes_range(InvertedListsIterator * iterator,float radius,RangeQueryResult & result,size_t & list_size) const
```

Комментарий исходника

```
same as scan_codes_range, using an iterator
```

<a id="sym-1807834"></a>

## faiss::InvertedListScanner::~InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 546 · function

```
faiss::InvertedListScanner::~InvertedListScanner()
```

AST · строки 546–546

```
546 Пустое тело функции.
```

<a id="sym-1807835"></a>

## faiss::IndexIVFStats::IndexIVFStats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 560 · function

```
faiss::IndexIVFStats::IndexIVFStats()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 560–562

```
561 Вызывает reset()
```

<a id="sym-1807836"></a>

## faiss::IndexIVFStats::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 563 · prototype

```
void faiss::IndexIVFStats::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 561](symbols-1808.md#sym-1807835)

<a id="sym-1807837"></a>

## faiss::IndexIVFStats::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVF.h, строка 564 · prototype

```
void faiss::IndexIVFStats::add(const IndexIVFStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807838"></a>

## faiss::IndexIVFAdditiveQuantizer::IndexIVFAdditiveQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 33 · prototype

```
faiss::IndexIVFAdditiveQuantizer::IndexIVFAdditiveQuantizer(AdditiveQuantizer * aq,Index * quantizer,size_t d,size_t nlist,MetricType metric=METRIC_L2,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807839"></a>

## faiss::IndexIVFAdditiveQuantizer::IndexIVFAdditiveQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 41 · prototype

```
faiss::IndexIVFAdditiveQuantizer::IndexIVFAdditiveQuantizer(AdditiveQuantizer * aq)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807840"></a>

## faiss::IndexIVFAdditiveQuantizer::train_encoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 43 · prototype

```
void faiss::IndexIVFAdditiveQuantizer::train_encoder(idx_t n,const float * x,const idx_t * assign)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807841"></a>

## faiss::IndexIVFAdditiveQuantizer::train_encoder_num_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 45 · prototype

```
idx_t faiss::IndexIVFAdditiveQuantizer::train_encoder_num_vectors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807842"></a>

## faiss::IndexIVFAdditiveQuantizer::encode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 47 · prototype

```
void faiss::IndexIVFAdditiveQuantizer::encode_vectors(idx_t n,const float * x,const idx_t * list_nos,uint8_t * codes,bool include_listnos=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807843"></a>

## faiss::IndexIVFAdditiveQuantizer::decode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 54 · prototype

```
void faiss::IndexIVFAdditiveQuantizer::decode_vectors(idx_t n,const uint8_t * codes,const idx_t * list_nos,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807844"></a>

## faiss::IndexIVFAdditiveQuantizer::get_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 60 · prototype

```
InvertedListScanner * faiss::IndexIVFAdditiveQuantizer::get_InvertedListScanner(bool store_pairs,const IDSelector * sel,const IVFSearchParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807845"></a>

## faiss::IndexIVFAdditiveQuantizer::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 65 · prototype

```
void faiss::IndexIVFAdditiveQuantizer::sa_decode(idx_t n,const uint8_t * codes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807846"></a>

## faiss::IndexIVFAdditiveQuantizer::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 67 · prototype

```
void faiss::IndexIVFAdditiveQuantizer::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807847"></a>

## faiss::IndexIVFResidualQuantizer::IndexIVFResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 86 · prototype

```
faiss::IndexIVFResidualQuantizer::IndexIVFResidualQuantizer(Index * quantizer,size_t d,size_t nlist,const std::vector<size_t> & nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_decompress,bool own_invlists=true)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param M      number of subquantizers
@param nbits  number of bit per subvector index
```

<a id="sym-1807848"></a>

## faiss::IndexIVFResidualQuantizer::IndexIVFResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 95 · prototype

```
faiss::IndexIVFResidualQuantizer::IndexIVFResidualQuantizer(Index * quantizer,size_t d,size_t nlist,size_t M,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_decompress,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807849"></a>

## faiss::IndexIVFResidualQuantizer::IndexIVFResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 105 · prototype

```
faiss::IndexIVFResidualQuantizer::IndexIVFResidualQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807850"></a>

## faiss::IndexIVFResidualQuantizer::~IndexIVFResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 107 · prototype

```
faiss::IndexIVFResidualQuantizer::~IndexIVFResidualQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807851"></a>

## faiss::IndexIVFLocalSearchQuantizer::IndexIVFLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 123 · prototype

```
faiss::IndexIVFLocalSearchQuantizer::IndexIVFLocalSearchQuantizer(Index * quantizer,size_t d,size_t nlist,size_t M,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_decompress,bool own_invlists=true)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param M      number of subquantizers
@param nbits  number of bit per subvector index
```

<a id="sym-1807852"></a>

## faiss::IndexIVFLocalSearchQuantizer::IndexIVFLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 133 · prototype

```
faiss::IndexIVFLocalSearchQuantizer::IndexIVFLocalSearchQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807853"></a>

## faiss::IndexIVFLocalSearchQuantizer::~IndexIVFLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 135 · prototype

```
faiss::IndexIVFLocalSearchQuantizer::~IndexIVFLocalSearchQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807854"></a>

## faiss::IndexIVFProductResidualQuantizer::IndexIVFProductResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 152 · prototype

```
faiss::IndexIVFProductResidualQuantizer::IndexIVFProductResidualQuantizer(Index * quantizer,size_t d,size_t nlist,size_t nsplits,size_t Msub,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_decompress,bool own_invlists=true)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param nsplits  number of residual quantizers
@param Msub   number of subquantizers per RQ
@param nbits  number of bit per subvector index
```

<a id="sym-1807855"></a>

## faiss::IndexIVFProductResidualQuantizer::IndexIVFProductResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 163 · prototype

```
faiss::IndexIVFProductResidualQuantizer::IndexIVFProductResidualQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807856"></a>

## faiss::IndexIVFProductResidualQuantizer::~IndexIVFProductResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 165 · prototype

```
faiss::IndexIVFProductResidualQuantizer::~IndexIVFProductResidualQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807857"></a>

## faiss::IndexIVFProductLocalSearchQuantizer::IndexIVFProductLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 182 · prototype

```
faiss::IndexIVFProductLocalSearchQuantizer::IndexIVFProductLocalSearchQuantizer(Index * quantizer,size_t d,size_t nlist,size_t nsplits,size_t Msub,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_decompress,bool own_invlists=true)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param nsplits  number of local search quantizers
@param Msub   number of subquantizers per LSQ
@param nbits  number of bit per subvector index
```

<a id="sym-1807858"></a>

## faiss::IndexIVFProductLocalSearchQuantizer::IndexIVFProductLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 193 · prototype

```
faiss::IndexIVFProductLocalSearchQuantizer::IndexIVFProductLocalSearchQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807859"></a>

## faiss::IndexIVFProductLocalSearchQuantizer::~IndexIVFProductLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizer.h, строка 195 · prototype

```
faiss::IndexIVFProductLocalSearchQuantizer::~IndexIVFProductLocalSearchQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807860"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::IndexIVFAdditiveQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 48 · prototype

```
faiss::IndexIVFAdditiveQuantizerFastScan::IndexIVFAdditiveQuantizerFastScan(Index * quantizer,AdditiveQuantizer * aq,size_t d,size_t nlist,MetricType metric=METRIC_L2,int bbs=32,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807861"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::init

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 57 · prototype

```
void faiss::IndexIVFAdditiveQuantizerFastScan::init(AdditiveQuantizer * aq,size_t nlist,MetricType metric,int bbs,bool own_invlists)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807862"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::IndexIVFAdditiveQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 64 · prototype

```
faiss::IndexIVFAdditiveQuantizerFastScan::IndexIVFAdditiveQuantizerFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807863"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::IndexIVFAdditiveQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 69 · prototype

```
faiss::IndexIVFAdditiveQuantizerFastScan::IndexIVFAdditiveQuantizerFastScan(const IndexIVFAdditiveQuantizer & orig,int bbs=32)
```

Комментарий исходника

```
built from an IndexIVFAQ
```

<a id="sym-1807864"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::train_encoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 73 · prototype

```
void faiss::IndexIVFAdditiveQuantizerFastScan::train_encoder(idx_t n,const float * x,const idx_t * assign)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807865"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::train_encoder_num_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 75 · prototype

```
idx_t faiss::IndexIVFAdditiveQuantizerFastScan::train_encoder_num_vectors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807866"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::estimate_norm_scale

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 77 · prototype

```
void faiss::IndexIVFAdditiveQuantizerFastScan::estimate_norm_scale(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807867"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::encode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 81 · prototype

```
void faiss::IndexIVFAdditiveQuantizerFastScan::encode_vectors(idx_t n,const float * x,const idx_t * list_nos,uint8_t * codes,bool include_listno=false) const
```

Комментарий исходника

```
same as the regular IVFAQ encoder. The codes are not reorganized by
blocks a that point
```

<a id="sym-1807868"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 88 · prototype

```
void faiss::IndexIVFAdditiveQuantizerFastScan::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807869"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::lookup_table_is_3d

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 98 · prototype

```
bool faiss::IndexIVFAdditiveQuantizerFastScan::lookup_table_is_3d() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807870"></a>

## faiss::IndexIVFAdditiveQuantizerFastScan::compute_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 100 · prototype

```
void faiss::IndexIVFAdditiveQuantizerFastScan::compute_LUT(size_t n,const float * x,const CoarseQuantized & cq,AlignedTable<float> & dis_tables,AlignedTable<float> & biases,const FastScanDistancePostProcessing & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807871"></a>

## faiss::IndexIVFLocalSearchQuantizerFastScan::IndexIVFLocalSearchQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 113 · prototype

```
faiss::IndexIVFLocalSearchQuantizerFastScan::IndexIVFLocalSearchQuantizerFastScan(Index * quantizer,size_t d,size_t nlist,size_t M,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_norm_lsq2x4,int bbs=32,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807872"></a>

## faiss::IndexIVFLocalSearchQuantizerFastScan::IndexIVFLocalSearchQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 124 · prototype

```
faiss::IndexIVFLocalSearchQuantizerFastScan::IndexIVFLocalSearchQuantizerFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807873"></a>

## faiss::IndexIVFResidualQuantizerFastScan::IndexIVFResidualQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 130 · prototype

```
faiss::IndexIVFResidualQuantizerFastScan::IndexIVFResidualQuantizerFastScan(Index * quantizer,size_t d,size_t nlist,size_t M,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_norm_lsq2x4,int bbs=32,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807874"></a>

## faiss::IndexIVFResidualQuantizerFastScan::IndexIVFResidualQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 141 · prototype

```
faiss::IndexIVFResidualQuantizerFastScan::IndexIVFResidualQuantizerFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807875"></a>

## faiss::IndexIVFProductLocalSearchQuantizerFastScan::IndexIVFProductLocalSearchQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 148 · prototype

```
faiss::IndexIVFProductLocalSearchQuantizerFastScan::IndexIVFProductLocalSearchQuantizerFastScan(Index * quantizer,size_t d,size_t nlist,size_t nsplits,size_t Msub,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_norm_lsq2x4,int bbs=32,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807876"></a>

## faiss::IndexIVFProductLocalSearchQuantizerFastScan::IndexIVFProductLocalSearchQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 160 · prototype

```
faiss::IndexIVFProductLocalSearchQuantizerFastScan::IndexIVFProductLocalSearchQuantizerFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807877"></a>

## faiss::IndexIVFProductResidualQuantizerFastScan::IndexIVFProductResidualQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 167 · prototype

```
faiss::IndexIVFProductResidualQuantizerFastScan::IndexIVFProductResidualQuantizerFastScan(Index * quantizer,size_t d,size_t nlist,size_t nsplits,size_t Msub,size_t nbits,MetricType metric=METRIC_L2,Search_type_t search_type=AdditiveQuantizer::ST_norm_lsq2x4,int bbs=32,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807878"></a>

## faiss::IndexIVFProductResidualQuantizerFastScan::IndexIVFProductResidualQuantizerFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFAdditiveQuantizerFastScan.h, строка 179 · prototype

```
faiss::IndexIVFProductResidualQuantizerFastScan::IndexIVFProductResidualQuantizerFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807879"></a>

## faiss::IndexIVFFastScan::IndexIVFFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 74 · prototype

```
faiss::IndexIVFFastScan::IndexIVFFastScan(Index * quantizer,size_t d,size_t nlist,size_t code_size,MetricType metric=METRIC_L2,bool own_invlists=true)
```

Комментарий исходника

```
Constructor for IndexIVFFastScan

@param quantizer     coarse quantizer for IVF clustering
@param d             dimensionality of vectors
@param nlist         number of inverted lists
@param code_size     size of each code in bytes
@param metric        distance metric to use
@param own_invlists  whether to own the inverted lists
```

<a id="sym-1807880"></a>

## faiss::IndexIVFFastScan::IndexIVFFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 82 · prototype

```
faiss::IndexIVFFastScan::IndexIVFFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807881"></a>

## faiss::IndexIVFFastScan::init_fastscan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 94 · prototype

```
void faiss::IndexIVFFastScan::init_fastscan(Quantizer * fine_quantizer,size_t M,size_t nbits,size_t nlist,MetricType metric,int bbs,bool own_invlists)
```

Комментарий исходника

```
Initialize the fast scan functionality (called by implementations)

@param fine_quantizer  fine quantizer for encoding
@param M               number of subquantizers
@param nbits           number of bits per subquantizer
@param nlist           number of inverted lists
@param metric          distance metric to use
@param bbs             block size for SIMD processing
@param own_invlists    whether to own the inverted lists
```

<a id="sym-1807882"></a>

## faiss::IndexIVFFastScan::init_code_packer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 104 · prototype

```
void faiss::IndexIVFFastScan::init_code_packer()
```

Комментарий исходника

```
initialize the CodePacker in the InvertedLists
```

<a id="sym-1807883"></a>

## faiss::IndexIVFFastScan::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 117 · prototype

```
void faiss::IndexIVFFastScan::add_with_ids(idx_t n,const float * x,const idx_t * xids)
```

Комментарий исходника

```
Add vectors with specific IDs to the index

@param n     number of vectors to add
@param x     vectors to add (n * d)
@param xids  IDs for the vectors (n)
```

<a id="sym-1807884"></a>

## faiss::IndexIVFFastScan::lookup_table_is_3d

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 120 · prototype

```
bool faiss::IndexIVFFastScan::lookup_table_is_3d() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807885"></a>

## faiss::IndexIVFFastScan::compute_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 140 · prototype

```
void faiss::IndexIVFFastScan::compute_LUT(size_t n,const float * x,const CoarseQuantized & cq,AlignedTable<float> & dis_tables,AlignedTable<float> & biases,const FastScanDistancePostProcessing & context) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1807886"></a>

## faiss::IndexIVFFastScan::compute_LUT_uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 159 · prototype

```
void faiss::IndexIVFFastScan::compute_LUT_uint8(size_t n,const float * x,const CoarseQuantized & cq,AlignedTable<uint8_t> & dis_tables,AlignedTable<uint16_t> & biases,float * normalizers,const FastScanDistancePostProcessing & context) const
```

Комментарий исходника

```
Compute quantized lookup tables for distance computation

@param n             number of query vectors
@param x             query vectors (n * d)
@param cq            coarse quantization results
@param dis_tables    output quantized distance tables
@param biases        output quantized bias values
@param normalizers   output normalization factors
@param context       processing context containing query factors
processor
```

<a id="sym-1807887"></a>

## faiss::IndexIVFFastScan::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 177 · prototype

```
void faiss::IndexIVFFastScan::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Search for k nearest neighbors

@param n          number of query vectors
@param x          query vectors (n * d)
@param k          number of nearest neighbors to find
@param distances  output distances (n * k)
@param labels     output labels/indices (n * k)
@param params     optional search parameters
```

<a id="sym-1807888"></a>

## faiss::IndexIVFFastScan::search_preassigned

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 198 · prototype

```
void faiss::IndexIVFFastScan::search_preassigned(idx_t n,const float * x,idx_t k,const idx_t * assign,const float * centroid_dis,float * distances,idx_t * labels,bool store_pairs,const IVFSearchParameters * params=nullptr,IndexIVFStats * stats=nullptr) const
```

Комментарий исходника

```
Search with pre-assigned coarse quantization

@param n             number of query vectors
@param x             query vectors (n * d)
@param k             number of nearest neighbors to find
@param assign        coarse cluster assignments (n * nprobe)
@param centroid_dis  distances to centroids (n * nprobe)
@param distances     output distances (n * k)
@param labels        output labels/indices (n * k)
@param store_pairs   whether to store cluster-relative pairs
@param params        optional IVF search parameters
@param stats         optional search statistics
```

<a id="sym-1807889"></a>

## faiss::IndexIVFFastScan::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 218 · prototype

```
void faiss::IndexIVFFastScan::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Range search for all neighbors within radius

@param n       number of query vectors
@param x       query vectors (n * d)
@param radius  search radius
@param result  output range search results
@param params  optional search parameters
```

<a id="sym-1807890"></a>

## faiss::IndexIVFFastScan::make_knn_handler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 254 · prototype

```
SIMDResultHandlerToFloat * faiss::IndexIVFFastScan::make_knn_handler(bool is_max,int impl,idx_t n,idx_t k,float * distances,idx_t * labels,const IDSelector * sel,const FastScanDistancePostProcessing & context,const float * normalizers=nullptr) const
```

Комментарий исходника

```
Create a KNN handler for this index type

This method can be overridden by derived classes to provide
specialized handlers (e.g., IVFRaBitQHeapHandler for RaBitQ indexes).
Base implementation creates standard handlers based on k and impl.

@param is_max        true for max-heap (inner product), false for
                     min-heap (L2 distance)
@param impl          implementation number:
                     - even (10, 12, 14): use heap for top-k
                     - odd (11, 13, 15): use reservoir sampling
@param n             number of queries
@param k             number of neighbors to find per query
@param distances     output array for distances (n * k), will be
                     populated by handler
@param labels        output array for result IDs (n * k), will be
                     populated by handler
@param sel           optional ID selector to filter results (nullptr =
                     no filtering)
@param context       processing context containing additional data
@param normalizers   optional array of size 2*n for converting quantized
                     uint16 distances to float.

@return Allocated result handler (caller owns and must delete).
        Handler processes SIMD batches and populates distances/labels.

@note The returned handler must be deleted by caller after use.
      Typical usage: handler->begin() → process batches → handler->end()
```

<a id="sym-1807891"></a>

## faiss::IndexIVFFastScan::search_dispatch_implem

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 266 · prototype

```
void faiss::IndexIVFFastScan::search_dispatch_implem(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const CoarseQuantized & cq,const FastScanDistancePostProcessing & context,const IVFSearchParameters * params=nullptr) const
```

Комментарий исходника

```
dispatch to implementations and parallelize
```

<a id="sym-1807892"></a>

## faiss::IndexIVFFastScan::range_search_dispatch_implem

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 276 · prototype

```
void faiss::IndexIVFFastScan::range_search_dispatch_implem(idx_t n,const float * x,float radius,RangeSearchResult & rres,const CoarseQuantized & cq_in,const FastScanDistancePostProcessing & context,const IVFSearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807893"></a>

## faiss::IndexIVFFastScan::search_implem_1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 287 · prototype

```
void faiss::IndexIVFFastScan::search_implem_1(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const CoarseQuantized & cq,const FastScanDistancePostProcessing & context,const IVFSearchParameters * params=nullptr) const
```

Комментарий исходника

```
impl 1 and 2 are just for verification
```

<a id="sym-1807894"></a>

## faiss::IndexIVFFastScan::search_implem_2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 298 · prototype

```
void faiss::IndexIVFFastScan::search_implem_2(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const CoarseQuantized & cq,const FastScanDistancePostProcessing & context,const IVFSearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807895"></a>

## faiss::IndexIVFFastScan::search_implem_10

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 310 · prototype

```
void faiss::IndexIVFFastScan::search_implem_10(idx_t n,const float * x,SIMDResultHandlerToFloat & handler,const CoarseQuantized & cq,size_t * ndis_out,size_t * nlist_out,const FastScanDistancePostProcessing & context,const IVFSearchParameters * params=nullptr) const
```

Комментарий исходника

```
implem 10 and 12 are not multithreaded internally, so
export search stats
```

<a id="sym-1807896"></a>

## faiss::IndexIVFFastScan::search_implem_12

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 320 · prototype

```
void faiss::IndexIVFFastScan::search_implem_12(idx_t n,const float * x,SIMDResultHandlerToFloat & handler,const CoarseQuantized & cq,size_t * ndis_out,size_t * nlist_out,const FastScanDistancePostProcessing & context,const IVFSearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807897"></a>

## faiss::IndexIVFFastScan::search_implem_14

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 331 · prototype

```
void faiss::IndexIVFFastScan::search_implem_14(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const CoarseQuantized & cq,int impl,const FastScanDistancePostProcessing & context,const IVFSearchParameters * params=nullptr) const
```

Комментарий исходника

```
implem 14 is multithreaded internally across nprobes and queries
```

<a id="sym-1807898"></a>

## faiss::IndexIVFFastScan::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 343 · prototype

```
void faiss::IndexIVFFastScan::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Комментарий исходника

```
reconstruct vectors from packed invlists
```

<a id="sym-1807899"></a>

## faiss::IndexIVFFastScan::get_CodePacker

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 346 · prototype

```
CodePacker * faiss::IndexIVFFastScan::get_CodePacker() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807900"></a>

## faiss::IndexIVFFastScan::reconstruct_orig_invlists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 349 · prototype

```
void faiss::IndexIVFFastScan::reconstruct_orig_invlists()
```

Комментарий исходника

```
reconstruct orig invlists (for debugging)
```

<a id="sym-1807901"></a>

## faiss::IndexIVFFastScan::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 360 · prototype

```
void faiss::IndexIVFFastScan::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Комментарий исходника

```
Decode a set of vectors

NOTE: The codes in the IndexFastScan object are non-contiguous.
      But this method requires a contiguous representation.

@param n       number of vectors
@param bytes   input encoded vectors, size n * code_size
@param x       output vectors, size n * d
```

<a id="sym-1807902"></a>

## faiss::IndexIVFFastScan::preprocess_code_metadata

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 380 · prototype

```
void faiss::IndexIVFFastScan::preprocess_code_metadata(idx_t n,const uint8_t * flat_codes,idx_t start_global_idx)
```

Комментарий исходника

```
Preprocess metadata from encoded vectors before packing.

Called during add_with_ids after encode_vectors but before codes
are packed into SIMD-friendly blocks. Subclasses can override to
extract and store metadata embedded in codes or perform other
pre-packing operations.

Default implementation: no-op

Example use case:
- IndexIVFRaBitQFastScan extracts factor data from codes for use
  during search-time distance corrections

@param n                  number of vectors encoded
@param flat_codes         encoded vectors (n * code_size bytes)
@param start_global_idx   starting global index (ntotal before add)
```

<a id="sym-1807903"></a>

## faiss::IndexIVFFastScan::code_packing_stride

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 401 · prototype

```
size_t faiss::IndexIVFFastScan::code_packing_stride() const
```

Комментарий исходника

```
Get stride for interpreting codes during SIMD packing.

The stride determines how to read codes when packing them into
SIMD-friendly block format. This is needed when codes contain
embedded metadata that should be skipped during packing.

Default implementation: returns 0 (use standard M-byte stride)

Example use case:
- IndexIVFRaBitQFastScan returns code_size because codes contain
  embedded factor data after the quantized bits

@return stride in bytes:
        - 0: use default stride (M bytes, standard PQ/AQ codes)
        - >0: use custom stride (e.g., code_size for embedded metadata)
```

<a id="sym-1807904"></a>

## faiss::IVFFastScanStats::Mcy_at

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 412 · function

```
double faiss::IVFFastScanStats::Mcy_at(int i)
```

AST · строки 412–414

```
413 Возвращает times[i] / (1000 * 1000.0)
```

<a id="sym-1807905"></a>

## faiss::IVFFastScanStats::Mcy_reservoir_at

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 416 · function

```
double faiss::IVFFastScanStats::Mcy_reservoir_at(int i)
```

AST · строки 416–418

```
417 Возвращает reservoir_times[i] / (1000 * 1000.0)
```

<a id="sym-1807906"></a>

## faiss::IVFFastScanStats::IVFFastScanStats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 419 · function

```
faiss::IVFFastScanStats::IVFFastScanStats()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 419–421

```
420 Вызывает reset()
```

<a id="sym-1807907"></a>

## faiss::IVFFastScanStats::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFastScan.h, строка 422 · function

```
void faiss::IVFFastScanStats::reset()
```

AST · строки 422–424

```
423 Вызывает memset(this, 0, sizeof(*this))
```

<a id="sym-1807908"></a>

## faiss::IndexIVFFlat::IndexIVFFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 25 · prototype

```
faiss::IndexIVFFlat::IndexIVFFlat(Index * quantizer,size_t d,size_t nlist_,MetricType=METRIC_L2,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807909"></a>

## faiss::IndexIVFFlat::add_core

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 32 · prototype

```
void faiss::IndexIVFFlat::add_core(idx_t n,const float * x,const idx_t * xids,const idx_t * precomputed_idx,void * inverted_list_context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807910"></a>

## faiss::IndexIVFFlat::encode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 39 · prototype

```
void faiss::IndexIVFFlat::encode_vectors(idx_t n,const float * x,const idx_t * list_nos,uint8_t * codes,bool include_listnos=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807911"></a>

## faiss::IndexIVFFlat::decode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 46 · prototype

```
void faiss::IndexIVFFlat::decode_vectors(idx_t n,const uint8_t * codes,const idx_t * list_nos,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807912"></a>

## faiss::IndexIVFFlat::get_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 52 · prototype

```
InvertedListScanner * faiss::IndexIVFFlat::get_InvertedListScanner(bool store_pairs,const IDSelector * sel,const IVFSearchParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807913"></a>

## faiss::IndexIVFFlat::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 57 · prototype

```
void faiss::IndexIVFFlat::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807914"></a>

## faiss::IndexIVFFlat::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 60 · prototype

```
void faiss::IndexIVFFlat::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807915"></a>

## faiss::IndexIVFFlat::IndexIVFFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 62 · prototype

```
faiss::IndexIVFFlat::IndexIVFFlat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807916"></a>

## faiss::IndexIVFFlatDedup::IndexIVFFlatDedup

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 71 · prototype

```
faiss::IndexIVFFlatDedup::IndexIVFFlatDedup(Index * quantizer,size_t d,size_t nlist_,MetricType=METRIC_L2,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807917"></a>

## faiss::IndexIVFFlatDedup::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 79 · prototype

```
void faiss::IndexIVFFlatDedup::train(idx_t n,const float * x)
```

Комментарий исходника

```
also dedups the training set
```

<a id="sym-1807918"></a>

## faiss::IndexIVFFlatDedup::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 82 · prototype

```
void faiss::IndexIVFFlatDedup::add_with_ids(idx_t n,const float * x,const idx_t * xids)
```

Комментарий исходника

```
implemented for all IndexIVF* classes
```

<a id="sym-1807919"></a>

## faiss::IndexIVFFlatDedup::search_preassigned

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 84 · prototype

```
void faiss::IndexIVFFlatDedup::search_preassigned(idx_t n,const float * x,idx_t k,const idx_t * assign,const float * centroid_dis,float * distances,idx_t * labels,bool store_pairs,const IVFSearchParameters * params=nullptr,IndexIVFStats * stats=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807920"></a>

## faiss::IndexIVFFlatDedup::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 96 · prototype

```
size_t faiss::IndexIVFFlatDedup::remove_ids(const IDSelector & sel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807921"></a>

## faiss::IndexIVFFlatDedup::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 99 · prototype

```
void faiss::IndexIVFFlatDedup::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
not implemented
```

<a id="sym-1807922"></a>

## faiss::IndexIVFFlatDedup::update_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 107 · prototype

```
void faiss::IndexIVFFlatDedup::update_vectors(int nv,const idx_t * idx,const float * v)
```

Комментарий исходника

```
not implemented
```

<a id="sym-1807923"></a>

## faiss::IndexIVFFlatDedup::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 110 · prototype

```
void faiss::IndexIVFFlatDedup::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Комментарий исходника

```
not implemented
```

<a id="sym-1807924"></a>

## faiss::IndexIVFFlatDedup::IndexIVFFlatDedup

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlat.h, строка 113 · function

```
faiss::IndexIVFFlatDedup::IndexIVFFlatDedup()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1807925"></a>

## faiss::IndexIVFFlatPanorama::IndexIVFFlatPanorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlatPanorama.h, строка 43 · prototype

```
faiss::IndexIVFFlatPanorama::IndexIVFFlatPanorama(Index * quantizer,size_t d,size_t nlist_,int n_levels,MetricType=METRIC_L2,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807926"></a>

## faiss::IndexIVFFlatPanorama::get_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlatPanorama.h, строка 51 · prototype

```
InvertedListScanner * faiss::IndexIVFFlatPanorama::get_InvertedListScanner(bool store_pairs,const IDSelector * sel,const IVFSearchParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807927"></a>

## faiss::IndexIVFFlatPanorama::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlatPanorama.h, строка 56 · prototype

```
void faiss::IndexIVFFlatPanorama::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807928"></a>

## faiss::IndexIVFFlatPanorama::IndexIVFFlatPanorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFFlatPanorama.h, строка 59 · prototype

```
faiss::IndexIVFFlatPanorama::IndexIVFFlatPanorama()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807929"></a>

## faiss::IndexIVFIndependentQuantizer::IndexIVFIndependentQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFIndependentQuantizer.h, строка 32 · prototype

```
faiss::IndexIVFIndependentQuantizer::IndexIVFIndependentQuantizer(Index * quantizer,IndexIVF * index_ivf,VectorTransform * vt=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807930"></a>

## faiss::IndexIVFIndependentQuantizer::IndexIVFIndependentQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFIndependentQuantizer.h, строка 37 · function

```
faiss::IndexIVFIndependentQuantizer::IndexIVFIndependentQuantizer()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1807931"></a>

## faiss::IndexIVFIndependentQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFIndependentQuantizer.h, строка 39 · prototype

```
void faiss::IndexIVFIndependentQuantizer::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807932"></a>

## faiss::IndexIVFIndependentQuantizer::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFIndependentQuantizer.h, строка 41 · prototype

```
void faiss::IndexIVFIndependentQuantizer::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807933"></a>

## faiss::IndexIVFIndependentQuantizer::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFIndependentQuantizer.h, строка 43 · prototype

```
void faiss::IndexIVFIndependentQuantizer::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807934"></a>

## faiss::IndexIVFIndependentQuantizer::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFIndependentQuantizer.h, строка 51 · prototype

```
void faiss::IndexIVFIndependentQuantizer::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807935"></a>

## faiss::IVFPQSearchParameters::IVFPQSearchParameters

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 25 · function

```
faiss::IVFPQSearchParameters::IVFPQSearchParameters()
```

AST · строки 25–25

```
25 Инициализирует — : scan_table_threshold(0), polysemous_ht(0)
25 Пустое тело функции.
```

<a id="sym-1807936"></a>

## faiss::IVFPQSearchParameters::~IVFPQSearchParameters

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 26 · function

```
faiss::IVFPQSearchParameters::~IVFPQSearchParameters()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1807937"></a>

## faiss::IndexIVFPQ::IndexIVFPQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 53 · prototype

```
faiss::IndexIVFPQ::IndexIVFPQ(Index * quantizer,size_t d,size_t nlist,size_t M,size_t nbits_per_idx,MetricType metric=METRIC_L2,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807938"></a>

## faiss::IndexIVFPQ::encode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 62 · prototype

```
void faiss::IndexIVFPQ::encode_vectors(idx_t n,const float * x,const idx_t * list_nos,uint8_t * codes,bool include_listnos=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807939"></a>

## faiss::IndexIVFPQ::decode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 69 · prototype

```
void faiss::IndexIVFPQ::decode_vectors(idx_t n,const uint8_t * codes,const idx_t * listnos,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807940"></a>

## faiss::IndexIVFPQ::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 75 · prototype

```
void faiss::IndexIVFPQ::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807941"></a>

## faiss::IndexIVFPQ::add_core

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 77 · prototype

```
void faiss::IndexIVFPQ::add_core(idx_t n,const float * x,const idx_t * xids,const idx_t * precomputed_idx,void * inverted_list_context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807942"></a>

## faiss::IndexIVFPQ::add_core_o

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 87 · prototype

```
void faiss::IndexIVFPQ::add_core_o(idx_t n,const float * x,const idx_t * xids,float * residuals_2,const idx_t * precomputed_idx=nullptr,void * inverted_list_context=nullptr)
```

Комментарий исходника

```
same as add_core, also:
- output 2nd level residuals if residuals_2 != NULL
- accepts precomputed_idx = nullptr
```

<a id="sym-1807943"></a>

## faiss::IndexIVFPQ::train_encoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 96 · prototype

```
void faiss::IndexIVFPQ::train_encoder(idx_t n,const float * x,const idx_t * assign)
```

Комментарий исходника

```
trains the product quantizer
```

<a id="sym-1807944"></a>

## faiss::IndexIVFPQ::train_encoder_num_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 98 · prototype

```
idx_t faiss::IndexIVFPQ::train_encoder_num_vectors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807945"></a>

## faiss::IndexIVFPQ::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 100 · prototype

```
void faiss::IndexIVFPQ::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807946"></a>

## faiss::IndexIVFPQ::find_duplicates

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 114 · prototype

```
size_t faiss::IndexIVFPQ::find_duplicates(idx_t * ids,size_t * lims) const
```

Комментарий исходника

```
Find exact duplicates in the dataset.

the duplicates are returned in pre-allocated arrays (see the
max sizes).

@param lims   limits between groups of duplicates
               (max size ntotal / 2 + 1)
@param ids    ids[lims[i]] : ids[lims[i+1]-1] is a group of
               duplicates (max size ntotal)
@return n      number of groups found
```

<a id="sym-1807947"></a>

## faiss::IndexIVFPQ::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 117 · prototype

```
void faiss::IndexIVFPQ::encode(idx_t key,const float * x,uint8_t * code) const
```

Комментарий исходника

```
map a vector to a binary code knowing the index
```

<a id="sym-1807948"></a>

## faiss::IndexIVFPQ::encode_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 128 · prototype

```
void faiss::IndexIVFPQ::encode_multiple(size_t n,idx_t * keys,const float * x,uint8_t * codes,bool compute_keys=false) const
```

Комментарий исходника

```
Encode multiple vectors

@param n       nb vectors to encode
@param keys    posting list ids for those vectors (size n)
@param x       vectors (size n * d)
@param codes   output codes (size n * code_size)
@param compute_keys  if false, assume keys are precomputed,
                     otherwise compute them
```

<a id="sym-1807949"></a>

## faiss::IndexIVFPQ::decode_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 136 · prototype

```
void faiss::IndexIVFPQ::decode_multiple(size_t n,const idx_t * keys,const uint8_t * xcodes,float * x) const
```

Комментарий исходника

```
inverse of encode_multiple
```

<a id="sym-1807950"></a>

## faiss::IndexIVFPQ::get_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 142 · prototype

```
InvertedListScanner * faiss::IndexIVFPQ::get_InvertedListScanner(bool store_pairs,const IDSelector * sel,const IVFSearchParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807951"></a>

## faiss::IndexIVFPQ::precompute_table

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 148 · prototype

```
void faiss::IndexIVFPQ::precompute_table()
```

Комментарий исходника

```
build precomputed table
```

<a id="sym-1807952"></a>

## faiss::IndexIVFPQ::IndexIVFPQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 150 · prototype

```
faiss::IndexIVFPQ::IndexIVFPQ()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807953"></a>

## faiss::initialize_IVFPQ_precomputed_table

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 167 · prototype

```
void faiss::initialize_IVFPQ_precomputed_table(int & use_precomputed_table,const Index * quantizer,const ProductQuantizer & pq,AlignedTable<float> & precomputed_table,bool by_residual,bool verbose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807954"></a>

## faiss::IndexIVFPQStats::IndexIVFPQStats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 187 · function

```
faiss::IndexIVFPQStats::IndexIVFPQStats()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–189

```
188 Вызывает reset()
```

<a id="sym-1807955"></a>

## faiss::IndexIVFPQStats::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQ.h, строка 190 · prototype

```
void faiss::IndexIVFPQStats::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 188](symbols-1808.md#sym-1807954)

<a id="sym-1807956"></a>

## faiss::IndexIVFPQFastScan::IndexIVFPQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQFastScan.h, строка 43 · prototype

```
faiss::IndexIVFPQFastScan::IndexIVFPQFastScan(Index * quantizer,size_t d,size_t nlist,size_t M,size_t nbits,MetricType metric=METRIC_L2,int bbs=32,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807957"></a>

## faiss::IndexIVFPQFastScan::IndexIVFPQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQFastScan.h, строка 53 · prototype

```
faiss::IndexIVFPQFastScan::IndexIVFPQFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807958"></a>

## faiss::IndexIVFPQFastScan::IndexIVFPQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQFastScan.h, строка 56 · prototype

```
faiss::IndexIVFPQFastScan::IndexIVFPQFastScan(const IndexIVFPQ & orig,int bbs=32)
```

Комментарий исходника

```
built from an IndexIVFPQ
```

<a id="sym-1807959"></a>

## faiss::IndexIVFPQFastScan::train_encoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQFastScan.h, строка 58 · prototype

```
void faiss::IndexIVFPQFastScan::train_encoder(idx_t n,const float * x,const idx_t * assign)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807960"></a>

## faiss::IndexIVFPQFastScan::train_encoder_num_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQFastScan.h, строка 60 · prototype

```
idx_t faiss::IndexIVFPQFastScan::train_encoder_num_vectors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807961"></a>

## faiss::IndexIVFPQFastScan::precompute_table

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQFastScan.h, строка 63 · prototype

```
void faiss::IndexIVFPQFastScan::precompute_table()
```

Комментарий исходника

```
build precomputed table, possibly updating use_precomputed_table
```

<a id="sym-1807962"></a>

## faiss::IndexIVFPQFastScan::encode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQFastScan.h, строка 67 · prototype

```
void faiss::IndexIVFPQFastScan::encode_vectors(idx_t n,const float * x,const idx_t * list_nos,uint8_t * codes,bool include_listno=false) const
```

Комментарий исходника

```
same as the regular IVFPQ encoder. The codes are not reorganized by
blocks a that point
```

<a id="sym-1807963"></a>

## faiss::IndexIVFPQFastScan::lookup_table_is_3d

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQFastScan.h, строка 76 · prototype

```
bool faiss::IndexIVFPQFastScan::lookup_table_is_3d() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807964"></a>

## faiss::IndexIVFPQFastScan::compute_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQFastScan.h, строка 78 · prototype

```
void faiss::IndexIVFPQFastScan::compute_LUT(size_t n,const float * x,const CoarseQuantized & cq,AlignedTable<float> & dis_tables,AlignedTable<float> & biases,const FastScanDistancePostProcessing & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807965"></a>

## faiss::IndexIVFPQFastScan::get_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQFastScan.h, строка 86 · prototype

```
InvertedListScanner * faiss::IndexIVFPQFastScan::get_InvertedListScanner(bool store_pairs,const IDSelector * sel,const IVFSearchParameters *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807966"></a>

## faiss::IndexIVFPQR::IndexIVFPQR

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 26 · prototype

```
faiss::IndexIVFPQR::IndexIVFPQR(Index * quantizer,size_t d,size_t nlist,size_t M,size_t nbits_per_idx,size_t M_refine,size_t nbits_per_idx_refine,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807967"></a>

## faiss::IndexIVFPQR::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 36 · prototype

```
void faiss::IndexIVFPQR::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807968"></a>

## faiss::IndexIVFPQR::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 38 · prototype

```
size_t faiss::IndexIVFPQR::remove_ids(const IDSelector & sel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807969"></a>

## faiss::IndexIVFPQR::train_encoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 41 · prototype

```
void faiss::IndexIVFPQR::train_encoder(idx_t n,const float * x,const idx_t * assign)
```

Комментарий исходника

```
trains the two product quantizers
```

<a id="sym-1807970"></a>

## faiss::IndexIVFPQR::train_encoder_num_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 43 · prototype

```
idx_t faiss::IndexIVFPQR::train_encoder_num_vectors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807971"></a>

## faiss::IndexIVFPQR::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 45 · prototype

```
void faiss::IndexIVFPQR::add_with_ids(idx_t n,const float * x,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807972"></a>

## faiss::IndexIVFPQR::add_core

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 48 · prototype

```
void faiss::IndexIVFPQR::add_core(idx_t n,const float * x,const idx_t * xids,const idx_t * precomputed_idx,void * inverted_list_context=nullptr)
```

Комментарий исходника

```
same as add_with_ids, but optionally use the precomputed list ids
```

<a id="sym-1807973"></a>

## faiss::IndexIVFPQR::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 55 · prototype

```
void faiss::IndexIVFPQR::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807974"></a>

## faiss::IndexIVFPQR::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 58 · prototype

```
void faiss::IndexIVFPQR::merge_from(Index & otherIndex,idx_t add_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807975"></a>

## faiss::IndexIVFPQR::search_preassigned

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 60 · prototype

```
void faiss::IndexIVFPQR::search_preassigned(idx_t n,const float * x,idx_t k,const idx_t * assign,const float * centroid_dis,float * distances,idx_t * labels,bool store_pairs,const IVFSearchParameters * params=nullptr,IndexIVFStats * stats=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807976"></a>

## faiss::IndexIVFPQR::IndexIVFPQR

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFPQR.h, строка 72 · prototype

```
faiss::IndexIVFPQR::IndexIVFPQR()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807977"></a>

## faiss::IndexIVFRaBitQ::IndexIVFRaBitQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQ.h, строка 34 · prototype

```
faiss::IndexIVFRaBitQ::IndexIVFRaBitQ(Index * quantizer,const size_t d,const size_t nlist,MetricType metric=METRIC_L2,bool own_invlists=true,uint8_t nb_bits=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807978"></a>

## faiss::IndexIVFRaBitQ::IndexIVFRaBitQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQ.h, строка 42 · prototype

```
faiss::IndexIVFRaBitQ::IndexIVFRaBitQ()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807979"></a>

## faiss::IndexIVFRaBitQ::train_encoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQ.h, строка 44 · prototype

```
void faiss::IndexIVFRaBitQ::train_encoder(idx_t n,const float * x,const idx_t * assign)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807980"></a>

## faiss::IndexIVFRaBitQ::encode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQ.h, строка 46 · prototype

```
void faiss::IndexIVFRaBitQ::encode_vectors(idx_t n,const float * x,const idx_t * list_nos,uint8_t * codes,bool include_listnos=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807981"></a>

## faiss::IndexIVFRaBitQ::decode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQ.h, строка 53 · prototype

```
void faiss::IndexIVFRaBitQ::decode_vectors(idx_t n,const uint8_t * codes,const idx_t * list_nos,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807982"></a>

## faiss::IndexIVFRaBitQ::add_core

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQ.h, строка 59 · prototype

```
void faiss::IndexIVFRaBitQ::add_core(idx_t n,const float * x,const idx_t * xids,const idx_t * precomputed_idx,void * inverted_list_context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807983"></a>

## faiss::IndexIVFRaBitQ::get_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQ.h, строка 66 · prototype

```
InvertedListScanner * faiss::IndexIVFRaBitQ::get_InvertedListScanner(bool store_pairs,const IDSelector * sel,const IVFSearchParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807984"></a>

## faiss::IndexIVFRaBitQ::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQ.h, строка 71 · prototype

```
void faiss::IndexIVFRaBitQ::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807985"></a>

## faiss::IndexIVFRaBitQ::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQ.h, строка 74 · prototype

```
void faiss::IndexIVFRaBitQ::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807986"></a>

## faiss::IndexIVFRaBitQ::get_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQ.h, строка 77 · prototype

```
DistanceComputer * faiss::IndexIVFRaBitQ::get_distance_computer() const
```

Комментарий исходника

```
unfortunately
```

<a id="sym-1807987"></a>

## faiss::IndexIVFRaBitQFastScan::IndexIVFRaBitQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 71 · prototype

```
faiss::IndexIVFRaBitQFastScan::IndexIVFRaBitQFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1807988"></a>

## faiss::IndexIVFRaBitQFastScan::IndexIVFRaBitQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 73 · prototype

```
faiss::IndexIVFRaBitQFastScan::IndexIVFRaBitQFastScan(Index * quantizer,size_t d,size_t nlist,MetricType metric=METRIC_L2,int bbs=32,bool own_invlists=true,uint8_t nb_bits=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807989"></a>

## faiss::IndexIVFRaBitQFastScan::IndexIVFRaBitQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 83 · prototype

```
faiss::IndexIVFRaBitQFastScan::IndexIVFRaBitQFastScan(const IndexIVFRaBitQ & orig,int bbs=32)
```

Комментарий исходника

```
Build from an existing IndexIVFRaBitQ
```

<a id="sym-1807990"></a>

## faiss::IndexIVFRaBitQFastScan::train_encoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 87 · prototype

```
void faiss::IndexIVFRaBitQFastScan::train_encoder(idx_t n,const float * x,const idx_t * assign)
```

Реализация для этой записи пока не установлена.

<a id="sym-1807991"></a>

## faiss::IndexIVFRaBitQFastScan::encode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 89 · prototype

```
void faiss::IndexIVFRaBitQFastScan::encode_vectors(idx_t n,const float * x,const idx_t * list_nos,uint8_t * codes,bool include_listnos=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1807992"></a>

## faiss::IndexIVFRaBitQFastScan::preprocess_code_metadata

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 98 · prototype

```
void faiss::IndexIVFRaBitQFastScan::preprocess_code_metadata(idx_t n,const uint8_t * flat_codes,idx_t start_global_idx)
```

Комментарий исходника

```
Extract and store RaBitQ factors from encoded vectors
```

<a id="sym-1807993"></a>

## faiss::IndexIVFRaBitQFastScan::code_packing_stride

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 104 · prototype

```
size_t faiss::IndexIVFRaBitQFastScan::code_packing_stride() const
```

Комментарий исходника

```
Return code_size as stride to skip embedded factor data during packing
```

<a id="sym-1807994"></a>

## faiss::IndexIVFRaBitQFastScan::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 108 · prototype

```
void faiss::IndexIVFRaBitQFastScan::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Комментарий исходника

```
Reconstruct a single vector from an inverted list
```

<a id="sym-1807995"></a>

## faiss::IndexIVFRaBitQFastScan::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 112 · prototype

```
void faiss::IndexIVFRaBitQFastScan::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Комментарий исходника

```
Override sa_decode to handle RaBitQ reconstruction
```

<a id="sym-1807996"></a>

## faiss::IndexIVFRaBitQFastScan::compute_per_vector_storage_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 115 · prototype

```
size_t faiss::IndexIVFRaBitQFastScan::compute_per_vector_storage_size() const
```

Комментарий исходника

```
Compute storage size per vector in flat_storage based on nb_bits
```

<a id="sym-1807997"></a>

## faiss::IndexIVFRaBitQFastScan::compute_residual_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 120 · prototype

```
void faiss::IndexIVFRaBitQFastScan::compute_residual_LUT(const float * residual,QueryFactorsData & query_factors,float * lut_out,const float * original_query=nullptr) const
```

Комментарий исходника

```
Compute query factors and lookup table for a residual vector
(similar to IndexRaBitQFastScan::compute_float_LUT)
```

<a id="sym-1807998"></a>

## faiss::IndexIVFRaBitQFastScan::decode_fastscan_to_residual

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 128 · prototype

```
void faiss::IndexIVFRaBitQFastScan::decode_fastscan_to_residual(const uint8_t * fastscan_code,float * residual,float dp_multiplier) const
```

Комментарий исходника

```
Decode FastScan code to RaBitQ residual vector with explicit
dp_multiplier
```

<a id="sym-1807999"></a>

## faiss::IndexIVFRaBitQFastScan::lookup_table_is_3d

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 135 · prototype

```
bool faiss::IndexIVFRaBitQFastScan::lookup_table_is_3d() const
```

Комментарий исходника

```
Implementation methods for IVFRaBitQFastScan specialization
```

<a id="sym-1808000"></a>

## faiss::IndexIVFRaBitQFastScan::compute_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 137 · prototype

```
void faiss::IndexIVFRaBitQFastScan::compute_LUT(size_t n,const float * x,const CoarseQuantized & cq,AlignedTable<float> & dis_tables,AlignedTable<float> & biases,const FastScanDistancePostProcessing & context) const
```

Реализация для этой записи пока не установлена.

