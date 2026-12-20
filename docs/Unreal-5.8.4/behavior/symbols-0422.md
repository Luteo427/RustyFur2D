# Записи 421001–422000

[По модулям](README.md) · [Предыдущий том](symbols-0421.md) · [Следующий том](symbols-0423.md)

<a id="sym-421001"></a>

## draco::SequentialIntegerAttributeEncoder::EncodeValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_encoder.h, строка 38 · prototype

```
bool draco::SequentialIntegerAttributeEncoder::EncodeValues(const std::vector<PointIndex> & point_ids,EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421002"></a>

## draco::SequentialIntegerAttributeEncoder::CreateIntPredictionScheme

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_encoder.h, строка 44 · prototype

```
std::unique_ptr<PredictionSchemeTypedEncoderInterface<int32_t>> draco::SequentialIntegerAttributeEncoder::CreateIntPredictionScheme(PredictionSchemeMethod method)
```

Реализация для этой записи пока не установлена.

<a id="sym-421003"></a>

## draco::SequentialIntegerAttributeEncoder::PrepareValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_encoder.h, строка 47 · prototype

```
bool draco::SequentialIntegerAttributeEncoder::PrepareValues(const std::vector<PointIndex> & point_ids,int num_points)
```

Комментарий исходника

```
Prepares the integer values that are going to be encoded.
```

<a id="sym-421004"></a>

## draco::SequentialIntegerAttributeEncoder::PreparePortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_encoder.h, строка 50 · prototype

```
void draco::SequentialIntegerAttributeEncoder::PreparePortableAttribute(int num_entries,int num_components,int num_points)
```

Реализация для этой записи пока не установлена.

<a id="sym-421005"></a>

## draco::SequentialIntegerAttributeEncoder::GetPortableAttributeData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_encoder.h, строка 53 · function

```
int32_t * draco::SequentialIntegerAttributeEncoder::GetPortableAttributeData()
```

AST · строки 53–56

```
54 Возвращает reinterpret_cast<int32_t *>( portable_attribute()->GetAddress(AttributeValueIndex(0)))
```

<a id="sym-421006"></a>

## draco::SequentialNormalAttributeDecoder::SequentialNormalAttributeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_decoder.h, строка 31 · prototype

```
draco::SequentialNormalAttributeDecoder::SequentialNormalAttributeDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421007"></a>

## draco::SequentialNormalAttributeDecoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_decoder.h, строка 32 · prototype

```
bool draco::SequentialNormalAttributeDecoder::Init(PointCloudDecoder * decoder,int attribute_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421008"></a>

## draco::SequentialNormalAttributeDecoder::GetNumValueComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_decoder.h, строка 35 · function

```
int32_t draco::SequentialNormalAttributeDecoder::GetNumValueComponents() const
```

AST · строки 35–37

```
36 Возвращает 2
```

<a id="sym-421009"></a>

## draco::SequentialNormalAttributeDecoder::DecodeIntegerValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_decoder.h, строка 38 · prototype

```
bool draco::SequentialNormalAttributeDecoder::DecodeIntegerValues(const std::vector<PointIndex> & point_ids,DecoderBuffer * in_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421010"></a>

## draco::SequentialNormalAttributeDecoder::DecodeDataNeededByPortableTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_decoder.h, строка 40 · prototype

```
bool draco::SequentialNormalAttributeDecoder::DecodeDataNeededByPortableTransform(const std::vector<PointIndex> & point_ids,DecoderBuffer * in_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421011"></a>

## draco::SequentialNormalAttributeDecoder::StoreValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_decoder.h, строка 43 · prototype

```
bool draco::SequentialNormalAttributeDecoder::StoreValues(uint32_t num_points)
```

Реализация для этой записи пока не установлена.

<a id="sym-421012"></a>

## draco::SequentialNormalAttributeDecoder::CreateIntPredictionScheme

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_decoder.h, строка 49 · function

```
std::unique_ptr<PredictionSchemeTypedDecoderInterface<int32_t>> draco::SequentialNormalAttributeDecoder::CreateIntPredictionScheme(PredictionSchemeMethod method,PredictionSchemeTransformType transform_type)
```

AST · строки 49–78

```
52 Выбор ветви — switch (transform_type)
53   Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
54     Ветка PREDICTION_TRANSFORM_NORMAL_OCTAHEDRON
55       Операция — typedef PredictionSchemeNormalOctahedronDecodingTransform<int32_t> Transform;
60       Возвращает CreatePredictionSchemeForDecoder<int32_t, Transform>( method, attribute_id(), decoder())
64   Ветка PREDICTION_TRANSFORM_NORMAL_OCTAHEDRON_CANONICALIZED
65     Операция — typedef PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform< int32_t> Transform;
71     Возвращает CreatePredictionSchemeForDecoder<int32_t, Transform>( method, attribute_id(), decoder())
74   Ветка default
75     Возвращает nullptr
```

<a id="sym-421013"></a>

## draco::SequentialNormalAttributeEncoder::GetUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_encoder.h, строка 35 · function

```
uint8_t draco::SequentialNormalAttributeEncoder::GetUniqueId() const
```

AST · строки 35–37

```
36 Возвращает SEQUENTIAL_ATTRIBUTE_ENCODER_NORMALS
```

<a id="sym-421014"></a>

## draco::SequentialNormalAttributeEncoder::IsLossyEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_encoder.h, строка 38 · function

```
bool draco::SequentialNormalAttributeEncoder::IsLossyEncoder() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-421015"></a>

## draco::SequentialNormalAttributeEncoder::EncodeDataNeededByPortableTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_encoder.h, строка 40 · prototype

```
bool draco::SequentialNormalAttributeEncoder::EncodeDataNeededByPortableTransform(EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421016"></a>

## draco::SequentialNormalAttributeEncoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_encoder.h, строка 43 · prototype

```
bool draco::SequentialNormalAttributeEncoder::Init(PointCloudEncoder * encoder,int attribute_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421017"></a>

## draco::SequentialNormalAttributeEncoder::PrepareValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_encoder.h, строка 46 · prototype

```
bool draco::SequentialNormalAttributeEncoder::PrepareValues(const std::vector<PointIndex> & point_ids,int num_points)
```

Комментарий исходника

```
Put quantized values in portable attribute for sequential encoding.
```

<a id="sym-421018"></a>

## draco::SequentialNormalAttributeEncoder::CreateIntPredictionScheme

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_normal_attribute_encoder.h, строка 50 · function

```
std::unique_ptr<PredictionSchemeTypedEncoderInterface<int32_t>> draco::SequentialNormalAttributeEncoder::CreateIntPredictionScheme(PredictionSchemeMethod)
```

AST · строки 50–74

```
51 Операция — typedef PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform< int32_t> Transform;
54 Объявляет — const int32_t quantization_bits = encoder()->options()->GetAttributeInt( attribute_id(), "quantization_bits", -1);
56 Объявляет — const int32_t max_value = (1 << quantization_bits) - 1;
57 Объявляет — const Transform transform(max_value);
58 Объявляет — const PredictionSchemeMethod default_prediction_method = SelectPredictionMethod(attribute_id(), encoder());
60 Объявляет — const int32_t prediction_method = encoder()->options()->GetAttributeInt( attribute_id(), "prediction_scheme", default_prediction_method);
63 Если (prediction_method == MESH_PREDICTION_GEOMETRIC_NORMAL)
64   Возвращает CreatePredictionSchemeForEncoder<int32_t, Transform>( MESH_PREDICTION_GEOMETRIC_NORMAL, attribute_id(), encoder(), transform)
68 Если (prediction_method == PREDICTION_DIFFERENCE)
69   Возвращает CreatePredictionSchemeForEncoder<int32_t, Transform>( PREDICTION_DIFFERENCE, attribute_id(), encoder(), transform)
72 Вызывает DRACO_DCHECK(false)
73 Возвращает nullptr
```

<a id="sym-421019"></a>

## draco::SequentialQuantizationAttributeDecoder::SequentialQuantizationAttributeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_decoder.h, строка 29 · prototype

```
draco::SequentialQuantizationAttributeDecoder::SequentialQuantizationAttributeDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421020"></a>

## draco::SequentialQuantizationAttributeDecoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_decoder.h, строка 30 · prototype

```
bool draco::SequentialQuantizationAttributeDecoder::Init(PointCloudDecoder * decoder,int attribute_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421021"></a>

## draco::SequentialQuantizationAttributeDecoder::DecodeIntegerValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_decoder.h, строка 33 · prototype

```
bool draco::SequentialQuantizationAttributeDecoder::DecodeIntegerValues(const std::vector<PointIndex> & point_ids,DecoderBuffer * in_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421022"></a>

## draco::SequentialQuantizationAttributeDecoder::DecodeDataNeededByPortableTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_decoder.h, строка 35 · prototype

```
bool draco::SequentialQuantizationAttributeDecoder::DecodeDataNeededByPortableTransform(const std::vector<PointIndex> & point_ids,DecoderBuffer * in_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421023"></a>

## draco::SequentialQuantizationAttributeDecoder::StoreValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_decoder.h, строка 38 · prototype

```
bool draco::SequentialQuantizationAttributeDecoder::StoreValues(uint32_t num_points)
```

Реализация для этой записи пока не установлена.

<a id="sym-421024"></a>

## draco::SequentialQuantizationAttributeDecoder::DecodeQuantizedDataInfo

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_decoder.h, строка 41 · prototype

```
bool draco::SequentialQuantizationAttributeDecoder::DecodeQuantizedDataInfo()
```

Комментарий исходника

```
Decodes data necessary for dequantizing the encoded values.
```

<a id="sym-421025"></a>

## draco::SequentialQuantizationAttributeDecoder::DequantizeValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_decoder.h, строка 44 · prototype

```
bool draco::SequentialQuantizationAttributeDecoder::DequantizeValues(uint32_t num_values)
```

Комментарий исходника

```
Dequantizes all values and stores them into the output attribute.
```

<a id="sym-421026"></a>

## draco::SequentialQuantizationAttributeEncoder::SequentialQuantizationAttributeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_encoder.h, строка 30 · prototype

```
draco::SequentialQuantizationAttributeEncoder::SequentialQuantizationAttributeEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421027"></a>

## draco::SequentialQuantizationAttributeEncoder::GetUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_encoder.h, строка 31 · function

```
uint8_t draco::SequentialQuantizationAttributeEncoder::GetUniqueId() const
```

AST · строки 31–33

```
32 Возвращает SEQUENTIAL_ATTRIBUTE_ENCODER_QUANTIZATION
```

<a id="sym-421028"></a>

## draco::SequentialQuantizationAttributeEncoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_encoder.h, строка 34 · prototype

```
bool draco::SequentialQuantizationAttributeEncoder::Init(PointCloudEncoder * encoder,int attribute_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421029"></a>

## draco::SequentialQuantizationAttributeEncoder::IsLossyEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_encoder.h, строка 36 · function

```
bool draco::SequentialQuantizationAttributeEncoder::IsLossyEncoder() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-421030"></a>

## draco::SequentialQuantizationAttributeEncoder::EncodeDataNeededByPortableTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_encoder.h, строка 38 · prototype

```
bool draco::SequentialQuantizationAttributeEncoder::EncodeDataNeededByPortableTransform(EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421031"></a>

## draco::SequentialQuantizationAttributeEncoder::PrepareValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_quantization_attribute_encoder.h, строка 42 · prototype

```
bool draco::SequentialQuantizationAttributeEncoder::PrepareValues(const std::vector<PointIndex> & point_ids,int num_points)
```

Комментарий исходника

```
Put quantized values in portable attribute for sequential encoding.
```

<a id="sym-421032"></a>

## draco::clamp_probability

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_coding_shared.h, строка 24 · function

```
uint8_t draco::clamp_probability(double p)
```

AST · строки 24–31

```
25 Вызывает DRACO_DCHECK_LE(p, 1.0)
26 Вызывает DRACO_DCHECK_LE(0.0, p)
27 Объявляет — uint32_t p_int = static_cast<uint32_t>((p * 256) + 0.5);
28 Обновляет p_int операцией -= с (p_int == 256)
29 Обновляет p_int операцией += с (p_int == 0)
30 Возвращает static_cast<uint8_t>(p_int)
```

<a id="sym-421033"></a>

## draco::update_probability

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_coding_shared.h, строка 34 · function

```
double draco::update_probability(double old_p,bool bit)
```

AST · строки 34–39

```
35 Объявляет — static constexpr double w = 128.0;
36 Объявляет — static constexpr double w0 = (w - 1.0) / w;
37 Объявляет — static constexpr double w1 = 1.0 / w;
38 Возвращает old_p * w0 + (!bit) * w1
```

<a id="sym-421034"></a>

## draco::AdaptiveRAnsBitDecoder::AdaptiveRAnsBitDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_decoder.h, строка 30 · prototype

```
draco::AdaptiveRAnsBitDecoder::AdaptiveRAnsBitDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421035"></a>

## draco::AdaptiveRAnsBitDecoder::~AdaptiveRAnsBitDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_decoder.h, строка 31 · prototype

```
draco::AdaptiveRAnsBitDecoder::~AdaptiveRAnsBitDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421036"></a>

## draco::AdaptiveRAnsBitDecoder::StartDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_decoder.h, строка 34 · prototype

```
bool draco::AdaptiveRAnsBitDecoder::StartDecoding(DecoderBuffer * source_buffer)
```

Комментарий исходника

```
Sets |source_buffer| as the buffer to decode bits from.
```

<a id="sym-421037"></a>

## draco::AdaptiveRAnsBitDecoder::DecodeNextBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_decoder.h, строка 37 · prototype

```
bool draco::AdaptiveRAnsBitDecoder::DecodeNextBit()
```

Комментарий исходника

```
Decode one bit. Returns true if the bit is a 1, otherwise false.
```

<a id="sym-421038"></a>

## draco::AdaptiveRAnsBitDecoder::DecodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_decoder.h, строка 41 · prototype

```
void draco::AdaptiveRAnsBitDecoder::DecodeLeastSignificantBits32(int nbits,uint32_t * value)
```

Комментарий исходника

```
Decode the next |nbits| and return the sequence in |value|. |nbits| must be
> 0 and <= 32.
```

<a id="sym-421039"></a>

## draco::AdaptiveRAnsBitDecoder::EndDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_decoder.h, строка 43 · function

```
void draco::AdaptiveRAnsBitDecoder::EndDecoding()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-421040"></a>

## draco::AdaptiveRAnsBitDecoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_decoder.h, строка 46 · prototype

```
void draco::AdaptiveRAnsBitDecoder::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-421041"></a>

## draco::AdaptiveRAnsBitEncoder::AdaptiveRAnsBitEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_encoder.h, строка 29 · prototype

```
draco::AdaptiveRAnsBitEncoder::AdaptiveRAnsBitEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421042"></a>

## draco::AdaptiveRAnsBitEncoder::~AdaptiveRAnsBitEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_encoder.h, строка 30 · prototype

```
draco::AdaptiveRAnsBitEncoder::~AdaptiveRAnsBitEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421043"></a>

## draco::AdaptiveRAnsBitEncoder::StartEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_encoder.h, строка 33 · prototype

```
void draco::AdaptiveRAnsBitEncoder::StartEncoding()
```

Комментарий исходника

```
Must be called before any Encode* function is called.
```

<a id="sym-421044"></a>

## draco::AdaptiveRAnsBitEncoder::EncodeBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_encoder.h, строка 36 · function

```
void draco::AdaptiveRAnsBitEncoder::EncodeBit(bool bit)
```

Передаёт управление bits_.push_back с аргументами bit. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает bits_.push_back(bit)
```

<a id="sym-421045"></a>

## draco::AdaptiveRAnsBitEncoder::EncodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_encoder.h, строка 40 · function

```
void draco::AdaptiveRAnsBitEncoder::EncodeLeastSignificantBits32(int nbits,uint32_t value)
```

AST · строки 40–48

```
41 Вызывает DRACO_DCHECK_EQ(true, nbits <= 32)
42 Вызывает DRACO_DCHECK_EQ(true, nbits > 0)
43 Объявляет — uint32_t selector = (1 << (nbits - 1));
44 Цикл с условием — while (selector)
45   Вызывает EncodeBit(value & selector)
46   Записывает в selector значение selector >> 1
```

<a id="sym-421046"></a>

## draco::AdaptiveRAnsBitEncoder::EndEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_encoder.h, строка 51 · prototype

```
void draco::AdaptiveRAnsBitEncoder::EndEncoding(EncoderBuffer * target_buffer)
```

Комментарий исходника

```
Ends the bit encoding and stores the result into the target_buffer.
```

<a id="sym-421047"></a>

## draco::AdaptiveRAnsBitEncoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/adaptive_rans_bit_encoder.h, строка 54 · prototype

```
void draco::AdaptiveRAnsBitEncoder::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-421048"></a>

## draco::DirectBitDecoder::DirectBitDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_decoder.h, строка 27 · prototype

```
draco::DirectBitDecoder::DirectBitDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421049"></a>

## draco::DirectBitDecoder::~DirectBitDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_decoder.h, строка 28 · prototype

```
draco::DirectBitDecoder::~DirectBitDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421050"></a>

## draco::DirectBitDecoder::StartDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_decoder.h, строка 31 · prototype

```
bool draco::DirectBitDecoder::StartDecoding(DecoderBuffer * source_buffer)
```

Комментарий исходника

```
Sets |source_buffer| as the buffer to decode bits from.
```

<a id="sym-421051"></a>

## draco::DirectBitDecoder::DecodeNextBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_decoder.h, строка 34 · function

```
bool draco::DirectBitDecoder::DecodeNextBit()
```

AST · строки 34–46

```
35 Объявляет — const uint32_t selector = 1 << (31 - num_used_bits_);
36 Если (pos_ == bits_.end())
37   Возвращает false
39 Объявляет — const bool bit = *pos_ & selector;
40 Операция — ++num_used_bits_
41 Если (num_used_bits_ == 32)
42   Операция — ++pos_
43   Записывает в num_used_bits_ значение 0
45 Возвращает bit
```

<a id="sym-421052"></a>

## draco::DirectBitDecoder::DecodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_decoder.h, строка 50 · function

```
bool draco::DirectBitDecoder::DecodeLeastSignificantBits32(int nbits,uint32_t * value)
```

AST · строки 50–75

```
51 Вызывает DRACO_DCHECK_EQ(true, nbits <= 32)
52 Вызывает DRACO_DCHECK_EQ(true, nbits > 0)
53 Объявляет — const int remaining = 32 - num_used_bits_;
54 Если (nbits <= remaining)
55   Если (pos_ == bits_.end())
56     Возвращает false
58   Записывает в *value значение (*pos_ << num_used_bits_) >> (32 - nbits)
59   Обновляет num_used_bits_ операцией += с nbits
60   Если (num_used_bits_ == 32)
61     Операция — ++pos_
62     Записывает в num_used_bits_ значение 0
64 Иначе
65   Если (pos_ + 1 == bits_.end())
66     Возвращает false
68   Объявляет — const uint32_t value_l = ((*pos_) << num_used_bits_);
69   Записывает в num_used_bits_ значение nbits - remaining
70   Операция — ++pos_
71   Объявляет — const uint32_t value_r = (*pos_) >> (32 - num_used_bits_);
72   Записывает в *value значение (value_l >> (32 - num_used_bits_ - remaining)) | value_r
74 Возвращает true
```

<a id="sym-421053"></a>

## draco::DirectBitDecoder::EndDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_decoder.h, строка 77 · function

```
void draco::DirectBitDecoder::EndDecoding()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-421054"></a>

## draco::DirectBitDecoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_decoder.h, строка 80 · prototype

```
void draco::DirectBitDecoder::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-421055"></a>

## draco::DirectBitEncoder::DirectBitEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_encoder.h, строка 27 · prototype

```
draco::DirectBitEncoder::DirectBitEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421056"></a>

## draco::DirectBitEncoder::~DirectBitEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_encoder.h, строка 28 · prototype

```
draco::DirectBitEncoder::~DirectBitEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421057"></a>

## draco::DirectBitEncoder::StartEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_encoder.h, строка 31 · prototype

```
void draco::DirectBitEncoder::StartEncoding()
```

Комментарий исходника

```
Must be called before any Encode* function is called.
```

<a id="sym-421058"></a>

## draco::DirectBitEncoder::EncodeBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_encoder.h, строка 34 · function

```
void draco::DirectBitEncoder::EncodeBit(bool bit)
```

AST · строки 34–44

```
35 Если (bit)
36   Обновляет local_bits_ операцией |= с 1 << (31 - num_local_bits_)
38 Операция — num_local_bits_++
39 Если (num_local_bits_ == 32)
40   Вызывает bits_.push_back(local_bits_)
41   Записывает в num_local_bits_ значение 0
42   Записывает в local_bits_ значение 0
```

<a id="sym-421059"></a>

## draco::DirectBitEncoder::EncodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_encoder.h, строка 48 · function

```
void draco::DirectBitEncoder::EncodeLeastSignificantBits32(int nbits,uint32_t value)
```

AST · строки 48–74

```
49 Вызывает DRACO_DCHECK_EQ(true, nbits <= 32)
50 Вызывает DRACO_DCHECK_EQ(true, nbits > 0)
52 Объявляет — const int remaining = 32 - num_local_bits_;
56 Записывает в value значение value << (32 - nbits)
57 Если (nbits <= remaining)
58   Записывает в value значение value >> num_local_bits_
59   Записывает в local_bits_ значение local_bits_ | value
60   Обновляет num_local_bits_ операцией += с nbits
61   Если (num_local_bits_ == 32)
62     Вызывает bits_.push_back(local_bits_)
63     Записывает в local_bits_ значение 0
64     Записывает в num_local_bits_ значение 0
66 Иначе
67   Записывает в value значение value >> (32 - nbits)
68   Записывает в num_local_bits_ значение nbits - remaining
69   Объявляет — const uint32_t value_l = value >> num_local_bits_;
70   Записывает в local_bits_ значение local_bits_ | value_l
71   Вызывает bits_.push_back(local_bits_)
72   Записывает в local_bits_ значение value << (32 - num_local_bits_)
```

<a id="sym-421060"></a>

## draco::DirectBitEncoder::EndEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_encoder.h, строка 77 · prototype

```
void draco::DirectBitEncoder::EndEncoding(EncoderBuffer * target_buffer)
```

Комментарий исходника

```
Ends the bit encoding and stores the result into the target_buffer.
```

<a id="sym-421061"></a>

## draco::DirectBitEncoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/direct_bit_encoder.h, строка 80 · prototype

```
void draco::DirectBitEncoder::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-421062"></a>

## draco::FoldedBit32Decoder::FoldedBit32Decoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_decoder.h, строка 29 · function

```
draco::FoldedBit32Decoder::FoldedBit32Decoder()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-421063"></a>

## draco::FoldedBit32Decoder::~FoldedBit32Decoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_decoder.h, строка 30 · function

```
draco::FoldedBit32Decoder::~FoldedBit32Decoder()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-421064"></a>

## draco::FoldedBit32Decoder::StartDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_decoder.h, строка 33 · function

```
bool draco::FoldedBit32Decoder::StartDecoding(DecoderBuffer * source_buffer)
```

AST · строки 33–40

```
34 Цикл — for (int i = 0; i < 32; i++)
35   Если (!folded_number_decoders_[i].StartDecoding(source_buffer))
36     Возвращает false
39 Возвращает bit_decoder_.StartDecoding(source_buffer)
```

<a id="sym-421065"></a>

## draco::FoldedBit32Decoder::DecodeNextBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_decoder.h, строка 43 · function

```
bool draco::FoldedBit32Decoder::DecodeNextBit()
```

Возвращает результат bit_decoder_.DecodeNextBit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает bit_decoder_.DecodeNextBit()
```

<a id="sym-421066"></a>

## draco::FoldedBit32Decoder::DecodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_decoder.h, строка 47 · function

```
void draco::FoldedBit32Decoder::DecodeLeastSignificantBits32(int nbits,uint32_t * value)
```

AST · строки 47–54

```
48 Объявляет — uint32_t result = 0;
49 Цикл — for (int i = 0; i < nbits; ++i)
50   Объявляет — const bool bit = folded_number_decoders_[i].DecodeNextBit();
51   Записывает в result значение (result << 1) + bit
53 Записывает в *value значение result
```

<a id="sym-421067"></a>

## draco::FoldedBit32Decoder::EndDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_decoder.h, строка 56 · function

```
void draco::FoldedBit32Decoder::EndDecoding()
```

AST · строки 56–61

```
57 Цикл — for (int i = 0; i < 32; i++)
58   Вызывает folded_number_decoders_[i].EndDecoding()
60 Вызывает bit_decoder_.EndDecoding()
```

<a id="sym-421068"></a>

## draco::FoldedBit32Decoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_decoder.h, строка 64 · function

```
void draco::FoldedBit32Decoder::Clear()
```

AST · строки 64–69

```
65 Цикл — for (int i = 0; i < 32; i++)
66   Вызывает folded_number_decoders_[i].Clear()
68 Вызывает bit_decoder_.Clear()
```

<a id="sym-421069"></a>

## draco::FoldedBit32Encoder::FoldedBit32Encoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_encoder.h, строка 35 · function

```
draco::FoldedBit32Encoder::FoldedBit32Encoder()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-421070"></a>

## draco::FoldedBit32Encoder::~FoldedBit32Encoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_encoder.h, строка 36 · function

```
draco::FoldedBit32Encoder::~FoldedBit32Encoder()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-421071"></a>

## draco::FoldedBit32Encoder::StartEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_encoder.h, строка 39 · function

```
void draco::FoldedBit32Encoder::StartEncoding()
```

AST · строки 39–44

```
40 Цикл — for (int i = 0; i < 32; i++)
41   Вызывает folded_number_encoders_[i].StartEncoding()
43 Вызывает bit_encoder_.StartEncoding()
```

<a id="sym-421072"></a>

## draco::FoldedBit32Encoder::EncodeBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_encoder.h, строка 47 · function

```
void draco::FoldedBit32Encoder::EncodeBit(bool bit)
```

Передаёт управление bit_encoder_.EncodeBit с аргументами bit. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает bit_encoder_.EncodeBit(bit)
```

<a id="sym-421073"></a>

## draco::FoldedBit32Encoder::EncodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_encoder.h, строка 51 · function

```
void draco::FoldedBit32Encoder::EncodeLeastSignificantBits32(int nbits,uint32_t value)
```

AST · строки 51–58

```
52 Объявляет — uint32_t selector = 1 << (nbits - 1);
53 Цикл — for (int i = 0; i < nbits; i++)
54   Объявляет — const bool bit = (value & selector);
55   Вызывает folded_number_encoders_[i].EncodeBit(bit)
56   Записывает в selector значение selector >> 1
```

<a id="sym-421074"></a>

## draco::FoldedBit32Encoder::EndEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_encoder.h, строка 61 · function

```
void draco::FoldedBit32Encoder::EndEncoding(EncoderBuffer * target_buffer)
```

AST · строки 61–66

```
62 Цикл — for (int i = 0; i < 32; i++)
63   Вызывает folded_number_encoders_[i].EndEncoding(target_buffer)
65 Вызывает bit_encoder_.EndEncoding(target_buffer)
```

<a id="sym-421075"></a>

## draco::FoldedBit32Encoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/folded_integer_bit_encoder.h, строка 69 · function

```
void draco::FoldedBit32Encoder::Clear()
```

AST · строки 69–74

```
70 Цикл — for (int i = 0; i < 32; i++)
71   Вызывает folded_number_encoders_[i].Clear()
73 Вызывает bit_encoder_.Clear()
```

<a id="sym-421076"></a>

## draco::RAnsBitDecoder::RAnsBitDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_decoder.h, строка 30 · prototype

```
draco::RAnsBitDecoder::RAnsBitDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421077"></a>

## draco::RAnsBitDecoder::~RAnsBitDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_decoder.h, строка 31 · prototype

```
draco::RAnsBitDecoder::~RAnsBitDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421078"></a>

## draco::RAnsBitDecoder::StartDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_decoder.h, строка 35 · prototype

```
bool draco::RAnsBitDecoder::StartDecoding(DecoderBuffer * source_buffer)
```

Комментарий исходника

```
Sets |source_buffer| as the buffer to decode bits from.
Returns false when the data is invalid.
```

<a id="sym-421079"></a>

## draco::RAnsBitDecoder::DecodeNextBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_decoder.h, строка 38 · prototype

```
bool draco::RAnsBitDecoder::DecodeNextBit()
```

Комментарий исходника

```
Decode one bit. Returns true if the bit is a 1, otherwise false.
```

<a id="sym-421080"></a>

## draco::RAnsBitDecoder::DecodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_decoder.h, строка 42 · prototype

```
void draco::RAnsBitDecoder::DecodeLeastSignificantBits32(int nbits,uint32_t * value)
```

Комментарий исходника

```
Decode the next |nbits| and return the sequence in |value|. |nbits| must be
> 0 and <= 32.
```

<a id="sym-421081"></a>

## draco::RAnsBitDecoder::EndDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_decoder.h, строка 44 · function

```
void draco::RAnsBitDecoder::EndDecoding()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-421082"></a>

## draco::RAnsBitDecoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_decoder.h, строка 47 · prototype

```
void draco::RAnsBitDecoder::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-421083"></a>

## draco::RAnsBitEncoder::RAnsBitEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_encoder.h, строка 30 · prototype

```
draco::RAnsBitEncoder::RAnsBitEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421084"></a>

## draco::RAnsBitEncoder::~RAnsBitEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_encoder.h, строка 31 · prototype

```
draco::RAnsBitEncoder::~RAnsBitEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421085"></a>

## draco::RAnsBitEncoder::StartEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_encoder.h, строка 34 · prototype

```
void draco::RAnsBitEncoder::StartEncoding()
```

Комментарий исходника

```
Must be called before any Encode* function is called.
```

<a id="sym-421086"></a>

## draco::RAnsBitEncoder::EncodeBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_encoder.h, строка 37 · prototype

```
void draco::RAnsBitEncoder::EncodeBit(bool bit)
```

Комментарий исходника

```
Encode one bit. If |bit| is true encode a 1, otherwise encode a 0.
```

<a id="sym-421087"></a>

## draco::RAnsBitEncoder::EncodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_encoder.h, строка 41 · prototype

```
void draco::RAnsBitEncoder::EncodeLeastSignificantBits32(int nbits,uint32_t value)
```

Комментарий исходника

```
Encode |nbits| of |value|, starting from the least significant bit.
|nbits| must be > 0 and <= 32.
```

<a id="sym-421088"></a>

## draco::RAnsBitEncoder::EndEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_encoder.h, строка 44 · prototype

```
void draco::RAnsBitEncoder::EndEncoding(EncoderBuffer * target_buffer)
```

Комментарий исходника

```
Ends the bit encoding and stores the result into the target_buffer.
```

<a id="sym-421089"></a>

## draco::RAnsBitEncoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/rans_bit_encoder.h, строка 47 · prototype

```
void draco::RAnsBitEncoder::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-421090"></a>

## draco::SymbolBitDecoder::StartDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/symbol_bit_decoder.h, строка 17 · prototype

```
bool draco::SymbolBitDecoder::StartDecoding(DecoderBuffer * source_buffer)
```

Комментарий исходника

```
Sets |source_buffer| as the buffer to decode bits from.
```

<a id="sym-421091"></a>

## draco::SymbolBitDecoder::DecodeNextBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/symbol_bit_decoder.h, строка 20 · prototype

```
bool draco::SymbolBitDecoder::DecodeNextBit()
```

Комментарий исходника

```
Decode one bit. Returns true if the bit is a 1, otherwise false.
```

<a id="sym-421092"></a>

## draco::SymbolBitDecoder::DecodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/symbol_bit_decoder.h, строка 24 · prototype

```
void draco::SymbolBitDecoder::DecodeLeastSignificantBits32(int nbits,uint32_t * value)
```

Комментарий исходника

```
Decode the next |nbits| and return the sequence in |value|. |nbits| must be
> 0 and <= 32.
```

<a id="sym-421093"></a>

## draco::SymbolBitDecoder::EndDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/symbol_bit_decoder.h, строка 26 · function

```
void draco::SymbolBitDecoder::EndDecoding()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает Clear()
```

<a id="sym-421094"></a>

## draco::SymbolBitDecoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/symbol_bit_decoder.h, строка 29 · prototype

```
void draco::SymbolBitDecoder::Clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 26](symbols-0422.md#sym-421093)

<a id="sym-421095"></a>

## draco::SymbolBitEncoder::StartEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/symbol_bit_encoder.h, строка 17 · function

```
void draco::SymbolBitEncoder::StartEncoding()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–17

```
17 Вызывает Clear()
```

<a id="sym-421096"></a>

## draco::SymbolBitEncoder::EncodeBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/symbol_bit_encoder.h, строка 20 · function

```
void draco::SymbolBitEncoder::EncodeBit(bool bit)
```

Передаёт управление EncodeLeastSignificantBits32 с аргументами 1, bit ? 1 : 0. Сам вызов записан как отдельная инструкция.

AST · строки 20–20

```
20 Вызывает EncodeLeastSignificantBits32(1, bit ? 1 : 0)
```

<a id="sym-421097"></a>

## draco::SymbolBitEncoder::EncodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/symbol_bit_encoder.h, строка 23 · prototype

```
void draco::SymbolBitEncoder::EncodeLeastSignificantBits32(int nbits,uint32_t value)
```

Комментарий исходника

```
Encode |nbits| LSBs of |value| as a symbol. |nbits| must be > 0 and <= 32.
```

<a id="sym-421098"></a>

## draco::SymbolBitEncoder::EndEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/symbol_bit_encoder.h, строка 26 · prototype

```
void draco::SymbolBitEncoder::EndEncoding(EncoderBuffer * target_buffer)
```

Комментарий исходника

```
Ends the bit encoding and stores the result into the target_buffer.
```

<a id="sym-421099"></a>

## draco::SymbolBitEncoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/bit_coders/symbol_bit_encoder.h, строка 29 · prototype

```
void draco::SymbolBitEncoder::Clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 17](symbols-0422.md#sym-421095)

<a id="sym-421100"></a>

## draco::DracoOptions::GetAttributeInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 60 · prototype

```
int draco::DracoOptions::GetAttributeInt(const AttributeKey & att_key,const std::string & name,int default_val) const
```

Комментарий исходника

```
Get an option for a specific attribute key. If the option is not found in
an attribute specific storage, the implementation will return a global
option of the given name (if available). If the option is not found, the
provided default value |default_val| is returned instead.
```

<a id="sym-421101"></a>

## draco::DracoOptions::SetAttributeInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 64 · prototype

```
void draco::DracoOptions::SetAttributeInt(const AttributeKey & att_key,const std::string & name,int val)
```

Комментарий исходника

```
Sets an option for a specific attribute key.
```

<a id="sym-421102"></a>

## draco::DracoOptions::GetAttributeFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 67 · prototype

```
float draco::DracoOptions::GetAttributeFloat(const AttributeKey & att_key,const std::string & name,float default_val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421103"></a>

## draco::DracoOptions::SetAttributeFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 69 · prototype

```
void draco::DracoOptions::SetAttributeFloat(const AttributeKey & att_key,const std::string & name,float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-421104"></a>

## draco::DracoOptions::GetAttributeBool

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 71 · prototype

```
bool draco::DracoOptions::GetAttributeBool(const AttributeKey & att_key,const std::string & name,bool default_val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421105"></a>

## draco::DracoOptions::SetAttributeBool

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 73 · prototype

```
void draco::DracoOptions::SetAttributeBool(const AttributeKey & att_key,const std::string & name,bool val)
```

Реализация для этой записи пока не установлена.

<a id="sym-421106"></a>

## draco::DracoOptions::GetAttributeVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 76 · prototype

```
bool draco::DracoOptions::GetAttributeVector(const AttributeKey & att_key,const std::string & name,int num_dims,DataTypeT * val) const
```

[Разбор связанной реализации](symbols-0422.md#sym-421131)

<a id="sym-421107"></a>

## draco::DracoOptions::SetAttributeVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 79 · prototype

```
void draco::DracoOptions::SetAttributeVector(const AttributeKey & att_key,const std::string & name,int num_dims,const DataTypeT * val)
```

[Разбор связанной реализации](symbols-0422.md#sym-421132)

<a id="sym-421108"></a>

## draco::DracoOptions::IsAttributeOptionSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 82 · prototype

```
bool draco::DracoOptions::IsAttributeOptionSet(const AttributeKey & att_key,const std::string & name) const
```

[Разбор связанной реализации](symbols-0422.md#sym-421133)

<a id="sym-421109"></a>

## draco::DracoOptions::GetGlobalInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 86 · function

```
int draco::DracoOptions::GetGlobalInt(const std::string & name,int default_val) const
```

Возвращает результат global_options_.GetInt с аргументами name, default_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает global_options_.GetInt(name, default_val)
```

<a id="sym-421110"></a>

## draco::DracoOptions::SetGlobalInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 89 · function

```
void draco::DracoOptions::SetGlobalInt(const std::string & name,int val)
```

Передаёт управление global_options_.SetInt с аргументами name, val. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает global_options_.SetInt(name, val)
```

<a id="sym-421111"></a>

## draco::DracoOptions::GetGlobalFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 92 · function

```
float draco::DracoOptions::GetGlobalFloat(const std::string & name,float default_val) const
```

Возвращает результат global_options_.GetFloat с аргументами name, default_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает global_options_.GetFloat(name, default_val)
```

<a id="sym-421112"></a>

## draco::DracoOptions::SetGlobalFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 95 · function

```
void draco::DracoOptions::SetGlobalFloat(const std::string & name,float val)
```

Передаёт управление global_options_.SetFloat с аргументами name, val. Сам вызов записан как отдельная инструкция.

AST · строки 95–97

```
96 Вызывает global_options_.SetFloat(name, val)
```

<a id="sym-421113"></a>

## draco::DracoOptions::GetGlobalBool

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 98 · function

```
bool draco::DracoOptions::GetGlobalBool(const std::string & name,bool default_val) const
```

Возвращает результат global_options_.GetBool с аргументами name, default_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает global_options_.GetBool(name, default_val)
```

<a id="sym-421114"></a>

## draco::DracoOptions::SetGlobalBool

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 101 · function

```
void draco::DracoOptions::SetGlobalBool(const std::string & name,bool val)
```

Передаёт управление global_options_.SetBool с аргументами name, val. Сам вызов записан как отдельная инструкция.

AST · строки 101–103

```
102 Вызывает global_options_.SetBool(name, val)
```

<a id="sym-421115"></a>

## draco::DracoOptions::GetGlobalVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 105 · function

```
bool draco::DracoOptions::GetGlobalVector(const std::string & name,int num_dims,DataTypeT * val) const
```

Возвращает результат global_options_.GetVector с аргументами name, num_dims, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает global_options_.GetVector(name, num_dims, val)
```

<a id="sym-421116"></a>

## draco::DracoOptions::SetGlobalVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 110 · function

```
void draco::DracoOptions::SetGlobalVector(const std::string & name,int num_dims,const DataTypeT * val)
```

Передаёт управление global_options_.SetVector с аргументами name, val, num_dims. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает global_options_.SetVector(name, val, num_dims)
```

<a id="sym-421117"></a>

## draco::DracoOptions::IsGlobalOptionSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 114 · function

```
bool draco::DracoOptions::IsGlobalOptionSet(const std::string & name) const
```

Возвращает результат global_options_.IsOptionSet с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает global_options_.IsOptionSet(name)
```

<a id="sym-421118"></a>

## draco::DracoOptions::SetAttributeOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 119 · prototype

```
void draco::DracoOptions::SetAttributeOptions(const AttributeKey & att_key,const Options & options)
```

[Разбор связанной реализации](symbols-0422.md#sym-421134)

Комментарий исходника

```
Sets or replaces attribute options with the provided |options|.
```

<a id="sym-421119"></a>

## draco::DracoOptions::SetGlobalOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 120 · function

```
void draco::DracoOptions::SetGlobalOptions(const Options & options)
```

Выполняет присваивание global_options_ из options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в global_options_ значение options
```

<a id="sym-421120"></a>

## draco::DracoOptions::FindAttributeOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 123 · prototype

```
const Options * draco::DracoOptions::FindAttributeOptions(const AttributeKeyT & att_key) const
```

[Разбор связанной реализации](symbols-0422.md#sym-421123)

Комментарий исходника

```
Returns |Options| instance for the specified options class if it exists.
```

<a id="sym-421121"></a>

## draco::DracoOptions::GetGlobalOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 124 · function

```
const Options & draco::DracoOptions::GetGlobalOptions() const
```

Границы Ctags · строки 124–124

```
124 Возвращает global_options_
```

<a id="sym-421122"></a>

## draco::DracoOptions::GetAttributeOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 127 · prototype

```
Options * draco::DracoOptions::GetAttributeOptions(const AttributeKeyT & att_key)
```

[Разбор связанной реализации](symbols-0422.md#sym-421124)

<a id="sym-421123"></a>

## draco::DracoOptions::FindAttributeOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 136 · function

```
const Options * draco::DracoOptions::FindAttributeOptions(const AttributeKeyT & att_key) const
```

AST · строки 136–143

```
138 Объявляет — auto it = attribute_options_.find(att_key);
139 Если (it == attribute_options_.end())
140   Возвращает nullptr
142 Возвращает &it->second
```

<a id="sym-421124"></a>

## draco::DracoOptions::GetAttributeOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 146 · function

```
Options * draco::DracoOptions::GetAttributeOptions(const AttributeKeyT & att_key)
```

AST · строки 146–155

```
148 Объявляет — auto it = attribute_options_.find(att_key);
149 Если (it != attribute_options_.end())
150   Возвращает &it->second
152 Объявляет — Options new_options;
153 Записывает в it значение attribute_options_.insert(std::make_pair(att_key, new_options)).first
154 Возвращает &it->second
```

<a id="sym-421125"></a>

## draco::DracoOptions::GetAttributeInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 158 · function

```
int draco::DracoOptions::GetAttributeInt(const AttributeKeyT & att_key,const std::string & name,int default_val) const
```

AST · строки 158–166

```
161 Объявляет — const Options *const att_options = FindAttributeOptions(att_key);
162 Если (att_options && att_options->IsOptionSet(name))
163   Возвращает att_options->GetInt(name, default_val)
165 Возвращает global_options_.GetInt(name, default_val)
```

<a id="sym-421126"></a>

## draco::DracoOptions::SetAttributeInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 169 · function

```
void draco::DracoOptions::SetAttributeInt(const AttributeKeyT & att_key,const std::string & name,int val)
```

AST · строки 169–173

```
172 Вызывает GetAttributeOptions(att_key)->SetInt(name, val)
```

<a id="sym-421127"></a>

## draco::DracoOptions::GetAttributeFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 176 · function

```
float draco::DracoOptions::GetAttributeFloat(const AttributeKeyT & att_key,const std::string & name,float default_val) const
```

AST · строки 176–184

```
179 Объявляет — const Options *const att_options = FindAttributeOptions(att_key);
180 Если (att_options && att_options->IsOptionSet(name))
181   Возвращает att_options->GetFloat(name, default_val)
183 Возвращает global_options_.GetFloat(name, default_val)
```

<a id="sym-421128"></a>

## draco::DracoOptions::SetAttributeFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 187 · function

```
void draco::DracoOptions::SetAttributeFloat(const AttributeKeyT & att_key,const std::string & name,float val)
```

AST · строки 187–190

```
189 Вызывает GetAttributeOptions(att_key)->SetFloat(name, val)
```

<a id="sym-421129"></a>

## draco::DracoOptions::GetAttributeBool

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 193 · function

```
bool draco::DracoOptions::GetAttributeBool(const AttributeKeyT & att_key,const std::string & name,bool default_val) const
```

AST · строки 193–201

```
196 Объявляет — const Options *const att_options = FindAttributeOptions(att_key);
197 Если (att_options && att_options->IsOptionSet(name))
198   Возвращает att_options->GetBool(name, default_val)
200 Возвращает global_options_.GetBool(name, default_val)
```

<a id="sym-421130"></a>

## draco::DracoOptions::SetAttributeBool

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 204 · function

```
void draco::DracoOptions::SetAttributeBool(const AttributeKeyT & att_key,const std::string & name,bool val)
```

AST · строки 204–208

```
207 Вызывает GetAttributeOptions(att_key)->SetBool(name, val)
```

<a id="sym-421131"></a>

## draco::DracoOptions::GetAttributeVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 212 · function

```
bool draco::DracoOptions::GetAttributeVector(const AttributeKey & att_key,const std::string & name,int num_dims,DataTypeT * val) const
```

AST · строки 212–220

```
215 Объявляет — const Options *const att_options = FindAttributeOptions(att_key);
216 Если (att_options && att_options->IsOptionSet(name))
217   Возвращает att_options->GetVector(name, num_dims, val)
219 Возвращает global_options_.GetVector(name, num_dims, val)
```

<a id="sym-421132"></a>

## draco::DracoOptions::SetAttributeVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 224 · function

```
void draco::DracoOptions::SetAttributeVector(const AttributeKey & att_key,const std::string & name,int num_dims,const DataTypeT * val)
```

AST · строки 224–228

```
227 Вызывает GetAttributeOptions(att_key)->SetVector(name, val, num_dims)
```

<a id="sym-421133"></a>

## draco::DracoOptions::IsAttributeOptionSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 231 · function

```
bool draco::DracoOptions::IsAttributeOptionSet(const AttributeKey & att_key,const std::string & name) const
```

AST · строки 231–238

```
233 Объявляет — const Options *const att_options = FindAttributeOptions(att_key);
234 Если (att_options)
235   Возвращает att_options->IsOptionSet(name)
237 Возвращает global_options_.IsOptionSet(name)
```

<a id="sym-421134"></a>

## draco::DracoOptions::SetAttributeOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/draco_options.h, строка 241 · function

```
void draco::DracoOptions::SetAttributeOptions(const AttributeKey & att_key,const Options & options)
```

AST · строки 241–245

```
243 Объявляет — Options *att_options = GetAttributeOptions(att_key);
244 Записывает в *att_options значение options
```

<a id="sym-421135"></a>

## draco::EncoderOptionsBase::CreateDefaultOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 31 · function

```
EncoderOptionsBase draco::EncoderOptionsBase::CreateDefaultOptions()
```

AST · строки 31–40

```
32 Объявляет — EncoderOptionsBase options;
33 Ветка препроцессора — #ifdef DRACO_STANDARD_EDGEBREAKER_SUPPORTED
34   Вызывает options.SetSupportedFeature(features::kEdgebreaker, true)
36 Ветка препроцессора — #ifdef DRACO_PREDICTIVE_EDGEBREAKER_SUPPORTED
37   Вызывает options.SetSupportedFeature(features::kPredictiveEdgebreaker, true)
39 Возвращает options
```

<a id="sym-421136"></a>

## draco::EncoderOptionsBase::CreateEmptyOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 41 · function

```
EncoderOptionsBase draco::EncoderOptionsBase::CreateEmptyOptions()
```

Возвращает результат EncoderOptionsBase без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–43

```
42 Возвращает EncoderOptionsBase()
```

<a id="sym-421137"></a>

## draco::EncoderOptionsBase::GetEncodingSpeed

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 46 · function

```
int draco::EncoderOptionsBase::GetEncodingSpeed() const
```

Возвращает результат this->GetGlobalInt с аргументами "encoding_speed", 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–48

```
47 Возвращает this->GetGlobalInt("encoding_speed", 5)
```

<a id="sym-421138"></a>

## draco::EncoderOptionsBase::GetDecodingSpeed

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 49 · function

```
int draco::EncoderOptionsBase::GetDecodingSpeed() const
```

Возвращает результат this->GetGlobalInt с аргументами "decoding_speed", 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–51

```
50 Возвращает this->GetGlobalInt("decoding_speed", 5)
```

<a id="sym-421139"></a>

## draco::EncoderOptionsBase::GetSpeed

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 54 · function

```
int draco::EncoderOptionsBase::GetSpeed() const
```

AST · строки 54–62

```
55 Объявляет — const int encoding_speed = this->GetGlobalInt("encoding_speed", -1);
56 Объявляет — const int decoding_speed = this->GetGlobalInt("decoding_speed", -1);
57 Объявляет — const int max_speed = std::max(encoding_speed, decoding_speed);
58 Если (max_speed == -1)
59   Возвращает 5
61 Возвращает max_speed
```

<a id="sym-421140"></a>

## draco::EncoderOptionsBase::SetSpeed

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 64 · function

```
void draco::EncoderOptionsBase::SetSpeed(int encoding_speed,int decoding_speed)
```

AST · строки 64–67

```
65 Вызывает this->SetGlobalInt("encoding_speed", encoding_speed)
66 Вызывает this->SetGlobalInt("decoding_speed", decoding_speed)
```

<a id="sym-421141"></a>

## draco::EncoderOptionsBase::IsSpeedSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 68 · function

```
bool draco::EncoderOptionsBase::IsSpeedSet() const
```

AST · строки 68–71

```
69 Возвращает this->IsGlobalOptionSet("encoding_speed") || this->IsGlobalOptionSet("decoding_speed")
```

<a id="sym-421142"></a>

## draco::EncoderOptionsBase::SetSupportedFeature

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 76 · function

```
void draco::EncoderOptionsBase::SetSupportedFeature(const std::string & name,bool supported)
```

Передаёт управление feature_options_.SetBool с аргументами name, supported. Сам вызов записан как отдельная инструкция.

AST · строки 76–78

```
77 Вызывает feature_options_.SetBool(name, supported)
```

<a id="sym-421143"></a>

## draco::EncoderOptionsBase::IsFeatureSupported

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 79 · function

```
bool draco::EncoderOptionsBase::IsFeatureSupported(const std::string & name) const
```

Возвращает результат feature_options_.GetBool с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает feature_options_.GetBool(name)
```

<a id="sym-421144"></a>

## draco::EncoderOptionsBase::SetFeatureOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 83 · function

```
void draco::EncoderOptionsBase::SetFeatureOptions(const Options & options)
```

Выполняет присваивание feature_options_ из options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в feature_options_ значение options
```

<a id="sym-421145"></a>

## draco::EncoderOptionsBase::GetFeaturelOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 84 · function

```
const Options & draco::EncoderOptionsBase::GetFeaturelOptions() const
```

Границы Ctags · строки 84–84

```
84 Возвращает feature_options_
```

<a id="sym-421146"></a>

## draco::EncoderOptionsBase::EncoderOptionsBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/config/encoder_options.h, строка 89 · function

```
draco::EncoderOptionsBase::EncoderOptionsBase()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-421147"></a>

## draco::Decoder::GetEncodedGeometryType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/decode.h, строка 36 · prototype

```
StatusOr<EncodedGeometryType> draco::Decoder::GetEncodedGeometryType(DecoderBuffer * in_buffer)
```

Комментарий исходника

```
Returns the geometry type encoded in the input |in_buffer|.
The return value is one of POINT_CLOUD, MESH or INVALID_GEOMETRY in case
the input data is invalid.
The decoded geometry type can be used to choose an appropriate decoding
function for a given geometry type (see below).
```

<a id="sym-421148"></a>

## draco::Decoder::DecodePointCloudFromBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/decode.h, строка 43 · prototype

```
StatusOr<std::unique_ptr<PointCloud>> draco::Decoder::DecodePointCloudFromBuffer(DecoderBuffer * in_buffer)
```

Комментарий исходника

```
Decodes point cloud from the provided buffer. The buffer must be filled
with data that was encoded with either the EncodePointCloudToBuffer or
EncodeMeshToBuffer methods in encode.h. In case the input buffer contains
mesh, the returned instance can be down-casted to Mesh.
```

<a id="sym-421149"></a>

## draco::Decoder::DecodeMeshFromBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/decode.h, строка 50 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::Decoder::DecodeMeshFromBuffer(DecoderBuffer * in_buffer)
```

Комментарий исходника

```
Decodes a triangular mesh from the provided buffer. The mesh must be filled
with data that was encoded using the EncodeMeshToBuffer method in encode.h.
The function will return nullptr in case the input is invalid or if it was
encoded with the EncodePointCloudToBuffer method.
```

<a id="sym-421150"></a>

## draco::Decoder::DecodeBufferToGeometry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/decode.h, строка 57 · prototype

```
Status draco::Decoder::DecodeBufferToGeometry(DecoderBuffer * in_buffer,PointCloud * out_geometry)
```

Комментарий исходника

```
Decodes the buffer into a provided geometry. If the geometry is
incompatible with the encoded data. For example, when |out_geometry| is
draco::Mesh while the data contains a point cloud, the function will return
an error status.
```

<a id="sym-421151"></a>

## draco::Decoder::DecodeBufferToGeometry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/decode.h, строка 59 · prototype

```
Status draco::Decoder::DecodeBufferToGeometry(DecoderBuffer * in_buffer,Mesh * out_geometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-421152"></a>

## draco::Decoder::SetSkipAttributeTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/decode.h, строка 68 · prototype

```
void draco::Decoder::SetSkipAttributeTransform(GeometryAttribute::Type att_type)
```

Комментарий исходника

```
When set, the decoder is going to skip attribute transform for a given
attribute type. For example for quantized attributes, the decoder would
skip the dequantization step and the returned geometry would contain an
attribute with quantized values. The attribute would also contain an
instance of AttributeTransform class that is used to describe the skipped
transform, including all parameters that are needed to perform the
transform manually.
```

<a id="sym-421153"></a>

## draco::Decoder::options

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/decode.h, строка 72 · function

```
DecoderOptions * draco::Decoder::options()
```

Применяет унарный оператор & к options_ и возвращает результат.

AST · строки 72–72

```
72 Возвращает &options_
```

<a id="sym-421154"></a>

## draco::SpatialQuantizationOptions::SpatialQuantizationOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 38 · prototype

```
draco::SpatialQuantizationOptions::SpatialQuantizationOptions(int quantization_bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-421155"></a>

## draco::SpatialQuantizationOptions::SetQuantizationBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 44 · prototype

```
void draco::SpatialQuantizationOptions::SetQuantizationBits(int quantization_bits)
```

Комментарий исходника

```
Sets quantization bits that are going to be used for the compressed
geometry. If the geometry is a scene, the same number of quantization bits
is going to be applied to each mesh of the scene. Quantized values are
going to be distributed within the bounds of individual meshes.
```

<a id="sym-421156"></a>

## draco::SpatialQuantizationOptions::AreQuantizationBitsDefined

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 50 · prototype

```
bool draco::SpatialQuantizationOptions::AreQuantizationBitsDefined() const
```

Комментарий исходника

```
If this returns true, quantization_bits() should be used to get the
desired number of quantization bits for compression. Otherwise the grid
mode is selected and spacing() should be used to get the desired grid
spacing.
```

<a id="sym-421157"></a>

## draco::SpatialQuantizationOptions::quantization_bits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 51 · function

```
const int draco::SpatialQuantizationOptions::quantization_bits() const
```

AST · строки 51–51

```
51 Возвращает quantization_bits_
```

<a id="sym-421158"></a>

## draco::SpatialQuantizationOptions::SetGrid

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 58 · prototype

```
SpatialQuantizationOptions & draco::SpatialQuantizationOptions::SetGrid(float spacing)
```

Комментарий исходника

```
Defines quantization grid used for the compressed geometry. All vertices
are going to be snapped to the nearest grid vertex that corresponds to an
integer quantized position. |spacing| defines the distance between two grid
vertices. E.g. a grid with |spacing| = 10 would have grid vertices at
locations {10 * i, 10 * j, 10 * k} where i, j, k are integer numbers.
```

<a id="sym-421159"></a>

## draco::SpatialQuantizationOptions::spacing

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 60 · function

```
const float draco::SpatialQuantizationOptions::spacing() const
```

AST · строки 60–60

```
60 Возвращает spacing_
```

<a id="sym-421160"></a>

## draco::SpatialQuantizationOptions::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 62 · prototype

```
bool draco::SpatialQuantizationOptions::operator ==(const SpatialQuantizationOptions & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421161"></a>

## draco::DracoCompressionOptions::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 84 · function

```
bool draco::DracoCompressionOptions::operator ==(const DracoCompressionOptions & other) const
```

AST · строки 84–95

```
85 Возвращает compression_level == other.compression_level && quantization_position == other.quantization_position && quantization_bits_normal == other.quantization_bits_normal && quantization_bits_tex_coord == other.quantization_bits_tex_coord && quantization_bits_color == other.quantization_bits_color && quantization_bits_generic == other.quantization_bits_generic && quantization_bits_tangent == other.quantization_bits_tangent && quantization_bits_weight == other.quantization_bits_weight && find_non_degenerate_texture_quantization == other.find_non_degenerate_texture_quantization
```

<a id="sym-421162"></a>

## draco::DracoCompressionOptions::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 97 · function

```
bool draco::DracoCompressionOptions::operator !=(const DracoCompressionOptions & other) const
```

AST · строки 97–99

```
98 Возвращает !(*this == other)
```

<a id="sym-421163"></a>

## draco::DracoCompressionOptions::Check

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 101 · function

```
Status draco::DracoCompressionOptions::Check() const
```

AST · строки 101–126

```
102 Вызывает DRACO_RETURN_IF_ERROR( Validate("Compression level", compression_level, 0, 10))
104 Если (quantization_position.AreQuantizationBitsDefined())
105   Вызывает DRACO_RETURN_IF_ERROR(Validate("Position quantization", quantization_position.quantization_bits(), 0, 30))
108 Иначе
109   Если (quantization_position.spacing() <= 0.f)
110     Возвращает ErrorStatus("Position quantization spacing is invalid.")
113 Вызывает DRACO_RETURN_IF_ERROR( Validate("Normals quantization", quantization_bits_normal, 0, 30))
115 Вызывает DRACO_RETURN_IF_ERROR( Validate("Tex coord quantization", quantization_bits_tex_coord, 0, 30))
117 Вызывает DRACO_RETURN_IF_ERROR( Validate("Color quantization", quantization_bits_color, 0, 30))
119 Вызывает DRACO_RETURN_IF_ERROR( Validate("Generic quantization", quantization_bits_generic, 0, 30))
121 Вызывает DRACO_RETURN_IF_ERROR( Validate("Tangent quantization", quantization_bits_tangent, 0, 30))
123 Вызывает DRACO_RETURN_IF_ERROR( Validate("Weights quantization", quantization_bits_weight, 0, 30))
125 Возвращает OkStatus()
```

<a id="sym-421164"></a>

## draco::DracoCompressionOptions::Validate

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/draco_compression_options.h, строка 128 · function

```
Status draco::DracoCompressionOptions::Validate(const std::string & name,int value,int min,int max)
```

AST · строки 128–135

```
129 Если (value < min || value > max)
130   Объявляет — const std::string range = "[" + std::to_string(min) + "-" + std::to_string(max) + "].";
132   Возвращает Status(Status::DRACO_ERROR, name + " is out of range " + range)
134 Возвращает OkStatus()
```

<a id="sym-421165"></a>

## draco::Encoder::Encoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 40 · prototype

```
draco::Encoder::Encoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421166"></a>

## draco::Encoder::~Encoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 41 · function

```
draco::Encoder::~Encoder()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-421167"></a>

## draco::Encoder::EncodePointCloudToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 44 · prototype

```
Status draco::Encoder::EncodePointCloudToBuffer(const PointCloud & pc,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes a point cloud to the provided buffer.
```

<a id="sym-421168"></a>

## draco::Encoder::EncodeMeshToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 48 · prototype

```
Status draco::Encoder::EncodeMeshToBuffer(const Mesh & m,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes a mesh to the provided buffer.
```

<a id="sym-421169"></a>

## draco::Encoder::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 53 · prototype

```
void draco::Encoder::Reset(const EncoderOptionsBase<GeometryAttribute::Type> & options)
```

Комментарий исходника

```
Set encoder options used during the geometry encoding. Note that this call
overwrites any modifications to the options done with the functions below,
i.e., it resets the encoder.
```

<a id="sym-421170"></a>

## draco::Encoder::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 54 · prototype

```
void draco::Encoder::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-421171"></a>

## draco::Encoder::SetSpeedOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 70 · prototype

```
void draco::Encoder::SetSpeedOptions(int encoding_speed,int decoding_speed)
```

Комментарий исходника

```
Sets the desired encoding and decoding speed for the given options.

0 = slowest speed, but the best compression.
10 = fastest, but the worst compression.
-1 = undefined.

Note that both speed options affect the encoder choice of used methods and
algorithms. For example, a requirement for fast decoding may prevent the
encoder from using the best compression methods even if the encoding speed
is set to 0. In general, the faster of the two options limits the choice of
features that can be used by the encoder. Additionally, setting
|decoding_speed| to be faster than the |encoding_speed| may allow the
encoder to choose the optimal method out of the available features for the
given |decoding_speed|.
```

<a id="sym-421172"></a>

## draco::Encoder::SetAttributeQuantization

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 76 · prototype

```
void draco::Encoder::SetAttributeQuantization(GeometryAttribute::Type type,int quantization_bits)
```

Комментарий исходника

```
Sets the quantization compression options for a named attribute. The
attribute values will be quantized in a box defined by the maximum extent
of the attribute values. I.e., the actual precision of this option depends
on the scale of the attribute values.
```

<a id="sym-421173"></a>

## draco::Encoder::SetAttributeExplicitQuantization

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 83 · prototype

```
void draco::Encoder::SetAttributeExplicitQuantization(GeometryAttribute::Type type,int quantization_bits,int num_dims,const float * origin,float range)
```

Комментарий исходника

```
Sets the explicit quantization compression for a named attribute. The
attribute values will be quantized in a coordinate system defined by the
provided origin and range (the input values should be within interval:
<origin, origin + range>).
```

<a id="sym-421174"></a>

## draco::Encoder::SetAttributePredictionScheme

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 109 · prototype

```
Status draco::Encoder::SetAttributePredictionScheme(GeometryAttribute::Type type,int prediction_scheme_method)
```

Комментарий исходника

```
Sets the desired prediction method for a given attribute. By default,
prediction scheme is selected automatically by the encoder using other
provided options (such as speed) and input geometry type (mesh, point
cloud). This function should be called only when a specific prediction is
preferred (e.g., when it is known that the encoder would select a less
optimal prediction for the given input data).

|prediction_scheme_method| should be one of the entries defined in
compression/config/compression_shared.h :

PREDICTION_NONE - use no prediction.
PREDICTION_DIFFERENCE - delta coding
MESH_PREDICTION_PARALLELOGRAM - parallelogram prediction for meshes.
MESH_PREDICTION_CONSTRAINED_PARALLELOGRAM
- better and more costly version of the parallelogram prediction.
MESH_PREDICTION_TEX_COORDS_PORTABLE
- specialized predictor for tex coordinates.
MESH_PREDICTION_GEOMETRIC_NORMAL
- specialized predictor for normal coordinates.

Note that in case the desired prediction cannot be used, the default
prediction will be automatically used instead.
```

<a id="sym-421175"></a>

## draco::Encoder::SetEncodingMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 130 · prototype

```
void draco::Encoder::SetEncodingMethod(int encoding_method)
```

Комментарий исходника

```
Sets the desired encoding method for a given geometry. By default, encoding
method is selected based on the properties of the input geometry and based
on the other options selected in the used EncoderOptions (such as desired
encoding and decoding speed). This function should be called only when a
specific method is required.

|encoding_method| can be one of the values defined in
compression/config/compression_shared.h based on the type of the input
geometry that is going to be encoded. For point clouds, allowed entries are
POINT_CLOUD_SEQUENTIAL_ENCODING
POINT_CLOUD_KD_TREE_ENCODING

For meshes the input can be
MESH_SEQUENTIAL_ENCODING
MESH_EDGEBREAKER_ENCODING

If the selected method cannot be used for the given input, the subsequent
call of EncodePointCloudToBuffer or EncodeMeshToBuffer is going to fail.
```

<a id="sym-421176"></a>

## draco::Encoder::CreateExpertEncoderOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode.h, строка 134 · prototype

```
EncoderOptions draco::Encoder::CreateExpertEncoderOptions(const PointCloud & pc) const
```

Комментарий исходника

```
Creates encoder options for the expert encoder used during the actual
encoding.
```

<a id="sym-421177"></a>

## draco::EncoderBase::EncoderBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 32 · function

```
draco::EncoderBase::EncoderBase()
```

AST · строки 32–35

```
33 Инициализирует — : options_(EncoderOptionsT::CreateDefaultOptions()), num_encoded_points_(0), num_encoded_faces_(0)
35 Пустое тело функции.
```

<a id="sym-421178"></a>

## draco::EncoderBase::~EncoderBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 36 · function

```
draco::EncoderBase::~EncoderBase()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-421179"></a>

## draco::EncoderBase::options

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 38 · function

```
const EncoderOptionsT & draco::EncoderBase::options() const
```

Границы Ctags · строки 38–38

```
38 Возвращает options_
```

<a id="sym-421180"></a>

## draco::EncoderBase::options

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 39 · function

```
EncoderOptionsT & draco::EncoderBase::options()
```

Границы Ctags · строки 39–39

```
39 Возвращает options_
```

<a id="sym-421181"></a>

## draco::EncoderBase::SetTrackEncodedProperties

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 44 · prototype

```
void draco::EncoderBase::SetTrackEncodedProperties(bool flag)
```

[Разбор связанной реализации](symbols-0422.md#sym-421192)

Комментарий исходника

```
If enabled, it tells the encoder to keep track of the number of encoded
points and faces (default = false).
Note that this can slow down encoding for certain encoders.
```

<a id="sym-421182"></a>

## draco::EncoderBase::num_encoded_points

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 48 · function

```
size_t draco::EncoderBase::num_encoded_points() const
```

AST · строки 48–48

```
48 Возвращает num_encoded_points_
```

<a id="sym-421183"></a>

## draco::EncoderBase::num_encoded_faces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 49 · function

```
size_t draco::EncoderBase::num_encoded_faces() const
```

AST · строки 49–49

```
49 Возвращает num_encoded_faces_
```

<a id="sym-421184"></a>

## draco::EncoderBase::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 52 · function

```
void draco::EncoderBase::Reset(const EncoderOptionsT & options)
```

Выполняет присваивание options_ из options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в options_ значение options
```

<a id="sym-421185"></a>

## draco::EncoderBase::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 54 · function

```
void draco::EncoderBase::Reset()
```

AST · строки 54–54

```
54 Записывает в options_ значение EncoderOptionsT::CreateDefaultOptions()
```

<a id="sym-421186"></a>

## draco::EncoderBase::SetSpeedOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 56 · function

```
void draco::EncoderBase::SetSpeedOptions(int encoding_speed,int decoding_speed)
```

Передаёт управление options_.SetSpeed с аргументами encoding_speed, decoding_speed. Сам вызов записан как отдельная инструкция.

AST · строки 56–58

```
57 Вызывает options_.SetSpeed(encoding_speed, decoding_speed)
```

<a id="sym-421187"></a>

## draco::EncoderBase::SetEncodingMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 60 · function

```
void draco::EncoderBase::SetEncodingMethod(int encoding_method)
```

Передаёт управление options_.SetGlobalInt с аргументами "encoding_method", encoding_method. Сам вызов записан как отдельная инструкция.

AST · строки 60–62

```
61 Вызывает options_.SetGlobalInt("encoding_method", encoding_method)
```

<a id="sym-421188"></a>

## draco::EncoderBase::SetEncodingSubmethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 64 · function

```
void draco::EncoderBase::SetEncodingSubmethod(int encoding_submethod)
```

Передаёт управление options_.SetGlobalInt с аргументами "encoding_submethod", encoding_submethod. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает options_.SetGlobalInt("encoding_submethod", encoding_submethod)
```

<a id="sym-421189"></a>

## draco::EncoderBase::CheckPredictionScheme

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 68 · function

```
Status draco::EncoderBase::CheckPredictionScheme(GeometryAttribute::Type att_type,int prediction_scheme) const
```

AST · строки 68–110

```
71 Если (prediction_scheme < PREDICTION_NONE)
72   Возвращает Status(Status::DRACO_ERROR, "Invalid prediction scheme requested.")
75 Если (prediction_scheme >= NUM_PREDICTION_SCHEMES)
76   Возвращает Status(Status::DRACO_ERROR, "Invalid prediction scheme requested.")
80 Если (prediction_scheme == MESH_PREDICTION_TEX_COORDS_DEPRECATED)
81   Возвращает Status(Status::DRACO_ERROR, "MESH_PREDICTION_TEX_COORDS_DEPRECATED is deprecated.")
84 Если (prediction_scheme == MESH_PREDICTION_MULTI_PARALLELOGRAM)
85   Возвращает Status(Status::DRACO_ERROR, "MESH_PREDICTION_MULTI_PARALLELOGRAM is deprecated.")
89 Если (prediction_scheme == MESH_PREDICTION_TEX_COORDS_PORTABLE)
90   Если (att_type != GeometryAttribute::TEX_COORD)
91     Возвращает Status(Status::DRACO_ERROR, "Invalid prediction scheme for attribute type.")
95 Если (prediction_scheme == MESH_PREDICTION_GEOMETRIC_NORMAL)
96   Если (att_type != GeometryAttribute::NORMAL)
97     Возвращает Status(Status::DRACO_ERROR, "Invalid prediction scheme for attribute type.")
102 Если (att_type == GeometryAttribute::NORMAL)
103   Если (!(prediction_scheme == PREDICTION_DIFFERENCE || prediction_scheme == MESH_PREDICTION_GEOMETRIC_NORMAL))
105     Возвращает Status(Status::DRACO_ERROR, "Invalid prediction scheme for attribute type.")
109 Возвращает OkStatus()
```

<a id="sym-421190"></a>

## draco::EncoderBase::set_num_encoded_points

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 113 · function

```
void draco::EncoderBase::set_num_encoded_points(size_t num)
```

Выполняет присваивание num_encoded_points_ из num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в num_encoded_points_ значение num
```

<a id="sym-421191"></a>

## draco::EncoderBase::set_num_encoded_faces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 114 · function

```
void draco::EncoderBase::set_num_encoded_faces(size_t num)
```

Выполняет присваивание num_encoded_faces_ из num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в num_encoded_faces_ значение num
```

<a id="sym-421192"></a>

## draco::EncoderBase::SetTrackEncodedProperties

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/encode_base.h, строка 124 · function

```
void draco::EncoderBase::SetTrackEncodedProperties(bool flag)
```

AST · строки 124–127

```
125 Вызывает options_.SetGlobalBool("store_number_of_encoded_points", flag)
126 Вызывает options_.SetGlobalBool("store_number_of_encoded_faces", flag)
```

<a id="sym-421193"></a>

## draco::AnsCoder::AnsCoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 49 · function

```
draco::AnsCoder::AnsCoder()
```

AST · строки 49–49

```
49 Инициализирует — : buf(nullptr), buf_offset(0), state(0)
49 Пустое тело функции.
```

<a id="sym-421194"></a>

## draco::AnsDecoder::AnsDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 56 · function

```
draco::AnsDecoder::AnsDecoder()
```

AST · строки 56–56

```
56 Инициализирует — : buf(nullptr), buf_offset(0), state(0)
56 Пустое тело функции.
```

<a id="sym-421195"></a>

## draco::mem_get_le16

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 67 · function

```
uint32_t draco::mem_get_le16(const void * vmem)
```

AST · строки 67–74

```
68 Объявляет — uint32_t val;
69 Объявляет — const uint8_t *mem = (const uint8_t *)vmem;
71 Записывает в val значение mem[1] << 8
72 Обновляет val операцией |= с mem[0]
73 Возвращает val
```

<a id="sym-421196"></a>

## draco::mem_get_le24

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 76 · function

```
uint32_t draco::mem_get_le24(const void * vmem)
```

AST · строки 76–84

```
77 Объявляет — uint32_t val;
78 Объявляет — const uint8_t *mem = (const uint8_t *)vmem;
80 Записывает в val значение mem[2] << 16
81 Обновляет val операцией |= с mem[1] << 8
82 Обновляет val операцией |= с mem[0]
83 Возвращает val
```

<a id="sym-421197"></a>

## draco::mem_get_le32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 86 · function

```
uint32_t draco::mem_get_le32(const void * vmem)
```

AST · строки 86–95

```
87 Объявляет — uint32_t val;
88 Объявляет — const uint8_t *mem = (const uint8_t *)vmem;
90 Записывает в val значение mem[3] << 24
91 Обновляет val операцией |= с mem[2] << 16
92 Обновляет val операцией |= с mem[1] << 8
93 Обновляет val операцией |= с mem[0]
94 Возвращает val
```

<a id="sym-421198"></a>

## draco::mem_put_le16

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 97 · function

```
void draco::mem_put_le16(void * vmem,uint32_t val)
```

AST · строки 97–102

```
98 Объявляет — uint8_t *mem = reinterpret_cast<uint8_t *>(vmem);
100 Записывает в mem[0] значение (val >> 0) & 0xff
101 Записывает в mem[1] значение (val >> 8) & 0xff
```

<a id="sym-421199"></a>

## draco::mem_put_le24

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 104 · function

```
void draco::mem_put_le24(void * vmem,uint32_t val)
```

AST · строки 104–110

```
105 Объявляет — uint8_t *mem = reinterpret_cast<uint8_t *>(vmem);
107 Записывает в mem[0] значение (val >> 0) & 0xff
108 Записывает в mem[1] значение (val >> 8) & 0xff
109 Записывает в mem[2] значение (val >> 16) & 0xff
```

<a id="sym-421200"></a>

## draco::mem_put_le32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 112 · function

```
void draco::mem_put_le32(void * vmem,uint32_t val)
```

AST · строки 112–119

```
113 Объявляет — uint8_t *mem = reinterpret_cast<uint8_t *>(vmem);
115 Записывает в mem[0] значение (val >> 0) & 0xff
116 Записывает в mem[1] значение (val >> 8) & 0xff
117 Записывает в mem[2] значение (val >> 16) & 0xff
118 Записывает в mem[3] значение (val >> 24) & 0xff
```

<a id="sym-421201"></a>

## draco::ans_write_init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 121 · function

```
void draco::ans_write_init(struct AnsCoder * const ans,uint8_t * const buf)
```

AST · строки 121–126

```
123 Записывает в ans->buf значение buf
124 Записывает в ans->buf_offset значение 0
125 Записывает в ans->state значение DRACO_ANS_L_BASE
```

<a id="sym-421202"></a>

## draco::ans_write_end

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 128 · function

```
int draco::ans_write_end(struct AnsCoder * const ans)
```

AST · строки 128–146

```
129 Объявляет — uint32_t state;
130 Вызывает DRACO_DCHECK_GE(ans->state, DRACO_ANS_L_BASE)
131 Вызывает DRACO_DCHECK_LT(ans->state, DRACO_ANS_L_BASE * DRACO_ANS_IO_BASE)
132 Записывает в state значение ans->state - DRACO_ANS_L_BASE
133 Если (state < (1 << 6))
134   Записывает в ans->buf[ans->buf_offset] значение (0x00 << 6) + state
135   Возвращает ans->buf_offset + 1
136 Иначе
136   Если (state < (1 << 14))
137     Вызывает mem_put_le16(ans->buf + ans->buf_offset, (0x01 << 14) + state)
138     Возвращает ans->buf_offset + 2
139   Иначе
139     Если (state < (1 << 22))
140       Вызывает mem_put_le24(ans->buf + ans->buf_offset, (0x02 << 22) + state)
141       Возвращает ans->buf_offset + 3
142     Иначе
143       Вызывает DRACO_DCHECK(0 && "State is too large to be serialized")
144       Возвращает ans->buf_offset
```

<a id="sym-421203"></a>

## draco::rabs_desc_write

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 151 · function

```
void draco::rabs_desc_write(struct AnsCoder * ans,int val,AnsP8 p0)
```

AST · строки 151–162

```
152 Объявляет — const AnsP8 p = DRACO_ANS_P8_PRECISION - p0;
153 Объявляет — const unsigned l_s = val ? p : p0;
154 Объявляет — unsigned quot, rem;
155 Если (ans->state >= DRACO_ANS_L_BASE / DRACO_ANS_P8_PRECISION * DRACO_ANS_IO_BASE * l_s)
157   Записывает в ans->buf[ans->buf_offset++] значение ans->state % DRACO_ANS_IO_BASE
158   Обновляет ans->state операцией /= с DRACO_ANS_IO_BASE
160 Вызывает DRACO_ANS_DIVREM(quot, rem, ans->state, l_s)
161 Записывает в ans->state значение quot * DRACO_ANS_P8_PRECISION + rem + (val ? 0 : p)
```

<a id="sym-421204"></a>

## draco::rabs_desc_read

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 166 · function

```
int draco::rabs_desc_read(struct AnsDecoder * ans,AnsP8 p0)
```

AST · строки 166–196

```
167 Объявляет — int val;
168 Ветка препроцессора — #if DRACO_ANS_IMPL1
169   Объявляет — unsigned l_s;
170   Ветка препроцессора — #else
171     Объявляет — unsigned quot, rem, x, xn;
173 Объявляет — const AnsP8 p = DRACO_ANS_P8_PRECISION - p0;
174 Если (ans->state < DRACO_ANS_L_BASE && ans->buf_offset > 0)
175   Записывает в ans->state значение ans->state * DRACO_ANS_IO_BASE + ans->buf[--ans->buf_offset]
177 Ветка препроцессора — #if DRACO_ANS_IMPL1
178   Записывает в val значение ans->state % DRACO_ANS_P8_PRECISION < p
179   Записывает в l_s значение val ? p : p0
180   Записывает в ans->state значение (ans->state / DRACO_ANS_P8_PRECISION) * l_s + ans->state % DRACO_ANS_P8_PRECISION - (!val * p)
182   Ветка препроцессора — #else
183     Записывает в x значение ans->state
184     Записывает в quot значение x / DRACO_ANS_P8_PRECISION
185     Записывает в rem значение x % DRACO_ANS_P8_PRECISION
186     Записывает в xn значение quot * p
187     Записывает в val значение rem < p
188     Если (UNPREDICTABLE(val))
189       Записывает в ans->state значение xn + rem
190     Иначе
192       Записывает в ans->state значение x - xn - p
195 Возвращает val
```

<a id="sym-421205"></a>

## draco::rabs_asc_write

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 201 · function

```
void draco::rabs_asc_write(struct AnsCoder * ans,int val,AnsP8 p0)
```

AST · строки 201–212

```
202 Объявляет — const AnsP8 p = DRACO_ANS_P8_PRECISION - p0;
203 Объявляет — const unsigned l_s = val ? p : p0;
204 Объявляет — unsigned quot, rem;
205 Если (ans->state >= DRACO_ANS_L_BASE / DRACO_ANS_P8_PRECISION * DRACO_ANS_IO_BASE * l_s)
207   Записывает в ans->buf[ans->buf_offset++] значение ans->state % DRACO_ANS_IO_BASE
208   Обновляет ans->state операцией /= с DRACO_ANS_IO_BASE
210 Вызывает DRACO_ANS_DIVREM(quot, rem, ans->state, l_s)
211 Записывает в ans->state значение quot * DRACO_ANS_P8_PRECISION + rem + (val ? p0 : 0)
```

<a id="sym-421206"></a>

## draco::rabs_asc_read

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 214 · function

```
int draco::rabs_asc_read(struct AnsDecoder * ans,AnsP8 p0)
```

AST · строки 214–244

```
215 Объявляет — int val;
216 Ветка препроцессора — #if DRACO_ANS_IMPL1
217   Объявляет — unsigned l_s;
218   Ветка препроцессора — #else
219     Объявляет — unsigned quot, rem, x, xn;
221 Объявляет — const AnsP8 p = DRACO_ANS_P8_PRECISION - p0;
222 Если (ans->state < DRACO_ANS_L_BASE)
223   Записывает в ans->state значение ans->state * DRACO_ANS_IO_BASE + ans->buf[--ans->buf_offset]
225 Ветка препроцессора — #if DRACO_ANS_IMPL1
226   Записывает в val значение ans->state % DRACO_ANS_P8_PRECISION < p
227   Записывает в l_s значение val ? p : p0
228   Записывает в ans->state значение (ans->state / DRACO_ANS_P8_PRECISION) * l_s + ans->state % DRACO_ANS_P8_PRECISION - (!val * p)
230   Ветка препроцессора — #else
231     Записывает в x значение ans->state
232     Записывает в quot значение x / DRACO_ANS_P8_PRECISION
233     Записывает в rem значение x % DRACO_ANS_P8_PRECISION
234     Записывает в xn значение quot * p
235     Записывает в val значение rem >= p0
236     Если (UNPREDICTABLE(val))
237       Записывает в ans->state значение xn + rem - p0
238     Иначе
240       Записывает в ans->state значение x - xn
243 Возвращает val
```

<a id="sym-421207"></a>

## draco::uabs_write

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 250 · function

```
void draco::uabs_write(struct AnsCoder * ans,int val,AnsP8 p0)
```

AST · строки 250–264

```
251 Объявляет — AnsP8 p = DRACO_ANS_P8_PRECISION - p0;
252 Объявляет — const unsigned l_s = val ? p : p0;
253 Цикл с условием — while (ans->state >= DRACO_ANS_L_BASE / DRACO_ANS_P8_PRECISION * DRACO_ANS_IO_BASE * l_s)
255   Записывает в ans->buf[ans->buf_offset++] значение ans->state % DRACO_ANS_IO_BASE
256   Обновляет ans->state операцией /= с DRACO_ANS_IO_BASE
258 Если (!val)
259   Записывает в ans->state значение DRACO_ANS_DIV(ans->state * DRACO_ANS_P8_PRECISION, p0)
260 Иначе
261   Записывает в ans->state значение DRACO_ANS_DIV((ans->state + 1) * DRACO_ANS_P8_PRECISION + p - 1, p) - 1
```

<a id="sym-421208"></a>

## draco::uabs_read

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 266 · function

```
int draco::uabs_read(struct AnsDecoder * ans,AnsP8 p0)
```

AST · строки 266–286

```
267 Объявляет — AnsP8 p = DRACO_ANS_P8_PRECISION - p0;
268 Объявляет — int s;
270 Объявляет — unsigned xp, sp;
271 Объявляет — unsigned state = ans->state;
272 Цикл с условием — while (state < DRACO_ANS_L_BASE && ans->buf_offset > 0)
273   Записывает в state значение state * DRACO_ANS_IO_BASE + ans->buf[--ans->buf_offset]
275 Записывает в sp значение state * p
277 Записывает в xp значение sp / DRACO_ANS_P8_PRECISION
279 Записывает в s значение (sp & 0xFF) >= p0
280 Если (UNPREDICTABLE(s))
281   Записывает в ans->state значение xp
282 Иначе
283   Записывает в ans->state значение state - xp
285 Возвращает s
```

<a id="sym-421209"></a>

## draco::uabs_read_bit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 288 · function

```
int draco::uabs_read_bit(struct AnsDecoder * ans)
```

AST · строки 288–297

```
289 Объявляет — int s;
290 Объявляет — unsigned state = ans->state;
291 Цикл с условием — while (state < DRACO_ANS_L_BASE && ans->buf_offset > 0)
292   Записывает в state значение state * DRACO_ANS_IO_BASE + ans->buf[--ans->buf_offset]
294 Записывает в s значение static_cast<int>(state & 1)
295 Записывает в ans->state значение state >> 1
296 Возвращает s
```

<a id="sym-421210"></a>

## draco::ans_read_init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 299 · function

```
int draco::ans_read_init(struct AnsDecoder * const ans,const uint8_t * const buf,int offset)
```

AST · строки 299–330

```
301 Объявляет — unsigned x;
302 Если (offset < 1)
303   Возвращает 1
305 Записывает в ans->buf значение buf
306 Записывает в x значение buf[offset - 1] >> 6
307 Если (x == 0)
308   Записывает в ans->buf_offset значение offset - 1
309   Записывает в ans->state значение buf[offset - 1] & 0x3F
310 Иначе
310   Если (x == 1)
311     Если (offset < 2)
312       Возвращает 1
314     Записывает в ans->buf_offset значение offset - 2
315     Записывает в ans->state значение mem_get_le16(buf + offset - 2) & 0x3FFF
316   Иначе
316     Если (x == 2)
317       Если (offset < 3)
318         Возвращает 1
320       Записывает в ans->buf_offset значение offset - 3
321       Записывает в ans->state значение mem_get_le24(buf + offset - 3) & 0x3FFFFF
322     Иначе
323       Возвращает 1
325 Обновляет ans->state операцией += с DRACO_ANS_L_BASE
326 Если (ans->state >= DRACO_ANS_L_BASE * DRACO_ANS_IO_BASE)
327   Возвращает 1
329 Возвращает 0
```

<a id="sym-421211"></a>

## draco::ans_read_end

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 332 · function

```
int draco::ans_read_end(struct AnsDecoder * const ans)
```

Результат определяет оператор == для левого операнда ans->state и правого операнда DRACO_ANS_L_BASE.

AST · строки 332–334

```
333 Возвращает ans->state == DRACO_ANS_L_BASE
```

<a id="sym-421212"></a>

## draco::ans_reader_has_error

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 336 · function

```
int draco::ans_reader_has_error(const struct AnsDecoder * const ans)
```

AST · строки 336–338

```
337 Возвращает ans->state < DRACO_ANS_L_BASE && ans->buf_offset == 0
```

<a id="sym-421213"></a>

## draco::RAnsEncoder::RAnsEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 352 · function

```
draco::RAnsEncoder::RAnsEncoder()
```

AST · строки 352–352

```
352 Пустое тело функции.
```

<a id="sym-421214"></a>

## draco::RAnsEncoder::write_init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 355 · function

```
void draco::RAnsEncoder::write_init(uint8_t * const buf)
```

AST · строки 355–359

```
356 Записывает в ans_.buf значение buf
357 Записывает в ans_.buf_offset значение 0
358 Записывает в ans_.state значение l_rans_base
```

<a id="sym-421215"></a>

## draco::RAnsEncoder::write_end

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 362 · function

```
int draco::RAnsEncoder::write_end()
```

AST · строки 362–383

```
363 Объявляет — uint32_t state;
364 Вызывает DRACO_DCHECK_GE(ans_.state, l_rans_base)
365 Вызывает DRACO_DCHECK_LT(ans_.state, l_rans_base * DRACO_ANS_IO_BASE)
366 Записывает в state значение ans_.state - l_rans_base
367 Если (state < (1 << 6))
368   Записывает в ans_.buf[ans_.buf_offset] значение (0x00 << 6) + state
369   Возвращает ans_.buf_offset + 1
370 Иначе
370   Если (state < (1 << 14))
371     Вызывает mem_put_le16(ans_.buf + ans_.buf_offset, (0x01 << 14) + state)
372     Возвращает ans_.buf_offset + 2
373   Иначе
373     Если (state < (1 << 22))
374       Вызывает mem_put_le24(ans_.buf + ans_.buf_offset, (0x02 << 22) + state)
375       Возвращает ans_.buf_offset + 3
376     Иначе
376       Если (state < (1 << 30))
377         Вызывает mem_put_le32(ans_.buf + ans_.buf_offset, (0x03u << 30u) + state)
378         Возвращает ans_.buf_offset + 4
379       Иначе
380         Вызывает DRACO_DCHECK(0 && "State is too large to be serialized")
381         Возвращает ans_.buf_offset
```

<a id="sym-421216"></a>

## draco::RAnsEncoder::rans_write

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 388 · function

```
void draco::RAnsEncoder::rans_write(const struct rans_sym * const sym)
```

AST · строки 388–396

```
389 Объявляет — const uint32_t p = sym->prob;
390 Цикл с условием — while (ans_.state >= l_rans_base / rans_precision * DRACO_ANS_IO_BASE * p)
391   Записывает в ans_.buf[ans_.buf_offset++] значение ans_.state % DRACO_ANS_IO_BASE
392   Обновляет ans_.state операцией /= с DRACO_ANS_IO_BASE
394 Записывает в ans_.state значение (ans_.state / p) * rans_precision + ans_.state % p + sym->cum_prob
```

<a id="sym-421217"></a>

## draco::RAnsDecoder::RAnsDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 416 · function

```
draco::RAnsDecoder::RAnsDecoder()
```

AST · строки 416–416

```
416 Пустое тело функции.
```

<a id="sym-421218"></a>

## draco::RAnsDecoder::read_init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 421 · function

```
int draco::RAnsDecoder::read_init(const uint8_t * const buf,int offset)
```

AST · строки 421–454

```
422 Объявляет — unsigned x;
423 Если (offset < 1)
424   Возвращает 1
426 Записывает в ans_.buf значение buf
427 Записывает в x значение buf[offset - 1] >> 6
428 Если (x == 0)
429   Записывает в ans_.buf_offset значение offset - 1
430   Записывает в ans_.state значение buf[offset - 1] & 0x3F
431 Иначе
431   Если (x == 1)
432     Если (offset < 2)
433       Возвращает 1
435     Записывает в ans_.buf_offset значение offset - 2
436     Записывает в ans_.state значение mem_get_le16(buf + offset - 2) & 0x3FFF
437   Иначе
437     Если (x == 2)
438       Если (offset < 3)
439         Возвращает 1
441       Записывает в ans_.buf_offset значение offset - 3
442       Записывает в ans_.state значение mem_get_le24(buf + offset - 3) & 0x3FFFFF
443     Иначе
443       Если (x == 3)
444         Записывает в ans_.buf_offset значение offset - 4
445         Записывает в ans_.state значение mem_get_le32(buf + offset - 4) & 0x3FFFFFFF
446       Иначе
447         Возвращает 1
449 Обновляет ans_.state операцией += с l_rans_base
450 Если (ans_.state >= l_rans_base * DRACO_ANS_IO_BASE)
451   Возвращает 1
453 Возвращает 0
```

<a id="sym-421219"></a>

## draco::RAnsDecoder::read_end

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 456 · function

```
int draco::RAnsDecoder::read_end()
```

Результат определяет оператор == для левого операнда ans_.state и правого операнда l_rans_base.

AST · строки 456–456

```
456 Возвращает ans_.state == l_rans_base
```

<a id="sym-421220"></a>

## draco::RAnsDecoder::reader_has_error

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 458 · function

```
int draco::RAnsDecoder::reader_has_error()
```

AST · строки 458–460

```
459 Возвращает ans_.state < l_rans_base && ans_.buf_offset == 0
```

<a id="sym-421221"></a>

## draco::RAnsDecoder::rans_read

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 462 · function

```
int draco::RAnsDecoder::rans_read()
```

AST · строки 462–476

```
463 Объявляет — unsigned rem;
464 Объявляет — unsigned quo;
465 Объявляет — struct rans_dec_sym sym;
466 Цикл с условием — while (ans_.state < l_rans_base && ans_.buf_offset > 0)
467   Записывает в ans_.state значение ans_.state * DRACO_ANS_IO_BASE + ans_.buf[--ans_.buf_offset]
471 Записывает в quo значение ans_.state / rans_precision
472 Записывает в rem значение ans_.state % rans_precision
473 Вызывает fetch_sym(&sym, rem)
474 Записывает в ans_.state значение quo * sym.prob + rem - sym.cum_prob
475 Возвращает sym.val
```

<a id="sym-421222"></a>

## draco::RAnsDecoder::rans_build_look_up_table

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 480 · function

```
bool draco::RAnsDecoder::rans_build_look_up_table(const uint32_t token_probs[],uint32_t num_symbols)
```

AST · строки 480–502

```
482 Вызывает lut_table_.resize(rans_precision)
483 Вызывает probability_table_.resize(num_symbols)
484 Объявляет — uint32_t cum_prob = 0;
485 Объявляет — uint32_t act_prob = 0;
486 Цикл — for (uint32_t i = 0; i < num_symbols; ++i)
487   Записывает в probability_table_[i].prob значение token_probs[i]
488   Записывает в probability_table_[i].cum_prob значение cum_prob
489   Обновляет cum_prob операцией += с token_probs[i]
490   Если (cum_prob > rans_precision)
491     Возвращает false
493   Цикл — for (uint32_t j = act_prob; j < cum_prob; ++j)
494     Записывает в lut_table_[j] значение i
496   Записывает в act_prob значение cum_prob
498 Если (cum_prob != rans_precision)
499   Возвращает false
501 Возвращает true
```

<a id="sym-421223"></a>

## draco::RAnsDecoder::fetch_sym

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/ans.h, строка 505 · function

```
void draco::RAnsDecoder::fetch_sym(struct rans_dec_sym * out,uint32_t rem)
```

AST · строки 505–510

```
506 Объявляет — uint32_t symbol = lut_table_[rem];
507 Записывает в out->val значение symbol
508 Записывает в out->prob значение probability_table_[symbol].prob
509 Записывает в out->cum_prob значение probability_table_[symbol].cum_prob
```

<a id="sym-421224"></a>

## draco::ComputeRAnsUnclampedPrecision

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_coding.h, строка 26 · function

```
int draco::ComputeRAnsUnclampedPrecision(int symbols_bit_length)
```

AST · строки 26–28

```
27 Возвращает (3 * symbols_bit_length) / 2
```

<a id="sym-421225"></a>

## draco::ComputeRAnsPrecisionFromUniqueSymbolsBitLength

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_coding.h, строка 32 · function

```
int draco::ComputeRAnsPrecisionFromUniqueSymbolsBitLength(int symbols_bit_length)
```

AST · строки 32–38

```
34 Возвращает ComputeRAnsUnclampedPrecision(symbols_bit_length) < 12 ? 12 : ComputeRAnsUnclampedPrecision(symbols_bit_length) > 20 ? 20 : ComputeRAnsUnclampedPrecision(symbols_bit_length)
```

<a id="sym-421226"></a>

## draco::ApproximateRAnsFrequencyTableBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_coding.h, строка 42 · function

```
int64_t draco::ApproximateRAnsFrequencyTableBits(int32_t max_value,int num_unique_symbols)
```

AST · строки 42–49

```
46 Объявляет — const int64_t table_zero_frequency_bits = 8 * (num_unique_symbols + (max_value - num_unique_symbols) / 64);
48 Возвращает 8 * num_unique_symbols + table_zero_frequency_bits
```

<a id="sym-421227"></a>

## draco::RAnsSymbolDecoder::RAnsSymbolDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_decoder.h, строка 33 · function

```
draco::RAnsSymbolDecoder::RAnsSymbolDecoder()
```

AST · строки 33–33

```
33 Инициализирует — : num_symbols_(0)
33 Пустое тело функции.
```

<a id="sym-421228"></a>

## draco::RAnsSymbolDecoder::Create

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_decoder.h, строка 36 · prototype

```
bool draco::RAnsSymbolDecoder::Create(DecoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0422.md#sym-421233)

Комментарий исходника

```
Initialize the decoder and decode the probability table.
```

<a id="sym-421229"></a>

## draco::RAnsSymbolDecoder::num_symbols

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_decoder.h, строка 38 · function

```
uint32_t draco::RAnsSymbolDecoder::num_symbols() const
```

AST · строки 38–38

```
38 Возвращает num_symbols_
```

<a id="sym-421230"></a>

## draco::RAnsSymbolDecoder::StartDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_decoder.h, строка 42 · prototype

```
bool draco::RAnsSymbolDecoder::StartDecoding(DecoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0422.md#sym-421234)

Комментарий исходника

```
Starts decoding from the buffer. The buffer will be advanced past the
encoded data after this call.
```

<a id="sym-421231"></a>

## draco::RAnsSymbolDecoder::DecodeSymbol

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_decoder.h, строка 43 · function

```
uint32_t draco::RAnsSymbolDecoder::DecodeSymbol()
```

Возвращает результат ans_.rans_read без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает ans_.rans_read()
```

<a id="sym-421232"></a>

## draco::RAnsSymbolDecoder::EndDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_decoder.h, строка 44 · prototype

```
void draco::RAnsSymbolDecoder::EndDecoding()
```

[Разбор связанной реализации](symbols-0422.md#sym-421235)

<a id="sym-421233"></a>

## draco::RAnsSymbolDecoder::Create

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_decoder.h, строка 58 · function

```
bool draco::RAnsSymbolDecoder::Create(DecoderBuffer * buffer)
```

AST с фрагментами · строки 58–131

```
61 Если (buffer->bitstream_version() == 0)
62   Возвращает false
65 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
66   Если (buffer->bitstream_version() < DRACO_BITSTREAM_VERSION(2, 0))
67     Если (!buffer->Decode(&num_symbols_))
68       Возвращает false
71   Фрагмент с неоднозначным синтаксисом — else
74 Если (!DecodeVarint(&num_symbols_, buffer))
75   Возвращает false
82 Если (num_symbols_ / 64 > buffer->remaining_size())
83   Возвращает false
85 Вызывает probability_table_.resize(num_symbols_)
86 Если (num_symbols_ == 0)
87   Возвращает true
90 Цикл — for (uint32_t i = 0; i < num_symbols_; ++i)
91   Объявляет — uint8_t prob_data = 0;
94   Если (!buffer->Decode(&prob_data))
95     Возвращает false
101   Объявляет — const int token = prob_data & 3;
102   Если (token == 3)
103     Объявляет — const uint32_t offset = prob_data >> 2;
104     Если (i + offset >= num_symbols_)
105       Возвращает false
108     Цикл — for (uint32_t j = 0; j < offset + 1; ++j)
109       Записывает в probability_table_[i + j] значение 0
111     Обновляет i операцией += с offset
112   Иначе
113     Объявляет — const int extra_bytes = token;
114     Объявляет — uint32_t prob = prob_data >> 2;
115     Цикл — for (int b = 0; b < extra_bytes; ++b)
116       Объявляет — uint8_t eb;
117       Если (!buffer->Decode(&eb))
118         Возвращает false
122       Обновляет prob операцией |= с static_cast<uint32_t>(eb) << (8 * (b + 1) - 2)
124     Записывает в probability_table_[i] значение prob
127 Если (!ans_.rans_build_look_up_table(&probability_table_[0], num_symbols_))
128   Возвращает false
130 Возвращает true
```

<a id="sym-421234"></a>

## draco::RAnsSymbolDecoder::StartDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_decoder.h, строка 134 · function

```
bool draco::RAnsSymbolDecoder::StartDecoding(DecoderBuffer * buffer)
```

AST с фрагментами · строки 134–162

```
136 Объявляет — uint64_t bytes_encoded;
138 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
139   Если (buffer->bitstream_version() < DRACO_BITSTREAM_VERSION(2, 0))
140     Если (!buffer->Decode(&bytes_encoded))
141       Возвращает false
144   Фрагмент с неоднозначным синтаксисом — else
147 Если (!DecodeVarint<uint64_t>(&bytes_encoded, buffer))
148   Возвращает false
151 Если (bytes_encoded > static_cast<uint64_t>(buffer->remaining_size()))
152   Возвращает false
154 Объявляет — const uint8_t *const data_head = reinterpret_cast<const uint8_t *>(buffer->data_head());
157 Вызывает buffer->Advance(bytes_encoded)
158 Если (ans_.read_init(data_head, static_cast<int>(bytes_encoded)) != 0)
159   Возвращает false
161 Возвращает true
```

<a id="sym-421235"></a>

## draco::RAnsSymbolDecoder::EndDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_decoder.h, строка 165 · function

```
void draco::RAnsSymbolDecoder::EndDecoding()
```

Передаёт управление ans_.read_end без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–167

```
166 Вызывает ans_.read_end()
```

<a id="sym-421236"></a>

## draco::RAnsSymbolEncoder::RAnsSymbolEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 35 · function

```
draco::RAnsSymbolEncoder::RAnsSymbolEncoder()
```

AST · строки 35–36

```
36 Инициализирует — : num_symbols_(0), num_expected_bits_(0), buffer_offset_(0)
36 Пустое тело функции.
```

<a id="sym-421237"></a>

## draco::RAnsSymbolEncoder::Create

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 40 · prototype

```
bool draco::RAnsSymbolEncoder::Create(const uint64_t * frequencies,int num_symbols,EncoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0422.md#sym-421245)

Комментарий исходника

```
Creates a probability table needed by the rANS library and encode it into
the provided buffer.
```

<a id="sym-421238"></a>

## draco::RAnsSymbolEncoder::StartEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 43 · prototype

```
void draco::RAnsSymbolEncoder::StartEncoding(EncoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0422.md#sym-421247)

<a id="sym-421239"></a>

## draco::RAnsSymbolEncoder::EncodeSymbol

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 44 · function

```
void draco::RAnsSymbolEncoder::EncodeSymbol(uint32_t symbol)
```

Передаёт управление ans_.rans_write с аргументами &probability_table_[symbol]. Сам вызов записан как отдельная инструкция.

AST · строки 44–46

```
45 Вызывает ans_.rans_write(&probability_table_[symbol])
```

<a id="sym-421240"></a>

## draco::RAnsSymbolEncoder::EndEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 47 · prototype

```
void draco::RAnsSymbolEncoder::EndEncoding(EncoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0422.md#sym-421248)

<a id="sym-421241"></a>

## draco::RAnsSymbolEncoder::needs_reverse_encoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 50 · function

```
bool draco::RAnsSymbolEncoder::needs_reverse_encoding()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-421242"></a>

## draco::RAnsSymbolEncoder::ProbabilityLess::ProbabilityLess

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 59 · function

```
draco::RAnsSymbolEncoder::ProbabilityLess::ProbabilityLess(const std::vector<rans_sym> * probs)
```

AST · строки 59–60

```
60 Инициализирует — : probabilities(probs)
60 Пустое тело функции.
```

<a id="sym-421243"></a>

## draco::RAnsSymbolEncoder::ProbabilityLess::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 61 · function

```
bool draco::RAnsSymbolEncoder::ProbabilityLess::operator ()(int i,int j) const
```

AST · строки 61–63

```
62 Возвращает probabilities->at(i).prob < probabilities->at(j).prob
```

<a id="sym-421244"></a>

## draco::RAnsSymbolEncoder::EncodeTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 68 · prototype

```
bool draco::RAnsSymbolEncoder::EncodeTable(EncoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0422.md#sym-421246)

Комментарий исходника

```
Encodes the probability table into the output buffer.
```

<a id="sym-421245"></a>

## draco::RAnsSymbolEncoder::Create

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 87 · function

```
bool draco::RAnsSymbolEncoder::Create(const uint64_t * frequencies,int num_symbols,EncoderBuffer * buffer)
```

AST · строки 87–203

```
90 Объявляет — uint64_t total_freq = 0;
91 Объявляет — int max_valid_symbol = 0;
92 Цикл — for (int i = 0; i < num_symbols; ++i)
93   Обновляет total_freq операцией += с frequencies[i]
94   Если (frequencies[i] > 0)
95     Записывает в max_valid_symbol значение i
98 Записывает в num_symbols значение max_valid_symbol + 1
99 Записывает в num_symbols_ значение num_symbols
100 Вызывает probability_table_.resize(num_symbols)
101 Объявляет — const double total_freq_d = static_cast<double>(total_freq);
102 Объявляет — const double rans_precision_d = static_cast<double>(rans_precision_);
106 Объявляет — int total_rans_prob = 0;
107 Цикл — for (int i = 0; i < num_symbols; ++i)
108   Объявляет — const uint64_t freq = frequencies[i];
111   Объявляет — const double prob = static_cast<double>(freq) / total_freq_d;
114   Объявляет — uint32_t rans_prob = static_cast<uint32_t>(prob * rans_precision_d + 0.5f);
115   Если (rans_prob == 0 && freq > 0)
116     Записывает в rans_prob значение 1
118   Записывает в probability_table_[i].prob значение rans_prob
119   Обновляет total_rans_prob операцией += с rans_prob
123 Если (total_rans_prob != rans_precision_)
124   Объявляет — std::vector<int> sorted_probabilities(num_symbols);
125   Цикл — for (int i = 0; i < num_symbols; ++i)
126     Записывает в sorted_probabilities[i] значение i
128   Вызывает std::stable_sort(sorted_probabilities.begin(), sorted_probabilities.end(), ProbabilityLess(&probability_table_))
130   Если (total_rans_prob < rans_precision_)
133     Обновляет probability_table_[sorted_probabilities.back()].prob операцией += с rans_precision_ - total_rans_prob
135   Иначе
138     Объявляет — int32_t error = total_rans_prob - rans_precision_;
139     Цикл с условием — while (error > 0)
140       Объявляет — const double act_total_prob_d = static_cast<double>(total_rans_prob);
141       Объявляет — const double act_rel_error_d = rans_precision_d / act_total_prob_d;
142       Цикл — for (int j = num_symbols - 1; j > 0; --j)
143         Объявляет — int symbol_id = sorted_probabilities[j];
144         Если (probability_table_[symbol_id].prob <= 1)
145           Если (j == num_symbols - 1)
146             Возвращает false
148           Выходит из ближайшего цикла или switch — break;
150         Объявляет — const int32_t new_prob = static_cast<int32_t>( floor(act_rel_error_d * static_cast<double>(probability_table_[symbol_id].prob)));
153         Объявляет — int32_t fix = probability_table_[symbol_id].prob - new_prob;
154         Если (fix == 0u)
155           Записывает в fix значение 1
157         Если (fix >= static_cast<int32_t>(probability_table_[symbol_id].prob))
158           Записывает в fix значение probability_table_[symbol_id].prob - 1
160         Если (fix > error)
161           Записывает в fix значение error
163         Обновляет probability_table_[symbol_id].prob операцией -= с fix
164         Обновляет total_rans_prob операцией -= с fix
165         Обновляет error операцией -= с fix
166         Если (total_rans_prob == rans_precision_)
167           Выходит из ближайшего цикла или switch — break;
175 Объявляет — uint32_t total_prob = 0;
176 Цикл — for (int i = 0; i < num_symbols; ++i)
177   Записывает в probability_table_[i].cum_prob значение total_prob
178   Обновляет total_prob операцией += с probability_table_[i].prob
180 Если (total_prob != rans_precision_)
181   Возвращает false
189 Объявляет — double num_bits = 0;
190 Цикл — for (int i = 0; i < num_symbols; ++i)
191   Если (probability_table_[i].prob == 0)
192     Переходит к следующей итерации — continue;
194   Объявляет — const double norm_prob = static_cast<double>(probability_table_[i].prob) / rans_precision_d;
196   Обновляет num_bits операцией += с static_cast<double>(frequencies[i]) * log2(norm_prob)
198 Записывает в num_expected_bits_ значение static_cast<uint64_t>(ceil(-num_bits))
199 Если (!EncodeTable(buffer))
200   Возвращает false
202 Возвращает true
```

<a id="sym-421246"></a>

## draco::RAnsSymbolEncoder::EncodeTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 206 · function

```
bool draco::RAnsSymbolEncoder::EncodeTable(EncoderBuffer * buffer)
```

AST · строки 206–251

```
208 Вызывает EncodeVarint(num_symbols_, buffer)
211 Цикл — for (uint32_t i = 0; i < num_symbols_; ++i)
212   Объявляет — const uint32_t prob = probability_table_[i].prob;
213   Объявляет — int num_extra_bytes = 0;
214   Если (prob >= (1 << 6))
215     Операция — num_extra_bytes++
216     Если (prob >= (1 << 14))
217       Операция — num_extra_bytes++
218       Если (prob >= (1 << 22))
221         Возвращает false
225   Если (prob == 0)
229     Объявляет — uint32_t offset = 0;
230     Цикл — for (; offset < (1 << 6) - 1; ++offset)
234       Объявляет — const uint32_t next_prob = probability_table_[i + offset + 1].prob;
235       Если (next_prob > 0)
236         Выходит из ближайшего цикла или switch — break;
239     Вызывает buffer->Encode(static_cast<uint8_t>((offset << 2) | 3))
240     Обновляет i операцией += с offset
241   Иначе
243     Вызывает buffer->Encode(static_cast<uint8_t>((prob << 2) | (num_extra_bytes & 3)))
245     Цикл — for (int b = 0; b < num_extra_bytes; ++b)
246       Вызывает buffer->Encode(static_cast<uint8_t>(prob >> (8 * (b + 1) - 2)))
250 Возвращает true
```

<a id="sym-421247"></a>

## draco::RAnsSymbolEncoder::StartEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 254 · function

```
void draco::RAnsSymbolEncoder::StartEncoding(EncoderBuffer * buffer)
```

AST · строки 254–265

```
257 Объявляет — const uint64_t required_bits = 2 * num_expected_bits_ + 32;
259 Записывает в buffer_offset_ значение buffer->size()
260 Объявляет — const int64_t required_bytes = (required_bits + 7) / 8;
261 Вызывает buffer->Resize(buffer_offset_ + required_bytes + sizeof(buffer_offset_))
262 Объявляет — uint8_t *const data = reinterpret_cast<uint8_t *>(const_cast<char *>(buffer->data()));
264 Вызывает ans_.write_init(data + buffer_offset_)
```

<a id="sym-421248"></a>

## draco::RAnsSymbolEncoder::EndEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/rans_symbol_encoder.h, строка 268 · function

```
void draco::RAnsSymbolEncoder::EndEncoding(EncoderBuffer * buffer)
```

AST · строки 268–286

```
270 Объявляет — char *const src = const_cast<char *>(buffer->data()) + buffer_offset_;
274 Объявляет — const uint64_t bytes_written = static_cast<uint64_t>(ans_.write_end());
275 Объявляет — EncoderBuffer var_size_buffer;
276 Вызывает EncodeVarint(bytes_written, &var_size_buffer)
277 Объявляет — const uint32_t size_len = static_cast<uint32_t>(var_size_buffer.size());
278 Объявляет — char *const dst = src + size_len;
279 Вызывает memmove(dst, src, bytes_written)
282 Вызывает memcpy(src, var_size_buffer.data(), size_len)
285 Вызывает buffer->Resize(buffer_offset_ + bytes_written + size_len)
```

<a id="sym-421249"></a>

## draco::ComputeShannonEntropy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 38 · prototype

```
int64_t draco::ComputeShannonEntropy(const uint32_t * symbols,int num_symbols,int max_value,int * out_num_unique_symbols)
```

Комментарий исходника

```
Computes an approximate Shannon entropy of symbols stored in the provided
input array |symbols|. The entropy corresponds to the number of bits that is
required to represent/store all the symbols using an optimal entropy coding
algorithm. See for example "A mathematical theory of communication" by
Shannon'48 (http://ieeexplore.ieee.org/document/6773024/).

|max_value| is a required input that define the maximum value in the input
|symbols| array.

|out_num_unique_symbols| is an optional output argument that stores the
number of unique symbols contained within the |symbols| array.
TODO(ostava): This should be renamed or the return value should be changed to
return the actual entropy and not the number of bits needed to represent the
input symbols.
```

<a id="sym-421250"></a>

## draco::ComputeBinaryShannonEntropy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 44 · prototype

```
double draco::ComputeBinaryShannonEntropy(uint32_t num_values,uint32_t num_true_values)
```

Комментарий исходника

```
Computes the Shannon entropy of |num_values| Boolean entries, where
|num_true_values| are set to true.
Returns entropy between 0-1.
```

<a id="sym-421251"></a>

## draco::ShannonEntropyTracker::ShannonEntropyTracker

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 53 · prototype

```
draco::ShannonEntropyTracker::ShannonEntropyTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-421252"></a>

## draco::ShannonEntropyTracker::EntropyData::EntropyData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 67 · function

```
draco::ShannonEntropyTracker::EntropyData::EntropyData()
```

AST · строки 67–71

```
68 Инициализирует — : entropy_norm(0.0), num_values(0), max_symbol(0), num_unique_symbols(0)
71 Пустое тело функции.
```

<a id="sym-421253"></a>

## draco::ShannonEntropyTracker::Push

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 75 · prototype

```
EntropyData draco::ShannonEntropyTracker::Push(const uint32_t * symbols,int num_symbols)
```

Комментарий исходника

```
Adds new symbols to the tracker and recomputes the entropy accordingly.
```

<a id="sym-421254"></a>

## draco::ShannonEntropyTracker::Peek

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 79 · prototype

```
EntropyData draco::ShannonEntropyTracker::Peek(const uint32_t * symbols,int num_symbols)
```

Комментарий исходника

```
Returns new entropy data for the tracker as if |symbols| were added to the
tracker without actually changing the status of the tracker.
```

<a id="sym-421255"></a>

## draco::ShannonEntropyTracker::GetNumberOfDataBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 82 · function

```
int64_t draco::ShannonEntropyTracker::GetNumberOfDataBits() const
```

Возвращает результат GetNumberOfDataBits с аргументами entropy_data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает GetNumberOfDataBits(entropy_data_)
```

<a id="sym-421256"></a>

## draco::ShannonEntropyTracker::GetNumberOfRAnsTableBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 88 · function

```
int64_t draco::ShannonEntropyTracker::GetNumberOfRAnsTableBits() const
```

Возвращает результат GetNumberOfRAnsTableBits с аргументами entropy_data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–90

```
89 Возвращает GetNumberOfRAnsTableBits(entropy_data_)
```

<a id="sym-421257"></a>

## draco::ShannonEntropyTracker::GetNumberOfDataBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 93 · prototype

```
int64_t draco::ShannonEntropyTracker::GetNumberOfDataBits(const EntropyData & entropy_data)
```

Комментарий исходника

```
Gets the number of bits needed for encoding given |entropy_data|.
```

<a id="sym-421258"></a>

## draco::ShannonEntropyTracker::GetNumberOfRAnsTableBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 97 · prototype

```
int64_t draco::ShannonEntropyTracker::GetNumberOfRAnsTableBits(const EntropyData & entropy_data)
```

Комментарий исходника

```
Gets the number of bits needed for encoding frequency table using the rans
encoder for the given |entropy_data|.
```

<a id="sym-421259"></a>

## draco::ShannonEntropyTracker::UpdateSymbols

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/shannon_entropy.h, строка 100 · prototype

```
EntropyData draco::ShannonEntropyTracker::UpdateSymbols(const uint32_t * symbols,int num_symbols,bool push_changes)
```

Реализация для этой записи пока не установлена.

<a id="sym-421260"></a>

## draco::DecodeSymbols

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/symbol_decoding.h, строка 24 · prototype

```
bool draco::DecodeSymbols(uint32_t num_values,int num_components,DecoderBuffer * src_buffer,uint32_t * out_values)
```

Комментарий исходника

```
Decodes an array of symbols that was previously encoded with an entropy code.
Returns false on error.
```

<a id="sym-421261"></a>

## draco::EncodeSymbols

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/symbol_encoding.h, строка 32 · prototype

```
bool draco::EncodeSymbols(const uint32_t * symbols,int num_values,int num_components,const Options * options,EncoderBuffer * target_buffer)
```

Комментарий исходника

```
Encodes an array of symbols using an entropy coding. This function
automatically decides whether to encode the symbol values using bit
length tags (see EncodeTaggedSymbols), or whether to encode them directly
(see EncodeRawSymbols). The symbols can be grouped into separate components
that can be used for better compression. |options| is an optional parameter
that allows more direct control over various stages of the symbol encoding
(see below for functions that are used to set valid options).
Returns false on error.
```

<a id="sym-421262"></a>

## draco::SetSymbolEncodingMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/symbol_encoding.h, строка 37 · prototype

```
void draco::SetSymbolEncodingMethod(Options * options,SymbolCodingMethod method)
```

Комментарий исходника

```
Sets an option that forces symbol encoder to use the specified encoding
method.
```

<a id="sym-421263"></a>

## draco::SetSymbolEncodingCompressionLevel

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/entropy/symbol_encoding.h, строка 43 · prototype

```
bool draco::SetSymbolEncodingCompressionLevel(Options * options,int compression_level)
```

Комментарий исходника

```
Sets the desired compression level for symbol encoding in range <0, 10> where
0 is the worst but fastest compression and 10 is the best but slowest
compression. If the option is not set, default value of 7 is used.
Returns false if an invalid level has been set.
```

<a id="sym-421264"></a>

## draco::ExpertEncoder::ExpertEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 37 · prototype

```
draco::ExpertEncoder::ExpertEncoder(const PointCloud & point_cloud)
```

Реализация для этой записи пока не установлена.

<a id="sym-421265"></a>

## draco::ExpertEncoder::ExpertEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 38 · prototype

```
draco::ExpertEncoder::ExpertEncoder(const Mesh & mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-421266"></a>

## draco::ExpertEncoder::EncodeToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 41 · prototype

```
Status draco::ExpertEncoder::EncodeToBuffer(EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes the geometry provided in the constructor to the target buffer.
```

<a id="sym-421267"></a>

## draco::ExpertEncoder::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 45 · prototype

```
void draco::ExpertEncoder::Reset(const EncoderOptions & options)
```

Комментарий исходника

```
Set encoder options used during the geometry encoding. Note that this call
overwrites any modifications to the options done with the functions below.
```

<a id="sym-421268"></a>

## draco::ExpertEncoder::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 46 · prototype

```
void draco::ExpertEncoder::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-421269"></a>

## draco::ExpertEncoder::SetSpeedOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 62 · prototype

```
void draco::ExpertEncoder::SetSpeedOptions(int encoding_speed,int decoding_speed)
```

Комментарий исходника

```
Sets the desired encoding and decoding speed for the given options.

0 = slowest speed, but the best compression.
10 = fastest, but the worst compression.
-1 = undefined.

Note that both speed options affect the encoder choice of used methods and
algorithms. For example, a requirement for fast decoding may prevent the
encoder from using the best compression methods even if the encoding speed
is set to 0. In general, the faster of the two options limits the choice of
features that can be used by the encoder. Additionally, setting
|decoding_speed| to be faster than the |encoding_speed| may allow the
encoder to choose the optimal method out of the available features for the
given |decoding_speed|.
```

<a id="sym-421270"></a>

## draco::ExpertEncoder::SetAttributeQuantization

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 68 · prototype

```
void draco::ExpertEncoder::SetAttributeQuantization(int32_t attribute_id,int quantization_bits)
```

Комментарий исходника

```
Sets the quantization compression options for a specific attribute. The
attribute values will be quantized in a box defined by the maximum extent
of the attribute values. I.e., the actual precision of this option depends
on the scale of the attribute values.
```

<a id="sym-421271"></a>

## draco::ExpertEncoder::SetAttributeExplicitQuantization

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 74 · prototype

```
void draco::ExpertEncoder::SetAttributeExplicitQuantization(int32_t attribute_id,int quantization_bits,int num_dims,const float * origin,float range)
```

Комментарий исходника

```
Sets the explicit quantization compression for a named attribute. The
attribute values will be quantized in a coordinate system defined by the
provided origin and range (the input values should be within interval:
<origin, origin + range>).
```

<a id="sym-421272"></a>

## draco::ExpertEncoder::SetUseBuiltInAttributeCompression

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 81 · prototype

```
void draco::ExpertEncoder::SetUseBuiltInAttributeCompression(bool enabled)
```

Комментарий исходника

```
Enables/disables built in entropy coding of attribute values. Disabling
this option may be useful to improve the performance when third party
compression is used on top of the Draco compression. Default: [true].
```

<a id="sym-421273"></a>

## draco::ExpertEncoder::SetEncodingMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 101 · prototype

```
void draco::ExpertEncoder::SetEncodingMethod(int encoding_method)
```

Комментарий исходника

```
Sets the desired encoding method for a given geometry. By default, encoding
method is selected based on the properties of the input geometry and based
on the other options selected in the used EncoderOptions (such as desired
encoding and decoding speed). This function should be called only when a
specific method is required.

|encoding_method| can be one of the values defined in
compression/config/compression_shared.h based on the type of the input
geometry that is going to be encoded. For point clouds, allowed entries are
POINT_CLOUD_SEQUENTIAL_ENCODING
POINT_CLOUD_KD_TREE_ENCODING

For meshes the input can be
MESH_SEQUENTIAL_ENCODING
MESH_EDGEBREAKER_ENCODING

If the selected method cannot be used for the given input, the subsequent
call of EncodePointCloudToBuffer or EncodeMeshToBuffer is going to fail.
```

<a id="sym-421274"></a>

## draco::ExpertEncoder::SetEncodingSubmethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 108 · prototype

```
void draco::ExpertEncoder::SetEncodingSubmethod(int encoding_submethod)
```

Комментарий исходника

```
Sets the desired encoding submethod, only for MESH_EDGEBREAKER_ENCODING.
Valid values for |encoding_submethod| are:
MESH_EDGEBREAKER_STANDARD_ENCODING
MESH_EDGEBREAKER_VALENCE_ENCODING
see also compression/config/compression_shared.h.
```

<a id="sym-421275"></a>

## draco::ExpertEncoder::SetAttributePredictionScheme

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 132 · prototype

```
Status draco::ExpertEncoder::SetAttributePredictionScheme(int32_t attribute_id,int prediction_scheme_method)
```

Комментарий исходника

```
Sets the desired prediction method for a given attribute. By default,
prediction scheme is selected automatically by the encoder using other
provided options (such as speed) and input geometry type (mesh, point
cloud). This function should be called only when a specific prediction is
preferred (e.g., when it is known that the encoder would select a less
optimal prediction for the given input data).

|prediction_scheme_method| should be one of the entries defined in
compression/config/compression_shared.h :

PREDICTION_NONE - use no prediction.
PREDICTION_DIFFERENCE - delta coding
MESH_PREDICTION_PARALLELOGRAM - parallelogram prediction for meshes.
MESH_PREDICTION_CONSTRAINED_PARALLELOGRAM
- better and more costly version of the parallelogram prediction.
MESH_PREDICTION_TEX_COORDS_PORTABLE
- specialized predictor for tex coordinates.
MESH_PREDICTION_GEOMETRIC_NORMAL
- specialized predictor for normal coordinates.

Note that in case the desired prediction cannot be used, the default
prediction will be automatically used instead.
```

<a id="sym-421276"></a>

## draco::ExpertEncoder::EncodePointCloudToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 136 · prototype

```
Status draco::ExpertEncoder::EncodePointCloudToBuffer(const PointCloud & pc,EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421277"></a>

## draco::ExpertEncoder::EncodeMeshToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 139 · prototype

```
Status draco::ExpertEncoder::EncodeMeshToBuffer(const Mesh & m,EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421278"></a>

## draco::ExpertEncoder::ApplyCompressionOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 143 · prototype

```
Status draco::ExpertEncoder::ApplyCompressionOptions(const Mesh & mesh)
```

Комментарий исходника

```
Applies compression options stored in |mesh|.
```

<a id="sym-421279"></a>

## draco::ExpertEncoder::ApplyGridQuantization

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/expert_encode.h, строка 144 · prototype

```
Status draco::ExpertEncoder::ApplyGridQuantization(const Mesh & mesh,int attribute_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-421280"></a>

## draco::MeshDecoder::MeshDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_decoder.h, строка 29 · prototype

```
draco::MeshDecoder::MeshDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421281"></a>

## draco::MeshDecoder::GetGeometryType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_decoder.h, строка 31 · function

```
EncodedGeometryType draco::MeshDecoder::GetGeometryType() const
```

AST · строки 31–33

```
32 Возвращает TRIANGULAR_MESH
```

<a id="sym-421282"></a>

## draco::MeshDecoder::Decode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_decoder.h, строка 36 · prototype

```
Status draco::MeshDecoder::Decode(const DecoderOptions & options,DecoderBuffer * in_buffer,Mesh * out_mesh)
```

Комментарий исходника

```
The main entry point for mesh decoding.
```

<a id="sym-421283"></a>

## draco::MeshDecoder::GetCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_decoder.h, строка 41 · function

```
const CornerTable * draco::MeshDecoder::GetCornerTable() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-421284"></a>

## draco::MeshDecoder::GetAttributeCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_decoder.h, строка 44 · function

```
const MeshAttributeCornerTable * draco::MeshDecoder::GetAttributeCornerTable(int) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–47

```
46 Возвращает nullptr
```

<a id="sym-421285"></a>

## draco::MeshDecoder::GetAttributeEncodingData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_decoder.h, строка 51 · function

```
const MeshAttributeIndicesEncodingData * draco::MeshDecoder::GetAttributeEncodingData(int) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 51–54

```
53 Возвращает nullptr
```

<a id="sym-421286"></a>

## draco::MeshDecoder::mesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_decoder.h, строка 56 · function

```
Mesh * draco::MeshDecoder::mesh() const
```

AST · строки 56–56

```
56 Возвращает mesh_
```

<a id="sym-421287"></a>

## draco::MeshDecoder::DecodeGeometryData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_decoder.h, строка 59 · prototype

```
bool draco::MeshDecoder::DecodeGeometryData()
```

Реализация для этой записи пока не установлена.

<a id="sym-421288"></a>

## draco::MeshDecoder::DecodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_decoder.h, строка 60 · prototype

```
bool draco::MeshDecoder::DecodeConnectivity()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421289"></a>

## draco::MeshEdgebreakerDecoder::MeshEdgebreakerDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder.h, строка 27 · prototype

```
draco::MeshEdgebreakerDecoder::MeshEdgebreakerDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421290"></a>

## draco::MeshEdgebreakerDecoder::GetCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder.h, строка 29 · function

```
const CornerTable * draco::MeshEdgebreakerDecoder::GetCornerTable() const
```

Возвращает результат impl_->GetCornerTable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает impl_->GetCornerTable()
```

<a id="sym-421291"></a>

## draco::MeshEdgebreakerDecoder::GetAttributeCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder.h, строка 33 · function

```
const MeshAttributeCornerTable * draco::MeshEdgebreakerDecoder::GetAttributeCornerTable(int att_id) const
```

Возвращает результат impl_->GetAttributeCornerTable с аргументами att_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает impl_->GetAttributeCornerTable(att_id)
```

<a id="sym-421292"></a>

## draco::MeshEdgebreakerDecoder::GetAttributeEncodingData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder.h, строка 38 · function

```
const MeshAttributeIndicesEncodingData * draco::MeshEdgebreakerDecoder::GetAttributeEncodingData(int att_id) const
```

Возвращает результат impl_->GetAttributeEncodingData с аргументами att_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает impl_->GetAttributeEncodingData(att_id)
```

<a id="sym-421293"></a>

## draco::MeshEdgebreakerDecoder::InitializeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder.h, строка 44 · prototype

```
bool draco::MeshEdgebreakerDecoder::InitializeDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421294"></a>

## draco::MeshEdgebreakerDecoder::CreateAttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder.h, строка 45 · prototype

```
bool draco::MeshEdgebreakerDecoder::CreateAttributesDecoder(int32_t att_decoder_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421295"></a>

## draco::MeshEdgebreakerDecoder::DecodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder.h, строка 46 · prototype

```
bool draco::MeshEdgebreakerDecoder::DecodeConnectivity()
```

Реализация для этой записи пока не установлена.

<a id="sym-421296"></a>

## draco::MeshEdgebreakerDecoder::OnAttributesDecoded

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder.h, строка 47 · prototype

```
bool draco::MeshEdgebreakerDecoder::OnAttributesDecoded()
```

Реализация для этой записи пока не установлена.

<a id="sym-421297"></a>

## draco::MeshEdgebreakerDecoderImpl::MeshEdgebreakerDecoderImpl

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 54 · prototype

```
draco::MeshEdgebreakerDecoderImpl::MeshEdgebreakerDecoderImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-421298"></a>

## draco::MeshEdgebreakerDecoderImpl::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 55 · prototype

```
bool draco::MeshEdgebreakerDecoderImpl::Init(MeshEdgebreakerDecoder * decoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-421299"></a>

## draco::MeshEdgebreakerDecoderImpl::GetAttributeCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 57 · prototype

```
const MeshAttributeCornerTable * draco::MeshEdgebreakerDecoderImpl::GetAttributeCornerTable(int att_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421300"></a>

## draco::MeshEdgebreakerDecoderImpl::GetAttributeEncodingData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 59 · prototype

```
const MeshAttributeIndicesEncodingData * draco::MeshEdgebreakerDecoderImpl::GetAttributeEncodingData(int att_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421301"></a>

## draco::MeshEdgebreakerDecoderImpl::CreateAttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 62 · prototype

```
bool draco::MeshEdgebreakerDecoderImpl::CreateAttributesDecoder(int32_t att_decoder_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421302"></a>

## draco::MeshEdgebreakerDecoderImpl::DecodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 63 · prototype

```
bool draco::MeshEdgebreakerDecoderImpl::DecodeConnectivity()
```

Реализация для этой записи пока не установлена.

<a id="sym-421303"></a>

## draco::MeshEdgebreakerDecoderImpl::OnAttributesDecoded

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 64 · prototype

```
bool draco::MeshEdgebreakerDecoderImpl::OnAttributesDecoded()
```

Реализация для этой записи пока не установлена.

<a id="sym-421304"></a>

## draco::MeshEdgebreakerDecoderImpl::GetDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 65 · function

```
MeshEdgebreakerDecoder * draco::MeshEdgebreakerDecoderImpl::GetDecoder() const
```

AST · строки 65–65

```
65 Возвращает decoder_
```

<a id="sym-421305"></a>

## draco::MeshEdgebreakerDecoderImpl::GetCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 66 · function

```
const CornerTable * draco::MeshEdgebreakerDecoderImpl::GetCornerTable() const
```

Возвращает результат corner_table_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает corner_table_.get()
```

<a id="sym-421306"></a>

## draco::MeshEdgebreakerDecoderImpl::CreateVertexTraversalSequencer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 73 · prototype

```
std::unique_ptr<PointsSequencer> draco::MeshEdgebreakerDecoderImpl::CreateVertexTraversalSequencer(MeshAttributeIndicesEncodingData * encoding_data)
```

Комментарий исходника

```
Creates a vertex traversal sequencer for the specified |TraverserT| type.
```

<a id="sym-421307"></a>

## draco::MeshEdgebreakerDecoderImpl::DecodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 78 · prototype

```
int draco::MeshEdgebreakerDecoderImpl::DecodeConnectivity(int num_symbols)
```

Комментарий исходника

```
Decodes connectivity between vertices (vertex indices).
Returns the number of vertices created by the decoder or -1 on error.
```

<a id="sym-421308"></a>

## draco::MeshEdgebreakerDecoderImpl::IsTopologySplit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 85 · function

```
bool draco::MeshEdgebreakerDecoderImpl::IsTopologySplit(int encoder_symbol_id,EdgeFaceName * out_face_edge,int * out_encoder_split_symbol_id)
```

AST · строки 85–109

```
87 Если (topology_split_data_.size() == 0)
88   Возвращает false
90 Если (topology_split_data_.back().source_symbol_id > static_cast<uint32_t>(encoder_symbol_id))
97   Записывает в *out_encoder_split_symbol_id значение -1
98   Возвращает true
100 Если (topology_split_data_.back().source_symbol_id != encoder_symbol_id)
101   Возвращает false
103 Записывает в *out_face_edge значение static_cast<EdgeFaceName>(topology_split_data_.back().source_edge)
105 Записывает в *out_encoder_split_symbol_id значение topology_split_data_.back().split_symbol_id
107 Вызывает topology_split_data_.pop_back()
108 Возвращает true
```

<a id="sym-421309"></a>

## draco::MeshEdgebreakerDecoderImpl::DecodeHoleAndTopologySplitEvents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 114 · prototype

```
int32_t draco::MeshEdgebreakerDecoderImpl::DecodeHoleAndTopologySplitEvents(DecoderBuffer * decoder_buffer)
```

Комментарий исходника

```
Decodes event data for hole and topology split events and stores them for
future use.
Returns the number of parsed bytes, or -1 on error.
```

<a id="sym-421310"></a>

## draco::MeshEdgebreakerDecoderImpl::DecodeAttributeConnectivitiesOnFaceLegacy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 119 · prototype

```
bool draco::MeshEdgebreakerDecoderImpl::DecodeAttributeConnectivitiesOnFaceLegacy(CornerIndex corner)
```

Реализация для этой записи пока не установлена.

<a id="sym-421311"></a>

## draco::MeshEdgebreakerDecoderImpl::DecodeAttributeConnectivitiesOnFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 121 · prototype

```
bool draco::MeshEdgebreakerDecoderImpl::DecodeAttributeConnectivitiesOnFace(CornerIndex corner)
```

Реализация для этой записи пока не установлена.

<a id="sym-421312"></a>

## draco::MeshEdgebreakerDecoderImpl::AssignPointsToCorners

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 124 · prototype

```
bool draco::MeshEdgebreakerDecoderImpl::AssignPointsToCorners(int num_connectivity_verts)
```

Комментарий исходника

```
Initializes mapping between corners and point ids.
```

<a id="sym-421313"></a>

## draco::MeshEdgebreakerDecoderImpl::IsFaceVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 126 · function

```
bool draco::MeshEdgebreakerDecoderImpl::IsFaceVisited(CornerIndex corner_id) const
```

AST · строки 126–131

```
127 Если (corner_id < 0)
128   Возвращает true
130 Возвращает visited_faces_[corner_table_->Face(corner_id).value()]
```

<a id="sym-421314"></a>

## draco::MeshEdgebreakerDecoderImpl::SetOppositeCorners

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 133 · function

```
void draco::MeshEdgebreakerDecoderImpl::SetOppositeCorners(CornerIndex corner_0,CornerIndex corner_1)
```

AST · строки 133–136

```
134 Вызывает corner_table_->SetOppositeCorner(corner_0, corner_1)
135 Вызывает corner_table_->SetOppositeCorner(corner_1, corner_0)
```

<a id="sym-421315"></a>

## draco::MeshEdgebreakerDecoderImpl::AttributeData::AttributeData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl.h, строка 210 · function

```
draco::MeshEdgebreakerDecoderImpl::AttributeData::AttributeData()
```

AST · строки 210–210

```
210 Инициализирует — : decoder_id(-1), is_connectivity_used(true)
210 Пустое тело функции.
```

<a id="sym-421316"></a>

## draco::MeshEdgebreakerDecoderImplInterface::~MeshEdgebreakerDecoderImplInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl_interface.h, строка 30 · prototype

```
draco::MeshEdgebreakerDecoderImplInterface::~MeshEdgebreakerDecoderImplInterface()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421317"></a>

## draco::MeshEdgebreakerDecoderImplInterface::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl_interface.h, строка 31 · prototype

```
bool draco::MeshEdgebreakerDecoderImplInterface::Init(MeshEdgebreakerDecoder * decoder)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421318"></a>

## draco::MeshEdgebreakerDecoderImplInterface::GetAttributeCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl_interface.h, строка 33 · prototype

```
const MeshAttributeCornerTable * draco::MeshEdgebreakerDecoderImplInterface::GetAttributeCornerTable(int att_id) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421319"></a>

## draco::MeshEdgebreakerDecoderImplInterface::GetAttributeEncodingData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl_interface.h, строка 35 · prototype

```
const MeshAttributeIndicesEncodingData * draco::MeshEdgebreakerDecoderImplInterface::GetAttributeEncodingData(int att_id) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421320"></a>

## draco::MeshEdgebreakerDecoderImplInterface::CreateAttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl_interface.h, строка 37 · prototype

```
bool draco::MeshEdgebreakerDecoderImplInterface::CreateAttributesDecoder(int32_t att_decoder_id)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421321"></a>

## draco::MeshEdgebreakerDecoderImplInterface::DecodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl_interface.h, строка 38 · prototype

```
bool draco::MeshEdgebreakerDecoderImplInterface::DecodeConnectivity()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421322"></a>

## draco::MeshEdgebreakerDecoderImplInterface::OnAttributesDecoded

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl_interface.h, строка 39 · prototype

```
bool draco::MeshEdgebreakerDecoderImplInterface::OnAttributesDecoded()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421323"></a>

## draco::MeshEdgebreakerDecoderImplInterface::GetDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl_interface.h, строка 41 · prototype

```
MeshEdgebreakerDecoder * draco::MeshEdgebreakerDecoderImplInterface::GetDecoder() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421324"></a>

## draco::MeshEdgebreakerDecoderImplInterface::GetCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_decoder_impl_interface.h, строка 42 · prototype

```
const CornerTable * draco::MeshEdgebreakerDecoderImplInterface::GetCornerTable() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421325"></a>

## draco::MeshEdgebreakerEncoder::MeshEdgebreakerEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 32 · prototype

```
draco::MeshEdgebreakerEncoder::MeshEdgebreakerEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421326"></a>

## draco::MeshEdgebreakerEncoder::GetCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 34 · function

```
const CornerTable * draco::MeshEdgebreakerEncoder::GetCornerTable() const
```

Возвращает результат impl_->GetCornerTable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–36

```
35 Возвращает impl_->GetCornerTable()
```

<a id="sym-421327"></a>

## draco::MeshEdgebreakerEncoder::GetAttributeCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 38 · function

```
const MeshAttributeCornerTable * draco::MeshEdgebreakerEncoder::GetAttributeCornerTable(int att_id) const
```

Возвращает результат impl_->GetAttributeCornerTable с аргументами att_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает impl_->GetAttributeCornerTable(att_id)
```

<a id="sym-421328"></a>

## draco::MeshEdgebreakerEncoder::GetAttributeEncodingData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 43 · function

```
const MeshAttributeIndicesEncodingData * draco::MeshEdgebreakerEncoder::GetAttributeEncodingData(int att_id) const
```

Возвращает результат impl_->GetAttributeEncodingData с аргументами att_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает impl_->GetAttributeEncodingData(att_id)
```

<a id="sym-421329"></a>

## draco::MeshEdgebreakerEncoder::GetEncodingMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 48 · function

```
uint8_t draco::MeshEdgebreakerEncoder::GetEncodingMethod() const
```

AST · строки 48–50

```
49 Возвращает MESH_EDGEBREAKER_ENCODING
```

<a id="sym-421330"></a>

## draco::MeshEdgebreakerEncoder::InitializeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 53 · prototype

```
bool draco::MeshEdgebreakerEncoder::InitializeEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421331"></a>

## draco::MeshEdgebreakerEncoder::EncodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 54 · prototype

```
Status draco::MeshEdgebreakerEncoder::EncodeConnectivity()
```

Реализация для этой записи пока не установлена.

<a id="sym-421332"></a>

## draco::MeshEdgebreakerEncoder::GenerateAttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 55 · prototype

```
bool draco::MeshEdgebreakerEncoder::GenerateAttributesEncoder(int32_t att_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421333"></a>

## draco::MeshEdgebreakerEncoder::EncodeAttributesEncoderIdentifier

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 56 · prototype

```
bool draco::MeshEdgebreakerEncoder::EncodeAttributesEncoderIdentifier(int32_t att_encoder_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421334"></a>

## draco::MeshEdgebreakerEncoder::ComputeNumberOfEncodedPoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 57 · prototype

```
void draco::MeshEdgebreakerEncoder::ComputeNumberOfEncodedPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-421335"></a>

## draco::MeshEdgebreakerEncoder::ComputeNumberOfEncodedFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder.h, строка 58 · prototype

```
void draco::MeshEdgebreakerEncoder::ComputeNumberOfEncodedFaces()
```

Реализация для этой записи пока не установлена.

<a id="sym-421336"></a>

## draco::MeshEdgebreakerEncoderImpl::MeshEdgebreakerEncoderImpl

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 36 · prototype

```
draco::MeshEdgebreakerEncoderImpl::MeshEdgebreakerEncoderImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-421337"></a>

## draco::MeshEdgebreakerEncoderImpl::MeshEdgebreakerEncoderImpl

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 37 · prototype

```
draco::MeshEdgebreakerEncoderImpl::MeshEdgebreakerEncoderImpl(const TraversalEncoderT & traversal_encoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-421338"></a>

## draco::MeshEdgebreakerEncoderImpl::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 39 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::Init(MeshEdgebreakerEncoder * encoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-421339"></a>

## draco::MeshEdgebreakerEncoderImpl::GetAttributeCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 41 · prototype

```
const MeshAttributeCornerTable * draco::MeshEdgebreakerEncoderImpl::GetAttributeCornerTable(int att_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421340"></a>

## draco::MeshEdgebreakerEncoderImpl::GetAttributeEncodingData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 43 · prototype

```
const MeshAttributeIndicesEncodingData * draco::MeshEdgebreakerEncoderImpl::GetAttributeEncodingData(int att_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421341"></a>

## draco::MeshEdgebreakerEncoderImpl::GenerateAttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 46 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::GenerateAttributesEncoder(int32_t att_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421342"></a>

## draco::MeshEdgebreakerEncoderImpl::EncodeAttributesEncoderIdentifier

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 47 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::EncodeAttributesEncoderIdentifier(int32_t att_encoder_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421343"></a>

## draco::MeshEdgebreakerEncoderImpl::EncodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 48 · prototype

```
Status draco::MeshEdgebreakerEncoderImpl::EncodeConnectivity()
```

Реализация для этой записи пока не установлена.

<a id="sym-421344"></a>

## draco::MeshEdgebreakerEncoderImpl::GetCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 50 · function

```
const CornerTable * draco::MeshEdgebreakerEncoderImpl::GetCornerTable() const
```

Возвращает результат corner_table_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает corner_table_.get()
```

<a id="sym-421345"></a>

## draco::MeshEdgebreakerEncoderImpl::IsFaceEncoded

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 53 · function

```
bool draco::MeshEdgebreakerEncoderImpl::IsFaceEncoded(FaceIndex fi) const
```

AST · строки 53–55

```
54 Возвращает visited_faces_[fi.value()]
```

<a id="sym-421346"></a>

## draco::MeshEdgebreakerEncoderImpl::GetEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 56 · function

```
MeshEdgebreakerEncoder * draco::MeshEdgebreakerEncoderImpl::GetEncoder() const
```

AST · строки 56–56

```
56 Возвращает encoder_
```

<a id="sym-421347"></a>

## draco::MeshEdgebreakerEncoderImpl::InitAttributeData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 61 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::InitAttributeData()
```

Комментарий исходника

```
Initializes data needed for encoding non-position attributes.
Returns false on error.
```

<a id="sym-421348"></a>

## draco::MeshEdgebreakerEncoderImpl::CreateVertexTraversalSequencer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 65 · prototype

```
std::unique_ptr<PointsSequencer> draco::MeshEdgebreakerEncoderImpl::CreateVertexTraversalSequencer(MeshAttributeIndicesEncodingData * encoding_data)
```

Комментарий исходника

```
Creates a vertex traversal sequencer for the specified |TraverserT| type.
```

<a id="sym-421349"></a>

## draco::MeshEdgebreakerEncoderImpl::FindInitFaceConfiguration

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 73 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::FindInitFaceConfiguration(FaceIndex face_id,CornerIndex * out_corner_id) const
```

Комментарий исходника

```
Finds the configuration of the initial face that starts the traversal.
Configurations are determined by location of holes around the init face
and they are described in mesh_edgebreaker_shared.h.
Returns true if the face configuration is interior and false if it is
exterior.
```

<a id="sym-421350"></a>

## draco::MeshEdgebreakerEncoderImpl::EncodeConnectivityFromCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 77 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::EncodeConnectivityFromCorner(CornerIndex corner_id)
```

Комментарий исходника

```
Encodes the connectivity between vertices.
```

<a id="sym-421351"></a>

## draco::MeshEdgebreakerEncoderImpl::EncodeHole

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 83 · prototype

```
int draco::MeshEdgebreakerEncoderImpl::EncodeHole(CornerIndex start_corner_id,bool encode_first_vertex)
```

Комментарий исходника

```
Encodes all vertices of a hole starting at start_corner_id.
The vertex associated with the first corner is encoded only if
|encode_first_vertex| is true.
Returns the number of encoded hole vertices.
```

<a id="sym-421352"></a>

## draco::MeshEdgebreakerEncoderImpl::EncodeSplitData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 87 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::EncodeSplitData()
```

Комментарий исходника

```
Encodes topology split data.
Returns nullptr on error.
```

<a id="sym-421353"></a>

## draco::MeshEdgebreakerEncoderImpl::GetRightCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 89 · prototype

```
CornerIndex draco::MeshEdgebreakerEncoderImpl::GetRightCorner(CornerIndex corner_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421354"></a>

## draco::MeshEdgebreakerEncoderImpl::GetLeftCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 90 · prototype

```
CornerIndex draco::MeshEdgebreakerEncoderImpl::GetLeftCorner(CornerIndex corner_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421355"></a>

## draco::MeshEdgebreakerEncoderImpl::IsRightFaceVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 92 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::IsRightFaceVisited(CornerIndex corner_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421356"></a>

## draco::MeshEdgebreakerEncoderImpl::IsLeftFaceVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 93 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::IsLeftFaceVisited(CornerIndex corner_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421357"></a>

## draco::MeshEdgebreakerEncoderImpl::IsVertexVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 94 · function

```
bool draco::MeshEdgebreakerEncoderImpl::IsVertexVisited(VertexIndex vert_id) const
```

AST · строки 94–96

```
95 Возвращает visited_vertex_ids_[vert_id.value()]
```

<a id="sym-421358"></a>

## draco::MeshEdgebreakerEncoderImpl::FindHoles

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 99 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::FindHoles()
```

Комментарий исходника

```
Finds and stores data about all holes in the input mesh.
```

<a id="sym-421359"></a>

## draco::MeshEdgebreakerEncoderImpl::GetSplitSymbolIdOnFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 103 · prototype

```
int draco::MeshEdgebreakerEncoderImpl::GetSplitSymbolIdOnFace(int face_id) const
```

Комментарий исходника

```
For faces encoded with symbol TOPOLOGY_S (split), this method returns
the encoded symbol id or -1 if the face wasn't encoded by a split symbol.
```

<a id="sym-421360"></a>

## draco::MeshEdgebreakerEncoderImpl::CheckAndStoreTopologySplitEvent

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 109 · prototype

```
void draco::MeshEdgebreakerEncoderImpl::CheckAndStoreTopologySplitEvent(int src_symbol_id,int src_face_id,EdgeFaceName src_edge,int neighbor_face_id)
```

Комментарий исходника

```
Checks whether there is a topology split event on a neighboring face and
stores the event data if necessary. For more info about topology split
events, see description of TopologySplitEventData in
mesh_edgebreaker_shared.h.
```

<a id="sym-421361"></a>

## draco::MeshEdgebreakerEncoderImpl::EncodeAttributeConnectivitiesOnFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 114 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::EncodeAttributeConnectivitiesOnFace(CornerIndex corner)
```

Комментарий исходника

```
Encodes connectivity of all attributes on a newly traversed face.
```

<a id="sym-421362"></a>

## draco::MeshEdgebreakerEncoderImpl::AssignPositionEncodingOrderToAllCorners

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 120 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::AssignPositionEncodingOrderToAllCorners()
```

Комментарий исходника

```
This function is used to to assign correct encoding order of attributes
to unprocessed corners. The encoding order is equal to the order in which
the attributes are going to be processed by the decoder and it is necessary
for proper prediction of attribute values.
```

<a id="sym-421363"></a>

## draco::MeshEdgebreakerEncoderImpl::GenerateEncodingOrderForAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 125 · prototype

```
bool draco::MeshEdgebreakerEncoderImpl::GenerateEncodingOrderForAttributes()
```

Комментарий исходника

```
This function is used to generate encoding order for all non-position
attributes.
Returns false when one or more attributes failed to be processed.
```

<a id="sym-421364"></a>

## draco::MeshEdgebreakerEncoderImpl::AttributeData::AttributeData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl.h, строка 181 · function

```
draco::MeshEdgebreakerEncoderImpl::AttributeData::AttributeData()
```

AST · строки 181–181

```
181 Инициализирует — : attribute_index(-1), is_connectivity_used(true)
181 Пустое тело функции.
```

<a id="sym-421365"></a>

## draco::MeshEdgebreakerEncoderImplInterface::~MeshEdgebreakerEncoderImplInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl_interface.h, строка 35 · prototype

```
draco::MeshEdgebreakerEncoderImplInterface::~MeshEdgebreakerEncoderImplInterface()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421366"></a>

## draco::MeshEdgebreakerEncoderImplInterface::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl_interface.h, строка 36 · prototype

```
bool draco::MeshEdgebreakerEncoderImplInterface::Init(MeshEdgebreakerEncoder * encoder)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421367"></a>

## draco::MeshEdgebreakerEncoderImplInterface::GetAttributeCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl_interface.h, строка 38 · prototype

```
const MeshAttributeCornerTable * draco::MeshEdgebreakerEncoderImplInterface::GetAttributeCornerTable(int att_id) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421368"></a>

## draco::MeshEdgebreakerEncoderImplInterface::GetAttributeEncodingData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl_interface.h, строка 40 · prototype

```
const MeshAttributeIndicesEncodingData * draco::MeshEdgebreakerEncoderImplInterface::GetAttributeEncodingData(int att_id) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421369"></a>

## draco::MeshEdgebreakerEncoderImplInterface::GenerateAttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl_interface.h, строка 42 · prototype

```
bool draco::MeshEdgebreakerEncoderImplInterface::GenerateAttributesEncoder(int32_t att_id)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421370"></a>

## draco::MeshEdgebreakerEncoderImplInterface::EncodeAttributesEncoderIdentifier

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl_interface.h, строка 43 · prototype

```
bool draco::MeshEdgebreakerEncoderImplInterface::EncodeAttributesEncoderIdentifier(int32_t att_encoder_id)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421371"></a>

## draco::MeshEdgebreakerEncoderImplInterface::EncodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl_interface.h, строка 44 · prototype

```
Status draco::MeshEdgebreakerEncoderImplInterface::EncodeConnectivity()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421372"></a>

## draco::MeshEdgebreakerEncoderImplInterface::GetCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl_interface.h, строка 47 · prototype

```
const CornerTable * draco::MeshEdgebreakerEncoderImplInterface::GetCornerTable() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421373"></a>

## draco::MeshEdgebreakerEncoderImplInterface::IsFaceEncoded

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl_interface.h, строка 50 · prototype

```
bool draco::MeshEdgebreakerEncoderImplInterface::IsFaceEncoded(FaceIndex fi) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421374"></a>

## draco::MeshEdgebreakerEncoderImplInterface::GetEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_encoder_impl_interface.h, строка 52 · prototype

```
MeshEdgebreakerEncoder * draco::MeshEdgebreakerEncoderImplInterface::GetEncoder() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421375"></a>

## draco::HoleEventData::HoleEventData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_shared.h, строка 118 · function

```
draco::HoleEventData::HoleEventData()
```

AST · строки 118–118

```
118 Инициализирует — : symbol_id(0)
118 Пустое тело функции.
```

<a id="sym-421376"></a>

## draco::HoleEventData::HoleEventData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_shared.h, строка 119 · function

```
draco::HoleEventData::HoleEventData(int32_t sym_id)
```

AST · строки 119–119

```
119 Инициализирует — : symbol_id(sym_id)
119 Пустое тело функции.
```

<a id="sym-421377"></a>

## draco::MeshEdgebreakerTraversalDecoder::MeshEdgebreakerTraversalDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 32 · function

```
draco::MeshEdgebreakerTraversalDecoder::MeshEdgebreakerTraversalDecoder()
```

AST · строки 32–35

```
33 Инициализирует — : attribute_connectivity_decoders_(nullptr), num_attribute_data_(0), decoder_impl_(nullptr)
35 Пустое тело функции.
```

<a id="sym-421378"></a>

## draco::MeshEdgebreakerTraversalDecoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 36 · function

```
void draco::MeshEdgebreakerTraversalDecoder::Init(MeshEdgebreakerDecoderImplInterface * decoder)
```

AST · строки 36–41

```
37 Записывает в decoder_impl_ значение decoder
38 Вызывает buffer_.Init(decoder->GetDecoder()->buffer()->data_head(), decoder->GetDecoder()->buffer()->remaining_size(), decoder->GetDecoder()->buffer()->bitstream_version())
```

<a id="sym-421379"></a>

## draco::MeshEdgebreakerTraversalDecoder::BitstreamVersion

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 44 · function

```
uint16_t draco::MeshEdgebreakerTraversalDecoder::BitstreamVersion() const
```

AST · строки 44–46

```
45 Возвращает decoder_impl_->GetDecoder()->bitstream_version()
```

<a id="sym-421380"></a>

## draco::MeshEdgebreakerTraversalDecoder::SetNumEncodedVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 50 · function

```
void draco::MeshEdgebreakerTraversalDecoder::SetNumEncodedVertices(int)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-421381"></a>

## draco::MeshEdgebreakerTraversalDecoder::SetNumAttributeData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 54 · function

```
void draco::MeshEdgebreakerTraversalDecoder::SetNumAttributeData(int num_data)
```

Выполняет присваивание num_attribute_data_ из num_data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в num_attribute_data_ значение num_data
```

<a id="sym-421382"></a>

## draco::MeshEdgebreakerTraversalDecoder::Start

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 59 · function

```
bool draco::MeshEdgebreakerTraversalDecoder::Start(DecoderBuffer * out_buffer)
```

AST · строки 59–75

```
62 Если (!DecodeTraversalSymbols())
63   Возвращает false
66 Если (!DecodeStartFaces())
67   Возвращает false
70 Если (!DecodeAttributeSeams())
71   Возвращает false
73 Записывает в *out_buffer значение buffer_
74 Возвращает true
```

<a id="sym-421383"></a>

## draco::MeshEdgebreakerTraversalDecoder::DecodeStartFaceConfiguration

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 78 · function

```
bool draco::MeshEdgebreakerTraversalDecoder::DecodeStartFaceConfiguration()
```

AST с фрагментами · строки 78–90

```
79 Объявляет — uint32_t face_configuration;
80 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
81   Если (buffer_.bitstream_version() < DRACO_BITSTREAM_VERSION(2, 2))
82     Вызывает start_face_buffer_.DecodeLeastSignificantBits32(1, &face_configuration)
84   Фрагмент с неоднозначным синтаксисом — else
87 Записывает в face_configuration значение start_face_decoder_.DecodeNextBit()
89 Возвращает face_configuration
```

<a id="sym-421384"></a>

## draco::MeshEdgebreakerTraversalDecoder::DecodeSymbol

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 93 · function

```
uint32_t draco::MeshEdgebreakerTraversalDecoder::DecodeSymbol()
```

AST · строки 93–104

```
94 Объявляет — uint32_t symbol;
95 Вызывает symbol_buffer_.DecodeLeastSignificantBits32(1, &symbol)
96 Если (symbol == TOPOLOGY_C)
97   Возвращает symbol
100 Объявляет — uint32_t symbol_suffix;
101 Вызывает symbol_buffer_.DecodeLeastSignificantBits32(2, &symbol_suffix)
102 Обновляет symbol операцией |= с (symbol_suffix << 1)
103 Возвращает symbol
```

<a id="sym-421385"></a>

## draco::MeshEdgebreakerTraversalDecoder::NewActiveCornerReached

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 107 · function

```
void draco::MeshEdgebreakerTraversalDecoder::NewActiveCornerReached(CornerIndex)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-421386"></a>

## draco::MeshEdgebreakerTraversalDecoder::MergeVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 111 · function

```
void draco::MeshEdgebreakerTraversalDecoder::MergeVertices(VertexIndex,VertexIndex)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-421387"></a>

## draco::MeshEdgebreakerTraversalDecoder::DecodeAttributeSeam

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 117 · function

```
bool draco::MeshEdgebreakerTraversalDecoder::DecodeAttributeSeam(int attribute)
```

AST · строки 117–119

```
118 Возвращает attribute_connectivity_decoders_[attribute].DecodeNextBit()
```

<a id="sym-421388"></a>

## draco::MeshEdgebreakerTraversalDecoder::Done

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 122 · function

```
void draco::MeshEdgebreakerTraversalDecoder::Done()
```

AST с фрагментами · строки 122–135

```
123 Если (symbol_buffer_.bit_decoder_active())
124   Вызывает symbol_buffer_.EndBitDecoding()
126 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
127   Если (buffer_.bitstream_version() < DRACO_BITSTREAM_VERSION(2, 2))
128     Вызывает start_face_buffer_.EndBitDecoding()
130   Фрагмент с неоднозначным синтаксисом — else
133 Вызывает start_face_decoder_.EndDecoding()
```

<a id="sym-421389"></a>

## draco::MeshEdgebreakerTraversalDecoder::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 138 · function

```
DecoderBuffer * draco::MeshEdgebreakerTraversalDecoder::buffer()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 138–138

```
138 Возвращает &buffer_
```

<a id="sym-421390"></a>

## draco::MeshEdgebreakerTraversalDecoder::DecodeTraversalSymbols

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 140 · function

```
bool draco::MeshEdgebreakerTraversalDecoder::DecodeTraversalSymbols()
```

AST · строки 140–152

```
141 Объявляет — uint64_t traversal_size;
142 Записывает в symbol_buffer_ значение buffer_
143 Если (!symbol_buffer_.StartBitDecoding(true, &traversal_size))
144   Возвращает false
146 Записывает в buffer_ значение symbol_buffer_
147 Если (traversal_size > static_cast<uint64_t>(buffer_.remaining_size()))
148   Возвращает false
150 Вызывает buffer_.Advance(traversal_size)
151 Возвращает true
```

<a id="sym-421391"></a>

## draco::MeshEdgebreakerTraversalDecoder::DecodeStartFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 154 · function

```
bool draco::MeshEdgebreakerTraversalDecoder::DecodeStartFaces()
```

AST · строки 154–172

```
156 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
157   Если (buffer_.bitstream_version() < DRACO_BITSTREAM_VERSION(2, 2))
158     Записывает в start_face_buffer_ значение buffer_
159     Объявляет — uint64_t traversal_size;
160     Если (!start_face_buffer_.StartBitDecoding(true, &traversal_size))
161       Возвращает false
163     Записывает в buffer_ значение start_face_buffer_
164     Если (traversal_size > static_cast<uint64_t>(buffer_.remaining_size()))
165       Возвращает false
167     Вызывает buffer_.Advance(traversal_size)
168     Возвращает true
171 Возвращает start_face_decoder_.StartDecoding(&buffer_)
```

<a id="sym-421392"></a>

## draco::MeshEdgebreakerTraversalDecoder::DecodeAttributeSeams

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_decoder.h, строка 174 · function

```
bool draco::MeshEdgebreakerTraversalDecoder::DecodeAttributeSeams()
```

AST · строки 174–186

```
176 Если (num_attribute_data_ > 0)
177   Записывает в attribute_connectivity_decoders_ значение std::unique_ptr<BinaryDecoder[]>( new BinaryDecoder[num_attribute_data_])
179   Цикл — for (int i = 0; i < num_attribute_data_; ++i)
180     Если (!attribute_connectivity_decoders_[i].StartDecoding(&buffer_))
181       Возвращает false
185 Возвращает true
```

<a id="sym-421393"></a>

## draco::MeshEdgebreakerTraversalEncoder::MeshEdgebreakerTraversalEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 33 · function

```
draco::MeshEdgebreakerTraversalEncoder::MeshEdgebreakerTraversalEncoder()
```

AST · строки 33–36

```
34 Инициализирует — : encoder_impl_(nullptr), attribute_connectivity_encoders_(nullptr), num_attribute_data_(0)
36 Пустое тело функции.
```

<a id="sym-421394"></a>

## draco::MeshEdgebreakerTraversalEncoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 37 · function

```
bool draco::MeshEdgebreakerTraversalEncoder::Init(MeshEdgebreakerEncoderImplInterface * encoder)
```

AST · строки 37–40

```
38 Записывает в encoder_impl_ значение encoder
39 Возвращает true
```

<a id="sym-421395"></a>

## draco::MeshEdgebreakerTraversalEncoder::SetNumAttributeData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 44 · function

```
void draco::MeshEdgebreakerTraversalEncoder::SetNumAttributeData(int num_data)
```

Выполняет присваивание num_attribute_data_ из num_data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в num_attribute_data_ значение num_data
```

<a id="sym-421396"></a>

## draco::MeshEdgebreakerTraversalEncoder::Start

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 47 · function

```
void draco::MeshEdgebreakerTraversalEncoder::Start()
```

AST · строки 47–58

```
48 Вызывает start_face_encoder_.StartEncoding()
49 Если (num_attribute_data_ > 0)
52   Записывает в attribute_connectivity_encoders_ значение std::unique_ptr<BinaryEncoder[]>( new BinaryEncoder[num_attribute_data_])
54   Цикл — for (int i = 0; i < num_attribute_data_; ++i)
55     Вызывает attribute_connectivity_encoders_[i].StartEncoding()
```

<a id="sym-421397"></a>

## draco::MeshEdgebreakerTraversalEncoder::EncodeStartFaceConfiguration

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 61 · function

```
void draco::MeshEdgebreakerTraversalEncoder::EncodeStartFaceConfiguration(bool interior)
```

Передаёт управление start_face_encoder_.EncodeBit с аргументами interior. Сам вызов записан как отдельная инструкция.

AST · строки 61–63

```
62 Вызывает start_face_encoder_.EncodeBit(interior)
```

<a id="sym-421398"></a>

## draco::MeshEdgebreakerTraversalEncoder::NewCornerReached

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 67 · function

```
void draco::MeshEdgebreakerTraversalEncoder::NewCornerReached(CornerIndex)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-421399"></a>

## draco::MeshEdgebreakerTraversalEncoder::EncodeSymbol

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 70 · function

```
void draco::MeshEdgebreakerTraversalEncoder::EncodeSymbol(EdgebreakerTopologyBitPattern symbol)
```

Передаёт управление symbols_.push_back с аргументами symbol. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает symbols_.push_back(symbol)
```

<a id="sym-421400"></a>

## draco::MeshEdgebreakerTraversalEncoder::EncodeAttributeSeam

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 78 · function

```
void draco::MeshEdgebreakerTraversalEncoder::EncodeAttributeSeam(int attribute,bool is_seam)
```

AST · строки 78–80

```
79 Вызывает attribute_connectivity_encoders_[attribute].EncodeBit(is_seam ? 1 : 0)
```

<a id="sym-421401"></a>

## draco::MeshEdgebreakerTraversalEncoder::Done

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 83 · function

```
void draco::MeshEdgebreakerTraversalEncoder::Done()
```

AST · строки 83–87

```
84 Вызывает EncodeTraversalSymbols()
85 Вызывает EncodeStartFaces()
86 Вызывает EncodeAttributeSeams()
```

<a id="sym-421402"></a>

## draco::MeshEdgebreakerTraversalEncoder::NumEncodedSymbols

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 90 · function

```
int draco::MeshEdgebreakerTraversalEncoder::NumEncodedSymbols() const
```

AST · строки 90–90

```
90 Возвращает static_cast<int>(symbols_.size())
```

<a id="sym-421403"></a>

## draco::MeshEdgebreakerTraversalEncoder::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 92 · function

```
const EncoderBuffer & draco::MeshEdgebreakerTraversalEncoder::buffer() const
```

Границы Ctags · строки 92–92

```
92 Возвращает traversal_buffer_
```

<a id="sym-421404"></a>

## draco::MeshEdgebreakerTraversalEncoder::EncodeTraversalSymbols

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 95 · function

```
void draco::MeshEdgebreakerTraversalEncoder::EncodeTraversalSymbols()
```

AST · строки 95–106

```
99 Вызывает traversal_buffer_.StartBitEncoding( encoder_impl_->GetEncoder()->mesh()->num_faces() * 3, true)
101 Цикл — for (int i = static_cast<int>(symbols_.size() - 1); i >= 0; --i)
102   Вызывает traversal_buffer_.EncodeLeastSignificantBits32( edge_breaker_topology_bit_pattern_length[symbols_[i]], symbols_[i])
105 Вызывает traversal_buffer_.EndBitEncoding()
```

<a id="sym-421405"></a>

## draco::MeshEdgebreakerTraversalEncoder::EncodeStartFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 108 · function

```
void draco::MeshEdgebreakerTraversalEncoder::EncodeStartFaces()
```

Передаёт управление start_face_encoder_.EndEncoding с аргументами &traversal_buffer_. Сам вызов записан как отдельная инструкция.

AST · строки 108–110

```
109 Вызывает start_face_encoder_.EndEncoding(&traversal_buffer_)
```

<a id="sym-421406"></a>

## draco::MeshEdgebreakerTraversalEncoder::EncodeAttributeSeams

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 112 · function

```
void draco::MeshEdgebreakerTraversalEncoder::EncodeAttributeSeams()
```

AST · строки 112–118

```
113 Если (attribute_connectivity_encoders_ != nullptr)
114   Цикл — for (int i = 0; i < num_attribute_data_; ++i)
115     Вызывает attribute_connectivity_encoders_[i].EndEncoding(&traversal_buffer_)
```

<a id="sym-421407"></a>

## draco::MeshEdgebreakerTraversalEncoder::GetOutputBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 120 · function

```
EncoderBuffer * draco::MeshEdgebreakerTraversalEncoder::GetOutputBuffer()
```

Применяет унарный оператор & к traversal_buffer_ и возвращает результат.

AST · строки 120–120

```
120 Возвращает &traversal_buffer_
```

<a id="sym-421408"></a>

## draco::MeshEdgebreakerTraversalEncoder::encoder_impl

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_encoder.h, строка 121 · function

```
const MeshEdgebreakerEncoderImplInterface * draco::MeshEdgebreakerTraversalEncoder::encoder_impl() const
```

AST · строки 121–123

```
122 Возвращает encoder_impl_
```

<a id="sym-421409"></a>

## draco::MeshEdgebreakerTraversalPredictiveDecoder::MeshEdgebreakerTraversalPredictiveDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_decoder.h, строка 31 · function

```
draco::MeshEdgebreakerTraversalPredictiveDecoder::MeshEdgebreakerTraversalPredictiveDecoder()
```

AST · строки 31–35

```
32 Инициализирует — : corner_table_(nullptr), num_vertices_(0), last_symbol_(-1), predicted_symbol_(-1)
35 Пустое тело функции.
```

<a id="sym-421410"></a>

## draco::MeshEdgebreakerTraversalPredictiveDecoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_decoder.h, строка 36 · function

```
void draco::MeshEdgebreakerTraversalPredictiveDecoder::Init(MeshEdgebreakerDecoderImplInterface * decoder)
```

AST · строки 36–39

```
37 Вызывает MeshEdgebreakerTraversalDecoder::Init(decoder)
38 Записывает в corner_table_ значение decoder->GetCornerTable()
```

<a id="sym-421411"></a>

## draco::MeshEdgebreakerTraversalPredictiveDecoder::SetNumEncodedVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_decoder.h, строка 40 · function

```
void draco::MeshEdgebreakerTraversalPredictiveDecoder::SetNumEncodedVertices(int num_vertices)
```

Выполняет присваивание num_vertices_ из num_vertices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в num_vertices_ значение num_vertices
```

<a id="sym-421412"></a>

## draco::MeshEdgebreakerTraversalPredictiveDecoder::Start

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_decoder.h, строка 42 · function

```
bool draco::MeshEdgebreakerTraversalPredictiveDecoder::Start(DecoderBuffer * out_buffer)
```

AST · строки 42–58

```
43 Если (!MeshEdgebreakerTraversalDecoder::Start(out_buffer))
44   Возвращает false
46 Объявляет — int32_t num_split_symbols;
47 Если (!out_buffer->Decode(&num_split_symbols) || num_split_symbols < 0)
48   Возвращает false
49 Если (num_split_symbols >= num_vertices_)
50   Возвращает false
53 Вызывает vertex_valences_.resize(num_vertices_, 0)
54 Если (!prediction_decoder_.StartDecoding(out_buffer))
55   Возвращает false
57 Возвращает true
```

<a id="sym-421413"></a>

## draco::MeshEdgebreakerTraversalPredictiveDecoder::DecodeSymbol

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_decoder.h, строка 60 · function

```
uint32_t draco::MeshEdgebreakerTraversalPredictiveDecoder::DecodeSymbol()
```

AST · строки 60–73

```
62 Если (predicted_symbol_ != -1)
64   Если (prediction_decoder_.DecodeNextBit())
65     Записывает в last_symbol_ значение predicted_symbol_
66     Возвращает predicted_symbol_
71 Записывает в last_symbol_ значение MeshEdgebreakerTraversalDecoder::DecodeSymbol()
72 Возвращает last_symbol_
```

<a id="sym-421414"></a>

## draco::MeshEdgebreakerTraversalPredictiveDecoder::NewActiveCornerReached

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_decoder.h, строка 75 · function

```
void draco::MeshEdgebreakerTraversalPredictiveDecoder::NewActiveCornerReached(CornerIndex corner)
```

AST · строки 75–115

```
76 Объявляет — const CornerIndex next = corner_table_->Next(corner);
77 Объявляет — const CornerIndex prev = corner_table_->Previous(corner);
79 Выбор ветви — switch (last_symbol_)
80   Ветка TOPOLOGY_C
81   Ветка TOPOLOGY_S
82     Обновляет vertex_valences_[corner_table_->Vertex(next).value()] операцией += с 1
83     Обновляет vertex_valences_[corner_table_->Vertex(prev).value()] операцией += с 1
84     Выходит из ближайшего цикла или switch — break;
85   Ветка TOPOLOGY_R
86     Обновляет vertex_valences_[corner_table_->Vertex(corner).value()] операцией += с 1
87     Обновляет vertex_valences_[corner_table_->Vertex(next).value()] операцией += с 1
88     Обновляет vertex_valences_[corner_table_->Vertex(prev).value()] операцией += с 2
89     Выходит из ближайшего цикла или switch — break;
90   Ветка TOPOLOGY_L
91     Обновляет vertex_valences_[corner_table_->Vertex(corner).value()] операцией += с 1
92     Обновляет vertex_valences_[corner_table_->Vertex(next).value()] операцией += с 2
93     Обновляет vertex_valences_[corner_table_->Vertex(prev).value()] операцией += с 1
94     Выходит из ближайшего цикла или switch — break;
95   Ветка TOPOLOGY_E
96     Обновляет vertex_valences_[corner_table_->Vertex(corner).value()] операцией += с 2
97     Обновляет vertex_valences_[corner_table_->Vertex(next).value()] операцией += с 2
98     Обновляет vertex_valences_[corner_table_->Vertex(prev).value()] операцией += с 2
99     Выходит из ближайшего цикла или switch — break;
100   Ветка default
101     Выходит из ближайшего цикла или switch — break;
104 Если (last_symbol_ == TOPOLOGY_C || last_symbol_ == TOPOLOGY_R)
105   Объявляет — const VertexIndex pivot = corner_table_->Vertex(corner_table_->Next(corner));
107   Если (vertex_valences_[pivot.value()] < 6)
108     Записывает в predicted_symbol_ значение TOPOLOGY_R
109   Иначе
110     Записывает в predicted_symbol_ значение TOPOLOGY_C
112 Иначе
113   Записывает в predicted_symbol_ значение -1
```

<a id="sym-421415"></a>

## draco::MeshEdgebreakerTraversalPredictiveDecoder::MergeVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_decoder.h, строка 117 · function

```
void draco::MeshEdgebreakerTraversalPredictiveDecoder::MergeVertices(VertexIndex dest,VertexIndex source)
```

AST · строки 117–120

```
119 Обновляет vertex_valences_[dest.value()] операцией += с vertex_valences_[source.value()]
```

<a id="sym-421416"></a>

## draco::MeshEdgebreakerTraversalPredictiveEncoder::MeshEdgebreakerTraversalPredictiveEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_encoder.h, строка 31 · function

```
draco::MeshEdgebreakerTraversalPredictiveEncoder::MeshEdgebreakerTraversalPredictiveEncoder()
```

AST · строки 31–36

```
32 Инициализирует — : corner_table_(nullptr), prev_symbol_(-1), num_split_symbols_(0), last_corner_(kInvalidCornerIndex), num_symbols_(0)
36 Пустое тело функции.
```

<a id="sym-421417"></a>

## draco::MeshEdgebreakerTraversalPredictiveEncoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_encoder.h, строка 38 · function

```
bool draco::MeshEdgebreakerTraversalPredictiveEncoder::Init(MeshEdgebreakerEncoderImplInterface * encoder)
```

AST · строки 38–49

```
39 Если (!MeshEdgebreakerTraversalEncoder::Init(encoder))
40   Возвращает false
42 Записывает в corner_table_ значение encoder->GetCornerTable()
44 Вызывает vertex_valences_.resize(corner_table_->num_vertices())
45 Цикл — for (uint32_t i = 0; i < vertex_valences_.size(); ++i)
46   Записывает в vertex_valences_[i] значение corner_table_->Valence(VertexIndex(i))
48 Возвращает true
```

<a id="sym-421418"></a>

## draco::MeshEdgebreakerTraversalPredictiveEncoder::NewCornerReached

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_encoder.h, строка 51 · function

```
void draco::MeshEdgebreakerTraversalPredictiveEncoder::NewCornerReached(CornerIndex corner)
```

Выполняет присваивание last_corner_ из corner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в last_corner_ значение corner
```

<a id="sym-421419"></a>

## draco::MeshEdgebreakerTraversalPredictiveEncoder::ComputePredictedSymbol

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_encoder.h, строка 53 · function

```
int32_t draco::MeshEdgebreakerTraversalPredictiveEncoder::ComputePredictedSymbol(VertexIndex pivot)
```

AST · строки 53–64

```
54 Объявляет — const int valence = vertex_valences_[pivot.value()];
55 Если (valence < 0)
58   Возвращает TOPOLOGY_INVALID
60 Если (valence < 6)
61   Возвращает TOPOLOGY_R
63 Возвращает TOPOLOGY_C
```

<a id="sym-421420"></a>

## draco::MeshEdgebreakerTraversalPredictiveEncoder::EncodeSymbol

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_encoder.h, строка 66 · function

```
void draco::MeshEdgebreakerTraversalPredictiveEncoder::EncodeSymbol(EdgebreakerTopologyBitPattern symbol)
```

AST · строки 66–134

```
67 Операция — ++num_symbols_
72 Объявляет — int32_t predicted_symbol = -1;
73 Объявляет — const CornerIndex next = corner_table_->Next(last_corner_);
74 Объявляет — const CornerIndex prev = corner_table_->Previous(last_corner_);
75 Выбор ветви — switch (symbol)
76   Ветка TOPOLOGY_C
78     Записывает в predicted_symbol значение ComputePredictedSymbol(corner_table_->Vertex(next))
79     Операция — FALLTHROUGH_INTENDED
80   Ветка TOPOLOGY_S
82     Обновляет vertex_valences_[corner_table_->Vertex(next).value()] операцией -= с 1
83     Обновляет vertex_valences_[corner_table_->Vertex(prev).value()] операцией -= с 1
84     Если (symbol == TOPOLOGY_S)
94       Записывает в vertex_valences_[corner_table_->Vertex(last_corner_).value()] значение -1
95       Операция — ++num_split_symbols_
97     Выходит из ближайшего цикла или switch — break;
98   Ветка TOPOLOGY_R
100     Записывает в predicted_symbol значение ComputePredictedSymbol(corner_table_->Vertex(next))
102     Обновляет vertex_valences_[corner_table_->Vertex(last_corner_).value()] операцией -= с 1
103     Обновляет vertex_valences_[corner_table_->Vertex(next).value()] операцией -= с 1
104     Обновляет vertex_valences_[corner_table_->Vertex(prev).value()] операцией -= с 2
105     Выходит из ближайшего цикла или switch — break;
106   Ветка TOPOLOGY_L
107     Обновляет vertex_valences_[corner_table_->Vertex(last_corner_).value()] операцией -= с 1
108     Обновляет vertex_valences_[corner_table_->Vertex(next).value()] операцией -= с 2
109     Обновляет vertex_valences_[corner_table_->Vertex(prev).value()] операцией -= с 1
110     Выходит из ближайшего цикла или switch — break;
111   Ветка TOPOLOGY_E
112     Обновляет vertex_valences_[corner_table_->Vertex(last_corner_).value()] операцией -= с 2
113     Обновляет vertex_valences_[corner_table_->Vertex(next).value()] операцией -= с 2
114     Обновляет vertex_valences_[corner_table_->Vertex(prev).value()] операцией -= с 2
115     Выходит из ближайшего цикла или switch — break;
116   Ветка default
117     Выходит из ближайшего цикла или switch — break;
120 Объявляет — bool store_prev_symbol = true;
121 Если (predicted_symbol != -1)
122   Если (predicted_symbol == prev_symbol_)
123     Вызывает predictions_.push_back(true)
124     Записывает в store_prev_symbol значение false
125   Иначе
125     Если (prev_symbol_ != -1)
126       Вызывает predictions_.push_back(false)
129 Если (store_prev_symbol && prev_symbol_ != -1)
130   Вызывает MeshEdgebreakerTraversalEncoder::EncodeSymbol( static_cast<EdgebreakerTopologyBitPattern>(prev_symbol_))
133 Записывает в prev_symbol_ значение symbol
```

<a id="sym-421421"></a>

## draco::MeshEdgebreakerTraversalPredictiveEncoder::Done

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_encoder.h, строка 136 · function

```
void draco::MeshEdgebreakerTraversalPredictiveEncoder::Done()
```

AST · строки 136–153

```
138 Если (prev_symbol_ != -1)
139   Вызывает MeshEdgebreakerTraversalEncoder::EncodeSymbol( static_cast<EdgebreakerTopologyBitPattern>(prev_symbol_))
143 Вызывает MeshEdgebreakerTraversalEncoder::Done()
145 Вызывает GetOutputBuffer()->Encode(num_split_symbols_)
147 Объявляет — BinaryEncoder prediction_encoder;
148 Вызывает prediction_encoder.StartEncoding()
149 Цикл — for (int i = static_cast<int>(predictions_.size()) - 1; i >= 0; --i)
150   Вызывает prediction_encoder.EncodeBit(predictions_[i])
152 Вызывает prediction_encoder.EndEncoding(GetOutputBuffer())
```

<a id="sym-421422"></a>

## draco::MeshEdgebreakerTraversalPredictiveEncoder::NumEncodedSymbols

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_predictive_encoder.h, строка 155 · function

```
int draco::MeshEdgebreakerTraversalPredictiveEncoder::NumEncodedSymbols() const
```

AST · строки 155–155

```
155 Возвращает num_symbols_
```

<a id="sym-421423"></a>

## draco::MeshEdgebreakerTraversalValenceDecoder::MeshEdgebreakerTraversalValenceDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_decoder.h, строка 32 · function

```
draco::MeshEdgebreakerTraversalValenceDecoder::MeshEdgebreakerTraversalValenceDecoder()
```

AST · строки 32–38

```
33 Инициализирует — : corner_table_(nullptr), num_vertices_(0), last_symbol_(-1), active_context_(-1), min_valence_(2), max_valence_(7)
38 Пустое тело функции.
```

<a id="sym-421424"></a>

## draco::MeshEdgebreakerTraversalValenceDecoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_decoder.h, строка 39 · function

```
void draco::MeshEdgebreakerTraversalValenceDecoder::Init(MeshEdgebreakerDecoderImplInterface * decoder)
```

AST · строки 39–42

```
40 Вызывает MeshEdgebreakerTraversalDecoder::Init(decoder)
41 Записывает в corner_table_ значение decoder->GetCornerTable()
```

<a id="sym-421425"></a>

## draco::MeshEdgebreakerTraversalValenceDecoder::SetNumEncodedVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_decoder.h, строка 43 · function

```
void draco::MeshEdgebreakerTraversalValenceDecoder::SetNumEncodedVertices(int num_vertices)
```

Выполняет присваивание num_vertices_ из num_vertices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в num_vertices_ значение num_vertices
```

<a id="sym-421426"></a>

## draco::MeshEdgebreakerTraversalValenceDecoder::Start

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_decoder.h, строка 45 · function

```
bool draco::MeshEdgebreakerTraversalValenceDecoder::Start(DecoderBuffer * out_buffer)
```

AST с фрагментами · строки 45–123

```
46 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
47   Если (BitstreamVersion() < DRACO_BITSTREAM_VERSION(2, 2))
48     Если (!MeshEdgebreakerTraversalDecoder::DecodeTraversalSymbols())
49       Возвращает false
53 Если (!MeshEdgebreakerTraversalDecoder::DecodeStartFaces())
54   Возвращает false
56 Если (!MeshEdgebreakerTraversalDecoder::DecodeAttributeSeams())
57   Возвращает false
59 Записывает в *out_buffer значение *buffer()
61 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
62   Если (BitstreamVersion() < DRACO_BITSTREAM_VERSION(2, 2))
63     Объявляет — uint32_t num_split_symbols;
64     Если (BitstreamVersion() < DRACO_BITSTREAM_VERSION(2, 0))
65       Если (!out_buffer->Decode(&num_split_symbols))
66         Возвращает false
68     Иначе
69       Если (!DecodeVarint(&num_split_symbols, out_buffer))
70         Возвращает false
73     Если (num_split_symbols >= static_cast<uint32_t>(num_vertices_))
74       Возвращает false
77     Объявляет — int8_t mode;
78     Если (!out_buffer->Decode(&mode))
79       Возвращает false
81     Если (mode == EDGEBREAKER_VALENCE_MODE_2_7)
82       Записывает в min_valence_ значение 2
83       Записывает в max_valence_ значение 7
84     Иначе
86       Возвращает false
89   Фрагмент с неоднозначным синтаксисом — else
92 Записывает в min_valence_ значение 2
93 Записывает в max_valence_ значение 7
96 Если (num_vertices_ < 0)
97   Возвращает false
100 Вызывает vertex_valences_.resize(num_vertices_, 0)
102 Объявляет — const int num_unique_valences = max_valence_ - min_valence_ + 1;
105 Вызывает context_symbols_.resize(num_unique_valences)
106 Вызывает context_counters_.resize(context_symbols_.size())
107 Цикл — for (int i = 0; i < context_symbols_.size(); ++i)
108   Объявляет — uint32_t num_symbols;
109   Если (!DecodeVarint<uint32_t>(&num_symbols, out_buffer))
110     Возвращает false
112   Если (num_symbols > static_cast<uint32_t>(corner_table_->num_faces()))
113     Возвращает false
115   Если (num_symbols > 0)
116     Вызывает context_symbols_[i].resize(num_symbols)
117     Вызывает DecodeSymbols(num_symbols, 1, out_buffer, context_symbols_[i].data())
119     Записывает в context_counters_[i] значение num_symbols
122 Возвращает true
```

<a id="sym-421427"></a>

## draco::MeshEdgebreakerTraversalValenceDecoder::DecodeSymbol

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_decoder.h, строка 125 · function

```
uint32_t draco::MeshEdgebreakerTraversalValenceDecoder::DecodeSymbol()
```

AST с фрагментами · строки 125–153

```
127 Если (active_context_ != -1)
128   Объявляет — const int context_counter = --context_counters_[active_context_];
129   Если (context_counter < 0)
130     Возвращает TOPOLOGY_INVALID
132   Объявляет — const uint32_t symbol_id = context_symbols_[active_context_][context_counter];
134   Если (symbol_id > 4)
135     Возвращает TOPOLOGY_INVALID
137   Записывает в last_symbol_ значение edge_breaker_symbol_to_topology_id[symbol_id]
138 Иначе
139   Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
140     Если (BitstreamVersion() < DRACO_BITSTREAM_VERSION(2, 2))
143       Записывает в last_symbol_ значение MeshEdgebreakerTraversalDecoder::DecodeSymbol()
145     Фрагмент с неоднозначным синтаксисом — else
149   Записывает в last_symbol_ значение TOPOLOGY_E
152 Возвращает last_symbol_
```

<a id="sym-421428"></a>

## draco::MeshEdgebreakerTraversalValenceDecoder::NewActiveCornerReached

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_decoder.h, строка 155 · function

```
void draco::MeshEdgebreakerTraversalValenceDecoder::NewActiveCornerReached(CornerIndex corner)
```

AST · строки 155–196

```
156 Объявляет — const CornerIndex next = corner_table_->Next(corner);
157 Объявляет — const CornerIndex prev = corner_table_->Previous(corner);
159 Выбор ветви — switch (last_symbol_)
160   Ветка TOPOLOGY_C
161   Ветка TOPOLOGY_S
162     Обновляет vertex_valences_[corner_table_->Vertex(next)] операцией += с 1
163     Обновляет vertex_valences_[corner_table_->Vertex(prev)] операцией += с 1
164     Выходит из ближайшего цикла или switch — break;
165   Ветка TOPOLOGY_R
166     Обновляет vertex_valences_[corner_table_->Vertex(corner)] операцией += с 1
167     Обновляет vertex_valences_[corner_table_->Vertex(next)] операцией += с 1
168     Обновляет vertex_valences_[corner_table_->Vertex(prev)] операцией += с 2
169     Выходит из ближайшего цикла или switch — break;
170   Ветка TOPOLOGY_L
171     Обновляет vertex_valences_[corner_table_->Vertex(corner)] операцией += с 1
172     Обновляет vertex_valences_[corner_table_->Vertex(next)] операцией += с 2
173     Обновляет vertex_valences_[corner_table_->Vertex(prev)] операцией += с 1
174     Выходит из ближайшего цикла или switch — break;
175   Ветка TOPOLOGY_E
176     Обновляет vertex_valences_[corner_table_->Vertex(corner)] операцией += с 2
177     Обновляет vertex_valences_[corner_table_->Vertex(next)] операцией += с 2
178     Обновляет vertex_valences_[corner_table_->Vertex(prev)] операцией += с 2
179     Выходит из ближайшего цикла или switch — break;
180   Ветка default
181     Выходит из ближайшего цикла или switch — break;
185 Объявляет — const int active_valence = vertex_valences_[corner_table_->Vertex(next)];
186 Объявляет — int clamped_valence;
187 Если (active_valence < min_valence_)
188   Записывает в clamped_valence значение min_valence_
189 Иначе
189   Если (active_valence > max_valence_)
190     Записывает в clamped_valence значение max_valence_
191   Иначе
192     Записывает в clamped_valence значение active_valence
195 Записывает в active_context_ значение (clamped_valence - min_valence_)
```

<a id="sym-421429"></a>

## draco::MeshEdgebreakerTraversalValenceDecoder::MergeVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_decoder.h, строка 198 · function

```
void draco::MeshEdgebreakerTraversalValenceDecoder::MergeVertices(VertexIndex dest,VertexIndex source)
```

AST · строки 198–201

```
200 Обновляет vertex_valences_[dest] операцией += с vertex_valences_[source]
```

<a id="sym-421430"></a>

## draco::MeshEdgebreakerTraversalValenceEncoder::MeshEdgebreakerTraversalValenceEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_encoder.h, строка 37 · function

```
draco::MeshEdgebreakerTraversalValenceEncoder::MeshEdgebreakerTraversalValenceEncoder()
```

AST · строки 37–43

```
38 Инициализирует — : corner_table_(nullptr), prev_symbol_(-1), last_corner_(kInvalidCornerIndex), num_symbols_(0), min_valence_(2), max_valence_(7)
43 Пустое тело функции.
```

<a id="sym-421431"></a>

## draco::MeshEdgebreakerTraversalValenceEncoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_encoder.h, строка 45 · function

```
bool draco::MeshEdgebreakerTraversalValenceEncoder::Init(MeshEdgebreakerEncoderImplInterface * encoder)
```

AST · строки 45–71

```
46 Если (!MeshEdgebreakerTraversalEncoder::Init(encoder))
47   Возвращает false
49 Записывает в min_valence_ значение 2
50 Записывает в max_valence_ значение 7
51 Записывает в corner_table_ значение encoder->GetCornerTable()
54 Вызывает vertex_valences_.resize(corner_table_->num_vertices())
55 Цикл — for (VertexIndex i(0); i < static_cast<uint32_t>(vertex_valences_.size()); ++i)
57   Записывает в vertex_valences_[i] значение corner_table_->Valence(VertexIndex(i))
63 Вызывает corner_to_vertex_map_.resize(corner_table_->num_corners())
64 Цикл — for (CornerIndex i(0); i < corner_table_->num_corners(); ++i)
65   Записывает в corner_to_vertex_map_[i] значение corner_table_->Vertex(i)
67 Объявляет — const int32_t num_unique_valences = max_valence_ - min_valence_ + 1;
69 Вызывает context_symbols_.resize(num_unique_valences)
70 Возвращает true
```

<a id="sym-421432"></a>

## draco::MeshEdgebreakerTraversalValenceEncoder::NewCornerReached

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_encoder.h, строка 73 · function

```
void draco::MeshEdgebreakerTraversalValenceEncoder::NewCornerReached(CornerIndex corner)
```

Выполняет присваивание last_corner_ из corner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в last_corner_ значение corner
```

<a id="sym-421433"></a>

## draco::MeshEdgebreakerTraversalValenceEncoder::EncodeSymbol

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_encoder.h, строка 75 · function

```
void draco::MeshEdgebreakerTraversalValenceEncoder::EncodeSymbol(EdgebreakerTopologyBitPattern symbol)
```

AST · строки 75–185

```
76 Операция — ++num_symbols_
83 Объявляет — const CornerIndex next = corner_table_->Next(last_corner_);
84 Объявляет — const CornerIndex prev = corner_table_->Previous(last_corner_);
89 Объявляет — const int active_valence = vertex_valences_[corner_to_vertex_map_[next]];
90 Выбор ветви — switch (symbol)
91   Ветка TOPOLOGY_C
93     Операция — FALLTHROUGH_INTENDED
94   Ветка TOPOLOGY_S
96     Обновляет vertex_valences_[corner_to_vertex_map_[next]] операцией -= с 1
97     Обновляет vertex_valences_[corner_to_vertex_map_[prev]] операцией -= с 1
98     Если (symbol == TOPOLOGY_S)
118       Объявляет — int num_left_faces = 0;
119       Объявляет — CornerIndex act_c = corner_table_->Opposite(prev);
120       Цикл с условием — while (act_c != kInvalidCornerIndex)
121         Если (encoder_impl()->IsFaceEncoded(corner_table_->Face(act_c)))
122           Выходит из ближайшего цикла или switch — break;
124         Операция — ++num_left_faces
125         Записывает в act_c значение corner_table_->Opposite(corner_table_->Next(act_c))
127       Записывает в vertex_valences_[corner_to_vertex_map_[last_corner_]] значение num_left_faces + 1
132       Объявляет — const int new_vert_id = static_cast<int>(vertex_valences_.size());
133       Объявляет — int num_right_faces = 0;
135       Записывает в act_c значение corner_table_->Opposite(next)
136       Цикл с условием — while (act_c != kInvalidCornerIndex)
137         Если (encoder_impl()->IsFaceEncoded(corner_table_->Face(act_c)))
138           Выходит из ближайшего цикла или switch — break;
140         Операция — ++num_right_faces
142         Записывает в corner_to_vertex_map_[corner_table_->Next(act_c)] значение new_vert_id
143         Записывает в act_c значение corner_table_->Opposite(corner_table_->Previous(act_c))
145       Вызывает vertex_valences_.push_back(num_right_faces + 1)
147     Выходит из ближайшего цикла или switch — break;
148   Ветка TOPOLOGY_R
150     Обновляет vertex_valences_[corner_to_vertex_map_[last_corner_]] операцией -= с 1
151     Обновляет vertex_valences_[corner_to_vertex_map_[next]] операцией -= с 1
152     Обновляет vertex_valences_[corner_to_vertex_map_[prev]] операцией -= с 2
153     Выходит из ближайшего цикла или switch — break;
154   Ветка TOPOLOGY_L
156     Обновляет vertex_valences_[corner_to_vertex_map_[last_corner_]] операцией -= с 1
157     Обновляет vertex_valences_[corner_to_vertex_map_[next]] операцией -= с 2
158     Обновляет vertex_valences_[corner_to_vertex_map_[prev]] операцией -= с 1
159     Выходит из ближайшего цикла или switch — break;
160   Ветка TOPOLOGY_E
161     Обновляет vertex_valences_[corner_to_vertex_map_[last_corner_]] операцией -= с 2
162     Обновляет vertex_valences_[corner_to_vertex_map_[next]] операцией -= с 2
163     Обновляет vertex_valences_[corner_to_vertex_map_[prev]] операцией -= с 2
164     Выходит из ближайшего цикла или switch — break;
165   Ветка default
166     Выходит из ближайшего цикла или switch — break;
169 Если (prev_symbol_ != -1)
170   Объявляет — int clamped_valence;
171   Если (active_valence < min_valence_)
172     Записывает в clamped_valence значение min_valence_
173   Иначе
173     Если (active_valence > max_valence_)
174       Записывает в clamped_valence значение max_valence_
175     Иначе
176       Записывает в clamped_valence значение active_valence
179   Объявляет — const int context = clamped_valence - min_valence_;
180   Вызывает context_symbols_[context].push_back( edge_breaker_topology_to_symbol_id[prev_symbol_])
184 Записывает в prev_symbol_ значение symbol
```

<a id="sym-421434"></a>

## draco::MeshEdgebreakerTraversalValenceEncoder::Done

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_encoder.h, строка 187 · function

```
void draco::MeshEdgebreakerTraversalValenceEncoder::Done()
```

AST · строки 187–202

```
189 Вызывает MeshEdgebreakerTraversalEncoder::EncodeStartFaces()
190 Вызывает MeshEdgebreakerTraversalEncoder::EncodeAttributeSeams()
193 Цикл — for (int i = 0; i < context_symbols_.size(); ++i)
194   Вызывает EncodeVarint<uint32_t>(static_cast<uint32_t>(context_symbols_[i].size()), GetOutputBuffer())
196   Если (context_symbols_[i].size() > 0)
197     Вызывает EncodeSymbols(context_symbols_[i].data(), static_cast<int>(context_symbols_[i].size()), 1, nullptr, GetOutputBuffer())
```

<a id="sym-421435"></a>

## draco::MeshEdgebreakerTraversalValenceEncoder::NumEncodedSymbols

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_edgebreaker_traversal_valence_encoder.h, строка 204 · function

```
int draco::MeshEdgebreakerTraversalValenceEncoder::NumEncodedSymbols() const
```

AST · строки 204–204

```
204 Возвращает num_symbols_
```

<a id="sym-421436"></a>

## draco::MeshEncoder::MeshEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 29 · prototype

```
draco::MeshEncoder::MeshEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421437"></a>

## draco::MeshEncoder::SetMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 33 · prototype

```
void draco::MeshEncoder::SetMesh(const Mesh & m)
```

Комментарий исходника

```
Sets the mesh that is going be encoded. Must be called before the Encode()
method.
```

<a id="sym-421438"></a>

## draco::MeshEncoder::GetGeometryType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 35 · function

```
EncodedGeometryType draco::MeshEncoder::GetGeometryType() const
```

AST · строки 35–37

```
36 Возвращает TRIANGULAR_MESH
```

<a id="sym-421439"></a>

## draco::MeshEncoder::num_encoded_faces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 42 · function

```
size_t draco::MeshEncoder::num_encoded_faces() const
```

AST · строки 42–42

```
42 Возвращает num_encoded_faces_
```

<a id="sym-421440"></a>

## draco::MeshEncoder::GetCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 46 · function

```
const CornerTable * draco::MeshEncoder::GetCornerTable() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–46

```
46 Возвращает nullptr
```

<a id="sym-421441"></a>

## draco::MeshEncoder::GetAttributeCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 49 · function

```
const MeshAttributeCornerTable * draco::MeshEncoder::GetAttributeCornerTable(int) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 49–52

```
51 Возвращает nullptr
```

<a id="sym-421442"></a>

## draco::MeshEncoder::GetAttributeEncodingData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 56 · function

```
const MeshAttributeIndicesEncodingData * draco::MeshEncoder::GetAttributeEncodingData(int) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 56–59

```
58 Возвращает nullptr
```

<a id="sym-421443"></a>

## draco::MeshEncoder::mesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 61 · function

```
const Mesh * draco::MeshEncoder::mesh() const
```

AST · строки 61–61

```
61 Возвращает mesh_
```

<a id="sym-421444"></a>

## draco::MeshEncoder::EncodeGeometryData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 64 · prototype

```
Status draco::MeshEncoder::EncodeGeometryData()
```

Реализация для этой записи пока не установлена.

<a id="sym-421445"></a>

## draco::MeshEncoder::EncodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 67 · prototype

```
Status draco::MeshEncoder::EncodeConnectivity()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421446"></a>

## draco::MeshEncoder::ComputeNumberOfEncodedFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 70 · prototype

```
void draco::MeshEncoder::ComputeNumberOfEncodedFaces()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421447"></a>

## draco::MeshEncoder::set_mesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 72 · function

```
void draco::MeshEncoder::set_mesh(const Mesh * mesh)
```

Выполняет присваивание mesh_ из mesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в mesh_ значение mesh
```

<a id="sym-421448"></a>

## draco::MeshEncoder::set_num_encoded_faces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_encoder.h, строка 73 · function

```
void draco::MeshEncoder::set_num_encoded_faces(size_t num_faces)
```

Выполняет присваивание num_encoded_faces_ из num_faces. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–75

```
74 Записывает в num_encoded_faces_ значение num_faces
```

<a id="sym-421449"></a>

## draco::MeshSequentialDecoder::MeshSequentialDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_decoder.h, строка 25 · prototype

```
draco::MeshSequentialDecoder::MeshSequentialDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421450"></a>

## draco::MeshSequentialDecoder::DecodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_decoder.h, строка 28 · prototype

```
bool draco::MeshSequentialDecoder::DecodeConnectivity()
```

Реализация для этой записи пока не установлена.

<a id="sym-421451"></a>

## draco::MeshSequentialDecoder::CreateAttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_decoder.h, строка 29 · prototype

```
bool draco::MeshSequentialDecoder::CreateAttributesDecoder(int32_t att_decoder_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421452"></a>

## draco::MeshSequentialDecoder::DecodeAndDecompressIndices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_decoder.h, строка 34 · prototype

```
bool draco::MeshSequentialDecoder::DecodeAndDecompressIndices(uint32_t num_faces)
```

Комментарий исходника

```
Decodes face indices that were compressed with an entropy code.
Returns false on error.
```

<a id="sym-421453"></a>

## draco::MeshSequentialEncoder::MeshSequentialEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_encoder.h, строка 38 · prototype

```
draco::MeshSequentialEncoder::MeshSequentialEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421454"></a>

## draco::MeshSequentialEncoder::GetEncodingMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_encoder.h, строка 39 · function

```
uint8_t draco::MeshSequentialEncoder::GetEncodingMethod() const
```

AST · строки 39–41

```
40 Возвращает MESH_SEQUENTIAL_ENCODING
```

<a id="sym-421455"></a>

## draco::MeshSequentialEncoder::EncodeConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_encoder.h, строка 44 · prototype

```
Status draco::MeshSequentialEncoder::EncodeConnectivity()
```

Реализация для этой записи пока не установлена.

<a id="sym-421456"></a>

## draco::MeshSequentialEncoder::GenerateAttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_encoder.h, строка 45 · prototype

```
bool draco::MeshSequentialEncoder::GenerateAttributesEncoder(int32_t att_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421457"></a>

## draco::MeshSequentialEncoder::ComputeNumberOfEncodedPoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_encoder.h, строка 46 · prototype

```
void draco::MeshSequentialEncoder::ComputeNumberOfEncodedPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-421458"></a>

## draco::MeshSequentialEncoder::ComputeNumberOfEncodedFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_encoder.h, строка 47 · prototype

```
void draco::MeshSequentialEncoder::ComputeNumberOfEncodedFaces()
```

Реализация для этой записи пока не установлена.

<a id="sym-421459"></a>

## draco::MeshSequentialEncoder::CompressAndEncodeIndices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/mesh_sequential_encoder.h, строка 51 · prototype

```
bool draco::MeshSequentialEncoder::CompressAndEncodeIndices()
```

Комментарий исходника

```
Returns false on error.
```

<a id="sym-421460"></a>

## draco::DepthFirstTraverser::DepthFirstTraverser

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/depth_first_traverser.h, строка 51 · function

```
draco::DepthFirstTraverser::DepthFirstTraverser()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-421461"></a>

## draco::DepthFirstTraverser::OnTraversalStart

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/depth_first_traverser.h, строка 54 · function

```
void draco::DepthFirstTraverser::OnTraversalStart()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-421462"></a>

## draco::DepthFirstTraverser::OnTraversalEnd

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/depth_first_traverser.h, строка 57 · function

```
void draco::DepthFirstTraverser::OnTraversalEnd()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-421463"></a>

## draco::DepthFirstTraverser::TraverseFromCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/depth_first_traverser.h, строка 59 · function

```
bool draco::DepthFirstTraverser::TraverseFromCorner(CornerIndex corner_id)
```

AST · строки 59–164

```
60 Если (this->IsFaceVisited(corner_id))
61   Возвращает true
64 Вызывает corner_traversal_stack_.clear()
65 Вызывает corner_traversal_stack_.push_back(corner_id)
68 Объявляет — const VertexIndex next_vert = this->corner_table()->Vertex(this->corner_table()->Next(corner_id));
70 Объявляет — const VertexIndex prev_vert = this->corner_table()->Vertex(this->corner_table()->Previous(corner_id));
72 Если (next_vert == kInvalidVertexIndex || prev_vert == kInvalidVertexIndex)
73   Возвращает false
75 Если (!this->IsVertexVisited(next_vert))
76   Вызывает this->MarkVertexVisited(next_vert)
77   Вызывает this->traversal_observer().OnNewVertexVisited( next_vert, this->corner_table()->Next(corner_id))
80 Если (!this->IsVertexVisited(prev_vert))
81   Вызывает this->MarkVertexVisited(prev_vert)
82   Вызывает this->traversal_observer().OnNewVertexVisited( prev_vert, this->corner_table()->Previous(corner_id))
87 Цикл с условием — while (!corner_traversal_stack_.empty())
89   Записывает в corner_id значение corner_traversal_stack_.back()
90   Объявляет — FaceIndex face_id(corner_id.value() / 3);
92   Если (corner_id == kInvalidCornerIndex || this->IsFaceVisited(face_id))
94     Вызывает corner_traversal_stack_.pop_back()
95     Переходит к следующей итерации — continue;
97   Цикл с условием — while (true)
98     Вызывает this->MarkFaceVisited(face_id)
99     Вызывает this->traversal_observer().OnNewFaceVisited(face_id)
100     Объявляет — const VertexIndex vert_id = this->corner_table()->Vertex(corner_id);
101     Если (vert_id == kInvalidVertexIndex)
102       Возвращает false
104     Если (!this->IsVertexVisited(vert_id))
105       Объявляет — const bool on_boundary = this->corner_table()->IsOnBoundary(vert_id);
106       Вызывает this->MarkVertexVisited(vert_id)
107       Вызывает this->traversal_observer().OnNewVertexVisited(vert_id, corner_id)
108       Если (!on_boundary)
109         Записывает в corner_id значение this->corner_table()->GetRightCorner(corner_id)
110         Записывает в face_id значение FaceIndex(corner_id.value() / 3)
111         Переходит к следующей итерации — continue;
117     Объявляет — const CornerIndex right_corner_id = this->corner_table()->GetRightCorner(corner_id);
119     Объявляет — const CornerIndex left_corner_id = this->corner_table()->GetLeftCorner(corner_id);
121     Объявляет — const FaceIndex right_face_id( (right_corner_id == kInvalidCornerIndex ? kInvalidFaceIndex : FaceIndex(right_corner_id.value() / 3)));
125     Объявляет — const FaceIndex left_face_id( (left_corner_id == kInvalidCornerIndex ? kInvalidFaceIndex : FaceIndex(left_corner_id.value() / 3)));
129     Если (this->IsFaceVisited(right_face_id))
131       Если (this->IsFaceVisited(left_face_id))
133         Вызывает corner_traversal_stack_.pop_back()
134         Выходит из ближайшего цикла или switch — break;
135       Иначе
137         Записывает в corner_id значение left_corner_id
138         Записывает в face_id значение left_face_id
140     Иначе
142       Если (this->IsFaceVisited(left_face_id))
144         Записывает в corner_id значение right_corner_id
145         Записывает в face_id значение right_face_id
146       Иначе
153         Записывает в corner_traversal_stack_.back() значение left_corner_id
156         Вызывает corner_traversal_stack_.push_back(right_corner_id)
158         Выходит из ближайшего цикла или switch — break;
163 Возвращает true
```

<a id="sym-421464"></a>

## draco::MaxPredictionDegreeTraverser::MaxPredictionDegreeTraverser

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/max_prediction_degree_traverser.h, строка 55 · function

```
draco::MaxPredictionDegreeTraverser::MaxPredictionDegreeTraverser()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-421465"></a>

## draco::MaxPredictionDegreeTraverser::OnTraversalStart

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/max_prediction_degree_traverser.h, строка 58 · function

```
void draco::MaxPredictionDegreeTraverser::OnTraversalStart()
```

AST · строки 58–60

```
59 Вызывает prediction_degree_.resize(this->corner_table()->num_vertices(), 0)
```

<a id="sym-421466"></a>

## draco::MaxPredictionDegreeTraverser::OnTraversalEnd

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/max_prediction_degree_traverser.h, строка 63 · function

```
void draco::MaxPredictionDegreeTraverser::OnTraversalEnd()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-421467"></a>

## draco::MaxPredictionDegreeTraverser::TraverseFromCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/max_prediction_degree_traverser.h, строка 65 · function

```
bool draco::MaxPredictionDegreeTraverser::TraverseFromCorner(CornerIndex corner_id)
```

AST · строки 65–167

```
66 Если (prediction_degree_.size() == 0)
67   Возвращает true
73 Вызывает traversal_stacks_[0].push_back(corner_id)
74 Записывает в best_priority_ значение 0
77 Объявляет — const VertexIndex next_vert = this->corner_table()->Vertex(this->corner_table()->Next(corner_id));
79 Объявляет — const VertexIndex prev_vert = this->corner_table()->Vertex(this->corner_table()->Previous(corner_id));
81 Если (!this->IsVertexVisited(next_vert))
82   Вызывает this->MarkVertexVisited(next_vert)
83   Вызывает this->traversal_observer().OnNewVertexVisited( next_vert, this->corner_table()->Next(corner_id))
86 Если (!this->IsVertexVisited(prev_vert))
87   Вызывает this->MarkVertexVisited(prev_vert)
88   Вызывает this->traversal_observer().OnNewVertexVisited( prev_vert, this->corner_table()->Previous(corner_id))
91 Объявляет — const VertexIndex tip_vertex = this->corner_table()->Vertex(corner_id);
92 Если (!this->IsVertexVisited(tip_vertex))
93   Вызывает this->MarkVertexVisited(tip_vertex)
94   Вызывает this->traversal_observer().OnNewVertexVisited(tip_vertex, corner_id)
97 Цикл с условием — while ((corner_id = PopNextCornerToTraverse()) != kInvalidCornerIndex)
98   Объявляет — FaceIndex face_id(corner_id.value() / 3);
100   Если (this->IsFaceVisited(face_id))
102     Переходит к следующей итерации — continue;
105   Цикл с условием — while (true)
106     Записывает в face_id значение FaceIndex(corner_id.value() / 3)
107     Вызывает this->MarkFaceVisited(face_id)
108     Вызывает this->traversal_observer().OnNewFaceVisited(face_id)
112     Объявляет — const VertexIndex vert_id = this->corner_table()->Vertex(corner_id);
113     Если (!this->IsVertexVisited(vert_id))
114       Вызывает this->MarkVertexVisited(vert_id)
115       Вызывает this->traversal_observer().OnNewVertexVisited(vert_id, corner_id)
120     Объявляет — const CornerIndex right_corner_id = this->corner_table()->GetRightCorner(corner_id);
122     Объявляет — const CornerIndex left_corner_id = this->corner_table()->GetLeftCorner(corner_id);
124     Объявляет — const FaceIndex right_face_id( (right_corner_id == kInvalidCornerIndex ? kInvalidFaceIndex : FaceIndex(right_corner_id.value() / 3)));
128     Объявляет — const FaceIndex left_face_id( (left_corner_id == kInvalidCornerIndex ? kInvalidFaceIndex : FaceIndex(left_corner_id.value() / 3)));
132     Объявляет — const bool is_right_face_visited = this->IsFaceVisited(right_face_id);
133     Объявляет — const bool is_left_face_visited = this->IsFaceVisited(left_face_id);
135     Если (!is_left_face_visited)
137       Объявляет — const int priority = ComputePriority(left_corner_id);
138       Если (is_right_face_visited && priority <= best_priority_)
143         Записывает в corner_id значение left_corner_id
144         Переходит к следующей итерации — continue;
145       Иначе
146         Вызывает AddCornerToTraversalStack(left_corner_id, priority)
149     Если (!is_right_face_visited)
151       Объявляет — const int priority = ComputePriority(right_corner_id);
152       Если (priority <= best_priority_)
155         Записывает в corner_id значение right_corner_id
156         Переходит к следующей итерации — continue;
157       Иначе
158         Вызывает AddCornerToTraversalStack(right_corner_id, priority)
163     Выходит из ближайшего цикла или switch — break;
166 Возвращает true
```

<a id="sym-421468"></a>

## draco::MaxPredictionDegreeTraverser::PopNextCornerToTraverse

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/max_prediction_degree_traverser.h, строка 173 · function

```
CornerIndex draco::MaxPredictionDegreeTraverser::PopNextCornerToTraverse()
```

AST · строки 173–183

```
174 Цикл — for (int i = best_priority_; i < kMaxPriority; ++i)
175   Если (!traversal_stacks_[i].empty())
176     Объявляет — const CornerIndex ret = traversal_stacks_[i].back();
177     Вызывает traversal_stacks_[i].pop_back()
178     Записывает в best_priority_ значение i
179     Возвращает ret
182 Возвращает kInvalidCornerIndex
```

<a id="sym-421469"></a>

## draco::MaxPredictionDegreeTraverser::AddCornerToTraversalStack

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/max_prediction_degree_traverser.h, строка 185 · function

```
void draco::MaxPredictionDegreeTraverser::AddCornerToTraversalStack(CornerIndex ci,int priority)
```

AST · строки 185–191

```
186 Вызывает traversal_stacks_[priority].push_back(ci)
188 Если (priority < best_priority_)
189   Записывает в best_priority_ значение priority
```

<a id="sym-421470"></a>

## draco::MaxPredictionDegreeTraverser::ComputePriority

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/max_prediction_degree_traverser.h, строка 194 · function

```
int draco::MaxPredictionDegreeTraverser::ComputePriority(CornerIndex corner_id)
```

AST · строки 194–208

```
195 Объявляет — const VertexIndex v_tip = this->corner_table()->Vertex(corner_id);
197 Объявляет — int priority = 0;
198 Если (!this->IsVertexVisited(v_tip))
199   Объявляет — const int degree = ++prediction_degree_[v_tip];
201   Записывает в priority значение (degree > 1 ? 1 : 2)
204 Если (priority >= kMaxPriority)
205   Записывает в priority значение kMaxPriority - 1
207 Возвращает priority
```

<a id="sym-421471"></a>

## draco::MeshAttributeIndicesEncodingObserver::MeshAttributeIndicesEncodingObserver

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/mesh_attribute_indices_encoding_observer.h, строка 32 · function

```
draco::MeshAttributeIndicesEncodingObserver::MeshAttributeIndicesEncodingObserver()
```

AST · строки 32–36

```
33 Инициализирует — : att_connectivity_(nullptr), encoding_data_(nullptr), mesh_(nullptr), sequencer_(nullptr)
36 Пустое тело функции.
```

<a id="sym-421472"></a>

## draco::MeshAttributeIndicesEncodingObserver::MeshAttributeIndicesEncodingObserver

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/mesh_attribute_indices_encoding_observer.h, строка 37 · function

```
draco::MeshAttributeIndicesEncodingObserver::MeshAttributeIndicesEncodingObserver(const CornerTableT * connectivity,const Mesh * mesh,PointsSequencer * sequencer,MeshAttributeIndicesEncodingData * encoding_data)
```

AST · строки 37–44

```
41 Инициализирует — : att_connectivity_(connectivity), encoding_data_(encoding_data), mesh_(mesh), sequencer_(sequencer)
44 Пустое тело функции.
```

<a id="sym-421473"></a>

## draco::MeshAttributeIndicesEncodingObserver::OnNewFaceVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/mesh_attribute_indices_encoding_observer.h, строка 48 · function

```
void draco::MeshAttributeIndicesEncodingObserver::OnNewFaceVisited(FaceIndex)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-421474"></a>

## draco::MeshAttributeIndicesEncodingObserver::OnNewVertexVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/mesh_attribute_indices_encoding_observer.h, строка 50 · function

```
void draco::MeshAttributeIndicesEncodingObserver::OnNewVertexVisited(VertexIndex vertex,CornerIndex corner)
```

AST · строки 50–65

```
51 Объявляет — const PointIndex point_id = mesh_->face(FaceIndex(corner.value() / 3))[corner.value() % 3];
54 Вызывает sequencer_->AddPointId(point_id)
57 Вызывает encoding_data_->encoded_attribute_value_index_to_corner_map.push_back( corner)
60 Записывает в encoding_data_ ->vertex_to_encoded_attribute_value_index_map[vertex.value()] значение encoding_data_->num_values
64 Операция — encoding_data_->num_values++
```

<a id="sym-421475"></a>

## draco::MeshTraversalSequencer::MeshTraversalSequencer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/mesh_traversal_sequencer.h, строка 32 · function

```
draco::MeshTraversalSequencer::MeshTraversalSequencer(const Mesh * mesh,const MeshAttributeIndicesEncodingData * encoding_data)
```

AST · строки 32–34

```
34 Инициализирует — : mesh_(mesh), encoding_data_(encoding_data), corner_order_(nullptr)
34 Пустое тело функции.
```

<a id="sym-421476"></a>

## draco::MeshTraversalSequencer::SetTraverser

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/mesh_traversal_sequencer.h, строка 35 · function

```
void draco::MeshTraversalSequencer::SetTraverser(const TraverserT & t)
```

Выполняет присваивание traverser_ из t. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в traverser_ значение t
```

<a id="sym-421477"></a>

## draco::MeshTraversalSequencer::SetCornerOrder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/mesh_traversal_sequencer.h, строка 44 · function

```
void draco::MeshTraversalSequencer::SetCornerOrder(const std::vector<CornerIndex> & corner_order)
```

AST · строки 44–46

```
45 Записывает в corner_order_ значение &corner_order
```

<a id="sym-421478"></a>

## draco::MeshTraversalSequencer::UpdatePointToAttributeIndexMapping

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/mesh_traversal_sequencer.h, строка 48 · function

```
bool draco::MeshTraversalSequencer::UpdatePointToAttributeIndexMapping(PointAttribute * attribute)
```

AST · строки 48–73

```
49 Объявляет — const auto *corner_table = traverser_.corner_table();
50 Вызывает attribute->SetExplicitMapping(mesh_->num_points())
51 Объявляет — const size_t num_faces = mesh_->num_faces();
52 Объявляет — const size_t num_points = mesh_->num_points();
53 Цикл — for (FaceIndex f(0); f < static_cast<uint32_t>(num_faces); ++f)
54   Объявляет — const auto &face = mesh_->face(f);
55   Цикл — for (int p = 0; p < 3; ++p)
56     Объявляет — const PointIndex point_id = face[p];
57     Объявляет — const VertexIndex vert_id = corner_table->Vertex(CornerIndex(3 * f.value() + p));
59     Если (vert_id == kInvalidVertexIndex)
60       Возвращает false
62     Объявляет — const AttributeValueIndex att_entry_id( encoding_data_ ->vertex_to_encoded_attribute_value_index_map[vert_id.value()]);
65     Если (point_id >= num_points || att_entry_id.value() >= num_points)
67       Возвращает false
69     Вызывает attribute->SetPointMapEntry(point_id, att_entry_id)
72 Возвращает true
```

<a id="sym-421479"></a>

## draco::MeshTraversalSequencer::GenerateSequenceInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/mesh_traversal_sequencer.h, строка 76 · function

```
bool draco::MeshTraversalSequencer::GenerateSequenceInternal()
```

AST · строки 76–98

```
79 Вызывает out_point_ids()->reserve(traverser_.corner_table()->num_vertices())
81 Вызывает traverser_.OnTraversalStart()
82 Если (corner_order_)
83   Цикл — for (uint32_t i = 0; i < corner_order_->size(); ++i)
84     Если (!ProcessCorner(corner_order_->at(i)))
85       Возвращает false
88 Иначе
89   Объявляет — const int32_t num_faces = traverser_.corner_table()->num_faces();
90   Цикл — for (int i = 0; i < num_faces; ++i)
91     Если (!ProcessCorner(CornerIndex(3 * i)))
92       Возвращает false
96 Вызывает traverser_.OnTraversalEnd()
97 Возвращает true
```

<a id="sym-421480"></a>

## draco::MeshTraversalSequencer::ProcessCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/mesh_traversal_sequencer.h, строка 101 · function

```
bool draco::MeshTraversalSequencer::ProcessCorner(CornerIndex corner_id)
```

Возвращает результат traverser_.TraverseFromCorner с аргументами corner_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает traverser_.TraverseFromCorner(corner_id)
```

<a id="sym-421481"></a>

## draco::TraverserBase::TraverserBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 32 · function

```
draco::TraverserBase::TraverserBase()
```

AST · строки 32–32

```
32 Инициализирует — : corner_table_(nullptr)
32 Пустое тело функции.
```

<a id="sym-421482"></a>

## draco::TraverserBase::~TraverserBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 33 · prototype

```
draco::TraverserBase::~TraverserBase()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421483"></a>

## draco::TraverserBase::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 35 · function

```
void draco::TraverserBase::Init(const CornerTable * corner_table,TraversalObserver traversal_observer)
```

AST · строки 35–41

```
37 Записывает в corner_table_ значение corner_table
38 Вызывает is_face_visited_.assign(corner_table->num_faces(), false)
39 Вызывает is_vertex_visited_.assign(corner_table_->num_vertices(), false)
40 Записывает в traversal_observer_ значение traversal_observer
```

<a id="sym-421484"></a>

## draco::TraverserBase::GetCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 43 · function

```
const CornerTable & draco::TraverserBase::GetCornerTable() const
```

Границы Ctags · строки 43–43

```
43 Возвращает *corner_table_
```

<a id="sym-421485"></a>

## draco::TraverserBase::IsFaceVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 45 · function

```
bool draco::TraverserBase::IsFaceVisited(FaceIndex face_id) const
```

AST · строки 45–50

```
46 Если (face_id == kInvalidFaceIndex)
47   Возвращает true
49 Возвращает is_face_visited_[face_id.value()]
```

<a id="sym-421486"></a>

## draco::TraverserBase::IsFaceVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 53 · function

```
bool draco::TraverserBase::IsFaceVisited(CornerIndex corner_id) const
```

AST · строки 53–58

```
54 Если (corner_id == kInvalidCornerIndex)
55   Возвращает true
57 Возвращает is_face_visited_[corner_id.value() / 3]
```

<a id="sym-421487"></a>

## draco::TraverserBase::MarkFaceVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 60 · function

```
void draco::TraverserBase::MarkFaceVisited(FaceIndex face_id)
```

AST · строки 60–62

```
61 Записывает в is_face_visited_[face_id.value()] значение true
```

<a id="sym-421488"></a>

## draco::TraverserBase::IsVertexVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 63 · function

```
bool draco::TraverserBase::IsVertexVisited(VertexIndex vert_id) const
```

AST · строки 63–65

```
64 Возвращает is_vertex_visited_[vert_id.value()]
```

<a id="sym-421489"></a>

## draco::TraverserBase::MarkVertexVisited

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 66 · function

```
void draco::TraverserBase::MarkVertexVisited(VertexIndex vert_id)
```

AST · строки 66–68

```
67 Записывает в is_vertex_visited_[vert_id.value()] значение true
```

<a id="sym-421490"></a>

## draco::TraverserBase::corner_table

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 70 · function

```
const CornerTable * draco::TraverserBase::corner_table() const
```

AST · строки 70–70

```
70 Возвращает corner_table_
```

<a id="sym-421491"></a>

## draco::TraverserBase::traversal_observer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 71 · function

```
const TraversalObserverT & draco::TraverserBase::traversal_observer() const
```

Границы Ctags · строки 71–73

```
72 Возвращает traversal_observer_
```

<a id="sym-421492"></a>

## draco::TraverserBase::traversal_observer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/mesh/traverser/traverser_base.h, строка 74 · function

```
TraversalObserverT & draco::TraverserBase::traversal_observer()
```

Границы Ctags · строки 74–76

```
75 Возвращает traversal_observer_
```

<a id="sym-421493"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DynamicIntegerPointsKdTreeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 85 · function

```
draco::DynamicIntegerPointsKdTreeDecoder::DynamicIntegerPointsKdTreeDecoder(uint32_t dimension)
```

AST · строки 85–95

```
86 Инициализирует — : bit_length_(0), num_points_(0), num_decoded_points_(0), dimension_(dimension), p_(dimension, 0), axes_(dimension, 0), // Init the stack with the maximum depth of the tree. // +1 for a second leaf. base_stack_(32 * dimension + 1, VectorUint32(dimension, 0)), levels_stack_(32 * dimension + 1, VectorUint32(dimension, 0))
95 Пустое тело функции.
```

<a id="sym-421494"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 101 · prototype

```
bool draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints(DecoderBuffer * buffer,OutputIteratorT & oit)
```

[Разбор связанной реализации](symbols-0422.md#sym-421506)

Комментарий исходника

```
Decodes an integer point cloud from |buffer|. Optional |oit_max_points| can
be used to tell the decoder the maximum number of points accepted by the
iterator.
```

<a id="sym-421495"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 104 · prototype

```
bool draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints(DecoderBuffer * buffer,OutputIteratorT & oit,uint32_t oit_max_points)
```

[Разбор связанной реализации](symbols-0422.md#sym-421507)

<a id="sym-421496"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 109 · prototype

```
bool draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints(DecoderBuffer * buffer,OutputIteratorT && oit)
```

[Разбор связанной реализации](symbols-0422.md#sym-421504)

<a id="sym-421497"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 111 · prototype

```
bool draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints(DecoderBuffer * buffer,OutputIteratorT && oit,uint32_t oit_max_points)
```

[Разбор связанной реализации](symbols-0422.md#sym-421505)

<a id="sym-421498"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::dimension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 115 · function

```
const uint32_t draco::DynamicIntegerPointsKdTreeDecoder::dimension() const
```

AST · строки 115–115

```
115 Возвращает dimension_
```

<a id="sym-421499"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::num_decoded_points

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 118 · function

```
uint32_t draco::DynamicIntegerPointsKdTreeDecoder::num_decoded_points() const
```

AST · строки 118–118

```
118 Возвращает num_decoded_points_
```

<a id="sym-421500"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::GetAxis

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 121 · prototype

```
uint32_t draco::DynamicIntegerPointsKdTreeDecoder::GetAxis(uint32_t num_remaining_points,const VectorUint32 & levels,uint32_t last_axis)
```

[Разбор связанной реализации](symbols-0422.md#sym-421508)

<a id="sym-421501"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 125 · prototype

```
bool draco::DynamicIntegerPointsKdTreeDecoder::DecodeInternal(uint32_t num_points,OutputIteratorT & oit)
```

[Разбор связанной реализации](symbols-0422.md#sym-421509)

<a id="sym-421502"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodeNumber

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 127 · function

```
void draco::DynamicIntegerPointsKdTreeDecoder::DecodeNumber(int nbits,uint32_t * value)
```

Передаёт управление numbers_decoder_.DecodeLeastSignificantBits32 с аргументами nbits, value. Сам вызов записан как отдельная инструкция.

AST · строки 127–129

```
128 Вызывает numbers_decoder_.DecodeLeastSignificantBits32(nbits, value)
```

<a id="sym-421503"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodingStatus::DecodingStatus

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 132 · function

```
draco::DynamicIntegerPointsKdTreeDecoder::DecodingStatus::DecodingStatus(uint32_t num_remaining_points_,uint32_t last_axis_,uint32_t stack_pos_)
```

AST · строки 132–136

```
134 Инициализирует — : num_remaining_points(num_remaining_points_), last_axis(last_axis_), stack_pos(stack_pos_)
136 Пустое тело функции.
```

<a id="sym-421504"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 161 · function

```
bool draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints(DecoderBuffer * buffer,OutputIteratorT && oit)
```

AST · строки 161–164

```
163 Возвращает DecodePoints(buffer, oit, std::numeric_limits<uint32_t>::max())
```

<a id="sym-421505"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 168 · function

```
bool draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints(DecoderBuffer * buffer,OutputIteratorT && oit,uint32_t oit_max_points)
```

AST · строки 168–172

```
170 Объявляет — OutputIteratorT local = std::forward<OutputIteratorT>(oit);
171 Возвращает DecodePoints(buffer, local, oit_max_points)
```

<a id="sym-421506"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 177 · function

```
bool draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints(DecoderBuffer * buffer,OutputIteratorT & oit)
```

AST · строки 177–180

```
179 Возвращает DecodePoints(buffer, oit, std::numeric_limits<uint32_t>::max())
```

<a id="sym-421507"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 184 · function

```
bool draco::DynamicIntegerPointsKdTreeDecoder::DecodePoints(DecoderBuffer * buffer,OutputIteratorT & oit,uint32_t oit_max_points)
```

AST · строки 184–226

```
186 Если (!buffer->Decode(&bit_length_))
187   Возвращает false
189 Если (bit_length_ > 32)
190   Возвращает false
192 Если (!buffer->Decode(&num_points_))
193   Возвращает false
195 Если (num_points_ == 0)
196   Возвращает true
198 Если (num_points_ > oit_max_points)
199   Возвращает false
201 Записывает в num_decoded_points_ значение 0
203 Если (!numbers_decoder_.StartDecoding(buffer))
204   Возвращает false
206 Если (!remaining_bits_decoder_.StartDecoding(buffer))
207   Возвращает false
209 Если (!axis_decoder_.StartDecoding(buffer))
210   Возвращает false
212 Если (!half_decoder_.StartDecoding(buffer))
213   Возвращает false
216 Если (!DecodeInternal(num_points_, oit))
217   Возвращает false
220 Вызывает numbers_decoder_.EndDecoding()
221 Вызывает remaining_bits_decoder_.EndDecoding()
222 Вызывает axis_decoder_.EndDecoding()
223 Вызывает half_decoder_.EndDecoding()
225 Возвращает true
```

<a id="sym-421508"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::GetAxis

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 229 · function

```
uint32_t draco::DynamicIntegerPointsKdTreeDecoder::GetAxis(uint32_t num_remaining_points,const VectorUint32 & levels,uint32_t last_axis)
```

AST · строки 229–248

```
232 Если (!Policy::select_axis)
233   Возвращает DRACO_INCREMENT_MOD(last_axis, dimension_)
236 Объявляет — uint32_t best_axis = 0;
237 Если (num_remaining_points < 64)
238   Цикл — for (uint32_t axis = 1; axis < dimension_; ++axis)
239     Если (levels[best_axis] > levels[axis])
240       Записывает в best_axis значение axis
243 Иначе
244   Вызывает axis_decoder_.DecodeLeastSignificantBits32(4, &best_axis)
247 Возвращает best_axis
```

<a id="sym-421509"></a>

## draco::DynamicIntegerPointsKdTreeDecoder::DecodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_decoder.h, строка 252 · function

```
bool draco::DynamicIntegerPointsKdTreeDecoder::DecodeInternal(uint32_t num_points,OutputIteratorT & oit)
```

AST · строки 252–360

```
254 Операция — typedef DecodingStatus Status;
255 Записывает в base_stack_[0] значение VectorUint32(dimension_, 0)
256 Записывает в levels_stack_[0] значение VectorUint32(dimension_, 0)
257 Объявляет — DecodingStatus init_status(num_points, 0, 0);
258 Объявляет — std::stack<Status> status_stack;
259 Вызывает status_stack.push(init_status)
262 Цикл с условием — while (!status_stack.empty())
263   Объявляет — const DecodingStatus status = status_stack.top();
264   Вызывает status_stack.pop()
266   Объявляет — const uint32_t num_remaining_points = status.num_remaining_points;
267   Объявляет — const uint32_t last_axis = status.last_axis;
268   Объявляет — const uint32_t stack_pos = status.stack_pos;
269   Объявляет — const VectorUint32 &old_base = base_stack_[stack_pos];
270   Объявляет — const VectorUint32 &levels = levels_stack_[stack_pos];
272   Если (num_remaining_points > num_points)
273     Возвращает false
276   Объявляет — const uint32_t axis = GetAxis(num_remaining_points, levels, last_axis);
277   Если (axis >= dimension_)
278     Возвращает false
281   Объявляет — const uint32_t level = levels[axis];
284   Если ((bit_length_ - level) == 0)
285     Цикл — for (uint32_t i = 0; i < num_remaining_points; i++)
286       Записывает в *oit значение old_base
287       Операция — ++oit
288       Операция — ++num_decoded_points_
290     Переходит к следующей итерации — continue;
293   Вызывает DRACO_DCHECK_EQ(true, num_remaining_points != 0)
296   Если (num_remaining_points <= 2)
299     Записывает в axes_[0] значение axis
300     Цикл — for (uint32_t i = 1; i < dimension_; i++)
301       Записывает в axes_[i] значение DRACO_INCREMENT_MOD(axes_[i - 1], dimension_)
303     Цикл — for (uint32_t i = 0; i < num_remaining_points; ++i)
304       Цикл — for (uint32_t j = 0; j < dimension_; j++)
305         Записывает в p_[axes_[j]] значение 0
306         Объявляет — const uint32_t num_remaining_bits = bit_length_ - levels[axes_[j]];
307         Если (num_remaining_bits)
308           Если (!remaining_bits_decoder_.DecodeLeastSignificantBits32( num_remaining_bits, &p_[axes_[j]]))
310             Возвращает false
313         Записывает в p_[axes_[j]] значение old_base[axes_[j]] | p_[axes_[j]]
315       Записывает в *oit значение p_
316       Операция — ++oit
317       Операция — ++num_decoded_points_
319     Переходит к следующей итерации — continue;
322   Если (num_decoded_points_ > num_points_)
323     Возвращает false
326   Объявляет — const int num_remaining_bits = bit_length_ - level;
327   Объявляет — const uint32_t modifier = 1 << (num_remaining_bits - 1);
328   Записывает в base_stack_[stack_pos + 1] значение old_base
329   Обновляет base_stack_[stack_pos + 1][axis] операцией += с modifier
331   Объявляет — const int incoming_bits = MostSignificantBit(num_remaining_points);
333   Объявляет — uint32_t number = 0;
334   Вызывает DecodeNumber(incoming_bits, &number)
336   Объявляет — uint32_t first_half = num_remaining_points / 2;
337   Если (first_half < number)
339     Возвращает false
341   Обновляет first_half операцией -= с number
342   Объявляет — uint32_t second_half = num_remaining_points - first_half;
344   Если (first_half != second_half)
345     Если (!half_decoder_.DecodeNextBit())
346       Вызывает std::swap(first_half, second_half)
350   Обновляет levels_stack_[stack_pos][axis] операцией += с 1
351   Записывает в levels_stack_[stack_pos + 1] значение levels_stack_[stack_pos]
352   Если (first_half)
353     Вызывает status_stack.push(DecodingStatus(first_half, axis, stack_pos))
355   Если (second_half)
356     Вызывает status_stack.push(DecodingStatus(second_half, axis, stack_pos + 1))
359 Возвращает true
```

<a id="sym-421510"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::DynamicIntegerPointsKdTreeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 102 · function

```
draco::DynamicIntegerPointsKdTreeEncoder::DynamicIntegerPointsKdTreeEncoder(uint32_t dimension)
```

AST · строки 102–109

```
103 Инициализирует — : bit_length_(0), dimension_(dimension), deviations_(dimension, 0), num_remaining_bits_(dimension, 0), axes_(dimension, 0), base_stack_(32 * dimension + 1, VectorUint32(dimension, 0)), levels_stack_(32 * dimension + 1, VectorUint32(dimension, 0))
109 Пустое тело функции.
```

<a id="sym-421511"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::EncodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 114 · prototype

```
bool draco::DynamicIntegerPointsKdTreeEncoder::EncodePoints(RandomAccessIteratorT begin,RandomAccessIteratorT end,const uint32_t & bit_length,EncoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0422.md#sym-421520)

Комментарий исходника

```
Encodes an integer point cloud given by [begin,end) into buffer.
|bit_length| gives the highest bit used for all coordinates.
```

<a id="sym-421512"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::EncodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 119 · function

```
bool draco::DynamicIntegerPointsKdTreeEncoder::EncodePoints(RandomAccessIteratorT begin,RandomAccessIteratorT end,EncoderBuffer * buffer)
```

Возвращает результат EncodePoints с аргументами begin, end, 32, buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает EncodePoints(begin, end, 32, buffer)
```

<a id="sym-421513"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::dimension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 124 · function

```
const uint32_t draco::DynamicIntegerPointsKdTreeEncoder::dimension() const
```

AST · строки 124–124

```
124 Возвращает dimension_
```

<a id="sym-421514"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::GetAndEncodeAxis

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 128 · prototype

```
uint32_t draco::DynamicIntegerPointsKdTreeEncoder::GetAndEncodeAxis(RandomAccessIteratorT begin,RandomAccessIteratorT end,const VectorUint32 & old_base,const VectorUint32 & levels,uint32_t last_axis)
```

[Разбор связанной реализации](symbols-0422.md#sym-421521)

<a id="sym-421515"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::EncodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 133 · prototype

```
void draco::DynamicIntegerPointsKdTreeEncoder::EncodeInternal(RandomAccessIteratorT begin,RandomAccessIteratorT end)
```

[Разбор связанной реализации](symbols-0422.md#sym-421522)

<a id="sym-421516"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::Splitter::Splitter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 137 · function

```
draco::DynamicIntegerPointsKdTreeEncoder::Splitter::Splitter(uint32_t axis,uint32_t value)
```

AST · строки 137–137

```
137 Инициализирует — : axis_(axis), value_(value)
137 Пустое тело функции.
```

<a id="sym-421517"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::Splitter::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 139 · function

```
bool draco::DynamicIntegerPointsKdTreeEncoder::Splitter::operator ()(const PointT & a) const
```

AST · строки 139–141

```
140 Возвращает a[axis_] < value_
```

<a id="sym-421518"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::EncodeNumber

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 148 · function

```
void draco::DynamicIntegerPointsKdTreeEncoder::EncodeNumber(int nbits,uint32_t value)
```

Передаёт управление numbers_encoder_.EncodeLeastSignificantBits32 с аргументами nbits, value. Сам вызов записан как отдельная инструкция.

AST · строки 148–150

```
149 Вызывает numbers_encoder_.EncodeLeastSignificantBits32(nbits, value)
```

<a id="sym-421519"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::EncodingStatus::EncodingStatus

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 154 · function

```
draco::DynamicIntegerPointsKdTreeEncoder::EncodingStatus::EncodingStatus(RandomAccessIteratorT begin_,RandomAccessIteratorT end_,uint32_t last_axis_,uint32_t stack_pos_)
```

AST · строки 154–161

```
156 Инициализирует — : begin(begin_), end(end_), last_axis(last_axis_), stack_pos(stack_pos_)
160 Записывает в num_remaining_points значение static_cast<uint32_t>(end - begin)
```

<a id="sym-421520"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::EncodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 186 · function

```
bool draco::DynamicIntegerPointsKdTreeEncoder::EncodePoints(RandomAccessIteratorT begin,RandomAccessIteratorT end,const uint32_t & bit_length,EncoderBuffer * buffer)
```

AST · строки 186–211

```
189 Записывает в bit_length_ значение bit_length
190 Записывает в num_points_ значение static_cast<uint32_t>(end - begin)
192 Вызывает buffer->Encode(bit_length_)
193 Вызывает buffer->Encode(num_points_)
194 Если (num_points_ == 0)
195   Возвращает true
198 Вызывает numbers_encoder_.StartEncoding()
199 Вызывает remaining_bits_encoder_.StartEncoding()
200 Вызывает axis_encoder_.StartEncoding()
201 Вызывает half_encoder_.StartEncoding()
203 Вызывает EncodeInternal(begin, end)
205 Вызывает numbers_encoder_.EndEncoding(buffer)
206 Вызывает remaining_bits_encoder_.EndEncoding(buffer)
207 Вызывает axis_encoder_.EndEncoding(buffer)
208 Вызывает half_encoder_.EndEncoding(buffer)
210 Возвращает true
```

<a id="sym-421521"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::GetAndEncodeAxis

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 215 · function

```
uint32_t draco::DynamicIntegerPointsKdTreeEncoder::GetAndEncodeAxis(RandomAccessIteratorT begin,RandomAccessIteratorT end,const VectorUint32 & old_base,const VectorUint32 & levels,uint32_t last_axis)
```

AST · строки 215–269

```
219 Если (!Policy::select_axis)
220   Возвращает DRACO_INCREMENT_MOD(last_axis, dimension_)
229 Вызывает DRACO_DCHECK_EQ(true, end - begin != 0)
231 Объявляет — uint32_t best_axis = 0;
232 Если (end - begin < 64)
233   Цикл — for (uint32_t axis = 1; axis < dimension_; ++axis)
234     Если (levels[best_axis] > levels[axis])
235       Записывает в best_axis значение axis
238 Иначе
239   Объявляет — const uint32_t size = static_cast<uint32_t>(end - begin);
240   Цикл — for (uint32_t i = 0; i < dimension_; i++)
241     Записывает в deviations_[i] значение 0
242     Записывает в num_remaining_bits_[i] значение bit_length_ - levels[i]
243     Если (num_remaining_bits_[i] > 0)
244       Объявляет — const uint32_t split = old_base[i] + (1 << (num_remaining_bits_[i] - 1));
246       Цикл — for (auto it = begin; it != end; ++it)
247         Обновляет deviations_[i] операцией += с ((*it)[i] < split)
249       Записывает в deviations_[i] значение std::max(size - deviations_[i], deviations_[i])
253   Объявляет — uint32_t max_value = 0;
254   Записывает в best_axis значение 0
255   Цикл — for (uint32_t i = 0; i < dimension_; i++)
257     Если (num_remaining_bits_[i])
259       Если (max_value < deviations_[i])
260         Записывает в max_value значение deviations_[i]
261         Записывает в best_axis значение i
265   Вызывает axis_encoder_.EncodeLeastSignificantBits32(4, best_axis)
268 Возвращает best_axis
```

<a id="sym-421522"></a>

## draco::DynamicIntegerPointsKdTreeEncoder::EncodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/dynamic_integer_points_kd_tree_encoder.h, строка 273 · function

```
void draco::DynamicIntegerPointsKdTreeEncoder::EncodeInternal(RandomAccessIteratorT begin,RandomAccessIteratorT end)
```

AST · строки 273–364

```
275 Операция — typedef EncodingStatus<RandomAccessIteratorT> Status;
277 Записывает в base_stack_[0] значение VectorUint32(dimension_, 0)
278 Записывает в levels_stack_[0] значение VectorUint32(dimension_, 0)
279 Объявляет — Status init_status(begin, end, 0, 0);
280 Объявляет — std::stack<Status> status_stack;
281 Вызывает status_stack.push(init_status)
284 Цикл с условием — while (!status_stack.empty())
285   Объявляет — Status status = status_stack.top();
286   Вызывает status_stack.pop()
288   Записывает в begin значение status.begin
289   Записывает в end значение status.end
290   Объявляет — const uint32_t last_axis = status.last_axis;
291   Объявляет — const uint32_t stack_pos = status.stack_pos;
292   Объявляет — const VectorUint32 &old_base = base_stack_[stack_pos];
293   Объявляет — const VectorUint32 &levels = levels_stack_[stack_pos];
295   Объявляет — const uint32_t axis = GetAndEncodeAxis(begin, end, old_base, levels, last_axis);
297   Объявляет — const uint32_t level = levels[axis];
298   Объявляет — const uint32_t num_remaining_points = static_cast<uint32_t>(end - begin);
301   Если ((bit_length_ - level) == 0)
302     Переходит к следующей итерации — continue;
307   Если (num_remaining_points <= 2)
310     Записывает в axes_[0] значение axis
311     Цикл — for (uint32_t i = 1; i < dimension_; i++)
312       Записывает в axes_[i] значение DRACO_INCREMENT_MOD(axes_[i - 1], dimension_)
314     Цикл — for (uint32_t i = 0; i < num_remaining_points; ++i)
315       Объявляет — const auto &p = *(begin + i);
316       Цикл — for (uint32_t j = 0; j < dimension_; j++)
317         Объявляет — const uint32_t num_remaining_bits = bit_length_ - levels[axes_[j]];
318         Если (num_remaining_bits)
319           Вызывает remaining_bits_encoder_.EncodeLeastSignificantBits32( num_remaining_bits, p[axes_[j]])
324     Переходит к следующей итерации — continue;
327   Объявляет — const uint32_t num_remaining_bits = bit_length_ - level;
328   Объявляет — const uint32_t modifier = 1 << (num_remaining_bits - 1);
329   Записывает в base_stack_[stack_pos + 1] значение old_base
330   Обновляет base_stack_[stack_pos + 1][axis] операцией += с modifier
331   Объявляет — const VectorUint32 &new_base = base_stack_[stack_pos + 1];
333   Объявляет — const RandomAccessIteratorT split = std::partition(begin, end, Splitter(axis, new_base[axis]));
336   Вызывает DRACO_DCHECK_EQ(true, (end - begin) > 0)
339   Объявляет — const int required_bits = MostSignificantBit(num_remaining_points);
341   Объявляет — const uint32_t first_half = static_cast<uint32_t>(split - begin);
342   Объявляет — const uint32_t second_half = static_cast<uint32_t>(end - split);
343   Объявляет — const bool left = first_half < second_half;
345   Если (first_half != second_half)
346     Вызывает half_encoder_.EncodeBit(left)
349   Если (left)
350     Вызывает EncodeNumber(required_bits, num_remaining_points / 2 - first_half)
351   Иначе
352     Вызывает EncodeNumber(required_bits, num_remaining_points / 2 - second_half)
355   Обновляет levels_stack_[stack_pos][axis] операцией += с 1
356   Записывает в levels_stack_[stack_pos + 1] значение levels_stack_[stack_pos]
357   Если (split != begin)
358     Вызывает status_stack.push(Status(begin, split, axis, stack_pos))
360   Если (split != end)
361     Вызывает status_stack.push(Status(split, end, axis, stack_pos + 1))
```

<a id="sym-421523"></a>

## draco::FloatPointsTreeDecoder::FloatPointsTreeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 31 · prototype

```
draco::FloatPointsTreeDecoder::FloatPointsTreeDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421524"></a>

## draco::FloatPointsTreeDecoder::DecodePointCloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 35 · prototype

```
bool draco::FloatPointsTreeDecoder::DecodePointCloud(DecoderBuffer * buffer,OutputIteratorT & out)
```

[Разбор связанной реализации](symbols-0422.md#sym-421536)

Комментарий исходника

```
Decodes a point cloud from |buffer|.
```

<a id="sym-421525"></a>

## draco::FloatPointsTreeDecoder::DecodePointCloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 39 · prototype

```
bool draco::FloatPointsTreeDecoder::DecodePointCloud(DecoderBuffer * buffer,OutputIteratorT && out)
```

[Разбор связанной реализации](symbols-0422.md#sym-421535)

<a id="sym-421526"></a>

## draco::FloatPointsTreeDecoder::DecodePointCloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 44 · function

```
bool draco::FloatPointsTreeDecoder::DecodePointCloud(const char * data,size_t data_size,OutputIteratorT out)
```

AST · строки 44–54

```
46 Если (data == 0 || data_size <= 0)
47   Возвращает false
50 Объявляет — DecoderBuffer buffer;
51 Вызывает buffer.Init(data, data_size)
52 Вызывает buffer.set_bitstream_version(kDracoPointCloudBitstreamVersion)
53 Возвращает DecodePointCloud(&buffer, out)
```

<a id="sym-421527"></a>

## draco::FloatPointsTreeDecoder::quantization_bits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 56 · function

```
uint32_t draco::FloatPointsTreeDecoder::quantization_bits() const
```

AST · строки 56–56

```
56 Возвращает qinfo_.quantization_bits
```

<a id="sym-421528"></a>

## draco::FloatPointsTreeDecoder::compression_level

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 57 · function

```
uint32_t draco::FloatPointsTreeDecoder::compression_level() const
```

AST · строки 57–57

```
57 Возвращает compression_level_
```

<a id="sym-421529"></a>

## draco::FloatPointsTreeDecoder::range

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 58 · function

```
float draco::FloatPointsTreeDecoder::range() const
```

AST · строки 58–58

```
58 Возвращает qinfo_.range
```

<a id="sym-421530"></a>

## draco::FloatPointsTreeDecoder::num_points

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 59 · function

```
uint32_t draco::FloatPointsTreeDecoder::num_points() const
```

AST · строки 59–59

```
59 Возвращает num_points_
```

<a id="sym-421531"></a>

## draco::FloatPointsTreeDecoder::version

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 60 · function

```
uint32_t draco::FloatPointsTreeDecoder::version() const
```

AST · строки 60–60

```
60 Возвращает version_
```

<a id="sym-421532"></a>

## draco::FloatPointsTreeDecoder::identification_string

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 61 · function

```
std::string draco::FloatPointsTreeDecoder::identification_string() const
```

AST · строки 61–67

```
62 Если (method_ == KDTREE)
63   Возвращает "FloatPointsTreeDecoder: IntegerPointsKDTreeDecoder"
64 Иначе
65   Возвращает "FloatPointsTreeDecoder: Unsupported Method"
```

<a id="sym-421533"></a>

## draco::FloatPointsTreeDecoder::set_num_points_from_header

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 69 · function

```
void draco::FloatPointsTreeDecoder::set_num_points_from_header(uint32_t num_points)
```

Выполняет присваивание num_points_from_header_ из num_points. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–71

```
70 Записывает в num_points_from_header_ значение num_points
```

<a id="sym-421534"></a>

## draco::FloatPointsTreeDecoder::DecodePointCloudKdTreeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 74 · prototype

```
bool draco::FloatPointsTreeDecoder::DecodePointCloudKdTreeInternal(DecoderBuffer * buffer,std::vector<Point3ui> * qpoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-421535"></a>

## draco::FloatPointsTreeDecoder::DecodePointCloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 93 · function

```
bool draco::FloatPointsTreeDecoder::DecodePointCloud(DecoderBuffer * buffer,OutputIteratorT && out)
```

AST · строки 93–97

```
95 Объявляет — OutputIteratorT local = std::forward<OutputIteratorT>(out);
96 Возвращает DecodePointCloud(buffer, local)
```

<a id="sym-421536"></a>

## draco::FloatPointsTreeDecoder::DecodePointCloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_decoder.h, строка 101 · function

```
bool draco::FloatPointsTreeDecoder::DecodePointCloud(DecoderBuffer * buffer,OutputIteratorT & out)
```

AST · строки 101–137

```
103 Объявляет — std::vector<Point3ui> qpoints;
105 Объявляет — uint32_t decoded_version;
106 Если (!buffer->Decode(&decoded_version))
107   Возвращает false
110 Если (decoded_version == 3)
111   Объявляет — int8_t method_number;
112   Если (!buffer->Decode(&method_number))
113     Возвращает false
116   Записывает в method_ значение static_cast<PointCloudCompressionMethod>(method_number)
118   Если (method_ == KDTREE)
119     Если (!DecodePointCloudKdTreeInternal(buffer, &qpoints))
120       Возвращает false
122   Иначе
123     Вызывает fprintf(stderr, "Method not supported. \n")
124     Возвращает false
126 Иначе
126   Если (decoded_version == 2)
127     Если (!DecodePointCloudKdTreeInternal(buffer, &qpoints))
128       Возвращает false
130   Иначе
131     Вызывает fprintf(stderr, "Version not supported. \n")
132     Возвращает false
135 Вызывает DequantizePoints3(qpoints.begin(), qpoints.end(), qinfo_, out)
136 Возвращает true
```

<a id="sym-421537"></a>

## draco::FloatPointsTreeEncoder::FloatPointsTreeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 50 · prototype

```
draco::FloatPointsTreeEncoder::FloatPointsTreeEncoder(PointCloudCompressionMethod method)
```

Реализация для этой записи пока не установлена.

<a id="sym-421538"></a>

## draco::FloatPointsTreeEncoder::FloatPointsTreeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 51 · prototype

```
draco::FloatPointsTreeEncoder::FloatPointsTreeEncoder(PointCloudCompressionMethod method,uint32_t quantization_bits,uint32_t compression_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-421539"></a>

## draco::FloatPointsTreeEncoder::EncodePointCloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 56 · prototype

```
bool draco::FloatPointsTreeEncoder::EncodePointCloud(InputIteratorT points_begin,InputIteratorT points_end)
```

[Разбор связанной реализации](symbols-0422.md#sym-421551)

<a id="sym-421540"></a>

## draco::FloatPointsTreeEncoder::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 57 · function

```
EncoderBuffer * draco::FloatPointsTreeEncoder::buffer()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 57–57

```
57 Возвращает &buffer_
```

<a id="sym-421541"></a>

## draco::FloatPointsTreeEncoder::version

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 59 · function

```
uint32_t draco::FloatPointsTreeEncoder::version() const
```

AST · строки 59–59

```
59 Возвращает version_
```

<a id="sym-421542"></a>

## draco::FloatPointsTreeEncoder::quantization_bits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 60 · function

```
uint32_t draco::FloatPointsTreeEncoder::quantization_bits() const
```

AST · строки 60–60

```
60 Возвращает qinfo_.quantization_bits
```

<a id="sym-421543"></a>

## draco::FloatPointsTreeEncoder::quantization_bits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 61 · function

```
uint32_t & draco::FloatPointsTreeEncoder::quantization_bits()
```

Границы Ctags · строки 61–61

```
61 Возвращает qinfo_.quantization_bits
```

<a id="sym-421544"></a>

## draco::FloatPointsTreeEncoder::compression_level

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 62 · function

```
uint32_t draco::FloatPointsTreeEncoder::compression_level() const
```

AST · строки 62–62

```
62 Возвращает compression_level_
```

<a id="sym-421545"></a>

## draco::FloatPointsTreeEncoder::compression_level

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 63 · function

```
uint32_t & draco::FloatPointsTreeEncoder::compression_level()
```

Границы Ctags · строки 63–63

```
63 Возвращает compression_level_
```

<a id="sym-421546"></a>

## draco::FloatPointsTreeEncoder::range

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 64 · function

```
float draco::FloatPointsTreeEncoder::range() const
```

AST · строки 64–64

```
64 Возвращает qinfo_.range
```

<a id="sym-421547"></a>

## draco::FloatPointsTreeEncoder::num_points

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 65 · function

```
uint32_t draco::FloatPointsTreeEncoder::num_points() const
```

AST · строки 65–65

```
65 Возвращает num_points_
```

<a id="sym-421548"></a>

## draco::FloatPointsTreeEncoder::identification_string

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 66 · function

```
std::string draco::FloatPointsTreeEncoder::identification_string() const
```

AST · строки 66–72

```
67 Если (method_ == KDTREE)
68   Возвращает "FloatPointsTreeEncoder: IntegerPointsKDTreeEncoder"
69 Иначе
70   Возвращает "FloatPointsTreeEncoder: Unsupported Method"
```

<a id="sym-421549"></a>

## draco::FloatPointsTreeEncoder::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 75 · function

```
void draco::FloatPointsTreeEncoder::Clear()
```

Передаёт управление buffer_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает buffer_.Clear()
```

<a id="sym-421550"></a>

## draco::FloatPointsTreeEncoder::EncodePointCloudKdTreeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 76 · prototype

```
bool draco::FloatPointsTreeEncoder::EncodePointCloudKdTreeInternal(std::vector<Point3ui> * qpoints)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 117](symbols-0422.md#sym-421551)

<a id="sym-421551"></a>

## draco::FloatPointsTreeEncoder::EncodePointCloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/float_points_tree_encoder.h, строка 87 · function

```
bool draco::FloatPointsTreeEncoder::EncodePointCloud(InputIteratorT points_begin,InputIteratorT points_end)
```

AST · строки 87–122

```
89 Вызывает Clear()
92 Записывает в num_points_ значение std::distance(points_begin, points_end)
96 Объявляет — std::vector<Point3ui> qpoints;
97 Вызывает qpoints.reserve(num_points_)
98 Вызывает QuantizePoints3(points_begin, points_end, &qinfo_, std::back_inserter(qpoints))
102 Вызывает buffer()->Encode(version_)
103 Вызывает buffer()->Encode(static_cast<int8_t>(method_))
104 Вызывает buffer()->Encode(qinfo_.quantization_bits)
105 Вызывает buffer()->Encode(qinfo_.range)
106 Вызывает buffer()->Encode(num_points_)
108 Если (method_ == KDTREE)
109   Вызывает buffer()->Encode(compression_level_)
112 Если (num_points_ == 0)
113   Возвращает true
116 Если (method_ == KDTREE)
117   Возвращает EncodePointCloudKdTreeInternal(&qpoints)
118 Иначе
119   Вызывает fprintf(stderr, "Method not supported. \n")
120   Возвращает false
```

<a id="sym-421552"></a>

## draco::IntegerPointsKdTreeDecoder::IntegerPointsKdTreeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_decoder.h, строка 102 · function

```
draco::IntegerPointsKdTreeDecoder::IntegerPointsKdTreeDecoder()
```

AST · строки 102–102

```
102 Инициализирует — : bit_length_(0)
102 Пустое тело функции.
```

<a id="sym-421553"></a>

## draco::IntegerPointsKdTreeDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_decoder.h, строка 106 · prototype

```
bool draco::IntegerPointsKdTreeDecoder::DecodePoints(DecoderBuffer * buffer,OutputIteratorT oit)
```

[Разбор связанной реализации](symbols-0422.md#sym-421559)

Комментарий исходника

```
Decodes a integer point cloud from |buffer|.
```

<a id="sym-421554"></a>

## draco::IntegerPointsKdTreeDecoder::GetAxis

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_decoder.h, строка 113 · prototype

```
uint32_t draco::IntegerPointsKdTreeDecoder::GetAxis(uint32_t num_remaining_points,const PointDiT & base,std::array<uint32_t,D> levels,uint32_t last_axis)
```

[Разбор связанной реализации](symbols-0422.md#sym-421560)

<a id="sym-421555"></a>

## draco::IntegerPointsKdTreeDecoder::DecodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_decoder.h, строка 117 · prototype

```
void draco::IntegerPointsKdTreeDecoder::DecodeInternal(uint32_t num_remaining_points,PointDiT base,std::array<uint32_t,D> levels,uint32_t last_axis,OutputIteratorT oit)
```

[Разбор связанной реализации](symbols-0422.md#sym-421561)

<a id="sym-421556"></a>

## draco::IntegerPointsKdTreeDecoder::DecodeNumber

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_decoder.h, строка 121 · function

```
void draco::IntegerPointsKdTreeDecoder::DecodeNumber(int nbits,uint32_t * value)
```

Передаёт управление numbers_decoder_.DecodeLeastSignificantBits32 с аргументами nbits, value. Сам вызов записан как отдельная инструкция.

AST · строки 121–123

```
122 Вызывает numbers_decoder_.DecodeLeastSignificantBits32(nbits, value)
```

<a id="sym-421557"></a>

## draco::IntegerPointsKdTreeDecoder::DecodingStatus::DecodingStatus

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_decoder.h, строка 126 · function

```
draco::IntegerPointsKdTreeDecoder::DecodingStatus::DecodingStatus(uint32_t num_remaining_points_,const PointDiT & old_base_,std::array<uint32_t,PointTraits<PointDiT>::Dimension ()> levels_,uint32_t last_axis_)
```

AST · строки 126–133

```
130 Инициализирует — : num_remaining_points(num_remaining_points_), old_base(old_base_), levels(levels_), last_axis(last_axis_)
133 Пустое тело функции.
```

<a id="sym-421558"></a>

## draco::IntegerPointsKdTreeDecoder::operator <

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_decoder.h, строка 139 · function

```
bool draco::IntegerPointsKdTreeDecoder::operator <(const DecodingStatus & l,const DecodingStatus & r)
```

Результат определяет оператор < для левого операнда l.num_remaining_points и правого операнда r.num_remaining_points.

AST · строки 139–141

```
140 Возвращает l.num_remaining_points < r.num_remaining_points
```

<a id="sym-421559"></a>

## draco::IntegerPointsKdTreeDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_decoder.h, строка 155 · function

```
bool draco::IntegerPointsKdTreeDecoder::DecodePoints(DecoderBuffer * buffer,OutputIteratorT oit)
```

AST · строки 155–189

```
157 Если (!buffer->Decode(&bit_length_))
158   Возвращает false
160 Если (!buffer->Decode(&num_points_))
161   Возвращает false
163 Если (num_points_ == 0)
164   Возвращает true
167 Если (!numbers_decoder_.StartDecoding(buffer))
168   Возвращает false
170 Если (!remaining_bits_decoder_.StartDecoding(buffer))
171   Возвращает false
173 Если (!axis_decoder_.StartDecoding(buffer))
174   Возвращает false
176 Если (!half_decoder_.StartDecoding(buffer))
177   Возвращает false
180 Вызывает DecodeInternal(num_points_, PointTraits<PointDiT>::Origin(), PointTraits<PointDiT>::ZeroArray(), 0, oit)
183 Вызывает numbers_decoder_.EndDecoding()
184 Вызывает remaining_bits_decoder_.EndDecoding()
185 Вызывает axis_decoder_.EndDecoding()
186 Вызывает half_decoder_.EndDecoding()
188 Возвращает true
```

<a id="sym-421560"></a>

## draco::IntegerPointsKdTreeDecoder::GetAxis

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_decoder.h, строка 192 · function

```
uint32_t draco::IntegerPointsKdTreeDecoder::GetAxis(uint32_t num_remaining_points,const PointDiT &,std::array<uint32_t,D> levels,uint32_t last_axis)
```

AST · строки 192–211

```
195 Если (!Policy::select_axis)
196   Возвращает DRACO_INCREMENT_MOD(last_axis, D)
199 Объявляет — uint32_t best_axis = 0;
200 Если (num_remaining_points < 64)
201   Цикл — for (uint32_t axis = 1; axis < D; ++axis)
202     Если (levels[best_axis] > levels[axis])
203       Записывает в best_axis значение axis
206 Иначе
207   Вызывает axis_decoder_.DecodeLeastSignificantBits32(4, &best_axis)
210 Возвращает best_axis
```

<a id="sym-421561"></a>

## draco::IntegerPointsKdTreeDecoder::DecodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_decoder.h, строка 215 · function

```
void draco::IntegerPointsKdTreeDecoder::DecodeInternal(uint32_t num_remaining_points,PointDiT old_base,std::array<uint32_t,D> levels,uint32_t last_axis,OutputIteratorT oit)
```

AST · строки 215–299

```
218 Объявляет — DecodingStatus init_status(num_remaining_points, old_base, levels, last_axis);
219 Объявляет — typename Policy::template QueuingStrategy<DecodingStatus> status_q;
220 Вызывает status_q.push(init_status)
222 Цикл с условием — while (!status_q.empty())
223   Объявляет — const DecodingStatus status = status_q.front();
224   Вызывает status_q.pop()
226   Записывает в num_remaining_points значение status.num_remaining_points
227   Записывает в old_base значение status.old_base
228   Записывает в levels значение status.levels
229   Записывает в last_axis значение status.last_axis
231   Объявляет — const uint32_t axis = GetAxis(num_remaining_points, old_base, levels, last_axis);
234   Объявляет — const uint32_t level = levels[axis];
237   Если ((bit_length_ - level) == 0)
238     Цикл — for (int i = 0; i < static_cast<int>(num_remaining_points); i++)
239       Записывает в *oit++ значение old_base
241     Переходит к следующей итерации — continue;
244   Вызывает DRACO_DCHECK_EQ(true, num_remaining_points != 0)
245   Если (num_remaining_points <= 2)
246     Объявляет — std::array<uint32_t, D> axes;
247     Записывает в axes[0] значение axis
248     Цикл — for (int i = 1; i < D; i++)
249       Записывает в axes[i] значение DRACO_INCREMENT_MOD(axes[i - 1], D)
252     Объявляет — std::array<uint32_t, D> num_remaining_bits;
253     Цикл — for (int i = 0; i < D; i++)
254       Записывает в num_remaining_bits[i] значение bit_length_ - levels[axes[i]]
257     Цикл — for (uint32_t i = 0; i < num_remaining_points; ++i)
259       Объявляет — PointDiT p = PointTraits<PointDiT>::Origin();
260       Цикл — for (int j = 0; j < static_cast<int>(D); j++)
261         Если (num_remaining_bits[j])
262           Вызывает remaining_bits_decoder_.DecodeLeastSignificantBits32( num_remaining_bits[j], &p[axes[j]])
265         Записывает в p[axes[j]] значение old_base[axes[j]] | p[axes[j]]
267       Записывает в *oit++ значение p
269     Переходит к следующей итерации — continue;
272   Объявляет — const int num_remaining_bits = bit_length_ - level;
273   Объявляет — const uint32_t modifier = 1 << (num_remaining_bits - 1);
274   Объявляет — PointDiT new_base(old_base);
275   Обновляет new_base[axis] операцией += с modifier
277   Объявляет — const int incoming_bits = MostSignificantBit(num_remaining_points);
279   Объявляет — uint32_t number = 0;
280   Вызывает DecodeNumber(incoming_bits, &number)
282   Объявляет — uint32_t first_half = num_remaining_points / 2 - number;
283   Объявляет — uint32_t second_half = num_remaining_points - first_half;
285   Если (first_half != second_half)
286     Если (!half_decoder_.DecodeNextBit())
287       Вызывает std::swap(first_half, second_half)
291   Обновляет levels[axis] операцией += с 1
292   Если (first_half)
293     Вызывает status_q.push(DecodingStatus(first_half, old_base, levels, axis))
295   Если (second_half)
296     Вызывает status_q.push(DecodingStatus(second_half, new_base, levels, axis))
```

<a id="sym-421562"></a>

## draco::IntegerPointsKdTreeEncoder::IntegerPointsKdTreeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 121 · function

```
draco::IntegerPointsKdTreeEncoder::IntegerPointsKdTreeEncoder()
```

AST · строки 121–121

```
121 Инициализирует — : bit_length_(0)
121 Пустое тело функции.
```

<a id="sym-421563"></a>

## draco::IntegerPointsKdTreeEncoder::EncodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 126 · prototype

```
bool draco::IntegerPointsKdTreeEncoder::EncodePoints(RandomAccessIteratorT begin,RandomAccessIteratorT end,const uint32_t & bit_length,EncoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0422.md#sym-421572)

Комментарий исходника

```
Encodes an integer point cloud given by [begin,end) into buffer.
|bit_length| gives the highest bit used for all coordinates.
```

<a id="sym-421564"></a>

## draco::IntegerPointsKdTreeEncoder::EncodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 131 · function

```
bool draco::IntegerPointsKdTreeEncoder::EncodePoints(RandomAccessIteratorT begin,RandomAccessIteratorT end,EncoderBuffer * buffer)
```

Возвращает результат EncodePoints с аргументами begin, end, 32, buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает EncodePoints(begin, end, 32, buffer)
```

<a id="sym-421565"></a>

## draco::IntegerPointsKdTreeEncoder::GetAxis

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 141 · prototype

```
uint32_t draco::IntegerPointsKdTreeEncoder::GetAxis(RandomAccessIteratorT begin,RandomAccessIteratorT end,const PointDiT & old_base,std::array<uint32_t,D> levels,uint32_t last_axis)
```

[Разбор связанной реализации](symbols-0422.md#sym-421573)

<a id="sym-421566"></a>

## draco::IntegerPointsKdTreeEncoder::EncodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 146 · prototype

```
void draco::IntegerPointsKdTreeEncoder::EncodeInternal(RandomAccessIteratorT begin,RandomAccessIteratorT end,PointDiT old_base,std::array<uint32_t,D> levels,uint32_t last_axis)
```

[Разбор связанной реализации](symbols-0422.md#sym-421574)

<a id="sym-421567"></a>

## draco::IntegerPointsKdTreeEncoder::Splitter::Splitter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 152 · function

```
draco::IntegerPointsKdTreeEncoder::Splitter::Splitter(int axis,uint32_t value)
```

AST · строки 152–152

```
152 Инициализирует — : axis_(axis), value_(value)
152 Пустое тело функции.
```

<a id="sym-421568"></a>

## draco::IntegerPointsKdTreeEncoder::Splitter::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 153 · function

```
bool draco::IntegerPointsKdTreeEncoder::Splitter::operator ()(const PointDiT & a)
```

AST · строки 153–153

```
153 Возвращает a[axis_] < value_
```

<a id="sym-421569"></a>

## draco::IntegerPointsKdTreeEncoder::EncodeNumber

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 160 · function

```
void draco::IntegerPointsKdTreeEncoder::EncodeNumber(int nbits,uint32_t value)
```

Передаёт управление numbers_encoder_.EncodeLeastSignificantBits32 с аргументами nbits, value. Сам вызов записан как отдельная инструкция.

AST · строки 160–162

```
161 Вызывает numbers_encoder_.EncodeLeastSignificantBits32(nbits, value)
```

<a id="sym-421570"></a>

## draco::IntegerPointsKdTreeEncoder::EncodingStatus::EncodingStatus

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 166 · function

```
draco::IntegerPointsKdTreeEncoder::EncodingStatus::EncodingStatus(RandomAccessIteratorT begin_,RandomAccessIteratorT end_,const PointDiT & old_base_,std::array<uint32_t,PointTraits<PointDiT>::Dimension ()> levels_,uint32_t last_axis_)
```

AST · строки 166–177

```
171 Инициализирует — : begin(begin_), end(end_), old_base(old_base_), levels(levels_), last_axis(last_axis_)
176 Записывает в num_remaining_points значение end - begin
```

<a id="sym-421571"></a>

## draco::IntegerPointsKdTreeEncoder::operator <

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 185 · function

```
bool draco::IntegerPointsKdTreeEncoder::operator <(const EncodingStatus & l,const EncodingStatus & r)
```

Результат определяет оператор < для левого операнда l.num_remaining_points и правого операнда r.num_remaining_points.

AST · строки 185–187

```
186 Возвращает l.num_remaining_points < r.num_remaining_points
```

<a id="sym-421572"></a>

## draco::IntegerPointsKdTreeEncoder::EncodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 200 · function

```
bool draco::IntegerPointsKdTreeEncoder::EncodePoints(RandomAccessIteratorT begin,RandomAccessIteratorT end,const uint32_t & bit_length,EncoderBuffer * buffer)
```

AST · строки 200–226

```
203 Записывает в bit_length_ значение bit_length
204 Записывает в num_points_ значение end - begin
206 Вызывает buffer->Encode(bit_length_)
207 Вызывает buffer->Encode(num_points_)
208 Если (num_points_ == 0)
209   Возвращает true
212 Вызывает numbers_encoder_.StartEncoding()
213 Вызывает remaining_bits_encoder_.StartEncoding()
214 Вызывает axis_encoder_.StartEncoding()
215 Вызывает half_encoder_.StartEncoding()
217 Вызывает EncodeInternal(begin, end, PointTraits<PointDiT>::Origin(), PointTraits<PointDiT>::ZeroArray(), 0)
220 Вызывает numbers_encoder_.EndEncoding(buffer)
221 Вызывает remaining_bits_encoder_.EndEncoding(buffer)
222 Вызывает axis_encoder_.EndEncoding(buffer)
223 Вызывает half_encoder_.EndEncoding(buffer)
225 Возвращает true
```

<a id="sym-421573"></a>

## draco::IntegerPointsKdTreeEncoder::GetAxis

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 229 · function

```
uint32_t draco::IntegerPointsKdTreeEncoder::GetAxis(RandomAccessIteratorT begin,RandomAccessIteratorT end,const PointDiT & old_base,std::array<uint32_t,D> levels,uint32_t last_axis)
```

AST · строки 229–293

```
233 Если (!Policy::select_axis)
234   Возвращает DRACO_INCREMENT_MOD(last_axis, D)
243 Вызывает DRACO_DCHECK_EQ(true, end - begin != 0)
245 Объявляет — uint32_t best_axis = 0;
246 Если (end - begin < 64)
247   Цикл — for (uint32_t axis = 1; axis < D; ++axis)
248     Если (levels[best_axis] > levels[axis])
249       Записывает в best_axis значение axis
252 Иначе
253   Объявляет — const uint32_t size = (end - begin);
254   Объявляет — std::array<uint32_t, D> num_remaining_bits = PointTraits<PointDiT>::ZeroArray();
256   Цикл — for (int i = 0; i < D; i++)
257     Записывает в num_remaining_bits[i] значение bit_length_ - levels[i]
259   Объявляет — PointDiT split(old_base);
261   Цикл — for (int i = 0; i < D; i++)
262     Если (num_remaining_bits[i])
263       Обновляет split[i] операцией += с 1 << (num_remaining_bits[i] - 1)
267   Объявляет — std::array<uint32_t, D> deviations = PointTraits<PointDiT>::ZeroArray();
268   Цикл — for (auto it = begin; it != end; ++it)
269     Цикл — for (int i = 0; i < D; i++)
270       Обновляет deviations[i] операцией += с ((*it)[i] < split[i])
273   Цикл — for (int i = 0; i < D; i++)
274     Записывает в deviations[i] значение std::max(size - deviations[i], deviations[i])
277   Объявляет — uint32_t max_value = 0;
278   Записывает в best_axis значение 0
279   Цикл — for (int i = 0; i < D; i++)
281     Если (num_remaining_bits[i])
283       Если (max_value < deviations[i])
284         Записывает в max_value значение deviations[i]
285         Записывает в best_axis значение i
289   Вызывает axis_encoder_.EncodeLeastSignificantBits32(4, best_axis)
292 Возвращает best_axis
```

<a id="sym-421574"></a>

## draco::IntegerPointsKdTreeEncoder::EncodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/integer_points_kd_tree_encoder.h, строка 297 · function

```
void draco::IntegerPointsKdTreeEncoder::EncodeInternal(RandomAccessIteratorT begin,RandomAccessIteratorT end,PointDiT old_base,std::array<uint32_t,D> levels,uint32_t last_axis)
```

AST · строки 297–389

```
300 Объявляет — EncodingStatus<RandomAccessIteratorT> init_status(begin, end, old_base, levels, last_axis);
302 Объявляет — typename Policy::template QueuingStrategy< EncodingStatus<RandomAccessIteratorT>> status_q;
306 Вызывает status_q.push(init_status)
308 Цикл с условием — while (!status_q.empty())
309   Объявляет — EncodingStatus<RandomAccessIteratorT> status = status_q.front();
310   Вызывает status_q.pop()
312   Записывает в begin значение status.begin
313   Записывает в end значение status.end
314   Записывает в old_base значение status.old_base
315   Записывает в levels значение status.levels
316   Записывает в last_axis значение status.last_axis
318   Объявляет — const uint32_t axis = GetAxis(begin, end, old_base, levels, last_axis);
319   Объявляет — const uint32_t level = levels[axis];
320   Объявляет — const uint32_t num_remaining_points = end - begin;
323   Если ((bit_length_ - level) == 0)
324     Переходит к следующей итерации — continue;
329   Если (num_remaining_points <= 2)
330     Объявляет — std::array<uint32_t, D> axes;
331     Записывает в axes[0] значение axis
332     Цикл — for (int i = 1; i < D; i++)
333       Записывает в axes[i] значение DRACO_INCREMENT_MOD(axes[i - 1], D)
336     Объявляет — std::array<uint32_t, D> num_remaining_bits;
337     Цикл — for (int i = 0; i < D; i++)
338       Записывает в num_remaining_bits[i] значение bit_length_ - levels[axes[i]]
341     Цикл — for (uint32_t i = 0; i < num_remaining_points; ++i)
342       Объявляет — const PointDiT &p = *(begin + i);
343       Цикл — for (int j = 0; j < D; j++)
344         Если (num_remaining_bits[j])
345           Вызывает remaining_bits_encoder_.EncodeLeastSignificantBits32( num_remaining_bits[j], p[axes[j]])
350     Переходит к следующей итерации — continue;
353   Объявляет — const uint32_t num_remaining_bits = bit_length_ - level;
354   Объявляет — const uint32_t modifier = 1 << (num_remaining_bits - 1);
355   Объявляет — PointDiT new_base(old_base);
356   Обновляет new_base[axis] операцией += с modifier
357   Объявляет — const RandomAccessIteratorT split = std::partition(begin, end, Splitter(axis, new_base[axis]));
360   Вызывает DRACO_DCHECK_EQ(true, (end - begin) > 0)
363   Объявляет — const int required_bits = MostSignificantBit(num_remaining_points);
365   Объявляет — const uint32_t first_half = split - begin;
366   Объявляет — const uint32_t second_half = end - split;
367   Объявляет — const bool left = first_half < second_half;
369   Если (first_half != second_half)
370     Вызывает half_encoder_.EncodeBit(left)
373   Если (left)
374     Вызывает EncodeNumber(required_bits, num_remaining_points / 2 - first_half)
375   Иначе
376     Вызывает EncodeNumber(required_bits, num_remaining_points / 2 - second_half)
379   Обновляет levels[axis] операцией += с 1
380   Если (split != begin)
381     Вызывает status_q.push(EncodingStatus<RandomAccessIteratorT>( begin, split, old_base, levels, axis))
384   Если (split != end)
385     Вызывает status_q.push(EncodingStatus<RandomAccessIteratorT>(split, end, new_base, levels, axis))
```

<a id="sym-421575"></a>

## draco::PointDLess::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/point_cloud_types.h, строка 42 · function

```
bool draco::PointDLess::operator ()(const VectorD<CoeffT,dimension_t> & a,const VectorD<CoeffT,dimension_t> & b) const
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 42–45

```
44 Возвращает a < b
```

<a id="sym-421576"></a>

## draco::PointTraits::Dimension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/point_cloud_types.h, строка 57 · function

```
uint32_t draco::PointTraits::Dimension()
```

AST · строки 57–57

```
57 Возвращает dimension_t
```

<a id="sym-421577"></a>

## draco::PointTraits::Origin

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/point_cloud_types.h, строка 58 · function

```
PointD draco::PointTraits::Origin()
```

AST · строки 58–64

```
59 Объявляет — PointD origin;
60 Цикл — for (uint32_t i = 0; i < dimension_t; i++)
61   Вложенное определение — origin(i) = 0;
63 Возвращает origin
```

<a id="sym-421578"></a>

## draco::PointTraits::ZeroArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/point_cloud_types.h, строка 65 · function

```
std::array<uint32_t,dimension_t> draco::PointTraits::ZeroArray()
```

AST · строки 65–71

```
66 Объявляет — std::array<uint32_t, dimension_t> zero;
67 Цикл — for (uint32_t i = 0; i < dimension_t; i++)
68   Записывает в zero[i] значение 0
70 Возвращает zero
```

<a id="sym-421579"></a>

## draco::QuantizePoints3

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/quantize_points_3.h, строка 32 · function

```
OutputIterator draco::QuantizePoints3(const PointIterator & begin,const PointIterator & end,QuantizationInfo * info,OutputIterator oit)
```

AST · строки 32–59

```
35 Вызывает DRACO_DCHECK_GE(info->quantization_bits, 0)
37 Объявляет — float max_range = 0;
38 Цикл — for (auto it = begin; it != end; ++it)
39   Записывает в max_range значение std::max(std::fabs((*it)[0]), max_range)
40   Записывает в max_range значение std::max(std::fabs((*it)[1]), max_range)
41   Записывает в max_range значение std::max(std::fabs((*it)[2]), max_range)
44 Объявляет — const uint32_t max_quantized_value((1u << info->quantization_bits) - 1);
45 Объявляет — Quantizer quantize;
46 Вызывает quantize.Init(max_range, max_quantized_value)
47 Записывает в info->range значение max_range
49 Объявляет — Point3ui qpoint;
50 Цикл — for (auto it = begin; it != end; ++it)
52   Записывает в qpoint[0] значение quantize((*it)[0]) + max_quantized_value
53   Записывает в qpoint[1] значение quantize((*it)[1]) + max_quantized_value
54   Записывает в qpoint[2] значение quantize((*it)[2]) + max_quantized_value
55   Записывает в *oit++ значение (qpoint)
58 Возвращает oit
```

<a id="sym-421580"></a>

## draco::DequantizePoints3

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/quantize_points_3.h, строка 62 · function

```
void draco::DequantizePoints3(const QPointIterator & begin,const QPointIterator & end,const QuantizationInfo & info,OutputIterator & oit)
```

AST · строки 62–80

```
64 Вызывает DRACO_DCHECK_GE(info.quantization_bits, 0)
65 Вызывает DRACO_DCHECK_GE(info.range, 0)
67 Объявляет — const uint32_t quantization_bits = info.quantization_bits;
68 Объявляет — const float range = info.range;
69 Объявляет — const uint32_t max_quantized_value((1u << quantization_bits) - 1);
70 Объявляет — Dequantizer dequantize;
71 Вызывает dequantize.Init(range, max_quantized_value)
73 Цикл — for (auto it = begin; it != end; ++it)
74   Объявляет — const float x = dequantize((*it)[0] - max_quantized_value);
75   Объявляет — const float y = dequantize((*it)[1] - max_quantized_value);
76   Объявляет — const float z = dequantize((*it)[2] - max_quantized_value);
77   Записывает в *oit значение Point3f(x, y, z)
78   Операция — ++oit
```

<a id="sym-421581"></a>

## draco::Queue::empty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 29 · function

```
bool draco::Queue::empty() const
```

Возвращает результат q_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает q_.empty()
```

<a id="sym-421582"></a>

## draco::Queue::size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 30 · function

```
std::queue<T>::size_type draco::Queue::size() const
```

Возвращает результат q_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает q_.size()
```

<a id="sym-421583"></a>

## draco::Queue::clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 31 · function

```
void draco::Queue::clear()
```

Возвращает результат q_.clear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает q_.clear()
```

<a id="sym-421584"></a>

## draco::Queue::push

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 32 · function

```
void draco::Queue::push(const T & value)
```

Передаёт управление q_.push с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает q_.push(value)
```

<a id="sym-421585"></a>

## draco::Queue::push

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 33 · function

```
void draco::Queue::push(T && value)
```

AST · строки 33–33

```
33 Вызывает q_.push(std::move(value))
```

<a id="sym-421586"></a>

## draco::Queue::pop

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 34 · function

```
void draco::Queue::pop()
```

Передаёт управление q_.pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает q_.pop()
```

<a id="sym-421587"></a>

## draco::Queue::front

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 35 · function

```
std::queue<T>::const_reference draco::Queue::front() const
```

Возвращает результат q_.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает q_.front()
```

<a id="sym-421588"></a>

## draco::Stack::empty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 44 · function

```
bool draco::Stack::empty() const
```

Возвращает результат s_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает s_.empty()
```

<a id="sym-421589"></a>

## draco::Stack::size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 45 · function

```
std::stack<T>::size_type draco::Stack::size() const
```

Возвращает результат s_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает s_.size()
```

<a id="sym-421590"></a>

## draco::Stack::clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 46 · function

```
void draco::Stack::clear()
```

Возвращает результат s_.clear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает s_.clear()
```

<a id="sym-421591"></a>

## draco::Stack::push

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 47 · function

```
void draco::Stack::push(const T & value)
```

Передаёт управление s_.push с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает s_.push(value)
```

<a id="sym-421592"></a>

## draco::Stack::push

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 48 · function

```
void draco::Stack::push(T && value)
```

AST · строки 48–48

```
48 Вызывает s_.push(std::move(value))
```

<a id="sym-421593"></a>

## draco::Stack::pop

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 49 · function

```
void draco::Stack::pop()
```

Передаёт управление s_.pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает s_.pop()
```

<a id="sym-421594"></a>

## draco::Stack::front

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 50 · function

```
std::stack<T>::const_reference draco::Stack::front() const
```

Возвращает результат s_.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает s_.top()
```

<a id="sym-421595"></a>

## draco::PriorityQueue::empty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 61 · function

```
bool draco::PriorityQueue::empty() const
```

Возвращает результат s_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает s_.empty()
```

<a id="sym-421596"></a>

## draco::PriorityQueue::size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 62 · function

```
QType::size_type draco::PriorityQueue::size() const
```

Возвращает результат s_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает s_.size()
```

<a id="sym-421597"></a>

## draco::PriorityQueue::clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 63 · function

```
void draco::PriorityQueue::clear()
```

Возвращает результат s_.clear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает s_.clear()
```

<a id="sym-421598"></a>

## draco::PriorityQueue::push

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 64 · function

```
void draco::PriorityQueue::push(const T & value)
```

Передаёт управление s_.push с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает s_.push(value)
```

<a id="sym-421599"></a>

## draco::PriorityQueue::push

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 65 · function

```
void draco::PriorityQueue::push(T && value)
```

AST · строки 65–65

```
65 Вызывает s_.push(std::move(value))
```

<a id="sym-421600"></a>

## draco::PriorityQueue::pop

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 66 · function

```
void draco::PriorityQueue::pop()
```

Передаёт управление s_.pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает s_.pop()
```

<a id="sym-421601"></a>

## draco::PriorityQueue::front

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/algorithms/queuing_policy.h, строка 67 · function

```
QType::const_reference draco::PriorityQueue::front() const
```

Возвращает результат s_.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает s_.top()
```

<a id="sym-421602"></a>

## draco::PointCloudDecoder::PointCloudDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 30 · prototype

```
draco::PointCloudDecoder::PointCloudDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421603"></a>

## draco::PointCloudDecoder::~PointCloudDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 31 · prototype

```
draco::PointCloudDecoder::~PointCloudDecoder()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421604"></a>

## draco::PointCloudDecoder::GetGeometryType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 33 · function

```
EncodedGeometryType draco::PointCloudDecoder::GetGeometryType() const
```

AST · строки 33–33

```
33 Возвращает POINT_CLOUD
```

<a id="sym-421605"></a>

## draco::PointCloudDecoder::DecodeHeader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 37 · prototype

```
Status draco::PointCloudDecoder::DecodeHeader(DecoderBuffer * buffer,DracoHeader * out_header)
```

Комментарий исходника

```
Decodes a Draco header int other provided |out_header|.
Returns false on error.
```

<a id="sym-421606"></a>

## draco::PointCloudDecoder::Decode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 40 · prototype

```
Status draco::PointCloudDecoder::Decode(const DecoderOptions & options,DecoderBuffer * in_buffer,PointCloud * out_point_cloud)
```

Комментарий исходника

```
The main entry point for point cloud decoding.
```

<a id="sym-421607"></a>

## draco::PointCloudDecoder::SetAttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 43 · function

```
bool draco::PointCloudDecoder::SetAttributesDecoder(int att_decoder_id,std::unique_ptr<AttributesDecoderInterface> decoder)
```

AST · строки 43–53

```
45 Если (att_decoder_id < 0)
46   Возвращает false
48 Если (att_decoder_id >= static_cast<int>(attributes_decoders_.size()))
49   Вызывает attributes_decoders_.resize(att_decoder_id + 1)
51 Записывает в attributes_decoders_[att_decoder_id] значение std::move(decoder)
52 Возвращает true
```

<a id="sym-421608"></a>

## draco::PointCloudDecoder::GetPortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 61 · prototype

```
const PointAttribute * draco::PointCloudDecoder::GetPortableAttribute(int32_t point_attribute_id)
```

Комментарий исходника

```
Returns an attribute containing decoded data in their portable form that
is guaranteed to be the same for both encoder and decoder. I.e., it returns
an attribute before it was transformed back into its final form which may
be slightly different (non-portable) across platforms. For example, for
attributes encoded with quantization, this method returns an attribute
that contains the quantized values (before the dequantization step).
```

<a id="sym-421609"></a>

## draco::PointCloudDecoder::bitstream_version

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 63 · function

```
uint16_t draco::PointCloudDecoder::bitstream_version() const
```

Возвращает результат DRACO_BITSTREAM_VERSION с аргументами version_major_, version_minor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает DRACO_BITSTREAM_VERSION(version_major_, version_minor_)
```

<a id="sym-421610"></a>

## draco::PointCloudDecoder::attributes_decoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 67 · function

```
const AttributesDecoderInterface * draco::PointCloudDecoder::attributes_decoder(int dec_id)
```

AST · строки 67–69

```
68 Возвращает attributes_decoders_[dec_id].get()
```

<a id="sym-421611"></a>

## draco::PointCloudDecoder::num_attributes_decoders

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 70 · function

```
int32_t draco::PointCloudDecoder::num_attributes_decoders() const
```

AST · строки 70–72

```
71 Возвращает static_cast<int32_t>(attributes_decoders_.size())
```

<a id="sym-421612"></a>

## draco::PointCloudDecoder::point_cloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 76 · function

```
PointCloud * draco::PointCloudDecoder::point_cloud()
```

AST · строки 76–76

```
76 Возвращает point_cloud_
```

<a id="sym-421613"></a>

## draco::PointCloudDecoder::point_cloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 77 · function

```
const PointCloud * draco::PointCloudDecoder::point_cloud() const
```

AST · строки 77–77

```
77 Возвращает point_cloud_
```

<a id="sym-421614"></a>

## draco::PointCloudDecoder::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 79 · function

```
DecoderBuffer * draco::PointCloudDecoder::buffer()
```

AST · строки 79–79

```
79 Возвращает buffer_
```

<a id="sym-421615"></a>

## draco::PointCloudDecoder::options

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 80 · function

```
const DecoderOptions * draco::PointCloudDecoder::options() const
```

AST · строки 80–80

```
80 Возвращает options_
```

<a id="sym-421616"></a>

## draco::PointCloudDecoder::InitializeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 85 · function

```
bool draco::PointCloudDecoder::InitializeDecoder()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-421617"></a>

## draco::PointCloudDecoder::CreateAttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 88 · prototype

```
bool draco::PointCloudDecoder::CreateAttributesDecoder(int32_t att_decoder_id)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421618"></a>

## draco::PointCloudDecoder::DecodeGeometryData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 89 · function

```
bool draco::PointCloudDecoder::DecodeGeometryData()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-421619"></a>

## draco::PointCloudDecoder::DecodePointAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 90 · prototype

```
bool draco::PointCloudDecoder::DecodePointAttributes()
```

Реализация для этой записи пока не установлена.

<a id="sym-421620"></a>

## draco::PointCloudDecoder::DecodeAllAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 92 · prototype

```
bool draco::PointCloudDecoder::DecodeAllAttributes()
```

Реализация для этой записи пока не установлена.

<a id="sym-421621"></a>

## draco::PointCloudDecoder::OnAttributesDecoded

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 93 · function

```
bool draco::PointCloudDecoder::OnAttributesDecoded()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-421622"></a>

## draco::PointCloudDecoder::DecodeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_decoder.h, строка 95 · prototype

```
Status draco::PointCloudDecoder::DecodeMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-421623"></a>

## draco::PointCloudEncoder::PointCloudEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 31 · prototype

```
draco::PointCloudEncoder::PointCloudEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421624"></a>

## draco::PointCloudEncoder::~PointCloudEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 32 · prototype

```
draco::PointCloudEncoder::~PointCloudEncoder()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421625"></a>

## draco::PointCloudEncoder::SetPointCloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 36 · prototype

```
void draco::PointCloudEncoder::SetPointCloud(const PointCloud & pc)
```

Комментарий исходника

```
Sets the point cloud that is going be encoded. Must be called before the
Encode() method.
```

<a id="sym-421626"></a>

## draco::PointCloudEncoder::Encode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 39 · prototype

```
Status draco::PointCloudEncoder::Encode(const EncoderOptions & options,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
The main entry point that encodes provided point cloud.
```

<a id="sym-421627"></a>

## draco::PointCloudEncoder::GetGeometryType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 41 · function

```
EncodedGeometryType draco::PointCloudEncoder::GetGeometryType() const
```

AST · строки 41–41

```
41 Возвращает POINT_CLOUD
```

<a id="sym-421628"></a>

## draco::PointCloudEncoder::GetEncodingMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 45 · prototype

```
uint8_t draco::PointCloudEncoder::GetEncodingMethod() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421629"></a>

## draco::PointCloudEncoder::num_encoded_points

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 50 · function

```
size_t draco::PointCloudEncoder::num_encoded_points() const
```

AST · строки 50–50

```
50 Возвращает num_encoded_points_
```

<a id="sym-421630"></a>

## draco::PointCloudEncoder::num_attributes_encoders

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 52 · function

```
int draco::PointCloudEncoder::num_attributes_encoders() const
```

AST · строки 52–54

```
53 Возвращает static_cast<int>(attributes_encoders_.size())
```

<a id="sym-421631"></a>

## draco::PointCloudEncoder::attributes_encoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 55 · function

```
AttributesEncoder * draco::PointCloudEncoder::attributes_encoder(int i)
```

AST · строки 55–57

```
56 Возвращает attributes_encoders_[i].get()
```

<a id="sym-421632"></a>

## draco::PointCloudEncoder::AddAttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 60 · function

```
int draco::PointCloudEncoder::AddAttributesEncoder(std::unique_ptr<AttributesEncoder> att_enc)
```

AST · строки 60–63

```
61 Вызывает attributes_encoders_.push_back(std::move(att_enc))
62 Возвращает static_cast<int>(attributes_encoders_.size() - 1)
```

<a id="sym-421633"></a>

## draco::PointCloudEncoder::MarkParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 68 · prototype

```
bool draco::PointCloudEncoder::MarkParentAttribute(int32_t parent_att_id)
```

Комментарий исходника

```
Marks one attribute as a parent of another attribute. Must be called after
all attribute encoders are created (usually in the
AttributeEncoder::Init() method).
```

<a id="sym-421634"></a>

## draco::PointCloudEncoder::GetPortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 73 · prototype

```
const PointAttribute * draco::PointCloudEncoder::GetPortableAttribute(int32_t point_attribute_id)
```

Комментарий исходника

```
Returns an attribute containing portable version of the attribute data that
is guaranteed to be encoded losslessly. This attribute can be used safely
as predictor for other attributes.
```

<a id="sym-421635"></a>

## draco::PointCloudEncoder::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 75 · function

```
EncoderBuffer * draco::PointCloudEncoder::buffer()
```

AST · строки 75–75

```
75 Возвращает buffer_
```

<a id="sym-421636"></a>

## draco::PointCloudEncoder::options

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 76 · function

```
const EncoderOptions * draco::PointCloudEncoder::options() const
```

AST · строки 76–76

```
76 Возвращает options_
```

<a id="sym-421637"></a>

## draco::PointCloudEncoder::point_cloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 77 · function

```
const PointCloud * draco::PointCloudEncoder::point_cloud() const
```

AST · строки 77–77

```
77 Возвращает point_cloud_
```

<a id="sym-421638"></a>

## draco::PointCloudEncoder::InitializeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 82 · function

```
bool draco::PointCloudEncoder::InitializeEncoder()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-421639"></a>

## draco::PointCloudEncoder::EncodeEncoderData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 85 · function

```
bool draco::PointCloudEncoder::EncodeEncoderData()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-421640"></a>

## draco::PointCloudEncoder::EncodeGeometryData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 88 · function

```
Status draco::PointCloudEncoder::EncodeGeometryData()
```

Возвращает результат OkStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает OkStatus()
```

<a id="sym-421641"></a>

## draco::PointCloudEncoder::EncodePointAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 94 · prototype

```
bool draco::PointCloudEncoder::EncodePointAttributes()
```

Комментарий исходника

```
encode all attribute values. The attribute encoders are sorted to resolve
any attribute dependencies and all the encoded data is stored into the
|buffer_|.
Returns false if the encoding failed.
```

<a id="sym-421642"></a>

## draco::PointCloudEncoder::GenerateAttributesEncoders

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 99 · prototype

```
bool draco::PointCloudEncoder::GenerateAttributesEncoders()
```

Комментарий исходника

```
Generate attribute encoders that are going to be used for encoding
point attribute data. Calls GenerateAttributesEncoder() for every attribute
of the encoded PointCloud.
```

<a id="sym-421643"></a>

## draco::PointCloudEncoder::GenerateAttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 106 · prototype

```
bool draco::PointCloudEncoder::GenerateAttributesEncoder(int32_t att_id)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421644"></a>

## draco::PointCloudEncoder::EncodeAttributesEncoderIdentifier

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 111 · function

```
bool draco::PointCloudEncoder::EncodeAttributesEncoderIdentifier(int32_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–113

```
112 Возвращает true
```

<a id="sym-421645"></a>

## draco::PointCloudEncoder::EncodeAllAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 116 · prototype

```
bool draco::PointCloudEncoder::EncodeAllAttributes()
```

Комментарий исходника

```
Encodes all the attribute data using the created attribute encoders.
```

<a id="sym-421646"></a>

## draco::PointCloudEncoder::ComputeNumberOfEncodedPoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 119 · prototype

```
void draco::PointCloudEncoder::ComputeNumberOfEncodedPoints()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421647"></a>

## draco::PointCloudEncoder::set_num_encoded_points

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 121 · function

```
void draco::PointCloudEncoder::set_num_encoded_points(size_t num_points)
```

Выполняет присваивание num_encoded_points_ из num_points. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–123

```
122 Записывает в num_encoded_points_ значение num_points
```

<a id="sym-421648"></a>

## draco::PointCloudEncoder::EncodeHeader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 127 · prototype

```
Status draco::PointCloudEncoder::EncodeHeader()
```

Комментарий исходника

```
Encodes Draco header that is the same for all encoders.
```

<a id="sym-421649"></a>

## draco::PointCloudEncoder::EncodeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 130 · prototype

```
Status draco::PointCloudEncoder::EncodeMetadata()
```

Комментарий исходника

```
Encode metadata.
```

<a id="sym-421650"></a>

## draco::PointCloudEncoder::RearrangeAttributesEncoders

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_encoder.h, строка 135 · prototype

```
bool draco::PointCloudEncoder::RearrangeAttributesEncoders()
```

Комментарий исходника

```
Rearranges attribute encoders and their attributes to reflect the
underlying attribute dependencies. This ensures that the attributes are
encoded in the correct order (parent attributes before their children).
```

<a id="sym-421651"></a>

## draco::PointCloudKdTreeDecoder::DecodeGeometryData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_kd_tree_decoder.h, строка 25 · prototype

```
bool draco::PointCloudKdTreeDecoder::DecodeGeometryData()
```

Реализация для этой записи пока не установлена.

<a id="sym-421652"></a>

## draco::PointCloudKdTreeDecoder::CreateAttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_kd_tree_decoder.h, строка 26 · prototype

```
bool draco::PointCloudKdTreeDecoder::CreateAttributesDecoder(int32_t att_decoder_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421653"></a>

## draco::PointCloudKdTreeEncoder::GetEncodingMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_kd_tree_encoder.h, строка 33 · function

```
uint8_t draco::PointCloudKdTreeEncoder::GetEncodingMethod() const
```

AST · строки 33–35

```
34 Возвращает POINT_CLOUD_KD_TREE_ENCODING
```

<a id="sym-421654"></a>

## draco::PointCloudKdTreeEncoder::EncodeGeometryData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_kd_tree_encoder.h, строка 38 · prototype

```
Status draco::PointCloudKdTreeEncoder::EncodeGeometryData()
```

Реализация для этой записи пока не установлена.

<a id="sym-421655"></a>

## draco::PointCloudKdTreeEncoder::GenerateAttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_kd_tree_encoder.h, строка 39 · prototype

```
bool draco::PointCloudKdTreeEncoder::GenerateAttributesEncoder(int32_t att_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421656"></a>

## draco::PointCloudKdTreeEncoder::ComputeNumberOfEncodedPoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_kd_tree_encoder.h, строка 40 · prototype

```
void draco::PointCloudKdTreeEncoder::ComputeNumberOfEncodedPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-421657"></a>

## draco::PointCloudSequentialDecoder::DecodeGeometryData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_sequential_decoder.h, строка 27 · prototype

```
bool draco::PointCloudSequentialDecoder::DecodeGeometryData()
```

Реализация для этой записи пока не установлена.

<a id="sym-421658"></a>

## draco::PointCloudSequentialDecoder::CreateAttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_sequential_decoder.h, строка 28 · prototype

```
bool draco::PointCloudSequentialDecoder::CreateAttributesDecoder(int32_t att_decoder_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421659"></a>

## draco::PointCloudSequentialEncoder::GetEncodingMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_sequential_encoder.h, строка 31 · function

```
uint8_t draco::PointCloudSequentialEncoder::GetEncodingMethod() const
```

AST · строки 31–33

```
32 Возвращает POINT_CLOUD_SEQUENTIAL_ENCODING
```

<a id="sym-421660"></a>

## draco::PointCloudSequentialEncoder::EncodeGeometryData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_sequential_encoder.h, строка 36 · prototype

```
Status draco::PointCloudSequentialEncoder::EncodeGeometryData()
```

Реализация для этой записи пока не установлена.

<a id="sym-421661"></a>

## draco::PointCloudSequentialEncoder::GenerateAttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_sequential_encoder.h, строка 37 · prototype

```
bool draco::PointCloudSequentialEncoder::GenerateAttributesEncoder(int32_t att_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421662"></a>

## draco::PointCloudSequentialEncoder::ComputeNumberOfEncodedPoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/point_cloud/point_cloud_sequential_encoder.h, строка 38 · prototype

```
void draco::PointCloudSequentialEncoder::ComputeNumberOfEncodedPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-421663"></a>

## draco::CountOneBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bit_utils.h, строка 33 · function

```
int draco::CountOneBits32(uint32_t n)
```

AST · строки 33–37

```
34 Обновляет n операцией -= с ((n >> 1) & 0x55555555)
35 Записывает в n значение ((n >> 2) & 0x33333333) + (n & 0x33333333)
36 Возвращает (((n + (n >> 4)) & 0xF0F0F0F) * 0x1010101) >> 24
```

<a id="sym-421664"></a>

## draco::ReverseBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bit_utils.h, строка 39 · function

```
uint32_t draco::ReverseBits32(uint32_t n)
```

AST · строки 39–45

```
40 Записывает в n значение ((n >> 1) & 0x55555555) | ((n & 0x55555555) << 1)
41 Записывает в n значение ((n >> 2) & 0x33333333) | ((n & 0x33333333) << 2)
42 Записывает в n значение ((n >> 4) & 0x0F0F0F0F) | ((n & 0x0F0F0F0F) << 4)
43 Записывает в n значение ((n >> 8) & 0x00FF00FF) | ((n & 0x00FF00FF) << 8)
44 Возвращает (n >> 16) | (n << 16)
```

<a id="sym-421665"></a>

## draco::CopyBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bit_utils.h, строка 49 · function

```
void draco::CopyBits32(uint32_t * dst,int dst_offset,uint32_t src,int src_offset,int nbits)
```

AST · строки 49–54

```
51 Объявляет — const uint32_t mask = (~static_cast<uint32_t>(0)) >> (32 - nbits) << dst_offset;
53 Записывает в *dst значение (*dst & (~mask)) | (((src >> src_offset) << dst_offset) & mask)
```

<a id="sym-421666"></a>

## draco::MostSignificantBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bit_utils.h, строка 58 · function

```
int draco::MostSignificantBit(uint32_t n)
```

AST · строки 58–75

```
59 Ветка препроцессора — #if defined(__GNUC__)
60   Возвращает 31 ^ __builtin_clz(n)
61   Ветка препроцессора — #elif defined(_MSC_VER)
63     Объявляет — unsigned long where;
64     Вызывает _BitScanReverse(&where, n)
65     Возвращает (int)where
66     Ветка препроцессора — #else
68       Объявляет — int msb = -1;
69       Цикл с условием — while (n != 0)
70         Операция — msb++
71         Обновляет n операцией >>= с 1
73       Возвращает msb
```

<a id="sym-421667"></a>

## draco::ConvertSignedIntsToSymbols

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bit_utils.h, строка 79 · prototype

```
void draco::ConvertSignedIntsToSymbols(const int32_t * in,int in_values,uint32_t * out)
```

Комментарий исходника

```
Helper function that converts signed integer values into unsigned integer
symbols that can be encoded using an entropy encoder.
```

<a id="sym-421668"></a>

## draco::ConvertSymbolsToSignedInts

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bit_utils.h, строка 84 · prototype

```
void draco::ConvertSymbolsToSignedInts(const uint32_t * in,int in_values,int32_t * out)
```

Комментарий исходника

```
Converts unsigned integer symbols encoded with an entropy encoder back to
signed values.
```

<a id="sym-421669"></a>

## draco::ConvertSignedIntToSymbol

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bit_utils.h, строка 90 · function

```
std::make_unsigned<IntTypeT>::type draco::ConvertSignedIntToSymbol(IntTypeT val)
```

AST · строки 90–103

```
92 Операция — typedef typename std::make_unsigned<IntTypeT>::type UnsignedType;
93 Операция — static_assert(std::is_integral<IntTypeT>::value, "IntTypeT is not integral.");
95 Если (val >= 0)
96   Возвращает static_cast<UnsignedType>(val) << 1
98 Записывает в val значение -(val + 1)
99 Объявляет — UnsignedType ret = static_cast<UnsignedType>(val);
100 Обновляет ret операцией <<= с 1
101 Обновляет ret операцией |= с 1
102 Возвращает ret
```

<a id="sym-421670"></a>

## draco::ConvertSymbolToSignedInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bit_utils.h, строка 108 · function

```
std::make_signed<IntTypeT>::type draco::ConvertSymbolToSignedInt(IntTypeT val)
```

AST · строки 108–120

```
110 Операция — static_assert(std::is_integral<IntTypeT>::value, "IntTypeT is not integral.");
111 Операция — typedef typename std::make_signed<IntTypeT>::type SignedType;
112 Объявляет — const bool is_positive = !static_cast<bool>(val & 1);
113 Обновляет val операцией >>= с 1
114 Если (is_positive)
115   Возвращает static_cast<SignedType>(val)
117 Объявляет — SignedType ret = static_cast<SignedType>(val);
118 Записывает в ret значение -ret - 1
119 Возвращает ret
```

<a id="sym-421671"></a>

## draco::BoundingBox::BoundingBox

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bounding_box.h, строка 29 · prototype

```
draco::BoundingBox::BoundingBox()
```

Комментарий исходника

```
Creates bounding box object with minimum and maximum points initialized to
the largest positive and the smallest negative values, respectively. The
resulting abstract bounding box effectively has no points and can be
updated by providing any point to Update() method.
```

<a id="sym-421672"></a>

## draco::BoundingBox::BoundingBox

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bounding_box.h, строка 33 · prototype

```
draco::BoundingBox::BoundingBox(const Vector3f & min_point,const Vector3f & max_point)
```

Комментарий исходника

```
Creates bounding box object with minimum and maximum points initialized to
|min_point| and |max_point|, respectively.
```

<a id="sym-421673"></a>

## draco::BoundingBox::GetMinPoint

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bounding_box.h, строка 36 · function

```
const Vector3f & draco::BoundingBox::GetMinPoint() const
```

Границы Ctags · строки 36–36

```
36 Возвращает min_point_
```

<a id="sym-421674"></a>

## draco::BoundingBox::GetMaxPoint

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bounding_box.h, строка 39 · function

```
const Vector3f & draco::BoundingBox::GetMaxPoint() const
```

Границы Ctags · строки 39–39

```
39 Возвращает max_point_
```

<a id="sym-421675"></a>

## draco::BoundingBox::IsValid

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bounding_box.h, строка 44 · prototype

```
const bool draco::BoundingBox::IsValid() const
```

Комментарий исходника

```
Checks if the bounding box object was created with the default constructor
then never updated. Internally, checks if the bounding box minimum and
maximum points hold the largest positive and smallest negative values.
```

<a id="sym-421676"></a>

## draco::BoundingBox::Update

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bounding_box.h, строка 47 · function

```
void draco::BoundingBox::Update(const Vector3f & new_point)
```

AST · строки 47–56

```
48 Цикл — for (int i = 0; i < 3; i++)
49   Если (new_point[i] < min_point_[i])
50     Записывает в min_point_[i] значение new_point[i]
52   Если (new_point[i] > max_point_[i])
53     Записывает в max_point_[i] значение new_point[i]
```

<a id="sym-421677"></a>

## draco::BoundingBox::Update

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bounding_box.h, строка 60 · function

```
void draco::BoundingBox::Update(const BoundingBox & other)
```

AST · строки 60–63

```
61 Вызывает Update(other.GetMinPoint())
62 Вызывает Update(other.GetMaxPoint())
```

<a id="sym-421678"></a>

## draco::BoundingBox::Size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bounding_box.h, строка 66 · function

```
Vector3f draco::BoundingBox::Size() const
```

AST · строки 66–66

```
66 Возвращает max_point_ - min_point_
```

<a id="sym-421679"></a>

## draco::BoundingBox::Center

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/bounding_box.h, строка 69 · function

```
Vector3f draco::BoundingBox::Center() const
```

AST · строки 69–69

```
69 Возвращает (min_point_ + max_point_) / 2
```

<a id="sym-421680"></a>

## draco::DracoTimer::DracoTimer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/cycle_timer.h, строка 36 · function

```
draco::DracoTimer::DracoTimer()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-421681"></a>

## draco::DracoTimer::~DracoTimer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/cycle_timer.h, строка 37 · function

```
draco::DracoTimer::~DracoTimer()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-421682"></a>

## draco::DracoTimer::Start

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/cycle_timer.h, строка 38 · prototype

```
void draco::DracoTimer::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-421683"></a>

## draco::DracoTimer::Stop

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/cycle_timer.h, строка 39 · prototype

```
void draco::DracoTimer::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-421684"></a>

## draco::DracoTimer::GetInMs

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/cycle_timer.h, строка 40 · prototype

```
int64_t draco::DracoTimer::GetInMs()
```

Реализация для этой записи пока не установлена.

<a id="sym-421685"></a>

## draco::DataBufferDescriptor::DataBufferDescriptor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 28 · function

```
draco::DataBufferDescriptor::DataBufferDescriptor()
```

AST · строки 28–28

```
28 Инициализирует — : buffer_id(0), buffer_update_count(0)
28 Пустое тело функции.
```

<a id="sym-421686"></a>

## draco::DataBuffer::DataBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 38 · prototype

```
draco::DataBuffer::DataBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-421687"></a>

## draco::DataBuffer::Update

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 39 · prototype

```
bool draco::DataBuffer::Update(const void * data,int64_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-421688"></a>

## draco::DataBuffer::Update

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 40 · prototype

```
bool draco::DataBuffer::Update(const void * data,int64_t size,int64_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-421689"></a>

## draco::DataBuffer::Resize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 43 · prototype

```
void draco::DataBuffer::Resize(int64_t new_size)
```

Комментарий исходника

```
Reallocate the buffer storage to a new size keeping the data unchanged.
```

<a id="sym-421690"></a>

## draco::DataBuffer::WriteDataToStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 44 · prototype

```
void draco::DataBuffer::WriteDataToStream(std::ostream & stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-421691"></a>

## draco::DataBuffer::Read

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 47 · function

```
void draco::DataBuffer::Read(int64_t byte_pos,void * out_data,size_t data_size) const
```

AST · строки 47–49

```
48 Вызывает memcpy(out_data, data() + byte_pos, data_size)
```

<a id="sym-421692"></a>

## draco::DataBuffer::Write

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 53 · function

```
void draco::DataBuffer::Write(int64_t byte_pos,const void * in_data,size_t data_size)
```

AST · строки 53–55

```
54 Вызывает memcpy(const_cast<uint8_t *>(data()) + byte_pos, in_data, data_size)
```

<a id="sym-421693"></a>

## draco::DataBuffer::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 58 · function

```
void draco::DataBuffer::Copy(int64_t dst_offset,const DataBuffer * src_buf,int64_t src_offset,int64_t size)
```

AST · строки 58–62

```
60 Вызывает memcpy(const_cast<uint8_t *>(data()) + dst_offset, src_buf->data() + src_offset, size)
```

<a id="sym-421694"></a>

## draco::DataBuffer::set_update_count

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 64 · function

```
void draco::DataBuffer::set_update_count(int64_t buffer_update_count)
```

Выполняет присваивание descriptor_.buffer_update_count из buffer_update_count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–66

```
65 Записывает в descriptor_.buffer_update_count значение buffer_update_count
```

<a id="sym-421695"></a>

## draco::DataBuffer::update_count

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 67 · function

```
int64_t draco::DataBuffer::update_count() const
```

AST · строки 67–67

```
67 Возвращает descriptor_.buffer_update_count
```

<a id="sym-421696"></a>

## draco::DataBuffer::data_size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 68 · function

```
size_t draco::DataBuffer::data_size() const
```

Возвращает результат data_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает data_.size()
```

<a id="sym-421697"></a>

## draco::DataBuffer::data

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 69 · function

```
const uint8_t * draco::DataBuffer::data() const
```

Возвращает результат data_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает data_.data()
```

<a id="sym-421698"></a>

## draco::DataBuffer::data

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 70 · function

```
uint8_t * draco::DataBuffer::data()
```

Возвращает результат data_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает data_.data()
```

<a id="sym-421699"></a>

## draco::DataBuffer::buffer_id

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 71 · function

```
int64_t draco::DataBuffer::buffer_id() const
```

AST · строки 71–71

```
71 Возвращает descriptor_.buffer_id
```

<a id="sym-421700"></a>

## draco::DataBuffer::set_buffer_id

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/data_buffer.h, строка 72 · function

```
void draco::DataBuffer::set_buffer_id(int64_t buffer_id)
```

Выполняет присваивание descriptor_.buffer_id из buffer_id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в descriptor_.buffer_id значение buffer_id
```

<a id="sym-421701"></a>

## draco::DecoderBuffer::DecoderBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 32 · prototype

```
draco::DecoderBuffer::DecoderBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-421702"></a>

## draco::DecoderBuffer::DecoderBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 33 · prototype

```
draco::DecoderBuffer::DecoderBuffer(const DecoderBuffer & buf)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421703"></a>

## draco::DecoderBuffer::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 35 · prototype

```
DecoderBuffer & draco::DecoderBuffer::operator =(const DecoderBuffer & buf)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-421704"></a>

## draco::DecoderBuffer::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 40 · prototype

```
void draco::DecoderBuffer::Init(const char * data,size_t data_size)
```

Комментарий исходника

```
Sets the buffer's internal data. Note that no copy of the input data is
made so the data owner needs to keep the data valid and unchanged for
runtime of the decoder.
```

<a id="sym-421705"></a>

## draco::DecoderBuffer::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 43 · prototype

```
void draco::DecoderBuffer::Init(const char * data,size_t data_size,uint16_t version)
```

Комментарий исходника

```
Sets the buffer's internal data. |version| is the Draco bitstream version.
```

<a id="sym-421706"></a>

## draco::DecoderBuffer::StartBitDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 49 · prototype

```
bool draco::DecoderBuffer::StartBitDecoding(bool decode_size,uint64_t * out_size)
```

Комментарий исходника

```
Starts decoding a bit sequence.
decode_size must be true if the size of the encoded bit data was included,
during encoding. The size is then returned to out_size.
Returns false on error.
```

<a id="sym-421707"></a>

## draco::DecoderBuffer::EndBitDecoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 53 · prototype

```
void draco::DecoderBuffer::EndBitDecoding()
```

Комментарий исходника

```
Ends the decoding of the bit sequence and return to the default
byte-aligned decoding.
```

<a id="sym-421708"></a>

## draco::DecoderBuffer::DecodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 57 · function

```
bool draco::DecoderBuffer::DecodeLeastSignificantBits32(uint32_t nbits,uint32_t * out_value)
```

AST · строки 57–62

```
58 Если (!bit_decoder_active())
59   Возвращает false
61 Возвращает bit_decoder_.GetBits(nbits, out_value)
```

<a id="sym-421709"></a>

## draco::DecoderBuffer::Decode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 68 · function

```
bool draco::DecoderBuffer::Decode(T * out_val)
```

AST · строки 68–74

```
69 Если (!Peek(out_val))
70   Возвращает false
72 Обновляет pos_ операцией += с sizeof(T)
73 Возвращает true
```

<a id="sym-421710"></a>

## draco::DecoderBuffer::Decode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 76 · function

```
bool draco::DecoderBuffer::Decode(void * out_data,size_t size_to_decode)
```

AST · строки 76–83

```
77 Если (data_size_ < static_cast<int64_t>(pos_ + size_to_decode))
78   Возвращает false
80 Вызывает memcpy(out_data, (data_ + pos_), size_to_decode)
81 Обновляет pos_ операцией += с size_to_decode
82 Возвращает true
```

<a id="sym-421711"></a>

## draco::DecoderBuffer::Peek

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 87 · function

```
bool draco::DecoderBuffer::Peek(T * out_val)
```

AST · строки 87–94

```
88 Объявляет — const size_t size_to_decode = sizeof(T);
89 Если (data_size_ < static_cast<int64_t>(pos_ + size_to_decode))
90   Возвращает false
92 Вызывает memcpy(out_val, (data_ + pos_), size_to_decode)
93 Возвращает true
```

<a id="sym-421712"></a>

## draco::DecoderBuffer::Peek

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 96 · function

```
bool draco::DecoderBuffer::Peek(void * out_data,size_t size_to_peek)
```

AST · строки 96–102

```
97 Если (data_size_ < static_cast<int64_t>(pos_ + size_to_peek))
98   Возвращает false
100 Вызывает memcpy(out_data, (data_ + pos_), size_to_peek)
101 Возвращает true
```

<a id="sym-421713"></a>

## draco::DecoderBuffer::Advance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 105 · function

```
void draco::DecoderBuffer::Advance(int64_t bytes)
```

AST · строки 105–105

```
105 Обновляет pos_ операцией += с bytes
```

<a id="sym-421714"></a>

## draco::DecoderBuffer::StartDecodingFrom

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 109 · function

```
void draco::DecoderBuffer::StartDecodingFrom(int64_t offset)
```

Выполняет присваивание pos_ из offset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в pos_ значение offset
```

<a id="sym-421715"></a>

## draco::DecoderBuffer::set_bitstream_version

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 111 · function

```
void draco::DecoderBuffer::set_bitstream_version(uint16_t version)
```

Выполняет присваивание bitstream_version_ из version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в bitstream_version_ значение version
```

<a id="sym-421716"></a>

## draco::DecoderBuffer::data_head

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 114 · function

```
const char * draco::DecoderBuffer::data_head() const
```

AST · строки 114–114

```
114 Возвращает data_ + pos_
```

<a id="sym-421717"></a>

## draco::DecoderBuffer::remaining_size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 115 · function

```
int64_t draco::DecoderBuffer::remaining_size() const
```

AST · строки 115–115

```
115 Возвращает data_size_ - pos_
```

<a id="sym-421718"></a>

## draco::DecoderBuffer::decoded_size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 116 · function

```
int64_t draco::DecoderBuffer::decoded_size() const
```

AST · строки 116–116

```
116 Возвращает pos_
```

<a id="sym-421719"></a>

## draco::DecoderBuffer::bit_decoder_active

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 117 · function

```
bool draco::DecoderBuffer::bit_decoder_active() const
```

AST · строки 117–117

```
117 Возвращает bit_mode_
```

<a id="sym-421720"></a>

## draco::DecoderBuffer::bitstream_version

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 120 · function

```
uint16_t draco::DecoderBuffer::bitstream_version() const
```

AST · строки 120–120

```
120 Возвращает bitstream_version_
```

<a id="sym-421721"></a>

## draco::DecoderBuffer::BitDecoder::BitDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 126 · prototype

```
draco::DecoderBuffer::BitDecoder::BitDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421722"></a>

## draco::DecoderBuffer::BitDecoder::~BitDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 127 · prototype

```
draco::DecoderBuffer::BitDecoder::~BitDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421723"></a>

## draco::DecoderBuffer::BitDecoder::reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 130 · function

```
void draco::DecoderBuffer::BitDecoder::reset(const void * b,size_t s)
```

AST · строки 130–134

```
131 Записывает в bit_offset_ значение 0
132 Записывает в bit_buffer_ значение static_cast<const uint8_t *>(b)
133 Записывает в bit_buffer_end_ значение bit_buffer_ + s
```

<a id="sym-421724"></a>

## draco::DecoderBuffer::BitDecoder::BitsDecoded

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 137 · function

```
uint64_t draco::DecoderBuffer::BitDecoder::BitsDecoded() const
```

AST · строки 137–139

```
138 Возвращает static_cast<uint64_t>(bit_offset_)
```

<a id="sym-421725"></a>

## draco::DecoderBuffer::BitDecoder::AvailBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 142 · function

```
uint64_t draco::DecoderBuffer::BitDecoder::AvailBits() const
```

AST · строки 142–144

```
143 Возвращает ((bit_buffer_end_ - bit_buffer_) * 8) - bit_offset_
```

<a id="sym-421726"></a>

## draco::DecoderBuffer::BitDecoder::EnsureBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 146 · function

```
uint32_t draco::DecoderBuffer::BitDecoder::EnsureBits(int k)
```

AST · строки 146–155

```
147 Вызывает DRACO_DCHECK_LE(k, 24)
148 Вызывает DRACO_DCHECK_LE(static_cast<uint64_t>(k), AvailBits())
150 Объявляет — uint32_t buf = 0;
151 Цикл — for (int i = 0; i < k; ++i)
152   Обновляет buf операцией |= с PeekBit(i) << i
154 Возвращает buf
```

<a id="sym-421727"></a>

## draco::DecoderBuffer::BitDecoder::ConsumeBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 157 · function

```
void draco::DecoderBuffer::BitDecoder::ConsumeBits(int k)
```

AST · строки 157–157

```
157 Обновляет bit_offset_ операцией += с k
```

<a id="sym-421728"></a>

## draco::DecoderBuffer::BitDecoder::GetBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 160 · function

```
bool draco::DecoderBuffer::BitDecoder::GetBits(uint32_t nbits,uint32_t * x)
```

AST · строки 160–170

```
161 Если (nbits > 32)
162   Возвращает false
164 Объявляет — uint32_t value = 0;
165 Цикл — for (uint32_t bit = 0; bit < nbits; ++bit)
166   Обновляет value операцией |= с GetBit() << bit
168 Записывает в *x значение value
169 Возвращает true
```

<a id="sym-421729"></a>

## draco::DecoderBuffer::BitDecoder::GetBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 175 · function

```
int draco::DecoderBuffer::BitDecoder::GetBit()
```

AST · строки 175–185

```
176 Объявляет — const size_t off = bit_offset_;
177 Объявляет — const size_t byte_offset = off >> 3;
178 Объявляет — const int bit_shift = static_cast<int>(off & 0x7);
179 Если (bit_buffer_ + byte_offset < bit_buffer_end_)
180   Объявляет — const int bit = (bit_buffer_[byte_offset] >> bit_shift) & 1;
181   Записывает в bit_offset_ значение off + 1
182   Возвращает bit
184 Возвращает 0
```

<a id="sym-421730"></a>

## draco::DecoderBuffer::BitDecoder::PeekBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/decoder_buffer.h, строка 187 · function

```
int draco::DecoderBuffer::BitDecoder::PeekBit(int offset)
```

AST · строки 187–196

```
188 Объявляет — const size_t off = bit_offset_ + offset;
189 Объявляет — const size_t byte_offset = off >> 3;
190 Объявляет — const int bit_shift = static_cast<int>(off & 0x7);
191 Если (bit_buffer_ + byte_offset < bit_buffer_end_)
192   Объявляет — const int bit = (bit_buffer_[byte_offset] >> bit_shift) & 1;
193   Возвращает bit
195 Возвращает 0
```

<a id="sym-421731"></a>

## draco::fastdiv

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/divide.h, строка 34 · function

```
unsigned draco::fastdiv(unsigned x,int y)
```

AST · строки 34–38

```
35 Объявляет — unsigned t = ((uint64_t)x * vp10_fastdiv_tab[y].mult) >> (sizeof(x) * CHAR_BIT);
37 Возвращает (t + x) >> vp10_fastdiv_tab[y].shift
```

<a id="sym-421732"></a>

## draco::IndexType::IndexType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 69 · function

```
draco::IndexType::IndexType()
```

AST · строки 69–69

```
69 Инициализирует — : value_(ValueTypeT())
69 Пустое тело функции.
```

<a id="sym-421733"></a>

## draco::IndexType::IndexType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 70 · function

```
draco::IndexType::IndexType(ValueTypeT value)
```

AST · строки 70–70

```
70 Инициализирует — : value_(value)
70 Пустое тело функции.
```

<a id="sym-421734"></a>

## draco::IndexType::value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 72 · function

```
ValueTypeT draco::IndexType::value() const
```

AST · строки 72–72

```
72 Возвращает value_
```

<a id="sym-421735"></a>

## draco::IndexType::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 74 · function

```
bool draco::IndexType::operator ==(const IndexType & i) const
```

Результат определяет оператор == для левого операнда value_ и правого операнда i.value_.

AST · строки 74–76

```
75 Возвращает value_ == i.value_
```

<a id="sym-421736"></a>

## draco::IndexType::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 77 · function

```
bool draco::IndexType::operator ==(const ValueTypeT & val) const
```

Результат определяет оператор == для левого операнда value_ и правого операнда val.

AST · строки 77–79

```
78 Возвращает value_ == val
```

<a id="sym-421737"></a>

## draco::IndexType::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 80 · function

```
bool draco::IndexType::operator !=(const IndexType & i) const
```

Результат определяет оператор != для левого операнда value_ и правого операнда i.value_.

AST · строки 80–82

```
81 Возвращает value_ != i.value_
```

<a id="sym-421738"></a>

## draco::IndexType::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 83 · function

```
bool draco::IndexType::operator !=(const ValueTypeT & val) const
```

Результат определяет оператор != для левого операнда value_ и правого операнда val.

AST · строки 83–85

```
84 Возвращает value_ != val
```

<a id="sym-421739"></a>

## draco::IndexType::operator <

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 86 · function

```
bool draco::IndexType::operator <(const IndexType & i) const
```

Результат определяет оператор < для левого операнда value_ и правого операнда i.value_.

AST · строки 86–88

```
87 Возвращает value_ < i.value_
```

<a id="sym-421740"></a>

## draco::IndexType::operator <

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 89 · function

```
bool draco::IndexType::operator <(const ValueTypeT & val) const
```

Результат определяет оператор < для левого операнда value_ и правого операнда val.

AST · строки 89–89

```
89 Возвращает value_ < val
```

<a id="sym-421741"></a>

## draco::IndexType::operator >

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 90 · function

```
bool draco::IndexType::operator >(const IndexType & i) const
```

Результат определяет оператор > для левого операнда value_ и правого операнда i.value_.

AST · строки 90–92

```
91 Возвращает value_ > i.value_
```

<a id="sym-421742"></a>

## draco::IndexType::operator >

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 93 · function

```
bool draco::IndexType::operator >(const ValueTypeT & val) const
```

Результат определяет оператор > для левого операнда value_ и правого операнда val.

AST · строки 93–93

```
93 Возвращает value_ > val
```

<a id="sym-421743"></a>

## draco::IndexType::operator >=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 94 · function

```
bool draco::IndexType::operator >=(const IndexType & i) const
```

Результат определяет оператор >= для левого операнда value_ и правого операнда i.value_.

AST · строки 94–96

```
95 Возвращает value_ >= i.value_
```

<a id="sym-421744"></a>

## draco::IndexType::operator >=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 97 · function

```
bool draco::IndexType::operator >=(const ValueTypeT & val) const
```

Результат определяет оператор >= для левого операнда value_ и правого операнда val.

AST · строки 97–99

```
98 Возвращает value_ >= val
```

<a id="sym-421745"></a>

## draco::IndexType::operator ++

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 101 · function

```
ThisIndexType & draco::IndexType::operator ++()
```

Границы Ctags · строки 101–104

```
102 Операция — ++value_
103 Возвращает *this
```

<a id="sym-421746"></a>

## draco::IndexType::operator ++

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 105 · function

```
ThisIndexType draco::IndexType::operator ++(int)
```

AST · строки 105–109

```
106 Объявляет — const ThisIndexType ret(value_);
107 Операция — ++value_
108 Возвращает ret
```

<a id="sym-421747"></a>

## draco::IndexType::operator --

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 111 · function

```
ThisIndexType & draco::IndexType::operator --()
```

Границы Ctags · строки 111–114

```
112 Операция — --value_
113 Возвращает *this
```

<a id="sym-421748"></a>

## draco::IndexType::operator --

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 115 · function

```
ThisIndexType draco::IndexType::operator --(int)
```

AST · строки 115–119

```
116 Объявляет — const ThisIndexType ret(value_);
117 Операция — --value_
118 Возвращает ret
```

<a id="sym-421749"></a>

## draco::IndexType::operator +

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 121 · function

```
ThisIndexType draco::IndexType::operator +(const IndexType & i) const
```

Возвращает результат ThisIndexType с аргументами value_ + i.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–123

```
122 Возвращает ThisIndexType(value_ + i.value_)
```

<a id="sym-421750"></a>

## draco::IndexType::operator +

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 124 · function

```
ThisIndexType draco::IndexType::operator +(const ValueTypeT & val) const
```

Возвращает результат ThisIndexType с аргументами value_ + val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает ThisIndexType(value_ + val)
```

<a id="sym-421751"></a>

## draco::IndexType::operator -

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 127 · function

```
ThisIndexType draco::IndexType::operator -(const IndexType & i) const
```

Возвращает результат ThisIndexType с аргументами value_ - i.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–129

```
128 Возвращает ThisIndexType(value_ - i.value_)
```

<a id="sym-421752"></a>

## draco::IndexType::operator -

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 130 · function

```
ThisIndexType draco::IndexType::operator -(const ValueTypeT & val) const
```

Возвращает результат ThisIndexType с аргументами value_ - val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–132

```
131 Возвращает ThisIndexType(value_ - val)
```

<a id="sym-421753"></a>

## draco::IndexType::operator +=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 134 · function

```
ThisIndexType & draco::IndexType::operator +=(const IndexType & i)
```

Границы Ctags · строки 134–137

```
135 Обновляет value_ операцией += с i.value_
136 Возвращает *this
```

<a id="sym-421754"></a>

## draco::IndexType::operator +=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 138 · function

```
ThisIndexType draco::IndexType::operator +=(const ValueTypeT & val)
```

AST · строки 138–141

```
139 Обновляет value_ операцией += с val
140 Возвращает *this
```

<a id="sym-421755"></a>

## draco::IndexType::operator -=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 142 · function

```
ThisIndexType & draco::IndexType::operator -=(const IndexType & i)
```

Границы Ctags · строки 142–145

```
143 Обновляет value_ операцией -= с i.value_
144 Возвращает *this
```

<a id="sym-421756"></a>

## draco::IndexType::operator -=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 146 · function

```
ThisIndexType draco::IndexType::operator -=(const ValueTypeT & val)
```

AST · строки 146–149

```
147 Обновляет value_ операцией -= с val
148 Возвращает *this
```

<a id="sym-421757"></a>

## draco::IndexType::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 150 · function

```
ThisIndexType & draco::IndexType::operator =(const ThisIndexType & i)
```

Границы Ctags · строки 150–153

```
151 Записывает в value_ значение i.value_
152 Возвращает *this
```

<a id="sym-421758"></a>

## draco::IndexType::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 154 · function

```
ThisIndexType & draco::IndexType::operator =(const ValueTypeT & val)
```

Границы Ctags · строки 154–157

```
155 Записывает в value_ значение val
156 Возвращает *this
```

<a id="sym-421759"></a>

## draco::operator <<

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 165 · function

```
std::ostream & draco::operator <<(std::ostream & os,IndexType<ValueTypeT,TagT> index)
```

Границы Ctags · строки 165–167

```
166 Возвращает os << index.value()
```

<a id="sym-421760"></a>

## std::hash::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type.h, строка 176 · function

```
size_t std::hash::operator ()(const draco::IndexType<ValueTypeT,TagT> & i) const
```

AST · строки 176–178

```
177 Возвращает static_cast<size_t>(i.value())
```

<a id="sym-421761"></a>

## draco::IndexTypeVector::IndexTypeVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 39 · function

```
draco::IndexTypeVector::IndexTypeVector()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-421762"></a>

## draco::IndexTypeVector::IndexTypeVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 40 · function

```
draco::IndexTypeVector::IndexTypeVector(size_t size)
```

AST · строки 40–40

```
40 Инициализирует — : vector_(size)
40 Пустое тело функции.
```

<a id="sym-421763"></a>

## draco::IndexTypeVector::IndexTypeVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 41 · function

```
draco::IndexTypeVector::IndexTypeVector(size_t size,const ValueTypeT & val)
```

AST · строки 41–41

```
41 Инициализирует — : vector_(size, val)
41 Пустое тело функции.
```

<a id="sym-421764"></a>

## draco::IndexTypeVector::begin

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 43 · function

```
iterator draco::IndexTypeVector::begin()
```

Возвращает результат vector_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает vector_.begin()
```

<a id="sym-421765"></a>

## draco::IndexTypeVector::begin

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 44 · function

```
const_iterator draco::IndexTypeVector::begin() const
```

Возвращает результат vector_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает vector_.begin()
```

<a id="sym-421766"></a>

## draco::IndexTypeVector::end

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 45 · function

```
iterator draco::IndexTypeVector::end()
```

Возвращает результат vector_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает vector_.end()
```

<a id="sym-421767"></a>

## draco::IndexTypeVector::end

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 46 · function

```
const_iterator draco::IndexTypeVector::end() const
```

Возвращает результат vector_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает vector_.end()
```

<a id="sym-421768"></a>

## draco::IndexTypeVector::clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 48 · function

```
void draco::IndexTypeVector::clear()
```

Передаёт управление vector_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает vector_.clear()
```

<a id="sym-421769"></a>

## draco::IndexTypeVector::reserve

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 49 · function

```
void draco::IndexTypeVector::reserve(size_t size)
```

Передаёт управление vector_.reserve с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает vector_.reserve(size)
```

<a id="sym-421770"></a>

## draco::IndexTypeVector::resize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 50 · function

```
void draco::IndexTypeVector::resize(size_t size)
```

Передаёт управление vector_.resize с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает vector_.resize(size)
```

<a id="sym-421771"></a>

## draco::IndexTypeVector::resize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 51 · function

```
void draco::IndexTypeVector::resize(size_t size,const ValueTypeT & val)
```

Передаёт управление vector_.resize с аргументами size, val. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает vector_.resize(size, val)
```

<a id="sym-421772"></a>

## draco::IndexTypeVector::assign

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 52 · function

```
void draco::IndexTypeVector::assign(size_t size,const ValueTypeT & val)
```

Передаёт управление vector_.assign с аргументами size, val. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает vector_.assign(size, val)
```

<a id="sym-421773"></a>

## draco::IndexTypeVector::erase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 53 · function

```
iterator draco::IndexTypeVector::erase(iterator position)
```

Возвращает результат vector_.erase с аргументами position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает vector_.erase(position)
```

<a id="sym-421774"></a>

## draco::IndexTypeVector::swap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 55 · function

```
void draco::IndexTypeVector::swap(IndexTypeVector<IndexTypeT,ValueTypeT> & arg)
```

Передаёт управление vector_.swap с аргументами arg.vector_. Сам вызов записан как отдельная инструкция.

AST · строки 55–57

```
56 Вызывает vector_.swap(arg.vector_)
```

<a id="sym-421775"></a>

## draco::IndexTypeVector::size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 59 · function

```
size_t draco::IndexTypeVector::size() const
```

Возвращает результат vector_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает vector_.size()
```

<a id="sym-421776"></a>

## draco::IndexTypeVector::empty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 60 · function

```
bool draco::IndexTypeVector::empty() const
```

Возвращает результат vector_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает vector_.empty()
```

<a id="sym-421777"></a>

## draco::IndexTypeVector::push_back

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 62 · function

```
void draco::IndexTypeVector::push_back(const ValueTypeT & val)
```

Передаёт управление vector_.push_back с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает vector_.push_back(val)
```

<a id="sym-421778"></a>

## draco::IndexTypeVector::push_back

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 63 · function

```
void draco::IndexTypeVector::push_back(ValueTypeT && val)
```

AST · строки 63–63

```
63 Вызывает vector_.push_back(std::move(val))
```

<a id="sym-421779"></a>

## draco::IndexTypeVector::emplace_back

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 66 · function

```
void draco::IndexTypeVector::emplace_back(Args &&...args)
```

AST · строки 66–68

```
67 Вызывает vector_.emplace_back(std::forward<Args>(args)...)
```

<a id="sym-421780"></a>

## draco::IndexTypeVector::operator []

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 70 · function

```
reference draco::IndexTypeVector::operator [](const IndexTypeT & index)
```

AST · строки 70–72

```
71 Возвращает vector_[index.value()]
```

<a id="sym-421781"></a>

## draco::IndexTypeVector::operator []

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 73 · function

```
const_reference draco::IndexTypeVector::operator [](const IndexTypeT & index) const
```

AST · строки 73–75

```
74 Возвращает vector_[index.value()]
```

<a id="sym-421782"></a>

## draco::IndexTypeVector::at

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 76 · function

```
reference draco::IndexTypeVector::at(const IndexTypeT & index)
```

AST · строки 76–78

```
77 Возвращает vector_[index.value()]
```

<a id="sym-421783"></a>

## draco::IndexTypeVector::at

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 79 · function

```
const_reference draco::IndexTypeVector::at(const IndexTypeT & index) const
```

AST · строки 79–81

```
80 Возвращает vector_[index.value()]
```

<a id="sym-421784"></a>

## draco::IndexTypeVector::data

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_index_type_vector.h, строка 82 · function

```
const ValueTypeT * draco::IndexTypeVector::data() const
```

Возвращает результат vector_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает vector_.data()
```

<a id="sym-421785"></a>

## draco::GetTestTempDir

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 34 · prototype

```
std::string draco::GetTestTempDir()
```

Комментарий исходника

```
Returns test temporary directory.
```

<a id="sym-421786"></a>

## draco::GetTestFileFullPath

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 38 · prototype

```
std::string draco::GetTestFileFullPath(const std::string & entry_name)
```

Комментарий исходника

```
Returns the full path to a given file system entry, such as test file or test
directory.
```

<a id="sym-421787"></a>

## draco::GetTestTempFileFullPath

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 42 · prototype

```
std::string draco::GetTestTempFileFullPath(const std::string & file_name)
```

Комментарий исходника

```
Returns the full path to a given temporary file (a location where tests store
generated files).
```

<a id="sym-421788"></a>

## draco::GenerateGoldenFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 46 · prototype

```
bool draco::GenerateGoldenFile(const std::string & golden_file_name,const void * data,int data_size)
```

Комментарий исходника

```
Generates a new golden file and saves it into the correct folder.
Returns false if the file couldn't be created.
```

<a id="sym-421789"></a>

## draco::CompareGoldenFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 52 · prototype

```
bool draco::CompareGoldenFile(const std::string & golden_file_name,const void * data,int data_size)
```

Комментарий исходника

```
Compare a golden file content with the input data.
Function will log the first byte position where the data differ.
Returns false if there are any differences.
```

<a id="sym-421790"></a>

## draco::ReadMeshFromTestFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 58 · function

```
std::unique_ptr<Mesh> draco::ReadMeshFromTestFile(const std::string & file_name)
```

AST · строки 58–62

```
60 Объявляет — const std::string path = GetTestFileFullPath(file_name);
61 Возвращает ReadMeshFromFile(path).value()
```

<a id="sym-421791"></a>

## draco::ReadMeshFromTestFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 63 · function

```
std::unique_ptr<Mesh> draco::ReadMeshFromTestFile(const std::string & file_name,bool use_metadata)
```

AST · строки 63–67

```
65 Объявляет — const std::string path = GetTestFileFullPath(file_name);
66 Возвращает ReadMeshFromFile(path, use_metadata).value()
```

<a id="sym-421792"></a>

## draco::ReadMeshFromTestFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 68 · function

```
std::unique_ptr<Mesh> draco::ReadMeshFromTestFile(const std::string & file_name,const Options & options)
```

AST · строки 68–72

```
70 Объявляет — const std::string path = GetTestFileFullPath(file_name);
71 Возвращает ReadMeshFromFile(path, options).value()
```

<a id="sym-421793"></a>

## draco::ReadPointCloudFromTestFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 74 · function

```
std::unique_ptr<PointCloud> draco::ReadPointCloudFromTestFile(const std::string & file_name)
```

AST · строки 74–78

```
76 Объявляет — const std::string path = GetTestFileFullPath(file_name);
77 Возвращает ReadPointCloudFromFile(path).value()
```

<a id="sym-421794"></a>

## draco::ReadSceneFromTestFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 81 · function

```
std::unique_ptr<Scene> draco::ReadSceneFromTestFile(const std::string & file_name)
```

AST · строки 81–85

```
83 Объявляет — const std::string path = GetTestFileFullPath(file_name);
84 Возвращает ReadSceneFromFile(path).value()
```

<a id="sym-421795"></a>

## draco::ReadGeometryFromTestFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 91 · prototype

```
std::unique_ptr<T> draco::ReadGeometryFromTestFile(const std::string & file_name)
```

Комментарий исходника

```
Loads geometry specified by a |file_name| that is going to be automatically
converted to the correct path available to the testing instance. Supported
geometry types are Mesh and Scene.
```

<a id="sym-421796"></a>

## draco::CaptureStream::CaptureStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 98 · function

```
draco::CaptureStream::CaptureStream(std::ostream & stream)
```

AST · строки 98–99

```
99 Инициализирует — : old_buffer_(stream.rdbuf(buffer_.rdbuf())), stream_(stream)
99 Пустое тело функции.
```

<a id="sym-421797"></a>

## draco::CaptureStream::~CaptureStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 101 · function

```
draco::CaptureStream::~CaptureStream()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает Reset()
```

<a id="sym-421798"></a>

## draco::CaptureStream::GetStringAndRelease

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 103 · function

```
std::string draco::CaptureStream::GetStringAndRelease()
```

AST · строки 103–106

```
104 Вызывает Reset()
105 Возвращает buffer_.str()
```

<a id="sym-421799"></a>

## draco::CaptureStream::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_test_utils.h, строка 108 · function

```
void draco::CaptureStream::Reset()
```

AST · строки 108–113

```
109 Если (old_buffer_)
110   Вызывает stream_.rdbuf(old_buffer_)
111   Записывает в old_buffer_ значение nullptr
```

<a id="sym-421800"></a>

## draco::DataTypeLength

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_types.h, строка 43 · prototype

```
int32_t draco::DataTypeLength(DataType dt)
```

Реализация для этой записи пока не установлена.

<a id="sym-421801"></a>

## draco::IsDataTypeIntegral

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/draco_types.h, строка 48 · prototype

```
bool draco::IsDataTypeIntegral(DataType dt)
```

Комментарий исходника

```
Equivalent to std::is_integral for draco::DataType. Returns true for all
signed and unsigned integer types (including DT_BOOL). Returns false
otherwise.
```

<a id="sym-421802"></a>

## draco::EncoderBuffer::EncoderBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 31 · prototype

```
draco::EncoderBuffer::EncoderBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-421803"></a>

## draco::EncoderBuffer::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 32 · prototype

```
void draco::EncoderBuffer::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-421804"></a>

## draco::EncoderBuffer::Resize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 33 · prototype

```
void draco::EncoderBuffer::Resize(int64_t nbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-421805"></a>

## draco::EncoderBuffer::StartBitEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 41 · prototype

```
bool draco::EncoderBuffer::StartBitEncoding(int64_t required_bits,bool encode_size)
```

Комментарий исходника

```
Start encoding a bit sequence. A maximum size of the sequence needs to
be known upfront.
If encode_size is true, the size of encoded bit sequence is stored before
the sequence. Decoder can then use this size to skip over the bit sequence
if needed.
Returns false on error.
```

<a id="sym-421806"></a>

## draco::EncoderBuffer::EndBitEncoding

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 45 · prototype

```
void draco::EncoderBuffer::EndBitEncoding()
```

Комментарий исходника

```
End the encoding of the bit sequence and return to the default byte-aligned
encoding.
```

<a id="sym-421807"></a>

## draco::EncoderBuffer::EncodeLeastSignificantBits32

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 49 · function

```
bool draco::EncoderBuffer::EncodeLeastSignificantBits32(int nbits,uint32_t value)
```

AST · строки 49–55

```
50 Если (!bit_encoder_active())
51   Возвращает false
53 Вызывает bit_encoder_->PutBits(value, nbits)
54 Возвращает true
```

<a id="sym-421808"></a>

## draco::EncoderBuffer::Encode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 60 · function

```
bool draco::EncoderBuffer::Encode(const T & data)
```

AST · строки 60–67

```
61 Если (bit_encoder_active())
62   Возвращает false
64 Объявляет — const uint8_t *src_data = reinterpret_cast<const uint8_t *>(&data);
65 Вызывает buffer_.insert(buffer_.end(), src_data, src_data + sizeof(T))
66 Возвращает true
```

<a id="sym-421809"></a>

## draco::EncoderBuffer::Encode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 68 · function

```
bool draco::EncoderBuffer::Encode(const void * data,size_t data_size)
```

AST · строки 68–75

```
69 Если (bit_encoder_active())
70   Возвращает false
72 Объявляет — const uint8_t *src_data = reinterpret_cast<const uint8_t *>(data);
73 Вызывает buffer_.insert(buffer_.end(), src_data, src_data + data_size)
74 Возвращает true
```

<a id="sym-421810"></a>

## draco::EncoderBuffer::bit_encoder_active

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 77 · function

```
bool draco::EncoderBuffer::bit_encoder_active() const
```

Результат определяет оператор > для левого операнда bit_encoder_reserved_bytes_ и правого операнда 0.

AST · строки 77–77

```
77 Возвращает bit_encoder_reserved_bytes_ > 0
```

<a id="sym-421811"></a>

## draco::EncoderBuffer::data

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 78 · function

```
const char * draco::EncoderBuffer::data() const
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает buffer_.data()
```

<a id="sym-421812"></a>

## draco::EncoderBuffer::size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 79 · function

```
size_t draco::EncoderBuffer::size() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает buffer_.size()
```

<a id="sym-421813"></a>

## draco::EncoderBuffer::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 80 · function

```
std::vector<char> * draco::EncoderBuffer::buffer()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 80–80

```
80 Возвращает &buffer_
```

<a id="sym-421814"></a>

## draco::EncoderBuffer::BitEncoder::BitEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 87 · function

```
draco::EncoderBuffer::BitEncoder::BitEncoder(char * data)
```

AST · строки 87–87

```
87 Инициализирует — : bit_buffer_(data), bit_offset_(0)
87 Пустое тело функции.
```

<a id="sym-421815"></a>

## draco::EncoderBuffer::BitEncoder::PutBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 90 · function

```
void draco::EncoderBuffer::BitEncoder::PutBits(uint32_t data,int32_t nbits)
```

AST · строки 90–96

```
91 Вызывает DRACO_DCHECK_GE(nbits, 0)
92 Вызывает DRACO_DCHECK_LE(nbits, 32)
93 Цикл — for (int32_t bit = 0; bit < nbits; ++bit)
94   Вызывает PutBit((data >> bit) & 1)
```

<a id="sym-421816"></a>

## draco::EncoderBuffer::BitEncoder::Bits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 99 · function

```
uint64_t draco::EncoderBuffer::BitEncoder::Bits() const
```

AST · строки 99–99

```
99 Возвращает static_cast<uint64_t>(bit_offset_)
```

<a id="sym-421817"></a>

## draco::EncoderBuffer::BitEncoder::Flush

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 104 · function

```
void draco::EncoderBuffer::BitEncoder::Flush(int)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-421818"></a>

## draco::EncoderBuffer::BitEncoder::BitsRequired

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 107 · function

```
uint32_t draco::EncoderBuffer::BitEncoder::BitsRequired(uint32_t x)
```

AST · строки 107–109

```
108 Возвращает static_cast<uint32_t>(MostSignificantBit(x))
```

<a id="sym-421819"></a>

## draco::EncoderBuffer::BitEncoder::PutBit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/encoder_buffer.h, строка 112 · function

```
void draco::EncoderBuffer::BitEncoder::PutBit(uint8_t value)
```

AST · строки 112–125

```
113 Объявляет — const int byte_size = 8;
114 Объявляет — const uint64_t off = static_cast<uint64_t>(bit_offset_);
115 Объявляет — const uint64_t byte_offset = off / byte_size;
116 Объявляет — const int bit_shift = off % byte_size;
122 Обновляет bit_buffer_[byte_offset] операцией &= с ~(1 << bit_shift)
123 Обновляет bit_buffer_[byte_offset] операцией |= с value << bit_shift
124 Операция — bit_offset_++
```

<a id="sym-421820"></a>

## draco::HashCombine

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/hash_utils.h, строка 26 · function

```
size_t draco::HashCombine(T1 a,T2 b)
```

AST · строки 26–30

```
27 Объявляет — const size_t hash1 = std::hash<T1>()(a);
28 Объявляет — const size_t hash2 = std::hash<T2>()(b);
29 Возвращает (hash1 << 2) ^ (hash2 << 1)
```

<a id="sym-421821"></a>

## draco::HashCombine

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/hash_utils.h, строка 33 · function

```
size_t draco::HashCombine(T a,size_t hash)
```

AST · строки 33–36

```
34 Объявляет — const size_t hasha = std::hash<T>()(a);
35 Возвращает (hash) ^ (hasha + 239)
```

<a id="sym-421822"></a>

## draco::HashCombine

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/hash_utils.h, строка 38 · function

```
uint64_t draco::HashCombine(uint64_t a,uint64_t b)
```

AST · строки 38–40

```
39 Возвращает (a + 1013) ^ (b + 107) << 1
```

<a id="sym-421823"></a>

## draco::FingerprintString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/hash_utils.h, строка 43 · prototype

```
uint64_t draco::FingerprintString(const char * s,size_t len)
```

Комментарий исходника

```
Will never return 1 or 0.
```

<a id="sym-421824"></a>

## draco::HashArray::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/hash_utils.h, строка 48 · function

```
size_t draco::HashArray::operator ()(const T & a) const
```

AST · строки 48–54

```
49 Объявляет — size_t hash = 79;
50 Цикл — for (unsigned int i = 0; i < std::tuple_size<T>::value; ++i)
51   Записывает в hash значение HashCombine(hash, ValueHash(a[i]))
53 Возвращает hash
```

<a id="sym-421825"></a>

## draco::HashArray::ValueHash

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/hash_utils.h, строка 57 · function

```
size_t draco::HashArray::ValueHash(const V & val) const
```

AST · строки 57–59

```
58 Возвращает std::hash<V>()(val)
```

<a id="sym-421826"></a>

## draco::IntSqrt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/math_utils.h, строка 31 · function

```
uint64_t draco::IntSqrt(uint64_t number)
```

AST · строки 31–55

```
32 Если (number == 0)
33   Возвращает 0
36 Объявляет — uint64_t act_number = number;
37 Объявляет — uint64_t square_root = 1;
38 Цикл с условием — while (act_number >= 2)
40   Обновляет square_root операцией *= с 2
41   Обновляет act_number операцией /= с 4
44 Тело цикла — do
47   Записывает в square_root значение (square_root + number / square_root) / 2
44 Условие продолжения — (square_root * square_root > number)
54 Возвращает square_root
```

<a id="sym-421827"></a>

## draco::AddAsUnsigned

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/math_utils.h, строка 63 · function

```
DataTypeT draco::AddAsUnsigned(DataTypeT a,DataTypeT b)
```

AST · строки 63–67

```
64 Операция — typedef typename std::make_unsigned<DataTypeT>::type DataTypeUT;
65 Возвращает static_cast<DataTypeT>(static_cast<DataTypeUT>(a) + static_cast<DataTypeUT>(b))
```

<a id="sym-421828"></a>

## draco::AddAsUnsigned

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/math_utils.h, строка 73 · function

```
DataTypeT draco::AddAsUnsigned(DataTypeT a,DataTypeT b)
```

AST · строки 73–75

```
74 Возвращает a + b
```

<a id="sym-421829"></a>

## draco::Options::Options

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 32 · prototype

```
draco::Options::Options()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421830"></a>

## draco::Options::~Options

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 33 · prototype

```
draco::Options::~Options()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421831"></a>

## draco::Options::MergeAndReplace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 37 · prototype

```
void draco::Options::MergeAndReplace(const Options & other_options)
```

Комментарий исходника

```
Merges |other_options| on top of the existing options of this instance
replacing all entries that are present in both options instances.
```

<a id="sym-421832"></a>

## draco::Options::SetInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 39 · prototype

```
void draco::Options::SetInt(const std::string & name,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-421833"></a>

## draco::Options::SetFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 40 · prototype

```
void draco::Options::SetFloat(const std::string & name,float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-421834"></a>

## draco::Options::SetBool

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 41 · prototype

```
void draco::Options::SetBool(const std::string & name,bool val)
```

Реализация для этой записи пока не установлена.

<a id="sym-421835"></a>

## draco::Options::SetString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 42 · prototype

```
void draco::Options::SetString(const std::string & name,const std::string & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-421836"></a>

## draco::Options::SetVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 44 · function

```
void draco::Options::SetVector(const std::string & name,const VectorT & vec)
```

Передаёт управление SetVector с аргументами name, &vec[0], VectorT::dimension. Сам вызов записан как отдельная инструкция.

AST · строки 44–46

```
45 Вызывает SetVector(name, &vec[0], VectorT::dimension)
```

<a id="sym-421837"></a>

## draco::Options::SetVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 48 · prototype

```
void draco::Options::SetVector(const std::string & name,const DataTypeT * vec,int num_dims)
```

[Разбор связанной реализации](symbols-0422.md#sym-421849)

<a id="sym-421838"></a>

## draco::Options::GetInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 52 · prototype

```
int draco::Options::GetInt(const std::string & name) const
```

Комментарий исходника

```
Getters will return a default value if the entry is not found. The default
value can be specified in the overloaded version of each function.
```

<a id="sym-421839"></a>

## draco::Options::GetInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 53 · prototype

```
int draco::Options::GetInt(const std::string & name,int default_val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421840"></a>

## draco::Options::GetFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 54 · prototype

```
float draco::Options::GetFloat(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421841"></a>

## draco::Options::GetFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 55 · prototype

```
float draco::Options::GetFloat(const std::string & name,float default_val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421842"></a>

## draco::Options::GetBool

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 56 · prototype

```
bool draco::Options::GetBool(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421843"></a>

## draco::Options::GetBool

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 57 · prototype

```
bool draco::Options::GetBool(const std::string & name,bool default_val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421844"></a>

## draco::Options::GetString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 58 · prototype

```
std::string draco::Options::GetString(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421845"></a>

## draco::Options::GetString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 59 · prototype

```
std::string draco::Options::GetString(const std::string & name,const std::string & default_val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-421846"></a>

## draco::Options::GetVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 62 · prototype

```
VectorT draco::Options::GetVector(const std::string & name,const VectorT & default_val) const
```

[Разбор связанной реализации](symbols-0422.md#sym-421850)

<a id="sym-421847"></a>

## draco::Options::GetVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 67 · prototype

```
bool draco::Options::GetVector(const std::string & name,int num_dims,DataTypeT * out_val) const
```

[Разбор связанной реализации](symbols-0422.md#sym-421851)

Комментарий исходника

```
Unlike other Get functions, this function returns false if the option does
not exist, otherwise it fills |out_val| with the vector values. If a
default value is needed, it can be set in |out_val|.
```

<a id="sym-421848"></a>

## draco::Options::IsOptionSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 70 · function

```
bool draco::Options::IsOptionSet(const std::string & name) const
```

AST · строки 70–72

```
71 Возвращает options_.count(name) > 0
```

<a id="sym-421849"></a>

## draco::Options::SetVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 81 · function

```
void draco::Options::SetVector(const std::string & name,const DataTypeT * vec,int num_dims)
```

AST · строки 81–98

```
83 Объявляет — std::string out;
84 Цикл — for (int i = 0; i < num_dims; ++i)
85   Если (i > 0)
86     Обновляет out операцией += с " "
91   Ветка препроцессора — #if defined(ANDROID) && !defined(_LIBCPP_VERSION)
92     Обновляет out операцией += с to_string(vec[i])
93     Ветка препроцессора — #else
94       Обновляет out операцией += с std::to_string(vec[i])
97 Записывает в options_[name] значение out
```

<a id="sym-421850"></a>

## draco::Options::GetVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 101 · function

```
VectorT draco::Options::GetVector(const std::string & name,const VectorT & default_val) const
```

AST · строки 101–106

```
103 Объявляет — VectorT ret = default_val;
104 Вызывает GetVector(name, VectorT::dimension, &ret[0])
105 Возвращает ret
```

<a id="sym-421851"></a>

## draco::Options::GetVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/options.h, строка 109 · function

```
bool draco::Options::GetVector(const std::string & name,int num_dims,DataTypeT * out_val) const
```

AST · строки 109–147

```
111 Объявляет — const auto it = options_.find(name);
112 Если (it == options_.end())
113   Возвращает false
115 Объявляет — const std::string value = it->second;
116 Если (value.length() == 0)
117   Возвращает true
119 Объявляет — const char *act_str = value.c_str();
120 Объявляет — char *next_str;
121 Цикл — for (int i = 0; i < num_dims; ++i)
122   Если (std::is_integral<DataTypeT>::value)
123     Ветка препроцессора — #ifdef ANDROID
124       Объявляет — const int val = strtol(act_str, &next_str, 10);
125       Ветка препроцессора — #else
126         Объявляет — const int val = static_cast<int>(std::strtol(act_str, &next_str, 10));
128     Если (act_str == next_str)
129       Возвращает true
131     Записывает в act_str значение next_str
132     Записывает в out_val[i] значение static_cast<DataTypeT>(val)
133   Иначе
134     Ветка препроцессора — #ifdef ANDROID
135       Объявляет — const float val = strtof(act_str, &next_str);
136       Ветка препроцессора — #else
137         Объявляет — const float val = std::strtof(act_str, &next_str);
139     Если (act_str == next_str)
140       Возвращает true
142     Записывает в act_str значение next_str
143     Записывает в out_val[i] значение static_cast<DataTypeT>(val)
146 Возвращает true
```

<a id="sym-421852"></a>

## draco::Quantizer::Quantizer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/quantization_utils.h, строка 44 · prototype

```
draco::Quantizer::Quantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-421853"></a>

## draco::Quantizer::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/quantization_utils.h, строка 45 · prototype

```
void draco::Quantizer::Init(float range,int32_t max_quantized_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-421854"></a>

## draco::Quantizer::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/quantization_utils.h, строка 46 · prototype

```
void draco::Quantizer::Init(float delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-421855"></a>

## draco::Quantizer::QuantizeFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/quantization_utils.h, строка 47 · function

```
int32_t draco::Quantizer::QuantizeFloat(float val) const
```

AST · строки 47–50

```
48 Обновляет val операцией *= с inverse_delta_
49 Возвращает static_cast<int32_t>(floor(val + 0.5f))
```

<a id="sym-421856"></a>

## draco::Quantizer::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/quantization_utils.h, строка 51 · function

```
int32_t draco::Quantizer::operator ()(float val) const
```

Возвращает результат QuantizeFloat с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает QuantizeFloat(val)
```

<a id="sym-421857"></a>

## draco::Dequantizer::Dequantizer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/quantization_utils.h, строка 61 · prototype

```
draco::Dequantizer::Dequantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-421858"></a>

## draco::Dequantizer::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/quantization_utils.h, строка 66 · prototype

```
bool draco::Dequantizer::Init(float range,int32_t max_quantized_value)
```

Комментарий исходника

```
Initializes the dequantizer. Both parameters must correspond to the values
provided to the initializer of the Quantizer class.
Returns false when the initialization fails.
```

<a id="sym-421859"></a>

## draco::Dequantizer::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/quantization_utils.h, строка 69 · prototype

```
bool draco::Dequantizer::Init(float delta)
```

Комментарий исходника

```
Initializes the dequantizer using the |delta| between two quantized values.
```

<a id="sym-421860"></a>

## draco::Dequantizer::DequantizeFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/quantization_utils.h, строка 71 · function

```
float draco::Dequantizer::DequantizeFloat(int32_t val) const
```

AST · строки 71–73

```
72 Возвращает static_cast<float>(val) * delta_
```

<a id="sym-421861"></a>

## draco::Dequantizer::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/quantization_utils.h, строка 74 · function

```
float draco::Dequantizer::operator ()(int32_t val) const
```

Возвращает результат DequantizeFloat с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает DequantizeFloat(val)
```

<a id="sym-421862"></a>

## draco::Status::Status

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 38 · function

```
draco::Status::Status()
```

AST · строки 38–38

```
38 Инициализирует — : code_(OK)
38 Пустое тело функции.
```

<a id="sym-421863"></a>

## draco::Status::Status

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 39 · prototype

```
draco::Status::Status(const Status & status)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421864"></a>

## draco::Status::Status

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 40 · prototype

```
draco::Status::Status(Status && status)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421865"></a>

## draco::Status::Status

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 41 · function

```
draco::Status::Status(Code code)
```

AST · строки 41–41

```
41 Инициализирует — : code_(code)
41 Пустое тело функции.
```

<a id="sym-421866"></a>

## draco::Status::Status

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 42 · function

```
draco::Status::Status(Code code,const std::string & error_msg)
```

AST · строки 42–43

```
43 Инициализирует — : code_(code), error_msg_(error_msg)
43 Пустое тело функции.
```

<a id="sym-421867"></a>

## draco::Status::code

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 45 · function

```
Code draco::Status::code() const
```

AST · строки 45–45

```
45 Возвращает code_
```

<a id="sym-421868"></a>

## draco::Status::error_msg_string

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 46 · function

```
const std::string & draco::Status::error_msg_string() const
```

Границы Ctags · строки 46–46

```
46 Возвращает error_msg_
```

<a id="sym-421869"></a>

## draco::Status::error_msg

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 47 · function

```
const char * draco::Status::error_msg() const
```

Возвращает результат error_msg_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает error_msg_.c_str()
```

<a id="sym-421870"></a>

## draco::Status::code_string

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 48 · prototype

```
std::string draco::Status::code_string() const
```

Реализация для этой записи пока не установлена.

<a id="sym-421871"></a>

## draco::Status::code_and_error_string

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 49 · prototype

```
std::string draco::Status::code_and_error_string() const
```

Реализация для этой записи пока не установлена.

<a id="sym-421872"></a>

## draco::Status::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 51 · function

```
bool draco::Status::operator ==(Code code) const
```

Результат определяет оператор == для левого операнда code и правого операнда code_.

AST · строки 51–51

```
51 Возвращает code == code_
```

<a id="sym-421873"></a>

## draco::Status::ok

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 52 · function

```
bool draco::Status::ok() const
```

Результат определяет оператор == для левого операнда code_ и правого операнда OK.

AST · строки 52–52

```
52 Возвращает code_ == OK
```

<a id="sym-421874"></a>

## draco::Status::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 54 · prototype

```
Status & draco::Status::operator =(const Status &)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-421875"></a>

## draco::operator <<

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 61 · function

```
std::ostream & draco::operator <<(std::ostream & os,const Status & status)
```

Границы Ctags · строки 61–64

```
62 Операция — os << status.error_msg_string()
63 Возвращает os
```

<a id="sym-421876"></a>

## draco::OkStatus

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 66 · function

```
Status draco::OkStatus()
```

Возвращает результат Status с аргументами Status::OK. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает Status(Status::OK)
```

<a id="sym-421877"></a>

## draco::ErrorStatus

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status.h, строка 67 · function

```
Status draco::ErrorStatus(const std::string & msg)
```

Возвращает результат Status с аргументами Status::DRACO_ERROR, msg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–69

```
68 Возвращает Status(Status::DRACO_ERROR, msg)
```

<a id="sym-421878"></a>

## draco::StatusOr::StatusOr

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 32 · function

```
draco::StatusOr::StatusOr()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-421879"></a>

## draco::StatusOr::StatusOr

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 35 · prototype

```
draco::StatusOr::StatusOr(const StatusOr &)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421880"></a>

## draco::StatusOr::StatusOr

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 36 · prototype

```
draco::StatusOr::StatusOr(StatusOr &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421881"></a>

## draco::StatusOr::StatusOr

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 37 · function

```
draco::StatusOr::StatusOr(const Status & status)
```

AST · строки 37–37

```
37 Инициализирует — : status_(status)
37 Пустое тело функции.
```

<a id="sym-421882"></a>

## draco::StatusOr::StatusOr

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 38 · function

```
draco::StatusOr::StatusOr(const T & value)
```

AST · строки 38–38

```
38 Инициализирует — : status_(OkStatus()), value_(value)
38 Пустое тело функции.
```

<a id="sym-421883"></a>

## draco::StatusOr::StatusOr

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 39 · function

```
draco::StatusOr::StatusOr(T && value)
```

AST · строки 39–39

```
39 Инициализирует — : status_(OkStatus()), value_(std::move(value))
39 Пустое тело функции.
```

<a id="sym-421884"></a>

## draco::StatusOr::StatusOr

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 40 · function

```
draco::StatusOr::StatusOr(const Status & status,const T & value)
```

AST · строки 40–41

```
41 Инициализирует — : status_(status), value_(value)
41 Пустое тело функции.
```

<a id="sym-421885"></a>

## draco::StatusOr::status

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 43 · function

```
const Status & draco::StatusOr::status() const
```

Границы Ctags · строки 43–43

```
43 Возвращает status_
```

<a id="sym-421886"></a>

## draco::StatusOr::value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 44 · function

```
const T & draco::StatusOr::value() const
```

Границы Ctags · строки 44–44

```
44 Возвращает value_
```

<a id="sym-421887"></a>

## draco::StatusOr::value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 45 · function

```
const T && draco::StatusOr::value() const
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–45

```
45 Возвращает std::move(value_)
```

<a id="sym-421888"></a>

## draco::StatusOr::value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 46 · function

```
T && draco::StatusOr::value()
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–46

```
46 Возвращает std::move(value_)
```

<a id="sym-421889"></a>

## draco::StatusOr::ValueOrDie

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 50 · function

```
const T & draco::StatusOr::ValueOrDie() const
```

Возвращает результат value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–50

```
50 Возвращает value()
```

<a id="sym-421890"></a>

## draco::StatusOr::ValueOrDie

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 51 · function

```
T && draco::StatusOr::ValueOrDie()
```

Границы Ctags · строки 51–51

```
51 Возвращает std::move(value())
```

<a id="sym-421891"></a>

## draco::StatusOr::ok

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/status_or.h, строка 53 · function

```
bool draco::StatusOr::ok() const
```

Возвращает результат status_.ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает status_.ok()
```

<a id="sym-421892"></a>

## draco::__anon2086a53b0111::DecodeVarintUnsigned

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/varint_decoding.h, строка 30 · function

```
bool draco::__anon2086a53b0111::DecodeVarintUnsigned(int depth,IntTypeT * out_val,DecoderBuffer * buffer)
```

AST · строки 30–55

```
31 Объявляет — constexpr IntTypeT max_depth = sizeof(IntTypeT) + 1 + (sizeof(IntTypeT) >> 3);
32 Если (depth > max_depth)
33   Возвращает false
38 Объявляет — uint8_t in;
39 Если (!buffer->Decode(&in))
40   Возвращает false
42 Если (in & (1 << 7))
44   Если (!DecodeVarintUnsigned<IntTypeT>(depth + 1, out_val, buffer))
45     Возвращает false
48   Обновляет *out_val операцией <<= с 7
49   Обновляет *out_val операцией |= с in & ((1 << 7) - 1)
50 Иначе
52   Записывает в *out_val значение in
54 Возвращает true
```

<a id="sym-421893"></a>

## draco::DecodeVarint

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/varint_decoding.h, строка 63 · function

```
bool draco::DecodeVarint(IntTypeT * out_val,DecoderBuffer * buffer)
```

AST · строки 63–77

```
64 Если (std::is_unsigned<IntTypeT>::value)
65   Если (!DecodeVarintUnsigned<IntTypeT>(1, out_val, buffer))
66     Возвращает false
68 Иначе
70   Объявляет — typename std::make_unsigned<IntTypeT>::type symbol;
71   Если (!DecodeVarintUnsigned(1, &symbol, buffer))
72     Возвращает false
74   Записывает в *out_val значение ConvertSymbolToSignedInt(symbol)
76 Возвращает true
```

<a id="sym-421894"></a>

## draco::EncodeVarint

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/varint_encoding.h, строка 28 · function

```
bool draco::EncodeVarint(IntTypeT val,EncoderBuffer * out_buffer)
```

AST · строки 28–57

```
29 Если (std::is_unsigned<IntTypeT>::value)
33   Объявляет — uint8_t out = 0;
34   Обновляет out операцией |= с val & ((1 << 7) - 1)
35   Если (val >= (1 << 7))
36     Обновляет out операцией |= с (1 << 7)
37     Если (!out_buffer->Encode(out))
38       Возвращает false
40     Если (!EncodeVarint<IntTypeT>(val >> 7, out_buffer))
41       Возвращает false
43     Возвращает true
45   Если (!out_buffer->Encode(out))
46     Возвращает false
48 Иначе
50   Объявляет — const typename std::make_unsigned<IntTypeT>::type symbol = ConvertSignedIntToSymbol(val);
52   Если (!EncodeVarint(symbol, out_buffer))
53     Возвращает false
56 Возвращает true
```

<a id="sym-421895"></a>

## draco::VectorD::VectorD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 40 · function

```
draco::VectorD::VectorD()
```

AST · строки 40–44

```
41 Цикл — for (int i = 0; i < dimension; ++i)
42   Записывает в (*this)[i] значение Scalar(0)
```

<a id="sym-421896"></a>

## draco::VectorD::VectorD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 52 · function

```
draco::VectorD::VectorD(const Scalar & c0,const Scalar & c1)
```

AST · строки 52–56

```
52 Инициализирует — : v_({{c0, c1}})
53 Вызывает DRACO_DCHECK_EQ(dimension, 2)
54 Записывает в v_[0] значение c0
55 Записывает в v_[1] значение c1
```

<a id="sym-421897"></a>

## draco::VectorD::VectorD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 58 · function

```
draco::VectorD::VectorD(const Scalar & c0,const Scalar & c1,const Scalar & c2)
```

AST · строки 58–61

```
59 Инициализирует — : v_({{c0, c1, c2}})
60 Вызывает DRACO_DCHECK_EQ(dimension, 3)
```

<a id="sym-421898"></a>

## draco::VectorD::VectorD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 63 · function

```
draco::VectorD::VectorD(const Scalar & c0,const Scalar & c1,const Scalar & c2,const Scalar & c3)
```

AST · строки 63–67

```
65 Инициализирует — : v_({{c0, c1, c2, c3}})
66 Вызывает DRACO_DCHECK_EQ(dimension, 4)
```

<a id="sym-421899"></a>

## draco::VectorD::VectorD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 69 · function

```
draco::VectorD::VectorD(const Scalar & c0,const Scalar & c1,const Scalar & c2,const Scalar & c3,const Scalar & c4)
```

AST · строки 69–73

```
71 Инициализирует — : v_({{c0, c1, c2, c3, c4}})
72 Вызывает DRACO_DCHECK_EQ(dimension, 5)
```

<a id="sym-421900"></a>

## draco::VectorD::VectorD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 75 · function

```
draco::VectorD::VectorD(const Scalar & c0,const Scalar & c1,const Scalar & c2,const Scalar & c3,const Scalar & c4,const Scalar & c5)
```

AST · строки 75–79

```
77 Инициализирует — : v_({{c0, c1, c2, c3, c4, c5}})
78 Вызывает DRACO_DCHECK_EQ(dimension, 6)
```

<a id="sym-421901"></a>

## draco::VectorD::VectorD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 81 · function

```
draco::VectorD::VectorD(const Scalar & c0,const Scalar & c1,const Scalar & c2,const Scalar & c3,const Scalar & c4,const Scalar & c5,const Scalar & c6)
```

AST · строки 81–86

```
84 Инициализирует — : v_({{c0, c1, c2, c3, c4, c5, c6}})
85 Вызывает DRACO_DCHECK_EQ(dimension, 7)
```

<a id="sym-421902"></a>

## draco::VectorD::VectorD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 88 · function

```
draco::VectorD::VectorD(const Self & o)
```

AST · строки 88–92

```
89 Цикл — for (int i = 0; i < dimension; ++i)
90   Записывает в (*this)[i] значение o[i]
```

<a id="sym-421903"></a>

## draco::VectorD::VectorD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 102 · function

```
draco::VectorD::VectorD(const VectorD<OtherScalarT,other_dimension_t> & src_vector)
```

AST · строки 102–110

```
103 Цикл — for (int i = 0; i < dimension; ++i)
104   Если (i < other_dimension_t)
105     Записывает в v_[i] значение Scalar(src_vector[i])
106   Иначе
107     Записывает в v_[i] значение Scalar(0)
```

<a id="sym-421904"></a>

## draco::VectorD::operator []

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 112 · function

```
Scalar & draco::VectorD::operator [](int i)
```

Возвращает результат индексирования v_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа v_.

Границы Ctags · строки 112–112

```
112 Возвращает v_[i]
```

<a id="sym-421905"></a>

## draco::VectorD::operator []

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 113 · function

```
const Scalar & draco::VectorD::operator [](int i) const
```

Возвращает результат индексирования v_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа v_.

Границы Ctags · строки 113–113

```
113 Возвращает v_[i]
```

<a id="sym-421906"></a>

## draco::VectorD::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 116 · function

```
Scalar & draco::VectorD::operator ()(int i)
```

Возвращает результат индексирования v_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа v_.

Границы Ctags · строки 116–116

```
116 Возвращает v_[i]
```

<a id="sym-421907"></a>

## draco::VectorD::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 117 · function

```
const Scalar & draco::VectorD::operator ()(int i) const
```

Возвращает результат индексирования v_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа v_.

Границы Ctags · строки 117–117

```
117 Возвращает v_[i]
```

<a id="sym-421908"></a>

## draco::VectorD::operator -

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 120 · function

```
Self draco::VectorD::operator -() const
```

AST · строки 120–126

```
121 Объявляет — Self ret;
122 Цикл — for (int i = 0; i < dimension; ++i)
123   Записывает в ret[i] значение -(*this)[i]
125 Возвращает ret
```

<a id="sym-421909"></a>

## draco::VectorD::operator +

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 129 · function

```
Self draco::VectorD::operator +(const Self & o) const
```

AST · строки 129–135

```
130 Объявляет — Self ret;
131 Цикл — for (int i = 0; i < dimension; ++i)
132   Записывает в ret[i] значение (*this)[i] + o[i]
134 Возвращает ret
```

<a id="sym-421910"></a>

## draco::VectorD::operator -

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 137 · function

```
Self draco::VectorD::operator -(const Self & o) const
```

AST · строки 137–143

```
138 Объявляет — Self ret;
139 Цикл — for (int i = 0; i < dimension; ++i)
140   Записывает в ret[i] значение (*this)[i] - o[i]
142 Возвращает ret
```

<a id="sym-421911"></a>

## draco::VectorD::operator *

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 145 · function

```
Self draco::VectorD::operator *(const Self & o) const
```

AST · строки 145–151

```
146 Объявляет — Self ret;
147 Цикл — for (int i = 0; i < dimension; ++i)
148   Записывает в ret[i] значение (*this)[i] * o[i]
150 Возвращает ret
```

<a id="sym-421912"></a>

## draco::VectorD::operator +=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 153 · function

```
Self & draco::VectorD::operator +=(const Self & o)
```

Границы Ctags · строки 153–158

```
154 Цикл — for (int i = 0; i < dimension; ++i)
155   Обновляет (*this)[i] операцией += с o[i]
157 Возвращает *this
```

<a id="sym-421913"></a>

## draco::VectorD::operator -=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 160 · function

```
Self & draco::VectorD::operator -=(const Self & o)
```

Границы Ctags · строки 160–165

```
161 Цикл — for (int i = 0; i < dimension; ++i)
162   Обновляет (*this)[i] операцией -= с o[i]
164 Возвращает *this
```

<a id="sym-421914"></a>

## draco::VectorD::operator *=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 167 · function

```
Self & draco::VectorD::operator *=(const Self & o)
```

Границы Ctags · строки 167–172

```
168 Цикл — for (int i = 0; i < dimension; ++i)
169   Обновляет (*this)[i] операцией *= с o[i]
171 Возвращает *this
```

<a id="sym-421915"></a>

## draco::VectorD::operator *

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 174 · function

```
Self draco::VectorD::operator *(const Scalar & o) const
```

AST · строки 174–180

```
175 Объявляет — Self ret;
176 Цикл — for (int i = 0; i < dimension; ++i)
177   Записывает в ret[i] значение (*this)[i] * o
179 Возвращает ret
```

<a id="sym-421916"></a>

## draco::VectorD::operator /

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 182 · function

```
Self draco::VectorD::operator /(const Scalar & o) const
```

AST · строки 182–188

```
183 Объявляет — Self ret;
184 Цикл — for (int i = 0; i < dimension; ++i)
185   Записывает в ret[i] значение (*this)[i] / o
187 Возвращает ret
```

<a id="sym-421917"></a>

## draco::VectorD::operator +

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 190 · function

```
Self draco::VectorD::operator +(const Scalar & o) const
```

AST · строки 190–196

```
191 Объявляет — Self ret;
192 Цикл — for (int i = 0; i < dimension; ++i)
193   Записывает в ret[i] значение (*this)[i] + o
195 Возвращает ret
```

<a id="sym-421918"></a>

## draco::VectorD::operator -

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 198 · function

```
Self draco::VectorD::operator -(const Scalar & o) const
```

AST · строки 198–204

```
199 Объявляет — Self ret;
200 Цикл — for (int i = 0; i < dimension; ++i)
201   Записывает в ret[i] значение (*this)[i] - o
203 Возвращает ret
```

<a id="sym-421919"></a>

## draco::VectorD::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 206 · function

```
bool draco::VectorD::operator ==(const Self & o) const
```

AST · строки 206–213

```
207 Цикл — for (int i = 0; i < dimension; ++i)
208   Если ((*this)[i] != o[i])
209     Возвращает false
212 Возвращает true
```

<a id="sym-421920"></a>

## draco::VectorD::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 215 · function

```
bool draco::VectorD::operator !=(const Self & x) const
```

AST · строки 215–215

```
215 Возвращает !((*this) == x)
```

<a id="sym-421921"></a>

## draco::VectorD::operator <

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 217 · function

```
bool draco::VectorD::operator <(const Self & x) const
```

AST · строки 217–231

```
218 Цикл — for (int i = 0; i < dimension - 1; ++i)
219   Если (v_[i] < x.v_[i])
220     Возвращает true
222   Если (v_[i] > x.v_[i])
223     Возвращает false
227 Если (v_[dimension - 1] < x.v_[dimension - 1])
228   Возвращает true
230 Возвращает false
```

<a id="sym-421922"></a>

## draco::VectorD::SquaredNorm

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 234 · function

```
Scalar draco::VectorD::SquaredNorm() const
```

Возвращает результат this->Dot с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает this->Dot(*this)
```

<a id="sym-421923"></a>

## draco::VectorD::AbsSum

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 237 · function

```
Scalar draco::VectorD::AbsSum() const
```

AST · строки 237–248

```
238 Объявляет — Scalar result(0);
239 Цикл — for (int i = 0; i < dimension; ++i)
240   Объявляет — Scalar next_value = std::abs(v_[i]);
241   Если (result > std::numeric_limits<Scalar>::max() - next_value)
243     Возвращает std::numeric_limits<Scalar>::max()
245   Обновляет result операцией += с next_value
247 Возвращает result
```

<a id="sym-421924"></a>

## draco::VectorD::Dot

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 250 · function

```
Scalar draco::VectorD::Dot(const Self & o) const
```

AST · строки 250–256

```
251 Объявляет — Scalar ret(0);
252 Цикл — for (int i = 0; i < dimension; ++i)
253   Обновляет ret операцией += с (*this)[i] * o[i]
255 Возвращает ret
```

<a id="sym-421925"></a>

## draco::VectorD::Normalize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 258 · function

```
void draco::VectorD::Normalize()
```

AST · строки 258–266

```
259 Объявляет — const Scalar magnitude = std::sqrt(this->SquaredNorm());
260 Если (magnitude == 0)
261   Завершает вызов без значения
263 Цикл — for (int i = 0; i < dimension; ++i)
264   Обновляет (*this)[i] операцией /= с magnitude
```

<a id="sym-421926"></a>

## draco::VectorD::GetNormalized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 268 · function

```
Self draco::VectorD::GetNormalized() const
```

AST · строки 268–272

```
269 Объявляет — Self ret(*this);
270 Вызывает ret.Normalize()
271 Возвращает ret
```

<a id="sym-421927"></a>

## draco::VectorD::MaxCoeff

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 274 · function

```
const Scalar & draco::VectorD::MaxCoeff() const
```

Границы Ctags · строки 274–276

```
275 Возвращает *std::max_element(v_.begin(), v_.end())
```

<a id="sym-421928"></a>

## draco::VectorD::MinCoeff

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 278 · function

```
const Scalar & draco::VectorD::MinCoeff() const
```

Границы Ctags · строки 278–280

```
279 Возвращает *std::min_element(v_.begin(), v_.end())
```

<a id="sym-421929"></a>

## draco::VectorD::data

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 282 · function

```
Scalar * draco::VectorD::data()
```

AST · строки 282–282

```
282 Возвращает &(v_[0])
```

<a id="sym-421930"></a>

## draco::VectorD::data

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 283 · function

```
const Scalar * draco::VectorD::data() const
```

AST · строки 283–283

```
283 Возвращает &(v_[0])
```

<a id="sym-421931"></a>

## draco::operator *

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 291 · function

```
VectorD<ScalarT,dimension_t> draco::operator *(const ScalarT & o,const VectorD<ScalarT,dimension_t> & v)
```

AST · строки 291–294

```
293 Возвращает v * o
```

<a id="sym-421932"></a>

## draco::SquaredDistance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 298 · function

```
ScalarT draco::SquaredDistance(const VectorD<ScalarT,dimension_t> & v1,const VectorD<ScalarT,dimension_t> & v2)
```

AST · строки 298–313

```
300 Объявляет — ScalarT difference;
301 Объявляет — ScalarT squared_distance = 0;
304 Цикл — for (int i = 0; i < dimension_t; ++i)
305   Если (v1[i] >= v2[i])
306     Записывает в difference значение v1[i] - v2[i]
307   Иначе
308     Записывает в difference значение v2[i] - v1[i]
310   Обновляет squared_distance операцией += с (difference * difference)
312 Возвращает squared_distance
```

<a id="sym-421933"></a>

## draco::CrossProduct

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 317 · function

```
VectorD<ScalarT,3> draco::CrossProduct(const VectorD<ScalarT,3> & u,const VectorD<ScalarT,3> & v)
```

AST · строки 317–327

```
320 Операция — static_assert(std::is_signed<ScalarT>::value, "ScalarT must be a signed type. ");
322 Объявляет — VectorD<ScalarT, 3> r;
323 Записывает в r[0] значение (u[1] * v[2]) - (u[2] * v[1])
324 Записывает в r[1] значение (u[2] * v[0]) - (u[0] * v[2])
325 Записывает в r[2] значение (u[0] * v[1]) - (u[1] * v[0])
326 Возвращает r
```

<a id="sym-421934"></a>

## draco::operator <<

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/core/vector_d.h, строка 330 · function

```
std::ostream & draco::operator <<(std::ostream & out,const draco::VectorD<ScalarT,dimension_t> & vec)
```

Границы Ctags · строки 330–337

```
332 Цикл — for (int i = 0; i < dimension_t - 1; ++i)
333   Операция — out << vec[i] << " "
335 Операция — out << vec[dimension_t - 1]
336 Возвращает out
```

<a id="sym-421935"></a>

## draco::FileReaderFactory::FileReaderFactory

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_factory.h, строка 16 · prototype

```
draco::FileReaderFactory::FileReaderFactory()
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-421936"></a>

## draco::FileReaderFactory::FileReaderFactory

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_factory.h, строка 17 · prototype

```
draco::FileReaderFactory::FileReaderFactory(const FileReaderFactory &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-421937"></a>

## draco::FileReaderFactory::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_factory.h, строка 18 · prototype

```
FileReaderFactory & draco::FileReaderFactory::operator =(const FileReaderFactory &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-421938"></a>

## draco::FileReaderFactory::~FileReaderFactory

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_factory.h, строка 19 · prototype

```
draco::FileReaderFactory::~FileReaderFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421939"></a>

## draco::FileReaderFactory::RegisterReader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_factory.h, строка 23 · prototype

```
bool draco::FileReaderFactory::RegisterReader(OpenFunction open_function)
```

Комментарий исходника

```
Registers the OpenFunction for a FileReaderInterface and returns true when
registration succeeds.
```

<a id="sym-421940"></a>

## draco::FileReaderFactory::OpenReader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_factory.h, строка 28 · prototype

```
std::unique_ptr<FileReaderInterface> draco::FileReaderFactory::OpenReader(const std::string & file_name)
```

Комментарий исходника

```
Passes |file_name| to each OpenFunction until one succeeds. Returns nullptr
when no reader is found for |file_name|. Otherwise a FileReaderInterface is
returned.
```

<a id="sym-421941"></a>

## draco::FileReaderInterface::FileReaderInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_interface.h, строка 12 · prototype

```
draco::FileReaderInterface::FileReaderInterface()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421942"></a>

## draco::FileReaderInterface::FileReaderInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_interface.h, строка 13 · prototype

```
draco::FileReaderInterface::FileReaderInterface(const FileReaderInterface &)
```

Явное объявление · строки 13–13

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-421943"></a>

## draco::FileReaderInterface::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_interface.h, строка 14 · prototype

```
FileReaderInterface & draco::FileReaderInterface::operator =(const FileReaderInterface &)
```

Явное объявление · строки 14–14

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-421944"></a>

## draco::FileReaderInterface::FileReaderInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_interface.h, строка 16 · prototype

```
draco::FileReaderInterface::FileReaderInterface(FileReaderInterface &&)
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421945"></a>

## draco::FileReaderInterface::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_interface.h, строка 17 · prototype

```
FileReaderInterface & draco::FileReaderInterface::operator =(FileReaderInterface &&)
```

Явное объявление · строки 17–17

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-421946"></a>

## draco::FileReaderInterface::~FileReaderInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_interface.h, строка 20 · prototype

```
draco::FileReaderInterface::~FileReaderInterface()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421947"></a>

## draco::FileReaderInterface::ReadFileToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_interface.h, строка 23 · prototype

```
bool draco::FileReaderInterface::ReadFileToBuffer(std::vector<char> * buffer)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421948"></a>

## draco::FileReaderInterface::ReadFileToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_interface.h, строка 24 · prototype

```
bool draco::FileReaderInterface::ReadFileToBuffer(std::vector<uint8_t> * buffer)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421949"></a>

## draco::FileReaderInterface::GetFileSize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_reader_interface.h, строка 27 · prototype

```
size_t draco::FileReaderInterface::GetFileSize()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421950"></a>

## draco::SplitPath

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 28 · prototype

```
void draco::SplitPath(const std::string & full_path,std::string * out_folder_path,std::string * out_file_name)
```

Комментарий исходника

```
Splits full path to a file into a folder path + file name.
|out_folder_path| will contain the path to the folder containing the file
excluding the final slash. If no folder is specified in the |full_path|, then
|out_folder_path| is set to "."
```

<a id="sym-421951"></a>

## draco::ReplaceFileExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 33 · prototype

```
std::string draco::ReplaceFileExtension(const std::string & in_file_name,const std::string & new_extension)
```

Комментарий исходника

```
Replaces file extension in |in_file_name| with |new_extension|.
If |in_file_name| does not have any extension, the extension is appended.
```

<a id="sym-421952"></a>

## draco::LowercaseFileExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 39 · prototype

```
std::string draco::LowercaseFileExtension(const std::string & filename)
```

Комментарий исходника

```
Returns the file extension in lowercase if present, else "". Extension is
defined as the string after the last '.' character. If the file starts with
'.' (e.g. Linux hidden files), the first delimiter is ignored.
```

<a id="sym-421953"></a>

## draco::LowercaseMimeTypeExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 43 · prototype

```
std::string draco::LowercaseMimeTypeExtension(const std::string & mime_type)
```

Комментарий исходника

```
Returns the mime type extension in lowercase if present, else "". Extension
is defined as the string after the last '/ character.
```

<a id="sym-421954"></a>

## draco::RemoveFileExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 46 · prototype

```
std::string draco::RemoveFileExtension(const std::string & filename)
```

Комментарий исходника

```
Returns the file name without extension.
```

<a id="sym-421955"></a>

## draco::GetFullPath

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 54 · prototype

```
std::string draco::GetFullPath(const std::string & input_file_relative_path,const std::string & sibling_file_full_path)
```

Комментарий исходника

```
Given a path of the input file |input_file_relative_path| relative to the
parent directory of |sibling_file_full_path|, this function returns full path
to the input file. If |sibling_file_full_path| has no directory, the relative
path itself |input_file_relative_path| is returned. A common use case is for
the |input_file_relative_path| to be just a file name. See usage examples in
the unit test.
```

<a id="sym-421956"></a>

## draco::ReadFileToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 60 · prototype

```
bool draco::ReadFileToBuffer(const std::string & file_name,std::vector<char> * buffer)
```

Комментарий исходника

```
Convenience methods. Uses draco::FileReaderFactory internally. Reads contents
of file referenced by |file_name| into |buffer| and returns true upon
success.
```

<a id="sym-421957"></a>

## draco::ReadFileToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 61 · prototype

```
bool draco::ReadFileToBuffer(const std::string & file_name,std::vector<uint8_t> * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421958"></a>

## draco::ReadFileToString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 67 · prototype

```
bool draco::ReadFileToString(const std::string & file_name,std::string * contents)
```

Комментарий исходника

```
Convenience method for reading a file into a std::string. Reads contents
of file referenced by |file_name| into |contents| and returns true upon
success.
```

<a id="sym-421959"></a>

## draco::WriteBufferToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 72 · prototype

```
bool draco::WriteBufferToFile(const char * buffer,size_t buffer_size,const std::string & file_name)
```

Комментарий исходника

```
Convenience method. Uses draco::FileWriterFactory internally. Writes contents
of |buffer| to file referred to by |file_name|. File is overwritten if it
exists. Returns true after successful write.
```

<a id="sym-421960"></a>

## draco::WriteBufferToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 74 · prototype

```
bool draco::WriteBufferToFile(const unsigned char * buffer,size_t buffer_size,const std::string & file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-421961"></a>

## draco::WriteBufferToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 76 · prototype

```
bool draco::WriteBufferToFile(const void * buffer,size_t buffer_size,const std::string & file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-421962"></a>

## draco::GetFileSize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_utils.h, строка 82 · prototype

```
size_t draco::GetFileSize(const std::string & file_name)
```

Комментарий исходника

```
Convenience method. Uses draco::FileReaderFactory internally. Returns size of
file referenced by |file_name|. Returns 0 when referenced file is empty or
does not exist.
```

<a id="sym-421963"></a>

## draco::FileWriterFactory::FileWriterFactory

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_factory.h, строка 16 · prototype

```
draco::FileWriterFactory::FileWriterFactory()
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-421964"></a>

## draco::FileWriterFactory::FileWriterFactory

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_factory.h, строка 17 · prototype

```
draco::FileWriterFactory::FileWriterFactory(const FileWriterFactory &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-421965"></a>

## draco::FileWriterFactory::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_factory.h, строка 18 · prototype

```
FileWriterFactory & draco::FileWriterFactory::operator =(const FileWriterFactory &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-421966"></a>

## draco::FileWriterFactory::~FileWriterFactory

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_factory.h, строка 19 · prototype

```
draco::FileWriterFactory::~FileWriterFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421967"></a>

## draco::FileWriterFactory::RegisterWriter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_factory.h, строка 23 · prototype

```
bool draco::FileWriterFactory::RegisterWriter(OpenFunction open_function)
```

Комментарий исходника

```
Registers the OpenFunction for a FileWriterInterface and returns true when
registration succeeds.
```

<a id="sym-421968"></a>

## draco::FileWriterFactory::OpenWriter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_factory.h, строка 28 · prototype

```
std::unique_ptr<FileWriterInterface> draco::FileWriterFactory::OpenWriter(const std::string & file_name)
```

Комментарий исходника

```
Passes |file_name| to each OpenFunction until one succeeds. Returns nullptr
when no writer is found for |file_name|. Otherwise a FileWriterInterface is
returned.
```

<a id="sym-421969"></a>

## draco::FileWriterInterface::FileWriterInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_interface.h, строка 10 · prototype

```
draco::FileWriterInterface::FileWriterInterface()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421970"></a>

## draco::FileWriterInterface::FileWriterInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_interface.h, строка 11 · prototype

```
draco::FileWriterInterface::FileWriterInterface(const FileWriterInterface &)
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-421971"></a>

## draco::FileWriterInterface::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_interface.h, строка 12 · prototype

```
FileWriterInterface & draco::FileWriterInterface::operator =(const FileWriterInterface &)
```

Явное объявление · строки 12–12

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-421972"></a>

## draco::FileWriterInterface::FileWriterInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_interface.h, строка 14 · prototype

```
draco::FileWriterInterface::FileWriterInterface(FileWriterInterface &&)
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421973"></a>

## draco::FileWriterInterface::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_interface.h, строка 15 · prototype

```
FileWriterInterface & draco::FileWriterInterface::operator =(FileWriterInterface &&)
```

Явное объявление · строки 15–15

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-421974"></a>

## draco::FileWriterInterface::~FileWriterInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_interface.h, строка 18 · prototype

```
draco::FileWriterInterface::~FileWriterInterface()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-421975"></a>

## draco::FileWriterInterface::Write

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_interface.h, строка 21 · prototype

```
bool draco::FileWriterInterface::Write(const char * buffer,size_t size)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-421976"></a>

## draco::SplitPathPrivate

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_utils.h, строка 26 · prototype

```
void draco::SplitPathPrivate(const std::string & full_path,std::string * out_folder_path,std::string * out_file_name)
```

Комментарий исходника

```
Splits full path to a file into a folder path + file name.
|out_folder_path| will contain the path to the folder containing the file
excluding the final slash. If no folder is specified in the |full_path|, then
|out_folder_path| is set to "."
```

<a id="sym-421977"></a>

## draco::DirectoryExists

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_utils.h, строка 30 · prototype

```
bool draco::DirectoryExists(const std::string & path)
```

Комментарий исходника

```
Checks is |path| exists and if it is a directory.
```

<a id="sym-421978"></a>

## draco::CheckAndCreatePathForFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/file_writer_utils.h, строка 34 · prototype

```
bool draco::CheckAndCreatePathForFile(const std::string & filename)
```

Комментарий исходника

```
Checks if the path for file is valid. If not this function will try and
create the path. Returns false on error.
```

<a id="sym-421979"></a>

## draco::GltfDecoder::GltfDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 43 · prototype

```
draco::GltfDecoder::GltfDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-421980"></a>

## draco::GltfDecoder::DecodeFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 48 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::GltfDecoder::DecodeFromFile(const std::string & file_name)
```

Комментарий исходника

```
Decodes a glTF file stored in the input |file_name| or |buffer| to a Mesh.
The second form returns a vector of files used as input to the mesh during
the decoding process. Returns nullptr when decode fails.
```

<a id="sym-421981"></a>

## draco::GltfDecoder::DecodeFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 49 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::GltfDecoder::DecodeFromFile(const std::string & file_name,std::vector<std::string> * mesh_files)
```

Реализация для этой записи пока не установлена.

<a id="sym-421982"></a>

## draco::GltfDecoder::DecodeFromBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 51 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::GltfDecoder::DecodeFromBuffer(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421983"></a>

## draco::GltfDecoder::DecodeFromFileToScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 56 · prototype

```
StatusOr<std::unique_ptr<Scene>> draco::GltfDecoder::DecodeFromFileToScene(const std::string & file_name)
```

Комментарий исходника

```
Decodes a glTF file stored in the input |file_name| or |buffer| to a Scene.
The second form returns a vector of files used as input to the scene during
the decoding process. Returns nullptr if the decode fails.
```

<a id="sym-421984"></a>

## draco::GltfDecoder::DecodeFromFileToScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 58 · prototype

```
StatusOr<std::unique_ptr<Scene>> draco::GltfDecoder::DecodeFromFileToScene(const std::string & file_name,std::vector<std::string> * scene_files)
```

Реализация для этой записи пока не установлена.

<a id="sym-421985"></a>

## draco::GltfDecoder::DecodeFromBufferToScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 60 · prototype

```
StatusOr<std::unique_ptr<Scene>> draco::GltfDecoder::DecodeFromBufferToScene(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-421986"></a>

## draco::GltfDecoder::SetSceneGraphMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 70 · function

```
void draco::GltfDecoder::SetSceneGraphMode(GltfSceneGraphMode mode)
```

Выполняет присваивание gltf_scene_graph_mode_ из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–72

```
71 Записывает в gltf_scene_graph_mode_ значение mode
```

<a id="sym-421987"></a>

## draco::GltfDecoder::LoadFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 77 · prototype

```
Status draco::GltfDecoder::LoadFile(const std::string & file_name,std::vector<std::string> * input_files)
```

Комментарий исходника

```
Loads |file_name| into |gltf_model_|. Fills |input_files| with paths to all
input files when non-null.
```

<a id="sym-421988"></a>

## draco::GltfDecoder::LoadBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 81 · prototype

```
Status draco::GltfDecoder::LoadBuffer(const DecoderBuffer & buffer)
```

Комментарий исходника

```
Loads |gltf_model_| from |buffer| in GLB format.
```

<a id="sym-421989"></a>

## draco::GltfDecoder::BuildMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 84 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::GltfDecoder::BuildMesh()
```

Комментарий исходника

```
Builds mesh from |gltf_model_|.
```

<a id="sym-421990"></a>

## draco::GltfDecoder::CheckUnsupportedFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 89 · prototype

```
Status draco::GltfDecoder::CheckUnsupportedFeatures()
```

Комментарий исходника

```
Checks |gltf_model_| for unsupported features. If |gltf_model_| contains
unsupported features then the function will return with a status code of
UNSUPPORTED_FEATURE.
```

<a id="sym-421991"></a>

## draco::GltfDecoder::DecodeNode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 93 · prototype

```
Status draco::GltfDecoder::DecodeNode(int node_index,const Eigen::Matrix4d & parent_matrix)
```

Комментарий исходника

```
Decodes a glTF Node as well as any child Nodes. If |node| contains a mesh
it will process all of the mesh's primitives.
```

<a id="sym-421992"></a>

## draco::GltfDecoder::DecodePrimitiveAttributeCount

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 98 · prototype

```
StatusOr<int> draco::GltfDecoder::DecodePrimitiveAttributeCount(const tinygltf::Primitive & primitive) const
```

Комментарий исходника

```
Decodes the number of entries in the first attribute of a given glTF
|primitive|. Note that all attributes have the same entry count according
to glTF 2.0 spec.
```

<a id="sym-421993"></a>

## draco::GltfDecoder::DecodePrimitiveIndicesCount

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 104 · prototype

```
StatusOr<int> draco::GltfDecoder::DecodePrimitiveIndicesCount(const tinygltf::Primitive & primitive) const
```

Комментарий исходника

```
Decodes the number of indices in a given glTF |primitive|. If primitive's
indices property is not defined, the index count is implied from the entry
count of a primitive attribute.
```

<a id="sym-421994"></a>

## draco::GltfDecoder::DecodePrimitiveIndices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 110 · prototype

```
StatusOr<std::vector<uint32_t>> draco::GltfDecoder::DecodePrimitiveIndices(const tinygltf::Primitive & primitive) const
```

Комментарий исходника

```
Decodes indices property of a given glTF |primitive|. If primitive's
indices property is not defined, the indices are generated based on entry
count of a primitive attribute.
```

<a id="sym-421995"></a>

## draco::GltfDecoder::DecodePrimitive

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 116 · prototype

```
Status draco::GltfDecoder::DecodePrimitive(const tinygltf::Primitive & primitive,const Eigen::Matrix4d & transform_matrix)
```

Комментарий исходника

```
Decodes a glTF Primitive. All of the |primitive|'s attributes will be
merged into the draco::Mesh output if they are of the same type that
already has been decoded.
```

<a id="sym-421996"></a>

## draco::GltfDecoder::NodeGatherAttributeAndMaterialStats

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 121 · prototype

```
Status draco::GltfDecoder::NodeGatherAttributeAndMaterialStats(const tinygltf::Node & node)
```

Комментарий исходника

```
Sums the number of elements per attribute for |node|'s mesh and any of
|node|'s children. Fills out the material index map.
```

<a id="sym-421997"></a>

## draco::GltfDecoder::GatherAttributeAndMaterialStats

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 125 · prototype

```
Status draco::GltfDecoder::GatherAttributeAndMaterialStats()
```

Комментарий исходника

```
Sums the number of elements per attribute for all of the meshes and
primitives.
```

<a id="sym-421998"></a>

## draco::GltfDecoder::SumAttributeStats

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 128 · prototype

```
void draco::GltfDecoder::SumAttributeStats(const std::string & attribute_name,int count)
```

Комментарий исходника

```
Sums the attribute counts into total_attribute_counts_.
```

<a id="sym-421999"></a>

## draco::GltfDecoder::CheckTypes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 132 · prototype

```
Status draco::GltfDecoder::CheckTypes(const std::string & attribute_name,int component_type,int type,bool normalized)
```

Комментарий исходника

```
Checks that all the same glTF attribute types in different meshes and
primitives contain the same characteristics.
```

<a id="sym-422000"></a>

## draco::GltfDecoder::AccumulatePrimitiveStats

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 136 · prototype

```
Status draco::GltfDecoder::AccumulatePrimitiveStats(const tinygltf::Primitive & primitive)
```

Комментарий исходника

```
Accumulates the number of elements per attribute for |primitive|.
```

