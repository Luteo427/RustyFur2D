# Записи 314001–315000

[По модулям](README.md) · [Предыдущий том](symbols-0314.md) · [Следующий том](symbols-0316.md)

<a id="sym-314001"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 41 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FBox & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает Value.ToString()
```

<a id="sym-314002"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 42 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FVector2f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает Value.ToString()
```

<a id="sym-314003"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 43 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FIntVector & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает Value.ToString()
```

<a id="sym-314004"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 44 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FIntVector2 & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает Value.ToString()
```

<a id="sym-314005"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 45 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FIntVector4 & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Value.ToString()
```

<a id="sym-314006"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 46 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FSoftObjectPath & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает Value.ToString()
```

<a id="sym-314007"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 49 · function

```
FString PVE::AttributeToString::AttributeValueToString(const TArray<T> & Array)
```

AST · строки 49–64

```
51 Объявляет — FString Out;
53 Цикл — for (int32 Idx = 0; Idx < Array.Num(); ++Idx)
55   Обновляет Out операцией += с AttributeValueToString(Array[Idx])
57   Если (Idx != Array.Num() - 1)
59     Обновляет Out операцией += с "; "
63 Возвращает Out
```

<a id="sym-314008"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 67 · function

```
FString PVE::AttributeToString::AttributeValueToString(const TSet<T> & Value)
```

AST · строки 67–70

```
69 Возвращает AttributeValueToString(Value.Array())
```

<a id="sym-314009"></a>

## PVE::AttributeToString::AttributeToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 73 · function

```
TArray<FString> PVE::AttributeToString::AttributeToString(const FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InGroupName)
```

AST · строки 73–96

```
75 Объявляет — const TManagedArray<T>& AttributesArray = InCollection.GetAttribute<T>(InAttributeName, InGroupName);
77 Объявляет — TArray<FString> OutStringArray;
78 Вызывает OutStringArray.Reserve(AttributesArray.Num())
80 Цикл — for (int32 i = 0; i < AttributesArray.Num(); ++i)
82   Объявляет — FString ValueAsString = AttributeValueToString(AttributesArray[i]);
85   Объявляет — constexpr int32 MaxStringLength = 1000;
86   Если (ValueAsString.Len() > MaxStringLength)
88     Вызывает ValueAsString.LeftInline(MaxStringLength)
89     Обновляет ValueAsString операцией += с "..."
92   Вызывает OutStringArray.Add(ValueAsString)
95 Возвращает OutStringArray
```

<a id="sym-314010"></a>

## PVE::AttributeToString::ConvertAttributeToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 98 · function

```
TArray<FString> PVE::AttributeToString::ConvertAttributeToString(const FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InGroupName)
```

AST · строки 98–192

```
100 Объявляет — const FManagedArrayCollection::EArrayType ArrayType = InCollection.GetAttributeType(InAttributeName, InGroupName);
102 Объявляет — TArray<FString> AttributeAsString;
104 Выбор ветви — switch (ArrayType)
106   Ветка FManagedArrayCollection::EArrayType::FFloatType
107     Записывает в AttributeAsString значение AttributeToString<float>(InCollection, InAttributeName, InGroupName)
108     Выходит из ближайшего цикла или switch — break;
109   Ветка FManagedArrayCollection::EArrayType::FDoubleType
110     Записывает в AttributeAsString значение AttributeToString<double>(InCollection, InAttributeName, InGroupName)
111     Выходит из ближайшего цикла или switch — break;
112   Ветка FManagedArrayCollection::EArrayType::FUInt8Type
113     Записывает в AttributeAsString значение AttributeToString<uint8>(InCollection, InAttributeName, InGroupName)
114     Выходит из ближайшего цикла или switch — break;
115   Ветка FManagedArrayCollection::EArrayType::FInt32Type
116     Записывает в AttributeAsString значение AttributeToString<int32>(InCollection, InAttributeName, InGroupName)
117     Выходит из ближайшего цикла или switch — break;
118   Ветка FManagedArrayCollection::EArrayType::FBoolType
119     Записывает в AttributeAsString значение AttributeToString<bool>(InCollection, InAttributeName, InGroupName)
120     Выходит из ближайшего цикла или switch — break;
121   Ветка FManagedArrayCollection::EArrayType::FStringType
122     Записывает в AttributeAsString значение AttributeToString<FString>(InCollection, InAttributeName, InGroupName)
123     Выходит из ближайшего цикла или switch — break;
124   Ветка FManagedArrayCollection::EArrayType::FNameType
125     Записывает в AttributeAsString значение AttributeToString<FName>(InCollection, InAttributeName, InGroupName)
126     Выходит из ближайшего цикла или switch — break;
127   Ветка FManagedArrayCollection::EArrayType::FSoftObjectPathType
128     Записывает в AttributeAsString значение AttributeToString<FSoftObjectPath>(InCollection, InAttributeName, InGroupName)
129     Выходит из ближайшего цикла или switch — break;
130   Ветка FManagedArrayCollection::EArrayType::FLinearColorType
131     Записывает в AttributeAsString значение AttributeToString<FLinearColor>(InCollection, InAttributeName, InGroupName)
132     Выходит из ближайшего цикла или switch — break;
133   Ветка FManagedArrayCollection::EArrayType::FVectorType
134     Записывает в AttributeAsString значение AttributeToString<FVector3f>(InCollection, InAttributeName, InGroupName)
135     Выходит из ближайшего цикла или switch — break;
136   Ветка FManagedArrayCollection::EArrayType::FVector2DType
137     Записывает в AttributeAsString значение AttributeToString<FVector2f>(InCollection, InAttributeName, InGroupName)
138     Выходит из ближайшего цикла или switch — break;
139   Ветка FManagedArrayCollection::EArrayType::FVector3dType
140     Записывает в AttributeAsString значение AttributeToString<FVector3d>(InCollection, InAttributeName, InGroupName)
141     Выходит из ближайшего цикла или switch — break;
142   Ветка FManagedArrayCollection::EArrayType::FVector4fType
143     Записывает в AttributeAsString значение AttributeToString<FVector4f>(InCollection, InAttributeName, InGroupName)
144     Выходит из ближайшего цикла или switch — break;
145   Ветка FManagedArrayCollection::EArrayType::FIntVectorType
146     Записывает в AttributeAsString значение AttributeToString<FIntVector>(InCollection, InAttributeName, InGroupName)
147     Выходит из ближайшего цикла или switch — break;
148   Ветка FManagedArrayCollection::EArrayType::FIntVector2Type
149     Записывает в AttributeAsString значение AttributeToString<FIntVector2>(InCollection, InAttributeName, InGroupName)
150     Выходит из ближайшего цикла или switch — break;
151   Ветка FManagedArrayCollection::EArrayType::FFVectorArrayType
152     Записывает в AttributeAsString значение AttributeToString<TArray<FVector3f>>(InCollection, InAttributeName, InGroupName)
153     Выходит из ближайшего цикла или switch — break;
154   Ветка FManagedArrayCollection::EArrayType::FIntVector3ArrayType
155     Записывает в AttributeAsString значение AttributeToString<TArray<FIntVector3>>(InCollection, InAttributeName, InGroupName)
156     Выходит из ближайшего цикла или switch — break;
157   Ветка FManagedArrayCollection::EArrayType::FIntVector2ArrayType
158     Записывает в AttributeAsString значение AttributeToString<TArray<FIntVector2>>(InCollection, InAttributeName, InGroupName)
159     Выходит из ближайшего цикла или switch — break;
160   Ветка FManagedArrayCollection::EArrayType::FVector4fArrayType
161     Записывает в AttributeAsString значение AttributeToString<TArray<FVector4f>>(InCollection, InAttributeName, InGroupName)
162     Выходит из ближайшего цикла или switch — break;
163   Ветка FManagedArrayCollection::EArrayType::FTransformType
164     Записывает в AttributeAsString значение AttributeToString<FTransform>(InCollection, InAttributeName, InGroupName)
165     Выходит из ближайшего цикла или switch — break;
166   Ветка FManagedArrayCollection::EArrayType::FVector2DArrayType
167     Записывает в AttributeAsString значение AttributeToString<TArray<FVector2f>>(InCollection, InAttributeName, InGroupName)
168     Выходит из ближайшего цикла или switch — break;
169   Ветка FManagedArrayCollection::EArrayType::FIntArrayType
170     Записывает в AttributeAsString значение AttributeToString<TSet<int32>>(InCollection, InAttributeName, InGroupName)
171     Выходит из ближайшего цикла или switch — break;
172   Ветка FManagedArrayCollection::EArrayType::FInt32ArrayType
173     Записывает в AttributeAsString значение AttributeToString<TArray<int32>>(InCollection, InAttributeName, InGroupName)
174     Выходит из ближайшего цикла или switch — break;
175   Ветка FManagedArrayCollection::EArrayType::FFloatArrayType
176     Записывает в AttributeAsString значение AttributeToString<TArray<float>>(InCollection, InAttributeName, InGroupName)
177     Выходит из ближайшего цикла или switch — break;
178   Ветка FManagedArrayCollection::EArrayType::FBoxType
179     Записывает в AttributeAsString значение AttributeToString<FBox>(InCollection, InAttributeName, InGroupName)
180     Выходит из ближайшего цикла или switch — break;
181   Ветка FManagedArrayCollection::EArrayType::FTransform3fType
182     Записывает в AttributeAsString значение AttributeToString<FTransform3f>(InCollection, InAttributeName, InGroupName)
183     Выходит из ближайшего цикла или switch — break;
184   Ветка FManagedArrayCollection::EArrayType::FIntVector4Type
185     Записывает в AttributeAsString значение AttributeToString<FIntVector4>(InCollection, InAttributeName, InGroupName)
186     Выходит из ближайшего цикла или switch — break;
187   Ветка default
188     Выходит из ближайшего цикла или switch — break;
191 Возвращает AttributeAsString
```

<a id="sym-314011"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 197 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const float & Value)
```

AST · строки 197–197

```
197 Возвращает Value
```

<a id="sym-314012"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 198 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const double & Value)
```

AST · строки 198–198

```
198 Возвращает Value
```

<a id="sym-314013"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 199 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const uint8 & Value)
```

Возвращает результат double с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает double(Value)
```

<a id="sym-314014"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 200 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const int32 & Value)
```

Возвращает результат double с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает double(Value)
```

<a id="sym-314015"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 201 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const bool & Value)
```

Выбирает возвращаемое выражение по условию Value. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 201–201

```
201 Возвращает Value ? 1 : 0
```

<a id="sym-314016"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 202 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const FString & Value)
```

AST · строки 202–202

```
202 Возвращает FCString::IsNumeric(*Value) ? FCString::Atof(*Value) : 0
```

<a id="sym-314017"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 203 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const FName & Value)
```

AST · строки 203–203

```
203 Возвращает AttributeValueToScalar(Value.ToString())
```

<a id="sym-314018"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 204 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const FVector2f & Value)
```

Возвращает результат Value.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает Value.Size()
```

<a id="sym-314019"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 205 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const FVector3f & Value)
```

Возвращает результат Value.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает Value.Size()
```

<a id="sym-314020"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 206 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const FVector3d & Value)
```

Возвращает результат Value.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает Value.Size()
```

<a id="sym-314021"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 207 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const FVector4f & Value)
```

Возвращает результат Value.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает Value.Size()
```

<a id="sym-314022"></a>

## PVE::AttributeToScalar::AttributeValueToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 208 · function

```
double PVE::AttributeToScalar::AttributeValueToScalar(const FIntVector & Value)
```

Возвращает результат Value.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает Value.Size()
```

<a id="sym-314023"></a>

## PVE::AttributeToScalar::AttributeToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 211 · function

```
TArray<double> PVE::AttributeToScalar::AttributeToScalar(const FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InGroupName)
```

AST · строки 211–225

```
213 Объявляет — const TManagedArray<T>& AttributesArray = InCollection.GetAttribute<T>(InAttributeName, InGroupName);
215 Объявляет — TArray<double> OutScalarArray;
216 Вызывает OutScalarArray.Reserve(AttributesArray.Num())
218 Цикл — for (int32 i = 0; i < AttributesArray.Num(); ++i)
220   Объявляет — const double ValueAsScalar = AttributeValueToScalar(AttributesArray[i]);
221   Вызывает OutScalarArray.Add(ValueAsScalar)
224 Возвращает OutScalarArray
```

<a id="sym-314024"></a>

## PVE::AttributeToScalar::ConvertAttributeToScalar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 227 · function

```
TArray<double> PVE::AttributeToScalar::ConvertAttributeToScalar(const FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InGroupName)
```

AST · строки 227–276

```
229 Объявляет — const FManagedArrayCollection::EArrayType ArrayType = InCollection.GetAttributeType(InAttributeName, InGroupName);
231 Объявляет — TArray<double> AttributeAsScalar;
233 Выбор ветви — switch (ArrayType)
235   Ветка FManagedArrayCollection::EArrayType::FFloatType
236     Записывает в AttributeAsScalar значение AttributeToScalar<float>(InCollection, InAttributeName, InGroupName)
237     Выходит из ближайшего цикла или switch — break;
238   Ветка FManagedArrayCollection::EArrayType::FDoubleType
239     Записывает в AttributeAsScalar значение AttributeToScalar<double>(InCollection, InAttributeName, InGroupName)
240     Выходит из ближайшего цикла или switch — break;
241   Ветка FManagedArrayCollection::EArrayType::FUInt8Type
242     Записывает в AttributeAsScalar значение AttributeToScalar<uint8>(InCollection, InAttributeName, InGroupName)
243     Выходит из ближайшего цикла или switch — break;
244   Ветка FManagedArrayCollection::EArrayType::FInt32Type
245     Записывает в AttributeAsScalar значение AttributeToScalar<int32>(InCollection, InAttributeName, InGroupName)
246     Выходит из ближайшего цикла или switch — break;
247   Ветка FManagedArrayCollection::EArrayType::FBoolType
248     Записывает в AttributeAsScalar значение AttributeToScalar<bool>(InCollection, InAttributeName, InGroupName)
249     Выходит из ближайшего цикла или switch — break;
250   Ветка FManagedArrayCollection::EArrayType::FStringType
251     Записывает в AttributeAsScalar значение AttributeToScalar<FString>(InCollection, InAttributeName, InGroupName)
252     Выходит из ближайшего цикла или switch — break;
253   Ветка FManagedArrayCollection::EArrayType::FNameType
254     Записывает в AttributeAsScalar значение AttributeToScalar<FName>(InCollection, InAttributeName, InGroupName)
255     Выходит из ближайшего цикла или switch — break;
256   Ветка FManagedArrayCollection::EArrayType::FVector2DType
257     Записывает в AttributeAsScalar значение AttributeToScalar<FVector2f>(InCollection, InAttributeName, InGroupName)
258     Выходит из ближайшего цикла или switch — break;
259   Ветка FManagedArrayCollection::EArrayType::FVectorType
260     Записывает в AttributeAsScalar значение AttributeToScalar<FVector3f>(InCollection, InAttributeName, InGroupName)
261     Выходит из ближайшего цикла или switch — break;
262   Ветка FManagedArrayCollection::EArrayType::FVector3dType
263     Записывает в AttributeAsScalar значение AttributeToScalar<FVector3d>(InCollection, InAttributeName, InGroupName)
264     Выходит из ближайшего цикла или switch — break;
265   Ветка FManagedArrayCollection::EArrayType::FVector4fType
266     Записывает в AttributeAsScalar значение AttributeToScalar<FVector4f>(InCollection, InAttributeName, InGroupName)
267     Выходит из ближайшего цикла или switch — break;
268   Ветка FManagedArrayCollection::EArrayType::FIntVectorType
269     Записывает в AttributeAsScalar значение AttributeToScalar<FIntVector>(InCollection, InAttributeName, InGroupName)
270     Выходит из ближайшего цикла или switch — break;
271   Ветка default
272     Выходит из ближайшего цикла или switch — break;
275 Возвращает AttributeAsScalar
```

<a id="sym-314025"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 283 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const float & Value)
```

AST · строки 283–283

```
283 Возвращает { FVector(Value) }
```

<a id="sym-314026"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 284 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const double & Value)
```

AST · строки 284–284

```
284 Возвращает { FVector(Value) }
```

<a id="sym-314027"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 285 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const uint8 & Value)
```

AST · строки 285–285

```
285 Возвращает { FVector(Value) }
```

<a id="sym-314028"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 286 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const int32 & Value)
```

AST · строки 286–286

```
286 Возвращает { FVector(Value) }
```

<a id="sym-314029"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 287 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FString & Value)
```

AST · строки 287–287

```
287 Объявляет — FVector OutVec(EForceInit::ForceInitToZero);
287 Вызывает OutVec.InitFromString(Value)
287 Возвращает { OutVec }
```

<a id="sym-314030"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 288 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FName & Value)
```

AST · строки 288–288

```
288 Возвращает AttributeValueToVector3(Value.ToString())
```

<a id="sym-314031"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 289 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FLinearColor & Value)
```

AST · строки 289–289

```
289 Возвращает { FVector(Value.R, Value.G, Value.B) }
```

<a id="sym-314032"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 290 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FVector3f & Value)
```

AST · строки 290–290

```
290 Возвращает { FVector(Value) }
```

<a id="sym-314033"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 291 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FVector3d & Value)
```

AST · строки 291–291

```
291 Возвращает { Value }
```

<a id="sym-314034"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 292 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FVector4f & Value)
```

AST · строки 292–292

```
292 Возвращает { FVector(Value.X, Value.Y, Value.Z) }
```

<a id="sym-314035"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 293 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FVector4d & Value)
```

AST · строки 293–293

```
293 Возвращает { FVector(Value.X, Value.Y, Value.Z) }
```

<a id="sym-314036"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 294 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const bool & Value)
```

AST · строки 294–294

```
294 Возвращает { FVector(double(Value)) }
```

<a id="sym-314037"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 295 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FTransform3f & Value)
```

AST · строки 295–295

```
295 Возвращает { FVector(Value.GetLocation()) }
```

<a id="sym-314038"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 296 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FTransform & Value)
```

AST · строки 296–296

```
296 Возвращает { Value.GetLocation() }
```

<a id="sym-314039"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 297 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FVector2f & Value)
```

AST · строки 297–297

```
297 Возвращает { FVector(Value.X, Value.Y, 0) }
```

<a id="sym-314040"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 298 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FIntVector & Value)
```

AST · строки 298–298

```
298 Возвращает { FVector(Value.X, Value.Y, Value.Z) }
```

<a id="sym-314041"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 299 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FIntVector2 & Value)
```

AST · строки 299–299

```
299 Возвращает { FVector(Value.X, Value.Y, 0) }
```

<a id="sym-314042"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 300 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const FIntVector4 & Value)
```

AST · строки 300–300

```
300 Возвращает { FVector(Value.X, Value.Y, Value.Z) }
```

<a id="sym-314043"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 303 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const TArray<T> & Array)
```

AST · строки 303–314

```
305 Объявляет — FVectorValue Out;
306 Вызывает Out.Reserve(Array.Num())
308 Цикл — for (int32 Idx = 0; Idx < Array.Num(); ++Idx)
310   Вызывает Out.Append(AttributeValueToVector3(Array[Idx]))
313 Возвращает Out
```

<a id="sym-314044"></a>

## PVE::AttributeToVector3::AttributeValueToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 317 · function

```
FVectorValue PVE::AttributeToVector3::AttributeValueToVector3(const TSet<T> & Value)
```

AST · строки 317–320

```
319 Возвращает AttributeValueToVector3(Value.Array())
```

<a id="sym-314045"></a>

## PVE::AttributeToVector3::AttributeToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 323 · function

```
TArray<FVectorValue> PVE::AttributeToVector3::AttributeToVector3(const FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InGroupName)
```

AST · строки 323–337

```
325 Объявляет — const TManagedArray<T>& AttributesArray = InCollection.GetAttribute<T>(InAttributeName, InGroupName);
327 Объявляет — TArray<FVectorValue> OutVectorArray;
328 Вызывает OutVectorArray.Reserve(AttributesArray.Num())
330 Цикл — for (int32 i = 0; i < AttributesArray.Num(); ++i)
332   Объявляет — FVectorValue ValueAsString = AttributeValueToVector3(AttributesArray[i]);
333   Вызывает OutVectorArray.Add(MoveTemp(ValueAsString))
336 Возвращает OutVectorArray
```

<a id="sym-314046"></a>

## PVE::AttributeToVector3::ConvertAttributeToVector3

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 339 · function

```
TArray<FVectorValue> PVE::AttributeToVector3::ConvertAttributeToVector3(const FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InGroupName)
```

AST · строки 339–427

```
341 Объявляет — const FManagedArrayCollection::EArrayType ArrayType = InCollection.GetAttributeType(InAttributeName, InGroupName);
343 Объявляет — TArray<FVectorValue> AttributeAsVector;
345 Выбор ветви — switch (ArrayType)
347   Ветка FManagedArrayCollection::EArrayType::FFloatType
348     Записывает в AttributeAsVector значение AttributeToVector3<float>(InCollection, InAttributeName, InGroupName)
349     Выходит из ближайшего цикла или switch — break;
350   Ветка FManagedArrayCollection::EArrayType::FDoubleType
351     Записывает в AttributeAsVector значение AttributeToVector3<double>(InCollection, InAttributeName, InGroupName)
352     Выходит из ближайшего цикла или switch — break;
353   Ветка FManagedArrayCollection::EArrayType::FUInt8Type
354     Записывает в AttributeAsVector значение AttributeToVector3<uint8>(InCollection, InAttributeName, InGroupName)
355     Выходит из ближайшего цикла или switch — break;
356   Ветка FManagedArrayCollection::EArrayType::FInt32Type
357     Записывает в AttributeAsVector значение AttributeToVector3<int32>(InCollection, InAttributeName, InGroupName)
358     Выходит из ближайшего цикла или switch — break;
359   Ветка FManagedArrayCollection::EArrayType::FBoolType
360     Записывает в AttributeAsVector значение AttributeToVector3<bool>(InCollection, InAttributeName, InGroupName)
361     Выходит из ближайшего цикла или switch — break;
362   Ветка FManagedArrayCollection::EArrayType::FStringType
363     Записывает в AttributeAsVector значение AttributeToVector3<FString>(InCollection, InAttributeName, InGroupName)
364     Выходит из ближайшего цикла или switch — break;
365   Ветка FManagedArrayCollection::EArrayType::FNameType
366     Записывает в AttributeAsVector значение AttributeToVector3<FName>(InCollection, InAttributeName, InGroupName)
367     Выходит из ближайшего цикла или switch — break;
368   Ветка FManagedArrayCollection::EArrayType::FLinearColorType
369     Записывает в AttributeAsVector значение AttributeToVector3<FLinearColor>(InCollection, InAttributeName, InGroupName)
370     Выходит из ближайшего цикла или switch — break;
371   Ветка FManagedArrayCollection::EArrayType::FVectorType
372     Записывает в AttributeAsVector значение AttributeToVector3<FVector3f>(InCollection, InAttributeName, InGroupName)
373     Выходит из ближайшего цикла или switch — break;
374   Ветка FManagedArrayCollection::EArrayType::FVector2DType
375     Записывает в AttributeAsVector значение AttributeToVector3<FVector2f>(InCollection, InAttributeName, InGroupName)
376     Выходит из ближайшего цикла или switch — break;
377   Ветка FManagedArrayCollection::EArrayType::FVector3dType
378     Записывает в AttributeAsVector значение AttributeToVector3<FVector3d>(InCollection, InAttributeName, InGroupName)
379     Выходит из ближайшего цикла или switch — break;
380   Ветка FManagedArrayCollection::EArrayType::FVector4fType
381     Записывает в AttributeAsVector значение AttributeToVector3<FVector4f>(InCollection, InAttributeName, InGroupName)
382     Выходит из ближайшего цикла или switch — break;
383   Ветка FManagedArrayCollection::EArrayType::FIntVectorType
384     Записывает в AttributeAsVector значение AttributeToVector3<FIntVector>(InCollection, InAttributeName, InGroupName)
385     Выходит из ближайшего цикла или switch — break;
386   Ветка FManagedArrayCollection::EArrayType::FIntVector2Type
387     Записывает в AttributeAsVector значение AttributeToVector3<FIntVector2>(InCollection, InAttributeName, InGroupName)
388     Выходит из ближайшего цикла или switch — break;
389   Ветка FManagedArrayCollection::EArrayType::FFVectorArrayType
390     Записывает в AttributeAsVector значение AttributeToVector3<TArray<FVector3f>>(InCollection, InAttributeName, InGroupName)
391     Выходит из ближайшего цикла или switch — break;
392   Ветка FManagedArrayCollection::EArrayType::FIntVector3ArrayType
393     Записывает в AttributeAsVector значение AttributeToVector3<TArray<FIntVector3>>(InCollection, InAttributeName, InGroupName)
394     Выходит из ближайшего цикла или switch — break;
395   Ветка FManagedArrayCollection::EArrayType::FIntVector2ArrayType
396     Записывает в AttributeAsVector значение AttributeToVector3<TArray<FIntVector2>>(InCollection, InAttributeName, InGroupName)
397     Выходит из ближайшего цикла или switch — break;
398   Ветка FManagedArrayCollection::EArrayType::FVector4fArrayType
399     Записывает в AttributeAsVector значение AttributeToVector3<TArray<FVector4f>>(InCollection, InAttributeName, InGroupName)
400     Выходит из ближайшего цикла или switch — break;
401   Ветка FManagedArrayCollection::EArrayType::FTransformType
402     Записывает в AttributeAsVector значение AttributeToVector3<FTransform>(InCollection, InAttributeName, InGroupName)
403     Выходит из ближайшего цикла или switch — break;
404   Ветка FManagedArrayCollection::EArrayType::FVector2DArrayType
405     Записывает в AttributeAsVector значение AttributeToVector3<TArray<FVector2f>>(InCollection, InAttributeName, InGroupName)
406     Выходит из ближайшего цикла или switch — break;
407   Ветка FManagedArrayCollection::EArrayType::FIntArrayType
408     Записывает в AttributeAsVector значение AttributeToVector3<TSet<int32>>(InCollection, InAttributeName, InGroupName)
409     Выходит из ближайшего цикла или switch — break;
410   Ветка FManagedArrayCollection::EArrayType::FInt32ArrayType
411     Записывает в AttributeAsVector значение AttributeToVector3<TArray<int32>>(InCollection, InAttributeName, InGroupName)
412     Выходит из ближайшего цикла или switch — break;
413   Ветка FManagedArrayCollection::EArrayType::FFloatArrayType
414     Записывает в AttributeAsVector значение AttributeToVector3<TArray<float>>(InCollection, InAttributeName, InGroupName)
415     Выходит из ближайшего цикла или switch — break;
416   Ветка FManagedArrayCollection::EArrayType::FTransform3fType
417     Записывает в AttributeAsVector значение AttributeToVector3<FTransform3f>(InCollection, InAttributeName, InGroupName)
418     Выходит из ближайшего цикла или switch — break;
419   Ветка FManagedArrayCollection::EArrayType::FIntVector4Type
420     Записывает в AttributeAsVector значение AttributeToVector3<FIntVector4>(InCollection, InAttributeName, InGroupName)
421     Выходит из ближайшего цикла или switch — break;
422   Ветка default
423     Выходит из ближайшего цикла или switch — break;
426 Возвращает AttributeAsVector
```

<a id="sym-314047"></a>

## FPVDebugVisualizationBase::Draw

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 430 · function

```
void FPVDebugVisualizationBase::Draw(FVisualizerDrawContext & InContext)
```

AST · строки 430–434

```
432 Вызывает DrawPivotPoints(InContext)
433 Вызывает DrawAttributes(InContext)
```

<a id="sym-314048"></a>

## FPVDebugVisualizationBase::DrawPivotPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 436 · function

```
void FPVDebugVisualizationBase::DrawPivotPoints(const FVisualizerDrawContext & InContext)
```

AST · строки 436–450

```
438 Объявляет — const auto& Settings = InContext.VisualizationSettings;
440 Если (Settings.bShowAnchorPoints)
442   Объявляет — const TArray<FVector3f> Positions = GetPivotPositions(InContext.Collection);
444   Цикл — for (int32 i = 0; i < Positions.Num(); i++)
446     Объявляет — const FVector Pos(Positions[i]);
447     Вызывает AddDrawAsPoint(Pos, Settings.AnchorPointsScale, Settings.Color)
```

<a id="sym-314049"></a>

## FPVDebugVisualizationBase::DrawAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 452 · function

```
void FPVDebugVisualizationBase::DrawAttributes(FVisualizerDrawContext & InContext)
```

AST · строки 452–682

```
454 Объявляет — const auto& Collection = InContext.Collection;
456 Объявляет — const auto& VisualizationSettings = InContext.VisualizationSettings;
457 Объявляет — const FName AttributeName = VisualizationSettings.AttributeToFilter;
458 Объявляет — const FName GroupName = VisualizationSettings.GetGroupToFilter();
460 Если (!VisualizationSettings.bShow)
462   Завершает вызов без значения
465 Если (GroupName.IsNone() || AttributeName.IsNone() || !Collection.HasAttribute(AttributeName, GroupName) || !Collection.HasGroup(GroupName))
467   Завершает вызов без значения
470 Объявляет — const int32 NumElements = Collection.NumElements(GroupName);
472 Выбор ветви — switch (VisualizationSettings.VisualizationMode)
474   Ветка EPVDebugValueVisualizationMode::Text
476     Объявляет — using namespace PVE::AttributeToString;
478     Объявляет — TArray<FString> AttributeAsString = ConvertAttributeToString(Collection, AttributeName, GroupName);
479     Если (AttributeAsString.Num() != NumElements)
481       Выходит из ближайшего цикла или switch — break;
484     Цикл — for (int32 i = 0; i < NumElements; i++)
486       Объявляет — FVector3f OutPos;
487       Объявляет — float OutScale;
488       Вызывает GetPivot(Collection, i, OutPos, OutScale)
490       Объявляет — const FColor DrawColor = VisualizationSettings.bRandomizeColors ? FColor::MakeRandomColor() : VisualizationSettings.Color;
491       Вызывает DrawAsText(InContext.SceneSetupParams, FText::FromString(AttributeAsString[i]), OutPos, OutScale, VisualizationSettings.TextScale, DrawColor, VisualizationSettings.TextOffset)
493     Выходит из ближайшего цикла или switch — break;
495   Ветка EPVDebugValueVisualizationMode::Direction
497     Объявляет — using namespace PVE::AttributeToVector3;
499     Объявляет — const TArray<FVectorValue> AttributeAsVector = ConvertAttributeToVector3(Collection, AttributeName, GroupName);
500     Если (AttributeAsVector.Num() != NumElements)
502       Выходит из ближайшего цикла или switch — break;
505     Объявляет — TObjectPtr<UPVLineBatchComponent> LineBatchComponent = GetOrCreateLineComponent(InContext.SceneSetupParams);
507     Цикл — for (int32 i = 0; i < NumElements; i++)
509       Объявляет — FVector3f OutPos;
510       Объявляет — float OutScale;
511       Вызывает GetPivot(Collection, i, OutPos, OutScale)
513       Объявляет — const FColor DrawColor = VisualizationSettings.bRandomizeColors ? FColor::MakeRandomColor() : VisualizationSettings.Color;
515       Цикл — for (int32 j = 0; j < AttributeAsVector[i].Num(); ++j)
517         Объявляет — const float BaseDirectionStrength = 8.f;
519         Объявляет — const FVector& DirectionVector = AttributeAsVector[i][j];
520         Объявляет — const FVector StartPos(OutPos);
521         Объявляет — const FVector EndPos = StartPos + DirectionVector * BaseDirectionStrength * VisualizationSettings.GizmoScale;
523         Объявляет — const FColor LineColor = FLinearColor::LerpUsingHSV(DrawColor.ReinterpretAsLinear(), FLinearColor::Black, j / (float)AttributeAsVector[i].Num()).ToFColor(true);
524         Вызывает DrawAsLine(LineBatchComponent, StartPos, EndPos, LineColor, VisualizationSettings.DepthPriorityGroup)
526         Если (AttributeAsVector[i].Num() > 1)
528           Вызывает DrawAsText(InContext.SceneSetupParams, FText::FromString(FString::Printf(TEXT("%d"), j)), FVector3f(EndPos), 0.f, VisualizationSettings.TextScale, DrawColor, VisualizationSettings.TextOffset)
532     Выходит из ближайшего цикла или switch — break;
534   Ветка EPVDebugValueVisualizationMode::Point
536     Объявляет — using namespace PVE::AttributeToVector3;
538     Если (VisualizationSettings.bUsePivotAsPosition)
540       Объявляет — TArray<double> AttributeAsScalar = PVE::AttributeToScalar::ConvertAttributeToScalar(Collection, AttributeName, GroupName);
541       Если (AttributeAsScalar.Num() != NumElements)
543         Выходит из ближайшего цикла или switch — break;
546       Цикл — for (int32 i = 0; i < NumElements; i++)
548         Объявляет — FVector3f OutPos;
549         Объявляет — float OutScale;
550         Вызывает GetPivot(Collection, i, OutPos, OutScale)
552         Объявляет — const FColor DrawColor = VisualizationSettings.bRandomizeColors ? FColor::MakeRandomColor() : VisualizationSettings.Color;
553         Вызывает AddDrawAsPoint(FVector(OutPos), AttributeAsScalar[i] * VisualizationSettings.GizmoScale * OutScale, VisualizationSettings.Color)
556     Иначе
558       Объявляет — const TArray<FVectorValue> AttributeAsVector = ConvertAttributeToVector3(Collection, AttributeName, GroupName);
559       Если (AttributeAsVector.Num() != NumElements)
561         Выходит из ближайшего цикла или switch — break;
564       Цикл — for (int32 i = 0; i < NumElements; i++)
566         Цикл — for (int32 j = 0; j < AttributeAsVector[i].Num(); ++j)
568           Вызывает AddDrawAsPoint(AttributeAsVector[i][j], VisualizationSettings.GizmoScale, VisualizationSettings.Color)
573     Выходит из ближайшего цикла или switch — break;
575   Ветка EPVDebugValueVisualizationMode::Sphere
577     Объявляет — TArray<double> AttributeAsScalar = PVE::AttributeToScalar::ConvertAttributeToScalar(Collection, AttributeName, GroupName);
578     Если (AttributeAsScalar.Num() != NumElements)
580       Выходит из ближайшего цикла или switch — break;
583     Если (VisualizationSettings.bDrawSphereAsMesh)
585       Объявляет — TArray<FSphere> SpheresToDraw;
586       Вызывает SpheresToDraw.Reserve(NumElements)
587       Цикл — for (int32 i = 0; i < NumElements; i++)
589         Объявляет — FVector3f OutPos;
590         Объявляет — float OutScale;
591         Вызывает GetPivot(Collection, i, OutPos, OutScale)
592         Объявляет — const FLinearColor DrawColor = VisualizationSettings.bRandomizeColors ? FLinearColor(FColor::MakeRandomColor()) : FLinearColor(VisualizationSettings.Color);
593         Вызывает SpheresToDraw.Add({ FVector(OutPos), static_cast<float>(AttributeAsScalar[i]) * VisualizationSettings.GizmoScale * OutScale, DrawColor })
595       Вызывает DrawAsMeshSpheres(GetOrCreateSphereComponent(InContext.SceneSetupParams), SpheresToDraw)
597     Иначе
599       Объявляет — TObjectPtr<UPVLineBatchComponent> LineBatchComponent = GetOrCreateLineComponent(InContext.SceneSetupParams);
600       Цикл — for (int32 i = 0; i < NumElements; i++)
602         Объявляет — FVector3f OutPos;
603         Объявляет — float OutScale;
604         Вызывает GetPivot(Collection, i, OutPos, OutScale)
605         Объявляет — const FColor DrawColor = VisualizationSettings.bRandomizeColors ? FColor::MakeRandomColor() : VisualizationSettings.Color;
606         Вызывает DrawAsSphere(LineBatchComponent, FVector(OutPos), AttributeAsScalar[i] * VisualizationSettings.GizmoScale * OutScale, DrawColor, VisualizationSettings.DepthPriorityGroup)
609     Выходит из ближайшего цикла или switch — break;
611   Ветка EPVDebugValueVisualizationMode::Curve
613     Объявляет — using namespace PVE::AttributeToVector3;
615     Объявляет — const TArray<FVectorValue> AttributeAsVector = ConvertAttributeToVector3(Collection, AttributeName, GroupName);
616     Если (AttributeAsVector.Num() != NumElements)
618       Выходит из ближайшего цикла или switch — break;
621     Объявляет — TObjectPtr<UPVLineBatchComponent> LineBatchComponent = GetOrCreateLineComponent(InContext.SceneSetupParams);
623     Цикл — for (int32 i = 0; i < NumElements; i++)
625       Объявляет — const FColor DrawColor = VisualizationSettings.bRandomizeColors ? FColor::MakeRandomColor() : VisualizationSettings.Color;
626       Цикл — for (int32 j = 0; j < AttributeAsVector[i].Num() - 1; ++j)
628         Объявляет — const FVector StartPos = AttributeAsVector[i][j];
629         Объявляет — const FVector EndPos = AttributeAsVector[i][j + 1];
630         Вызывает DrawAsLine(LineBatchComponent, StartPos, EndPos, DrawColor, VisualizationSettings.DepthPriorityGroup)
633     Выходит из ближайшего цикла или switch — break;
635   Ветка EPVDebugValueVisualizationMode::ColorRamp
637     Объявляет — using namespace PVE::AttributeToScalar;
639     Объявляет — TArray<double> AttributeAsScalar = ConvertAttributeToScalar(Collection, AttributeName, GroupName);
640     Если (AttributeAsScalar.Num() != NumElements || NumElements == 0)
642       Выходит из ближайшего цикла или switch — break;
645     Объявляет — const double MaxValue = *Algo::MaxElement(AttributeAsScalar);
646     Объявляет — const double MinValue = *Algo::MinElement(AttributeAsScalar);
647     Объявляет — const double Range = MaxValue - MinValue;
648     Если (FMath::IsNearlyZero(Range))
650       Выходит из ближайшего цикла или switch — break;
653     Цикл — for (int32 i = 0; i < NumElements; i++)
655       Объявляет — FVector3f OutPos;
656       Объявляет — float OutScale;
657       Вызывает GetPivot(Collection, i, OutPos, OutScale)
659       Вызывает AddDrawAsPoint(static_cast<FVector>(OutPos), OutScale * VisualizationSettings.GizmoScale, PV::Utilities::GetRandomHueColor(AttributeAsScalar[i] - MinValue) / Range)
661     Выходит из ближайшего цикла или switch — break;
663   Ветка EPVDebugValueVisualizationMode::Vector
664     Вызывает ensureMsgf(false, TEXT("Unexpected visualization mode"))
665     Завершает вызов без значения
668 Если (PointsToDraw.Num() > 0)
670   Объявляет — const bool bCanDrawAsMeshPoints = VisualizationSettings.VisualizationMode != EPVDebugValueVisualizationMode::ColorRamp;
671   Если (VisualizationSettings.bDrawPointAsMesh && bCanDrawAsMeshPoints)
673     Вызывает DrawAsMeshPoints(GetOrCreateSphereComponent(InContext.SceneSetupParams), PointsToDraw)
675   Иначе
677     Вызывает DrawAsPoints(GetOrCreateLineComponent(InContext.SceneSetupParams), PointsToDraw, VisualizationSettings.DepthPriorityGroup)
680   Вызывает PointsToDraw.Reset()
```

<a id="sym-314050"></a>

## FPVDebugVisualizationBase::AddDrawAsPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 684 · function

```
void FPVDebugVisualizationBase::AddDrawAsPoint(const FVector & InPos,float PointScale,const FLinearColor & InColor)
```

AST · строки 684–690

```
686 Если (!FMath::IsNearlyZero(PointScale))
688   Вызывает PointsToDraw.Add({ InPos, PointScale, InColor })
```

<a id="sym-314051"></a>

## FPVDebugVisualizationBase::DrawAsText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 692 · function

```
void FPVDebugVisualizationBase::DrawAsText(FPCGSceneSetupParams & InOutParams,const FText & InTextToDraw,const FVector3f & InPos,float InScale,float TextSize,const FLinearColor & InColor,const FVector3f TextOffset)
```

AST · строки 692–705

```
694 Объявляет — const FVector3f& Pos = InPos + (FVector3f::RightVector * -1 * InScale);
696 Объявляет — TObjectPtr<UTextRenderComponent> Component = NewObject<UTextRenderComponent>(GetTransientPackage(), NAME_None, RF_Transient);
697 Вызывает Component->SetText(InTextToDraw)
698 Вызывает Component->SetTextRenderColor(InColor.ToFColor(false))
699 Вызывает Component->SetWorldSize(TextSize)
700 Вызывает Component->SetGenerateOverlapEvents(false)
701 Вызывает Component->SetCollisionEnabled(ECollisionEnabled::NoCollision)
703 Вызывает InOutParams.ManagedResources.Add(Component)
704 Вызывает InOutParams.Scene->AddComponent(Component, FTransform(FVector(Pos.X + TextOffset.X, Pos.Y + TextOffset.Y, Pos.Z + TextOffset.Z)))
```

<a id="sym-314052"></a>

## FPVDebugVisualizationBase::DrawAsLine

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 707 · function

```
void FPVDebugVisualizationBase::DrawAsLine(UPVLineBatchComponent * LineBatchComponent,const FVector & InStartPos,const FVector & InEndPos,const FLinearColor & InColor,ESceneDepthPriorityGroup InDepthPriorityGroup)
```

AST · строки 707–711

```
709 Вызывает check(LineBatchComponent)
710 Вызывает LineBatchComponent->AddLine(InStartPos, InEndPos, InColor, InDepthPriorityGroup)
```

<a id="sym-314053"></a>

## FPVDebugVisualizationBase::DrawAsSphere

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 713 · function

```
void FPVDebugVisualizationBase::DrawAsSphere(UPVLineBatchComponent * LineBatchComponent,const FVector & InPos,float Radius,const FLinearColor & InColor,ESceneDepthPriorityGroup InDepthPriorityGroup)
```

AST · строки 713–717

```
715 Вызывает check(LineBatchComponent)
716 Вызывает LineBatchComponent->AddSphere(InPos, Radius, InColor, InDepthPriorityGroup)
```

<a id="sym-314054"></a>

## FPVDebugVisualizationBase::DrawAsPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 719 · function

```
void FPVDebugVisualizationBase::DrawAsPoints(UPVLineBatchComponent * LineBatchComponent,const TArray<FPoint> & InPoints,ESceneDepthPriorityGroup InDepthPriorityGroup)
```

AST · строки 719–731

```
721 Вызывает check(LineBatchComponent)
722 Объявляет — TArray<FPVPointInfo> PointsToDraw;
723 Вызывает PointsToDraw.Reserve(InPoints.Num())
725 Перебор — for (const FPoint& Point : InPoints)
727   Вызывает PointsToDraw.Emplace(Point.Position, Point.Scale, Point.Color, InDepthPriorityGroup)
730 Вызывает LineBatchComponent->AddPoints(PointsToDraw)
```

<a id="sym-314055"></a>

## FPVDebugVisualizationBase::DrawAsMeshPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 733 · function

```
void FPVDebugVisualizationBase::DrawAsMeshPoints(UInstancedStaticMeshComponent * InstancedStaticMeshComponent,const TArray<FPoint> & InPoints)
```

AST · строки 733–751

```
735 Вызывает check(InstancedStaticMeshComponent != nullptr)
737 Объявляет — constexpr float SphereMeshRadius = 50.f;
738 Перебор — for (const auto& [Position, Size, Color] : InPoints)
740   Если (Size <= 0)
742     Переходит к следующей итерации — continue;
745   Объявляет — const int32 InstanceIndex = InstancedStaticMeshComponent->AddInstance(FTransform(FRotator::ZeroRotator, Position, FVector(Size / SphereMeshRadius)));
746   Вызывает InstancedStaticMeshComponent->SetCustomDataValue(InstanceIndex, 0, Color.R, false)
747   Вызывает InstancedStaticMeshComponent->SetCustomDataValue(InstanceIndex, 1, Color.G, false)
748   Вызывает InstancedStaticMeshComponent->SetCustomDataValue(InstanceIndex, 2, Color.B, false)
750 Вызывает InstancedStaticMeshComponent->MarkRenderStateDirty()
```

<a id="sym-314056"></a>

## FPVDebugVisualizationBase::GetOrCreateLineComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 753 · function

```
UPVLineBatchComponent * FPVDebugVisualizationBase::GetOrCreateLineComponent(FPCGSceneSetupParams & InOutParams)
```

AST · строки 753–767

```
755 Объявляет — UPVLineBatchComponent* LineComponent = nullptr;
756 Вызывает InOutParams.ManagedResources.FindItemByClass<UPVLineBatchComponent>(&LineComponent)
758 Если (!LineComponent)
760   Записывает в LineComponent значение NewObject<UPVLineBatchComponent>(GetTransientPackage(), NAME_None, RF_Transient)
761   Вызывает LineComponent->InitBounds()
763   Вызывает AddToScene(InOutParams, LineComponent)
766 Возвращает LineComponent
```

<a id="sym-314057"></a>

## FPVDebugVisualizationBase::DrawAsMeshSpheres

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 769 · function

```
void FPVDebugVisualizationBase::DrawAsMeshSpheres(UInstancedStaticMeshComponent * SphereComponent,const TArray<FSphere> & InSpheres)
```

AST · строки 769–787

```
771 Вызывает check(SphereComponent != nullptr)
773 Объявляет — constexpr float SphereMeshRadius = 50.f;
774 Перебор — for (const auto& [Position, Radius, Color] : InSpheres)
776   Если (Radius <= 0)
778     Переходит к следующей итерации — continue;
781   Объявляет — const int32 InstanceIndex = SphereComponent->AddInstance(FTransform(FRotator::ZeroRotator, Position, FVector(Radius / SphereMeshRadius)));
782   Вызывает SphereComponent->SetCustomDataValue(InstanceIndex, 0, Color.R, false)
783   Вызывает SphereComponent->SetCustomDataValue(InstanceIndex, 1, Color.G, false)
784   Вызывает SphereComponent->SetCustomDataValue(InstanceIndex, 2, Color.B, false)
786 Вызывает SphereComponent->MarkRenderStateDirty()
```

<a id="sym-314058"></a>

## FPVDebugVisualizationBase::GetOrCreateSphereComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 789 · function

```
UInstancedStaticMeshComponent * FPVDebugVisualizationBase::GetOrCreateSphereComponent(FPCGSceneSetupParams & InOutParams)
```

AST · строки 789–807

```
791 Объявляет — UInstancedStaticMeshComponent* InstancedStaticMeshComponent = nullptr;
792 Вызывает InOutParams.ManagedResources.FindItemByClass<UInstancedStaticMeshComponent>(&InstancedStaticMeshComponent)
794 Если (!InstancedStaticMeshComponent)
796   Объявляет — UStaticMesh* PointSphere = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Sphere"));
798   Записывает в InstancedStaticMeshComponent значение NewObject<UInstancedStaticMeshComponent>(GetTransientPackage(), NAME_None)
799   Вызывает InstancedStaticMeshComponent->SetStaticMesh(PointSphere)
800   Вызывает InstancedStaticMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
801   Вызывает InstancedStaticMeshComponent->SetMaterial(0, LoadObject<UMaterialInterface>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/FoliageAttachmentPointMaterial.FoliageAttachmentPointMaterial")))
803   Вызывает AddToScene(InOutParams, InstancedStaticMeshComponent)
806 Возвращает InstancedStaticMeshComponent
```

<a id="sym-314059"></a>

## FPVDebugVisualizationBase::AddToScene

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 809 · function

```
void FPVDebugVisualizationBase::AddToScene(FPCGSceneSetupParams & InOutParams,UPrimitiveComponent * InComponent)
```

AST · строки 809–813

```
811 Вызывает InOutParams.ManagedResources.Add(InComponent)
812 Вызывает InOutParams.Scene->AddComponent(InComponent, FTransform::Identity)
```

<a id="sym-314060"></a>

## FPVDebugVisualizationBase::~FPVDebugVisualizationBase

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 21 · prototype

```
FPVDebugVisualizationBase::~FPVDebugVisualizationBase()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-314061"></a>

## FPVDebugVisualizationBase::FPVDebugVisualizationBase

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 22 · function

```
FPVDebugVisualizationBase::FPVDebugVisualizationBase()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-314062"></a>

## FPVDebugVisualizationBase::Draw

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 23 · prototype

```
void FPVDebugVisualizationBase::Draw(FVisualizerDrawContext & InContext)
```

[Разбор связанной реализации](symbols-0315.md#sym-314047)

<a id="sym-314063"></a>

## FPVDebugVisualizationBase::DrawPivotPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 25 · prototype

```
void FPVDebugVisualizationBase::DrawPivotPoints(const FVisualizerDrawContext & InContext)
```

[Разбор связанной реализации](symbols-0315.md#sym-314048)

<a id="sym-314064"></a>

## FPVDebugVisualizationBase::DrawAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 26 · prototype

```
void FPVDebugVisualizationBase::DrawAttributes(FVisualizerDrawContext & InContext)
```

[Разбор связанной реализации](symbols-0315.md#sym-314049)

<a id="sym-314065"></a>

## FPVDebugVisualizationBase::AddDrawAsPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 27 · prototype

```
void FPVDebugVisualizationBase::AddDrawAsPoint(const FVector & InPos,float PointScale,const FLinearColor & InColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0315.md#sym-314050)

<a id="sym-314066"></a>

## FPVDebugVisualizationBase::GetPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 28 · prototype

```
TArray<FVector3f> FPVDebugVisualizationBase::GetPivotPositions(const FManagedArrayCollection & InCollection)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-314067"></a>

## FPVDebugVisualizationBase::GetPivot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 29 · prototype

```
void FPVDebugVisualizationBase::GetPivot(const FManagedArrayCollection & InCollection,const int InIndex,FVector3f & OutPos,float & OutScale)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-314068"></a>

## FPVDebugVisualizationBase::DrawAsText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 45 · prototype

```
void FPVDebugVisualizationBase::DrawAsText(FPCGSceneSetupParams & InOutParams,const FText & InTextToDraw,const FVector3f & InPos,float InScale,float TextSize,const FLinearColor & InColor=FLinearColor::White,const FVector3f TextOffset=FVector3f::Zero ())
```

[Разбор связанной реализации](symbols-0315.md#sym-314051)

<a id="sym-314069"></a>

## FPVDebugVisualizationBase::DrawAsLine

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 46 · prototype

```
void FPVDebugVisualizationBase::DrawAsLine(UPVLineBatchComponent * LineBatchComponent,const FVector & InStartPos,const FVector & InEndPos,const FLinearColor & InColor,ESceneDepthPriorityGroup InDepthPriorityGroup)
```

[Разбор связанной реализации](symbols-0315.md#sym-314052)

<a id="sym-314070"></a>

## FPVDebugVisualizationBase::DrawAsSphere

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 47 · prototype

```
void FPVDebugVisualizationBase::DrawAsSphere(UPVLineBatchComponent * LineBatchComponent,const FVector & InPos,float Radius,const FLinearColor & InColor,ESceneDepthPriorityGroup InDepthPriorityGroup)
```

[Разбор связанной реализации](symbols-0315.md#sym-314053)

<a id="sym-314071"></a>

## FPVDebugVisualizationBase::DrawAsPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 48 · prototype

```
void FPVDebugVisualizationBase::DrawAsPoints(UPVLineBatchComponent * LineBatchComponent,const TArray<FPoint> & InPoints,ESceneDepthPriorityGroup InDepthPriorityGroup)
```

[Разбор связанной реализации](symbols-0315.md#sym-314054)

<a id="sym-314072"></a>

## FPVDebugVisualizationBase::DrawAsMeshPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 49 · prototype

```
void FPVDebugVisualizationBase::DrawAsMeshPoints(UInstancedStaticMeshComponent * InstancedStaticMeshComponent,const TArray<FPoint> & InPoints)
```

[Разбор связанной реализации](symbols-0315.md#sym-314055)

<a id="sym-314073"></a>

## FPVDebugVisualizationBase::DrawAsMeshSpheres

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 50 · prototype

```
void FPVDebugVisualizationBase::DrawAsMeshSpheres(UInstancedStaticMeshComponent * SphereComponent,const TArray<FSphere> & InSpheres)
```

[Разбор связанной реализации](symbols-0315.md#sym-314057)

<a id="sym-314074"></a>

## FPVDebugVisualizationBase::GetOrCreateLineComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 52 · prototype

```
UPVLineBatchComponent * FPVDebugVisualizationBase::GetOrCreateLineComponent(FPCGSceneSetupParams & InOutParams)
```

[Разбор связанной реализации](symbols-0315.md#sym-314056)

<a id="sym-314075"></a>

## FPVDebugVisualizationBase::GetOrCreateSphereComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 53 · prototype

```
UInstancedStaticMeshComponent * FPVDebugVisualizationBase::GetOrCreateSphereComponent(FPCGSceneSetupParams & InOutParams)
```

[Разбор связанной реализации](symbols-0315.md#sym-314058)

<a id="sym-314076"></a>

## FPVDebugVisualizationBase::AddToScene

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 55 · prototype

```
void FPVDebugVisualizationBase::AddToScene(FPCGSceneSetupParams & InOutParams,UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0315.md#sym-314059)

<a id="sym-314077"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.h, строка 62 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPVDebugVisualization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-314078"></a>

## PV::DebugVisualization::GetVectorAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.cpp, строка 12 · function

```
const TArray<FVector3f> & PV::DebugVisualization::GetVectorAttribute(const FManagedArrayCollection & InCollection,FName AttributeName,FName GroupName)
```

Границы Ctags · строки 12–22

```
14 Объявляет — const TManagedArrayAccessor<FVector3f> Attribute(InCollection, AttributeName, GroupName);
15 Если (Attribute.IsValid())
17   Возвращает Attribute.Get().GetConstArray()
20 Объявляет — static TArray<FVector3f> EmptyArray;
21 Возвращает EmptyArray
```

<a id="sym-314079"></a>

## PV::DebugVisualization::GetFloatAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.cpp, строка 24 · function

```
const TArray<float> & PV::DebugVisualization::GetFloatAttribute(const FManagedArrayCollection & InCollection,FName AttributeName,FName GroupName)
```

Границы Ctags · строки 24–34

```
26 Объявляет — const TManagedArrayAccessor<float> Attribute(InCollection, AttributeName, GroupName);
27 Если (Attribute.IsValid())
29   Возвращает Attribute.Get().GetConstArray()
32 Объявляет — static TArray<float> EmptyArray;
33 Возвращает EmptyArray
```

<a id="sym-314080"></a>

## FPVPointDebugVisualization::GetPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.cpp, строка 37 · function

```
TArray<FVector3f> FPVPointDebugVisualization::GetPivotPositions(const FManagedArrayCollection & InCollection)
```

Возвращает результат PV::DebugVisualization::GetVectorAttribute с аргументами InCollection, PV::AttributeNames::PointPosition, PV::GroupNames::PointGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает PV::DebugVisualization::GetVectorAttribute(InCollection, PV::AttributeNames::PointPosition, PV::GroupNames::PointGroup)
```

<a id="sym-314081"></a>

## FPVPointDebugVisualization::GetPivot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.cpp, строка 42 · function

```
void FPVPointDebugVisualization::GetPivot(const FManagedArrayCollection & InCollection,const int InIndex,FVector3f & OutPos,float & OutScale)
```

AST · строки 42–49

```
44 Объявляет — const TArray<FVector3f>& PointPositions = PV::DebugVisualization::GetVectorAttribute(InCollection, PV::AttributeNames::PointPosition, PV::GroupNames::PointGroup);
45 Объявляет — const TArray<float>& PointScales = PV::DebugVisualization::GetFloatAttribute(InCollection, PV::AttributeNames::PointScale, PV::GroupNames::PointGroup);
47 Записывает в OutPos значение PointPositions.IsValidIndex(InIndex) ? PointPositions[InIndex] : FVector3f::ZeroVector
48 Записывает в OutScale значение PointScales.IsValidIndex(InIndex) ? PointScales[InIndex] : 1.f
```

<a id="sym-314082"></a>

## FPVFoliageDebugVisualization::GetPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.cpp, строка 51 · function

```
TArray<FVector3f> FPVFoliageDebugVisualization::GetPivotPositions(const FManagedArrayCollection & InCollection)
```

Возвращает результат PV::DebugVisualization::GetVectorAttribute с аргументами InCollection, PV::AttributeNames::FoliagePivotPoint, PV::GroupNames::FoliageGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает PV::DebugVisualization::GetVectorAttribute(InCollection, PV::AttributeNames::FoliagePivotPoint, PV::GroupNames::FoliageGroup)
```

<a id="sym-314083"></a>

## FPVFoliageDebugVisualization::GetPivot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.cpp, строка 56 · function

```
void FPVFoliageDebugVisualization::GetPivot(const FManagedArrayCollection & InCollection,const int InIndex,FVector3f & OutPos,float & OutScale)
```

AST · строки 56–78

```
58 Объявляет — const PV::Facades::FFoliageFacade FoliageFacade(InCollection);
59 Объявляет — const PV::Facades::FBranchFacade BranchFacade(InCollection);
60 Объявляет — const PV::Facades::FPointFacade PointFacade(InCollection);
62 Записывает в OutPos значение FVector3f::ZeroVector
63 Записывает в OutScale значение 1.f
65 Если (FoliageFacade.IsValid())
67   Записывает в OutPos значение FoliageFacade.GetPivotPoint(InIndex)
70 Если (FoliageFacade.IsValid() && BranchFacade.IsValid() && PointFacade.IsValid())
72   Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(FoliageFacade.GetFoliageBranchId(InIndex));
73   Если (BranchPoints.Num() > 0)
75     Записывает в OutScale значение PointFacade.GetPointScale(BranchPoints[0])
```

<a id="sym-314084"></a>

## FPVBranchDebugVisualization::GetPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.cpp, строка 80 · function

```
TArray<FVector3f> FPVBranchDebugVisualization::GetPivotPositions(const FManagedArrayCollection & InCollection)
```

AST · строки 80–98

```
82 Объявляет — const PV::Facades::FBranchFacade BranchFacade(InCollection);
83 Объявляет — const PV::Facades::FPointFacade PointFacade(InCollection);
85 Объявляет — TArray<FVector3f> Positions;
86 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
88   Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
90   Если (BranchPoints.Num() > 0)
92     Объявляет — FVector3f RootBranchPointPos = PointFacade.GetPosition(BranchPoints[0]);
93     Вызывает Positions.Add(RootBranchPointPos)
97 Возвращает Positions
```

<a id="sym-314085"></a>

## FPVBranchDebugVisualization::GetPivot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.cpp, строка 100 · function

```
void FPVBranchDebugVisualization::GetPivot(const FManagedArrayCollection & InCollection,const int InIndex,FVector3f & OutPos,float & OutScale)
```

AST · строки 100–119

```
102 Объявляет — const PV::Facades::FBranchFacade BranchFacade(InCollection);
103 Объявляет — const PV::Facades::FPointFacade PointFacade(InCollection);
105 Записывает в OutPos значение FVector3f::ZeroVector
106 Записывает в OutScale значение 1.f
108 Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(InIndex);
109 Если (BranchPoints.Num() > 0)
111   Объявляет — const int RootPointIndex = BranchPoints[0];
113   Если (PointFacade.GetElementCount() > RootPointIndex)
115     Записывает в OutPos значение PointFacade.GetPosition(RootPointIndex)
116     Записывает в OutScale значение PointFacade.GetPointScale(RootPointIndex)
```

<a id="sym-314086"></a>

## FPVCustomDebugVisualization::GetPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.cpp, строка 121 · function

```
TArray<FVector3f> FPVCustomDebugVisualization::GetPivotPositions(const FManagedArrayCollection & InCollection)
```

Возвращает результат PV::DebugVisualization::GetVectorAttribute с аргументами InCollection, PivotPositionAttributeName, PivotGroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает PV::DebugVisualization::GetVectorAttribute(InCollection, PivotPositionAttributeName, PivotGroupName)
```

<a id="sym-314087"></a>

## FPVCustomDebugVisualization::GetPivot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.cpp, строка 126 · function

```
void FPVCustomDebugVisualization::GetPivot(const FManagedArrayCollection & InCollection,const int InIndex,FVector3f & OutPos,float & OutScale)
```

AST · строки 126–133

```
128 Объявляет — const TArray<FVector3f>& PointPositions = PV::DebugVisualization::GetVectorAttribute(InCollection, PivotPositionAttributeName, PivotGroupName);
129 Объявляет — const TArray<float>& PointScales = PV::DebugVisualization::GetFloatAttribute(InCollection, PivotScaleAttributeName, PivotGroupName);
131 Записывает в OutPos значение PointPositions.IsValidIndex(InIndex) ? PointPositions[InIndex] : FVector3f::ZeroVector
132 Записывает в OutScale значение PointScales.IsValidIndex(InIndex) ? PointScales[InIndex] : 1.f
```

<a id="sym-314088"></a>

## FPVPointDebugVisualization::FPVPointDebugVisualization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 15 · function

```
FPVPointDebugVisualization::FPVPointDebugVisualization()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-314089"></a>

## FPVPointDebugVisualization::GetPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 17 · prototype

```
TArray<FVector3f> FPVPointDebugVisualization::GetPivotPositions(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0315.md#sym-314080)

<a id="sym-314090"></a>

## FPVPointDebugVisualization::GetPivot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 18 · prototype

```
void FPVPointDebugVisualization::GetPivot(const FManagedArrayCollection & InCollection,const int InIndex,FVector3f & OutPos,float & OutScale)
```

[Разбор связанной реализации](symbols-0315.md#sym-314081)

<a id="sym-314091"></a>

## FPVFoliageDebugVisualization::FPVFoliageDebugVisualization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 24 · function

```
FPVFoliageDebugVisualization::FPVFoliageDebugVisualization()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-314092"></a>

## FPVFoliageDebugVisualization::GetPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 26 · prototype

```
TArray<FVector3f> FPVFoliageDebugVisualization::GetPivotPositions(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0315.md#sym-314082)

<a id="sym-314093"></a>

## FPVFoliageDebugVisualization::GetPivot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 27 · prototype

```
void FPVFoliageDebugVisualization::GetPivot(const FManagedArrayCollection & InCollection,const int InIndex,FVector3f & OutPos,float & OutScale)
```

[Разбор связанной реализации](symbols-0315.md#sym-314083)

<a id="sym-314094"></a>

## FPVBranchDebugVisualization::FPVBranchDebugVisualization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 33 · function

```
FPVBranchDebugVisualization::FPVBranchDebugVisualization()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-314095"></a>

## FPVBranchDebugVisualization::GetPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 35 · prototype

```
TArray<FVector3f> FPVBranchDebugVisualization::GetPivotPositions(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0315.md#sym-314084)

<a id="sym-314096"></a>

## FPVBranchDebugVisualization::GetPivot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 36 · prototype

```
void FPVBranchDebugVisualization::GetPivot(const FManagedArrayCollection & InCollection,const int InIndex,FVector3f & OutPos,float & OutScale)
```

[Разбор связанной реализации](symbols-0315.md#sym-314085)

<a id="sym-314097"></a>

## FPVCustomDebugVisualization::FPVCustomDebugVisualization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 47 · function

```
FPVCustomDebugVisualization::FPVCustomDebugVisualization(FName InPivotPositionAttributeName,FName InPivotScaleAttributeName,FName InPivotGroupName)
```

AST · строки 47–52

```
48 Инициализирует — : PivotPositionAttributeName(InPivotPositionAttributeName) , PivotScaleAttributeName(InPivotScaleAttributeName) , PivotGroupName(InPivotGroupName)
51 Пустое тело функции.
```

<a id="sym-314098"></a>

## FPVCustomDebugVisualization::GetPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 55 · prototype

```
TArray<FVector3f> FPVCustomDebugVisualization::GetPivotPositions(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0315.md#sym-314086)

<a id="sym-314099"></a>

## FPVCustomDebugVisualization::GetPivot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizations.h, строка 56 · prototype

```
void FPVCustomDebugVisualization::GetPivot(const FManagedArrayCollection & InCollection,const int InIndex,FVector3f & OutPos,float & OutScale)
```

[Разбор связанной реализации](symbols-0315.md#sym-314087)

<a id="sym-314100"></a>

## FVisualizerDrawContext::FVisualizerDrawContext

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizer.cpp, строка 18 · function

```
FVisualizerDrawContext::FVisualizerDrawContext(const FManagedArrayCollection & InCollection,const FPVVisualizationSettings & InSettings,FPCGSceneSetupParams & InSceneParams)
```

AST · строки 18–26

```
23 Инициализирует — : Collection(InCollection) , VisualizationSettings(InSettings) , SceneSetupParams(InSceneParams)
26 Пустое тело функции.
```

<a id="sym-314101"></a>

## FPVDebugVisualizer::DrawDebugVisualizations

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizer.cpp, строка 28 · function

```
void FPVDebugVisualizer::DrawDebugVisualizations(const TArray<FPVVisualizationSettings> & VisualizationSettings,const FManagedArrayCollection & Collection,FPCGSceneSetupParams & InOutParams)
```

AST · строки 28–42

```
34 Перебор — for (const FPVVisualizationSettings& VisualizationSetting : VisualizationSettings)
36   Объявляет — FVisualizerDrawContext Context(Collection, VisualizationSetting, InOutParams);
37   Если (const FPVDebugVisualizationPtr VisualizationPtr = CreateVisualizer(VisualizationSetting))
39     Вызывает VisualizationPtr->Draw(Context)
```

<a id="sym-314102"></a>

## FPVDebugVisualizer::DrawDebugParams

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizer.cpp, строка 44 · function

```
void FPVDebugVisualizer::DrawDebugParams(const TArray<FPVParamDebuggerSettings> & ParamDebugVisualizationSettings,bool bAutoFocusLoopDebug,FPCGSceneSetupParams & InOutParams)
```

AST · строки 44–99

```
46 Объявляет — TArray<FString> UniqueNames;
47 Вызывает UniqueNames.Reserve(ParamDebugVisualizationSettings.Num())
48 Перебор — for (const FPVParamDebuggerSettings& DebugVisualizationSetting : ParamDebugVisualizationSettings)
50   Вызывает UniqueNames.AddUnique(DebugVisualizationSetting.ParamName.ToString())
53 Объявляет — TArray<TPair<FColor, FText>> LegendItems;
54 Вызывает LegendItems.Reserve(UniqueNames.Num())
56 Объявляет — float Alpha = 0.0f;
57 Объявляет — const float AlphaStep = 1.0f / static_cast<float>(UniqueNames.Num());
58 Объявляет — TArray<FLinearColor> UniqueColors;
59 Перебор — for (const FString& UniqueName : UniqueNames)
61   Объявляет — const FLinearColor Color = PV::Utilities::GetRandomHueColor(Alpha);
62   Вызывает UniqueColors.Add(Color)
63   Вызывает LegendItems.Emplace(Color.ToFColorSRGB(), FText::FromString(UniqueName))
64   Обновляет Alpha операцией += с AlphaStep
67 Объявляет — UPVLineBatchComponent* LineBatchComponent = NewObject<UPVLineBatchComponent>();
69 Объявляет — FBox BoundingBox(ForceInit);
70 Перебор — for (const FPVParamDebuggerSettings& ParamDebugVisualizationSetting : ParamDebugVisualizationSettings)
72   Если (const int32 ColorIndex = UniqueNames.Find(ParamDebugVisualizationSetting.ParamName.ToString()); ColorIndex != INDEX_NONE)
74     Объявляет — const FLinearColor Color = UniqueColors[ColorIndex];
75     Вызывает VisualizeDebuggerParam(InOutParams, ParamDebugVisualizationSetting, LineBatchComponent, Color, BoundingBox)
79 Вызывает InOutParams.ManagedResources.Add(LineBatchComponent)
80 Вызывает InOutParams.Scene->AddComponent(LineBatchComponent, FTransform())
82 Объявляет — const TSharedPtr<SPVEditorViewport> ViewportWidget = StaticCastSharedPtr<SPVEditorViewport>( InOutParams.EditorViewportClient->GetEditorViewportWidget() );
85 Вызывает ViewportWidget->PopulateLegendOverlayText(LegendItems)
87 Если (!BoundingBox.IsValid)
89   Завершает вызов без значения
92 Если (bAutoFocusLoopDebug)
94   Если (const TSharedPtr<FEditorViewportClient> ViewportClient = ViewportWidget->GetViewportClient())
96     Вызывает ViewportClient->FocusViewportOnBox(BoundingBox.ExpandBy(0.25f))
```

<a id="sym-314103"></a>

## FPVDebugVisualizer::VisualizeDebuggerParam

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizer.cpp, строка 101 · function

```
void FPVDebugVisualizer::VisualizeDebuggerParam(FPCGSceneSetupParams & InOutParams,const FPVParamDebuggerSettings & Settings,UPVLineBatchComponent * LineBatcher,FLinearColor Color,FBox & BoundingBox)
```

AST · строки 101–169

```
109 Объявляет — constexpr float DefaultTextScale = 0.05f;
110 Объявляет — constexpr ESceneDepthPriorityGroup DepthGroup = SDPG_Foreground;
112 Если (Settings.VisualizationMode == EPVDebugValueVisualizationMode::Point)
114   Вызывает LineBatcher->AddPoint(Settings.Data.Pivot, 5, Color, DepthGroup)
115   Обновляет BoundingBox операцией += с Settings.Data.Pivot
117 Иначе
117   Если (Settings.VisualizationMode == EPVDebugValueVisualizationMode::Direction && Settings.Data.Direction.IsSet())
119     Объявляет — const FVector StartPoint = Settings.Data.Pivot;
120     Объявляет — const FVector EndPoint = Settings.Data.Pivot + Settings.Data.Direction.GetValue();
121     Обновляет BoundingBox операцией += с StartPoint
123     Объявляет — const float ArrowSize = 0.0005f * Settings.Data.Direction->Length();
125     Объявляет — const FVector Dir = (EndPoint - StartPoint).GetUnsafeNormal();
126     Объявляет — FVector Up = FVector::UpVector;
127     Объявляет — FVector Right = Dir ^ Up;
128     Если (!Right.IsNormalized())
130       Вызывает Dir.FindBestAxisVectors(Up, Right)
132     Объявляет — const FVector Origin = FVector::ZeroVector;
133     Объявляет — FMatrix TM;
134     Вызывает TM.SetAxes(&Dir, &Right, &Up, &Origin)
136     Объявляет — const float ArrowSqrt = FMath::Sqrt(ArrowSize);
138     Вызывает LineBatcher->AddLine(StartPoint, EndPoint, Color, DepthGroup)
139     Вызывает LineBatcher->AddLine(EndPoint, EndPoint + TM.TransformPosition(FVector(-ArrowSqrt, ArrowSqrt, 0)), Color, DepthGroup)
140     Вызывает LineBatcher->AddLine(EndPoint, EndPoint + TM.TransformPosition(FVector(-ArrowSqrt, -ArrowSqrt, 0)), Color, DepthGroup)
143   Иначе
143     Если (Settings.VisualizationMode == EPVDebugValueVisualizationMode::Vector && Settings.Data.Direction.IsSet())
145       Вызывает LineBatcher->AddLine( Settings.Data.Pivot, Settings.Data.Direction.GetValue(), Color, DepthGroup )
151       Обновляет BoundingBox операцией += с Settings.Data.Pivot
154     Иначе
154       Если (Settings.VisualizationMode == EPVDebugValueVisualizationMode::Text && Settings.Data.TextData.IsSet())
156         Объявляет — const TObjectPtr<UTextRenderComponent> Component = NewObject<UTextRenderComponent>(GetTransientPackage(), NAME_None, RF_Transient);
157         Вызывает Component->SetText(Settings.Data.TextData.GetValue())
158         Вызывает Component->SetTextRenderColor(Color.ToFColorSRGB())
159         Вызывает Component->SetWorldSize(DefaultTextScale)
160         Вызывает Component->SetHorizontalAlignment(EHTA_Center)
161         Вызывает Component->SetVerticalAlignment(EVRTA_TextCenter)
162         Вызывает Component->SetGenerateOverlapEvents(false)
163         Вызывает Component->SetMaterial(0, LoadObject<UMaterialInterface>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/LoopDebugTextMaterial.LoopDebugTextMaterial")))
165         Вызывает InOutParams.ManagedResources.Add(Component)
166         Вызывает InOutParams.Scene->AddComponent(Component, FTransform(Settings.Data.Pivot))
167         Обновляет BoundingBox операцией += с Settings.Data.Pivot
```

<a id="sym-314104"></a>

## FPVDebugVisualizer::CreateVisualizer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizer.cpp, строка 171 · function

```
FPVDebugVisualizationPtr FPVDebugVisualizer::CreateVisualizer(const FPVVisualizationSettings & InSettings)
```

AST · строки 171–190

```
173 Выбор ветви — switch (InSettings.DebugType)
175   Ветка EPVDebugType::Point
176     Возвращает MakeShared<FPVPointDebugVisualization>()
178   Ветка EPVDebugType::Foliage
179     Возвращает MakeShared<FPVFoliageDebugVisualization>()
181   Ветка EPVDebugType::Branches
182     Возвращает MakeShared<FPVBranchDebugVisualization>()
184   Ветка EPVDebugType::Custom
185     Возвращает MakeShared<FPVCustomDebugVisualization>(InSettings.CustomPivotPositionAttributeName, InSettings.CustomPivotScaleAttributeName, InSettings.CustomGroupToFilter)
187   Ветка default
188     Возвращает nullptr
```

<a id="sym-314105"></a>

## FVisualizerDrawContext::FVisualizerDrawContext

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizer.h, строка 17 · prototype

```
FVisualizerDrawContext::FVisualizerDrawContext(const FManagedArrayCollection & InCollection,const FPVVisualizationSettings & InSettings,FPCGSceneSetupParams & InSceneParams)
```

[Разбор связанной реализации](symbols-0315.md#sym-314100)

<a id="sym-314106"></a>

## FPVDebugVisualizer::DrawDebugVisualizations

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizer.h, строка 26 · prototype

```
void FPVDebugVisualizer::DrawDebugVisualizations(const TArray<FPVVisualizationSettings> & VisualizationSettings,const FManagedArrayCollection & Collection,FPCGSceneSetupParams & InOutParams)
```

[Разбор связанной реализации](symbols-0315.md#sym-314101)

<a id="sym-314107"></a>

## FPVDebugVisualizer::DrawDebugParams

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizer.h, строка 27 · prototype

```
void FPVDebugVisualizer::DrawDebugParams(const TArray<FPVParamDebuggerSettings> & ParamDebugVisualizationSettings,bool bAutoFocusLoopDebug,FPCGSceneSetupParams & InOutParams)
```

[Разбор связанной реализации](symbols-0315.md#sym-314102)

<a id="sym-314108"></a>

## FPVDebugVisualizer::VisualizeDebuggerParam

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizer.h, строка 30 · prototype

```
void FPVDebugVisualizer::VisualizeDebuggerParam(FPCGSceneSetupParams & InOutParams,const FPVParamDebuggerSettings & Settings,UPVLineBatchComponent * LineBatcher,FLinearColor Color,FBox & BoundingBox)
```

[Разбор связанной реализации](symbols-0315.md#sym-314103)

<a id="sym-314109"></a>

## FPVDebugVisualizer::CreateVisualizer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizer.h, строка 38 · prototype

```
FPVDebugVisualizationPtr FPVDebugVisualizer::CreateVisualizer(const FPVVisualizationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314104)

<a id="sym-314110"></a>

## PV::Visualizations::FPVEdgeMeshGenerator::FPVEdgeMeshGenerator

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/Helpers/PVSkeletonVisualizerHelpers.cpp, строка 13 · function

```
PV::Visualizations::FPVEdgeMeshGenerator::FPVEdgeMeshGenerator(UE::Geometry::FDynamicMesh3 * InMesh)
```

AST · строки 13–35

```
14 Инициализирует — : Mesh(InMesh)
16 Вызывает check(Mesh)
18 Если (!Mesh->HasAttributes())
20   Вызывает Mesh->EnableAttributes()
22 Объявляет — UE::Geometry::FDynamicMeshAttributeSet* Attributes = Mesh->Attributes();
23 Если (!Attributes->HasPrimaryColors())
25   Вызывает Attributes->EnablePrimaryColors()
27 Записывает в ColorOverlay значение Attributes->PrimaryColors()
29 Цикл — for (int32 Index = 0; Index < PV::EditorCommon::EdgeCylinderNumSides; ++Index)
31   Объявляет — const double Angle = UE_DOUBLE_TWO_PI * static_cast<double>(Index) / static_cast<double>(PV::EditorCommon::EdgeCylinderNumSides);
32   Объявляет — const FVector Radial = FMath::Cos(Angle) * FVector::ForwardVector + FMath::Sin(Angle) * FVector::RightVector;
33   Вызывает CircleVertices.Add(Radial)
```

<a id="sym-314111"></a>

## PV::Visualizations::FPVEdgeMeshGenerator::AddToMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/Helpers/PVSkeletonVisualizerHelpers.cpp, строка 37 · function

```
FPVAppendMeshResult PV::Visualizations::FPVEdgeMeshGenerator::AddToMesh(const FTransform & InBottomTransform,const FTransform & InTopTransform,FLinearColor InBottomColor,FLinearColor InTopColor)
```

AST · строки 37–105

```
44 Объявляет — const int32 NumSides = CircleVertices.Num();
45 Объявляет — const int32 NumVertices = NumSides * 2;
46 Объявляет — const int32 NumTriangles = NumSides * 2;
48 Объявляет — FPVAppendMeshResult Result;
49 Вызывает Result.VertexIDs.SetNumUninitialized(NumVertices)
50 Вызывает Result.TriangleIDs.SetNumUninitialized(NumTriangles)
52 Объявляет — TArray<int32, TInlineAllocator<16>> BottomVertices;
53 Объявляет — TArray<int32, TInlineAllocator<16>> TopVertices;
54 Объявляет — TArray<int32, TInlineAllocator<16>> BottomPointColors;
55 Объявляет — TArray<int32, TInlineAllocator<16>> TopPointColors;
57 Вызывает BottomVertices.SetNumUninitialized(NumSides)
58 Вызывает TopVertices.SetNumUninitialized(NumSides)
59 Вызывает BottomPointColors.SetNumUninitialized(NumSides)
60 Вызывает TopPointColors.SetNumUninitialized(NumSides)
62 Цикл — for (int32 VtxID = 0; VtxID < NumSides; ++VtxID)
64   Объявляет — const FVector CircleVertex = CircleVertices[VtxID];
66   Объявляет — const FVector BottomVertexPosition = InBottomTransform.TransformPosition(CircleVertex);
67   Объявляет — const int32 BottomVID = Mesh->AppendVertex(BottomVertexPosition);
68   Записывает в BottomVertices[VtxID] значение BottomVID
69   Объявляет — const FVector TopVertexPosition = InTopTransform.TransformPosition(CircleVertex);
70   Объявляет — const int32 TopVID = Mesh->AppendVertex(TopVertexPosition);
71   Записывает в TopVertices[VtxID] значение TopVID
73   Записывает в BottomPointColors[VtxID] значение ColorOverlay->AppendElement(InBottomColor)
74   Записывает в TopPointColors[VtxID] значение ColorOverlay->AppendElement(InTopColor)
76   Записывает в Result.VertexIDs[VtxID * 2] значение BottomVID
77   Записывает в Result.VertexIDs[VtxID * 2 + 1] значение TopVID
80 Цикл — for (int32 Index = 0; Index < NumSides; ++Index)
82   Объявляет — const int32 NextIndex = (Index + 1) % NumSides;
83   Объявляет — const int32 Tri1 = Mesh->AppendTriangle(BottomVertices[Index], TopVertices[Index], BottomVertices[NextIndex]);
84   Объявляет — const int32 Tri2 = Mesh->AppendTriangle(BottomVertices[NextIndex], TopVertices[Index], TopVertices[NextIndex]);
86   Если (Tri1 == IndexConstants::InvalidID || Tri2 == IndexConstants::InvalidID)
88     Переходит к следующей итерации — continue;
91   Вызывает ColorOverlay->SetTriangle( Tri1, UE::Geometry::FIndex3i(BottomPointColors[Index], TopPointColors[Index], BottomPointColors[NextIndex]) )
95   Вызывает ColorOverlay->SetTriangle( Tri2, UE::Geometry::FIndex3i(BottomPointColors[NextIndex], TopPointColors[Index], TopPointColors[NextIndex]) )
100   Записывает в Result.TriangleIDs[Index * 2] значение Tri1
101   Записывает в Result.TriangleIDs[Index * 2 + 1] значение Tri2
104 Возвращает Result
```

<a id="sym-314112"></a>

## PV::Visualizations::FPVEdgeMeshGenerator::FPVEdgeMeshGenerator

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/Helpers/PVSkeletonVisualizerHelpers.h, строка 29 · prototype

```
PV::Visualizations::FPVEdgeMeshGenerator::FPVEdgeMeshGenerator(UE::Geometry::FDynamicMesh3 * InMesh)
```

[Разбор связанной реализации](symbols-0315.md#sym-314110)

<a id="sym-314113"></a>

## PV::Visualizations::FPVEdgeMeshGenerator::~FPVEdgeMeshGenerator

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/Helpers/PVSkeletonVisualizerHelpers.h, строка 30 · prototype

```
PV::Visualizations::FPVEdgeMeshGenerator::~FPVEdgeMeshGenerator()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-314114"></a>

## PV::Visualizations::FPVEdgeMeshGenerator::AddToMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/Helpers/PVSkeletonVisualizerHelpers.h, строка 40 · prototype

```
FPVAppendMeshResult PV::Visualizations::FPVEdgeMeshGenerator::AddToMesh(const FTransform & InBottomTransform,const FTransform & InTopTransform,FLinearColor InBottomColor=FLinearColor::White,FLinearColor InTopColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0315.md#sym-314111)

Комментарий исходника

```
@param InBottomTransform Transform of the bottom of the edge mesh in the dynamic mesh
@param InTopTransform Transform of the top of the edge mesh in the dynamic mesh
@param InBottomColor Vertex Color to add to the bottom edge vertices, given the mesh has color overlay enabled
@param InTopColor Vertex Color to add to the top edge vertices, given the mesh has color overlay enabled

@returns FPVAppendMeshResult with all the added vertices and indices added to the InMesh
```

<a id="sym-314115"></a>

## FPVBoneSceneProxy::FPVBoneSceneProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 9 · function

```
FPVBoneSceneProxy::FPVBoneSceneProxy(const UPVBoneComponent * InComponent)
```

AST · строки 9–12

```
10 Инициализирует — : FPrimitiveSceneProxy(InComponent) , BoneComponent(InComponent)
12 Пустое тело функции.
```

<a id="sym-314116"></a>

## FPVBoneSceneProxy::GetViewRelevance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 14 · function

```
FPrimitiveViewRelevance FPVBoneSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 14–21

```
16 Объявляет — FPrimitiveViewRelevance ViewRelevance;
17 Записывает в ViewRelevance.bDrawRelevance значение IsShown(View)
18 Записывает в ViewRelevance.bDynamicRelevance значение true
19 Записывает в ViewRelevance.bSeparateTranslucency значение ViewRelevance.bNormalTranslucency = true
20 Возвращает ViewRelevance
```

<a id="sym-314117"></a>

## FPVBoneSceneProxy::GetDynamicMeshElements

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 23 · function

```
void FPVBoneSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 23–45

```
30 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
32   Если (VisibilityMap & (1 << ViewIndex))
34     Объявляет — const FSceneView* View = Views[ViewIndex];
36     Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
37       Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetDebugPDI(ViewIndex);
38       Ветка препроцессора — #else
39         Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
42     Вызывает BoneComponent->Draw(View, PDI)
```

<a id="sym-314118"></a>

## FPVBoneSceneProxy::GetTypeHash

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 47 · function

```
SIZE_T FPVBoneSceneProxy::GetTypeHash() const
```

AST · строки 47–51

```
49 Объявляет — static size_t UniquePointer;
50 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-314119"></a>

## FPVBoneSceneProxy::GetMemoryFootprint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 53 · function

```
uint32 FPVBoneSceneProxy::GetMemoryFootprint() const
```

AST · строки 53–53

```
53 Возвращает sizeof *this + GetAllocatedSize()
```

<a id="sym-314120"></a>

## FPVBoneSceneProxy::CanBeOccluded

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 55 · function

```
bool FPVBoneSceneProxy::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–58

```
57 Возвращает false
```

<a id="sym-314121"></a>

## UPVBoneComponent::UPVBoneComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 60 · function

```
UPVBoneComponent::UPVBoneComponent()
```

AST · строки 60–71

```
62 Записывает в bAutoActivate значение true
63 Записывает в bTickInEditor значение true
64 Записывает в PrimaryComponentTick.bCanEverTick значение true
65 Записывает в bUseEditorCompositing значение true
66 Вызывает SetGenerateOverlapEvents(false)
67 Вызывает SetIgnoreStreamingManagerUpdate(true)
69 Записывает в BBox значение FBox(ForceInit)
70 Записывает в Bounds значение FBoxSphereBounds(FVector::ZeroVector, FVector::OneVector, 1)
```

<a id="sym-314122"></a>

## UPVBoneComponent::InitBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 73 · function

```
void UPVBoneComponent::InitBounds()
```

AST · строки 73–76

```
75 Записывает в BBox значение FBox(ForceInit)
```

<a id="sym-314123"></a>

## UPVBoneComponent::AddBone

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 78 · function

```
void UPVBoneComponent::AddBone(const FVector & InStartPos,const FVector & InEndPos,const FLinearColor & InColor)
```

AST · строки 78–84

```
80 Вызывает Bones.Emplace(InStartPos, InEndPos, InColor)
82 Обновляет BBox операцией += с InStartPos
83 Обновляет BBox операцией += с InEndPos
```

<a id="sym-314124"></a>

## UPVBoneComponent::Draw

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 86 · function

```
void UPVBoneComponent::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

AST · строки 86–92

```
88 Перебор — for (const FPVBoneInfo& Bone : Bones)
90   Вызывает SkeletalDebugRendering::DrawWireBone(PDI,Bone.StartPos, Bone.EndPos, Bone.Color,SDPG_MAX,2)
```

<a id="sym-314125"></a>

## UPVBoneComponent::CreateSceneProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 94 · function

```
FPrimitiveSceneProxy * UPVBoneComponent::CreateSceneProxy()
```

AST · строки 94–98

```
96 Объявляет — FPVBoneSceneProxy* Proxy = new FPVBoneSceneProxy(this);
97 Возвращает Proxy
```

<a id="sym-314126"></a>

## UPVBoneComponent::CalcBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 100 · function

```
FBoxSphereBounds UPVBoneComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 100–103

```
102 Возвращает FBoxSphereBounds(BBox).TransformBy(LocalToWorld)
```

<a id="sym-314127"></a>

## UPVBoneComponent::SetCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 105 · function

```
void UPVBoneComponent::SetCollection(const FManagedArrayCollection * const InSkeletonCollection)
```

AST · строки 105–128

```
107 Если (InSkeletonCollection == nullptr)
109   Завершает вызов без значения
112 Вызывает Bones.Empty()
113 Вызывает InitBounds()
115 Объявляет — const PV::Facades::FBoneFacade BoneFacade = PV::Facades::FBoneFacade(*InSkeletonCollection);
116 Объявляет — TArray<PV::Facades::FBoneNode> BoneNodes = BoneFacade.GetBoneDataFromCollection();
118 Цикл — for (int i=0; i < BoneNodes.Num(); i++)
120   Объявляет — PV::Facades::FBoneNode* ParentNode = BoneNodes.FindByPredicate([&](const PV::Facades::FBoneNode& BoneNode) { return BoneNode.BoneIndex == BoneNodes[i].ParentBoneIndex; });
125   Объявляет — FVector StartPos = ParentNode ? ParentNode->AbsolutePosition : BoneNodes[i].AbsolutePosition;
126   Вызывает AddBone(StartPos,BoneNodes[i].AbsolutePosition, SkeletalDebugRendering::GetSemiRandomColorForBone(i))
```

<a id="sym-314128"></a>

## UPVBoneComponent::SetCollection::__anon017b67d90102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 121 · function

```
UPVBoneComponent::SetCollection::__anon017b67d90102(const PV::Facades::FBoneNode& BoneNode)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [&]
122 Возвращает BoneNode.BoneIndex == BoneNodes[i].ParentBoneIndex
```

<a id="sym-314129"></a>

## UPVBoneComponent::GetBoneCount

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.cpp, строка 130 · function

```
int UPVBoneComponent::GetBoneCount()
```

Возвращает результат Bones.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает Bones.Num()
```

<a id="sym-314130"></a>

## FPVBoneSceneProxy::FPVBoneSceneProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 18 · prototype

```
FPVBoneSceneProxy::FPVBoneSceneProxy(const UPVBoneComponent * InComponent)
```

[Разбор связанной реализации](symbols-0315.md#sym-314115)

<a id="sym-314131"></a>

## FPVBoneSceneProxy::GetViewRelevance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 20 · prototype

```
FPrimitiveViewRelevance FPVBoneSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314116)

<a id="sym-314132"></a>

## FPVBoneSceneProxy::GetDynamicMeshElements

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 21 · prototype

```
void FPVBoneSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314117)

<a id="sym-314133"></a>

## FPVBoneSceneProxy::GetTypeHash

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 28 · prototype

```
SIZE_T FPVBoneSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314118)

<a id="sym-314134"></a>

## FPVBoneSceneProxy::GetMemoryFootprint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 29 · prototype

```
uint32 FPVBoneSceneProxy::GetMemoryFootprint(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-314135"></a>

## FPVBoneSceneProxy::CanBeOccluded

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 31 · prototype

```
bool FPVBoneSceneProxy::CanBeOccluded() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314120)

<a id="sym-314136"></a>

## UPVBoneComponent::UPVBoneComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 52 · prototype

```
UPVBoneComponent::UPVBoneComponent()
```

[Разбор связанной реализации](symbols-0315.md#sym-314121)

<a id="sym-314137"></a>

## UPVBoneComponent::InitBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 54 · prototype

```
void UPVBoneComponent::InitBounds()
```

[Разбор связанной реализации](symbols-0315.md#sym-314122)

<a id="sym-314138"></a>

## UPVBoneComponent::AddBone

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 55 · prototype

```
void UPVBoneComponent::AddBone(const FVector & InStartPos,const FVector & InEndPos,const FLinearColor & InColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0315.md#sym-314123)

<a id="sym-314139"></a>

## UPVBoneComponent::Draw

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 57 · prototype

```
void UPVBoneComponent::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314124)

<a id="sym-314140"></a>

## UPVBoneComponent::CreateSceneProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 59 · prototype

```
FPrimitiveSceneProxy * UPVBoneComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0315.md#sym-314125)

<a id="sym-314141"></a>

## UPVBoneComponent::CalcBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 60 · prototype

```
FBoxSphereBounds UPVBoneComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314126)

<a id="sym-314142"></a>

## UPVBoneComponent::SetCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 62 · prototype

```
void UPVBoneComponent::SetCollection(const FManagedArrayCollection * const InSkeletonCollection)
```

[Разбор связанной реализации](symbols-0315.md#sym-314127)

<a id="sym-314143"></a>

## UPVBoneComponent::GetBoneCount

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVBoneComponent.h, строка 63 · prototype

```
int UPVBoneComponent::GetBoneCount()
```

[Разбор связанной реализации](symbols-0315.md#sym-314129)

<a id="sym-314144"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 65 · prototype

```
DEFINE_LOG_CATEGORY(LogProceduralVegetationDataVisualization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-314145"></a>

## FPVDataVisualization::FPVDataVisualization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 67 · function

```
FPVDataVisualization::FPVDataVisualization()
```

Передаёт управление RegisterVisualizations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает RegisterVisualizations()
```

<a id="sym-314146"></a>

## FPVDataVisualization::RegisterVisualizations

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 72 · function

```
void FPVDataVisualization::RegisterVisualizations()
```

AST · строки 72–88

```
74 Вызывает RenderMap.Add(EPVRenderType::PointData, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::SkeletonRenderer))
75 Вызывает RenderMap.Add(EPVRenderType::Mesh, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::MeshRenderer))
76 Вызывает RenderMap.Add(EPVRenderType::Foliage, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::FoliageRenderer))
77 Вызывает RenderMap.Add(EPVRenderType::Bones, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::BonesRenderer))
78 Вызывает RenderMap.Add(EPVRenderType::FoliageGrid, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::FoliageGridRenderer))
79 Вызывает RenderMap.Add(EPVRenderType::FoliageAttachments, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::FoliageAttachmentPointsRenderer))
80 Вызывает RenderMap.Add(EPVRenderType::Seed, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::SeedRenderer))
81 Вызывает RenderMap.Add(EPVRenderType::Leaf, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::GrowerLeavesRenderer))
83 Вызывает RenderMap.Add(EPVRenderType::Textures, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::TexturesRenderer))
84 Вызывает RenderMap.Add(EPVRenderType::GrafterGrid, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::GrafterPaletteGridRenderer))
85 Вызывает RenderMap.Add(EPVRenderType::PlantProfile, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::PlantProfileRenderer))
87 Вызывает RenderMap.Add(EPVRenderType::BoundingBoxOnly, FPVRenderCallback::CreateRaw(this, &FPVDataVisualization::SetupBoundingBoxOnly))
```

<a id="sym-314147"></a>

## FPVDataVisualization::ExecuteDebugDisplay

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 90 · function

```
void FPVDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

AST · строки 90–94

```
93 Завершает вызов без значения
```

<a id="sym-314148"></a>

## FPVDataVisualization::GetViewportSetupFunc

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 96 · function

```
FPCGSetupSceneFunc FPVDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

AST с фрагментами · строки 96–209

```
98 Возвращает [this, WeakData=TWeakObjectPtr<const UPVData>(Cast<UPVData>(Data)), WeakSettings = TWeakObjectPtr<const UPCGSettingsInterface>(SettingsInterface)]( FPCGSceneSetupParams& InOutParams) { const IPVRenderSettings* RenderSettings = nullptr; if (WeakSettings.IsValid() && WeakSettings->Implements<UPVRenderSettings>()) { RenderSettings = Cast<IPVRenderSettings>(WeakSettings); } check(InOutParams.Scene) if (!WeakData.IsValid() || RenderSettings == nullptr) { UE_LOGF(LogProceduralVegetationDataVisualization, Error, "Failed to setup data viewport, the data was lost or invalid."); return; } InOutParams.Scene->SetFloorVisibility(true); InOutParams.Scene->SetFloorOffset(1.0f); InOutParams.EditorViewportClient->OverrideNearClipPlane(0.001f); // Reapply view mode settings as for some reason SetFloorVisibility changes EngineFlags InOutParams.EditorViewportClient->SetViewMode(InOutParams.EditorViewportClient->GetViewMode()); InOutParams.EditorViewportClient->SetRealtime(true); if (const auto ViewportWidget = StaticCastSharedPtr<SPVEditorViewport>(InOutParams.EditorViewportClient->GetEditorViewportWidget())) { const ELevelViewportType PreferredViewportType = RenderSettings->GetPreferredViewportType(); InOutParams.PreferredViewportType = PreferredViewportType != ELevelViewportType::LVT_None ? TOptional<ELevelViewportType>(PreferredViewportType) : ViewportWidget->OverriddenViewportType; if (PreferredViewportType != ELevelViewportType::LVT_None && !ViewportWidget->OverriddenViewportType.IsSet()) { ViewportWidget->OverriddenViewportType = InOutParams.EditorViewportClient->ViewportType; } else if (PreferredViewportType == ELevelViewportType::LVT_None) { ViewportWidget->OverriddenViewportType.Reset(); } } if (InOutParams.Scene->IsEnvironmentEnabled()) { InOutParams.Scene->HandleToggleEnvironment(); } if (!InOutParams.Scene->IsPostProcessingEnabled()) { InOutParams.Scene->HandleTogglePostProcessing(); } InOutParams.Scene->GetLineBatcher()->Flush(); FBoxSphereBounds Bounds(ForceInit); const bool bIsCollectionRenderingEnabled = RenderSettings->IsCollectionRenderingEnabled(); const bool bIsVisualizationCollectionsRenderingEnabled = RenderSettings->IsVisualizationCollectionsRenderingEnabled(); if (bIsCollectionRenderingEnabled || bIsVisualizationCollectionsRenderingEnabled) { for (const EPVRenderType& RenderType : RenderSettings->GetCurrentRenderTypes()) { const FPVRenderCallback* RenderCallback = RenderMap.Find(RenderType); if (!ensure(RenderCallback != nullptr)) { continue; } if (bIsCollectionRenderingEnabled) { RenderCallback->Execute(WeakData.Get(), WeakData->GetCollection(), InOutParams, Bounds, WeakSettings.Get()); } if (bIsVisualizationCollectionsRenderingEnabled) { for (const FPVVisualizationCollection& VisualizationCollection : WeakData->GetVisualizationCollections()) { RenderCallback->Execute(WeakData.Get(), VisualizationCollection.Collection, InOutParams, Bounds, WeakSettings.Get()); } } } } for (const auto& [MeshObject, Transform] : RenderSettings->GetViewportObjects()) { if (UStaticMesh* Mesh = Cast<UStaticMesh>(MeshObject)) { TObjectPtr<UStaticMeshComponent> StaticMeshComponent = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient); StaticMeshComponent->SetStaticMesh(Mesh); StaticMeshComponent->UpdateBounds(); InOutParams.ManagedResources.Add(StaticMeshComponent); InOutParams.Scene->AddComponent(StaticMeshComponent, Transform); } } if (PV::Utilities::DebugModeEnabled() && RenderSettings->IsDebug()) { FPVDebugVisualizer::DrawDebugVisualizations(WeakData->GetDebugSettings().VisualizationSettings, WeakData->GetCollection(), InOutParams); FPVDebugVisualizer::DrawDebugParams(WeakData->GetDebugSettings().ParamDebugVisualizationSettings, WeakData->GetDebugSettings().bAutoFocusLoopDebug, InOutParams); } for (const FPVVisualizationCollection& VisualizationCollection : WeakData->GetVisualizationCollections()) { FPVDebugVisualizer::DrawDebugVisualizations(VisualizationCollection.VisualizationSettings, VisualizationCollection.Collection, InOutParams); } InOutParams.FocusBounds = FBoxSphereBounds(Bounds.Origin, Bounds.BoxExtent, Bounds.SphereRadius); }
```

<a id="sym-314149"></a>

## FPVDataVisualization::GetViewportSetupFunc::__anon68dec00e0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 100 · function

```
FPVDataVisualization::GetViewportSetupFunc::__anon68dec00e0102( FPCGSceneSetupParams& InOutParams)
```

Лямбда AST с фрагментами · строки 100–208

```
98 Захват лямбды — [this, WeakData=TWeakObjectPtr<const UPVData>(Cast<UPVData>(Data)), WeakSettings = TWeakObjectPtr<const UPCGSettingsInterface>(SettingsInterface)]
101 Объявляет — const IPVRenderSettings* RenderSettings = nullptr;
103 Если (WeakSettings.IsValid() && WeakSettings->Implements<UPVRenderSettings>())
105   Записывает в RenderSettings значение Cast<IPVRenderSettings>(WeakSettings)
108 Вызывает check(InOutParams.Scene)
110 Если (!WeakData.IsValid() || RenderSettings == nullptr)
112   Вызывает UE_LOGF(LogProceduralVegetationDataVisualization, Error, "Failed to setup data viewport, the data was lost or invalid.")
113   Завершает вызов без значения
116 Вызывает InOutParams.Scene->SetFloorVisibility(true)
117 Вызывает InOutParams.Scene->SetFloorOffset(1.0f)
119 Вызывает InOutParams.EditorViewportClient->OverrideNearClipPlane(0.001f)
122 Вызывает InOutParams.EditorViewportClient->SetViewMode(InOutParams.EditorViewportClient->GetViewMode())
123 Вызывает InOutParams.EditorViewportClient->SetRealtime(true)
125 Если (const auto ViewportWidget = StaticCastSharedPtr<SPVEditorViewport>(InOutParams.EditorViewportClient->GetEditorViewportWidget()))
127   Объявляет — const ELevelViewportType PreferredViewportType = RenderSettings->GetPreferredViewportType();
128   Записывает в InOutParams.PreferredViewportType значение PreferredViewportType != ELevelViewportType::LVT_None ? TOptional<ELevelViewportType>(PreferredViewportType) : ViewportWidget->OverriddenViewportType
132   Если (PreferredViewportType != ELevelViewportType::LVT_None && !ViewportWidget->OverriddenViewportType.IsSet())
134     Записывает в ViewportWidget->OverriddenViewportType значение InOutParams.EditorViewportClient->ViewportType
136   Иначе
136     Если (PreferredViewportType == ELevelViewportType::LVT_None)
138       Вызывает ViewportWidget->OverriddenViewportType.Reset()
142 Если (InOutParams.Scene->IsEnvironmentEnabled())
144   Вызывает InOutParams.Scene->HandleToggleEnvironment()
146 Если (!InOutParams.Scene->IsPostProcessingEnabled())
148   Вызывает InOutParams.Scene->HandleTogglePostProcessing()
151 Вызывает InOutParams.Scene->GetLineBatcher()->Flush()
153 Объявляет — FBoxSphereBounds Bounds(ForceInit);
155 Объявляет — const bool bIsCollectionRenderingEnabled = RenderSettings->IsCollectionRenderingEnabled();
156 Объявляет — const bool bIsVisualizationCollectionsRenderingEnabled = RenderSettings->IsVisualizationCollectionsRenderingEnabled();
158 Если (bIsCollectionRenderingEnabled || bIsVisualizationCollectionsRenderingEnabled)
160   Перебор — for (const EPVRenderType& RenderType : RenderSettings->GetCurrentRenderTypes())
162     Объявляет — const FPVRenderCallback* RenderCallback = RenderMap.Find(RenderType);
163     Если (!ensure(RenderCallback != nullptr))
165       Переходит к следующей итерации — continue;
168     Если (bIsCollectionRenderingEnabled)
170       Вызывает RenderCallback->Execute(WeakData.Get(), WeakData->GetCollection(), InOutParams, Bounds, WeakSettings.Get())
173     Если (bIsVisualizationCollectionsRenderingEnabled)
175       Перебор — for (const FPVVisualizationCollection& VisualizationCollection : WeakData->GetVisualizationCollections())
177         Вызывает RenderCallback->Execute(WeakData.Get(), VisualizationCollection.Collection, InOutParams, Bounds, WeakSettings.Get())
183 Перебор — for (const auto& [MeshObject, Transform] : RenderSettings->GetViewportObjects())
185   Если (UStaticMesh* Mesh = Cast<UStaticMesh>(MeshObject))
187     Объявляет — TObjectPtr<UStaticMeshComponent> StaticMeshComponent = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
188     Вызывает StaticMeshComponent->SetStaticMesh(Mesh)
189     Вызывает StaticMeshComponent->UpdateBounds()
191     Вызывает InOutParams.ManagedResources.Add(StaticMeshComponent)
192     Вызывает InOutParams.Scene->AddComponent(StaticMeshComponent, Transform)
196 Если (PV::Utilities::DebugModeEnabled() && RenderSettings->IsDebug())
198   Вызывает FPVDebugVisualizer::DrawDebugVisualizations(WeakData->GetDebugSettings().VisualizationSettings, WeakData->GetCollection(), InOutParams)
199   Вызывает FPVDebugVisualizer::DrawDebugParams(WeakData->GetDebugSettings().ParamDebugVisualizationSettings, WeakData->GetDebugSettings().bAutoFocusLoopDebug, InOutParams)
202 Перебор — for (const FPVVisualizationCollection& VisualizationCollection : WeakData->GetVisualizationCollections())
204   Вызывает FPVDebugVisualizer::DrawDebugVisualizations(VisualizationCollection.VisualizationSettings, VisualizationCollection.Collection, InOutParams)
207 Записывает в InOutParams.FocusBounds значение FBoxSphereBounds(Bounds.Origin, Bounds.BoxExtent, Bounds.SphereRadius)
```

<a id="sym-314150"></a>

## FPVDataVisualization::MeshRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 211 · function

```
void FPVDataVisualization::MeshRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 211–246

```
214 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVDataVisualization::MeshRenderer)
216 Объявляет — TArray<UMaterialInterface*> Materials;
218 Если (InCollection.HasAttribute("MaterialPath", FGeometryCollection::MaterialGroup))
220   Объявляет — const TManagedArray<FString>& MaterialPaths = InCollection.GetAttribute<FString>("MaterialPath", FGeometryCollection::MaterialGroup);
221   Перебор — for (const FString& MaterialPath : MaterialPaths.GetConstArray())
223     Вызывает Materials.Add(LoadObject<UMaterialInterface>(nullptr, MaterialPath, {}, LOAD_NoWarn | LOAD_Quiet))
227 Объявляет — UE::Geometry::FGeometryCollectionToDynamicMeshes Converter;
228 Вызывает Converter.Init(InCollection, {})
229 Перебор — for (const auto& MeshInfo : Converter.Meshes)
231   Объявляет — FDynamicMesh3* DynamicMesh = MeshInfo.Mesh.Get();
232   Если (DynamicMesh->VertexCount())
234     Объявляет — TObjectPtr<UDynamicMeshComponent> DynamicMeshComponent = NewObject<UDynamicMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
235     Вызывает DynamicMeshComponent->SetMesh(MoveTemp(*DynamicMesh))
236     Вызывает DynamicMeshComponent->SetTangentsType(EDynamicMeshComponentTangentsMode::AutoCalculated)
237     Вызывает DynamicMeshComponent->ConfigureMaterialSet(Materials)
238     Вызывает DynamicMeshComponent->UpdateBounds()
240     Вызывает InOutParams.ManagedResources.Add(DynamicMeshComponent)
241     Вызывает InOutParams.Scene->AddComponent(DynamicMeshComponent, FTransform::Identity)
243     Записывает в OutBounds значение OutBounds + DynamicMeshComponent->CalcLocalBounds()
```

<a id="sym-314151"></a>

## FPVDataVisualization::SkeletonRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 248 · function

```
void FPVDataVisualization::SkeletonRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 248–279

```
251 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVDataVisualization::SkeletonRenderer)
253 Если (!PV::Utilities::IsValidGrowthData(InCollection))
255   Завершает вызов без значения
258 Объявляет — const TObjectPtr<UPVSkeletonVisualizerComponent> VisualizerComponent = NewObject<UPVSkeletonVisualizerComponent>( GetTransientPackage(), NAME_None, RF_Transient);
262 Вызывает InOutParams.ManagedResources.Add(VisualizerComponent)
263 Вызывает InOutParams.Scene->AddComponent(VisualizerComponent, FTransform::Identity)
264 Вызывает InOutParams.ManagedResources.Add(VisualizerComponent->GetDynamicMeshComponent())
265 Вызывает InOutParams.Scene->AddComponent(VisualizerComponent->GetDynamicMeshComponent(), FTransform::Identity)
266 Вызывает InOutParams.ManagedResources.Add(VisualizerComponent->GetPointMeshInstancerComponent())
267 Вызывает InOutParams.Scene->AddComponent(VisualizerComponent->GetPointMeshInstancerComponent(), FTransform::Identity)
270 Вызывает VisualizerComponent->SetCollection(&InCollection)
271 Вызывает VisualizerComponent->UpdateBounds()
273 Объявляет — const TSharedPtr<SPVEditorViewport> ViewportWidget = StaticCastSharedPtr<SPVEditorViewport>( InOutParams.EditorViewportClient->GetEditorViewportWidget());
276 Вызывает ViewportWidget->SetSkeletonVisualizerComponent(VisualizerComponent)
278 Записывает в OutBounds значение OutBounds + VisualizerComponent->CalcLocalBounds()
```

<a id="sym-314152"></a>

## FPVDataVisualization::FoliageRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 281 · function

```
void FPVDataVisualization::FoliageRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 281–388

```
284 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVDataVisualization::FoliageRenderer)
286 Объявляет — PV::Facades::FFoliageFacade FoliageFacade(InCollection);
287 Объявляет — const int32 NumInstances = FoliageFacade.NumFoliageEntries();
288 Если (NumInstances <= 0)
290   Завершает вызов без значения
293 Объявляет — auto OnComponentCreated = [&InOutParams](UMeshComponent* InInstancedComponent) { InOutParams.ManagedResources.Add(InInstancedComponent); InOutParams.Scene->AddComponent(InInstancedComponent, FTransform::Identity); };
299 Объявляет — TMap<FString, TObjectPtr<UMeshComponent>> InstancedComponentMap;
300 Вызывает InstancedComponentMap.Reserve(FoliageFacade.NumFoliageInfo())
302 Цикл — for (int32 FoliageNameIndex = 0; FoliageNameIndex < FoliageFacade.NumFoliageInfo(); ++FoliageNameIndex)
304   Объявляет — const FPVFoliageInfo FoliageInfo = FoliageFacade.GetFoliageInfo(FoliageNameIndex);
305   Объявляет — const FString FoliageName = FoliageInfo.Mesh.ToString();
306   Объявляет — const FSoftObjectPath MeshPath(FoliageName);
308   Объявляет — UStaticMesh* StaticFoliageMesh = PV::Utilities::PackageExists(MeshPath.GetLongPackageName(), UStaticMesh::StaticClass()) ? LoadObject<UStaticMesh>(nullptr, *FoliageName, {}, LOAD_NoWarn | LOAD_Quiet) : nullptr;
311   Объявляет — USkeletalMesh* SkeletalFoliageMesh = PV::Utilities::PackageExists(MeshPath.GetLongPackageName(), USkeletalMesh::StaticClass()) ? LoadObject<USkeletalMesh>(nullptr, *FoliageName, {}, LOAD_NoWarn | LOAD_Quiet) : nullptr;
315   Если (StaticFoliageMesh)
317     Объявляет — UPackage* ParentPackage = GetTransientPackage();
318     Объявляет — const FName ObjectName = MakeUniqueObjectName(ParentPackage, UInstancedStaticMeshComponent::StaticClass(), StaticFoliageMesh->GetFName());
319     Объявляет — UInstancedStaticMeshComponent* InstancedComponent = NewObject<UInstancedStaticMeshComponent>(ParentPackage, ObjectName);
320     Вызывает InstancedComponent->SetStaticMesh(StaticFoliageMesh)
321     Вызывает InstancedComponentMap.Add(FoliageName, InstancedComponent)
322     Вызывает OnComponentCreated(InstancedComponent)
324   Иначе
324     Если (SkeletalFoliageMesh)
326       Если (!SkeletalFoliageMesh->NaniteSettings.bEnabled)
328         Записывает в SkeletalFoliageMesh->NaniteSettings.bEnabled значение true
329         Вызывает SkeletalFoliageMesh->Build()
330         Вызывает SkeletalFoliageMesh->MarkPackageDirty()
331         Вызывает UE_LOGF(LogProceduralVegetationDataVisualization, Warning, "Enabling Nanite for the Skeletal Mesh {%ls}, its required for InstancedSkinnedMeshComponent", *FoliageName)
334       Объявляет — UPackage* ParentPackage = GetTransientPackage();
335       Объявляет — const FName ObjectName = MakeUniqueObjectName(ParentPackage, UInstancedSkinnedMeshComponent::StaticClass(), SkeletalFoliageMesh->GetFName());
336       Объявляет — UInstancedSkinnedMeshComponent* InstancedComponent = NewObject<UInstancedSkinnedMeshComponent>(ParentPackage, ObjectName);
337       Вызывает InstancedComponent->SetSkinnedAssetAndUpdate(SkeletalFoliageMesh)
338       Вызывает InstancedComponentMap.Add(FoliageName, InstancedComponent)
339       Вызывает OnComponentCreated(InstancedComponent)
343 Объявляет — TMap<FString, TArray<FTransform>> InstanceTransformsMap;
344 Вызывает InstanceTransformsMap.Reserve(NumInstances)
346 Цикл — for (int32 Id = 0; Id < NumInstances; Id++)
348   Объявляет — const PV::Facades::FFoliageEntryData FoliageEntry = FoliageFacade.GetFoliageEntry(Id);
349   Объявляет — const FPVFoliageInfo FoliageInfo = FoliageFacade.GetFoliageInfo(FoliageEntry.NameId);
350   Объявляет — const FString FoliageName = FoliageInfo.Mesh.ToString();
351   Объявляет — const FTransform Transform = FoliageFacade.GetFoliageTransform(Id);
353   Вызывает InstanceTransformsMap.FindOrAdd(FoliageName).Add(Transform)
356 Перебор — for (const auto& [FoliageName, Transforms] : InstanceTransformsMap)
358   Если (Transforms.Num() <= 0)
360     Переходит к следующей итерации — continue;
363   Объявляет — auto* InstancedComponent = InstancedComponentMap.Find(FoliageName);
364   Если (!InstancedComponent)
366     Переходит к следующей итерации — continue;
369   Если (TObjectPtr<UInstancedStaticMeshComponent> StaticMeshInstancedComponent = Cast<UInstancedStaticMeshComponent>(*InstancedComponent))
371     Вызывает StaticMeshInstancedComponent->AddInstances(Transforms, false)
373   Иначе
373     Если (TObjectPtr<UInstancedSkinnedMeshComponent> SkinnedInstancedComponent = Cast<UInstancedSkinnedMeshComponent>(*InstancedComponent))
375       Объявляет — TArray<int32> BankIndices;
376       Вызывает BankIndices.SetNum(Transforms.Num())
377       Вызывает SkinnedInstancedComponent->AddInstances(Transforms, BankIndices, false)
381 Объявляет — const TSharedPtr<SPVEditorViewport> ViewportWidget = StaticCastSharedPtr<SPVEditorViewport>( InOutParams.EditorViewportClient->GetEditorViewportWidget());
383 Перебор — for (const auto& [FoliageName, Component] : InstancedComponentMap)
385   Вызывает ViewportWidget->AddInstancedFoliageComponent(Component)
386   Записывает в OutBounds значение OutBounds + Component->CalcLocalBounds()
```

<a id="sym-314153"></a>

## FPVDataVisualization::FoliageRenderer::__anon68dec00e0202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 294 · function

```
FPVDataVisualization::FoliageRenderer::__anon68dec00e0202(UMeshComponent* InInstancedComponent)
```

Лямбда AST · строки 294–297

```
293 Захват лямбды — [&InOutParams]
295 Вызывает InOutParams.ManagedResources.Add(InInstancedComponent)
296 Вызывает InOutParams.Scene->AddComponent(InInstancedComponent, FTransform::Identity)
```

<a id="sym-314154"></a>

## FPVDataVisualization::BonesRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 390 · function

```
void FPVDataVisualization::BonesRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 390–421

```
393 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVDataVisualization::BonesRenderer)
395 Объявляет — const TObjectPtr<UPVBoneComponent> BoneComponent = NewObject<UPVBoneComponent>( GetTransientPackage(), NAME_None, RF_Transient);
397 Вызывает BoneComponent->SetCollection(&InCollection)
398 Вызывает BoneComponent->UpdateBounds()
400 Вызывает InOutParams.ManagedResources.Add(BoneComponent)
401 Вызывает InOutParams.Scene->AddComponent(BoneComponent, FTransform::Identity)
403 Объявляет — FString InTextToDraw = FString::Format(TEXT("{0} Bones"),{BoneComponent->GetBoneCount()});
404 Объявляет — const FVector3f& Pos = FVector3f::ForwardVector * 100;
406 Вызывает DrawDebugString(BoneComponent->GetWorld(), FVector::Zero(), InTextToDraw)
408 Объявляет — TObjectPtr<UTextRenderComponent> Component = NewObject<UTextRenderComponent>(GetTransientPackage(), NAME_None, RF_Transient);
409 Вызывает Component->SetText(FText::FromString(InTextToDraw))
410 Вызывает Component->SetTextRenderColor(FColor::Blue)
411 Вызывает Component->SetWorldSize(40)
412 Вызывает Component->SetGenerateOverlapEvents(false)
414 Вызывает InOutParams.ManagedResources.Add(Component)
415 Объявляет — FTransform TextTransform = FTransform(FVector(Pos.X, Pos.Y, Pos.Z));
416 Объявляет — FRotator TextRotator = FRotator(0,90,0);
417 Вызывает TextTransform.SetRotation(TextRotator.Quaternion())
418 Вызывает InOutParams.Scene->AddComponent(Component, TextTransform)
420 Записывает в OutBounds значение OutBounds + BoneComponent->CalcLocalBounds()
```

<a id="sym-314155"></a>

## GetMeshTrisAndVerts

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 423 · function

```
TPair<int32,int32> GetMeshTrisAndVerts(const UObject * FoliageObject)
```

AST · строки 423–442

```
425 Объявляет — int32 NumTriangles = 0;
426 Объявляет — int32 NumVertices = 0;
427 Если (const UStaticMesh* StaticFoliageMesh = Cast<UStaticMesh>(FoliageObject))
429   Записывает в NumTriangles значение StaticFoliageMesh->GetNumTriangles(0)
430   Записывает в NumVertices значение StaticFoliageMesh->GetNumVertices(0)
432 Иначе
432   Если (const USkeletalMesh* SkeletalFoliageMesh = Cast<USkeletalMesh>(FoliageObject))
434     Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = SkeletalFoliageMesh->GetResourceForRendering();
435     Если (SkelMeshRenderData && SkelMeshRenderData->LODRenderData.Num() > 0)
437       Записывает в NumTriangles значение SkelMeshRenderData->LODRenderData[0].GetTotalFaces()
438       Записывает в NumVertices значение SkelMeshRenderData->LODRenderData[0].GetNumVertices()
441 Возвращает {NumTriangles, NumVertices}
```

<a id="sym-314156"></a>

## FPVDataVisualization::FoliageGridRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 444 · function

```
void FPVDataVisualization::FoliageGridRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 444–634

```
447 Объявляет — const PV::Facades::FFoliageFacade FoliageFacade(InCollection);
449 Объявляет — const TArray<FPVFoliageInfo> FoliageInfos = FoliageFacade.GetFoliageInfos();
451 Объявляет — FBox MaxFoliageBounds(ForceInit);
452 Объявляет — int32 ValidFoliageEntries = 0;
454 Объявляет — static const auto GetMeshBounds = [](auto* Mesh) -> FBox { return Mesh ? Mesh->GetBounds().GetBox() : FBox(ForceInit); };
459 Объявляет — const auto AddComponentToScene = [&](USceneComponent* ComponentRef, const FTransform& Transform, const bool UpdateBounds = true) { InOutParams.ManagedResources.Add(ComponentRef); InOutParams.Scene->AddComponent(ComponentRef, Transform); if (UpdateBounds) { ComponentRef->UpdateBounds(); OutBounds = OutBounds + ComponentRef->CalcBounds(Transform); } };
471 Перебор — for (const FPVFoliageInfo& Info : FoliageInfos)
473   Если (UObject* FoliageMesh = LoadObject<UObject>(nullptr, *Info.Mesh.ToString(), {}, LOAD_NoWarn | LOAD_Quiet))
475     Объявляет — FBox Bounds = GetMeshBounds(Cast<UStaticMesh>(FoliageMesh));
476     Если (!Bounds.IsValid)
478       Записывает в Bounds значение GetMeshBounds(Cast<USkeletalMesh>(FoliageMesh))
480     Записывает в MaxFoliageBounds значение Bounds.IsValid && Bounds.GetVolume() > MaxFoliageBounds.GetVolume() ? Bounds : MaxFoliageBounds
481     Операция — ValidFoliageEntries++
485 Если (ValidFoliageEntries == 0)
487   Завершает вызов без значения
490 Объявляет — const int32 GridSize = FMath::CeilToInt(FMath::Sqrt(static_cast<float>(ValidFoliageEntries)));
492 Объявляет — constexpr float CellPadding = 100.0f;
493 Объявляет — constexpr int32 MaxCharsPerLine = 25;
494 Объявляет — constexpr float CharAspectRatio = 0.6f;
495 Объявляет — constexpr int32 NumAttrLines = 9;
496 Объявляет — const float CellSize = MaxFoliageBounds.GetSize().GetMax() + CellPadding;
497 Объявляет — const float TextWorldSize = CellSize / (MaxCharsPerLine * CharAspectRatio);
498 Объявляет — const float TextGap = TextWorldSize * 1.0f;
499 Объявляет — const float AttrTextHeight = TextWorldSize * NumAttrLines;
500 Объявляет — const float MaxMeshHeight = MaxFoliageBounds.GetSize().Z;
504 Объявляет — const float CellOffsetZ = -MaxFoliageBounds.Min.Z + AttrTextHeight + 2.0f * TextGap;
507 Объявляет — const float MeshZoneBottomZ = AttrTextHeight + 2.0f * TextGap;
509 Объявляет — UStaticMesh* TextBackgroundMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Plane"));
510 Объявляет — UMaterial* BackgroundMat = LoadObject<UMaterial>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/TextBackgroundMat.TextBackgroundMat"));
511 Объявляет — UMaterialInterface* TextMat = LoadObject<UMaterialInterface>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/GridVisualizationTextMaterial_Inst.GridVisualizationTextMaterial_Inst"));
513 Объявляет — const float StartX = -(GridSize - 1) * CellSize / 2.0f;
514 Объявляет — const float StartY = -(GridSize - 1) * CellSize / 2.0f;
516 Объявляет — static const auto WrapText = [](const FString& InText, const int32 MaxChars) -> FString { if (InText.Len() <= MaxChars) { return InText; } FString Result; for (int32 Start = 0; Start < InText.Len(); Start += MaxChars) { if (!Result.IsEmpty()) { Result += TEXT("\n"); } Result += InText.Mid(Start, MaxChars); } return Result; };
534 Объявляет — const auto AddTextLabel = [&](const FString& Text, const FVector& BaseRefPos, const bool bAboveMesh) { UTextRenderComponent* TextComponent = NewObject<UTextRenderComponent>(GetTransientPackage(), NAME_None, RF_Transient); TextComponent->SetMaterial(0, TextMat); TextComponent->SetText(FText::FromString(Text)); TextComponent->SetTextRenderColor(FColor::Black); TextComponent->SetWorldSize(TextWorldSize); TextComponent->SetVerticalAlignment(EVRTA_TextTop); TextComponent->SetGenerateOverlapEvents(false); FBoxSphereBounds TextBounds = TextComponent->CalcLocalBounds(); const float TextHeight = 2.0f * TextBounds.BoxExtent.Z; const FVector Anchor = bAboveMesh ? BaseRefPos + FVector(0.0f, 0.0f, TextHeight) : BaseRefPos; const FVector TextPos = Anchor + TextBounds.BoxExtent.Y * FVector::BackwardVector; AddComponentToScene(TextComponent, FTransform(FRotator(0, 90, 0), TextPos), false); TextBounds = TextBounds.TransformBy(TextComponent->GetComponentTransform()); if (TextBackgroundMesh && BackgroundMat) { UStaticMeshComponent* BgMesh = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient); BgMesh->SetStaticMesh(TextBackgroundMesh); BgMesh->SetMaterial(0, BackgroundMat); AddComponentToScene( BgMesh, FTransform( FRotator(0, 0, 90), TextBounds.Origin + FVector::LeftVector * 0.01f, FVector(TextBounds.BoxExtent.X / 40.0f, TextBounds.BoxExtent.Z / 40.0f, 1) ), false ); } };
573 Объявляет — int32 FoliageIndex = 0;
574 Перебор — for (const FPVFoliageInfo& Info : FoliageInfos)
576   Объявляет — UObject* FoliageObject = LoadObject<UObject>(nullptr, *Info.Mesh.ToString(), {}, LOAD_NoWarn | LOAD_Quiet);
577   Если (!FoliageObject)
579     Переходит к следующей итерации — continue;
582   Объявляет — const int32 Col = FoliageIndex % GridSize;
583   Объявляет — const int32 Row = FoliageIndex / GridSize;
586   Объявляет — const FVector CellCenter(StartX + Col * CellSize, StartY + Row * CellSize, CellOffsetZ);
590   Объявляет — FBox IndividualBounds = GetMeshBounds(Cast<UStaticMesh>(FoliageObject));
591   Если (!IndividualBounds.IsValid)
593     Записывает в IndividualBounds значение GetMeshBounds(Cast<USkeletalMesh>(FoliageObject))
596   Объявляет — const float MeshHeight = IndividualBounds.GetSize().Z;
597   Объявляет — const float CenteringOffset = (MaxMeshHeight - MeshHeight) / 2.0f;
599   Объявляет — const float MeshPivotZ = MeshZoneBottomZ + CenteringOffset - IndividualBounds.Min.Z;
600   Объявляет — const FVector MeshPosition(CellCenter.X, CellCenter.Y, MeshPivotZ);
602   Если (UStaticMesh* StaticFoliageMesh = Cast<UStaticMesh>(FoliageObject))
604     Объявляет — UStaticMeshComponent* MeshComponent = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
605     Вызывает MeshComponent->SetStaticMesh(StaticFoliageMesh)
606     Вызывает AddComponentToScene(MeshComponent, FTransform(MeshPosition))
608   Иначе
608     Если (USkeletalMesh* SkeletalFoliageMesh = Cast<USkeletalMesh>(FoliageObject))
610       Объявляет — USkeletalMeshComponent* MeshComponent = NewObject<USkeletalMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
611       Вызывает MeshComponent->SetSkeletalMesh(SkeletalFoliageMesh)
612       Вызывает AddComponentToScene(MeshComponent, FTransform(MeshPosition))
616   Объявляет — const FString WrappedName = WrapText(FoliageObject->GetName(), MaxCharsPerLine);
617   Объявляет — const FVector NameBaseRef = CellCenter + FVector(0.0f, 0.0f, MaxFoliageBounds.Max.Z + TextGap);
618   Вызывает AddTextLabel(WrappedName, NameBaseRef, true)
621   Объявляет — const auto [Tris, Verts] = GetMeshTrisAndVerts(FoliageObject);
622   Объявляет — const FPVDistributionConditions& Attrs = Info.Attributes;
623   Объявляет — const FString BottomText = FString::Printf( TEXT("Tris: %d\nVerts: %d\nLight: %.2f\nScale: %.2f\nUpAlign: %.2f\nHealth: %.2f\nTip: %s\nHeight: %.2f\nGeneration: %.2f"), Tris, Verts, Attrs.Light, Attrs.Scale, Attrs.UpAlignment, Attrs.Health, Attrs.Tip ? TEXT("Yes") : TEXT("No"), Attrs.Height, Attrs.Generation);
629   Объявляет — const FVector AttrBaseRef = CellCenter + FVector(0.0f, 0.0f, MaxFoliageBounds.Min.Z - TextGap);
630   Вызывает AddTextLabel(BottomText, AttrBaseRef, false)
632   Операция — FoliageIndex++
```

<a id="sym-314157"></a>

## FPVDataVisualization::FoliageGridRenderer::__anon68dec00e0302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 455 · function

```
FBox FPVDataVisualization::FoliageGridRenderer::__anon68dec00e0302(auto* Mesh)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — []
456 Возвращает Mesh ? Mesh->GetBounds().GetBox() : FBox(ForceInit)
```

<a id="sym-314158"></a>

## FPVDataVisualization::FoliageGridRenderer::__anon68dec00e0402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 460 · function

```
FPVDataVisualization::FoliageGridRenderer::__anon68dec00e0402(USceneComponent* ComponentRef, const FTransform& Transform, const bool UpdateBounds = true)
```

Лямбда AST · строки 460–469

```
459 Захват лямбды — [&]
461 Вызывает InOutParams.ManagedResources.Add(ComponentRef)
462 Вызывает InOutParams.Scene->AddComponent(ComponentRef, Transform)
464 Если (UpdateBounds)
466   Вызывает ComponentRef->UpdateBounds()
467   Записывает в OutBounds значение OutBounds + ComponentRef->CalcBounds(Transform)
```

<a id="sym-314159"></a>

## FPVDataVisualization::FoliageGridRenderer::__anon68dec00e0502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 517 · function

```
FString FPVDataVisualization::FoliageGridRenderer::__anon68dec00e0502(const FString& InText, const int32 MaxChars)
```

Лямбда AST · строки 517–532

```
516 Захват лямбды — []
518 Если (InText.Len() <= MaxChars)
520   Возвращает InText
522 Объявляет — FString Result;
523 Цикл — for (int32 Start = 0; Start < InText.Len(); Start += MaxChars)
525   Если (!Result.IsEmpty())
527     Обновляет Result операцией += с TEXT("\n")
529   Обновляет Result операцией += с InText.Mid(Start, MaxChars)
531 Возвращает Result
```

<a id="sym-314160"></a>

## FPVDataVisualization::FoliageGridRenderer::__anon68dec00e0602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 535 · function

```
FPVDataVisualization::FoliageGridRenderer::__anon68dec00e0602(const FString& Text, const FVector& BaseRefPos, const bool bAboveMesh)
```

Лямбда AST · строки 535–571

```
534 Захват лямбды — [&]
536 Объявляет — UTextRenderComponent* TextComponent = NewObject<UTextRenderComponent>(GetTransientPackage(), NAME_None, RF_Transient);
537 Вызывает TextComponent->SetMaterial(0, TextMat)
538 Вызывает TextComponent->SetText(FText::FromString(Text))
539 Вызывает TextComponent->SetTextRenderColor(FColor::Black)
540 Вызывает TextComponent->SetWorldSize(TextWorldSize)
541 Вызывает TextComponent->SetVerticalAlignment(EVRTA_TextTop)
542 Вызывает TextComponent->SetGenerateOverlapEvents(false)
544 Объявляет — FBoxSphereBounds TextBounds = TextComponent->CalcLocalBounds();
545 Объявляет — const float TextHeight = 2.0f * TextBounds.BoxExtent.Z;
547 Объявляет — const FVector Anchor = bAboveMesh ? BaseRefPos + FVector(0.0f, 0.0f, TextHeight) : BaseRefPos;
551 Объявляет — const FVector TextPos = Anchor + TextBounds.BoxExtent.Y * FVector::BackwardVector;
552 Вызывает AddComponentToScene(TextComponent, FTransform(FRotator(0, 90, 0), TextPos), false)
554 Записывает в TextBounds значение TextBounds.TransformBy(TextComponent->GetComponentTransform())
556 Если (TextBackgroundMesh && BackgroundMat)
558   Объявляет — UStaticMeshComponent* BgMesh = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
559   Вызывает BgMesh->SetStaticMesh(TextBackgroundMesh)
560   Вызывает BgMesh->SetMaterial(0, BackgroundMat)
561   Вызывает AddComponentToScene( BgMesh, FTransform( FRotator(0, 0, 90), TextBounds.Origin + FVector::LeftVector * 0.01f, FVector(TextBounds.BoxExtent.X / 40.0f, TextBounds.BoxExtent.Z / 40.0f, 1) ), false )
```

<a id="sym-314161"></a>

## FPVDataVisualization::FoliageAttachmentPointsRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 636 · function

```
void FPVDataVisualization::FoliageAttachmentPointsRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 636–700

```
639 Объявляет — const PV::Facades::FFoliageFacade FoliageFacade(InCollection);
641 Объявляет — const TObjectPtr<UPVLineBatchComponent> LineBatchComponent = NewObject<UPVLineBatchComponent>(GetTransientPackage(), NAME_None, RF_Transient);
643 Объявляет — const TObjectPtr<UInstancedStaticMeshComponent> SphereInstancer = NewObject<UInstancedStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
644 Вызывает SphereInstancer->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Sphere.Sphere")))
645 Вызывает SphereInstancer->SetMaterial(0, LoadObject<UMaterialInterface>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/FoliageAttachmentPointMaterial.FoliageAttachmentPointMaterial")))
646 Вызывает SphereInstancer->SetNumCustomDataFloats(3)
648 Объявляет — TArray<TPair<FColor, FText>> LegendItems;
649 Объявляет — const TArray<FString> FoliageNames = FoliageFacade.GetFoliageNames();
650 Цикл — for (int32 FoliageIndex = 0; FoliageIndex < FoliageNames.Num(); FoliageIndex++)
652   Если (FoliageNames[FoliageIndex].IsEmpty())
654     Переходит к следующей итерации — continue;
657   Объявляет — const FLinearColor Color = PV::Utilities::GetRandomHueColor(static_cast<float>(FoliageIndex) / static_cast<float>(FoliageNames.Num()));
658   Вызывает LegendItems.Add({Color.ToFColorSRGB(), FText::FromString(FSoftObjectPath(FoliageNames[FoliageIndex]).GetAssetName())})
661 Объявляет — FBox Bounds;
662 Цикл — for (int32 PointIndex = 0; PointIndex < FoliageFacade.GetElementCount(); PointIndex++)
664   Объявляет — const PV::Facades::FFoliageEntryData FoliageData = FoliageFacade.GetFoliageEntry(PointIndex);
666   Обновляет Bounds операцией += с static_cast<FVector>(FoliageData.PivotPoint)
667   Объявляет — const FLinearColor Color = PV::Utilities::GetRandomHueColor(static_cast<float>(FoliageData.NameId) / static_cast<float>(FoliageNames.Num()));
668   Вызывает LineBatchComponent->AddLine( static_cast<FVector>(FoliageData.PivotPoint), static_cast<FVector>(FoliageData.PivotPoint + FoliageData.UpVector * 5.0f), Color, SDPG_World, EPointDrawSettings::None )
676   Объявляет — const int32 InstanceIndex = SphereInstancer->AddInstance( FTransform( FRotator(), static_cast<FVector>(FoliageData.PivotPoint), FVector(0.015f) ) );
683   Вызывает SphereInstancer->SetCustomDataValue(InstanceIndex, 0, Color.R, false)
684   Вызывает SphereInstancer->SetCustomDataValue(InstanceIndex, 1, Color.G, false)
685   Вызывает SphereInstancer->SetCustomDataValue(InstanceIndex, 2, Color.B, false)
688 Вызывает SphereInstancer->MarkRenderStateDirty()
690 Вызывает InOutParams.ManagedResources.Add(SphereInstancer)
691 Вызывает InOutParams.Scene->AddComponent(SphereInstancer, FTransform::Identity)
693 Вызывает InOutParams.ManagedResources.Add(LineBatchComponent)
694 Вызывает InOutParams.Scene->AddComponent(LineBatchComponent, FTransform::Identity)
696 Объявляет — TSharedPtr<SPVEditorViewport> ViewportWidget = StaticCastSharedPtr<SPVEditorViewport>(InOutParams.EditorViewportClient->GetEditorViewportWidget());
697 Вызывает ViewportWidget->PopulateLegendOverlayText(LegendItems)
699 Записывает в OutBounds значение OutBounds + Bounds
```

<a id="sym-314162"></a>

## FPVDataVisualization::SeedRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 702 · function

```
void FPVDataVisualization::SeedRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 702–754

```
705 Объявляет — const PV::Facades::FPointFacade PointFacade(InCollection);
707 Объявляет — TArray<TPair<FColor, FText>> LegendItems;
708 Вызывает LegendItems.Add({FColor::Blue, FText::FromString("Apical Direction")})
709 Вызывает LegendItems.Add({FColor::Red, FText::FromString("Axillary Direction")})
710 Вызывает LegendItems.Add({FColor::Green, FText::FromString("Up Vector")})
712 Объявляет — const TObjectPtr<UInstancedStaticMeshComponent> ConeInstancer = NewObject<UInstancedStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
713 Вызывает ConeInstancer->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, TEXT("/ProceduralVegetationEditor/DefaultAssets/Visualization/SM_Cone.SM_Cone")))
714 Объявляет — FBox Bounds;
715 Цикл — for (int32 PointIndex = 0; PointIndex < PointFacade.GetElementCount(); PointIndex++)
717   Объявляет — FVector3f Position = PointFacade.GetPosition(PointIndex);
718   Объявляет — float SeedScaleRatio = 1.0;
719   Вызывает PointFacade.GetSeedPScaleRatio(PointIndex, SeedScaleRatio)
720   Обновляет SeedScaleRatio операцией *= с 0.1f
722   Объявляет — TArray<FVector3f> Directions = PointFacade.GetBudDirection(PointIndex);
724   Объявляет — FQuat FullRotation = FQuat::Identity;
726   Если (Directions.Num() >= 2)
728     Объявляет — FQuat Quat = FQuat::FindBetweenVectors(FVector::UpVector, FVector(Directions[0]));
729     Объявляет — FQuat RollQuat = FQuat::FindBetweenVectors(Quat.GetForwardVector(), FVector(Directions[1]));
730     Записывает в FullRotation значение RollQuat * Quat
733   Обновляет Bounds операцией += с static_cast<FVector>(Position)
735   Вызывает ConeInstancer->AddInstance( FTransform( FullRotation, static_cast<FVector>(Position), FVector(SeedScaleRatio) ) )
744 Вызывает ConeInstancer->MarkRenderStateDirty()
746 Вызывает InOutParams.ManagedResources.Add(ConeInstancer)
747 Вызывает InOutParams.Scene->AddComponent(ConeInstancer, FTransform::Identity)
750 Объявляет — TSharedPtr<SPVEditorViewport> ViewportWidget = StaticCastSharedPtr<SPVEditorViewport>(InOutParams.EditorViewportClient->GetEditorViewportWidget());
751 Вызывает ViewportWidget->PopulateLegendOverlayText(LegendItems)
753 Записывает в OutBounds значение OutBounds + Bounds
```

<a id="sym-314163"></a>

## FPVDataVisualization::TexturesRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 756 · function

```
void FPVDataVisualization::TexturesRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 756–848

```
759 Объявляет — const UPVTrunkTextureSetupData* TextureData = Cast<UPVTrunkTextureSetupData>(Data);
760 Если (!ensure(TextureData))
762   Вызывает UE_LOGF(LogProceduralVegetationDataVisualization, Warning, "Cannot visualize Textures, Texture Data is not valid.")
763   Завершает вызов без значения
766 Объявляет — const TObjectPtr<UStaticMeshComponent> StaticMeshComponent = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
767 Вызывает StaticMeshComponent->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Plane.Plane")))
769 Объявляет — UMaterialInterface* Material = LoadObject<UMaterialInterface>(nullptr, TEXT("/ProceduralVegetationEditor/DefaultAssets/Visualization/Materials/M_TrunkTextureSetup.M_TrunkTextureSetup"));
771 Если (Material)
773   Объявляет — UMaterialInstanceDynamic* DynamicMaterial = UMaterialInstanceDynamic::Create(Material, nullptr);
775   Если (DynamicMaterial)
777     Объявляет — FString ChannelToPreview = TextureData->TrunkTextureSetupInfo.PreviewChannelName;
778     Если (TextureData->TrunkTextureSetupInfo.Channels.Contains(ChannelToPreview))
780       Вызывает DynamicMaterial->SetTextureParameterValue(TEXT("PreviewTexture"), TextureData->TrunkTextureSetupInfo.Channels[ChannelToPreview])
783     Вызывает StaticMeshComponent->SetMaterial(0, DynamicMaterial)
787 Объявляет — FVector Position = FVector(0,0,550);
788 Объявляет — FBox Bounds;
789 Обновляет Bounds операцией += с StaticMeshComponent->GetBounds().GetBox()
790 Обновляет Bounds операцией += с Position
792 Вызывает InOutParams.ManagedResources.Add(StaticMeshComponent)
793 Вызывает InOutParams.Scene->AddComponent(StaticMeshComponent, FTransform( FQuat::MakeFromEuler(FVector( 90, 0,0)), static_cast<FVector>(Position), FVector::One() * 10 ))
799 Объявляет — const TObjectPtr<UPVLineBatchComponent> LineBatchComponent = NewObject<UPVLineBatchComponent>(GetTransientPackage(), NAME_None, RF_Transient);
801 Объявляет — TArray<TPair<FColor, FText>> LegendItems;
803 Объявляет — float Generation = 0;
804 Объявляет — float PreviousEnd = 0;
805 Объявляет — constexpr float Scale = 1000;
806 Объявляет — const int NumGenerations = TextureData->TrunkTextureSetupInfo.GenerationUVs.Num();
808 Перебор — for (auto GenerationUV : TextureData->TrunkTextureSetupInfo.GenerationUVs)
810   Объявляет — float DilationFactor = (GenerationUV.OffsetXStart * Scale) - PreviousEnd;
811   Объявляет — const FLinearColor Color = PV::Utilities::GetRandomHueColor(NumGenerations > 0 ? Generation / static_cast<float>(NumGenerations) : Generation);
812   Вызывает LineBatchComponent->AddLine( FVector(PreviousEnd - (Scale/ 2.0), 0, Scale + 100 ), FVector(((GenerationUV.OffsetXEnd * Scale) + DilationFactor) - (Scale/ 2.0), 0, Scale + 100), Color, SDPG_World, EPointDrawSettings::None )
820   Вызывает LineBatchComponent->AddLine( FVector(PreviousEnd - (Scale/ 2.0), 0, 0 ), FVector(((GenerationUV.OffsetXEnd * Scale) + DilationFactor) - (Scale/ 2.0), 0, 0), Color, SDPG_World, EPointDrawSettings::None )
828   Объявляет — float OverflowValue = GenerationUV.GetOverflowValue();
829   Объявляет — int Pixels = static_cast<int>( OverflowValue * static_cast<float>(TextureData->TrunkTextureSetupInfo.Resolution));
830   Объявляет — FString LegendString = OverflowValue > 0 ? FString::Printf(TEXT("Generation %i Overflow by %i pixels."), static_cast<int>(Generation + 1), Pixels) : FString::Printf(TEXT("Generation %i"), static_cast<int>(Generation + 1));
833   Объявляет — FText LegendText = FText::FromString(LegendString);
835   Вызывает LegendItems.Add({Color.ToFColor(true), LegendText })
837   Записывает в PreviousEnd значение (GenerationUV.OffsetXEnd * Scale) + DilationFactor
838   Операция — Generation++
841 Вызывает InOutParams.ManagedResources.Add(LineBatchComponent)
842 Вызывает InOutParams.Scene->AddComponent(LineBatchComponent, FTransform::Identity)
844 Объявляет — TSharedPtr<SPVEditorViewport> ViewportWidget = StaticCastSharedPtr<SPVEditorViewport>(InOutParams.EditorViewportClient->GetEditorViewportWidget());
845 Вызывает ViewportWidget->PopulateLegendOverlayText(LegendItems)
847 Записывает в OutBounds значение OutBounds + Bounds
```

<a id="sym-314164"></a>

## FPVDataVisualization::GrowerLeavesRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 850 · function

```
void FPVDataVisualization::GrowerLeavesRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 850–895

```
852 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVDataVisualization::GrowerLeavesRenderer)
854 Если (!PV::FLeafMeshPathAttribute::HasAttribute(InCollection) || !PV::FLeafPositionAttribute::HasAttribute(InCollection))
856   Завершает вызов без значения
859 Объявляет — const auto MeshPaths = PV::FLeafMeshPathAttribute::GetAttribute(InCollection);
860 Если (MeshPaths.Num() == 0 || MeshPaths[0].IsEmpty())
862   Завершает вызов без значения
865 Объявляет — UStaticMesh* LeafMesh = LoadObject<UStaticMesh>(nullptr, *MeshPaths[0]);
866 Если (!LeafMesh)
868   Завершает вызов без значения
871 Объявляет — const auto Positions = PV::FLeafPositionAttribute::GetAttribute(InCollection);
872 Объявляет — const auto Rotations = PV::FLeafRotationAttribute::GetAttribute(InCollection);
873 Объявляет — const auto Scales = PV::FLeafScaleAttribute::GetAttribute(InCollection);
875 Если (Positions.Num() == 0)
877   Завершает вызов без значения
880 Объявляет — UInstancedStaticMeshComponent* ISMC = NewObject<UInstancedStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
881 Вызывает ISMC->SetStaticMesh(LeafMesh)
883 Объявляет — FBox Bounds(EForceInit::ForceInit);
884 Цикл — for (int32 i = 0; i < Positions.Num(); ++i)
886   Объявляет — const FVector Pos(Positions[i]);
887   Объявляет — const FVector4f& R = Rotations[i];
888   Обновляет Bounds операцией += с Pos
889   Вызывает ISMC->AddInstance(FTransform(FQuat(R.X, R.Y, R.Z, R.W), Pos, FVector(Scales[i])))
892 Вызывает InOutParams.ManagedResources.Add(ISMC)
893 Вызывает InOutParams.Scene->AddComponent(ISMC, FTransform::Identity)
894 Записывает в OutBounds значение OutBounds + FBoxSphereBounds(Bounds)
```

<a id="sym-314165"></a>

## FPVDataVisualization::GrafterPaletteGridRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 897 · function

```
void FPVDataVisualization::GrafterPaletteGridRenderer(const UPVData * InData,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 897–1073

```
899 Объявляет — const UPVGrafterPaletteData* Data = Cast<UPVGrafterPaletteData>(InData);
900 Если (!Data || Data->GetGrowthDataElements().IsEmpty())
902   Завершает вызов без значения
905 Объявляет — const auto AddComponentToScene = [&](USceneComponent* ComponentRef, const FTransform& Transform, const bool bUpdateBounds = true) { InOutParams.ManagedResources.Add(ComponentRef); InOutParams.Scene->AddComponent(ComponentRef, Transform); if (bUpdateBounds) { ComponentRef->UpdateBounds(); OutBounds = OutBounds + ComponentRef->CalcBounds(Transform); } };
916 Объявляет — UStaticMesh* TextBackgroundMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Plane"));
917 Объявляет — UMaterial* BackgroundMat = LoadObject<UMaterial>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/TextBackgroundMat.TextBackgroundMat"));
918 Объявляет — UMaterialInterface* TextMat = LoadObject<UMaterialInterface>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/GridVisualizationTextMaterial_Inst.GridVisualizationTextMaterial_Inst"));
920 Объявляет — const TArray<TObjectPtr<UPVGrowthData>>& Elements = Data->GetGrowthDataElements();
921 Объявляет — FBox MaxSkeletonBounds(ForceInit);
922 Объявляет — float MaxSkeletonHeight = 0.0f;
925 Цикл — for (int32 Index = 0; Index < Elements.Num(); ++Index)
927   Объявляет — const UPVGrowthData* GrowthData = Elements[Index].Get();
928   Если (!GrowthData)
930     Переходит к следующей итерации — continue;
933   Объявляет — PV::Facades::FPointFacade PointFacade(GrowthData->GetCollection());
934   Если (!PointFacade.IsValid())
936     Переходит к следующей итерации — continue;
939   Объявляет — const TManagedArray<FVector3f>& Positions = PointFacade.GetPositions();
941   Объявляет — FBox SkeletonBox(ForceInit);
942   Перебор — for (const FVector3f& Pos : Positions)
944     Обновляет SkeletonBox операцией += с FVector(Pos)
950   Если (FMath::Max(SkeletonBox.GetSize().X, SkeletonBox.GetSize().Y) > FMath::Max(MaxSkeletonBounds.GetSize().X, MaxSkeletonBounds.GetSize().Y))
952     Записывает в MaxSkeletonBounds значение SkeletonBox
954   Записывает в MaxSkeletonHeight значение FMath::Max(MaxSkeletonHeight, SkeletonBox.GetSize().Z)
956 Если (!MaxSkeletonBounds.IsValid)
958   Завершает вызов без значения
960 Объявляет — const float SkeletonsHorizontalPadding = FMath::Max(MaxSkeletonBounds.GetSize().X, MaxSkeletonBounds.GetSize().Y) + 10.0f;
961 Объявляет — const float SkeletonsVerticalPadding = MaxSkeletonHeight + 20.0f;
963 Объявляет — FVector GridPos = FVector(SkeletonsHorizontalPadding * Elements.Num() / -2.0f, 0.0f, 0.0f);
967 Объявляет — UPVLineBatchComponent* LineBatch = NewObject<UPVLineBatchComponent>(GetTransientPackage(), NAME_None, RF_Transient);
970 Цикл — for (int32 Index = 0; Index < Elements.Num(); ++Index)
972   Объявляет — const UPVGrowthData* GrowthData = Elements[Index].Get();
973   Если (!GrowthData)
975     Обновляет GridPos.X операцией += с SkeletonsHorizontalPadding
976     Переходит к следующей итерации — continue;
979   Объявляет — PV::Facades::FPointFacade PointFacade(GrowthData->GetCollection());
980   Объявляет — PV::Facades::FBranchFacade BranchFacade(GrowthData->GetCollection());
981   Если (!BranchFacade.IsValid() || !PointFacade.IsValid())
983     Обновляет GridPos.X операцией += с SkeletonsHorizontalPadding
984     Переходит к следующей итерации — continue;
987   Объявляет — const TManagedArray<FVector3f>& Positions = PointFacade.GetPositions();
989   Если (Positions.Num()<1)
991     Обновляет GridPos.X операцией += с SkeletonsHorizontalPadding
992     Переходит к следующей итерации — continue;
995   Объявляет — FVector3f Centroid = FVector3f::ZeroVector;
996   Объявляет — float MinZ = TNumericLimits<float>::Max();
997   Перебор — for (const FVector3f& Pos : Positions)
999     Обновляет Centroid операцией += с Pos
1000     Записывает в MinZ значение FMath::Min(MinZ, Pos.Z)
1002   Если (Positions.Num() > 0)
1004     Обновляет Centroid операцией /= с static_cast<float>(Positions.Num())
1009   Объявляет — const FVector Pivot(Centroid.X, Centroid.Y, MinZ);
1010   Объявляет — const FVector Offset = GridPos - Pivot;
1012   Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
1014     Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
1015     Если (BranchPoints.Num() < 2)
1017       Переходит к следующей итерации — continue;
1019     Объявляет — FVector PreviousPosition = FVector(Positions[BranchPoints[0]]) + Offset;
1021     Цикл — for (int32 BranchPointIndex = 1; BranchPointIndex < BranchPoints.Num(); ++BranchPointIndex)
1023       Объявляет — const int32 PointIndex = BranchPoints[BranchPointIndex];
1024       Объявляет — const FVector CurrentPosition = FVector(Positions[PointIndex]) + Offset;
1025       Вызывает LineBatch->AddLine(PreviousPosition, CurrentPosition, FLinearColor::White, SDPG_World, EPointDrawSettings::End)
1026       Записывает в PreviousPosition значение CurrentPosition
1030   Объявляет — UTextRenderComponent* TextRenderComponent = NewObject<UTextRenderComponent>(GetTransientPackage(), NAME_None, RF_Transient);
1031   Вызывает TextRenderComponent->SetMaterial(0, TextMat)
1032   Вызывает TextRenderComponent->SetText(FText::FromString(FString::Printf(TEXT("Graft %d"), Index + 1)))
1033   Вызывает TextRenderComponent->SetTextRenderColor(FColor::Black)
1034   Вызывает TextRenderComponent->SetWorldSize(10)
1035   Вызывает TextRenderComponent->SetVerticalAlignment(EVRTA_TextTop)
1036   Вызывает TextRenderComponent->SetGenerateOverlapEvents(false)
1038   Объявляет — FBoxSphereBounds TextBounds = TextRenderComponent->CalcLocalBounds();
1039   Объявляет — const FVector TextPos = GridPos + TextBounds.BoxExtent.Y * FVector::BackwardVector + SkeletonsVerticalPadding * FVector::UpVector;
1040   Вызывает AddComponentToScene(TextRenderComponent, FTransform(FRotator(0, 90, 0), TextPos), false)
1042   Записывает в TextBounds значение TextBounds.TransformBy(TextRenderComponent->GetComponentTransform())
1044   Если (TextBackgroundMesh && BackgroundMat)
1046     Объявляет — UStaticMeshComponent* TextBackgroundMeshComponent = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
1047     Вызывает TextBackgroundMeshComponent->SetStaticMesh(TextBackgroundMesh)
1048     Вызывает TextBackgroundMeshComponent->SetMaterial(0, BackgroundMat)
1049     Вызывает AddComponentToScene( TextBackgroundMeshComponent, FTransform( FRotator(0, 0, 90), TextBounds.Origin + FVector::LeftVector * 0.01f, FVector(TextBounds.BoxExtent.X / 40.0, TextBounds.BoxExtent.Z / 40.0, 1) ), false )
1060   Обновляет GridPos.X операцией += с SkeletonsHorizontalPadding
1066 Вызывает LineBatch->MarkRenderStateDirty()
1067 Вызывает InOutParams.ManagedResources.Add(LineBatch)
1068 Вызывает InOutParams.Scene->AddComponent(LineBatch, FTransform::Identity)
1071 Записывает в OutBounds значение OutBounds + LineBatch->CalcLocalBounds()
```

<a id="sym-314166"></a>

## FPVDataVisualization::GrafterPaletteGridRenderer::__anon68dec00e0702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 906 · function

```
FPVDataVisualization::GrafterPaletteGridRenderer::__anon68dec00e0702(USceneComponent* ComponentRef, const FTransform& Transform, const bool bUpdateBounds = true)
```

Лямбда AST · строки 906–914

```
905 Захват лямбды — [&]
907 Вызывает InOutParams.ManagedResources.Add(ComponentRef)
908 Вызывает InOutParams.Scene->AddComponent(ComponentRef, Transform)
909 Если (bUpdateBounds)
911   Вызывает ComponentRef->UpdateBounds()
912   Записывает в OutBounds значение OutBounds + ComponentRef->CalcBounds(Transform)
```

<a id="sym-314167"></a>

## FPVDataVisualization::PlantProfileRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 1075 · function

```
void FPVDataVisualization::PlantProfileRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 1075–1172

```
1078 Если (!Cast<UPVPlantProfileData>(Data))
1080   Завершает вызов без значения
1083 Объявляет — const UPVPlantProfileLoaderSettings* ProfileSettings = Cast<UPVPlantProfileLoaderSettings>(Settings);
1084 Если (!ProfileSettings || !ProfileSettings->PlantProfileData)
1086   Завершает вызов без значения
1089 Объявляет — constexpr float DisplayRadius = 50.0f;
1090 Объявляет — constexpr float HorizontalPadding = 20.0f;
1091 Объявляет — constexpr float CellWidth = DisplayRadius * 2.0f + HorizontalPadding;
1093 Объявляет — const int32 NumProfiles = ProfileSettings->PlantProfileData->Profiles.Num();
1095 Объявляет — UMaterialInterface* TextMat = LoadObject<UMaterialInterface>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/ScaleTextMaterial.ScaleTextMaterial"));
1097 Объявляет — UStaticMesh* TextBGMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Plane"));
1098 Объявляет — UMaterial* TextBGMat = LoadObject<UMaterial>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/TextBackgroundMat.TextBackgroundMat"));
1100 Объявляет — const auto AddComponentToScene = [&](USceneComponent* Component, const FTransform& Transform, bool bUpdateBounds = true) { InOutParams.ManagedResources.Add(Component); InOutParams.Scene->AddComponent(Component, Transform); if (bUpdateBounds) { Component->UpdateBounds(); OutBounds = OutBounds + Component->CalcBounds(Transform); } };
1111 Объявляет — UPVLineBatchComponent* LineBatch = NewObject<UPVLineBatchComponent>(GetTransientPackage(), NAME_None, RF_Transient);
1113 Объявляет — const FLinearColor ProfileColor(0.2f, 0.8f, 1.0f);
1114 Объявляет — FVector GridPos(CellWidth * NumProfiles / -2.0f + CellWidth / 2.0f, 0.0f, DisplayRadius);
1116 Цикл — for (int32 ProfileIndex = 0; ProfileIndex < NumProfiles; ++ProfileIndex)
1118   Объявляет — const TArray<float>& Points = ProfileSettings->PlantProfileData->Profiles[ProfileIndex].Points;
1119   Объявляет — const int32 NumPoints = Points.Num();
1120   Если (NumPoints < 2)
1122     Обновляет GridPos.X операцией += с CellWidth
1123     Переходит к следующей итерации — continue;
1126   Цикл — for (int32 i = 0; i < NumPoints; ++i)
1128     Объявляет — const int32 NextI = (i + 1) % NumPoints;
1130     Объявляет — const float Angle0 = (static_cast<float>(i) / static_cast<float>(NumPoints)) * TWO_PI;
1131     Объявляет — const float Angle1 = (static_cast<float>(NextI) / static_cast<float>(NumPoints)) * TWO_PI;
1133     Объявляет — const float R0 = Points[i] * DisplayRadius;
1134     Объявляет — const float R1 = Points[NextI] * DisplayRadius;
1136     Объявляет — const FVector P0 = GridPos + FVector(R0 * FMath::Cos(Angle0), 0.f, R0 * FMath::Sin(Angle0));
1137     Объявляет — const FVector P1 = GridPos + FVector(R1 * FMath::Cos(Angle1), 0.f, R1 * FMath::Sin(Angle1));
1139     Вызывает LineBatch->AddLine(P0, P1, ProfileColor, SDPG_World, EPointDrawSettings::End)
1142   Объявляет — UTextRenderComponent* Label = NewObject<UTextRenderComponent>(GetTransientPackage(), NAME_None, RF_Transient);
1143   Вызывает Label->SetMaterial(0, TextMat)
1144   Вызывает Label->SetText(FText::FromString(FString::Printf(TEXT("Profile %d"), ProfileIndex + 1)))
1145   Вызывает Label->SetTextRenderColor(FColor::Black)
1146   Объявляет — constexpr float TextWorldSize = 10.0f;
1147   Вызывает Label->SetWorldSize(TextWorldSize)
1148   Вызывает Label->SetVerticalAlignment(EVRTA_TextTop)
1149   Вызывает Label->SetGenerateOverlapEvents(false)
1151   Объявляет — FBoxSphereBounds LabelBounds = Label->CalcLocalBounds();
1152   Объявляет — const FVector LabelPos = GridPos + LabelBounds.BoxExtent.Y * FVector::BackwardVector + (DisplayRadius + TextWorldSize * 2.0f) * FVector::UpVector;
1153   Вызывает AddComponentToScene(Label, FTransform(FRotator(0, 90, 0), LabelPos), false)
1155   Записывает в LabelBounds значение LabelBounds.TransformBy(Label->GetComponentTransform())
1156   Если (TextBGMesh && TextBGMat)
1158     Объявляет — UStaticMeshComponent* LabelBG = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
1159     Вызывает LabelBG->SetStaticMesh(TextBGMesh)
1160     Вызывает LabelBG->SetMaterial(0, TextBGMat)
1161     Вызывает AddComponentToScene(LabelBG, FTransform( FRotator(0, 0, 90), LabelBounds.Origin + FVector::LeftVector * 0.01f, FVector(LabelBounds.BoxExtent.X / 40.0, LabelBounds.BoxExtent.Z / 40.0, 1) ), false)
1168   Обновляет GridPos.X операцией += с CellWidth
1171 Вызывает AddComponentToScene(LineBatch, FTransform::Identity)
```

<a id="sym-314168"></a>

## FPVDataVisualization::PlantProfileRenderer::__anon68dec00e0802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 1101 · function

```
FPVDataVisualization::PlantProfileRenderer::__anon68dec00e0802(USceneComponent* Component, const FTransform& Transform, bool bUpdateBounds = true)
```

Лямбда AST · строки 1101–1109

```
1100 Захват лямбды — [&]
1102 Вызывает InOutParams.ManagedResources.Add(Component)
1103 Вызывает InOutParams.Scene->AddComponent(Component, Transform)
1104 Если (bUpdateBounds)
1106   Вызывает Component->UpdateBounds()
1107   Записывает в OutBounds значение OutBounds + Component->CalcBounds(Transform)
```

<a id="sym-314169"></a>

## FPVDataVisualization::SetupBoundingBoxOnly

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.cpp, строка 1174 · function

```
void FPVDataVisualization::SetupBoundingBoxOnly(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

AST · строки 1174–1192

```
1177 Объявляет — PV::Facades::FPointFacade PointFacade(InCollection);
1178 Если (!PointFacade.IsValid())
1180   Завершает вызов без значения
1183 Объявляет — const TManagedArray<FVector3f>& Positions = PointFacade.GetPositions();
1185 Объявляет — FBox Bounds(EForceInit::ForceInit);
1186 Перебор — for (const FVector3f& Position : Positions)
1188   Обновляет Bounds операцией += с FVector(Position)
1191 Записывает в OutBounds значение OutBounds + Bounds
```

<a id="sym-314170"></a>

## DECLARE_DELEGATE_FiveParams

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 15 · prototype

```
DECLARE_DELEGATE_FiveParams(FPVRenderCallback,const UPVData *,const FManagedArrayCollection &,FPCGSceneSetupParams &,FBoxSphereBounds &,const UPCGSettingsInterface *)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FPVRenderCallback,const UPVData *,const FManagedArrayCollection &,FPCGSceneSetupParams &,FBoxSphereBounds &,const UPCGSettingsInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-314171"></a>

## FPVDataVisualization::FPVDataVisualization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 20 · prototype

```
FPVDataVisualization::FPVDataVisualization()
```

[Разбор связанной реализации](symbols-0315.md#sym-314145)

<a id="sym-314172"></a>

## FPVDataVisualization::ExecuteDebugDisplay

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 23 · prototype

```
void FPVDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314147)

Комментарий исходника

```
~Begin IPCGDataVisualization interface
```

<a id="sym-314173"></a>

## FPVDataVisualization::GetViewportSetupFunc

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 24 · prototype

```
FPCGSetupSceneFunc FPVDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314148)

<a id="sym-314174"></a>

## FPVDataVisualization::RegisterVisualizations

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 30 · prototype

```
void FPVDataVisualization::RegisterVisualizations()
```

[Разбор связанной реализации](symbols-0315.md#sym-314146)

<a id="sym-314175"></a>

## FPVDataVisualization::MeshRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 32 · prototype

```
void FPVDataVisualization::MeshRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314150)

<a id="sym-314176"></a>

## FPVDataVisualization::SkeletonRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 33 · prototype

```
void FPVDataVisualization::SkeletonRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314151)

<a id="sym-314177"></a>

## FPVDataVisualization::FoliageRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 34 · prototype

```
void FPVDataVisualization::FoliageRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314152)

<a id="sym-314178"></a>

## FPVDataVisualization::BonesRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 35 · prototype

```
void FPVDataVisualization::BonesRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314154)

<a id="sym-314179"></a>

## FPVDataVisualization::FoliageGridRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 36 · prototype

```
void FPVDataVisualization::FoliageGridRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314156)

<a id="sym-314180"></a>

## FPVDataVisualization::FoliageAttachmentPointsRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 37 · prototype

```
void FPVDataVisualization::FoliageAttachmentPointsRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314161)

<a id="sym-314181"></a>

## FPVDataVisualization::SeedRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 38 · prototype

```
void FPVDataVisualization::SeedRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314162)

<a id="sym-314182"></a>

## FPVDataVisualization::TexturesRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 39 · prototype

```
void FPVDataVisualization::TexturesRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314163)

<a id="sym-314183"></a>

## FPVDataVisualization::GrowerLeavesRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 40 · prototype

```
void FPVDataVisualization::GrowerLeavesRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314164)

<a id="sym-314184"></a>

## FPVDataVisualization::GrafterPaletteGridRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 41 · prototype

```
void FPVDataVisualization::GrafterPaletteGridRenderer(const UPVData * InData,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314165)

<a id="sym-314185"></a>

## FPVDataVisualization::PlantProfileRenderer

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 42 · prototype

```
void FPVDataVisualization::PlantProfileRenderer(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314167)

<a id="sym-314186"></a>

## FPVDataVisualization::SetupBoundingBoxOnly

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 43 · prototype

```
void FPVDataVisualization::SetupBoundingBoxOnly(const UPVData * Data,const FManagedArrayCollection & InCollection,FPCGSceneSetupParams & InOutParams,FBoxSphereBounds & OutBounds,const UPCGSettingsInterface * Settings)
```

[Разбор связанной реализации](symbols-0315.md#sym-314169)

<a id="sym-314187"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVDataVisualization.h, строка 46 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogProceduralVegetationDataVisualization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-314188"></a>

## FPVLineSceneProxy::FPVLineSceneProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 7 · function

```
FPVLineSceneProxy::FPVLineSceneProxy(const UPVLineBatchComponent * InComponent)
```

AST · строки 7–12

```
8 Инициализирует — : FPrimitiveSceneProxy(InComponent) , Lines(InComponent->Lines) , Points(InComponent->Points) , PointSize(InComponent->PointSize)
12 Пустое тело функции.
```

<a id="sym-314189"></a>

## FPVLineSceneProxy::GetViewRelevance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 14 · function

```
FPrimitiveViewRelevance FPVLineSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 14–21

```
16 Объявляет — FPrimitiveViewRelevance ViewRelevance;
17 Записывает в ViewRelevance.bDrawRelevance значение IsShown(View)
18 Записывает в ViewRelevance.bDynamicRelevance значение true
19 Записывает в ViewRelevance.bSeparateTranslucency значение ViewRelevance.bNormalTranslucency = true
20 Возвращает ViewRelevance
```

<a id="sym-314190"></a>

## FPVLineSceneProxy::GetDynamicMeshElements

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 23 · function

```
void FPVLineSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 23–85

```
30 Объявляет — const static auto DrawLines = [](FPrimitiveDrawInterface* PDI, const TArray<FPVLineInfo>& Lines, const float PointSize) { for (const FPVLineInfo& Line : Lines) { PDI->DrawLine( Line.StartPos, Line.EndPos, Line.Color, Line.DepthPriorityGroup, 2.0f, 0, true ); if (Line.PointDrawSettings == EPointDrawSettings::Start || Line.PointDrawSettings == EPointDrawSettings::Both) { PDI->DrawPoint(Line.StartPos, Line.Color, PointSize, Line.DepthPriorityGroup); } if (Line.PointDrawSettings == EPointDrawSettings::End || Line.PointDrawSettings == EPointDrawSettings::Both) { PDI->DrawPoint(Line.EndPos, Line.Color, PointSize, Line.DepthPriorityGroup); } } };
56 Объявляет — const static auto DrawPoints = [](FPrimitiveDrawInterface* PDI, const TArray<FPVPointInfo>& Points) { for (const FPVPointInfo& Point : Points) { PDI->DrawPoint( Point.PointLocation, Point.Color, Point.PointSize, Point.DepthPriorityGroup ); } };
69 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
71   Если (VisibilityMap & (1 << ViewIndex))
73     Объявляет — const FSceneView* View = Views[ViewIndex];
75     Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
76       Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetDebugPDI(ViewIndex);
77       Ветка препроцессора — #else
78         Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
81     Вызывает DrawLines(PDI, Lines, PointSize)
82     Вызывает DrawPoints(PDI, Points)
```

<a id="sym-314191"></a>

## FPVLineSceneProxy::GetDynamicMeshElements::__anondcb5ac1f0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 31 · function

```
FPVLineSceneProxy::GetDynamicMeshElements::__anondcb5ac1f0102(FPrimitiveDrawInterface* PDI, const TArray<FPVLineInfo>& Lines, const float PointSize)
```

Лямбда AST · строки 31–54

```
30 Захват лямбды — []
32 Перебор — for (const FPVLineInfo& Line : Lines)
34   Вызывает PDI->DrawLine( Line.StartPos, Line.EndPos, Line.Color, Line.DepthPriorityGroup, 2.0f, 0, true )
44   Если (Line.PointDrawSettings == EPointDrawSettings::Start || Line.PointDrawSettings == EPointDrawSettings::Both)
46     Вызывает PDI->DrawPoint(Line.StartPos, Line.Color, PointSize, Line.DepthPriorityGroup)
49   Если (Line.PointDrawSettings == EPointDrawSettings::End || Line.PointDrawSettings == EPointDrawSettings::Both)
51     Вызывает PDI->DrawPoint(Line.EndPos, Line.Color, PointSize, Line.DepthPriorityGroup)
```

<a id="sym-314192"></a>

## FPVLineSceneProxy::GetDynamicMeshElements::__anondcb5ac1f0202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 57 · function

```
FPVLineSceneProxy::GetDynamicMeshElements::__anondcb5ac1f0202(FPrimitiveDrawInterface* PDI, const TArray<FPVPointInfo>& Points)
```

Лямбда AST · строки 57–67

```
56 Захват лямбды — []
58 Перебор — for (const FPVPointInfo& Point : Points)
60   Вызывает PDI->DrawPoint( Point.PointLocation, Point.Color, Point.PointSize, Point.DepthPriorityGroup )
```

<a id="sym-314193"></a>

## FPVLineSceneProxy::GetTypeHash

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 87 · function

```
SIZE_T FPVLineSceneProxy::GetTypeHash() const
```

AST · строки 87–91

```
89 Объявляет — static size_t UniquePointer;
90 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-314194"></a>

## FPVLineSceneProxy::GetMemoryFootprint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 93 · function

```
uint32 FPVLineSceneProxy::GetMemoryFootprint() const
```

AST · строки 93–93

```
93 Возвращает sizeof *this + GetAllocatedSize()
```

<a id="sym-314195"></a>

## FPVLineSceneProxy::CanBeOccluded

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 95 · function

```
bool FPVLineSceneProxy::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–98

```
97 Возвращает false
```

<a id="sym-314196"></a>

## UPVLineBatchComponent::UPVLineBatchComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 100 · function

```
UPVLineBatchComponent::UPVLineBatchComponent()
```

AST · строки 100–111

```
102 Записывает в bAutoActivate значение true
103 Записывает в bTickInEditor значение true
104 Записывает в PrimaryComponentTick.bCanEverTick значение true
105 Записывает в bUseEditorCompositing значение true
106 Вызывает SetGenerateOverlapEvents(false)
107 Вызывает SetIgnoreStreamingManagerUpdate(true)
109 Записывает в BBox значение FBox(ForceInit)
110 Записывает в Bounds значение FBoxSphereBounds(FVector::ZeroVector, FVector::OneVector, 1)
```

<a id="sym-314197"></a>

## UPVLineBatchComponent::InitBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 113 · function

```
void UPVLineBatchComponent::InitBounds()
```

AST · строки 113–117

```
115 Записывает в BBox значение FBox(ForceInit)
116 Вызывает MarkRenderStateDirty()
```

<a id="sym-314198"></a>

## UPVLineBatchComponent::AddLine

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 119 · function

```
void UPVLineBatchComponent::AddLine(const FVector & InStartPos,const FVector & InEndPos,const FLinearColor & InColor,const ESceneDepthPriorityGroup InDepthPriorityGroup,const EPointDrawSettings InPointDrawSettings)
```

AST · строки 119–127

```
121 Вызывает Lines.Emplace(InStartPos, InEndPos, InColor, InDepthPriorityGroup, InPointDrawSettings)
123 Обновляет BBox операцией += с InStartPos
124 Обновляет BBox операцией += с InEndPos
126 Вызывает MarkRenderStateDirty()
```

<a id="sym-314199"></a>

## UPVLineBatchComponent::AddSphere

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 129 · function

```
void UPVLineBatchComponent::AddSphere(const FVector & InPos,float Radius,const FLinearColor & InColor,const ESceneDepthPriorityGroup InDepthPriorityGroup)
```

AST · строки 129–178

```
131 Если (Radius <= 0)
133   Завершает вызов без значения
136 Объявляет — const static int32 Segments = 6;
138 Объявляет — const float AngleInc = 2.f * UE_PI / Segments;
139 Объявляет — int32 NumSegmentsY = Segments;
140 Объявляет — float Latitude = AngleInc;
141 Объявляет — float SinY1 = 0.0f, CosY1 = 1.0f;
143 Цикл с условием — while (NumSegmentsY--)
145   Объявляет — const float SinY2 = FMath::Sin(Latitude);
146   Объявляет — const float CosY2 = FMath::Cos(Latitude);
148   Объявляет — FVector Vertex1 = FVector(SinY1, 0.0f, CosY1) * Radius + InPos;
149   Объявляет — FVector Vertex3 = FVector(SinY2, 0.0f, CosY2) * Radius + InPos;
150   Объявляет — float Longitude = AngleInc;
152   Объявляет — int32 NumSegmentsX = Segments;
153   Цикл с условием — while (NumSegmentsX--)
155     Объявляет — const float SinX = FMath::Sin(Longitude);
156     Объявляет — const float CosX = FMath::Cos(Longitude);
158     Объявляет — const FVector Vertex2 = FVector((CosX * SinY1), (SinX * SinY1), CosY1) * Radius + InPos;
159     Объявляет — const FVector Vertex4 = FVector((CosX * SinY2), (SinX * SinY2), CosY2) * Radius + InPos;
161     Вызывает Lines.Emplace(Vertex1, Vertex2, InColor, InDepthPriorityGroup, EPointDrawSettings::None)
162     Вызывает Lines.Emplace(Vertex1, Vertex3, InColor, InDepthPriorityGroup, EPointDrawSettings::None)
164     Обновляет BBox операцией += с Vertex1
165     Обновляет BBox операцией += с Vertex2
166     Обновляет BBox операцией += с Vertex3
168     Записывает в Vertex1 значение Vertex2
169     Записывает в Vertex3 значение Vertex4
170     Обновляет Longitude операцией += с AngleInc
172   Записывает в SinY1 значение SinY2
173   Записывает в CosY1 значение CosY2
174   Обновляет Latitude операцией += с AngleInc
177 Вызывает MarkRenderStateDirty()
```

<a id="sym-314200"></a>

## UPVLineBatchComponent::AddPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 180 · function

```
void UPVLineBatchComponent::AddPoint(const FVector & PointLocation,float InPointSize,const FLinearColor & InColor,const ESceneDepthPriorityGroup InDepthPriorityGroup)
```

AST · строки 180–185

```
182 Вызывает Points.Emplace(PointLocation, InPointSize, InColor, InDepthPriorityGroup)
183 Обновляет BBox операцией += с PointLocation
184 Вызывает MarkRenderStateDirty()
```

<a id="sym-314201"></a>

## UPVLineBatchComponent::AddPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 187 · function

```
void UPVLineBatchComponent::AddPoints(const TArray<FPVPointInfo> & InPoints)
```

AST · строки 187–197

```
189 Вызывает Points.Reserve(Points.Num() + InPoints.Num())
190 Перебор — for (const FPVPointInfo& Point : InPoints)
192   Вызывает Points.Add(Point)
193   Обновляет BBox операцией += с Point.PointLocation
196 Вызывает MarkRenderStateDirty()
```

<a id="sym-314202"></a>

## UPVLineBatchComponent::Flush

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 199 · function

```
void UPVLineBatchComponent::Flush()
```

AST · строки 199–205

```
201 Вызывает Lines.Empty()
202 Вызывает Points.Empty()
203 Записывает в BBox значение FBox(ForceInit)
204 Вызывает MarkRenderStateDirty()
```

<a id="sym-314203"></a>

## UPVLineBatchComponent::CreateSceneProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 207 · function

```
FPrimitiveSceneProxy * UPVLineBatchComponent::CreateSceneProxy()
```

AST · строки 207–211

```
209 Объявляет — FPVLineSceneProxy* Proxy = new FPVLineSceneProxy(this);
210 Возвращает Proxy
```

<a id="sym-314204"></a>

## UPVLineBatchComponent::CalcBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.cpp, строка 213 · function

```
FBoxSphereBounds UPVLineBatchComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 213–216

```
215 Возвращает FBoxSphereBounds(BBox).TransformBy(LocalToWorld)
```

<a id="sym-314205"></a>

## FPVLineSceneProxy::FPVLineSceneProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 48 · prototype

```
FPVLineSceneProxy::FPVLineSceneProxy(const UPVLineBatchComponent * InComponent)
```

[Разбор связанной реализации](symbols-0315.md#sym-314188)

<a id="sym-314206"></a>

## FPVLineSceneProxy::GetViewRelevance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 50 · prototype

```
FPrimitiveViewRelevance FPVLineSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314189)

<a id="sym-314207"></a>

## FPVLineSceneProxy::GetDynamicMeshElements

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 51 · prototype

```
void FPVLineSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314190)

<a id="sym-314208"></a>

## FPVLineSceneProxy::GetTypeHash

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 58 · prototype

```
SIZE_T FPVLineSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314193)

<a id="sym-314209"></a>

## FPVLineSceneProxy::GetMemoryFootprint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 59 · prototype

```
uint32 FPVLineSceneProxy::GetMemoryFootprint(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-314210"></a>

## FPVLineSceneProxy::CanBeOccluded

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 60 · prototype

```
bool FPVLineSceneProxy::CanBeOccluded() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314195)

<a id="sym-314211"></a>

## UPVLineBatchComponent::UPVLineBatchComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 72 · prototype

```
UPVLineBatchComponent::UPVLineBatchComponent()
```

[Разбор связанной реализации](symbols-0315.md#sym-314196)

<a id="sym-314212"></a>

## UPVLineBatchComponent::InitBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 74 · prototype

```
void UPVLineBatchComponent::InitBounds()
```

[Разбор связанной реализации](symbols-0315.md#sym-314197)

<a id="sym-314213"></a>

## UPVLineBatchComponent::AddLine

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 76 · prototype

```
void UPVLineBatchComponent::AddLine(const FVector & InStartPos,const FVector & InEndPos,const FLinearColor & InColor,const ESceneDepthPriorityGroup InDepthPriorityGroup,const EPointDrawSettings InPointDrawSettings=EPointDrawSettings::None)
```

[Разбор связанной реализации](symbols-0315.md#sym-314198)

<a id="sym-314214"></a>

## UPVLineBatchComponent::AddSphere

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 78 · prototype

```
void UPVLineBatchComponent::AddSphere(const FVector & InPos,float Radius,const FLinearColor & InColor,const ESceneDepthPriorityGroup InDepthPriorityGroup)
```

[Разбор связанной реализации](symbols-0315.md#sym-314199)

<a id="sym-314215"></a>

## UPVLineBatchComponent::AddPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 80 · prototype

```
void UPVLineBatchComponent::AddPoint(const FVector & PointLocation,float PointSize,const FLinearColor & InColor,const ESceneDepthPriorityGroup InDepthPriorityGroup)
```

[Разбор связанной реализации](symbols-0315.md#sym-314200)

<a id="sym-314216"></a>

## UPVLineBatchComponent::AddPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 82 · prototype

```
void UPVLineBatchComponent::AddPoints(const TArray<FPVPointInfo> & InPoints)
```

[Разбор связанной реализации](symbols-0315.md#sym-314201)

<a id="sym-314217"></a>

## UPVLineBatchComponent::Flush

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 84 · prototype

```
void UPVLineBatchComponent::Flush()
```

[Разбор связанной реализации](symbols-0315.md#sym-314202)

<a id="sym-314218"></a>

## UPVLineBatchComponent::CreateSceneProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 86 · prototype

```
FPrimitiveSceneProxy * UPVLineBatchComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0315.md#sym-314203)

<a id="sym-314219"></a>

## UPVLineBatchComponent::CalcBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVLineBatchComponent.h, строка 87 · prototype

```
FBoxSphereBounds UPVLineBatchComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314204)

<a id="sym-314220"></a>

## UPVScaleVisualizationComponent::UPVScaleVisualizationComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.cpp, строка 13 · function

```
UPVScaleVisualizationComponent::UPVScaleVisualizationComponent()
```

AST · строки 13–31

```
14 Инициализирует — : Bounds(ForceInit)
16 Записывает в bAutoActivate значение true
17 Записывает в bTickInEditor значение true
18 Записывает в PrimaryComponentTick.bCanEverTick значение true
19 Записывает в bUseEditorCompositing значение true
20 Вызывает SetGenerateOverlapEvents(false)
21 Вызывает SetIgnoreStreamingManagerUpdate(true)
23 Объявляет — int32 ComponentIndex = 0;
24 Перебор — for (TObjectPtr<UTextRenderComponent>& Component : TextRenderComponents)
26   Объявляет — const FString ComponentName = TEXT("LengthTextRenderComponent") + FString::FromInt(ComponentIndex++);
27   Записывает в Component значение CreateDefaultSubobject<UTextRenderComponent>(*ComponentName)
28   Вызывает Component->SetGenerateOverlapEvents(false)
29   Вызывает Component->SetupAttachment(this)
```

<a id="sym-314221"></a>

## UPVScaleVisualizationComponent::GetScaleBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.cpp, строка 33 · function

```
FBoxSphereBounds & UPVScaleVisualizationComponent::GetScaleBounds()
```

Границы Ctags · строки 33–36

```
35 Возвращает Bounds
```

<a id="sym-314222"></a>

## UPVScaleVisualizationComponent::GetScaleBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.cpp, строка 38 · function

```
const FBoxSphereBounds & UPVScaleVisualizationComponent::GetScaleBounds() const
```

Границы Ctags · строки 38–41

```
40 Возвращает Bounds
```

<a id="sym-314223"></a>

## UPVScaleVisualizationComponent::SetScaleBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.cpp, строка 43 · function

```
void UPVScaleVisualizationComponent::SetScaleBounds(const FBoxSphereBounds & InBounds)
```

AST · строки 43–47

```
45 Записывает в Bounds значение InBounds
46 Вызывает UpdateScaleVisualizations()
```

<a id="sym-314224"></a>

## UPVScaleVisualizationComponent::GetTextRenderComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.cpp, строка 49 · function

```
TObjectPtr<UTextRenderComponent> UPVScaleVisualizationComponent::GetTextRenderComponent(int32 Index) const
```

Возвращает результат индексирования TextRenderComponents значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа TextRenderComponents.

AST · строки 49–52

```
51 Возвращает TextRenderComponents[Index]
```

<a id="sym-314225"></a>

## UPVScaleVisualizationComponent::GetTextRenderComponents

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.cpp, строка 54 · function

```
const TStaticArray<TObjectPtr<UTextRenderComponent>,3> & UPVScaleVisualizationComponent::GetTextRenderComponents() const
```

Границы Ctags · строки 54–57

```
56 Возвращает TextRenderComponents
```

<a id="sym-314226"></a>

## UPVScaleVisualizationComponent::OnRegister

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.cpp, строка 59 · function

```
void UPVScaleVisualizationComponent::OnRegister()
```

AST · строки 59–63

```
61 Вызывает Super::OnRegister()
62 Вызывает UpdateScaleVisualizations()
```

<a id="sym-314227"></a>

## UPVScaleVisualizationComponent::UpdateScaleVisualizations

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.cpp, строка 65 · function

```
void UPVScaleVisualizationComponent::UpdateScaleVisualizations()
```

AST · строки 65–151

```
67 Если (!GetWorld())
69   Завершает вызов без значения
72 Вызывает Flush()
74 Объявляет — const auto WorldToMetersScale = GetWorld()->GetWorldSettings()->WorldToMeters;
75 Объявляет — const double TextSize = (Bounds.BoxExtent.X + Bounds.BoxExtent.Y + Bounds.BoxExtent.Z) * 20.0f / 3.0f / WorldToMetersScale;
78 Объявляет — FVector StartPosition = Bounds.Origin;
79 Обновляет StartPosition.X операцией -= с Bounds.BoxExtent.X
80 Обновляет StartPosition.Y операцией -= с Bounds.BoxExtent.Y
81 Записывает в StartPosition.Z значение 0
83 Объявляет — FVector EndPosition = Bounds.Origin;
84 Обновляет EndPosition.X операцией += с Bounds.BoxExtent.X
85 Обновляет EndPosition.Y операцией -= с Bounds.BoxExtent.Y
86 Записывает в EndPosition.Z значение 0
88 Объявляет — const double Length = (Bounds.BoxExtent.X * 2.0f) / WorldToMetersScale;
89 Объявляет — const TObjectPtr<UTextRenderComponent> TextRenderComponent = GetTextRenderComponent(0);
91 Вызывает TextRenderComponent->SetWorldLocation(EndPosition)
92 Вызывает TextRenderComponent->SetWorldRotation(FRotator(0, 90, 0))
93 Вызывает TextRenderComponent->SetTextRenderColor(FLinearColor::Red.ToFColorSRGB())
94 Вызывает TextRenderComponent->SetHorizontalAlignment(EHTA_Left)
95 Вызывает TextRenderComponent->SetVerticalAlignment(EVRTA_TextBottom)
96 Вызывает TextRenderComponent->SetWorldSize(TextSize)
97 Вызывает TextRenderComponent->SetMaterial(0, LoadObject<UMaterialInterface>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/ScaleTextMaterial.ScaleTextMaterial")))
98 Вызывает TextRenderComponent->SetText(FText::FromString(FString::Printf(TEXT("%.2fm"), Length)))
100 Вызывает AddLine(StartPosition, EndPosition, FLinearColor::Red, ESceneDepthPriorityGroup::SDPG_World)
104 Объявляет — FVector StartPosition = Bounds.Origin;
105 Обновляет StartPosition.X операцией -= с Bounds.BoxExtent.X
106 Обновляет StartPosition.Y операцией -= с Bounds.BoxExtent.Y
107 Записывает в StartPosition.Z значение 0
109 Объявляет — FVector EndPosition = Bounds.Origin;
110 Обновляет EndPosition.X операцией -= с Bounds.BoxExtent.X
111 Обновляет EndPosition.Y операцией += с Bounds.BoxExtent.Y
112 Записывает в EndPosition.Z значение 0
114 Объявляет — const double Length = (Bounds.BoxExtent.Y * 2.0f) / WorldToMetersScale;
115 Объявляет — const TObjectPtr<UTextRenderComponent> TextRenderComponent = GetTextRenderComponent(1);
116 Вызывает TextRenderComponent->SetWorldLocation(EndPosition)
117 Вызывает TextRenderComponent->SetTextRenderColor(FColor::Green)
118 Вызывает TextRenderComponent->SetHorizontalAlignment(EHTA_Right)
119 Вызывает TextRenderComponent->SetVerticalAlignment(EVRTA_TextBottom)
120 Вызывает TextRenderComponent->SetWorldSize(TextSize)
121 Вызывает TextRenderComponent->SetMaterial(0, LoadObject<UMaterialInterface>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/ScaleTextMaterial.ScaleTextMaterial")))
122 Вызывает TextRenderComponent->SetText(FText::FromString(FString::Printf(TEXT("%.2fm"), Length)))
124 Вызывает AddLine(StartPosition, EndPosition, FLinearColor::Green, ESceneDepthPriorityGroup::SDPG_World)
128 Объявляет — FVector StartPosition = Bounds.Origin;
129 Обновляет StartPosition.X операцией -= с Bounds.BoxExtent.X
130 Обновляет StartPosition.Y операцией -= с Bounds.BoxExtent.Y
131 Обновляет StartPosition.Z операцией -= с Bounds.BoxExtent.Z
133 Объявляет — FVector EndPosition = Bounds.Origin;
134 Обновляет EndPosition.X операцией -= с Bounds.BoxExtent.X
135 Обновляет EndPosition.Y операцией -= с Bounds.BoxExtent.Y
136 Обновляет EndPosition.Z операцией += с Bounds.BoxExtent.Z
138 Объявляет — const double Length = (Bounds.BoxExtent.Z * 2.0f) / WorldToMetersScale;
139 Объявляет — const TObjectPtr<UTextRenderComponent> TextRenderComponent = GetTextRenderComponent(2);
140 Вызывает TextRenderComponent->SetWorldLocation(EndPosition)
141 Вызывает TextRenderComponent->SetWorldRotation(FRotator(0, 45, 0))
142 Вызывает TextRenderComponent->SetTextRenderColor(FLinearColor::Blue.ToFColorSRGB())
143 Вызывает TextRenderComponent->SetHorizontalAlignment(EHTA_Center)
144 Вызывает TextRenderComponent->SetVerticalAlignment(EVRTA_TextBottom)
145 Вызывает TextRenderComponent->SetWorldSize(TextSize)
146 Вызывает TextRenderComponent->SetMaterial(0, LoadObject<UMaterialInterface>(nullptr, TEXT("/ProceduralVegetationEditor/Materials/ScaleTextMaterial.ScaleTextMaterial")))
147 Вызывает TextRenderComponent->SetText(FText::FromString(FString::Printf(TEXT("%.2fm"), Length)))
149 Вызывает AddLine(StartPosition, EndPosition, FLinearColor::Blue, ESceneDepthPriorityGroup::SDPG_World)
```

<a id="sym-314228"></a>

## UPVScaleVisualizationComponent::UPVScaleVisualizationComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.h, строка 20 · prototype

```
UPVScaleVisualizationComponent::UPVScaleVisualizationComponent()
```

[Разбор связанной реализации](symbols-0315.md#sym-314220)

<a id="sym-314229"></a>

## UPVScaleVisualizationComponent::GetScaleBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.h, строка 22 · prototype

```
FBoxSphereBounds & UPVScaleVisualizationComponent::GetScaleBounds()
```

[Разбор связанной реализации](symbols-0315.md#sym-314221)

<a id="sym-314230"></a>

## UPVScaleVisualizationComponent::GetScaleBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.h, строка 23 · prototype

```
const FBoxSphereBounds & UPVScaleVisualizationComponent::GetScaleBounds() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314222)

<a id="sym-314231"></a>

## UPVScaleVisualizationComponent::SetScaleBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.h, строка 24 · prototype

```
void UPVScaleVisualizationComponent::SetScaleBounds(const FBoxSphereBounds & InBounds)
```

[Разбор связанной реализации](symbols-0315.md#sym-314223)

<a id="sym-314232"></a>

## UPVScaleVisualizationComponent::GetTextRenderComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.h, строка 26 · prototype

```
TObjectPtr<UTextRenderComponent> UPVScaleVisualizationComponent::GetTextRenderComponent(int32 Index) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314224)

<a id="sym-314233"></a>

## UPVScaleVisualizationComponent::GetTextRenderComponents

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.h, строка 27 · prototype

```
const TStaticArray<TObjectPtr<UTextRenderComponent>,3> & UPVScaleVisualizationComponent::GetTextRenderComponents() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314225)

<a id="sym-314234"></a>

## UPVScaleVisualizationComponent::OnRegister

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.h, строка 29 · prototype

```
void UPVScaleVisualizationComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0315.md#sym-314226)

<a id="sym-314235"></a>

## UPVScaleVisualizationComponent::UpdateScaleVisualizations

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVScaleVisualizationComponent.h, строка 31 · prototype

```
void UPVScaleVisualizationComponent::UpdateScaleVisualizations()
```

[Разбор связанной реализации](symbols-0315.md#sym-314227)

<a id="sym-314236"></a>

## UPVSkeletonVisualizerComponent::UPVSkeletonVisualizerComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 27 · function

```
UPVSkeletonVisualizerComponent::UPVSkeletonVisualizerComponent()
```

AST · строки 27–73

```
29 Записывает в bAutoActivate значение true
30 Записывает в bTickInEditor значение true
31 Записывает в PrimaryComponentTick.bCanEverTick значение true
32 Записывает в bUseEditorCompositing значение true
33 Вызывает SetGenerateOverlapEvents(false)
34 Вызывает SetIgnoreStreamingManagerUpdate(true)
36 Записывает в bUseMeshPreview значение GetDefault<UPVEditorSettings>()->bUseMeshSkeletonPreview
38 Записывает в BBox значение FBox(ForceInit)
39 Записывает в Bounds значение FBoxSphereBounds(FVector::ZeroVector, FVector::OneVector, 1)
41 Записывает в PointMeshInstancer значение CreateDefaultSubobject<UInstancedStaticMeshComponent>(TEXT("PointSpheresISM"))
42 Вызывает PointMeshInstancer->SetupAttachment(this)
43 Вызывает PointMeshInstancer->SetCollisionEnabled(ECollisionEnabled::NoCollision)
44 Вызывает PointMeshInstancer->SetNumCustomDataFloats(3)
45 Записывает в PointMeshInstancer->bHasPerInstanceHitProxies значение true
48 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> SphereMeshFinder(TEXT("/Engine/BasicShapes/Sphere"));
49 Если (SphereMeshFinder.Succeeded())
51   Вызывает PointMeshInstancer->SetStaticMesh(SphereMeshFinder.Object)
53 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> PointMaterial( TEXT("/ProceduralVegetationEditor/Materials/PointMaterial.PointMaterial") );
56 Если (PointMaterial.Succeeded())
58   Вызывает PointMeshInstancer->SetMaterial(0, PointMaterial.Object)
61 Записывает в PreviewMeshComponent значение CreateDefaultSubobject<UDynamicMeshComponent>(TEXT("PreviewMesh"))
62 Вызывает PreviewMeshComponent->SetupAttachment(this)
63 Вызывает PreviewMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
64 Вызывает PreviewMeshComponent->SetEnableFlatShading(true)
65 Вызывает PreviewMeshComponent->SetNumMaterials(1)
67 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> EdgeMaterial( TEXT("/ProceduralVegetationEditor/Materials/PreviewTrunkMaterial.PreviewTrunkMaterial"));
69 Если (EdgeMaterial.Succeeded())
71   Вызывает PreviewMeshComponent->SetMaterial(0, EdgeMaterial.Object)
```

<a id="sym-314237"></a>

## UPVSkeletonVisualizerComponent::GetCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 75 · function

```
const FManagedArrayCollection * UPVSkeletonVisualizerComponent::GetCollection() const
```

AST · строки 75–78

```
77 Возвращает SkeletonCollection
```

<a id="sym-314238"></a>

## UPVSkeletonVisualizerComponent::SetCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 80 · function

```
void UPVSkeletonVisualizerComponent::SetCollection(const FManagedArrayCollection * const InSkeletonCollection)
```

AST · строки 80–89

```
82 Если (InSkeletonCollection == nullptr)
84   Завершает вызов без значения
87 Записывает в SkeletonCollection значение InSkeletonCollection
88 Вызывает RebuildSkeleton()
```

<a id="sym-314239"></a>

## UPVSkeletonVisualizerComponent::RebuildSkeleton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 91 · function

```
void UPVSkeletonVisualizerComponent::RebuildSkeleton()
```

AST · строки 91–227

```
93 Если (!SkeletonCollection)
95   Завершает вызов без значения
98 Объявляет — const PV::Facades::FBranchFacade BranchFacade(*SkeletonCollection);
99 Объявляет — const PV::Facades::FPointFacade PointFacade(*SkeletonCollection);
100 Если (!BranchFacade.IsValid() || !PointFacade.IsValid())
102   Вызывает UE_LOGF(LogProceduralVegetationEditor, Error, "Failed to setup data viewport, Collection data is not valid for Procedural Vegetation.")
103   Завершает вызов без значения
106 Объявляет — const float PointScaleBias = GetDefault<UPVEditorSettings>()->PointScaleBias;
108 Объявляет — TArray<FLinearColor> PointColors = GetVisualizationColors();
109 Объявляет — const FLinearColor DefaultColor = GetDefault<UPVEditorSettings>()->SkeletonDefaultColor;
111 Объявляет — const TManagedArray<FVector3f>& PointsPositions = PointFacade.GetPositions();
113 Вызывает Flush()
115 Вызывает PointMeshInstancer->ClearInstances()
116 Вызывает InstanceToPointData.Reset(PointsPositions.Num())
118 Объявляет — const bool bHasVisualizationMode = CurrentVisualizationMode != ESkeletonVisualizationModes::None;
120 Если (bUseMeshPreview)
122   Объявляет — const TManagedArray<float>& PointScales = PointFacade.GetPointScales();
124   Вызывает PointMeshInstancer->SetVisibility(true)
125   Вызывает PreviewMeshComponent->SetVisibility(true)
127   Объявляет — UE::Geometry::FDynamicMesh3 PreviewMesh;
129   Вызывает PreviewMesh.EnableAttributes()
130   Вызывает PreviewMesh.Attributes()->EnableMaterialID()
131   Вызывает PreviewMesh.Attributes()->EnablePrimaryColors()
133   Записывает в EdgeMeshGenerator значение MakeUnique<PV::Visualizations::FPVEdgeMeshGenerator>(&PreviewMesh)
135   Объявляет — auto& BranchIndexAttribute = PV::EditorCommon::BranchIndexAttribute.GetOrAttachAttribute(PreviewMesh);
136   Объявляет — auto& BranchPointIndexAttribute = PV::EditorCommon::BranchPointIndexAttribute.GetOrAttachAttribute(PreviewMesh);
138   Объявляет — PV::Visualizations::FPVAppendMeshResult AppendMeshResult;
139   Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
141     Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
142     Объявляет — bool bIsTrunk = BranchFacade.IsTrunk(BranchIndex);
144     Объявляет — FTransform PreviousTransform;
145     Объявляет — FLinearColor PreviousColor = FLinearColor::White;
146     Цикл — for (int32 BranchPointIndex = 0; BranchPointIndex < BranchPoints.Num(); ++BranchPointIndex)
148       Объявляет — const int32 IndexA = BranchPoints[BranchPointIndex];
149       Объявляет — const int32 PointBudNumber = PointFacade.GetBudNumber(IndexA);
150       Объявляет — FVector PositionA = FVector(PointsPositions[IndexA]);
151       Если (OnDrawPoint.IsBound() && PointBudNumber != INDEX_NONE)
153         Если (!OnDrawPoint.Execute(PointBudNumber, PositionA))
155           Выходит из ближайшего цикла или switch — break;
159       Обновляет BBox операцией += с PositionA
160       Объявляет — const FVector PointScaleA = FVector(FMath::Max(PointScales[IndexA], PV::EditorCommon::PointMinScale));
161       Объявляет — const FLinearColor ColorA = bHasVisualizationMode ? PointColors[IndexA] : DefaultColor;
162       Объявляет — FTransform TransformA(FQuat::Identity, PositionA, PointScaleA);
164       Если (bIsTrunk || BranchPointIndex != 0)
165         Операция — [[likely]] { const int32 InstanceIndex = PointMeshInstancer->AddInstance(TransformA.GetScaled(PointScaleBias / 50.0f)); PointMeshInstancer->SetCustomDataValue(InstanceIndex, 0, ColorA.R, false); PointMeshInstancer->SetCustomDataValue(InstanceIndex, 1, ColorA.G, false); PointMeshInstancer->SetCustomDataValue(InstanceIndex, 2, ColorA.B, false); InstanceToPointData.Insert({BranchIndex, BranchPointIndex}, InstanceIndex); }
174       Если (BranchPointIndex - 1 >= 0)
175         Операция — [[likely]] { const FVector Dir = (PositionA - PreviousTransform.GetLocation()).GetSafeNormal(); FQuat Rotation = FRotationMatrix::MakeFromZ(Dir).ToQuat(); FTransform TopTransform = TransformA; TopTransform.SetLocation(TopTransform.GetLocation() - Dir * (PointScaleBias / 2.0f) * TopTransform.GetScale3D().X); TopTransform.SetRotation(Rotation); PreviousTransform.SetLocation(PreviousTransform.GetLocation() + Dir * (PointScaleBias / 2.0f) * PreviousTransform.GetScale3D().X); PreviousTransform.SetRotation(Rotation); AppendMeshResult = EdgeMeshGenerator->AddToMesh(PreviousTransform, TopTransform, PreviousColor, ColorA); for (const int32 VertexID : AppendMeshResult.VertexIDs) { BranchIndexAttribute.SetValue(VertexID, BranchIndex); BranchPointIndexAttribute.SetValue(VertexID, BranchPointIndex - 1); } }
194       Записывает в PreviousTransform значение TransformA
195       Записывает в PreviousColor значение ColorA
199   Вызывает PointMeshInstancer->MarkRenderStateDirty()
200   Вызывает PreviewMeshComponent->SetMesh(MoveTemp(PreviewMesh))
201   Если (bBuildOctree)
203     Вызывает EdgeMeshOctree.SetMesh(PreviewMeshComponent->GetMesh())
206 Иначе
208   Вызывает PreviewMeshComponent->SetVisibility(false)
211   Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
213     Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
214     Объявляет — FVector PreviousPosition = FVector(PointsPositions[BranchPoints[0]]);
215     Обновляет BBox операцией += с PreviousPosition
216     Цикл — for (int32 BranchPointIndex = 1; BranchPointIndex < BranchPoints.Num(); ++BranchPointIndex)
218       Объявляет — const int32 PointIndex = BranchPoints[BranchPointIndex];
219       Объявляет — const FVector CurrentPosition = FVector(PointsPositions[PointIndex]);
220       Объявляет — const FLinearColor PointColor = bHasVisualizationMode ? PointColors[PointIndex] : DefaultColor;
221       Вызывает AddLine(PreviousPosition, CurrentPosition, PointColor, ESceneDepthPriorityGroup::SDPG_World, EPointDrawSettings::End)
222       Записывает в PreviousPosition значение CurrentPosition
223       Обновляет BBox операцией += с CurrentPosition
```

<a id="sym-314240"></a>

## UPVSkeletonVisualizerComponent::GetDynamicMeshComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 229 · function

```
TObjectPtr<UDynamicMeshComponent> UPVSkeletonVisualizerComponent::GetDynamicMeshComponent() const
```

AST · строки 229–232

```
231 Возвращает PreviewMeshComponent
```

<a id="sym-314241"></a>

## UPVSkeletonVisualizerComponent::GetDynamicMeshOctree

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 234 · function

```
const UE::Geometry::FDynamicMeshAABBTree3 & UPVSkeletonVisualizerComponent::GetDynamicMeshOctree() const
```

Границы Ctags · строки 234–237

```
236 Возвращает EdgeMeshOctree
```

<a id="sym-314242"></a>

## UPVSkeletonVisualizerComponent::GetPointMeshInstancerComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 239 · function

```
TObjectPtr<UInstancedStaticMeshComponent> UPVSkeletonVisualizerComponent::GetPointMeshInstancerComponent() const
```

AST · строки 239–242

```
241 Возвращает PointMeshInstancer
```

<a id="sym-314243"></a>

## UPVSkeletonVisualizerComponent::GetPointDataFromInstanceIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 244 · function

```
bool UPVSkeletonVisualizerComponent::GetPointDataFromInstanceIndex(const int32 InstanceIndex,int32 & BranchIndex,int32 & BranchPointIndex)
```

AST · строки 244–253

```
246 Если (InstanceToPointData.IsValidIndex(InstanceIndex))
248   Записывает в BranchIndex значение InstanceToPointData[InstanceIndex].Get<0>()
249   Записывает в BranchPointIndex значение InstanceToPointData[InstanceIndex].Get<1>()
250   Возвращает true
252 Возвращает false
```

<a id="sym-314244"></a>

## UPVSkeletonVisualizerComponent::GetVisualizationMode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 255 · function

```
ESkeletonVisualizationModes UPVSkeletonVisualizerComponent::GetVisualizationMode() const
```

AST · строки 255–258

```
257 Возвращает CurrentVisualizationMode
```

<a id="sym-314245"></a>

## UPVSkeletonVisualizerComponent::SetVisualizationMode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 260 · function

```
void UPVSkeletonVisualizerComponent::SetVisualizationMode(ESkeletonVisualizationModes InMode)
```

AST · строки 260–267

```
262 Если (CurrentVisualizationMode != InMode)
264   Записывает в CurrentVisualizationMode значение InMode
265   Вызывает RebuildSkeleton()
```

<a id="sym-314246"></a>

## UPVSkeletonVisualizerComponent::SetUseMeshPreview

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 270 · function

```
void UPVSkeletonVisualizerComponent::SetUseMeshPreview(bool bInUseMeshPreview)
```

AST · строки 270–277

```
272 Если (bUseMeshPreview != bInUseMeshPreview)
274   Записывает в bUseMeshPreview значение bInUseMeshPreview
275   Вызывает RebuildSkeleton()
```

<a id="sym-314247"></a>

## UPVSkeletonVisualizerComponent::IsUsingMeshPreview

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 279 · function

```
bool UPVSkeletonVisualizerComponent::IsUsingMeshPreview() const
```

AST · строки 279–282

```
281 Возвращает bUseMeshPreview
```

<a id="sym-314248"></a>

## UPVSkeletonVisualizerComponent::HasOctree

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 284 · function

```
bool UPVSkeletonVisualizerComponent::HasOctree() const
```

AST · строки 284–287

```
286 Возвращает bBuildOctree && EdgeMeshOctree.GetMesh()
```

<a id="sym-314249"></a>

## UPVSkeletonVisualizerComponent::SetBuildOctree

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 289 · function

```
void UPVSkeletonVisualizerComponent::SetBuildOctree(const bool bInBuildOctree)
```

AST · строки 289–305

```
291 Если (bBuildOctree == bInBuildOctree)
293   Завершает вызов без значения
295 Если (bInBuildOctree && PreviewMeshComponent && PreviewMeshComponent->GetMesh())
297   Вызывает EdgeMeshOctree.SetMesh(PreviewMeshComponent->GetMesh(), true)
298   Записывает в bBuildOctree значение true
300 Иначе
302   Вызывает EdgeMeshOctree.SetMesh(nullptr, false)
303   Записывает в bBuildOctree значение false
```

<a id="sym-314250"></a>

## UPVSkeletonVisualizerComponent::GetVisualizationColors

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.cpp, строка 307 · function

```
TArray<FLinearColor> UPVSkeletonVisualizerComponent::GetVisualizationColors() const
```

AST · строки 307–338

```
309 Объявляет — const int32 NumPoints = SkeletonCollection->NumElements(PV::GroupNames::PointGroup);
311 Объявляет — TArray<FLinearColor> PointColors;
312 Вызывает PointColors.Init(FLinearColor::White, NumPoints)
314 Объявляет — TArray<float> VisualizationValues = PV::Facades::FTreeFacade::GetVisualizationValues(*SkeletonCollection, CurrentVisualizationMode);
316 Если (VisualizationValues.IsEmpty())
318   Возвращает PointColors
321 Объявляет — const float MaxValue = *Algo::MaxElement(VisualizationValues);
322 Объявляет — const float MinValue = *Algo::MinElement(VisualizationValues);
323 Объявляет — const float Range = MaxValue - MinValue;
325 Если (Range < UE_SMALL_NUMBER)
327   Вызывает PointColors.Init(FLinearColor::Black, NumPoints)
329 Иначе
331   Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
333     Записывает в PointColors[Index] значение PV::Utilities::GetRandomHueColor(1 - VisualizationValues[Index])
337 Возвращает PointColors
```

<a id="sym-314251"></a>

## UPVSkeletonVisualizerComponent::UPVSkeletonVisualizerComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 28 · prototype

```
UPVSkeletonVisualizerComponent::UPVSkeletonVisualizerComponent()
```

[Разбор связанной реализации](symbols-0315.md#sym-314236)

<a id="sym-314252"></a>

## UPVSkeletonVisualizerComponent::GetCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 30 · prototype

```
const FManagedArrayCollection * UPVSkeletonVisualizerComponent::GetCollection() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314237)

<a id="sym-314253"></a>

## UPVSkeletonVisualizerComponent::SetCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 31 · prototype

```
void UPVSkeletonVisualizerComponent::SetCollection(const FManagedArrayCollection * const InSkeletonCollection)
```

[Разбор связанной реализации](symbols-0315.md#sym-314238)

<a id="sym-314254"></a>

## UPVSkeletonVisualizerComponent::RebuildSkeleton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 33 · prototype

```
void UPVSkeletonVisualizerComponent::RebuildSkeleton()
```

[Разбор связанной реализации](symbols-0315.md#sym-314239)

<a id="sym-314255"></a>

## UPVSkeletonVisualizerComponent::GetDynamicMeshComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 35 · prototype

```
TObjectPtr<UDynamicMeshComponent> UPVSkeletonVisualizerComponent::GetDynamicMeshComponent() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314240)

<a id="sym-314256"></a>

## UPVSkeletonVisualizerComponent::GetDynamicMeshOctree

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 36 · prototype

```
const UE::Geometry::FDynamicMeshAABBTree3 & UPVSkeletonVisualizerComponent::GetDynamicMeshOctree() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314241)

<a id="sym-314257"></a>

## UPVSkeletonVisualizerComponent::GetPointMeshInstancerComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 38 · prototype

```
TObjectPtr<UInstancedStaticMeshComponent> UPVSkeletonVisualizerComponent::GetPointMeshInstancerComponent() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314242)

<a id="sym-314258"></a>

## UPVSkeletonVisualizerComponent::GetPointDataFromInstanceIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 40 · prototype

```
bool UPVSkeletonVisualizerComponent::GetPointDataFromInstanceIndex(const int32 InstanceIndex,int32 & BranchIndex,int32 & BranchPointIndex)
```

[Разбор связанной реализации](symbols-0315.md#sym-314243)

<a id="sym-314259"></a>

## UPVSkeletonVisualizerComponent::GetVisualizationMode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 42 · prototype

```
ESkeletonVisualizationModes UPVSkeletonVisualizerComponent::GetVisualizationMode() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314244)

<a id="sym-314260"></a>

## UPVSkeletonVisualizerComponent::SetVisualizationMode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 43 · prototype

```
void UPVSkeletonVisualizerComponent::SetVisualizationMode(ESkeletonVisualizationModes InMode)
```

[Разбор связанной реализации](symbols-0315.md#sym-314245)

<a id="sym-314261"></a>

## UPVSkeletonVisualizerComponent::SetUseMeshPreview

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 45 · prototype

```
void UPVSkeletonVisualizerComponent::SetUseMeshPreview(bool bInUseMeshPreview)
```

[Разбор связанной реализации](symbols-0315.md#sym-314246)

<a id="sym-314262"></a>

## UPVSkeletonVisualizerComponent::IsUsingMeshPreview

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 46 · prototype

```
bool UPVSkeletonVisualizerComponent::IsUsingMeshPreview() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314247)

<a id="sym-314263"></a>

## UPVSkeletonVisualizerComponent::HasOctree

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 48 · prototype

```
bool UPVSkeletonVisualizerComponent::HasOctree() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314248)

<a id="sym-314264"></a>

## UPVSkeletonVisualizerComponent::SetBuildOctree

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 49 · prototype

```
void UPVSkeletonVisualizerComponent::SetBuildOctree(bool bInBuildOctree)
```

[Разбор связанной реализации](symbols-0315.md#sym-314249)

<a id="sym-314265"></a>

## UPVSkeletonVisualizerComponent::GetVisualizationColors

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 51 · prototype

```
TArray<FLinearColor> UPVSkeletonVisualizerComponent::GetVisualizationColors() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314250)

<a id="sym-314266"></a>

## UPVSkeletonVisualizerComponent::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/PVSkeletonVisualizerComponent.h, строка 53 · prototype

```
UPVSkeletonVisualizerComponent::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnDrawPoint,const int32,FVector &)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDrawPoint,const int32,FVector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-314267"></a>

## SPVCreateDialog::Construct

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.cpp, строка 16 · function

```
void SPVCreateDialog::Construct(const FArguments & InArgs)
```

AST · строки 16–126

```
18 Записывает в WeakParentWindow значение InArgs._ParentWindow
20 Записывает в bPressedOk значение false
21 Записывает в bCreateNew значение false
23 Объявляет — TSharedRef<SVerticalBox> Container = SNew(SVerticalBox);
25 Объявляет — FName SampleTreesVirtualPath;
26 Вызывает IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual("/ProceduralVegetationEditor", SampleTreesVirtualPath)
28 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
30 Объявляет — FAssetPickerConfig AssetPickerConfig;
31 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UProceduralVegetation::StaticClass()->GetClassPathName())
32 Вызывает AssetPickerConfig.Filter.PackagePaths.Add(SampleTreesVirtualPath)
33 Записывает в AssetPickerConfig.Filter.bRecursivePaths значение true
35 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Tile
36 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
38 Записывает в AssetPickerConfig.bForceShowEngineContent значение true
39 Записывает в AssetPickerConfig.bForceShowPluginContent значение true
40 Записывает в AssetPickerConfig.bCanShowReadOnlyFolders значение false
41 Записывает в AssetPickerConfig.bCanShowFolders значение false
42 Записывает в AssetPickerConfig.bCanShowDevelopersFolder значение false
43 Записывает в AssetPickerConfig.bCanShowClasses значение false
44 Записывает в AssetPickerConfig.bAddFilterUI значение false
45 Записывает в AssetPickerConfig.bAllowDragging значение false
46 Записывает в AssetPickerConfig.bAllowRename значение false
47 Вызывает AssetPickerConfig.OnAssetSelected.BindLambda( [this](const FAssetData& AssetData) { SelectedProceduralVegetation = AssetData; } )
54 Операция — Container ->AddSlot() .AutoHeight() [ SNew(SExpandableArea) .BorderImage(FStyleDefaults::GetNoBrush()) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(5.0f, 3.0f)) .AllowAnimatedTransition(false) .HeaderContent() [ SNew(STextBlock) .Text(NSLOCTEXT("SPVCreateDialog", "SampleProceduralVegetationAreaTitle", "Sample Procedural Vegetation")) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] .BodyContent() [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
76 Операция — Container ->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SButton) .Text(NSLOCTEXT("SPVCreateDialog", "ProceduralVegetationCreateNewButton", "Create New Procedural Vegetation")) .HAlign(HAlign_Center) .OnClicked(this, &SPVCreateDialog::OnProceduralVegetationCreateNew) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) + SUniformGridPanel::Slot(0, 0) [ SNew(SPrimaryButton) .Text(NSLOCTEXT("SPVCreateDialog", "ProceduralVegetationCreateButton", "Create")) .IsEnabled(this, &SPVCreateDialog::GetCreateButtonEnabled) .OnClicked(this, &SPVCreateDialog::OnProceduralVegetationCreate) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .Text(NSLOCTEXT("SPVCreateDialog", "ProceduralVegetationCancelButton", "Cancel")) .HAlign(HAlign_Center) .OnClicked(this, &SPVCreateDialog::OnProceduralVegetationCancelled) ] ] ]
114 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ SNew(SBox) .WidthOverride(610.0f) [ Container ] ] ]
```

<a id="sym-314268"></a>

## SPVCreateDialog::Construct::__anonb3db1beb0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.cpp, строка 49 · function

```
SPVCreateDialog::Construct::__anonb3db1beb0102(const FAssetData& AssetData)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Записывает в SelectedProceduralVegetation значение AssetData
```

<a id="sym-314269"></a>

## SPVCreateDialog::OpenCreateModal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.cpp, строка 128 · function

```
bool SPVCreateDialog::OpenCreateModal(const FText & TitleText,TObjectPtr<UProceduralVegetation> & SampleProceduralVegetation)
```

AST · строки 128–159

```
130 Объявляет — TSharedRef<SWindow> CreateWindow = SNew(SWindow) .Title(TitleText) .SizingRule(ESizingRule::Autosized) .ClientSize(FVector2D(0.f, 610.f)) .SupportsMaximize(false) .SupportsMinimize(false);
137 Объявляет — TSharedRef<SPVCreateDialog> CreateDialog = SNew(SPVCreateDialog) .ParentWindow(CreateWindow);
140 Вызывает CreateWindow->SetContent(CreateDialog)
142 Вызывает GEditor->EditorAddModalWindow(CreateWindow)
144 Если (CreateDialog->bPressedOk)
146   Если (CreateDialog->bCreateNew)
148     Записывает в SampleProceduralVegetation значение nullptr
149     Возвращает true
151   Если (CreateDialog->SelectedProceduralVegetation.IsValid())
153     Записывает в SampleProceduralVegetation значение Cast<UProceduralVegetation>(CreateDialog->SelectedProceduralVegetation.GetAsset())
154     Возвращает true
158 Возвращает false
```

<a id="sym-314270"></a>

## SPVCreateDialog::GetCreateButtonEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.cpp, строка 161 · function

```
bool SPVCreateDialog::GetCreateButtonEnabled() const
```

AST · строки 161–169

```
163 Объявляет — bool ButtonEnabled = false;
164 Если (SelectedProceduralVegetation.IsValid())
166   Записывает в ButtonEnabled значение true
168 Возвращает ButtonEnabled
```

<a id="sym-314271"></a>

## SPVCreateDialog::OnProceduralVegetationCreate

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.cpp, строка 171 · function

```
FReply SPVCreateDialog::OnProceduralVegetationCreate()
```

AST · строки 171–180

```
173 Записывает в bPressedOk значение true
174 Записывает в bCreateNew значение false
175 Если (WeakParentWindow.IsValid())
177   Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
179 Возвращает FReply::Handled()
```

<a id="sym-314272"></a>

## SPVCreateDialog::OnProceduralVegetationCreateNew

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.cpp, строка 182 · function

```
FReply SPVCreateDialog::OnProceduralVegetationCreateNew()
```

AST · строки 182–191

```
184 Записывает в bPressedOk значение true
185 Записывает в bCreateNew значение true
186 Если (WeakParentWindow.IsValid())
188   Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
190 Возвращает FReply::Handled()
```

<a id="sym-314273"></a>

## SPVCreateDialog::OnProceduralVegetationCancelled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.cpp, строка 193 · function

```
FReply SPVCreateDialog::OnProceduralVegetationCancelled()
```

AST · строки 193–200

```
195 Если (WeakParentWindow.IsValid())
197   Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
199 Возвращает FReply::Handled()
```

<a id="sym-314274"></a>

## SPVCreateDialog::SLATE_BEGIN_ARGS

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.h, строка 14 · function

```
SPVCreateDialog::SLATE_BEGIN_ARGS(SPVCreateDialog)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-314275"></a>

## SPVCreateDialog::GetCreateButtonEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.h, строка 20 · prototype

```
bool SPVCreateDialog::GetCreateButtonEnabled() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314270)

<a id="sym-314276"></a>

## SPVCreateDialog::OnProceduralVegetationCreate

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.h, строка 22 · prototype

```
FReply SPVCreateDialog::OnProceduralVegetationCreate()
```

[Разбор связанной реализации](symbols-0315.md#sym-314271)

<a id="sym-314277"></a>

## SPVCreateDialog::OnProceduralVegetationCreateNew

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.h, строка 23 · prototype

```
FReply SPVCreateDialog::OnProceduralVegetationCreateNew()
```

[Разбор связанной реализации](symbols-0315.md#sym-314272)

<a id="sym-314278"></a>

## SPVCreateDialog::OnProceduralVegetationCancelled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.h, строка 24 · prototype

```
FReply SPVCreateDialog::OnProceduralVegetationCancelled()
```

[Разбор связанной реализации](symbols-0315.md#sym-314273)

<a id="sym-314279"></a>

## SPVCreateDialog::Construct

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.h, строка 27 · prototype

```
void SPVCreateDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0315.md#sym-314267)

<a id="sym-314280"></a>

## SPVCreateDialog::OpenCreateModal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVCreateDialog.h, строка 29 · prototype

```
bool SPVCreateDialog::OpenCreateModal(const FText & TitleText,TObjectPtr<UProceduralVegetation> & SampleProceduralVegetation)
```

[Разбор связанной реализации](symbols-0315.md#sym-314269)

<a id="sym-314281"></a>

## SExportEntryStatRow::SLATE_BEGIN_ARGS

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 26 · function

```
SExportEntryStatRow::SLATE_BEGIN_ARGS(SExportEntryStatRow)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-314282"></a>

## SExportEntryStatRow::SLATE_ARGUMENT

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 29 · function

```
SExportEntryStatRow::SLATE_ARGUMENT(TSharedPtr<FStatType>,Item)
```

Границы Ctags · строки 29–36

```
34 Записывает в Item значение InArgs._Item
35 Вызывает SMultiColumnTableRow<TSharedPtr<FStatType>>::Construct(FSuperRowType::FArguments(), OwnerTableView)
```

<a id="sym-314283"></a>

## SExportEntryStatRow::GenerateWidgetForColumn

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 38 · function

```
TSharedRef<SWidget> SExportEntryStatRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 38–59

```
40 Если (!Item.IsValid())
42   Возвращает SNew(STextBlock).Text(FText::GetEmpty())
45 Если (ColumnName == "Name")
47   Возвращает SNew(STextBlock) .Text(Item->Key)
50 Иначе
50   Если (ColumnName == "Count")
52     Возвращает SNew(STextBlock) .Justification(ETextJustify::Right) .Text(FText::AsNumber(Item->Value))
57 Возвращает SNew(STextBlock) .Text(FText::FromString(TEXT("Invalid Column")))
```

<a id="sym-314284"></a>

## SPVExportSelectionDialog::Construct

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 65 · function

```
void SPVExportSelectionDialog::Construct(const FArguments & InArgs)
```

AST · строки 65–218

```
67 Записывает в ExportEntries значение InArgs._ExportEntries
69 Объявляет — const bool bIsAnyNodeSelected = Algo::AnyOf( ExportEntries, [](const TObjectPtr<UPVExportEntry>& ExportEntry) { return ExportEntry->bIsNodeSelected; } );
76 Вызывает OnExportTypeChanged( bIsAnyNodeSelected ? EPVExportType::Selected : EPVExportType::Batch )
82 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
83 Объявляет — FDetailsViewArgs DetailsViewArgs;
84 Записывает в DetailsViewArgs.bAllowSearch значение true
85 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
86 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
88 Вызывает SWindow::Construct( SWindow::FArguments() .Title(InArgs._Title) .SupportsMinimize(false) .SupportsMaximize(false) .ClientSize(FVector2D(800, 600) ) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2, 2, 2, 2) [ SNew(SSplitter) + SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::FractionOfParent) .Value(0.3f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Center) [ SNew(SSegmentedControl<EPVExportType>) .Value(this, &SPVExportSelectionDialog::GetExportType) .OnValueChanged(this, &SPVExportSelectionDialog::OnExportTypeChanged) + SSegmentedControl<EPVExportType>::Slot(EPVExportType::Batch) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTip(LOCTEXT("PVExportTypeBatchLabel", "Batch export all output nodes")) [ SNew(STextBlock) .Text(LOCTEXT("PVBatchExportLabel", "Batch")) ] + SSegmentedControl<EPVExportType>::Slot(EPVExportType::Selected) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTip(LOCTEXT("PVExportTypeSelectedLabel", "Export only selected output nodes in the graph")) [ SNew(STextBlock) .Text(LOCTEXT("PVSelectedExportLabel", "Selected")) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .VAlign(VAlign_Fill) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) + SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::FractionOfParent) .Value(0.73f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ExportEntriesTableView, SListView<TObjectPtr<UPVExportEntry>>) .ListItemsSource(&ExportEntries) .OnGenerateRow(this, &SPVExportSelectionDialog::OnGenerateExportItem) .OnSelectionChanged(this, &SPVExportSelectionDialog::OnExportEntrySelected) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) ] ] + SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::FractionOfParent) .Value(0.27f) [ SAssignNew(StatTableView, SListView<TSharedPtr<FStatType>>) .ListItemsSource(&CurrentExportEntryStats) .OnGenerateRow(this, &SPVExportSelectionDialog::OnGenerateStatItem) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column("Name") .DefaultLabel(FText::FromString("Export Stats")) .FillWidth(0.7f) + SHeaderRow::Column("Count") .DefaultLabel(FText::FromString("")) .FillWidth(0.3f) ) .SelectionMode(ESelectionMode::None) ] ] ] + SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::FractionOfParent) .Value(0.7f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ DetailsView.ToSharedRef() ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8.0f, 6.0f, 8.0f, 8.0f) [ SNew(SUniformGridPanel) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) + SUniformGridPanel::Slot(0, 0) [ SAssignNew(ExportButton, SPrimaryButton) .Text(LOCTEXT("Export", "Export")) .OnClicked(this, &SPVExportSelectionDialog::OnButtonClick, EAppReturnType::Ok) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SPVExportSelectionDialog::OnButtonClick, EAppReturnType::Cancel) ] ] ] )
214 Если (ExportEntriesTableView && ExportEntries.Num() > 0)
216   Вызывает ExportEntriesTableView->SetSelection(ExportEntries[0])
```

<a id="sym-314285"></a>

## SPVExportSelectionDialog::Construct::__anon15b9f7ff0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 72 · function

```
SPVExportSelectionDialog::Construct::__anon15b9f7ff0102(const TObjectPtr<UPVExportEntry>& ExportEntry)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает ExportEntry->bIsNodeSelected
```

<a id="sym-314286"></a>

## SPVExportSelectionDialog::OnGenerateExportItem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 220 · function

```
TSharedRef<ITableRow> SPVExportSelectionDialog::OnGenerateExportItem(TObjectPtr<UPVExportEntry> InExportEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 220–259

```
225 Объявляет — const FText OutputName = InExportEntry->Node->GetNodeTitle(EPCGNodeTitleType::FullTitle);
226 Возвращает SNew(STableRow<TObjectPtr<UPVExportEntry>>, OwnerTable) .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked_Lambda([=]() { return InExportEntry->bExport ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([=, this](const ECheckBoxState NewState) { InExportEntry->bExport = NewState == ECheckBoxState::Checked; SetExportType(); }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Justification(ETextJustify::Left) .Text(OutputName) ] ]
```

<a id="sym-314287"></a>

## SPVExportSelectionDialog::OnGenerateExportItem::__anon15b9f7ff0202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 237 · function

```
SPVExportSelectionDialog::OnGenerateExportItem::__anon15b9f7ff0202()
```

Лямбда AST · строки 237–241

```
236 Захват лямбды — [=]
238 Возвращает InExportEntry->bExport ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-314288"></a>

## SPVExportSelectionDialog::OnGenerateExportItem::__anon15b9f7ff0302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 243 · function

```
SPVExportSelectionDialog::OnGenerateExportItem::__anon15b9f7ff0302(const ECheckBoxState NewState)
```

Лямбда AST · строки 243–246

```
242 Захват лямбды — [=, this]
244 Записывает в InExportEntry->bExport значение NewState == ECheckBoxState::Checked
245 Вызывает SetExportType()
```

<a id="sym-314289"></a>

## SPVExportSelectionDialog::OnGenerateStatItem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 261 · function

```
TSharedRef<ITableRow> SPVExportSelectionDialog::OnGenerateStatItem(TSharedPtr<FStatType> InStatEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 261–264

```
263 Возвращает SNew(SExportEntryStatRow, OwnerTable).Item(InStatEntry)
```

<a id="sym-314290"></a>

## SPVExportSelectionDialog::OnExportEntrySelected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 266 · function

```
void SPVExportSelectionDialog::OnExportEntrySelected(TObjectPtr<UPVExportEntry> InExportEntry,ESelectInfo::Type SelectInfo)
```

AST · строки 266–288

```
268 Вызывает check(DetailsView)
269 Записывает в CurrentlySelectedEntry значение InExportEntry
270 Если (CurrentlySelectedEntry)
272   Вызывает SetupCurrentExportEntryStats()
274 Иначе
276   Вызывает CurrentExportEntryStats.Empty()
278 Если (StatTableView)
280   Вызывает StatTableView->RebuildList()
282 Вызывает DetailsView->SetObject( CurrentlySelectedEntry ? CurrentlySelectedEntry->Settings : nullptr, true )
```

<a id="sym-314291"></a>

## SPVExportSelectionDialog::SetupCurrentExportEntryStats

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 290 · function

```
void SPVExportSelectionDialog::SetupCurrentExportEntryStats()
```

AST · строки 290–329

```
292 Вызывает check(CurrentlySelectedEntry)
293 Вызывает CurrentExportEntryStats.Empty()
294 Если (CurrentlySelectedEntry->Stats.NumPoints > -1)
296   Вызывает CurrentExportEntryStats.Emplace(MakeShared<TPair<FText, int32>>(FText::FromString("Points"), CurrentlySelectedEntry->Stats.NumPoints))
298 Если (CurrentlySelectedEntry->Stats.NumBranches > -1)
300   Вызывает CurrentExportEntryStats.Emplace(MakeShared<TPair<FText, int32>>(FText::FromString("Branches"), CurrentlySelectedEntry->Stats.NumBranches))
302 Если (CurrentlySelectedEntry->Stats.NumVertices > -1)
304   Вызывает CurrentExportEntryStats.Emplace(MakeShared<TPair<FText, int32>>(FText::FromString("Vertices (Trunk)"), CurrentlySelectedEntry->Stats.NumVertices))
307 Если (CurrentlySelectedEntry->Stats.NumTris > -1)
309   Вызывает CurrentExportEntryStats.Emplace( MakeShared<TPair<FText, int32>>(FText::FromString("Triangles (Trunk)"), CurrentlySelectedEntry->Stats.NumTris))
312 Если (CurrentlySelectedEntry->Stats.NumBones > -1)
314   Вызывает CurrentExportEntryStats.Emplace(MakeShared<TPair<FText, int32>>(FText::FromString("Bones"), CurrentlySelectedEntry->Stats.NumBones))
316 Если (CurrentlySelectedEntry->bExportFoliage)
318   Если (CurrentlySelectedEntry->Stats.NumFoliage > -1)
320     Вызывает CurrentExportEntryStats.Emplace(MakeShared<TPair<FText, int32>>(FText::FromString("Unique Foliage"), CurrentlySelectedEntry->Stats.NumFoliage))
323   Если (CurrentlySelectedEntry->Stats.NumFoliageInstances > -1)
325     Вызывает CurrentExportEntryStats.Emplace(MakeShared<TPair<FText, int32>>(FText::FromString("Num Foliage Instances"), CurrentlySelectedEntry->Stats.NumFoliageInstances))
```

<a id="sym-314292"></a>

## SPVExportSelectionDialog::OnButtonClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 331 · function

```
FReply SPVExportSelectionDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 331–345

```
333 Записывает в UserResponse значение ButtonID
334 Если (ButtonID == EAppReturnType::Cancel || ButtonID == EAppReturnType::Ok)
337   Вызывает RequestDestroyWindow()
339 Иначе
342   Записывает в UserResponse значение EAppReturnType::Cancel
344 Возвращает FReply::Handled()
```

<a id="sym-314293"></a>

## SPVExportSelectionDialog::GetExportType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 347 · function

```
EPVExportType SPVExportSelectionDialog::GetExportType() const
```

AST · строки 347–350

```
349 Возвращает ExportType
```

<a id="sym-314294"></a>

## SPVExportSelectionDialog::OnExportTypeChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 352 · function

```
void SPVExportSelectionDialog::OnExportTypeChanged(const EPVExportType InNewValue)
```

AST · строки 352–369

```
354 Записывает в ExportType значение InNewValue
355 Если (ExportType == EPVExportType::Batch)
357   Перебор — for (const TObjectPtr<UPVExportEntry>& ExportEntry : ExportEntries)
359     Записывает в ExportEntry->bExport значение true
362 Иначе
362   Если (ExportType == EPVExportType::Selected)
364     Перебор — for (const TObjectPtr<UPVExportEntry>& ExportEntry : ExportEntries)
366       Записывает в ExportEntry->bExport значение ExportEntry->bIsNodeSelected
```

<a id="sym-314295"></a>

## SPVExportSelectionDialog::SetExportType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 371 · function

```
void SPVExportSelectionDialog::SetExportType()
```

AST · строки 371–381

```
373 Объявляет — bool bSelectedMode = true;
374 Перебор — for (const TObjectPtr<UPVExportEntry>& ExportEntry : ExportEntries)
376   Обновляет bSelectedMode операцией &= с ExportEntry->bExport == ExportEntry->bIsNodeSelected
378 Записывает в ExportType значение bSelectedMode ? EPVExportType::Selected : EPVExportType::Batch
```

<a id="sym-314296"></a>

## SPVExportSelectionDialog::UpdateExportButtonState

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 383 · function

```
void SPVExportSelectionDialog::UpdateExportButtonState()
```

AST · строки 383–391

```
385 Объявляет — bool HasValidExport = false;
386 Перебор — for (const TObjectPtr<UPVExportEntry>& ExportEntry : ExportEntries)
388   Обновляет HasValidExport операцией |= с ExportEntry->bExport
390 Вызывает ExportButton->SetEnabled(HasValidExport)
```

<a id="sym-314297"></a>

## SPVExportSelectionDialog::ShowModal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.cpp, строка 393 · function

```
EAppReturnType::Type SPVExportSelectionDialog::ShowModal()
```

AST · строки 393–397

```
395 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
396 Возвращает UserResponse
```

<a id="sym-314298"></a>

## SPVExportSelectionDialog::SLATE_BEGIN_ARGS

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 37 · function

```
SPVExportSelectionDialog::SLATE_BEGIN_ARGS(SPVExportSelectionDialog)
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-314299"></a>

## SPVExportSelectionDialog::Construct

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 45 · prototype

```
void SPVExportSelectionDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0315.md#sym-314284)

<a id="sym-314300"></a>

## SPVExportSelectionDialog::ShowModal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 48 · prototype

```
EAppReturnType::Type SPVExportSelectionDialog::ShowModal()
```

[Разбор связанной реализации](symbols-0315.md#sym-314297)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-314301"></a>

## SPVExportSelectionDialog::OnButtonClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 51 · prototype

```
FReply SPVExportSelectionDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0315.md#sym-314292)

<a id="sym-314302"></a>

## SPVExportSelectionDialog::OnGenerateExportItem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 53 · prototype

```
TSharedRef<ITableRow> SPVExportSelectionDialog::OnGenerateExportItem(TObjectPtr<UPVExportEntry> InExportEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0315.md#sym-314286)

<a id="sym-314303"></a>

## SPVExportSelectionDialog::OnGenerateStatItem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 54 · prototype

```
TSharedRef<ITableRow> SPVExportSelectionDialog::OnGenerateStatItem(TSharedPtr<FStatType> InStatEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0315.md#sym-314289)

<a id="sym-314304"></a>

## SPVExportSelectionDialog::OnExportEntrySelected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 56 · prototype

```
void SPVExportSelectionDialog::OnExportEntrySelected(TObjectPtr<UPVExportEntry> InExportEntry,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-0315.md#sym-314290)

<a id="sym-314305"></a>

## SPVExportSelectionDialog::SetupCurrentExportEntryStats

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 57 · prototype

```
void SPVExportSelectionDialog::SetupCurrentExportEntryStats()
```

[Разбор связанной реализации](symbols-0315.md#sym-314291)

<a id="sym-314306"></a>

## SPVExportSelectionDialog::GetExportType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 59 · prototype

```
EPVExportType SPVExportSelectionDialog::GetExportType() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314293)

<a id="sym-314307"></a>

## SPVExportSelectionDialog::OnExportTypeChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 60 · prototype

```
void SPVExportSelectionDialog::OnExportTypeChanged(const EPVExportType InNewValue)
```

[Разбор связанной реализации](symbols-0315.md#sym-314294)

<a id="sym-314308"></a>

## SPVExportSelectionDialog::SetExportType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 61 · prototype

```
void SPVExportSelectionDialog::SetExportType()
```

[Разбор связанной реализации](symbols-0315.md#sym-314295)

<a id="sym-314309"></a>

## SPVExportSelectionDialog::UpdateExportButtonState

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVExportSelectionDialog.h, строка 63 · prototype

```
void SPVExportSelectionDialog::UpdateExportButtonState()
```

[Разбор связанной реализации](symbols-0315.md#sym-314296)

<a id="sym-314310"></a>

## SPVGradientBox::Construct

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVGradientBox.cpp, строка 5 · function

```
void SPVGradientBox::Construct(const FArguments & InArgs)
```

AST · строки 5–14

```
7 Записывает в BoxSize значение InArgs._BoxSize
9 Цикл — for (int32 Index = 0; Index < 7; ++Index)
11   Объявляет — const FLinearColor DrawColor = FLinearColor(240.0f - (Index * 40.f), 1.f, 1.f).HSVToLinearRGB();
12   Вызывает GradientStops.Add(FSlateGradientStop(BoxSize * (static_cast<float>(Index) / 6.0f), DrawColor))
```

<a id="sym-314311"></a>

## SPVGradientBox::OnPaint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVGradientBox.cpp, строка 16 · function

```
int32 SPVGradientBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 16–30

```
19 Объявляет — const FVector4f CornerRadius = FVector4f(4.0f, 4.0f, 4.0f, 4.0f);
20 Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(FVector2f(BoxSize, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform()), GradientStops, Orient_Vertical, ESlateDrawEffect::None, CornerRadius )
29 Возвращает LayerId
```

<a id="sym-314312"></a>

## SPVGradientBox::ComputeDesiredSize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVGradientBox.cpp, строка 32 · function

```
FVector2D SPVGradientBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Возвращает результат FVector2D с аргументами BoxSize, 20.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FVector2D(BoxSize, 20.0f)
```

<a id="sym-314313"></a>

## SPVGradientBox::SLATE_BEGIN_ARGS

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVGradientBox.h, строка 8 · function

```
SPVGradientBox::SLATE_BEGIN_ARGS(SPVGradientBox)
```

AST · строки 8–8

```
8 Пустое тело функции.
```

<a id="sym-314314"></a>

## SPVGradientBox::Construct

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVGradientBox.h, строка 13 · prototype

```
void SPVGradientBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0315.md#sym-314310)

<a id="sym-314315"></a>

## SPVGradientBox::OnPaint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVGradientBox.h, строка 15 · prototype

```
int32 SPVGradientBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314311)

<a id="sym-314316"></a>

## SPVGradientBox::ComputeDesiredSize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Widgets/SPVGradientBox.h, строка 18 · prototype

```
FVector2D SPVGradientBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314312)

<a id="sym-314317"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogProceduralVegetationEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-314318"></a>

## FProceduralVegetationEditorModule::StartupModule

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 23 · prototype

```
void FProceduralVegetationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0314.md#sym-313628)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-314319"></a>

## FProceduralVegetationEditorModule::ShutdownModule

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 24 · prototype

```
void FProceduralVegetationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0314.md#sym-313629)

<a id="sym-314320"></a>

## FProceduralVegetationEditorModule::RegisterMenus

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 31 · prototype

```
void FProceduralVegetationEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0314.md#sym-313630)

<a id="sym-314321"></a>

## FProceduralVegetationEditorModule::ExecuteOpenInPVEditor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 32 · prototype

```
void FProceduralVegetationEditorModule::ExecuteOpenInPVEditor(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0314.md#sym-313633)

<a id="sym-314322"></a>

## FProceduralVegetationEditorModule::CanExecuteOpenInPVEditor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 33 · prototype

```
bool FProceduralVegetationEditorModule::CanExecuteOpenInPVEditor(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0314.md#sym-313634)

<a id="sym-314323"></a>

## FProceduralVegetationEditorModule::RegisterLevelEditorMenuExtension

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 35 · prototype

```
void FProceduralVegetationEditorModule::RegisterLevelEditorMenuExtension()
```

[Разбор связанной реализации](symbols-0314.md#sym-313635)

<a id="sym-314324"></a>

## FProceduralVegetationEditorModule::UnregisterLevelEditorMenuExtension

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 36 · prototype

```
void FProceduralVegetationEditorModule::UnregisterLevelEditorMenuExtension()
```

[Разбор связанной реализации](symbols-0314.md#sym-313636)

<a id="sym-314325"></a>

## FProceduralVegetationEditorModule::RegisterPinColorAndIcons

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 37 · prototype

```
void FProceduralVegetationEditorModule::RegisterPinColorAndIcons()
```

[Разбор связанной реализации](symbols-0314.md#sym-313638)

<a id="sym-314326"></a>

## FProceduralVegetationEditorModule::UnregisterPinColorAndIcons

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 38 · prototype

```
void FProceduralVegetationEditorModule::UnregisterPinColorAndIcons()
```

[Разбор связанной реализации](symbols-0314.md#sym-313641)

<a id="sym-314327"></a>

## FProceduralVegetationEditorModule::OnExtendLevelEditorActorSelectionMenu

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 40 · prototype

```
TSharedRef<FExtender> FProceduralVegetationEditorModule::OnExtendLevelEditorActorSelectionMenu(const TSharedRef<FUICommandList> InCommandList,TArray<AActor * > InSelectedActors)
```

[Разбор связанной реализации](symbols-0314.md#sym-313642)

<a id="sym-314328"></a>

## FProceduralVegetationEditorModule::ExecuteOpenInPVEditorOnSelectedActors

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 41 · prototype

```
void FProceduralVegetationEditorModule::ExecuteOpenInPVEditorOnSelectedActors()
```

[Разбор связанной реализации](symbols-0314.md#sym-313644)

<a id="sym-314329"></a>

## FProceduralVegetationEditorModule::GetProceduralVegetationFromAsset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 42 · prototype

```
UProceduralVegetation * FProceduralVegetationEditorModule::GetProceduralVegetationFromAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0314.md#sym-313645)

<a id="sym-314330"></a>

## FProceduralVegetationEditorModule::GetProceduralVegetationFromActor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Public/ProceduralVegetationEditorModule.h, строка 43 · prototype

```
UProceduralVegetation * FProceduralVegetationEditorModule::GetProceduralVegetationFromActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0314.md#sym-313646)

<a id="sym-314331"></a>

## PyGenUtilAccessor::ExtractFunctionParamsAsProperties

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Internal/PyGenUtilAccessor.h, строка 24 · prototype

```
void PyGenUtilAccessor::ExtractFunctionParamsAsProperties(const UFunction * InFunc,TArray<const FProperty * > & OutInputParams,TArray<const FProperty * > & OutOutputParams)
```

[Разбор связанной реализации](symbols-0316.md#sym-315436)

<a id="sym-314332"></a>

## PyGenUtilAccessor::GetClassPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Internal/PyGenUtilAccessor.h, строка 26 · prototype

```
FString PyGenUtilAccessor::GetClassPythonName(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0316.md#sym-315437)

<a id="sym-314333"></a>

## PyGenUtilAccessor::GetFunctionPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Internal/PyGenUtilAccessor.h, строка 27 · prototype

```
FString PyGenUtilAccessor::GetFunctionPythonName(const UFunction * InFunc)
```

[Разбор связанной реализации](symbols-0316.md#sym-315438)

<a id="sym-314334"></a>

## PyGenUtilAccessor::GetPropertyPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Internal/PyGenUtilAccessor.h, строка 28 · prototype

```
FString PyGenUtilAccessor::GetPropertyPythonName(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315439)

<a id="sym-314335"></a>

## PyGenUtilAccessor::GetPropertyPythonType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Internal/PyGenUtilAccessor.h, строка 29 · prototype

```
FString PyGenUtilAccessor::GetPropertyPythonType(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315440)

<a id="sym-314336"></a>

## PyGenUtilAccessor::ShouldExportClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Internal/PyGenUtilAccessor.h, строка 31 · prototype

```
bool PyGenUtilAccessor::ShouldExportClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0316.md#sym-315441)

<a id="sym-314337"></a>

## PyGenUtilAccessor::ShouldExportFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Internal/PyGenUtilAccessor.h, строка 32 · prototype

```
bool PyGenUtilAccessor::ShouldExportFunction(const UFunction * InFunc)
```

[Разбор связанной реализации](symbols-0316.md#sym-315442)

<a id="sym-314338"></a>

## PyGenUtilAccessor::ShouldExportProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Internal/PyGenUtilAccessor.h, строка 33 · prototype

```
bool PyGenUtilAccessor::ShouldExportProperty(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315443)

<a id="sym-314339"></a>

## PyGenUtilAccessor::ShouldExportEditorOnlyProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Internal/PyGenUtilAccessor.h, строка 34 · prototype

```
bool PyGenUtilAccessor::ShouldExportEditorOnlyProperty(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315444)

<a id="sym-314340"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorPythonExecuter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-314341"></a>

## InternalEditorPythonRunner::CreateNotification

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 27 · function

```
void InternalEditorPythonRunner::CreateNotification(const FString & ScriptAndArgs)
```

AST · строки 27–34

```
29 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
30 Записывает в NotificationConfig.TitleText значение LOCTEXT("ExecutingPythonScript", "Executing Python Script...")
31 Записывает в NotificationConfig.ProgressText значение FText::AsCultureInvariant(ScriptAndArgs)
32 Записывает в NotificationConfig.bCanCancel значение true
33 Записывает в Notification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
```

<a id="sym-314342"></a>

## InternalEditorPythonRunner::DestroyNotification

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 36 · function

```
void InternalEditorPythonRunner::DestroyNotification()
```

AST · строки 36–43

```
38 Если (Notification)
40   Вызывает Notification->SetComplete(true)
41   Вызывает Notification.Reset()
```

<a id="sym-314343"></a>

## InternalEditorPythonRunner::FExecuterTickable::FExecuterTickable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 53 · function

```
InternalEditorPythonRunner::FExecuterTickable::FExecuterTickable(FString && InScriptAndArgs,bool InErrorsAreFatal)
```

AST · строки 53–57

```
54 Инициализирует — : ScriptAndArgs(MoveTemp(InScriptAndArgs)) , bErrorsAreFatal(InErrorsAreFatal)
56 Пустое тело функции.
```

<a id="sym-314344"></a>

## InternalEditorPythonRunner::FExecuterTickable::Tick

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 59 · function

```
void InternalEditorPythonRunner::FExecuterTickable::Tick(float DeltaTime)
```

AST · строки 59–114

```
61 Если (IsExitRequested())
63   Завершает вызов без значения
66 Если (Notification && Notification->GetPromptAction() == EAsyncTaskNotificationPromptAction::Cancel)
68   Вызывает RequestExit()
69   Завершает вызов без значения
72 Если (bIsRunning)
74   Если (!UEditorPythonScriptingLibrary::GetKeepPythonScriptAlive())
76     Вызывает RequestExit()
77     Завершает вызов без значения
82 Если (!bIsRunning && GWorld && GEngine && GEditor && DeltaTime > 0 && GLog)
84   Если (!ScriptAndArgs.IsEmpty())
87     Если (!IAssetRegistry::GetChecked().IsLoadingAssets())
89       Записывает в bIsRunning значение true
91       Объявляет — FPythonCommandEx PythonCommand;
92       Обновляет PythonCommand.Flags операцией |= с EPythonCommandFlags::Unattended
93       Записывает в PythonCommand.Command значение ScriptAndArgs
94       Если (!IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonCommand))
96         Если (bErrorsAreFatal)
99           Вызывает FGenericCrashContext::SetCrashTrigger(ECrashTrigger::Deliberate)
100           Вызывает UE_LOGF(LogEditorPythonExecuter, Fatal, "Python script executed with errors")
102         Иначе
104           Вызывает UE_LOGF(LogEditorPythonExecuter, Error, "Python script executed with errors")
109   Иначе
111     Вызывает RequestExit()
```

<a id="sym-314345"></a>

## InternalEditorPythonRunner::FExecuterTickable::GetStatId

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 116 · function

```
TStatId InternalEditorPythonRunner::FExecuterTickable::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает TStatId()
```

<a id="sym-314346"></a>

## InternalEditorPythonRunner::FExecuterTickable::RequestExit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 122 · function

```
void InternalEditorPythonRunner::FExecuterTickable::RequestExit()
```

AST · строки 122–130

```
124 Записывает в bExitRequested значение true
125 Вызывает DestroyNotification()
126 Если (GEngine)
128   Вызывает GEngine->HandleDeferCommand(TEXT("QUIT_EDITOR"), *GLog)
```

<a id="sym-314347"></a>

## InternalEditorPythonRunner::FExecuterTickable::IsExitRequested

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 132 · function

```
bool InternalEditorPythonRunner::FExecuterTickable::IsExitRequested() const
```

AST · строки 132–135

```
134 Возвращает bExitRequested || IsEngineExitRequested()
```

<a id="sym-314348"></a>

## FEditorPythonExecuter::OnStartupModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 145 · function

```
void FEditorPythonExecuter::OnStartupModule()
```

AST · строки 145–215

```
147 Объявляет — const TCHAR* Match = TEXT("-ExecutePythonScript=");
148 Объявляет — const TCHAR* Found = FCString::Strifind(FCommandLine::Get(), Match, true);
149 Если (!Found)
151   Завершает вызов без значения
169 Объявляет — int32 MatchLen = FCString::Strlen(Match);
170 Объявляет — const TCHAR* ScriptAndArgsBegin = Found + MatchLen;
171 Объявляет — FString ScriptAndArgs;
174 Если (*ScriptAndArgsBegin != TEXT('"'))
176   Вызывает FParse::Token(ScriptAndArgsBegin, ScriptAndArgs, false)
178 Иначе
180   Вызывает FParse::QuotedString(ScriptAndArgsBegin, ScriptAndArgs)
183 Если (!ScriptAndArgs.IsEmpty())
185   Если (!GIsEditor)
187     Вызывает UE_LOGF(LogEditorPythonExecuter, Error, "-ExecutePythonScript cannot be used outside of the editor.")
189   Иначе
189     Если (IsRunningCommandlet())
191       Вызывает UE_LOGF(LogEditorPythonExecuter, Error, "-ExecutePythonScript cannot be used by a commandlet. Use -run=PythonScript instead?")
193     Иначе
196       Вызывает IPythonScriptPlugin::Get()->ForceEnablePythonAtRuntime()
198       Вызывает IPythonScriptPlugin::Get()->RegisterOnPythonConfigured(FSimpleDelegate::CreateLambda([ScriptAndArgs = MoveTemp(ScriptAndArgs), bScriptErrorsAreFatal = FParse::Param(FCommandLine::Get(), TEXT("ScriptErrorsAreFatal"))]() mutable { if (IPythonScriptPlugin::Get()->IsPythonAvailable()) { IPythonScriptPlugin::Get()->RegisterOnPythonInitialized(FSimpleDelegate::CreateLambda([ScriptAndArgs = MoveTemp(ScriptAndArgs), bScriptErrorsAreFatal]() mutable { InternalEditorPythonRunner::CreateNotification(ScriptAndArgs); InternalEditorPythonRunner::Executer = MakeUnique<InternalEditorPythonRunner::FExecuterTickable>(MoveTemp(ScriptAndArgs), bScriptErrorsAreFatal); })); } else { UE_LOGF(LogEditorPythonExecuter, Error, "-ExecutePythonScript cannot be used when Python support is disabled."); } }))
```

<a id="sym-314349"></a>

## FEditorPythonExecuter::OnStartupModule::__anon647b55780102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 199 · function

```
FEditorPythonExecuter::OnStartupModule::__anon647b55780102()
```

Лямбда AST · строки 199–212

```
198 Захват лямбды — [ScriptAndArgs = MoveTemp(ScriptAndArgs), bScriptErrorsAreFatal = FParse::Param(FCommandLine::Get(), TEXT("ScriptErrorsAreFatal"))]
200 Если (IPythonScriptPlugin::Get()->IsPythonAvailable())
202   Вызывает IPythonScriptPlugin::Get()->RegisterOnPythonInitialized(FSimpleDelegate::CreateLambda([ScriptAndArgs = MoveTemp(ScriptAndArgs), bScriptErrorsAreFatal]() mutable { InternalEditorPythonRunner::CreateNotification(ScriptAndArgs); InternalEditorPythonRunner::Executer = MakeUnique<InternalEditorPythonRunner::FExecuterTickable>(MoveTemp(ScriptAndArgs), bScriptErrorsAreFatal); }))
208 Иначе
210   Вызывает UE_LOGF(LogEditorPythonExecuter, Error, "-ExecutePythonScript cannot be used when Python support is disabled.")
```

<a id="sym-314350"></a>

## FEditorPythonExecuter::OnStartupModule::__anon647b55780102::__anon647b55780202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 203 · function

```
FEditorPythonExecuter::OnStartupModule::__anon647b55780102::__anon647b55780202()
```

Лямбда AST · строки 203–206

```
202 Захват лямбды — [ScriptAndArgs = MoveTemp(ScriptAndArgs), bScriptErrorsAreFatal]
204 Вызывает InternalEditorPythonRunner::CreateNotification(ScriptAndArgs)
205 Записывает в InternalEditorPythonRunner::Executer значение MakeUnique<InternalEditorPythonRunner::FExecuterTickable>(MoveTemp(ScriptAndArgs), bScriptErrorsAreFatal)
```

<a id="sym-314351"></a>

## FEditorPythonExecuter::OnShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.cpp, строка 217 · function

```
void FEditorPythonExecuter::OnShutdownModule()
```

AST · строки 217–221

```
219 Вызывает InternalEditorPythonRunner::DestroyNotification()
220 Вызывает InternalEditorPythonRunner::Executer.Reset()
```

<a id="sym-314352"></a>

## FEditorPythonExecuter::OnStartupModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.h, строка 16 · prototype

```
void FEditorPythonExecuter::OnStartupModule()
```

[Разбор связанной реализации](symbols-0315.md#sym-314348)

<a id="sym-314353"></a>

## FEditorPythonExecuter::OnShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonExecuter.h, строка 17 · prototype

```
void FEditorPythonExecuter::OnShutdownModule()
```

[Разбор связанной реализации](symbols-0315.md#sym-314351)

<a id="sym-314354"></a>

## UEditorPythonScriptingLibrary::SetKeepPythonScriptAlive

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonScriptingLibrary.cpp, строка 12 · function

```
void UEditorPythonScriptingLibrary::SetKeepPythonScriptAlive(const bool bNewKeepAlive)
```

Выполняет присваивание bKeepPythonScriptAlive из bNewKeepAlive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в bKeepPythonScriptAlive значение bNewKeepAlive
```

<a id="sym-314355"></a>

## UEditorPythonScriptingLibrary::GetKeepPythonScriptAlive

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonScriptingLibrary.cpp, строка 17 · function

```
bool UEditorPythonScriptingLibrary::GetKeepPythonScriptAlive()
```

AST · строки 17–20

```
19 Возвращает bKeepPythonScriptAlive
```

<a id="sym-314356"></a>

## UEditorPythonScriptingLibrary::SetKeepPythonScriptAlive

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonScriptingLibrary.h, строка 31 · prototype

```
void UEditorPythonScriptingLibrary::SetKeepPythonScriptAlive(const bool bNewKeepAlive)
```

[Разбор связанной реализации](symbols-0315.md#sym-314354)

Комментарий исходника

```
Sets the bKeepPythonScriptAlive flag.

If this is false (default), it will close the editor during the next tick (when executing a Python script in the editor-environment using the UnrealEditor-Cmd commandline tool).
If this is true, it will not close the editor by itself, and you will have to close it manually, either by setting this value to false again, or by calling a function like unreal.SystemLibrary.quit_editor(). 

@param bNewKeepAlive The new value of the bKeepPythonScriptAlive flag.
@return The result of the users decision, true=Ok, false=Cancel, or false if running in unattended mode.
```

<a id="sym-314357"></a>

## UEditorPythonScriptingLibrary::GetKeepPythonScriptAlive

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/EditorUtilities/EditorPythonScriptingLibrary.h, строка 42 · prototype

```
bool UEditorPythonScriptingLibrary::GetKeepPythonScriptAlive()
```

[Разбор связанной реализации](symbols-0315.md#sym-314355)

Комментарий исходника

```
Returns the value of the bKeepPythonScriptAlive flag.

If this is false (default), it will close the editor during the next tick (when executing a Python script in the editor-environment using the UnrealEditor-Cmd commandline tool).
If this is true, it will not close the editor by itself, and you will have to close it manually, either by setting this value to false again, or by calling a function like unreal.SystemLibrary.quit_editor(). 

@return The current value of the bKeepPythonScriptAlive flag.
```

<a id="sym-314358"></a>

## ExecutePythonScriptUtil::PythonizePinName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 28 · function

```
FString ExecutePythonScriptUtil::PythonizePinName(const FName InPinName)
```

AST · строки 28–35

```
30 Ветка препроцессора — #if WITH_PYTHON
31   Возвращает PyGenUtil::PythonizePropertyName(InPinName.ToString(), PyGenUtil::EPythonizeNameCase::Lower)
32   Ветка препроцессора — #else
33     Возвращает InPinName.ToString()
```

<a id="sym-314359"></a>

## ExecutePythonScriptUtil::PythonizePinName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 37 · function

```
FString ExecutePythonScriptUtil::PythonizePinName(const UEdGraphPin * InPin)
```

Возвращает результат PythonizePinName с аргументами InPin->PinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает PythonizePinName(InPin->PinName)
```

<a id="sym-314360"></a>

## UK2Node_ExecutePythonScript::UK2Node_ExecutePythonScript

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 44 · function

```
UK2Node_ExecutePythonScript::UK2Node_ExecutePythonScript()
```

AST · строки 44–47

```
46 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UPythonScriptLibrary, ExecutePythonScript), UPythonScriptLibrary::StaticClass())
```

<a id="sym-314361"></a>

## UK2Node_ExecutePythonScript::AllocateDefaultPins

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 49 · function

```
void UK2Node_ExecutePythonScript::AllocateDefaultPins()
```

AST · строки 49–76

```
51 Вызывает Super::AllocateDefaultPins()
55 Объявляет — UEdGraphPin* PythonInputsPin = FindPinChecked(ExecutePythonScriptUtil::PythonInputsPinName, EGPD_Input);
56 Записывает в PythonInputsPin->bHidden значение true
57 Объявляет — UEdGraphPin* PythonOutputsPin = FindPinChecked(ExecutePythonScriptUtil::PythonOutputsPinName, EGPD_Input);
58 Записывает в PythonOutputsPin->bHidden значение true
61 Объявляет — UEdGraphPin* PythonScriptPin = FindPinChecked(ExecutePythonScriptUtil::PythonScriptPinName, EGPD_Input);
62 Записывает в PythonScriptPin->AutogeneratedDefaultValue значение TEXT("print('Hello World!')")
63 Записывает в PythonScriptPin->DefaultValue значение PythonScriptPin->AutogeneratedDefaultValue
66 Объявляет — auto AddUserDefinedPins = [this](const TArray<FName>& InPinNames, EEdGraphPinDirection InPinDirection) { for (const FName& PinName : InPinNames) { UEdGraphPin* ArgPin = CreatePin(InPinDirection, UEdGraphSchema_K2::PC_Wildcard, PinName); ArgPin->PinFriendlyName = FText::AsCultureInvariant(ExecutePythonScriptUtil::PythonizePinName(ArgPin)); } };
74 Вызывает AddUserDefinedPins(Inputs, EGPD_Input)
75 Вызывает AddUserDefinedPins(Outputs, EGPD_Output)
```

<a id="sym-314362"></a>

## UK2Node_ExecutePythonScript::AllocateDefaultPins::__anon5c44ab040102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 67 · function

```
UK2Node_ExecutePythonScript::AllocateDefaultPins::__anon5c44ab040102(const TArray<FName>& InPinNames, EEdGraphPinDirection InPinDirection)
```

Лямбда AST · строки 67–73

```
66 Захват лямбды — [this]
68 Перебор — for (const FName& PinName : InPinNames)
70   Объявляет — UEdGraphPin* ArgPin = CreatePin(InPinDirection, UEdGraphSchema_K2::PC_Wildcard, PinName);
71   Записывает в ArgPin->PinFriendlyName значение FText::AsCultureInvariant(ExecutePythonScriptUtil::PythonizePinName(ArgPin))
```

<a id="sym-314363"></a>

## UK2Node_ExecutePythonScript::PostReconstructNode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 78 · function

```
void UK2Node_ExecutePythonScript::PostReconstructNode()
```

AST · строки 78–92

```
80 Вызывает Super::PostReconstructNode()
82 Объявляет — auto SynchronizeUserDefinedPins = [this](const TArray<FName>& InPinNames, EEdGraphPinDirection InPinDirection) { for (const FName& PinName : InPinNames) { UEdGraphPin* ArgPin = FindArgumentPinChecked(PinName, InPinDirection); SynchronizeArgumentPinTypeImpl(ArgPin); } };
90 Вызывает SynchronizeUserDefinedPins(Inputs, EGPD_Input)
91 Вызывает SynchronizeUserDefinedPins(Outputs, EGPD_Output)
```

<a id="sym-314364"></a>

## UK2Node_ExecutePythonScript::PostReconstructNode::__anon5c44ab040202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 83 · function

```
UK2Node_ExecutePythonScript::PostReconstructNode::__anon5c44ab040202(const TArray<FName>& InPinNames, EEdGraphPinDirection InPinDirection)
```

Лямбда AST · строки 83–89

```
82 Захват лямбды — [this]
84 Перебор — for (const FName& PinName : InPinNames)
86   Объявляет — UEdGraphPin* ArgPin = FindArgumentPinChecked(PinName, InPinDirection);
87   Вызывает SynchronizeArgumentPinTypeImpl(ArgPin)
```

<a id="sym-314365"></a>

## UK2Node_ExecutePythonScript::SynchronizeArgumentPinType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 94 · function

```
void UK2Node_ExecutePythonScript::SynchronizeArgumentPinType(UEdGraphPin * Pin)
```

AST · строки 94–111

```
96 Объявляет — auto SynchronizeUserDefinedPin = [this, Pin](const TArray<FName>& InPinNames, EEdGraphPinDirection InPinDirection) { if (Pin->Direction == InPinDirection && InPinNames.Contains(Pin->PinName)) { // Try and find the argument pin and make sure we get the same result as the pin we were asked to update // If not we may have a duplicate pin name with another non-argument pin UEdGraphPin* ArgPin = FindArgumentPinChecked(Pin->PinName, InPinDirection); if (ArgPin == Pin) { SynchronizeArgumentPinTypeImpl(Pin); } } };
109 Вызывает SynchronizeUserDefinedPin(Inputs, EGPD_Input)
110 Вызывает SynchronizeUserDefinedPin(Outputs, EGPD_Output)
```

<a id="sym-314366"></a>

## UK2Node_ExecutePythonScript::SynchronizeArgumentPinType::__anon5c44ab040302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 97 · function

```
UK2Node_ExecutePythonScript::SynchronizeArgumentPinType::__anon5c44ab040302(const TArray<FName>& InPinNames, EEdGraphPinDirection InPinDirection)
```

Лямбда AST · строки 97–108

```
96 Захват лямбды — [this, Pin]
98 Если (Pin->Direction == InPinDirection && InPinNames.Contains(Pin->PinName))
102   Объявляет — UEdGraphPin* ArgPin = FindArgumentPinChecked(Pin->PinName, InPinDirection);
103   Если (ArgPin == Pin)
105     Вызывает SynchronizeArgumentPinTypeImpl(Pin)
```

<a id="sym-314367"></a>

## UK2Node_ExecutePythonScript::SynchronizeArgumentPinTypeImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 113 · function

```
void UK2Node_ExecutePythonScript::SynchronizeArgumentPinTypeImpl(UEdGraphPin * Pin)
```

AST · строки 113–137

```
115 Объявляет — FEdGraphPinType NewPinType;
116 Если (Pin->LinkedTo.Num() > 0)
118   Записывает в NewPinType значение Pin->LinkedTo[0]->PinType
120 Иначе
122   Записывает в NewPinType.PinCategory значение UEdGraphSchema_K2::PC_Wildcard
125 Если (Pin->PinType != NewPinType)
127   Записывает в Pin->PinType значение NewPinType
129   Вызывает GetGraph()->NotifyNodeChanged(this)
131   Объявляет — UBlueprint* Blueprint = GetBlueprint();
132   Если (!Blueprint->bBeingCompiled)
134     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-314368"></a>

## UK2Node_ExecutePythonScript::FindArgumentPin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 139 · function

```
UEdGraphPin * UK2Node_ExecutePythonScript::FindArgumentPin(const FName PinName,EEdGraphPinDirection PinDirection)
```

AST · строки 139–150

```
141 Цикл — for (int32 PinIndex = Pins.Num() - 1; PinIndex >= 0; --PinIndex)
143   Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
144   Если ((PinDirection == EGPD_MAX || PinDirection == Pin->Direction) && Pin->PinName == PinName)
146     Возвращает Pin
149 Возвращает nullptr
```

<a id="sym-314369"></a>

## UK2Node_ExecutePythonScript::FindArgumentPinChecked

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 152 · function

```
UEdGraphPin * UK2Node_ExecutePythonScript::FindArgumentPinChecked(const FName PinName,EEdGraphPinDirection PinDirection)
```

AST · строки 152–157

```
154 Объявляет — UEdGraphPin* Pin = FindArgumentPin(PinName, PinDirection);
155 Вызывает check(Pin)
156 Возвращает Pin
```

<a id="sym-314370"></a>

## UK2Node_ExecutePythonScript::PostEditChangeProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 159 · function

```
void UK2Node_ExecutePythonScript::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 159–168

```
161 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
162 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UK2Node_ExecutePythonScript, Inputs) || PropertyName == GET_MEMBER_NAME_CHECKED(UK2Node_ExecutePythonScript, Outputs))
164   Вызывает ReconstructNode()
166 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
167 Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-314371"></a>

## UK2Node_ExecutePythonScript::PinConnectionListChanged

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 170 · function

```
void UK2Node_ExecutePythonScript::PinConnectionListChanged(UEdGraphPin * Pin)
```

Передаёт управление SynchronizeArgumentPinType с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 170–174

```
173 Вызывает SynchronizeArgumentPinType(Pin)
```

<a id="sym-314372"></a>

## UK2Node_ExecutePythonScript::PinTypeChanged

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 176 · function

```
void UK2Node_ExecutePythonScript::PinTypeChanged(UEdGraphPin * Pin)
```

AST · строки 176–182

```
179 Вызывает SynchronizeArgumentPinType(Pin)
181 Вызывает Super::PinTypeChanged(Pin)
```

<a id="sym-314373"></a>

## UK2Node_ExecutePythonScript::GetPinDisplayName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 184 · function

```
FText UK2Node_ExecutePythonScript::GetPinDisplayName(const UEdGraphPin * Pin) const
```

AST · строки 184–191

```
186 Если ((Inputs.Contains(Pin->PinName) || Outputs.Contains(Pin->PinName)) && !Pin->PinFriendlyName.IsEmpty())
188   Возвращает Pin->PinFriendlyName
190 Возвращает Super::GetPinDisplayName(Pin)
```

<a id="sym-314374"></a>

## UK2Node_ExecutePythonScript::EarlyValidation

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 193 · function

```
void UK2Node_ExecutePythonScript::EarlyValidation(FCompilerResultsLog & MessageLog) const
```

AST · строки 193–242

```
195 Вызывает Super::EarlyValidation(MessageLog)
197 Объявляет — TSet<FString> AllPinNames;
198 Объявляет — auto ValidatePinArray = [this, &AllPinNames, &MessageLog](const TArray<FName>& InPinNames) { for (const FName& PinName : InPinNames) { const FString PythonizedPinName = ExecutePythonScriptUtil::PythonizePinName(PinName); if (PinName == UEdGraphSchema_K2::PN_Execute || PinName == UEdGraphSchema_K2::PN_Then || PinName == UEdGraphSchema_K2::PN_ReturnValue || PinName == ExecutePythonScriptUtil::PythonScriptPinName || PinName == ExecutePythonScriptUtil::PythonInputsPinName || PinName == ExecutePythonScriptUtil::PythonOutputsPinName ) { MessageLog.Error(*FText::Format(LOCTEXT("InvalidPinName_RestrictedName", "Pin '{0}' ({1}) on @@ is using a restricted name."), FText::AsCultureInvariant(PinName.ToString()), FText::AsCultureInvariant(PythonizedPinName)).ToString(), this); } if (PythonizedPinName.Len() == 0) { MessageLog.Error(*LOCTEXT("InvalidPinName_EmptyName", "Empty pin name found on @@").ToString(), this); } else { #if WITH_PYTHON FText NameValidationError; if (!PyGenUtil::IsValidName(PythonizedPinName, &NameValidationError)) { MessageLog.Error(*FText::Format(LOCTEXT("InvalidPinName_GenValidationError", "Pin '{0}' ({1}) on @@ failed name validation: {2}."), FText::AsCultureInvariant(PinName.ToString()), FText::AsCultureInvariant(PythonizedPinName), NameValidationError).ToString(), this); } #endif // WITH_PYTHON bool bAlreadyUsed = false; AllPinNames.Add(PythonizedPinName, &bAlreadyUsed); if (bAlreadyUsed) { MessageLog.Error(*FText::Format(LOCTEXT("InvalidPinName_DuplicateName", "Pin '{0}' ({1}) on @@ has the same name as another pin when exposed to Python."), FText::AsCultureInvariant(PinName.ToString()), FText::AsCultureInvariant(PythonizedPinName)).ToString(), this); } } } };
240 Вызывает ValidatePinArray(Inputs)
241 Вызывает ValidatePinArray(Outputs)
```

<a id="sym-314375"></a>

## UK2Node_ExecutePythonScript::EarlyValidation::__anon5c44ab040402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 199 · function

```
UK2Node_ExecutePythonScript::EarlyValidation::__anon5c44ab040402(const TArray<FName>& InPinNames)
```

Лямбда AST · строки 199–238

```
198 Захват лямбды — [this, &AllPinNames, &MessageLog]
200 Перебор — for (const FName& PinName : InPinNames)
202   Объявляет — const FString PythonizedPinName = ExecutePythonScriptUtil::PythonizePinName(PinName);
204   Если (PinName == UEdGraphSchema_K2::PN_Execute || PinName == UEdGraphSchema_K2::PN_Then || PinName == UEdGraphSchema_K2::PN_ReturnValue || PinName == ExecutePythonScriptUtil::PythonScriptPinName || PinName == ExecutePythonScriptUtil::PythonInputsPinName || PinName == ExecutePythonScriptUtil::PythonOutputsPinName )
212     Вызывает MessageLog.Error(*FText::Format(LOCTEXT("InvalidPinName_RestrictedName", "Pin '{0}' ({1}) on @@ is using a restricted name."), FText::AsCultureInvariant(PinName.ToString()), FText::AsCultureInvariant(PythonizedPinName)).ToString(), this)
215   Если (PythonizedPinName.Len() == 0)
217     Вызывает MessageLog.Error(*LOCTEXT("InvalidPinName_EmptyName", "Empty pin name found on @@").ToString(), this)
219   Иначе
221     Ветка препроцессора — #if WITH_PYTHON
222       Объявляет — FText NameValidationError;
223       Если (!PyGenUtil::IsValidName(PythonizedPinName, &NameValidationError))
225         Вызывает MessageLog.Error(*FText::Format(LOCTEXT("InvalidPinName_GenValidationError", "Pin '{0}' ({1}) on @@ failed name validation: {2}."), FText::AsCultureInvariant(PinName.ToString()), FText::AsCultureInvariant(PythonizedPinName), NameValidationError).ToString(), this)
229     Объявляет — bool bAlreadyUsed = false;
230     Вызывает AllPinNames.Add(PythonizedPinName, &bAlreadyUsed)
232     Если (bAlreadyUsed)
234       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("InvalidPinName_DuplicateName", "Pin '{0}' ({1}) on @@ has the same name as another pin when exposed to Python."), FText::AsCultureInvariant(PinName.ToString()), FText::AsCultureInvariant(PythonizedPinName)).ToString(), this)
```

<a id="sym-314376"></a>

## UK2Node_ExecutePythonScript::ExpandNode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 244 · function

```
void UK2Node_ExecutePythonScript::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 244–287

```
246 Объявляет — auto MakeArgumentNamesNode = [this, &CompilerContext, SourceGraph](const TArray<FName>& ArgNames, UEdGraphPin* TargetPin) { // Create a "Make Array" node to compile the list of arguments into an array for the Format function being called UK2Node_MakeArray* MakeArrayNode = CompilerContext.SpawnIntermediateNode<UK2Node_MakeArray>(this, SourceGraph); MakeArrayNode->NumInputs = ArgNames.Num(); MakeArrayNode->AllocateDefaultPins(); // Connect the output of the "Make Array" pin to the destination input pin // PinConnectionListChanged will set the "Make Array" node's type, only works if one pin is connected UEdGraphPin* ArrayOut = MakeArrayNode->GetOutputPin(); ArrayOut->MakeLinkTo(TargetPin); MakeArrayNode->PinConnectionListChanged(ArrayOut); // For each argument we need to make a literal string node int32 ArgIndex = 0; for (const FName& ArgName : ArgNames) { static const FName MakeLiteralStringFunctionName = GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, MakeLiteralString); // Create the "Make Literal String" node UK2Node_CallFunction* MakeLiteralStringNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph); MakeLiteralStringNode->SetFromFunction(UKismetSystemLibrary::StaticClass()->FindFunctionByName(MakeLiteralStringFunctionName)); MakeLiteralStringNode->AllocateDefaultPins(); // Set the literal value to the Pythonized argument name UEdGraphPin* MakeLiteralIntValuePin = MakeLiteralStringNode->FindPinChecked(TEXT("Value"), EGPD_Input); MakeLiteralIntValuePin->DefaultValue = ExecutePythonScriptUtil::PythonizePinName(ArgName); // Find the input pin on the "Make Array" node by index and link it to the literal string UEdGraphPin* ArrayIn = MakeArrayNode->FindPinChecked(FString::Printf(TEXT("[%d]"), ArgIndex++)); MakeLiteralStringNode->GetReturnValuePin()->MakeLinkTo(ArrayIn); } return MakeArrayNode; };
283 Вызывает MakeArgumentNamesNode(Inputs, FindPinChecked(ExecutePythonScriptUtil::PythonInputsPinName, EGPD_Input))
284 Вызывает MakeArgumentNamesNode(Outputs, FindPinChecked(ExecutePythonScriptUtil::PythonOutputsPinName, EGPD_Input))
286 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
```

<a id="sym-314377"></a>

## UK2Node_ExecutePythonScript::ExpandNode::__anon5c44ab040502

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 247 · function

```
UK2Node_ExecutePythonScript::ExpandNode::__anon5c44ab040502(const TArray<FName>& ArgNames, UEdGraphPin* TargetPin)
```

Лямбда AST · строки 247–280

```
246 Захват лямбды — [this, &CompilerContext, SourceGraph]
249 Объявляет — UK2Node_MakeArray* MakeArrayNode = CompilerContext.SpawnIntermediateNode<UK2Node_MakeArray>(this, SourceGraph);
250 Записывает в MakeArrayNode->NumInputs значение ArgNames.Num()
251 Вызывает MakeArrayNode->AllocateDefaultPins()
255 Объявляет — UEdGraphPin* ArrayOut = MakeArrayNode->GetOutputPin();
256 Вызывает ArrayOut->MakeLinkTo(TargetPin)
257 Вызывает MakeArrayNode->PinConnectionListChanged(ArrayOut)
260 Объявляет — int32 ArgIndex = 0;
261 Перебор — for (const FName& ArgName : ArgNames)
263   Объявляет — static const FName MakeLiteralStringFunctionName = GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, MakeLiteralString);
266   Объявляет — UK2Node_CallFunction* MakeLiteralStringNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
267   Вызывает MakeLiteralStringNode->SetFromFunction(UKismetSystemLibrary::StaticClass()->FindFunctionByName(MakeLiteralStringFunctionName))
268   Вызывает MakeLiteralStringNode->AllocateDefaultPins()
271   Объявляет — UEdGraphPin* MakeLiteralIntValuePin = MakeLiteralStringNode->FindPinChecked(TEXT("Value"), EGPD_Input);
272   Записывает в MakeLiteralIntValuePin->DefaultValue значение ExecutePythonScriptUtil::PythonizePinName(ArgName)
275   Объявляет — UEdGraphPin* ArrayIn = MakeArrayNode->FindPinChecked(FString::Printf(TEXT("[%d]"), ArgIndex++));
276   Вызывает MakeLiteralStringNode->GetReturnValuePin()->MakeLinkTo(ArrayIn)
279 Возвращает MakeArrayNode
```

<a id="sym-314378"></a>

## UK2Node_ExecutePythonScript::CanPasteHere

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 289 · function

```
bool UK2Node_ExecutePythonScript::CanPasteHere(const UEdGraph * TargetGraph) const
```

AST · строки 289–297

```
291 Объявляет — bool bCanPaste = Super::CanPasteHere(TargetGraph);
292 Если (bCanPaste)
294   Обновляет bCanPaste операцией &= с FBlueprintEditorUtils::IsEditorUtilityBlueprint(FBlueprintEditorUtils::FindBlueprintForGraphChecked(TargetGraph))
296 Возвращает bCanPaste
```

<a id="sym-314379"></a>

## UK2Node_ExecutePythonScript::IsActionFilteredOut

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 299 · function

```
bool UK2Node_ExecutePythonScript::IsActionFilteredOut(const FBlueprintActionFilter & Filter)
```

AST · строки 299–310

```
301 Объявляет — bool bIsFilteredOut = Super::IsActionFilteredOut(Filter);
302 Если (!bIsFilteredOut)
304   Перебор — for (UEdGraph* TargetGraph : Filter.Context.Graphs)
306     Обновляет bIsFilteredOut операцией |= с !CanPasteHere(TargetGraph)
309 Возвращает bIsFilteredOut
```

<a id="sym-314380"></a>

## UK2Node_ExecutePythonScript::GetMenuActions

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.cpp, строка 312 · function

```
void UK2Node_ExecutePythonScript::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 312–330

```
318 Объявляет — UClass* ActionKey = GetClass();
323 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
325   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
326   Вызывает check(NodeSpawner != nullptr)
328   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-314381"></a>

## UK2Node_ExecutePythonScript::UK2Node_ExecutePythonScript

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 18 · prototype

```
UK2Node_ExecutePythonScript::UK2Node_ExecutePythonScript()
```

[Разбор связанной реализации](symbols-0315.md#sym-314360)

<a id="sym-314382"></a>

## UK2Node_ExecutePythonScript::PostEditChangeProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 21 · prototype

```
void UK2Node_ExecutePythonScript::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0315.md#sym-314370)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-314383"></a>

## UK2Node_ExecutePythonScript::AllocateDefaultPins

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 25 · prototype

```
void UK2Node_ExecutePythonScript::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0315.md#sym-314361)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-314384"></a>

## UK2Node_ExecutePythonScript::PostReconstructNode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 26 · prototype

```
void UK2Node_ExecutePythonScript::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0315.md#sym-314363)

<a id="sym-314385"></a>

## UK2Node_ExecutePythonScript::ShouldShowNodeProperties

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 27 · function

```
bool UK2Node_ExecutePythonScript::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-314386"></a>

## UK2Node_ExecutePythonScript::PinConnectionListChanged

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 28 · prototype

```
void UK2Node_ExecutePythonScript::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0315.md#sym-314371)

<a id="sym-314387"></a>

## UK2Node_ExecutePythonScript::PinTypeChanged

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 29 · prototype

```
void UK2Node_ExecutePythonScript::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0315.md#sym-314372)

<a id="sym-314388"></a>

## UK2Node_ExecutePythonScript::GetPinDisplayName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 30 · prototype

```
FText UK2Node_ExecutePythonScript::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314373)

<a id="sym-314389"></a>

## UK2Node_ExecutePythonScript::EarlyValidation

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 34 · prototype

```
void UK2Node_ExecutePythonScript::EarlyValidation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314374)

Комментарий исходника

```
~ Begin UK2Node Interface.
```

<a id="sym-314390"></a>

## UK2Node_ExecutePythonScript::ExpandNode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 35 · prototype

```
void UK2Node_ExecutePythonScript::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0315.md#sym-314376)

<a id="sym-314391"></a>

## UK2Node_ExecutePythonScript::CanPasteHere

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 36 · prototype

```
bool UK2Node_ExecutePythonScript::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314378)

<a id="sym-314392"></a>

## UK2Node_ExecutePythonScript::IsActionFilteredOut

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 37 · prototype

```
bool UK2Node_ExecutePythonScript::IsActionFilteredOut(const class FBlueprintActionFilter & Filter)
```

[Разбор связанной реализации](symbols-0315.md#sym-314379)

<a id="sym-314393"></a>

## UK2Node_ExecutePythonScript::GetMenuActions

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 38 · prototype

```
void UK2Node_ExecutePythonScript::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314380)

<a id="sym-314394"></a>

## UK2Node_ExecutePythonScript::GetNodeRefreshPriority

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 39 · function

```
int32 UK2Node_ExecutePythonScript::GetNodeRefreshPriority() const
```

AST · строки 39–39

```
39 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-314395"></a>

## UK2Node_ExecutePythonScript::CanToggleNodePurity

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 44 · function

```
bool UK2Node_ExecutePythonScript::CanToggleNodePurity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-314396"></a>

## UK2Node_ExecutePythonScript::SynchronizeArgumentPinType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 49 · prototype

```
void UK2Node_ExecutePythonScript::SynchronizeArgumentPinType(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0315.md#sym-314365)

Комментарий исходника

```
Synchronize the type of the given argument pin with the type its connected to, or reset it to a wildcard pin if there's no connection
```

<a id="sym-314397"></a>

## UK2Node_ExecutePythonScript::SynchronizeArgumentPinTypeImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 50 · prototype

```
void UK2Node_ExecutePythonScript::SynchronizeArgumentPinTypeImpl(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0315.md#sym-314367)

<a id="sym-314398"></a>

## UK2Node_ExecutePythonScript::FindArgumentPin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 53 · prototype

```
UEdGraphPin * UK2Node_ExecutePythonScript::FindArgumentPin(const FName PinName,EEdGraphPinDirection PinDirection=EGPD_MAX)
```

[Разбор связанной реализации](symbols-0315.md#sym-314368)

Комментарий исходника

```
Try and find a named argument pin - this is the same as FindPin except it searches the array from the end as that's where the argument pins will be
```

<a id="sym-314399"></a>

## UK2Node_ExecutePythonScript::FindArgumentPinChecked

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/K2Node_ExecutePythonScript.h, строка 54 · prototype

```
UEdGraphPin * UK2Node_ExecutePythonScript::FindArgumentPinChecked(const FName PinName,EEdGraphPinDirection PinDirection=EGPD_MAX)
```

[Разбор связанной реализации](symbols-0315.md#sym-314369)

<a id="sym-314400"></a>

## IPipInstall::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 21 · function

```
IPipInstall & IPipInstall::Get()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static FPipInstall Instance;
24 Возвращает Instance
```

<a id="sym-314401"></a>

## FPipInstall::InitPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 28 · function

```
bool FPipInstall::InitPipInstall()
```

AST · строки 28–84

```
30 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::InitPipInstaller)
32 Ветка препроцессора — #if WITH_PYTHON
34   Если (IsInitialized())
36     Возвращает true
39   Вызывает CheckInvalidPipEnv()
42   Объявляет — TArray<TSharedRef<IPlugin>> PythonPlugins;
43   Вызывает WritePluginsListing(PythonPlugins)
45   Перебор — for (const TSharedRef<IPlugin>& PyPlugin : PythonPlugins)
49     Объявляет — const FString LibDir = PyPlugin->GetContentDir() / TEXT("Python") / TEXT("Lib");
50     Вызывает CheckRemoveOrphanedPackages(LibDir / TEXT("site-packages"))
51     Вызывает CheckRemoveOrphanedPackages(LibDir / FPlatformMisc::GetUBTPlatform() / TEXT("site-packages"))
54   Объявляет — TArray<FString> ReqInLines;
55   Объявляет — TArray<FString> ExtraUrls;
56   Объявляет — const FString ReqsInFile = WritePluginDependencies(PythonPlugins, ReqInLines, ExtraUrls);
58   Вызывает ClearCachedInstallRequirements()
59   Если (ReqInLines.IsEmpty())
61     Вызывает UE_LOGF(LogPython, Display, "No pip-enabled plugins with python dependencies found, skipping")
63     Вызывает RemoveParsedDependencyFiles()
64     Возвращает true
68   Объявляет — FFeedbackContext* Context = GWarn;
69   Если (!SetupPipEnv(Context))
71     Возвращает false
74   Если (!CacheDetectInstallDeps(Context))
76     Возвращает false
79   Вызывает bInitialized.Store(true)
80   Возвращает true
81   Ветка препроцессора — #else
82     Возвращает false
```

<a id="sym-314402"></a>

## FPipInstall::LaunchPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 86 · function

```
bool FPipInstall::LaunchPipInstall(bool RunAsync,TSharedPtr<ICmdProgressNotifier> CmdProgressNotifier,FSimpleDelegate OnCompleted)
```

AST · строки 86–110

```
88 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::LaunchPipInstallAsync)
90 Ветка препроцессора — #if WITH_PYTHON
91   Если (!IsInitialized())
94     Возвращает false
97   Если (CountCachedInstallRequirements() <= 0)
100     Возвращает true
103   Объявляет — FFeedbackContext* Context = GWarn;
106   Возвращает LaunchPipInstallImpl(RunAsync, CmdProgressNotifier, Context, MoveTemp(OnCompleted))
107   Ветка препроцессора — #else
108     Возвращает false
```

<a id="sym-314403"></a>

## FPipInstall::IsInstalling

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 112 · function

```
bool FPipInstall::IsInstalling()
```

AST · строки 112–119

```
114 Ветка препроцессора — #if WITH_PYTHON
115   Возвращает IsInitialized() && IsBackgroundInstalling()
116   Ветка препроцессора — #else
117     Возвращает false
```

<a id="sym-314404"></a>

## FPipInstall::GetNumPackagesToInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 121 · function

```
int32 FPipInstall::GetNumPackagesToInstall()
```

AST · строки 121–133

```
123 Ветка препроцессора — #if WITH_PYTHON
124   Если (!IsInitialized())
127     Возвращает -1
129   Возвращает CountCachedInstallRequirements()
130   Ветка препроцессора — #else
131     Возвращает -1
```

<a id="sym-314405"></a>

## FPipInstall::GetPackageInstallList

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 136 · function

```
bool FPipInstall::GetPackageInstallList(TArray<FString> & PyPackages)
```

AST · строки 136–154

```
138 Вызывает PyPackages.Reset()
139 Ветка препроцессора — #if WITH_PYTHON
140   Если (!IsInitialized())
142     Возвращает false
146   Объявляет — FScopeLock ScopeLock(&GuardCacheCS);
147   Записывает в PyPackages значение CachedInstallRequirements
150   Возвращает true
151   Ветка препроцессора — #else
152     Возвращает false
```

<a id="sym-314406"></a>

## FPipInstall::RegisterPipSitePackagesPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 156 · function

```
bool FPipInstall::RegisterPipSitePackagesPath() const
```

AST · строки 156–168

```
158 Ветка препроцессора — #if WITH_PYTHON
159   Объявляет — const FString PipSitePackagePath = GetPipSitePackagesPath();
161   Объявляет — FPyScopedGIL GIL;
162   Вызывает PyUtil::AddSitePackagesPath(PipSitePackagePath)
164   Возвращает true
165   Ветка препроцессора — #else
166     Возвращает false
```

<a id="sym-314407"></a>

## FPipInstall::FPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 171 · function

```
FPipInstall::FPipInstall()
```

AST · строки 171–202

```
173 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::FPipInstall)
175 Ветка препроцессора — #if WITH_PYTHON
177   Вызывает ensure(IsInGameThread())
179   Вызывает bInitialized.Store(false)
180   Записывает в BackgroundInstallRunnable значение nullptr
183   Записывает в PipInstallPath значение FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir() / TEXT("PipInstall"))
186   Объявляет — const FString EnvInstallPath = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_PIPINSTALL_PATH"));
187   Если (!EnvInstallPath.IsEmpty())
189     Объявляет — FText ErrReason;
190     Если (FPaths::ValidatePath(EnvInstallPath, &ErrReason))
192       Записывает в PipInstallPath значение FPaths::ConvertRelativePathToFull(EnvInstallPath)
194     Иначе
196       Вызывает UE_LOGF(LogPython, Warning, "UE_PIPINSTALL_PATH: Invalid path specified: %ls", *ErrReason.ToString())
200   Записывает в VenvInterp значение GetVenvInterpreter(PipInstallPath)
```

<a id="sym-314408"></a>

## FPipInstall::IsInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 217 · function

```
bool FPipInstall::IsInitialized() const
```

Возвращает результат bInitialized.Load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает bInitialized.Load()
```

<a id="sym-314409"></a>

## FPipInstall::IsBackgroundInstalling

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 222 · function

```
bool FPipInstall::IsBackgroundInstalling() const
```

AST · строки 222–225

```
224 Возвращает BackgroundInstallRunnable.IsValid() && BackgroundInstallRunnable->IsRunning()
```

<a id="sym-314410"></a>

## FPipInstall::WritePluginsListing

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 227 · function

```
FString FPipInstall::WritePluginsListing(TArray<TSharedRef<IPlugin>> & OutPythonPlugins) const
```

AST · строки 227–254

```
229 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::WritePluginsListing)
231 Вызывает OutPythonPlugins.Empty()
234 Объявляет — TArray<FString> PipPluginPaths;
235 Перебор — for ( const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetEnabledPlugins() )
237   Объявляет — const FPluginDescriptor& PluginDesc = Plugin->GetDescriptor();
238   Если (PluginDesc.CachedJson->HasTypedField(TEXT("PythonRequirements"), EJson::Array))
240     Объявляет — const FString PluginDescFile = FPaths::ConvertRelativePathToFull(Plugin->GetDescriptorFileName());
241     Вызывает PipPluginPaths.Add(PluginDescFile)
242     Вызывает OutPythonPlugins.Add(Plugin)
247 Объявляет — const FString PyPluginsListingFile = PipInstallPath / PluginsListingFilename;
248 Вызывает FFileHelper::SaveStringArrayToFile(PipPluginPaths, *PyPluginsListingFile)
251 Вызывает WriteSitePackagePthFile()
253 Возвращает PyPluginsListingFile
```

<a id="sym-314411"></a>

## FPipInstall::WritePluginDependencies

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 256 · function

```
FString FPipInstall::WritePluginDependencies(const TArray<TSharedRef<IPlugin>> & PythonPlugins,TArray<FString> & OutRequirements,TArray<FString> & OutExtraUrls) const
```

AST · строки 256–306

```
258 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::WritePluginDependencies)
260 Вызывает OutRequirements.Empty()
261 Вызывает OutExtraUrls.Empty()
263 Перебор — for (const TSharedRef<IPlugin>& Plugin : PythonPlugins)
265   Объявляет — const FPluginDescriptor& PluginDesc = Plugin->GetDescriptor();
266   Перебор — for (const TSharedPtr<FJsonValue>& JsonVal : PluginDesc.CachedJson->GetArrayField(TEXT("PythonRequirements")))
268     Объявляет — const TSharedPtr<FJsonObject>& JsonObj = JsonVal->AsObject();
269     Если (!CheckCompatiblePlatform(JsonObj, FPlatformMisc::GetUBTPlatform()))
271       Переходит к следующей итерации — continue;
274     Если (!CheckCompatibleArch(JsonObj, PyUtil::GetArchString()))
276       Переходит к следующей итерации — continue;
279     Объявляет — const TArray<TSharedPtr<FJsonValue>>* PyReqs;
280     Если (JsonObj->TryGetArrayField(TEXT("Requirements"), PyReqs))
282       Перебор — for (const TSharedPtr<FJsonValue>& JsonReqVal : *PyReqs)
284         Вызывает OutRequirements.Add(JsonReqVal->AsString())
288     Объявляет — const TArray<TSharedPtr<FJsonValue>>* PyUrls;
289     Если (JsonObj->TryGetArrayField(TEXT("ExtraIndexUrls"), PyUrls))
291       Перебор — for (const TSharedPtr<FJsonValue>& JsonUrlVal : *PyUrls)
293         Вызывает OutExtraUrls.Add(JsonUrlVal->AsString())
299 Объявляет — const FString MergedReqsFile = FPaths::ConvertRelativePathToFull(PipInstallPath / RequirementsInputFilename);
300 Объявляет — const FString ExtraUrlsFile = FPaths::ConvertRelativePathToFull(PipInstallPath / ExtraUrlsFilename);
302 Вызывает FFileHelper::SaveStringArrayToFile(OutRequirements, *MergedReqsFile)
303 Вызывает FFileHelper::SaveStringArrayToFile(OutExtraUrls, *ExtraUrlsFile)
305 Возвращает MergedReqsFile
```

<a id="sym-314412"></a>

## FCheckOrphanDirVisitor::FCheckOrphanDirVisitor

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 311 · function

```
FCheckOrphanDirVisitor::FCheckOrphanDirVisitor()
```

AST · строки 311–314

```
312 Инициализирует — : IPlatformFile::FDirectoryVisitor() , bOrphan(true)
314 Пустое тело функции.
```

<a id="sym-314413"></a>

## FCheckOrphanDirVisitor::Visit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 316 · function

```
bool FCheckOrphanDirVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDir)
```

AST · строки 316–352

```
318 Если (!bIsDir)
320   Записывает в bOrphan значение false
321   Возвращает true
331 Объявляет — const FString DirPath(FilenameOrDirectory);
332 Если (DirPath.EndsWith(TEXT("__pycache__")))
334   Возвращает true
337 Объявляет — FCheckOrphanDirVisitor SubDirVisit;
338 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
339 Объявляет — bool res = PlatformFile.IterateDirectory(FilenameOrDirectory, SubDirVisit);
341 Записывает в bOrphan значение bOrphan && SubDirVisit.bOrphan
342 Если (SubDirVisit.bOrphan)
344   Вызывает Orphans.Add(FilenameOrDirectory)
351 Возвращает res
```

<a id="sym-314414"></a>

## FPipInstall::CheckRemoveOrphanedPackages

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 362 · function

```
void FPipInstall::CheckRemoveOrphanedPackages(const FString & SitePackagesPath)
```

AST · строки 362–394

```
364 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::CheckRemoveOrphanedPackages)
366 Если (!FPaths::DirectoryExists(SitePackagesPath))
368   Завершает вызов без значения
372 Объявляет — FCheckOrphanDirVisitor DirVisit;
373 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
374 Если (!PlatformFile.IterateDirectory(*SitePackagesPath, DirVisit))
376   Завершает вызов без значения
379 Если (DirVisit.bOrphan)
382   Вызывает UE_LOGF(LogPython, Log, "PipInstall found orphan plugin site-package directory: %ls (removing)", *SitePackagesPath)
383   Вызывает PlatformFile.DeleteDirectoryRecursively(*SitePackagesPath)
385 Иначе
388   Перебор — for (const FString& OrphanDir : DirVisit.Orphans)
390     Вызывает UE_LOGF(LogPython, Log, "PipInstall found orphan plugin site-package directory: %ls (removing)", *OrphanDir)
391     Вызывает PlatformFile.DeleteDirectoryRecursively(*OrphanDir)
```

<a id="sym-314415"></a>

## FPipInstall::CheckInvalidPipEnv

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 396 · function

```
void FPipInstall::CheckInvalidPipEnv() const
```

AST · строки 396–422

```
398 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::CheckInvalidPipEnv)
400 Если (!FPaths::DirectoryExists(PipInstallPath))
402   Завершает вызов без значения
406 Объявляет — FString VenvConfig = PipInstallPath / TEXT("pyvenv.cfg");
407 Если (!FPaths::FileExists(VenvConfig))
409   Завершает вызов без значения
412 Объявляет — const FString VenvVersion = ParseVenvVersion();
413 Если (VenvVersion == TEXT(PY_VERSION))
415   Завершает вызов без значения
418 Вызывает UE_LOGF(LogPython, Display, "Engine python version (%ls) incompatible with venv (%ls), recreating...", TEXT(PY_VERSION), *VenvVersion)
420 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
421 Вызывает PlatformFile.DeleteDirectoryRecursively(*PipInstallPath)
```

<a id="sym-314416"></a>

## FPipInstall::SetupPipEnv

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 424 · function

```
bool FPipInstall::SetupPipEnv(FFeedbackContext * Context,bool bForceRebuild) const
```

AST · строки 424–462

```
426 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::SetupPipEnv)
428 Объявляет — const FString EngineInterp = PyUtil::GetInterpreterExecutablePath();
429 Ветка препроцессора — #ifdef PYTHON_CHECK_SYSEXEC
431   Вызывает RunPythonCmd(LOCTEXT("PipInstall.DebugInterpWeirdness", "Check Python sys.executable..."), EngineInterp, TEXT("-c \"import sys; print(f'sys.executable: {sys.executable}')\""), Context)
434 Если (!bForceRebuild && FPaths::FileExists(VenvInterp))
436   Возвращает SetupPipInstallUtils(Context)
439 Если (bForceRebuild)
441   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
442   Вызывает PlatformFile.DeleteDirectoryRecursively(*PipInstallPath)
445   Объявляет — TArray<TSharedRef<IPlugin>> PythonPlugins;
446   Вызывает WritePluginsListing(PythonPlugins)
448   Объявляет — TArray<FString> ReqInLines;
449   Объявляет — TArray<FString> ExtraUrls;
450   Объявляет — const FString ReqsInFile = WritePluginDependencies(PythonPlugins, ReqInLines, ExtraUrls);
453 Объявляет — const FString VenvCmd = FString::Printf(TEXT("-m venv \"%s\""), *FPaths::ConvertRelativePathToFull(PipInstallPath));
454 Объявляет — int32 Res = RunPythonCmd(EngineInterp, VenvCmd, Context);
455 Если (Res != 0)
457   Вызывает UE_LOGF(LogPython, Error, "Unable to create pip install environment (%d)", Res)
458   Возвращает false
461 Возвращает SetupPipInstallUtils(Context)
```

<a id="sym-314417"></a>

## FPipInstall::RemoveParsedDependencyFiles

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 464 · function

```
void FPipInstall::RemoveParsedDependencyFiles() const
```

AST · строки 464–474

```
466 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::RemoveParsedDependencyFiles)
468 Объявляет — const FString ParsedReqsFile = PipInstallPath / ParsedRequirementsFilename;
469 Если (FPaths::FileExists(ParsedReqsFile))
471   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
472   Вызывает PlatformFile.DeleteFile(*ParsedReqsFile)
```

<a id="sym-314418"></a>

## FPipInstall::ParsePluginDependencies

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 476 · function

```
bool FPipInstall::ParsePluginDependencies(const FString & MergedInRequirementsFile,FFeedbackContext * Context) const
```

AST · строки 476–492

```
478 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::ParsePluginDependencies)
480 Объявляет — const FString ParsedReqsFile = PipInstallPath / ParsedRequirementsFilename;
484 Объявляет — FString DisableHashes = TEXT("");
485 Если (!GetDefault<UPythonScriptPluginSettings>()->bPipStrictHashCheck)
487   Записывает в DisableHashes значение TEXT("--disable-hashes")
490 Объявляет — const FString Cmd = FString::Printf(TEXT("-m ue_parse_plugin_reqs %s -vv \"%s\" \"%s\""), *DisableHashes, *MergedInRequirementsFile, *ParsedReqsFile);
491 Возвращает (RunPythonCmd(VenvInterp, Cmd, Context) == 0)
```

<a id="sym-314419"></a>

## FPipInstall::LaunchPipInstallImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 494 · function

```
bool FPipInstall::LaunchPipInstallImpl(bool RunAsync,TSharedPtr<ICmdProgressNotifier> CmdProgressNotifier,FFeedbackContext * Context,FSimpleDelegate OnCompleted)
```

AST · строки 494–538

```
496 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::LaunchPipInstallImpl)
498 Если (IsBackgroundInstalling())
500   Возвращает false
503 Объявляет — const FString ParsedReqsFile = GetParsedRequirementsPath();
504 Объявляет — const FString ExtraUrlsFile = GetExtraUrlsPath();
506 Если (!FPaths::FileExists(ParsedReqsFile))
508   Вызывает UE_LOGF(LogPython, Warning, "PipInstaller background task already running")
509   Возвращает true
512 Объявляет — int ReqCount = CountCachedInstallRequirements();
513 Если ( ReqCount == 0 )
515   Возвращает true
518 Объявляет — TArray<FString> ExtraUrls;
519 Если (FPaths::FileExists(ExtraUrlsFile))
521   Вызывает FFileHelper::LoadFileToStringArray(ExtraUrls, *ExtraUrlsFile)
524 Объявляет — const FString Cmd = SetupPipInstallCmd(ParsedReqsFile, ExtraUrls);
526 Объявляет — TSharedPtr<ICmdProgressParser> ProgressParser = nullptr;
527 Если (CmdProgressNotifier.IsValid())
529   Записывает в ProgressParser значение MakeShared<FPipProgressParser>(ReqCount, CmdProgressNotifier.ToSharedRef())
532 Если (RunAsync)
534   Возвращает RunPipCmdAsync(VenvInterp, Cmd, Context, ProgressParser, MoveTemp(OnCompleted))
537 Возвращает RunPipCmdSync(VenvInterp, Cmd, Context, ProgressParser, MoveTemp(OnCompleted))
```

<a id="sym-314420"></a>

## FPipInstall::GetPipInstallPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 540 · function

```
FString FPipInstall::GetPipInstallPath() const
```

AST · строки 540–543

```
542 Возвращает PipInstallPath
```

<a id="sym-314421"></a>

## FPipInstall::GetPipSitePackagesPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 545 · function

```
FString FPipInstall::GetPipSitePackagesPath() const
```

AST · строки 545–555

```
547 Объявляет — const FString VenvPath = GetPipInstallPath();
548 Ветка препроцессора — #if PLATFORM_WINDOWS
549   Возвращает VenvPath / TEXT("Lib") / TEXT("site-packages")
550   Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
551     Возвращает VenvPath / TEXT("lib") / FString::Printf(TEXT("python%d.%d"), PY_MAJOR_VERSION, PY_MINOR_VERSION) / TEXT("site-packages")
552     Ветка препроцессора — #else
553       Операция — static_assert(false, "Python not supported on this platform!");
```

<a id="sym-314422"></a>

## FPipInstall::CacheDetectInstallDeps

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 557 · function

```
bool FPipInstall::CacheDetectInstallDeps(FFeedbackContext * Context)
```

AST · строки 557–568

```
559 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::CacheDetectInstallDeps)
561 Объявляет — const FString ReqsInFile = GetInputRequirementsPath();
562 Если (!ParsePluginDependencies(ReqsInFile, Context))
564   Возвращает false
567 Возвращает UpdateCachedInstallRequirements()
```

<a id="sym-314423"></a>

## FPipInstall::CountCachedInstallRequirements

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 571 · function

```
int32 FPipInstall::CountCachedInstallRequirements()
```

AST · строки 571–575

```
573 Объявляет — FScopeLock ScopeLock(&GuardCacheCS);
574 Возвращает CachedInstallRequirements.Num()
```

<a id="sym-314424"></a>

## FPipInstall::ClearCachedInstallRequirements

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 577 · function

```
void FPipInstall::ClearCachedInstallRequirements()
```

AST · строки 577–581

```
579 Объявляет — FScopeLock ScopeLock(&GuardCacheCS);
580 Вызывает CachedInstallRequirements.Empty()
```

<a id="sym-314425"></a>

## FPipInstall::UpdateCachedInstallRequirements

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 584 · function

```
bool FPipInstall::UpdateCachedInstallRequirements()
```

AST · строки 584–611

```
586 Объявляет — FScopeLock ScopeLock(&GuardCacheCS);
587 Вызывает CachedInstallRequirements.Empty()
589 Объявляет — const FString ParsedReqsFile = GetParsedRequirementsPath();
590 Если (!FPaths::FileExists(ParsedReqsFile))
592   Возвращает false
595 Объявляет — TArray<FString> ParsedReqLines;
596 Если ( !FFileHelper::LoadFileToStringArray(ParsedReqLines, *ParsedReqsFile) )
598   Возвращает false
601 Перебор — for (const FStringView Line : ParsedReqLines)
603   Объявляет — bool bCommentLine = Line.TrimStart().StartsWith(TCHAR('#'));
604   Если (!bCommentLine && !Line.Contains(TEXT("# [pkg:check]")))
606     Вызывает CachedInstallRequirements.Add(FString(Line))
610 Возвращает true
```

<a id="sym-314426"></a>

## FPipInstall::GetInputRequirementsPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 613 · function

```
FString FPipInstall::GetInputRequirementsPath() const
```

Возвращает результат FPaths::ConvertRelativePathToFull с аргументами PipInstallPath / RequirementsInputFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает FPaths::ConvertRelativePathToFull(PipInstallPath / RequirementsInputFilename)
```

<a id="sym-314427"></a>

## FPipInstall::GetParsedRequirementsPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 618 · function

```
FString FPipInstall::GetParsedRequirementsPath() const
```

Возвращает результат FPaths::ConvertRelativePathToFull с аргументами PipInstallPath / ParsedRequirementsFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает FPaths::ConvertRelativePathToFull(PipInstallPath / ParsedRequirementsFilename)
```

<a id="sym-314428"></a>

## FPipInstall::GetExtraUrlsPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 623 · function

```
FString FPipInstall::GetExtraUrlsPath() const
```

Возвращает результат FPaths::ConvertRelativePathToFull с аргументами PipInstallPath / ExtraUrlsFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает FPaths::ConvertRelativePathToFull(PipInstallPath / ExtraUrlsFilename)
```

<a id="sym-314429"></a>

## FPipInstall::WriteSitePackagePthFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 628 · function

```
void FPipInstall::WriteSitePackagePthFile() const
```

AST · строки 628–704

```
630 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::WriteSitePackagePthFile)
637 Объявляет — TArray<FString> PluginSitePackagePaths;
638 Объявляет — UE::FMutex Mutex;
640 Объявляет — TArray<TSharedRef<IPlugin>> Plugins = IPluginManager::Get().GetEnabledPlugins();
641 Вызывает ParallelFor(Plugins.Num(), [&PluginSitePackagePaths, &Plugins, &Mutex](int32 Index) { TSharedRef<IPlugin> Plugin = Plugins[Index]; const FString PythonContentPath = FPaths::ConvertRelativePathToFull(Plugin->GetContentDir() / TEXT("Python")); TArray<TTuple<bool,FString>> SitePackagePathChecks; SitePackagePathChecks.Reserve(PyUtil::GetSitePackageSubdirs().Num()); // Write platform/general site-packages paths per-plugin to .pth file to account for packaged python dependencies during pip install bool AnySitePackages = false; for (const FString& SitePkgDir : PyUtil::GetSitePackageSubdirs()) { FString ChkPath = PythonContentPath / SitePkgDir; bool bPathExists = FPaths::DirectoryExists(ChkPath); SitePackagePathChecks.Emplace(bPathExists, MoveTemp(ChkPath)); AnySitePackages |= bPathExists; } if (AnySitePackages) { UE::TUniqueLock ScopeLock(Mutex); for (auto& Check : SitePackagePathChecks) { if (Check.Get<0>()) { PluginSitePackagePaths.Emplace(MoveTemp(Check.Get<1>())); } } } } )
676 Перебор — for (const FDirectoryPath& AdditionalPath : GetDefault<UPythonScriptPluginSettings>()->AdditionalPaths)
678   Объявляет — FString AddPath = FPaths::ConvertRelativePathToFull(AdditionalPath.Path);
679   Если (FPaths::DirectoryExists(AddPath))
681     Вызывает PluginSitePackagePaths.Emplace(MoveTemp(AddPath))
687 Объявляет — TArray<FString> SystemEnvPaths;
688 Вызывает FPlatformMisc::GetEnvironmentVariable(TEXT("UE_PYTHONPATH")).ParseIntoArray(SystemEnvPaths, FPlatformMisc::GetPathVarDelimiter())
689 Перебор — for (FString& SystemEnvPath : SystemEnvPaths)
691   Если (FPaths::DirectoryExists(SystemEnvPath))
693     Вызывает PluginSitePackagePaths.Emplace(MoveTemp(SystemEnvPath))
699 Вызывает PluginSitePackagePaths.Sort()
702 Объявляет — const FString PyPluginsSitePackageFile = FPaths::ConvertRelativePathToFull(GetPipSitePackagesPath() / PluginsSitePackageFilename);
703 Вызывает FFileHelper::SaveStringArrayToFile(PluginSitePackagePaths, *PyPluginsSitePackageFile, FFileHelper::EEncodingOptions::ForceUTF8)
```

<a id="sym-314430"></a>

## FPipInstall::WriteSitePackagePthFile::__anon227923380102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 643 · function

```
FPipInstall::WriteSitePackagePthFile::__anon227923380102(int32 Index)
```

Лямбда AST · строки 643–672

```
642 Захват лямбды — [&PluginSitePackagePaths, &Plugins, &Mutex]
644 Объявляет — TSharedRef<IPlugin> Plugin = Plugins[Index];
645 Объявляет — const FString PythonContentPath = FPaths::ConvertRelativePathToFull(Plugin->GetContentDir() / TEXT("Python"));
647 Объявляет — TArray<TTuple<bool,FString>> SitePackagePathChecks;
648 Вызывает SitePackagePathChecks.Reserve(PyUtil::GetSitePackageSubdirs().Num())
651 Объявляет — bool AnySitePackages = false;
652 Перебор — for (const FString& SitePkgDir : PyUtil::GetSitePackageSubdirs())
654   Объявляет — FString ChkPath = PythonContentPath / SitePkgDir;
655   Объявляет — bool bPathExists = FPaths::DirectoryExists(ChkPath);
657   Вызывает SitePackagePathChecks.Emplace(bPathExists, MoveTemp(ChkPath))
658   Обновляет AnySitePackages операцией |= с bPathExists
661 Если (AnySitePackages)
663   Объявляет — UE::TUniqueLock ScopeLock(Mutex);
664   Перебор — for (auto& Check : SitePackagePathChecks)
666     Если (Check.Get<0>())
668       Вызывает PluginSitePackagePaths.Emplace(MoveTemp(Check.Get<1>()))
```

<a id="sym-314431"></a>

## FPipInstall::SetupPipInstallUtils

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 707 · function

```
bool FPipInstall::SetupPipInstallUtils(FFeedbackContext * Context) const
```

AST · строки 707–729

```
709 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::SetupPipInstallUtils)
711 Если (CheckPipInstallUtils(Context))
713   Возвращает true
716 Объявляет — const FString PythonScriptDir = GetPythonScriptPluginPath();
717 Если (PythonScriptDir.IsEmpty())
719   Возвращает false
722 Объявляет — const FString PipWheelsDir = FPaths::ConvertRelativePathToFull(PythonScriptDir / TEXT("Content/Python/Lib/wheels"));
723 Объявляет — const FString InstallRequirements = FPaths::ConvertRelativePathToFull(PythonScriptDir / TEXT("Content/Python/PipInstallUtils/requirements.txt"));
725 Объявляет — const FString PipInstallReq = TEXT("ue-pipinstall-utils==") + PipInstallUtilsVer;
726 Объявляет — const FString Cmd = FString::Printf(TEXT("-m pip install --upgrade --no-index --find-links \"%s\" -r \"%s\" %s"), *PipWheelsDir, *InstallRequirements, *PipInstallReq);
728 Возвращает (RunPythonCmd(VenvInterp, Cmd, Context) == 0)
```

<a id="sym-314432"></a>

## FPipInstall::CheckPipInstallUtils

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 732 · function

```
bool FPipInstall::CheckPipInstallUtils(FFeedbackContext * Context) const
```

AST · строки 732–737

```
735 Объявляет — const FString Cmd = FString::Printf(TEXT("-c \"import pkg_resources;dist=pkg_resources.working_set.find(pkg_resources.Requirement.parse('ue-pipinstall-utils'));exit(dist.version!='%s' if dist is not None else 1)\""), *PipInstallUtilsVer);
736 Возвращает (RunPythonCmd(VenvInterp, Cmd, Context) == 0)
```

<a id="sym-314433"></a>

## FPipInstall::SetupPipInstallCmd

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 739 · function

```
FString FPipInstall::SetupPipInstallCmd(const FString & ParsedReqsFile,const TArray<FString> & ExtraUrls) const
```

AST · строки 739–775

```
741 Объявляет — const UPythonScriptPluginSettings* ScriptSettings = GetDefault<UPythonScriptPluginSettings>();
743 Объявляет — FString Cmd = TEXT("-m pip install --disable-pip-version-check --only-binary=:all:");
746 Если (ScriptSettings->bPipStrictHashCheck)
748   Обновляет Cmd операцией += с TEXT(" --require-hashes")
751 Если (ScriptSettings->bOfflineOnly)
753   Обновляет Cmd операцией += с TEXT(" --no-index")
755 Иначе
755   Если (!ScriptSettings->OverrideIndexURL.IsEmpty())
757     Обновляет Cmd операцией += с TEXT(" --index-url ") + ScriptSettings->OverrideIndexURL
759   Иначе
759     Если (!ExtraUrls.IsEmpty())
761       Перебор — for (const FString& Url: ExtraUrls)
763         Обновляет Cmd операцией += с TEXT(" --extra-index-url ") + Url
767 Если (!ScriptSettings->ExtraInstallArgs.IsEmpty())
769   Обновляет Cmd операцией += с " " + ScriptSettings->ExtraInstallArgs
772 Обновляет Cmd операцией += с " -r \"" + ParsedReqsFile + "\""
774 Возвращает Cmd
```

<a id="sym-314434"></a>

## FPipInstall::RunPythonCmd

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 777 · function

```
int32 FPipInstall::RunPythonCmd(const FString & PythonInterp,const FString & Cmd,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser)
```

AST · строки 777–791

```
779 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::RunPythonCmd)
781 Вызывает UE_LOGF(LogPython, Log, "Running python command: python %ls", *Cmd)
783 Объявляет — int32 OutResult = 0;
784 Если (!FLoggedSubprocessSync::Run(OutResult, FPaths::ConvertRelativePathToFull(PythonInterp), Cmd, Context, CmdParser))
786   Вызывает UE_LOGF(LogPython, Error, "Unable to create python process")
787   Возвращает -1
790 Возвращает OutResult
```

<a id="sym-314435"></a>

## FPipInstall::RunPipCmdAsync

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 793 · function

```
bool FPipInstall::RunPipCmdAsync(const FString & PythonInterp,const FString & Cmd,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser,FSimpleDelegate OnCompleted)
```

AST · строки 793–816

```
795 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipInstall::RunPythonCmd)
797 Вызывает UE_LOGF(LogPython, Log, "Running background pip install: python %ls", *Cmd)
798 Записывает в BackgroundInstallRunnable значение MakeShared<FLoggedSubprocessThread>(FPaths::ConvertRelativePathToFull(PythonInterp), Cmd, Context, CmdParser)
799 Вызывает BackgroundInstallRunnable->OnCompleted().BindLambda([this, OnCompleted = MoveTemp(OnCompleted)](int32 ReturnCode) { if (ReturnCode == 0) { CacheDetectInstallDeps(); if (OnCompleted.IsBound()) { AsyncTask(ENamedThreads::GameThread, [OnCompleted]() { OnCompleted.Execute(); }); } } })
815 Возвращает BackgroundInstallRunnable->Launch()
```

<a id="sym-314436"></a>

## FPipInstall::RunPipCmdAsync::__anon227923380202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 800 · function

```
FPipInstall::RunPipCmdAsync::__anon227923380202(int32 ReturnCode)
```

Лямбда AST · строки 800–813

```
799 Захват лямбды — [this, OnCompleted = MoveTemp(OnCompleted)]
801 Если (ReturnCode == 0)
803   Вызывает CacheDetectInstallDeps()
805   Если (OnCompleted.IsBound())
807     Вызывает AsyncTask(ENamedThreads::GameThread, [OnCompleted]() { OnCompleted.Execute(); })
```

<a id="sym-314437"></a>

## FPipInstall::RunPipCmdAsync::__anon227923380202::__anon227923380302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 808 · function

```
FPipInstall::RunPipCmdAsync::__anon227923380202::__anon227923380302()
```

Лямбда AST · строки 808–810

```
807 Захват лямбды — [OnCompleted]
809 Вызывает OnCompleted.Execute()
```

<a id="sym-314438"></a>

## FPipInstall::RunPipCmdSync

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 818 · function

```
bool FPipInstall::RunPipCmdSync(const FString & PythonInterp,const FString & Cmd,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser,FSimpleDelegate OnCompleted)
```

AST · строки 818–830

```
820 Объявляет — int Res = RunPythonCmd(VenvInterp, Cmd, Context, CmdParser);
821 Если (Res == 0)
824   Объявляет — bool bCached = CacheDetectInstallDeps();
825   Вызывает OnCompleted.ExecuteIfBound()
826   Возвращает bCached
829 Возвращает false
```

<a id="sym-314439"></a>

## FPipInstall::GetPythonScriptPluginPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 833 · function

```
FString FPipInstall::GetPythonScriptPluginPath()
```

AST · строки 833–842

```
835 Объявляет — TSharedPtr<IPlugin> PythonPlugin = IPluginManager::Get().FindPlugin("PythonScriptPlugin");
836 Если (!PythonPlugin)
838   Возвращает TEXT("")
841 Возвращает PythonPlugin->GetBaseDir()
```

<a id="sym-314440"></a>

## FPipInstall::ParseVenvVersion

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 844 · function

```
FString FPipInstall::ParseVenvVersion() const
```

AST · строки 844–871

```
846 Объявляет — FString VenvConfig = PipInstallPath / TEXT("pyvenv.cfg");
847 Если (!FPaths::FileExists(VenvConfig))
849   Возвращает TEXT("")
852 Объявляет — TArray<FString> ConfigLines;
853 Если (!FFileHelper::LoadFileToStringArray(ConfigLines, *VenvConfig))
855   Возвращает TEXT("")
858 Перебор — for (FStringView Line : ConfigLines)
860   Объявляет — FStringView ChkLine = Line.TrimStartAndEnd();
861   Если (!ChkLine.StartsWith(TEXT("version =")))
863     Переходит к следующей итерации — continue;
866   Объявляет — FStringView Version = ChkLine.RightChop(9).TrimStart();
867   Возвращает FString(Version)
870 Возвращает TEXT("")
```

<a id="sym-314441"></a>

## FPipInstall::GetVenvInterpreter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 873 · function

```
FString FPipInstall::GetVenvInterpreter(const FString & InstallPath)
```

AST · строки 873–882

```
875 Ветка препроцессора — #if PLATFORM_WINDOWS
876   Возвращает InstallPath / TEXT("Scripts/python.exe")
877   Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
878     Возвращает InstallPath / TEXT("bin/python3")
879     Ветка препроцессора — #else
880       Операция — static_assert(false, "Python not supported on this platform!");
```

<a id="sym-314442"></a>

## FPipInstall::CheckCompatiblePlatform

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 884 · function

```
bool FPipInstall::CheckCompatiblePlatform(const TSharedPtr<FJsonObject> & JsonObject,const FString & PlatformName)
```

AST · строки 884–888

```
886 Объявляет — FString JsonPlatform;
887 Возвращает !JsonObject->TryGetStringField(TEXT("Platform"), JsonPlatform) || JsonPlatform.Equals(TEXT("All"), ESearchCase::IgnoreCase) || JsonPlatform.Equals(PlatformName, ESearchCase::IgnoreCase)
```

<a id="sym-314443"></a>

## FPipInstall::CheckCompatibleArch

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.cpp, строка 890 · function

```
bool FPipInstall::CheckCompatibleArch(const TSharedPtr<FJsonObject> & JsonObject,const FString & ArchName)
```

AST · строки 890–894

```
892 Объявляет — FString JsonArch;
893 Возвращает !JsonObject->TryGetStringField(TEXT("Architecture"), JsonArch) || JsonArch.Equals(TEXT("All"), ESearchCase::IgnoreCase) || JsonArch.Equals(ArchName, ESearchCase::IgnoreCase)
```

<a id="sym-314444"></a>

## FPipInstall::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 23 · prototype

```
FPipInstall & FPipInstall::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-314445"></a>

## FPipInstall::InitPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 26 · prototype

```
bool FPipInstall::InitPipInstall()
```

[Разбор связанной реализации](symbols-0315.md#sym-314401)

Комментарий исходника

```
IPipInstall Interface Implementation
```

<a id="sym-314446"></a>

## FPipInstall::LaunchPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 28 · prototype

```
bool FPipInstall::LaunchPipInstall(bool RunAsync,TSharedPtr<ICmdProgressNotifier> CmdProgressNotifier=nullptr,FSimpleDelegate OnCompleted=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0315.md#sym-314402)

Комментарий исходника

```
Run pip to install all missing dependencies for enabled plugins
```

<a id="sym-314447"></a>

## FPipInstall::IsInstalling

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 30 · prototype

```
bool FPipInstall::IsInstalling()
```

[Разбор связанной реализации](symbols-0315.md#sym-314403)

Комментарий исходника

```
Check if a background install is still running
```

<a id="sym-314448"></a>

## FPipInstall::GetNumPackagesToInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 33 · prototype

```
int32 FPipInstall::GetNumPackagesToInstall()
```

[Разбор связанной реализации](symbols-0315.md#sym-314404)

Комментарий исходника

```
Get number of missing python packages to install
```

<a id="sym-314449"></a>

## FPipInstall::GetPackageInstallList

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 35 · prototype

```
bool FPipInstall::GetPackageInstallList(TArray<FString> & PyPackages)
```

[Разбор связанной реализации](symbols-0315.md#sym-314405)

Комментарий исходника

```
Get list of python packages to install
```

<a id="sym-314450"></a>

## FPipInstall::RegisterPipSitePackagesPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 38 · prototype

```
bool FPipInstall::RegisterPipSitePackagesPath() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314406)

Комментарий исходника

```
Register the site-packages path with embedded python env
```

<a id="sym-314451"></a>

## FPipInstall::FPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 42 · prototype

```
FPipInstall::FPipInstall()
```

[Разбор связанной реализации](symbols-0315.md#sym-314407)

<a id="sym-314452"></a>

## FPipInstall::IsInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 47 · prototype

```
bool FPipInstall::IsInitialized() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314408)

<a id="sym-314453"></a>

## FPipInstall::IsBackgroundInstalling

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 48 · prototype

```
bool FPipInstall::IsBackgroundInstalling() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314409)

<a id="sym-314454"></a>

## FPipInstall::CheckRemoveOrphanedPackages

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 50 · prototype

```
void FPipInstall::CheckRemoveOrphanedPackages(const FString & SitePackagesPath)
```

[Разбор связанной реализации](symbols-0315.md#sym-314414)

<a id="sym-314455"></a>

## FPipInstall::CheckInvalidPipEnv

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 51 · prototype

```
void FPipInstall::CheckInvalidPipEnv() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314415)

<a id="sym-314456"></a>

## FPipInstall::WritePluginsListing

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 53 · prototype

```
FString FPipInstall::WritePluginsListing(TArray<TSharedRef<IPlugin>> & OutPythonPlugins) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314410)

<a id="sym-314457"></a>

## FPipInstall::WritePluginDependencies

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 54 · prototype

```
FString FPipInstall::WritePluginDependencies(const TArray<TSharedRef<IPlugin>> & PythonPlugins,TArray<FString> & OutRequirements,TArray<FString> & OutExtraUrls) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314411)

<a id="sym-314458"></a>

## FPipInstall::SetupPipEnv

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 56 · prototype

```
bool FPipInstall::SetupPipEnv(FFeedbackContext * Context,bool bForceRebuild=false) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314416)

<a id="sym-314459"></a>

## FPipInstall::RemoveParsedDependencyFiles

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 57 · prototype

```
void FPipInstall::RemoveParsedDependencyFiles() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314417)

<a id="sym-314460"></a>

## FPipInstall::ParsePluginDependencies

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 58 · prototype

```
bool FPipInstall::ParsePluginDependencies(const FString & MergedInRequirementsFile,FFeedbackContext * Context) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314418)

<a id="sym-314461"></a>

## FPipInstall::LaunchPipInstallImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 59 · prototype

```
bool FPipInstall::LaunchPipInstallImpl(bool RunAsync,TSharedPtr<ICmdProgressNotifier> CmdProgressNotifier,FFeedbackContext * Context,FSimpleDelegate OnCompleted)
```

[Разбор связанной реализации](symbols-0315.md#sym-314419)

<a id="sym-314462"></a>

## FPipInstall::GetPipInstallPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 61 · prototype

```
FString FPipInstall::GetPipInstallPath() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314420)

<a id="sym-314463"></a>

## FPipInstall::GetPipSitePackagesPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 62 · prototype

```
FString FPipInstall::GetPipSitePackagesPath() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314421)

<a id="sym-314464"></a>

## FPipInstall::CacheDetectInstallDeps

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 64 · prototype

```
bool FPipInstall::CacheDetectInstallDeps(FFeedbackContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-0315.md#sym-314422)

<a id="sym-314465"></a>

## FPipInstall::CountCachedInstallRequirements

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 66 · prototype

```
int32 FPipInstall::CountCachedInstallRequirements()
```

[Разбор связанной реализации](symbols-0315.md#sym-314423)

<a id="sym-314466"></a>

## FPipInstall::ClearCachedInstallRequirements

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 67 · prototype

```
void FPipInstall::ClearCachedInstallRequirements()
```

[Разбор связанной реализации](symbols-0315.md#sym-314424)

<a id="sym-314467"></a>

## FPipInstall::UpdateCachedInstallRequirements

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 68 · prototype

```
bool FPipInstall::UpdateCachedInstallRequirements()
```

[Разбор связанной реализации](symbols-0315.md#sym-314425)

<a id="sym-314468"></a>

## FPipInstall::GetInputRequirementsPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 72 · prototype

```
FString FPipInstall::GetInputRequirementsPath() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314426)

<a id="sym-314469"></a>

## FPipInstall::GetParsedRequirementsPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 73 · prototype

```
FString FPipInstall::GetParsedRequirementsPath() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314427)

<a id="sym-314470"></a>

## FPipInstall::GetExtraUrlsPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 74 · prototype

```
FString FPipInstall::GetExtraUrlsPath() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314428)

<a id="sym-314471"></a>

## FPipInstall::WriteSitePackagePthFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 76 · prototype

```
void FPipInstall::WriteSitePackagePthFile() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314429)

<a id="sym-314472"></a>

## FPipInstall::SetupPipInstallUtils

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 77 · prototype

```
bool FPipInstall::SetupPipInstallUtils(FFeedbackContext * Context) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314431)

<a id="sym-314473"></a>

## FPipInstall::CheckPipInstallUtils

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 78 · prototype

```
bool FPipInstall::CheckPipInstallUtils(FFeedbackContext * Context) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314432)

<a id="sym-314474"></a>

## FPipInstall::ParseVenvVersion

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 80 · prototype

```
FString FPipInstall::ParseVenvVersion() const
```

[Разбор связанной реализации](symbols-0315.md#sym-314440)

<a id="sym-314475"></a>

## FPipInstall::SetupPipInstallCmd

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 81 · prototype

```
FString FPipInstall::SetupPipInstallCmd(const FString & ParsedReqsFile,const TArray<FString> & ExtraUrls) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314433)

<a id="sym-314476"></a>

## FPipInstall::RunPipCmdAsync

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 82 · prototype

```
bool FPipInstall::RunPipCmdAsync(const FString & PythonInterp,const FString & Cmd,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser,FSimpleDelegate OnCompleted=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0315.md#sym-314435)

<a id="sym-314477"></a>

## FPipInstall::RunPipCmdSync

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 83 · prototype

```
bool FPipInstall::RunPipCmdSync(const FString & PythonInterp,const FString & Cmd,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser,FSimpleDelegate OnCompleted=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0315.md#sym-314438)

<a id="sym-314478"></a>

## FPipInstall::RunPythonCmd

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 85 · prototype

```
int32 FPipInstall::RunPythonCmd(const FString & PythonInterp,const FString & Cmd,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser=nullptr)
```

[Разбор связанной реализации](symbols-0315.md#sym-314434)

<a id="sym-314479"></a>

## FPipInstall::GetPythonScriptPluginPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 87 · prototype

```
FString FPipInstall::GetPythonScriptPluginPath()
```

[Разбор связанной реализации](symbols-0315.md#sym-314439)

<a id="sym-314480"></a>

## FPipInstall::GetVenvInterpreter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 88 · prototype

```
FString FPipInstall::GetVenvInterpreter(const FString & InstallPath)
```

[Разбор связанной реализации](symbols-0315.md#sym-314441)

<a id="sym-314481"></a>

## FPipInstall::CheckCompatibleArch

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 90 · prototype

```
bool FPipInstall::CheckCompatibleArch(const TSharedPtr<FJsonObject> & JsontObject,const FString & ArchName)
```

[Разбор связанной реализации](symbols-0315.md#sym-314443)

<a id="sym-314482"></a>

## FPipInstall::CheckCompatiblePlatform

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstall.h, строка 91 · prototype

```
bool FPipInstall::CheckCompatiblePlatform(const TSharedPtr<FJsonObject> & JsonObject,const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0315.md#sym-314442)

<a id="sym-314483"></a>

## FSlowTaskNotifier::FSlowTaskNotifier

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.cpp, строка 12 · function

```
FSlowTaskNotifier::FSlowTaskNotifier(float GuessSteps,const FText & Description)
```

AST · строки 12–19

```
13 Инициализирует — : SlowTask(MakePimpl<FSlowTask>(GuessSteps, Description, true, *GWarn)) , TotalWork(FMath::Max(GuessSteps, 1.0f)) , WorkDone(SlowTask->CompletedWork)
17 Вызывает SlowTask->Initialize()
18 Записывает в SlowTask->Visibility значение ESlowTaskVisibility::Important
```

<a id="sym-314484"></a>

## FSlowTaskNotifier::~FSlowTaskNotifier

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.cpp, строка 21 · function

```
FSlowTaskNotifier::~FSlowTaskNotifier()
```

Передаёт управление SlowTask->Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает SlowTask->Destroy()
```

<a id="sym-314485"></a>

## FSlowTaskNotifier::UpdateProgress

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.cpp, строка 26 · function

```
void FSlowTaskNotifier::UpdateProgress(float UpdateWorkDone,float UpdateTotalWork,const FText & Status)
```

AST · строки 26–39

```
29 Объявляет — float NextDone = TotalWork * UpdateWorkDone / UpdateTotalWork;
30 Объявляет — float NextStep = FMath::Max(NextDone - WorkDone, 0.0f);
31 Объявляет — float ProgLeft = FMath::Max(TotalWork - WorkDone, 0.0f);
34 Объявляет — float NextWork = FMath::Clamp(NextStep, 0.0f, 0.9*ProgLeft);
37 Вызывает SlowTask->EnterProgressFrame(NextWork)
38 Обновляет WorkDone операцией += с NextWork
```

<a id="sym-314486"></a>

## FSlowTaskNotifier::Completed

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.cpp, строка 41 · function

```
void FSlowTaskNotifier::Completed(bool bSuccess)
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-314487"></a>

## FAsyncTaskCmdNotifier::FAsyncTaskCmdNotifier

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.cpp, строка 46 · function

```
FAsyncTaskCmdNotifier::FAsyncTaskCmdNotifier(float GuessSteps,const FText & Description)
```

AST · строки 46–59

```
47 Инициализирует — : TotalWork(FMath::Max(GuessSteps, 1.0f)), WorkDone(0.0f)
49 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
50 Записывает в NotificationConfig.bIsHeadless значение false
51 Записывает в NotificationConfig.TitleText значение Description
52 Записывает в NotificationConfig.LogCategory значение &LogPython
53 Вызывает NotificationConfig.bCanCancel.Set(false)
54 Вызывает NotificationConfig.bKeepOpenOnSuccess.Set(true)
55 Вызывает NotificationConfig.bKeepOpenOnFailure.Set(true)
57 Записывает в AsyncNotifier значение MakePimpl<FAsyncTaskNotification>(NotificationConfig)
58 Вызывает AsyncNotifier->SetNotificationState(FAsyncNotificationStateData(Description, FText::GetEmpty(), EAsyncTaskNotificationState::Pending))
```

<a id="sym-314488"></a>

## FAsyncTaskCmdNotifier::UpdateProgress

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.cpp, строка 61 · function

```
void FAsyncTaskCmdNotifier::UpdateProgress(float UpdateWorkDone,float UpdateTotalWork,const FText & Status)
```

AST · строки 61–65

```
63 Объявляет — float PctDone = (float)UpdateWorkDone / UpdateTotalWork;
64 Вызывает AsyncNotifier->SetProgressText(FText::Format(LOCTEXT("AsyncTaskCmdNotifier.StatusFmt", "{0} [{1}]"), Status, FText::AsPercent(PctDone)))
```

<a id="sym-314489"></a>

## FAsyncTaskCmdNotifier::Completed

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.cpp, строка 67 · function

```
void FAsyncTaskCmdNotifier::Completed(bool bSuccess)
```

Передаёт управление AsyncNotifier->SetComplete с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает AsyncNotifier->SetComplete(bSuccess)
```

<a id="sym-314490"></a>

## FSlowTaskNotifier::FSlowTaskNotifier

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.h, строка 16 · prototype

```
FSlowTaskNotifier::FSlowTaskNotifier(float GuessSteps,const FText & Description)
```

[Разбор связанной реализации](symbols-0315.md#sym-314483)

<a id="sym-314491"></a>

## FSlowTaskNotifier::UpdateProgress

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.h, строка 20 · prototype

```
void FSlowTaskNotifier::UpdateProgress(float UpdateWorkDone,float UpdateTotalWork,const FText & Status)
```

[Разбор связанной реализации](symbols-0315.md#sym-314485)

Комментарий исходника

```
ICmdProgressNotifier methods
```

<a id="sym-314492"></a>

## FSlowTaskNotifier::Completed

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.h, строка 21 · prototype

```
void FSlowTaskNotifier::Completed(bool bSuccess)
```

[Разбор связанной реализации](symbols-0315.md#sym-314486)

<a id="sym-314493"></a>

## FAsyncTaskCmdNotifier::FAsyncTaskCmdNotifier

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.h, строка 35 · prototype

```
FAsyncTaskCmdNotifier::FAsyncTaskCmdNotifier(float GuessSteps,const FText & Description)
```

[Разбор связанной реализации](symbols-0315.md#sym-314487)

<a id="sym-314494"></a>

## FAsyncTaskCmdNotifier::UpdateProgress

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.h, строка 38 · prototype

```
void FAsyncTaskCmdNotifier::UpdateProgress(float UpdateWorkDone,float UpdateTotalWork,const FText & Status)
```

[Разбор связанной реализации](symbols-0315.md#sym-314488)

Комментарий исходника

```
ICmdProgressNotifier methods
```

<a id="sym-314495"></a>

## FAsyncTaskCmdNotifier::Completed

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallCmdNotifiers.h, строка 39 · prototype

```
void FAsyncTaskCmdNotifier::Completed(bool bSuccess)
```

[Разбор связанной реализации](symbols-0315.md#sym-314489)

<a id="sym-314496"></a>

## SPipInstallDialogWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 25 · function

```
SPipInstallDialogWidget::SLATE_BEGIN_ARGS(SPipInstallDialogWidget)
```

AST · строки 25–29

```
26 Инициализирует — : _PipInstallPtr(nullptr) , _AllowBackground(true) , _DialogWindow(nullptr)
29 Пустое тело функции.
```

<a id="sym-314497"></a>

## SPipInstallDialogWidget::Construct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 37 · function

```
void SPipInstallDialogWidget::Construct(const FArguments & Args)
```

AST · строки 37–102

```
39 Записывает в PipInstallPtr значение Args._PipInstallPtr
40 Записывает в DialogWindow значение Args._DialogWindow
41 Записывает в AllowBackground значение Args._AllowBackground
43 Вызывает InitInsallList()
45 Объявляет — FText InstallButtonTooltip;
46 Объявляет — FText CancelButtonTooltip;
47 Если (AllowBackground)
49   Записывает в InstallButtonTooltip значение LOCTEXT("PipInstallUI.InstallBG.ToolTip", "Click to begin background package installation")
50   Записывает в CancelButtonTooltip значение LOCTEXT("PipInstallUI.CancelBG.ToolTip", "Click to begin background package installation")
52 Иначе
54   Записывает в InstallButtonTooltip значение LOCTEXT("PipInstallUI.InstallFG.ToolTip", "Click to begin package installation")
55   Записывает в CancelButtonTooltip значение LOCTEXT("PipInstallUI.CancelFG.ToolTip", "Packages must be installed to continue")
58 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .Text(FText::FormatOrdered(LOCTEXT("PipInstallPackages.Title", "Packages to Install ({0}): "), PipInstallPtr->GetNumPackagesToInstall())) ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(200.0) .Padding(2) [ SAssignNew(PackageInstallList, SListView<TSharedPtr<FString>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&InstallPackages) .OnGenerateRow(this, &SPipInstallDialogWidget::OnGenerateListRow) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SUniformGridPanel) + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("PipInstallUI.Install", "Install Packages")) .ToolTipText(InstallButtonTooltip) .OnClicked(this, &SPipInstallDialogWidget::OnInstallClicked) ] + SUniformGridPanel::Slot(2, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("PipInstallUI.Cancel", "Cancel")) .IsEnabled(AllowBackground && !PipInstallPtr->IsInstalling()) .ToolTipText(CancelButtonTooltip) .OnClicked(this, &SPipInstallDialogWidget::OnCancelClicked) ] ] ]
```

<a id="sym-314498"></a>

## SPipInstallDialogWidget::SupportsKeyboardFocus

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 105 · function

```
bool SPipInstallDialogWidget::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-314499"></a>

## SPipInstallDialogWidget::OnKeyDown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 106 · function

```
FReply SPipInstallDialogWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 106–118

```
108 Если (InKeyEvent.GetKey() == EKeys::Escape && AllowBackground)
110   Возвращает OnCancelClicked()
112 Иначе
112   Если ( InKeyEvent.GetKey() == EKeys::Enter )
114     Возвращает OnInstallClicked()
117 Возвращает FReply::Unhandled()
```

<a id="sym-314500"></a>

## SPipInstallDialogWidget::ShouldStartInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 121 · function

```
bool SPipInstallDialogWidget::ShouldStartInstall()
```

AST · строки 121–124

```
123 Возвращает StartInstall
```

<a id="sym-314501"></a>

## SPipInstallDialogWidget::InitInsallList

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 127 · function

```
void SPipInstallDialogWidget::InitInsallList()
```

AST · строки 127–144

```
129 Объявляет — TArray<FString> Packages;
130 Вызывает PipInstallPtr->GetPackageInstallList(Packages)
131 Перебор — for ( const FString& Package : Packages )
134   Объявляет — FStringView PackageView = Package;
135   Вызывает PackageView.TrimStartInline()
136   Объявляет — int32 CutIdx;
137   Если (PackageView.FindChar(TEXT(' '), CutIdx))
139     Вызывает PackageView.LeftInline(CutIdx)
142   Вызывает InstallPackages.Add(MakeShared<FString>(PackageView))
```

<a id="sym-314502"></a>

## SPipInstallDialogWidget::OnGenerateListRow

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 146 · function

```
TSharedRef<ITableRow> SPipInstallDialogWidget::OnGenerateListRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 146–166

```
148 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) +SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .ColorAndOpacity(FLinearColor::Black) ] +SOverlay::Slot() .Padding(0.0f) [ SNew(STextBlock) .Text(FText::FromString(*InItem.Get())) ] ]
```

<a id="sym-314503"></a>

## SPipInstallDialogWidget::OnInstallClicked

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 168 · function

```
FReply SPipInstallDialogWidget::OnInstallClicked()
```

AST · строки 168–177

```
170 Записывает в StartInstall значение true
171 Если (DialogWindow.IsValid())
173   Вызывает DialogWindow.Pin()->RequestDestroyWindow()
176 Возвращает FReply::Handled()
```

<a id="sym-314504"></a>

## SPipInstallDialogWidget::OnCancelClicked

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 179 · function

```
FReply SPipInstallDialogWidget::OnCancelClicked()
```

AST · строки 179–188

```
181 Записывает в StartInstall значение false
182 Если (DialogWindow.IsValid())
184   Вызывает DialogWindow.Pin()->RequestDestroyWindow()
187 Возвращает FReply::Handled()
```

<a id="sym-314505"></a>

## ShowPackageInstallDialogModal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 206 · function

```
bool ShowPackageInstallDialogModal(IPipInstall & PipInstall,bool bAllowBackground)
```

AST · строки 206–231

```
208 Объявляет — TSharedPtr<SWindow> ParentWindow = nullptr;
209 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
211   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
212   Записывает в ParentWindow значение MainFrame.GetParentWindow()
215 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("PipInstallDialog.Title", "Python Dependencies Install")) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PrimaryWorkArea);
220 Объявляет — TSharedPtr<SPipInstallDialogWidget> PipInstallDialog;
221 Вызывает Window->SetContent( SAssignNew(PipInstallDialog, SPipInstallDialogWidget) .PipInstallPtr(&PipInstall) .AllowBackground(bAllowBackground) .DialogWindow(Window) )
228 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, /*bSlowTaskWindow =*/false)
230 Возвращает PipInstallDialog->ShouldStartInstall()
```

<a id="sym-314506"></a>

## FPipInstallHelper::GetNumPackagesToInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 233 · function

```
int FPipInstallHelper::GetNumPackagesToInstall()
```

AST · строки 233–245

```
235 Вызывает check(IsInGameThread())
237 Объявляет — IPipInstall& PipInstall = IPipInstall::Get();
238 Если (!PipInstall.InitPipInstall())
240   Вызывает UE_LOGF(LogPython, Error, "Unable to initialize Pip Install")
241   Возвращает -1
244 Возвращает PipInstall.GetNumPackagesToInstall()
```

<a id="sym-314507"></a>

## FPipInstallHelper::ShowPipInstallDialog

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 248 · function

```
EPipInstallDialogResult FPipInstallHelper::ShowPipInstallDialog(bool bAllowBackgroundInstall,FSimpleDelegate OnCompleted)
```

AST · строки 248–287

```
250 Вызывает check(IsInGameThread())
252 Объявляет — IPipInstall& PipInstall = IPipInstall::Get();
253 Если (!PipInstall.InitPipInstall())
255   Вызывает UE_LOGF(LogPython, Error, "Unable to initialize Pip Install")
256   Возвращает EPipInstallDialogResult::Error
264 Объявляет — bool bClickedInstall = ShowPackageInstallDialogModal(PipInstall, bAllowBackgroundInstall);
267 Если (PipInstall.GetNumPackagesToInstall() == 0)
269   Возвращает EPipInstallDialogResult::Finished
273 Если (!bAllowBackgroundInstall)
275   Возвращает (PipInstallLauncher::StartSync(PipInstall, MoveTemp(OnCompleted)) ? EPipInstallDialogResult::Finished : EPipInstallDialogResult::Error)
277 Иначе
277   Если (PipInstall.IsInstalling())
279     Возвращает EPipInstallDialogResult::BackgroundInstall
281   Иначе
281     Если (bClickedInstall)
283       Возвращает (PipInstallLauncher::StartAsync(PipInstall, MoveTemp(OnCompleted)) ? EPipInstallDialogResult::BackgroundInstall : EPipInstallDialogResult::Error)
286 Возвращает EPipInstallDialogResult::Canceled
```

<a id="sym-314508"></a>

## FPipInstallHelper::LaunchHeadlessPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 289 · function

```
bool FPipInstallHelper::LaunchHeadlessPipInstall()
```

AST · строки 289–301

```
291 Вызывает check(IsInGameThread())
293 Объявляет — IPipInstall& PipInstall = IPipInstall::Get();
294 Если (!PipInstall.InitPipInstall())
296   Вызывает UE_LOGF(LogPython, Error, "Unable to initialize Pip Install")
297   Возвращает false
300 Возвращает PipInstallLauncher::StartSync(PipInstall)
```

<a id="sym-314509"></a>

## FPythonScriptInitHelper::InitPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 303 · function

```
void FPythonScriptInitHelper::InitPython(FSimpleDelegate OnInitialized,FSimpleDelegate OnPythonUnavailable)
```

AST · строки 303–317

```
305 Вызывает IPythonScriptPlugin::Get()->ForceEnablePythonAtRuntime()
306 Вызывает IPythonScriptPlugin::Get()->RegisterOnPythonConfigured(FSimpleDelegate::CreateLambda([OnInitialized = MoveTemp(OnInitialized), OnPythonUnavailable = MoveTemp(OnPythonUnavailable)]() mutable { if (IPythonScriptPlugin::Get()->IsPythonAvailable()) { IPythonScriptPlugin::Get()->RegisterOnPythonInitialized(MoveTemp(OnInitialized)); } else { OnPythonUnavailable.ExecuteIfBound(); } }))
```

<a id="sym-314510"></a>

## FPythonScriptInitHelper::InitPython::__anon614a1a4b0102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 307 · function

```
FPythonScriptInitHelper::InitPython::__anon614a1a4b0102()
```

Лямбда AST · строки 307–316

```
306 Захват лямбды — [OnInitialized = MoveTemp(OnInitialized), OnPythonUnavailable = MoveTemp(OnPythonUnavailable)]
308 Если (IPythonScriptPlugin::Get()->IsPythonAvailable())
310   Вызывает IPythonScriptPlugin::Get()->RegisterOnPythonInitialized(MoveTemp(OnInitialized))
312 Иначе
314   Вызывает OnPythonUnavailable.ExecuteIfBound()
```

<a id="sym-314511"></a>

## FPythonScriptInitHelper::InitPythonAndPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 319 · function

```
void FPythonScriptInitHelper::InitPythonAndPipInstall(FSimpleDelegate OnPipInstalled,FSimpleDelegate OnPythonUnavailable)
```

AST · строки 319–334

```
321 Вызывает InitPython(FSimpleDelegate::CreateLambda([OnPipInstalled = MoveTemp(OnPipInstalled)]() { // Run deferred pip install through UI interface if necessary int NumPackages = FPipInstallHelper::GetNumPackagesToInstall(); if (NumPackages > 0) { FPipInstallHelper::ShowPipInstallDialog(true, OnPipInstalled); } else { OnPipInstalled.ExecuteIfBound(); } }), MoveTemp(OnPythonUnavailable))
```

<a id="sym-314512"></a>

## FPythonScriptInitHelper::InitPythonAndPipInstall::__anon614a1a4b0202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 322 · function

```
FPythonScriptInitHelper::InitPythonAndPipInstall::__anon614a1a4b0202()
```

Лямбда AST · строки 322–333

```
321 Захват лямбды — [OnPipInstalled = MoveTemp(OnPipInstalled)]
324 Объявляет — int NumPackages = FPipInstallHelper::GetNumPackagesToInstall();
325 Если (NumPackages > 0)
327   Вызывает FPipInstallHelper::ShowPipInstallDialog(true, OnPipInstalled)
329 Иначе
331   Вызывает OnPipInstalled.ExecuteIfBound()
```

<a id="sym-314513"></a>

## PipInstallLauncher::StartSync

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 339 · function

```
bool PipInstallLauncher::StartSync(IPipInstall & PipInstall,FSimpleDelegate OnCompleted)
```

AST · строки 339–343

```
341 Объявляет — TSharedPtr<ICmdProgressNotifier> CmdNotifier = MakeShared<FSlowTaskNotifier>(PipInstall.GetNumPackagesToInstall(), LOCTEXT("PipInstall.FGInstallText", "Installing Python Dependencies..."));
342 Возвращает PipInstall.LaunchPipInstall(false, CmdNotifier, MoveTemp(OnCompleted))
```

<a id="sym-314514"></a>

## PipInstallLauncher::StartAsync

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallHelpers.cpp, строка 345 · function

```
bool PipInstallLauncher::StartAsync(IPipInstall & PipInstall,FSimpleDelegate OnCompleted)
```

AST · строки 345–349

```
347 Объявляет — TSharedPtr<ICmdProgressNotifier> CmdProgressNotifier = MakeShared<FAsyncTaskCmdNotifier>(PipInstall.GetNumPackagesToInstall(), LOCTEXT("PipInstall.BGInstallText", "Installing Python Dependencies..."));
348 Возвращает PipInstall.LaunchPipInstall(true, CmdProgressNotifier, MoveTemp(OnCompleted))
```

<a id="sym-314515"></a>

## PipInstallLauncher::StartSync

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallLauncher.h, строка 9 · prototype

```
bool PipInstallLauncher::StartSync(IPipInstall & PipInstall,FSimpleDelegate OnCompleted=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0315.md#sym-314513)

<a id="sym-314516"></a>

## PipInstallLauncher::StartAsync

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipInstallLauncher.h, строка 10 · prototype

```
bool PipInstallLauncher::StartAsync(IPipInstall & PipInstall,FSimpleDelegate OnCompleted=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0315.md#sym-314514)

<a id="sym-314517"></a>

## FPipProgressParser::FPipProgressParser

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 14 · function

```
FPipProgressParser::FPipProgressParser(int GuessRequirementsCount,TSharedRef<ICmdProgressNotifier> InCmdNotifier)
```

AST · строки 14–18

```
15 Инициализирует — : RequirementsDone(0.0f) , RequirementsCount(FMath::Max(2.0f*GuessRequirementsCount,1.0f)) , CmdNotifier(InCmdNotifier)
18 Пустое тело функции.
```

<a id="sym-314518"></a>

## FPipProgressParser::GetTotalWork

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 20 · function

```
float FPipProgressParser::GetTotalWork()
```

AST · строки 20–23

```
22 Возвращает RequirementsCount
```

<a id="sym-314519"></a>

## FPipProgressParser::GetWorkDone

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 25 · function

```
float FPipProgressParser::GetWorkDone()
```

AST · строки 25–28

```
27 Возвращает RequirementsDone
```

<a id="sym-314520"></a>

## FPipProgressParser::UpdateStatus

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 30 · function

```
bool FPipProgressParser::UpdateStatus(const FString & ChkLine)
```

AST · строки 30–47

```
32 Объявляет — FString TrimLine = ChkLine.TrimStartAndEnd();
34 Если (!CheckUpdateMatch(TrimLine))
36   Возвращает false
39 Объявляет — FText Status = FText::FromString(ReplaceUpdateStrs(TrimLine));
40 Вызывает CmdNotifier->UpdateProgress(RequirementsDone, RequirementsCount, Status)
42 Обновляет RequirementsDone операцией += с 1
43 Записывает в RequirementsCount значение FMath::Max(RequirementsCount, RequirementsDone + 1)
46 Возвращает false
```

<a id="sym-314521"></a>

## FPipProgressParser::NotifyCompleted

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 49 · function

```
void FPipProgressParser::NotifyCompleted(bool bSuccess)
```

Передаёт управление CmdNotifier->Completed с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает CmdNotifier->Completed(bSuccess)
```

<a id="sym-314522"></a>

## FPipProgressParser::CheckUpdateMatch

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 55 · function

```
bool FPipProgressParser::CheckUpdateMatch(const FString & Line)
```

AST · строки 55–66

```
57 Перебор — for (const FString& ChkMatch : MatchStatusStrs)
59   Если (Line.StartsWith(ChkMatch))
61     Возвращает true
65 Возвращает false
```

<a id="sym-314523"></a>

## FPipProgressParser::ReplaceUpdateStrs

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 68 · function

```
FString FPipProgressParser::ReplaceUpdateStrs(const FString & Line)
```

AST · строки 68–77

```
70 Объявляет — FString RepLine = Line;
71 Перебор — for (const TPair<FString, FString>& ReplaceMap : LogReplaceStrs)
73   Записывает в RepLine значение RepLine.Replace(*ReplaceMap.Key, *ReplaceMap.Value, ESearchCase::CaseSensitive)
76 Возвращает RepLine
```

<a id="sym-314524"></a>

## FLoggedSubprocess::FLoggedSubprocess

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 83 · function

```
FLoggedSubprocess::FLoggedSubprocess(const FString & URI,const FString & Params,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser)
```

AST · строки 83–95

```
84 Инициализирует — : Context(Context), CmdParser(CmdParser)
86 Записывает в bLogOutput значение (Context != nullptr)
89 Записывает в StdOutPipeRead значение nullptr
90 Записывает в StdOutPipeWrite значение nullptr
91 Вызывает verify(FPlatformProcess::CreatePipe(StdOutPipeRead, StdOutPipeWrite))
93 Записывает в ProcExitCode значение -1
94 Записывает в ProcessHandle значение FPlatformProcess::CreateProc(*URI, *Params, false, true, true, nullptr, 0, nullptr, StdOutPipeWrite, nullptr)
```

<a id="sym-314525"></a>

## FLoggedSubprocess::~FLoggedSubprocess

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 97 · function

```
FLoggedSubprocess::~FLoggedSubprocess()
```

Передаёт управление FPlatformProcess::ClosePipe с аргументами StdOutPipeRead, StdOutPipeWrite. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает FPlatformProcess::ClosePipe(StdOutPipeRead, StdOutPipeWrite)
```

<a id="sym-314526"></a>

## FLoggedSubprocess::IsValid

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 102 · function

```
bool FLoggedSubprocess::IsValid() const
```

Возвращает результат ProcessHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает ProcessHandle.IsValid()
```

<a id="sym-314527"></a>

## FLoggedSubprocess::GetExitCode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 107 · function

```
int32 FLoggedSubprocess::GetExitCode() const
```

AST · строки 107–110

```
109 Возвращает ProcExitCode
```

<a id="sym-314528"></a>

## FLoggedSubprocess::TickSubprocess

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 112 · function

```
bool FLoggedSubprocess::TickSubprocess()
```

AST · строки 112–118

```
114 Объявляет — bool bProcessFinished = FPlatformProcess::GetProcReturnCode(ProcessHandle, &ProcExitCode);
115 Вызывает ParseOutput(FPlatformProcess::ReadPipe(StdOutPipeRead))
117 Возвращает !bProcessFinished
```

<a id="sym-314529"></a>

## FLoggedSubprocess::KillSubprocess

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 120 · function

```
void FLoggedSubprocess::KillSubprocess()
```

AST · строки 120–129

```
122 Вызывает FPlatformProcess::TerminateProc(ProcessHandle, true)
125 Вызывает ParseOutput(FPlatformProcess::ReadPipe(StdOutPipeRead))
128 Записывает в ProcExitCode значение -1
```

<a id="sym-314530"></a>

## FLoggedSubprocess::ParseOutput

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 132 · function

```
void FLoggedSubprocess::ParseOutput(const FString & NewOutput)
```

AST · строки 132–151

```
134 Обновляет BufferedText операцией += с NewOutput
136 Объявляет — int32 EndOfLineIdx;
137 Цикл с условием — while (BufferedText.FindChar(TEXT('\n'), EndOfLineIdx))
139   Объявляет — FString Line = BufferedText.Left(EndOfLineIdx);
140   Вызывает Line.RemoveFromEnd(TEXT("\r"), ESearchCase::CaseSensitive)
143   Объявляет — bool bOnlyStatusUpdate = CmdParser.IsValid() && CmdParser->UpdateStatus(Line);
144   Если ( bLogOutput && !bOnlyStatusUpdate)
146     Вызывает Context->Log(LogPython.GetCategoryName(), ELogVerbosity::Log, Line)
149   Вызывает BufferedText.MidInline(EndOfLineIdx + 1, MAX_int32, EAllowShrinking::No)
```

<a id="sym-314531"></a>

## FLoggedSubprocessSync::Run

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 166 · function

```
bool FLoggedSubprocessSync::Run(int32 & OutExitCode,const FString & URI,const FString & Params,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser)
```

AST · строки 166–181

```
168 Объявляет — FLoggedSubprocess Subproc(URI, Params, Context, CmdParser);
169 Если (!Subproc.IsValid())
171   Возвращает false
174 Цикл с условием — while (Subproc.TickSubprocess())
176   Вызывает FPlatformProcess::Sleep(0.01f)
179 Записывает в OutExitCode значение Subproc.GetExitCode()
180 Возвращает true
```

<a id="sym-314532"></a>

## FLoggedSubprocessThread::FLoggedSubprocessThread

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 184 · function

```
FLoggedSubprocessThread::FLoggedSubprocessThread(const FString & URI,const FString & Params,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser)
```

AST · строки 184–192

```
185 Инициализирует — : Process(URI, Params, true, true) , Context(Context) , CmdParser(CmdParser) , bLogOutput(Context != nullptr)
190 Вызывает Process.OnOutput().BindRaw(this, &FLoggedSubprocessThread::ParseOutput)
191 Вызывает Process.OnCompleted().BindRaw(this, &FLoggedSubprocessThread::HandleCompleted)
```

<a id="sym-314533"></a>

## FLoggedSubprocessThread::ParseOutput

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 194 · function

```
void FLoggedSubprocessThread::ParseOutput(FString StdoutLine) const
```

AST · строки 194–201

```
196 Объявляет — bool bOnlyStatusUpdate = CmdParser.IsValid() && CmdParser->UpdateStatus(StdoutLine);
197 Если ( bLogOutput && !bOnlyStatusUpdate)
199   Вызывает Context->Log(LogPython.GetCategoryName(), ELogVerbosity::Log, StdoutLine)
```

<a id="sym-314534"></a>

## FLoggedSubprocessThread::HandleCompleted

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.cpp, строка 203 · function

```
void FLoggedSubprocessThread::HandleCompleted(int32 ReturnCode) const
```

AST · строки 203–211

```
205 Если (CmdParser.IsValid())
207   Вызывает CmdParser->NotifyCompleted(ReturnCode==0)
210 Вызывает OnProcCompleted.ExecuteIfBound(ReturnCode)
```

<a id="sym-314535"></a>

## ICmdProgressParser::~ICmdProgressParser

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 18 · prototype

```
ICmdProgressParser::~ICmdProgressParser()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-314536"></a>

## ICmdProgressParser::GetTotalWork

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 20 · prototype

```
float ICmdProgressParser::GetTotalWork()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-314537"></a>

## ICmdProgressParser::GetWorkDone

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 21 · prototype

```
float ICmdProgressParser::GetWorkDone()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-314538"></a>

## ICmdProgressParser::UpdateStatus

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 23 · prototype

```
bool ICmdProgressParser::UpdateStatus(const FString & ChkLine)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-314539"></a>

## ICmdProgressParser::NotifyCompleted

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 24 · prototype

```
void ICmdProgressParser::NotifyCompleted(bool bSuccess)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-314540"></a>

## FPipProgressParser::FPipProgressParser

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 31 · prototype

```
FPipProgressParser::FPipProgressParser(int GuessRequirementsCount,TSharedRef<ICmdProgressNotifier> InCmdNotifier)
```

[Разбор связанной реализации](symbols-0315.md#sym-314517)

<a id="sym-314541"></a>

## FPipProgressParser::GetTotalWork

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 33 · prototype

```
float FPipProgressParser::GetTotalWork()
```

[Разбор связанной реализации](symbols-0315.md#sym-314518)

Комментарий исходника

```
ICmdProgressParser methods
```

<a id="sym-314542"></a>

## FPipProgressParser::GetWorkDone

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 34 · prototype

```
float FPipProgressParser::GetWorkDone()
```

[Разбор связанной реализации](symbols-0315.md#sym-314519)

<a id="sym-314543"></a>

## FPipProgressParser::UpdateStatus

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 35 · prototype

```
bool FPipProgressParser::UpdateStatus(const FString & ChkLine)
```

[Разбор связанной реализации](symbols-0315.md#sym-314520)

<a id="sym-314544"></a>

## FPipProgressParser::NotifyCompleted

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 36 · prototype

```
void FPipProgressParser::NotifyCompleted(bool bSuccess)
```

[Разбор связанной реализации](symbols-0315.md#sym-314521)

<a id="sym-314545"></a>

## FPipProgressParser::CheckUpdateMatch

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 39 · prototype

```
bool FPipProgressParser::CheckUpdateMatch(const FString & Line)
```

[Разбор связанной реализации](symbols-0315.md#sym-314522)

<a id="sym-314546"></a>

## FPipProgressParser::ReplaceUpdateStrs

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 40 · prototype

```
FString FPipProgressParser::ReplaceUpdateStrs(const FString & Line)
```

[Разбор связанной реализации](symbols-0315.md#sym-314523)

<a id="sym-314547"></a>

## FLoggedSubprocessSync::Run

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 53 · prototype

```
bool FLoggedSubprocessSync::Run(int32 & OutExitCode,const FString & URI,const FString & Params,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser)
```

[Разбор связанной реализации](symbols-0315.md#sym-314531)

<a id="sym-314548"></a>

## FLoggedSubprocessThread::FLoggedSubprocessThread

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 61 · prototype

```
FLoggedSubprocessThread::FLoggedSubprocessThread(const FString & URI,const FString & Params,FFeedbackContext * Context,TSharedPtr<ICmdProgressParser> CmdParser)
```

[Разбор связанной реализации](symbols-0315.md#sym-314532)

<a id="sym-314549"></a>

## FLoggedSubprocessThread::Launch

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 63 · function

```
bool FLoggedSubprocessThread::Launch()
```

Возвращает результат Process.Launch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает Process.Launch()
```

<a id="sym-314550"></a>

## FLoggedSubprocessThread::IsRunning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 64 · function

```
bool FLoggedSubprocessThread::IsRunning()
```

Возвращает результат Process.Update без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает Process.Update()
```

<a id="sym-314551"></a>

## FLoggedSubprocessThread::OnCompleted

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 66 · function

```
FOnSubprocessThreadCompleted & FLoggedSubprocessThread::OnCompleted()
```

Границы Ctags · строки 66–66

```
66 Возвращает OnProcCompleted
```

<a id="sym-314552"></a>

## FLoggedSubprocessThread::ParseOutput

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 69 · prototype

```
void FLoggedSubprocessThread::ParseOutput(FString StdoutLine) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314533)

<a id="sym-314553"></a>

## FLoggedSubprocessThread::HandleCompleted

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PipRunnable.h, строка 70 · prototype

```
void FLoggedSubprocessThread::HandleCompleted(int32 ReturnCode) const
```

[Разбор связанной реализации](symbols-0315.md#sym-314534)

<a id="sym-314554"></a>

## InitializePyConstant

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 9 · function

```
bool InitializePyConstant()
```

AST с фрагментами · строки 9–18

```
11 Если (!ensure(PyType_Ready(&PyConstantDescrType) == 0))
13   Вызывает PyUtil::LogPythonError()
14   Вызывает UE_LOGF(LogPython, Error, "PyType_Ready(&PyConstantDescrType) failed! Python will be disabled.")
15   Возвращает false
17 Возвращает true
```

<a id="sym-314555"></a>

## FPyConstantDef::AddConstantToType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 20 · function

```
bool FPyConstantDef::AddConstantToType(FPyConstantDef * InConstant,PyTypeObject * InType)
```

Возвращает результат AddConstantToDict с аргументами InConstant, InType->tp_dict. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает AddConstantToDict(InConstant, InType->tp_dict)
```

<a id="sym-314556"></a>

## FPyConstantDef::AddConstantsToType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 25 · function

```
bool FPyConstantDef::AddConstantsToType(FPyConstantDef * InConstants,PyTypeObject * InType)
```

Возвращает результат AddConstantsToDict с аргументами InConstants, InType->tp_dict. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает AddConstantsToDict(InConstants, InType->tp_dict)
```

<a id="sym-314557"></a>

## FPyConstantDef::AddConstantToModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 30 · function

```
bool FPyConstantDef::AddConstantToModule(FPyConstantDef * InConstant,PyObject * InModule)
```

AST · строки 30–39

```
32 Если (!PyModule_Check(InModule))
34   Возвращает false
37 Объявляет — PyObject* ModuleDict = PyModule_GetDict(InModule);
38 Возвращает AddConstantToDict(InConstant, ModuleDict)
```

<a id="sym-314558"></a>

## FPyConstantDef::AddConstantsToModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 41 · function

```
bool FPyConstantDef::AddConstantsToModule(FPyConstantDef * InConstants,PyObject * InModule)
```

AST · строки 41–50

```
43 Если (!PyModule_Check(InModule))
45   Возвращает false
48 Объявляет — PyObject* ModuleDict = PyModule_GetDict(InModule);
49 Возвращает AddConstantsToDict(InConstants, ModuleDict)
```

<a id="sym-314559"></a>

## FPyConstantDef::AddConstantToDict

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 52 · function

```
bool FPyConstantDef::AddConstantToDict(FPyConstantDef * InConstant,PyObject * InDict)
```

AST · строки 52–66

```
54 Объявляет — FPyObjectPtr PyConstantDescr = FPyObjectPtr::StealReference((PyObject*)FPyConstantDescrObject::New(InConstant));
55 Если (!PyConstantDescr)
57   Возвращает false
60 Если (PyDict_SetItemString(InDict, InConstant->ConstantName, PyConstantDescr) != 0)
62   Возвращает false
65 Возвращает true
```

<a id="sym-314560"></a>

## FPyConstantDef::AddConstantsToDict

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 68 · function

```
bool FPyConstantDef::AddConstantsToDict(FPyConstantDef * InConstants,PyObject * InDict)
```

AST · строки 68–84

```
70 Если (!PyDict_Check(InDict))
72   Возвращает false
75 Цикл — for (FPyConstantDef* ConstantDef = InConstants; ConstantDef->ConstantName; ++ConstantDef)
77   Если (!AddConstantToDict(ConstantDef, InDict))
79     Возвращает false
83 Возвращает true
```

<a id="sym-314561"></a>

## FPyConstantDescrObject::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 86 · function

```
FPyConstantDescrObject * FPyConstantDescrObject::New(const FPyConstantDef * InConstantDef)
```

AST · строки 86–95

```
88 Объявляет — FPyConstantDescrObject* Self = (FPyConstantDescrObject*)PyConstantDescrType.tp_alloc(&PyConstantDescrType, 0);
89 Если (Self)
91   Записывает в Self->ConstantName значение PyUnicode_FromString(InConstantDef->ConstantName)
92   Записывает в Self->ConstantDef значение InConstantDef
94 Возвращает Self
```

<a id="sym-314562"></a>

## FPyConstantDescrObject::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 97 · function

```
void FPyConstantDescrObject::Free(FPyConstantDescrObject * InSelf)
```

AST · строки 97–105

```
99 Вызывает Py_XDECREF(InSelf->ConstantName)
100 Записывает в InSelf->ConstantName значение nullptr
102 Записывает в InSelf->ConstantDef значение nullptr
104 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-314563"></a>

## InitializePyConstantDescrType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 107 · function

```
PyTypeObject InitializePyConstantDescrType()
```

AST с фрагментами · строки 107–175

```
109 Операция — struct FFuncs { static void Dealloc(FPyConstantDescrObject* InSelf) { FPyConstantDescrObject::Free(InSelf); } static PyObject* Str(FPyConstantDescrObject* InSelf) { return PyUnicode_FromString("<built-in constant value>"); } static PyObject* DescrGet(FPyConstantDescrObject* InSelf, PyObject* InObj, PyObject* InType) { return InSelf->ConstantDef->ConstantGetter((PyTypeObject*)InType, InSelf->ConstantDef->ConstantContext); } static int DescrSet(FPyConstantDescrObject* InSelf, PyObject* InObj, PyObject* InValue) { PyErr_SetString(PyExc_Exception, "Constant values are read-only"); return -1; } }
133 Операция — struct FGetSets { static PyObject* GetDoc(FPyConstantDescrObject* InSelf, void* InClosure) { if (InSelf->ConstantDef->ConstantDoc) { return PyUnicode_FromString(InSelf->ConstantDef->ConstantDoc); } Py_RETURN_NONE; } }
146 Объявляет — static PyMemberDef PyMembers[] = { { PyCStrCast("__name__"), T_OBJECT, STRUCT_OFFSET(FPyConstantDescrObject, ConstantName), READONLY, nullptr }, { nullptr, 0, 0, 0, nullptr } };
151 Объявляет — static PyGetSetDef PyGetSets[] = { { PyCStrCast("__doc__"), (getter)&FGetSets::GetDoc, nullptr, nullptr, nullptr }, { nullptr, nullptr, nullptr, nullptr, nullptr } };
156 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "constant_value", /* tp_name */ sizeof(FPyConstantDescrObject), /* tp_basicsize */ };
162 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
163 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
164 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Str
165 Записывает в PyType.tp_descr_get значение (descrgetfunc)&FFuncs::DescrGet
166 Записывает в PyType.tp_descr_set значение (descrsetfunc)&FFuncs::DescrSet
167 Записывает в PyType.tp_getattro значение (getattrofunc)&PyObject_GenericGetAttr
169 Записывает в PyType.tp_members значение PyMembers
170 Записывает в PyType.tp_getset значение PyGetSets
172 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
174 Возвращает PyType
```

<a id="sym-314564"></a>

## InitializePyConstantDescrType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 111 · function

```
void InitializePyConstantDescrType::FFuncs::Dealloc(FPyConstantDescrObject * InSelf)
```

Передаёт управление FPyConstantDescrObject::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает FPyConstantDescrObject::Free(InSelf)
```

<a id="sym-314565"></a>

## InitializePyConstantDescrType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 116 · function

```
PyObject * InitializePyConstantDescrType::FFuncs::Str(FPyConstantDescrObject * InSelf)
```

Возвращает результат PyUnicode_FromString с аргументами "<built-in constant value>". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает PyUnicode_FromString("<built-in constant value>")
```

<a id="sym-314566"></a>

## InitializePyConstantDescrType::FFuncs::DescrGet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 121 · function

```
PyObject * InitializePyConstantDescrType::FFuncs::DescrGet(FPyConstantDescrObject * InSelf,PyObject * InObj,PyObject * InType)
```

AST · строки 121–124

```
123 Возвращает InSelf->ConstantDef->ConstantGetter((PyTypeObject*)InType, InSelf->ConstantDef->ConstantContext)
```

<a id="sym-314567"></a>

## InitializePyConstantDescrType::FFuncs::DescrSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 126 · function

```
int InitializePyConstantDescrType::FFuncs::DescrSet(FPyConstantDescrObject * InSelf,PyObject * InObj,PyObject * InValue)
```

AST · строки 126–130

```
128 Вызывает PyErr_SetString(PyExc_Exception, "Constant values are read-only")
129 Возвращает -1
```

<a id="sym-314568"></a>

## InitializePyConstantDescrType::FGetSets::GetDoc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.cpp, строка 135 · function

```
PyObject * InitializePyConstantDescrType::FGetSets::GetDoc(FPyConstantDescrObject * InSelf,void * InClosure)
```

AST · строки 135–143

```
137 Если (InSelf->ConstantDef->ConstantDoc)
139   Возвращает PyUnicode_FromString(InSelf->ConstantDef->ConstantDoc)
142 Операция — Py_RETURN_NONE
```

<a id="sym-314569"></a>

## InitializePyConstant

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.h, строка 14 · prototype

```
bool InitializePyConstant()
```

[Разбор связанной реализации](symbols-0315.md#sym-314554)

Комментарий исходника

```
Initialize the PyConstant types
```

<a id="sym-314570"></a>

## FPyConstantDef::AddConstantToType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.h, строка 40 · prototype

```
bool FPyConstantDef::AddConstantToType(FPyConstantDef * InConstant,PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0315.md#sym-314555)

Комментарий исходника

```
Add a singular constant to the given type
```

<a id="sym-314571"></a>

## FPyConstantDef::AddConstantsToType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.h, строка 43 · prototype

```
bool FPyConstantDef::AddConstantsToType(FPyConstantDef * InConstants,PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0315.md#sym-314556)

Комментарий исходника

```
Add the given null-terminated table of constants to the given type
```

<a id="sym-314572"></a>

## FPyConstantDef::AddConstantToModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.h, строка 46 · prototype

```
bool FPyConstantDef::AddConstantToModule(FPyConstantDef * InConstant,PyObject * InModule)
```

[Разбор связанной реализации](symbols-0315.md#sym-314557)

Комментарий исходника

```
Add a singular constant to the given module
```

<a id="sym-314573"></a>

## FPyConstantDef::AddConstantsToModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.h, строка 49 · prototype

```
bool FPyConstantDef::AddConstantsToModule(FPyConstantDef * InConstants,PyObject * InModule)
```

[Разбор связанной реализации](symbols-0315.md#sym-314558)

Комментарий исходника

```
Add the given null-terminated table of constants to the given module
```

<a id="sym-314574"></a>

## FPyConstantDef::AddConstantToDict

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.h, строка 52 · prototype

```
bool FPyConstantDef::AddConstantToDict(FPyConstantDef * InConstant,PyObject * InDict)
```

[Разбор связанной реализации](symbols-0315.md#sym-314559)

Комментарий исходника

```
Add a singular constant to the given dict
```

<a id="sym-314575"></a>

## FPyConstantDef::AddConstantsToDict

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.h, строка 55 · prototype

```
bool FPyConstantDef::AddConstantsToDict(FPyConstantDef * InConstants,PyObject * InDict)
```

[Разбор связанной реализации](symbols-0315.md#sym-314560)

Комментарий исходника

```
Add the given null-terminated table of constants to the given dict
```

<a id="sym-314576"></a>

## FPyConstantDescrObject::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.h, строка 73 · prototype

```
FPyConstantDescrObject * FPyConstantDescrObject::New(const FPyConstantDef * InConstantDef)
```

[Разбор связанной реализации](symbols-0315.md#sym-314561)

Комментарий исходника

```
New an instance
```

<a id="sym-314577"></a>

## FPyConstantDescrObject::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConstant.h, строка 76 · prototype

```
void FPyConstantDescrObject::Free(FPyConstantDescrObject * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314562)

Комментарий исходника

```
Free this instance
```

<a id="sym-314578"></a>

## PyConversion::Internal::NativizeStructInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 53 · function

```
FPyConversionResult PyConversion::Internal::NativizeStructInstance(PyObject * PyObj,UScriptStruct * StructType,void * StructInstance,const ESetErrorState SetErrorState)
```

AST · строки 53–65

```
55 Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
57 Объявляет — PyTypeObject* PyStructType = FPyWrapperTypeRegistry::Get().GetWrappedStructType(StructType);
58 Объявляет — FPyWrapperStructPtr PyStruct = FPyWrapperStructPtr::StealReference(FPyWrapperStruct::CastPyObject(PyObj, PyStructType, &Result));
59 Если (PyStruct && ensureAlways(PyStruct->ScriptStruct->IsChildOf(StructType)))
61   Вызывает StructType->CopyScriptStruct(StructInstance, PyStruct->StructInstance)
64 Вызывает PYCONVERSION_RETURN(Result, TEXT("NativizeStructInstance"), *FString::Printf(TEXT("Cannot nativize '%s' as '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(PyStructType)))
```

<a id="sym-314579"></a>

## PyConversion::Internal::PythonizeStructInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 67 · function

```
FPyConversionResult PyConversion::Internal::PythonizeStructInstance(UScriptStruct * StructType,const void * StructInstance,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 67–71

```
69 Записывает в OutPyObj значение (PyObject*)FPyWrapperStructFactory::Get().CreateInstance(StructType, (void*)StructInstance, FPyWrapperOwnerContext(), EPyConversionMethod::Copy)
70 Возвращает FPyConversionResult::Success()
```

<a id="sym-314580"></a>

## PyConversion::Internal::NativizeSigned

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 74 · function

```
FPyConversionResult PyConversion::Internal::NativizeSigned(PyObject * PyObj,T & OutVal,const ESetErrorState SetErrorState,const TCHAR * InErrorType)
```

AST · строки 74–93

```
77 Если (!PyBool_Check(PyObj))
79   Если (PyLong_Check(PyObj))
81     Записывает в OutVal значение PyLong_AsLongLong(PyObj)
82     Возвращает FPyConversionResult::Success()
85   Если (PyFloat_Check(PyObj))
87     Записывает в OutVal значение PyFloat_AsDouble(PyObj)
88     Возвращает FPyConversionResult::SuccessWithCoercion()
92 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("Nativize"), *FString::Printf(TEXT("Cannot nativize '%s' as '%s'"), *PyUtil::GetFriendlyTypename(PyObj), InErrorType))
```

<a id="sym-314581"></a>

## PyConversion::Internal::NativizeUnsigned

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 96 · function

```
FPyConversionResult PyConversion::Internal::NativizeUnsigned(PyObject * PyObj,T & OutVal,const ESetErrorState SetErrorState,const TCHAR * InErrorType)
```

AST · строки 96–115

```
99 Если (!PyBool_Check(PyObj))
101   Если (PyLong_Check(PyObj))
103     Записывает в OutVal значение PyLong_AsUnsignedLongLong(PyObj)
104     Возвращает FPyConversionResult::Success()
107   Если (PyFloat_Check(PyObj))
109     Записывает в OutVal значение PyFloat_AsDouble(PyObj)
110     Возвращает FPyConversionResult::SuccessWithCoercion()
114 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("Nativize"), *FString::Printf(TEXT("Cannot nativize '%s' as '%s'"), *PyUtil::GetFriendlyTypename(PyObj), InErrorType))
```

<a id="sym-314582"></a>

## PyConversion::Internal::NativizeReal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 118 · function

```
FPyConversionResult PyConversion::Internal::NativizeReal(PyObject * PyObj,T & OutVal,const ESetErrorState SetErrorState,const TCHAR * InErrorType)
```

AST · строки 118–137

```
121 Если (!PyBool_Check(PyObj))
123   Если (PyLong_Check(PyObj))
125     Записывает в OutVal значение PyLong_AsDouble(PyObj)
126     Возвращает FPyConversionResult::SuccessWithCoercion()
129   Если (PyFloat_Check(PyObj))
131     Записывает в OutVal значение PyFloat_AsDouble(PyObj)
132     Возвращает FPyConversionResult::Success()
136 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("Nativize"), *FString::Printf(TEXT("Cannot nativize '%s' as '%s'"), *PyUtil::GetFriendlyTypename(PyObj), InErrorType))
```

<a id="sym-314583"></a>

## PyConversion::Internal::PythonizeSigned

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 140 · function

```
FPyConversionResult PyConversion::Internal::PythonizeSigned(const T Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState,const TCHAR * InErrorType)
```

AST · строки 140–144

```
142 Записывает в OutPyObj значение PyLong_FromLongLong(Val)
143 Возвращает FPyConversionResult::Success()
```

<a id="sym-314584"></a>

## PyConversion::Internal::PythonizeUnsigned

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 147 · function

```
FPyConversionResult PyConversion::Internal::PythonizeUnsigned(const T Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState,const TCHAR * InErrorType)
```

AST · строки 147–151

```
149 Записывает в OutPyObj значение PyLong_FromUnsignedLongLong(Val)
150 Возвращает FPyConversionResult::Success()
```

<a id="sym-314585"></a>

## PyConversion::Internal::PythonizeReal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 154 · function

```
FPyConversionResult PyConversion::Internal::PythonizeReal(const T Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState,const TCHAR * InErrorType)
```

AST · строки 154–158

```
156 Записывает в OutPyObj значение PyFloat_FromDouble(Val)
157 Возвращает FPyConversionResult::Success()
```

<a id="sym-314586"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 162 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,bool & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 162–189

```
164 Если (PyObj == Py_True)
166   Записывает в OutVal значение true
167   Возвращает FPyConversionResult::Success()
170 Если (PyObj == Py_False)
172   Записывает в OutVal значение false
173   Возвращает FPyConversionResult::Success()
176 Если (PyObj == Py_None)
178   Записывает в OutVal значение false
179   Возвращает FPyConversionResult::Success()
182 Если (PyLong_Check(PyObj))
184   Записывает в OutVal значение PyLong_AsLongLong(PyObj) != 0
185   Возвращает FPyConversionResult::SuccessWithCoercion()
188 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("Nativize"), *FString::Printf(TEXT("Cannot nativize '%s' as 'bool'"), *PyUtil::GetFriendlyTypename(PyObj)))
```

<a id="sym-314587"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 191 · function

```
FPyConversionResult PyConversion::Pythonize(const bool Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 191–205

```
193 Если (Val)
195   Вызывает Py_INCREF(Py_True)
196   Записывает в OutPyObj значение Py_True
198 Иначе
200   Вызывает Py_INCREF(Py_False)
201   Записывает в OutPyObj значение Py_False
204 Возвращает FPyConversionResult::Success()
```

<a id="sym-314588"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 207 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,int8 & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 207–210

```
209 Возвращает Internal::NativizeSigned(PyObj, OutVal, SetErrorState, TEXT("int8"))
```

<a id="sym-314589"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 212 · function

```
FPyConversionResult PyConversion::Pythonize(const int8 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 212–215

```
214 Возвращает Internal::PythonizeSigned(Val, OutPyObj, SetErrorState, TEXT("int8"))
```

<a id="sym-314590"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 217 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,uint8 & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 217–220

```
219 Возвращает Internal::NativizeUnsigned(PyObj, OutVal, SetErrorState, TEXT("uint8"))
```

<a id="sym-314591"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 222 · function

```
FPyConversionResult PyConversion::Pythonize(const uint8 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 222–225

```
224 Возвращает Internal::PythonizeUnsigned(Val, OutPyObj, SetErrorState, TEXT("uint8"))
```

<a id="sym-314592"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 227 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,int16 & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 227–230

```
229 Возвращает Internal::NativizeSigned(PyObj, OutVal, SetErrorState, TEXT("int16"))
```

<a id="sym-314593"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 232 · function

```
FPyConversionResult PyConversion::Pythonize(const int16 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 232–235

```
234 Возвращает Internal::PythonizeSigned(Val, OutPyObj, SetErrorState, TEXT("int16"))
```

<a id="sym-314594"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 237 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,uint16 & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 237–240

```
239 Возвращает Internal::NativizeUnsigned(PyObj, OutVal, SetErrorState, TEXT("uint16"))
```

<a id="sym-314595"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 242 · function

```
FPyConversionResult PyConversion::Pythonize(const uint16 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 242–245

```
244 Возвращает Internal::PythonizeUnsigned(Val, OutPyObj, SetErrorState, TEXT("uint16"))
```

<a id="sym-314596"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 247 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,int32 & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 247–250

```
249 Возвращает Internal::NativizeSigned(PyObj, OutVal, SetErrorState, TEXT("int32"))
```

<a id="sym-314597"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 252 · function

```
FPyConversionResult PyConversion::Pythonize(const int32 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 252–255

```
254 Возвращает Internal::PythonizeSigned(Val, OutPyObj, SetErrorState, TEXT("int32"))
```

<a id="sym-314598"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 257 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,uint32 & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 257–260

```
259 Возвращает Internal::NativizeUnsigned(PyObj, OutVal, SetErrorState, TEXT("uint32"))
```

<a id="sym-314599"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 262 · function

```
FPyConversionResult PyConversion::Pythonize(const uint32 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 262–265

```
264 Возвращает Internal::PythonizeUnsigned(Val, OutPyObj, SetErrorState, TEXT("uint32"))
```

<a id="sym-314600"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 267 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,int64 & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 267–270

```
269 Возвращает Internal::NativizeSigned(PyObj, OutVal, SetErrorState, TEXT("int64"))
```

<a id="sym-314601"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 272 · function

```
FPyConversionResult PyConversion::Pythonize(const int64 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 272–275

```
274 Возвращает Internal::PythonizeSigned(Val, OutPyObj, SetErrorState, TEXT("int64"))
```

<a id="sym-314602"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 277 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,uint64 & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 277–280

```
279 Возвращает Internal::NativizeUnsigned(PyObj, OutVal, SetErrorState, TEXT("uint64"))
```

<a id="sym-314603"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 282 · function

```
FPyConversionResult PyConversion::Pythonize(const uint64 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 282–285

```
284 Возвращает Internal::PythonizeUnsigned(Val, OutPyObj, SetErrorState, TEXT("uint64"))
```

<a id="sym-314604"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 287 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,float & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 287–290

```
289 Возвращает Internal::NativizeReal(PyObj, OutVal, SetErrorState, TEXT("float"))
```

<a id="sym-314605"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 292 · function

```
FPyConversionResult PyConversion::Pythonize(const float Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 292–295

```
294 Возвращает Internal::PythonizeReal(Val, OutPyObj, SetErrorState, TEXT("float"))
```

<a id="sym-314606"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 297 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,double & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 297–300

```
299 Возвращает Internal::NativizeReal(PyObj, OutVal, SetErrorState, TEXT("double"))
```

<a id="sym-314607"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 302 · function

```
FPyConversionResult PyConversion::Pythonize(const double Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 302–305

```
304 Возвращает Internal::PythonizeReal(Val, OutPyObj, SetErrorState, TEXT("double"))
```

<a id="sym-314608"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 307 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,FString & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 307–326

```
309 Если (PyUnicode_Check(PyObj))
311   Если (const char* PyUtf8Buffer = PyUnicode_AsUTF8(PyObj))
313     Записывает в OutVal значение UTF8_TO_TCHAR(PyUtf8Buffer)
314     Возвращает FPyConversionResult::Success()
318 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperNameType) == 1)
320   Объявляет — FPyWrapperName* PyWrappedName = (FPyWrapperName*)PyObj;
321   Записывает в OutVal значение PyWrappedName->Value.ToString()
322   Возвращает FPyConversionResult::SuccessWithCoercion()
325 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("Nativize"), *FString::Printf(TEXT("Cannot nativize '%s' as 'String'"), *PyUtil::GetFriendlyTypename(PyObj)))
```

<a id="sym-314609"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 328 · function

```
FPyConversionResult PyConversion::Pythonize(const FString & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 328–332

```
330 Записывает в OutPyObj значение PyUnicode_FromString(TCHAR_TO_UTF8(*Val))
331 Возвращает FPyConversionResult::Success()
```

<a id="sym-314610"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 334 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,FName & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 334–356

```
336 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperNameType) == 1)
338   Объявляет — FPyWrapperName* PyWrappedName = (FPyWrapperName*)PyObj;
339   Записывает в OutVal значение PyWrappedName->Value
340   Возвращает FPyConversionResult::Success()
343 Объявляет — FString NameStr;
344 Если (Nativize(PyObj, NameStr, ESetErrorState::No))
346   Если (NameStr.Len() >= NAME_SIZE)
348     Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("Nativize"), *FString::Printf(TEXT("Cannot nativize '%s' as 'Name' (lenth: %d, max length: %d)"), *PyUtil::GetFriendlyTypename(PyObj), NameStr.Len(), NAME_SIZE - 1))
351   Записывает в OutVal значение *NameStr
352   Возвращает FPyConversionResult::SuccessWithCoercion()
355 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("Nativize"), *FString::Printf(TEXT("Cannot nativize '%s' as 'Name'"), *PyUtil::GetFriendlyTypename(PyObj)))
```

<a id="sym-314611"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 358 · function

```
FPyConversionResult PyConversion::Pythonize(const FName & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 358–362

```
360 Записывает в OutPyObj значение (PyObject*)FPyWrapperNameFactory::Get().CreateInstance(Val)
361 Возвращает FPyConversionResult::Success()
```

<a id="sym-314612"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 364 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,FText & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 364–381

```
366 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperTextType) == 1)
368   Объявляет — FPyWrapperText* PyWrappedText = (FPyWrapperText*)PyObj;
369   Записывает в OutVal значение PyWrappedText->Value
370   Возвращает FPyConversionResult::Success()
373 Объявляет — FString TextStr;
374 Если (Nativize(PyObj, TextStr, ESetErrorState::No))
376   Записывает в OutVal значение FText::AsCultureInvariant(TextStr)
377   Возвращает FPyConversionResult::SuccessWithCoercion()
380 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("Nativize"), *FString::Printf(TEXT("Cannot nativize '%s' as 'Text'"), *PyUtil::GetFriendlyTypename(PyObj)))
```

<a id="sym-314613"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 383 · function

```
FPyConversionResult PyConversion::Pythonize(const FText & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 383–387

```
385 Записывает в OutPyObj значение (PyObject*)FPyWrapperTextFactory::Get().CreateInstance(Val)
386 Возвращает FPyConversionResult::Success()
```

<a id="sym-314614"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 389 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,FFieldPath & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 389–399

```
391 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperFieldPathType) == 1)
393   Объявляет — FPyWrapperFieldPath* PyWrappedFieldPath = (FPyWrapperFieldPath*)PyObj;
394   Записывает в OutVal значение PyWrappedFieldPath->Value
395   Возвращает FPyConversionResult::Success()
398 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("Nativize"), *FString::Printf(TEXT("Cannot nativize '%s' as 'FieldPath'"), *PyUtil::GetFriendlyTypename(PyObj)))
```

<a id="sym-314615"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 401 · function

```
FPyConversionResult PyConversion::Pythonize(const FFieldPath & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 401–405

```
403 Записывает в OutPyObj значение (PyObject*)FPyWrapperFieldPathFactory::Get().CreateInstance(Val)
404 Возвращает FPyConversionResult::Success()
```

<a id="sym-314616"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 408 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,void * & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 408–444

```
411 Ветка препроцессора — #if !(PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 2)
412   Если (PyCObject_Check(PyObj))
414     Записывает в OutVal значение PyCObject_AsVoidPtr(PyObj)
415     Возвращает FPyConversionResult::Success()
420 Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 1
421   Если (PyCapsule_CheckExact(PyObj))
423     Записывает в OutVal значение PyCapsule_GetPointer(PyObj, PyCapsule_GetName(PyObj))
424     Возвращает FPyConversionResult::Success()
428 Если (PyObj == Py_None)
430   Записывает в OutVal значение nullptr
431   Возвращает FPyConversionResult::Success()
435 Объявляет — uint64 PtrValue = 0;
436 Если (PyConversion::Nativize(PyObj, PtrValue, ESetErrorState::No))
438   Записывает в OutVal значение (void*)PtrValue
439   Возвращает FPyConversionResult::SuccessWithCoercion()
443 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("Nativize"), *FString::Printf(TEXT("Cannot nativize '%s' as 'void*'"), *PyUtil::GetFriendlyTypename(PyObj)))
```

<a id="sym-314617"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 446 · function

```
FPyConversionResult PyConversion::Pythonize(void * Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 446–464

```
448 Если (Val)
451   Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 1
452     Записывает в OutPyObj значение PyCapsule_New(Val, nullptr, nullptr)
453     Ветка препроцессора — #else // PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 1
454       Записывает в OutPyObj значение PyCObject_FromVoidPtr(Val, nullptr)
457 Иначе
459   Вызывает Py_INCREF(Py_None)
460   Записывает в OutPyObj значение Py_None
463 Возвращает FPyConversionResult::Success()
```

<a id="sym-314618"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 466 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,UObject * & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 466–469

```
468 Возвращает NativizeObject(PyObj, OutVal, UObject::StaticClass(), SetErrorState)
```

<a id="sym-314619"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 471 · function

```
FPyConversionResult PyConversion::Pythonize(UObject * Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

Возвращает результат PythonizeObject с аргументами Val, OutPyObj, SetErrorState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает PythonizeObject(Val, OutPyObj, SetErrorState)
```

<a id="sym-314620"></a>

## PyConversion::NativizeObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 476 · function

```
FPyConversionResult PyConversion::NativizeObject(PyObject * PyObj,UObject * & OutVal,UClass * ExpectedType,const ESetErrorState SetErrorState)
```

AST · строки 476–507

```
478 Объявляет — auto IsObjectExpectedType = [ExpectedType](const UObject* ObjectInstance) -> bool { if (!ExpectedType) { return true; } return ExpectedType->HasAnyClassFlags(CLASS_Interface) ? ObjectInstance->GetClass()->ImplementsInterface(ExpectedType) : ObjectInstance->IsA(ExpectedType); };
490 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperObjectType) == 1)
492   Объявляет — FPyWrapperObject* PyWrappedObj = (FPyWrapperObject*)PyObj;
493   Если (FPyWrapperObject::ValidateInternalState(PyWrappedObj) && IsObjectExpectedType(PyWrappedObj->ObjectInstance))
495     Записывает в OutVal значение PyWrappedObj->ObjectInstance
496     Возвращает FPyConversionResult::Success()
500 Если (PyObj == Py_None)
502   Записывает в OutVal значение nullptr
503   Возвращает FPyConversionResult::Success()
506 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("NativizeObject"), *FString::Printf(TEXT("Cannot nativize '%s' as 'Object' (allowed Class type: '%s')"), *PyUtil::GetFriendlyTypename(PyObj), ExpectedType ? *ExpectedType->GetName() : TEXT("<any>")))
```

<a id="sym-314621"></a>

## PyConversion::NativizeObject::__anon6e7235e70102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 479 · function

```
bool PyConversion::NativizeObject::__anon6e7235e70102(const UObject* ObjectInstance)
```

Лямбда AST · строки 479–488

```
478 Захват лямбды — [ExpectedType]
480 Если (!ExpectedType)
482   Возвращает true
485 Возвращает ExpectedType->HasAnyClassFlags(CLASS_Interface) ? ObjectInstance->GetClass()->ImplementsInterface(ExpectedType) : ObjectInstance->IsA(ExpectedType)
```

<a id="sym-314622"></a>

## PyConversion::PythonizeObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 509 · function

```
FPyConversionResult PyConversion::PythonizeObject(UObject * Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 509–522

```
511 Если (Val)
513   Записывает в OutPyObj значение (PyObject*)FPyWrapperObjectFactory::Get().CreateInstance(Val)
515 Иначе
517   Вызывает Py_INCREF(Py_None)
518   Записывает в OutPyObj значение Py_None
521 Возвращает FPyConversionResult::Success()
```

<a id="sym-314623"></a>

## PyConversion::PythonizeObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 524 · function

```
PyObject * PyConversion::PythonizeObject(UObject * Val,const ESetErrorState SetErrorState)
```

AST · строки 524–529

```
526 Объявляет — PyObject* Obj = nullptr;
527 Вызывает PythonizeObject(Val, Obj, SetErrorState)
528 Возвращает Obj
```

<a id="sym-314624"></a>

## PyConversion::NativizeClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 531 · function

```
FPyConversionResult PyConversion::NativizeClass(PyObject * PyObj,UClass * & OutVal,UClass * ExpectedType,const ESetErrorState SetErrorState)
```

AST · строки 531–550

```
533 Объявляет — UClass* Class = nullptr;
535 Если (PyType_Check(PyObj) && PyType_IsSubtype((PyTypeObject*)PyObj, &PyWrapperObjectType))
537   Записывает в Class значение FPyWrapperObjectMetaData::GetClass((PyTypeObject*)PyObj)
540 Если (Class || NativizeObject(PyObj, (UObject*&)Class, UClass::StaticClass(), SetErrorState))
542   Если (!Class || !ExpectedType || Class->IsChildOf(ExpectedType))
544     Записывает в OutVal значение Class
545     Возвращает FPyConversionResult::Success()
549 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("NativizeClass"), *FString::Printf(TEXT("Cannot nativize '%s' as 'Class' (allowed Class type: '%s')"), *PyUtil::GetFriendlyTypename(PyObj), ExpectedType ? *ExpectedType->GetName() : TEXT("<any>")))
```

<a id="sym-314625"></a>

## PyConversion::PythonizeClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 552 · function

```
FPyConversionResult PyConversion::PythonizeClass(UClass * Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

Возвращает результат PythonizeObject с аргументами Val, OutPyObj, SetErrorState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает PythonizeObject(Val, OutPyObj, SetErrorState)
```

<a id="sym-314626"></a>

## PyConversion::PythonizeClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 557 · function

```
PyObject * PyConversion::PythonizeClass(UClass * Val,const ESetErrorState SetErrorState)
```

AST · строки 557–562

```
559 Объявляет — PyObject* Obj = nullptr;
560 Вызывает PythonizeClass(Val, Obj, SetErrorState)
561 Возвращает Obj
```

<a id="sym-314627"></a>

## PyConversion::NativizeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 564 · function

```
FPyConversionResult PyConversion::NativizeStruct(PyObject * PyObj,UScriptStruct * & OutVal,UScriptStruct * ExpectedType,const ESetErrorState SetErrorState)
```

AST · строки 564–583

```
566 Объявляет — UScriptStruct* Struct = nullptr;
568 Если (PyType_Check(PyObj) && PyType_IsSubtype((PyTypeObject*)PyObj, &PyWrapperStructType))
570   Записывает в Struct значение FPyWrapperStructMetaData::GetStruct((PyTypeObject*)PyObj)
573 Если (Struct || NativizeObject(PyObj, (UObject*&)Struct, UScriptStruct::StaticClass(), SetErrorState))
575   Если (!Struct || !ExpectedType || Struct->IsChildOf(ExpectedType))
577     Записывает в OutVal значение Struct
578     Возвращает FPyConversionResult::Success()
582 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("NativizeStruct"), *FString::Printf(TEXT("Cannot nativize '%s' as 'Struct' (allowed Struct type: '%s')"), *PyUtil::GetFriendlyTypename(PyObj), ExpectedType ? *ExpectedType->GetName() : TEXT("<any>")))
```

<a id="sym-314628"></a>

## PyConversion::PythonizeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 585 · function

```
FPyConversionResult PyConversion::PythonizeStruct(UScriptStruct * Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

Возвращает результат PythonizeObject с аргументами Val, OutPyObj, SetErrorState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает PythonizeObject(Val, OutPyObj, SetErrorState)
```

<a id="sym-314629"></a>

## PyConversion::PythonizeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 590 · function

```
PyObject * PyConversion::PythonizeStruct(UScriptStruct * Val,const ESetErrorState SetErrorState)
```

AST · строки 590–595

```
592 Объявляет — PyObject* Obj = nullptr;
593 Вызывает PythonizeStruct(Val, Obj, SetErrorState)
594 Возвращает Obj
```

<a id="sym-314630"></a>

## PyConversion::EnsureWrappedBlueprintEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 597 · function

```
void PyConversion::EnsureWrappedBlueprintEnumType(const UEnum * EnumType)
```

AST · строки 597–611

```
599 Если (PyGenUtil::IsBlueprintGeneratedEnum(EnumType))
601   Объявляет — FPyWrapperTypeRegistry& PyWrapperTypeRegistry = FPyWrapperTypeRegistry::Get();
603   Объявляет — FPyWrapperTypeRegistry::FGeneratedWrappedTypeReferences GeneratedWrappedTypeReferences;
604   Объявляет — TSet<FName> DirtyModules;
606   Вызывает PyWrapperTypeRegistry.GenerateWrappedTypeForObject(EnumType, GeneratedWrappedTypeReferences, DirtyModules, EPyTypeGenerationFlags::IncludeBlueprintGeneratedTypes)
608   Вызывает PyWrapperTypeRegistry.GenerateWrappedTypesForReferences(GeneratedWrappedTypeReferences, DirtyModules)
609   Вызывает PyWrapperTypeRegistry.NotifyModulesDirtied(DirtyModules)
```

<a id="sym-314631"></a>

## PyConversion::NativizeEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 613 · function

```
FPyConversionResult PyConversion::NativizeEnumEntry(PyObject * PyObj,const UEnum * EnumType,int64 & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 613–627

```
615 Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
617 Вызывает EnsureWrappedBlueprintEnumType(EnumType)
619 Объявляет — PyTypeObject* PyEnumType = FPyWrapperTypeRegistry::Get().GetWrappedEnumType(EnumType);
620 Объявляет — FPyWrapperEnumPtr PyEnum = FPyWrapperEnumPtr::StealReference(FPyWrapperEnum::CastPyObject(PyObj, PyEnumType, &Result));
621 Если (PyEnum)
623   Записывает в OutVal значение FPyWrapperEnum::GetEnumEntryValue(PyEnum)
626 Вызывает PYCONVERSION_RETURN(Result, TEXT("NativizeEnumEntry"), *FString::Printf(TEXT("Cannot nativize '%s' as '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(PyEnumType)))
```

<a id="sym-314632"></a>

## PyConversion::PythonizeEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 629 · function

```
FPyConversionResult PyConversion::PythonizeEnumEntry(const int64 Val,const UEnum * EnumType,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST с фрагментами · строки 629–650

```
631 Вызывает EnsureWrappedBlueprintEnumType(EnumType)
633 Объявляет — PyTypeObject* PyEnumType = FPyWrapperTypeRegistry::Get().GetWrappedEnumType(EnumType);
634 Если (const FPyWrapperEnumMetaData* PyEnumMetaData = FPyWrapperEnumMetaData::GetMetaData(PyEnumType))
637   Перебор — for (FPyWrapperEnum* PyEnumEntry : PyEnumMetaData->EnumEntries)
639     Объявляет — const int64 EnumEntryVal = FPyWrapperEnum::GetEnumEntryValue(PyEnumEntry);
640     Если (EnumEntryVal == Val)
642       Вызывает Py_INCREF(PyEnumEntry)
643       Записывает в OutPyObj значение (PyObject*)PyEnumEntry
644       Возвращает FPyConversionResult::Success()
649 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("PythonizeEnumEntry"), *FString::Printf(TEXT("Cannot pythonize '%" INT64_FMT "' (int64) as '%s'"), Val, *PyUtil::GetFriendlyTypename(PyEnumType)))
```

<a id="sym-314633"></a>

## PyConversion::PythonizeEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 652 · function

```
PyObject * PyConversion::PythonizeEnumEntry(const int64 Val,const UEnum * EnumType,const ESetErrorState SetErrorState)
```

AST · строки 652–657

```
654 Объявляет — PyObject* Obj = nullptr;
655 Вызывает PythonizeEnumEntry(Val, EnumType, Obj, SetErrorState)
656 Возвращает Obj
```

<a id="sym-314634"></a>

## PyConversion::NativizeProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 659 · function

```
FPyConversionResult PyConversion::NativizeProperty(PyObject * PyObj,const FProperty * Prop,void * ValueAddr,const TConstArrayView<void * > & InArchetypeInstValueAddrs,const FPropertyAccessChangeNotify * InChangeNotify,const ESetErrorState SetErrorState)
```

AST · строки 659–690

```
661 Операция — #define PYCONVERSION_PROPERTY_RETURN(RESULT) \ PYCONVERSION_RETURN(RESULT, TEXT("NativizeProperty"), *FString::Printf(TEXT("Cannot nativize '%s' as '%s' (%s)"), *PyUtil::GetFriendlyTypename(PyObj), *Prop->GetName(), *Prop->GetClass()->GetName()))
664 Если (Prop->ArrayDim > 1)
666   Объявляет — FPyWrapperFixedArrayPtr PyFixedArray = FPyWrapperFixedArrayPtr::StealReference(FPyWrapperFixedArray::CastPyObject(PyObj, &PyWrapperFixedArrayType, Prop));
667   Если (PyFixedArray)
669     Вызывает EmitPropertyChangeNotifications(InChangeNotify, /*bIdenticalValue*/false, [&]() { const int32 ArrSize = FMath::Min(Prop->ArrayDim, PyFixedArray->ArrayProp->ArrayDim); for (int32 ArrIndex = 0; ArrIndex < ArrSize; ++ArrIndex) { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { Prop->CopySingleValue(static_cast<uint8*>(ArchInstValueAddr) + (Prop->GetElementSize() * ArrIndex), FPyWrapperFixedArray::GetItemPtr(PyFixedArray, ArrIndex)); } Prop->CopySingleValue(static_cast<uint8*>(ValueAddr) + (Prop->GetElementSize() * ArrIndex), FPyWrapperFixedArray::GetItemPtr(PyFixedArray, ArrIndex)); } })
681     Возвращает FPyConversionResult::Success()
684   Вызывает PYCONVERSION_PROPERTY_RETURN(FPyConversionResult::Failure())
687 Возвращает NativizeProperty_Direct(PyObj, Prop, ValueAddr, InArchetypeInstValueAddrs, InChangeNotify, SetErrorState)
689 Операция — #undef PYCONVERSION_PROPERTY_RETURN
```

<a id="sym-314635"></a>

## PyConversion::NativizeProperty::__anon6e7235e70202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 670 · function

```
PyConversion::NativizeProperty::__anon6e7235e70202()
```

Лямбда AST · строки 670–680

```
669 Захват лямбды — [&]
671 Объявляет — const int32 ArrSize = FMath::Min(Prop->ArrayDim, PyFixedArray->ArrayProp->ArrayDim);
672 Цикл — for (int32 ArrIndex = 0; ArrIndex < ArrSize; ++ArrIndex)
674   Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
676     Вызывает Prop->CopySingleValue(static_cast<uint8*>(ArchInstValueAddr) + (Prop->GetElementSize() * ArrIndex), FPyWrapperFixedArray::GetItemPtr(PyFixedArray, ArrIndex))
678   Вызывает Prop->CopySingleValue(static_cast<uint8*>(ValueAddr) + (Prop->GetElementSize() * ArrIndex), FPyWrapperFixedArray::GetItemPtr(PyFixedArray, ArrIndex))
```

<a id="sym-314636"></a>

## PyConversion::PythonizeProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 692 · function

```
FPyConversionResult PyConversion::PythonizeProperty(const FProperty * Prop,const void * ValueAddr,PyObject * & OutPyObj,const EPyConversionMethod ConversionMethod,PyObject * OwnerPyObj,const ESetErrorState SetErrorState)
```

AST · строки 692–701

```
694 Если (Prop->ArrayDim > 1)
696   Записывает в OutPyObj значение (PyObject*)FPyWrapperFixedArrayFactory::Get().CreateInstance((void*)ValueAddr, Prop, FPyWrapperOwnerContext(OwnerPyObj, OwnerPyObj ? Prop : nullptr), ConversionMethod)
697   Возвращает FPyConversionResult::Success()
700 Возвращает PythonizeProperty_Direct(Prop, ValueAddr, OutPyObj, ConversionMethod, OwnerPyObj, SetErrorState)
```

<a id="sym-314637"></a>

## PyConversion::NativizeProperty_Direct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 703 · function

```
FPyConversionResult PyConversion::NativizeProperty_Direct(PyObject * PyObj,const FProperty * Prop,void * ValueAddr,const TConstArrayView<void * > & InArchetypeInstValueAddrs,const FPropertyAccessChangeNotify * InChangeNotify,const ESetErrorState SetErrorState)
```

AST · строки 703–1079

```
705 Операция — #define PYCONVERSION_PROPERTY_RETURN(RESULT) \ PYCONVERSION_RETURN(RESULT, TEXT("NativizeProperty"), *FString::Printf(TEXT("Cannot nativize '%s' as '%s' (%s)"), *PyUtil::GetFriendlyTypename(PyObj), *Prop->GetName(), *Prop->GetClass()->GetName()))
708 Операция — #define NATIVIZE_SETTER_PROPERTY(PROPTYPE) \ if (const PROPTYPE* CastProp = CastField<PROPTYPE>(Prop)) \ { \ PROPTYPE::TCppType NewValue; \ const FPyConversionResult Result = Nativize(PyObj, NewValue, SetErrorState);\ if (Result) \ { \ auto OldValue = CastProp->GetPropertyValue(ValueAddr); \ EmitPropertyChangeNotifications(InChangeNotify, \ OldValue == NewValue, [&]() \ { \ for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) \ { \ CastProp->SetPropertyValue(ArchInstValueAddr, NewValue); \ } \ CastProp->SetPropertyValue(ValueAddr, NewValue); \ }); \ } \ PYCONVERSION_PROPERTY_RETURN(Result); \ }
729 Операция — #define NATIVIZE_INLINE_PROPERTY(PROPTYPE) \ if (const PROPTYPE* CastProp = CastField<PROPTYPE>(Prop)) \ { \ PROPTYPE::TCppType NewValue; \ const FPyConversionResult Result = Nativize(PyObj, NewValue, SetErrorState);\ if (Result) \ { \ auto* ValuePtr = static_cast<PROPTYPE::TCppType*>(ValueAddr); \ EmitPropertyChangeNotifications(InChangeNotify, \ CastProp->Identical(ValuePtr, &NewValue, PPF_None), [&]() \ { \ for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) \ { \ auto* ArchInstValuePtr = static_cast<PROPTYPE::TCppType*>(ArchInstValueAddr); \ *ArchInstValuePtr = NewValue; \ } \ *ValuePtr = MoveTemp(NewValue); \ }); \ } \ PYCONVERSION_PROPERTY_RETURN(Result); \ }
751 Вызывает NATIVIZE_SETTER_PROPERTY(FBoolProperty)
752 Вызывает NATIVIZE_INLINE_PROPERTY(FInt8Property)
753 Вызывает NATIVIZE_INLINE_PROPERTY(FInt16Property)
754 Вызывает NATIVIZE_INLINE_PROPERTY(FUInt16Property)
755 Вызывает NATIVIZE_INLINE_PROPERTY(FIntProperty)
756 Вызывает NATIVIZE_INLINE_PROPERTY(FUInt32Property)
757 Вызывает NATIVIZE_INLINE_PROPERTY(FInt64Property)
758 Вызывает NATIVIZE_INLINE_PROPERTY(FUInt64Property)
759 Вызывает NATIVIZE_INLINE_PROPERTY(FFloatProperty)
760 Вызывает NATIVIZE_INLINE_PROPERTY(FDoubleProperty)
761 Вызывает NATIVIZE_INLINE_PROPERTY(FStrProperty)
762 Вызывает NATIVIZE_INLINE_PROPERTY(FNameProperty)
763 Вызывает NATIVIZE_INLINE_PROPERTY(FTextProperty)
764 Вызывает NATIVIZE_INLINE_PROPERTY(FFieldPathProperty)
766 Если (const FByteProperty* CastProp = CastField<FByteProperty>(Prop))
768   Объявляет — uint8 NewValue = 0;
769   Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
771   Если (CastProp->Enum)
773     Объявляет — int64 EnumVal = 0;
774     Записывает в Result значение NativizeEnumEntry(PyObj, CastProp->Enum, EnumVal, SetErrorState)
775     Если (Result.GetState() == EPyConversionResultState::SuccessWithCoercion)
778       Вызывает Result.SetState(EPyConversionResultState::Failure)
780     Если (Result)
782       Записывает в NewValue значение (uint8)EnumVal
785   Иначе
787     Записывает в Result значение Nativize(PyObj, NewValue, SetErrorState)
790   Если (Result)
792     Объявляет — auto* ValuePtr = static_cast<uint8*>(ValueAddr);
793     Вызывает EmitPropertyChangeNotifications(InChangeNotify, *ValuePtr == NewValue, [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { auto* InstValuePtr = static_cast<uint8*>(ArchInstValueAddr); *InstValuePtr = NewValue; } *ValuePtr = NewValue; })
803   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
806 Если (const FEnumProperty* CastProp = CastField<FEnumProperty>(Prop))
808   Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
810   Объявляет — FNumericProperty* EnumInternalProp = CastProp->GetUnderlyingProperty();
811   Если (EnumInternalProp)
813     Объявляет — int64 NewValue = 0;
815     Записывает в Result значение NativizeEnumEntry(PyObj, CastProp->GetEnum(), NewValue, SetErrorState)
816     Если (Result.GetState() == EPyConversionResultState::SuccessWithCoercion)
819       Вызывает Result.SetState(EPyConversionResultState::Failure)
822     Если (Result)
824       Объявляет — const int64 OldValue = EnumInternalProp->GetSignedIntPropertyValue(ValueAddr);
825       Вызывает EmitPropertyChangeNotifications(InChangeNotify, OldValue == NewValue, [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { EnumInternalProp->SetIntPropertyValue(ArchInstValueAddr, NewValue); } EnumInternalProp->SetIntPropertyValue(ValueAddr, NewValue); })
836   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
839 Если (const FClassProperty* CastProp = CastField<FClassProperty>(Prop))
841   Объявляет — UClass* NewValue = nullptr;
842   Объявляет — const FPyConversionResult Result = NativizeClass(PyObj, NewValue, CastProp->MetaClass, SetErrorState);
843   Если (Result)
845     Объявляет — UObject* OldValue = CastProp->GetObjectPropertyValue(ValueAddr);
846     Вызывает EmitPropertyChangeNotifications(InChangeNotify, OldValue == NewValue, [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->SetPropertyValue(ArchInstValueAddr, NewValue); } CastProp->SetObjectPropertyValue(ValueAddr, NewValue); })
855   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
858 Если (const FSoftClassProperty* CastProp = CastField<FSoftClassProperty>(Prop))
860   Объявляет — UClass* NewValue = nullptr;
861   Объявляет — const FPyConversionResult Result = NativizeClass(PyObj, NewValue, CastProp->MetaClass, SetErrorState);
862   Если (Result)
864     Объявляет — UObject* OldValue = CastProp->GetObjectPropertyValue(ValueAddr);
865     Вызывает EmitPropertyChangeNotifications(InChangeNotify, OldValue == NewValue, [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->SetObjectPropertyValue(ArchInstValueAddr, NewValue); } CastProp->SetObjectPropertyValue(ValueAddr, NewValue); })
874   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
877 Если (const FObjectPropertyBase* CastProp = CastField<FObjectPropertyBase>(Prop))
879   Объявляет — UObject* NewValue = nullptr;
880   Объявляет — const FPyConversionResult Result = NativizeObject(PyObj, NewValue, CastProp->PropertyClass, SetErrorState);
881   Если (Result)
883     Объявляет — UObject* OldValue = CastProp->GetObjectPropertyValue(ValueAddr);
884     Вызывает EmitPropertyChangeNotifications(InChangeNotify, OldValue == NewValue, [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->SetObjectPropertyValue(ArchInstValueAddr, NewValue); } CastProp->SetObjectPropertyValue(ValueAddr, NewValue); })
893   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
896 Если (const FInterfaceProperty* CastProp = CastField<FInterfaceProperty>(Prop))
898   Объявляет — UObject* NewValue = nullptr;
899   Объявляет — const FPyConversionResult Result = NativizeObject(PyObj, NewValue, CastProp->InterfaceClass, SetErrorState);
900   Если (Result)
902     Объявляет — UObject* OldValue = CastProp->GetPropertyValue(ValueAddr).GetObject();
903     Вызывает EmitPropertyChangeNotifications(InChangeNotify, OldValue == NewValue, [&]() { const FScriptInterface ScriptInterface = FScriptInterface(NewValue, NewValue ? NewValue->GetInterfaceAddress(CastProp->InterfaceClass) : nullptr); for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->SetPropertyValue(ArchInstValueAddr, ScriptInterface); } CastProp->SetPropertyValue(ValueAddr, ScriptInterface); })
913   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
916 Если (const FStructProperty* CastProp = CastField<FStructProperty>(Prop))
918   Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
919   Объявляет — PyTypeObject* PyStructType = FPyWrapperTypeRegistry::Get().GetWrappedStructType(CastProp->Struct);
920   Объявляет — FPyWrapperStructPtr PyStruct = FPyWrapperStructPtr::StealReference(FPyWrapperStruct::CastPyObject(PyObj, PyStructType, &Result));
921   Если (PyStruct && ensureAlways(PyStruct->ScriptStruct->IsChildOf(CastProp->Struct)))
923     Вызывает EmitPropertyChangeNotifications(InChangeNotify, CastProp->Identical(ValueAddr, PyStruct->StructInstance, PPF_None), [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->Struct->CopyScriptStruct(ArchInstValueAddr, PyStruct->StructInstance); } CastProp->Struct->CopyScriptStruct(ValueAddr, PyStruct->StructInstance); })
932   Иначе
935     Вызывает [&]() { PYCONVERSION_RETURN(Result, TEXT("NativizeStructInstance"), *FString::Printf(TEXT("Cannot nativize '%s' as '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(PyStructType))); }()
940   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
943 Если (const FDelegateProperty* CastProp = CastField<FDelegateProperty>(Prop))
945   Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
946   Объявляет — PyTypeObject* PyDelegateType = FPyWrapperTypeRegistry::Get().GetWrappedDelegateType(CastProp->SignatureFunction);
947   Объявляет — FPyWrapperDelegatePtr PyDelegate = FPyWrapperDelegatePtr::StealReference(FPyWrapperDelegate::CastPyObject(PyObj, PyDelegateType, &Result));
948   Если (PyDelegate)
950     Вызывает EmitPropertyChangeNotifications(InChangeNotify, CastProp->Identical(ValueAddr, PyDelegate->DelegateInstance, PPF_None), [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->SetPropertyValue(ArchInstValueAddr, *PyDelegate->DelegateInstance); } CastProp->SetPropertyValue(ValueAddr, *PyDelegate->DelegateInstance); })
959   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
962 Если (const FMulticastDelegateProperty* CastProp = CastField<FMulticastDelegateProperty>(Prop))
964   Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
965   Объявляет — PyTypeObject* PyDelegateType = FPyWrapperTypeRegistry::Get().GetWrappedDelegateType(CastProp->SignatureFunction);
966   Объявляет — FPyWrapperMulticastDelegatePtr PyDelegate = FPyWrapperMulticastDelegatePtr::StealReference(FPyWrapperMulticastDelegate::CastPyObject(PyObj, PyDelegateType, &Result));
967   Если (PyDelegate)
969     Вызывает EmitPropertyChangeNotifications(InChangeNotify, CastProp->Identical(ValueAddr, PyDelegate->DelegateInstance, PPF_None), [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->SetMulticastDelegate(ArchInstValueAddr, *PyDelegate->DelegateInstance); } CastProp->SetMulticastDelegate(ValueAddr, *PyDelegate->DelegateInstance); })
978   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
981 Если (const FArrayProperty* CastProp = CastField<FArrayProperty>(Prop))
983   Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
984   Объявляет — FPyWrapperArrayPtr PyArray = FPyWrapperArrayPtr::StealReference(FPyWrapperArray::CastPyObject(PyObj, &PyWrapperArrayType, CastProp->Inner, &Result));
985   Если (PyArray)
987     Вызывает EmitPropertyChangeNotifications(InChangeNotify, CastProp->Identical(ValueAddr, PyArray->ArrayInstance, PPF_None), [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->CopySingleValue(ArchInstValueAddr, PyArray->ArrayInstance); } CastProp->CopySingleValue(ValueAddr, PyArray->ArrayInstance); })
996   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
999 Если (const FSetProperty* CastProp = CastField<FSetProperty>(Prop))
1001   Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
1002   Объявляет — FPyWrapperSetPtr PySet = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(PyObj, &PyWrapperSetType, CastProp->ElementProp, &Result));
1003   Если (PySet)
1005     Вызывает EmitPropertyChangeNotifications(InChangeNotify, CastProp->Identical(ValueAddr, PySet->SetInstance, PPF_None), [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->CopySingleValue(ArchInstValueAddr, PySet->SetInstance); } CastProp->CopySingleValue(ValueAddr, PySet->SetInstance); })
1014   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
1017 Если (const FMapProperty* CastProp = CastField<FMapProperty>(Prop))
1019   Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
1020   Объявляет — FPyWrapperMapPtr PyMap = FPyWrapperMapPtr::StealReference(FPyWrapperMap::CastPyObject(PyObj, &PyWrapperMapType, CastProp->KeyProp, CastProp->ValueProp, &Result));
1021   Если (PyMap)
1023     Вызывает EmitPropertyChangeNotifications(InChangeNotify, CastProp->Identical(ValueAddr, PyMap->MapInstance, PPF_None), [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->CopySingleValue(ArchInstValueAddr, PyMap->MapInstance); } CastProp->CopySingleValue(ValueAddr, PyMap->MapInstance); })
1032   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
1035 Если (const FOptionalProperty* CastProp = CastField<FOptionalProperty>(Prop))
1037   Объявляет — FPyConversionResult Result = FPyConversionResult::Failure();
1039   Если (PyObj == Py_None)
1041     Вызывает EmitPropertyChangeNotifications(InChangeNotify, !CastProp->IsSet(ValueAddr), [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->MarkUnset(ArchInstValueAddr); } CastProp->MarkUnset(ValueAddr); })
1050     Записывает в Result значение FPyConversionResult::Success()
1052   Иначе
1054     Объявляет — PyUtil::FPropValueOnScope NewValue(PyUtil::FConstPropOnScope::ExternalReference(CastProp));
1055     Записывает в Result значение NativizeProperty_Direct(PyObj, CastProp->GetValueProperty(), CastProp->MarkSetAndGetInitializedValuePointerToReplace(NewValue.GetValue()), {}, nullptr, SetErrorState)
1057     Если (Result)
1059       Вызывает EmitPropertyChangeNotifications(InChangeNotify, CastProp->Identical(ValueAddr, NewValue.GetValue(), PPF_None), [&]() { for (void* ArchInstValueAddr : InArchetypeInstValueAddrs) { CastProp->CopySingleValue(ArchInstValueAddr, NewValue.GetValue()); } CastProp->CopySingleValue(ValueAddr, NewValue.GetValue()); })
1070   Вызывает PYCONVERSION_PROPERTY_RETURN(Result)
1073 Операция — #undef NATIVIZE_SETTER_PROPERTY
1074 Операция — #undef NATIVIZE_INLINE_PROPERTY
1076 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("NativizeProperty"), *FString::Printf(TEXT("Cannot nativize '%s' as '%s' (%s). %s conversion not implemented!"), *PyUtil::GetFriendlyTypename(PyObj), *Prop->GetName(), *Prop->GetClass()->GetName(), *Prop->GetClass()->GetName()))
1078 Операция — #undef PYCONVERSION_PROPERTY_RETURN
```

<a id="sym-314638"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 794 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70302()
```

Лямбда AST · строки 794–801

```
793 Захват лямбды — [&]
795 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
797   Объявляет — auto* InstValuePtr = static_cast<uint8*>(ArchInstValueAddr);
798   Записывает в *InstValuePtr значение NewValue
800 Записывает в *ValuePtr значение NewValue
```

<a id="sym-314639"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 826 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70402()
```

Лямбда AST · строки 826–832

```
825 Захват лямбды — [&]
827 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
829   Вызывает EnumInternalProp->SetIntPropertyValue(ArchInstValueAddr, NewValue)
831 Вызывает EnumInternalProp->SetIntPropertyValue(ValueAddr, NewValue)
```

<a id="sym-314640"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70502

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 847 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70502()
```

Лямбда AST · строки 847–853

```
846 Захват лямбды — [&]
848 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
850   Вызывает CastProp->SetPropertyValue(ArchInstValueAddr, NewValue)
852 Вызывает CastProp->SetObjectPropertyValue(ValueAddr, NewValue)
```

<a id="sym-314641"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70602

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 866 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70602()
```

Лямбда AST · строки 866–872

```
865 Захват лямбды — [&]
867 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
869   Вызывает CastProp->SetObjectPropertyValue(ArchInstValueAddr, NewValue)
871 Вызывает CastProp->SetObjectPropertyValue(ValueAddr, NewValue)
```

<a id="sym-314642"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70702

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 885 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70702()
```

Лямбда AST · строки 885–891

```
884 Захват лямбды — [&]
886 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
888   Вызывает CastProp->SetObjectPropertyValue(ArchInstValueAddr, NewValue)
890 Вызывает CastProp->SetObjectPropertyValue(ValueAddr, NewValue)
```

<a id="sym-314643"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70802

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 904 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70802()
```

Лямбда AST · строки 904–911

```
903 Захват лямбды — [&]
905 Объявляет — const FScriptInterface ScriptInterface = FScriptInterface(NewValue, NewValue ? NewValue->GetInterfaceAddress(CastProp->InterfaceClass) : nullptr);
906 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
908   Вызывает CastProp->SetPropertyValue(ArchInstValueAddr, ScriptInterface)
910 Вызывает CastProp->SetPropertyValue(ValueAddr, ScriptInterface)
```

<a id="sym-314644"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70902

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 924 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70902()
```

Лямбда AST · строки 924–930

```
923 Захват лямбды — [&]
925 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
927   Вызывает CastProp->Struct->CopyScriptStruct(ArchInstValueAddr, PyStruct->StructInstance)
929 Вызывает CastProp->Struct->CopyScriptStruct(ValueAddr, PyStruct->StructInstance)
```

<a id="sym-314645"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70a02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 936 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70a02()
```

Лямбда AST · строки 936–938

```
935 Захват лямбды — [&]
937 Вызывает PYCONVERSION_RETURN(Result, TEXT("NativizeStructInstance"), *FString::Printf(TEXT("Cannot nativize '%s' as '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(PyStructType)))
```

<a id="sym-314646"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70b02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 951 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70b02()
```

Лямбда AST · строки 951–957

```
950 Захват лямбды — [&]
952 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
954   Вызывает CastProp->SetPropertyValue(ArchInstValueAddr, *PyDelegate->DelegateInstance)
956 Вызывает CastProp->SetPropertyValue(ValueAddr, *PyDelegate->DelegateInstance)
```

<a id="sym-314647"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70c02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 970 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70c02()
```

Лямбда AST · строки 970–976

```
969 Захват лямбды — [&]
971 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
973   Вызывает CastProp->SetMulticastDelegate(ArchInstValueAddr, *PyDelegate->DelegateInstance)
975 Вызывает CastProp->SetMulticastDelegate(ValueAddr, *PyDelegate->DelegateInstance)
```

<a id="sym-314648"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70d02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 988 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70d02()
```

Лямбда AST · строки 988–994

```
987 Захват лямбды — [&]
989 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
991   Вызывает CastProp->CopySingleValue(ArchInstValueAddr, PyArray->ArrayInstance)
993 Вызывает CastProp->CopySingleValue(ValueAddr, PyArray->ArrayInstance)
```

<a id="sym-314649"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70e02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 1006 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70e02()
```

Лямбда AST · строки 1006–1012

```
1005 Захват лямбды — [&]
1007 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
1009   Вызывает CastProp->CopySingleValue(ArchInstValueAddr, PySet->SetInstance)
1011 Вызывает CastProp->CopySingleValue(ValueAddr, PySet->SetInstance)
```

<a id="sym-314650"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e70f02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 1024 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e70f02()
```

Лямбда AST · строки 1024–1030

```
1023 Захват лямбды — [&]
1025 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
1027   Вызывает CastProp->CopySingleValue(ArchInstValueAddr, PyMap->MapInstance)
1029 Вызывает CastProp->CopySingleValue(ValueAddr, PyMap->MapInstance)
```

<a id="sym-314651"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e71002

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 1042 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e71002()
```

Лямбда AST · строки 1042–1048

```
1041 Захват лямбды — [&]
1043 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
1045   Вызывает CastProp->MarkUnset(ArchInstValueAddr)
1047 Вызывает CastProp->MarkUnset(ValueAddr)
```

<a id="sym-314652"></a>

## PyConversion::NativizeProperty_Direct::__anon6e7235e71102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 1060 · function

```
PyConversion::NativizeProperty_Direct::__anon6e7235e71102()
```

Лямбда AST · строки 1060–1066

```
1059 Захват лямбды — [&]
1061 Перебор — for (void* ArchInstValueAddr : InArchetypeInstValueAddrs)
1063   Вызывает CastProp->CopySingleValue(ArchInstValueAddr, NewValue.GetValue())
1065 Вызывает CastProp->CopySingleValue(ValueAddr, NewValue.GetValue())
```

<a id="sym-314653"></a>

## PyConversion::PythonizeProperty_Direct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 1081 · function

```
FPyConversionResult PyConversion::PythonizeProperty_Direct(const FProperty * Prop,const void * ValueAddr,PyObject * & OutPyObj,const EPyConversionMethod ConversionMethod,PyObject * OwnerPyObj,const ESetErrorState SetErrorState)
```

AST · строки 1081–1228

```
1083 Операция — #define PYCONVERSION_PROPERTY_RETURN(RESULT) \ PYCONVERSION_RETURN(RESULT, TEXT("PythonizeProperty"), *FString::Printf(TEXT("Cannot pythonize '%s' (%s)"), *Prop->GetName(), *Prop->GetClass()->GetName()))
1086 Объявляет — const FPyWrapperOwnerContext OwnerContext(OwnerPyObj, OwnerPyObj ? Prop : nullptr);
1087 Вызывает OwnerContext.AssertValidConversionMethod(ConversionMethod)
1089 Операция — #define PYTHONIZE_GETTER_PROPERTY(PROPTYPE) \ if (const PROPTYPE* CastProp = CastField<PROPTYPE>(Prop)) \ { \ auto&& Value = CastProp->GetPropertyValue(ValueAddr); \ PYCONVERSION_PROPERTY_RETURN(Pythonize(Value, OutPyObj, SetErrorState)); \ }
1096 Вызывает PYTHONIZE_GETTER_PROPERTY(FBoolProperty)
1097 Вызывает PYTHONIZE_GETTER_PROPERTY(FInt8Property)
1098 Вызывает PYTHONIZE_GETTER_PROPERTY(FInt16Property)
1099 Вызывает PYTHONIZE_GETTER_PROPERTY(FUInt16Property)
1100 Вызывает PYTHONIZE_GETTER_PROPERTY(FIntProperty)
1101 Вызывает PYTHONIZE_GETTER_PROPERTY(FUInt32Property)
1102 Вызывает PYTHONIZE_GETTER_PROPERTY(FInt64Property)
1103 Вызывает PYTHONIZE_GETTER_PROPERTY(FUInt64Property)
1104 Вызывает PYTHONIZE_GETTER_PROPERTY(FFloatProperty)
1105 Вызывает PYTHONIZE_GETTER_PROPERTY(FDoubleProperty)
1106 Вызывает PYTHONIZE_GETTER_PROPERTY(FStrProperty)
1107 Вызывает PYTHONIZE_GETTER_PROPERTY(FNameProperty)
1108 Вызывает PYTHONIZE_GETTER_PROPERTY(FTextProperty)
1109 Вызывает PYTHONIZE_GETTER_PROPERTY(FFieldPathProperty)
1111 Если (const FByteProperty* CastProp = CastField<FByteProperty>(Prop))
1113   Объявляет — const uint8 Value = CastProp->GetPropertyValue(ValueAddr);
1114   Если (CastProp->Enum)
1116     Вызывает PYCONVERSION_PROPERTY_RETURN(PythonizeEnumEntry((int64)Value, CastProp->Enum, OutPyObj, SetErrorState))
1118   Иначе
1120     Вызывает PYCONVERSION_PROPERTY_RETURN(Pythonize(Value, OutPyObj, SetErrorState))
1124 Если (const FEnumProperty* CastProp = CastField<FEnumProperty>(Prop))
1126   Объявляет — FNumericProperty* EnumInternalProp = CastProp->GetUnderlyingProperty();
1127   Вызывает PYCONVERSION_PROPERTY_RETURN(PythonizeEnumEntry(EnumInternalProp ? EnumInternalProp->GetSignedIntPropertyValue(ValueAddr) : 0, CastProp->GetEnum(), OutPyObj, SetErrorState))
1130 Если (const FClassProperty* CastProp = CastField<FClassProperty>(Prop))
1132   Объявляет — UClass* Value = Cast<UClass>(CastProp->LoadObjectPropertyValue(ValueAddr));
1133   Вызывает PYCONVERSION_PROPERTY_RETURN(PythonizeClass(Value, OutPyObj, SetErrorState))
1136 Если (const FSoftClassProperty* CastProp = CastField<FSoftClassProperty>(Prop))
1138   Объявляет — UClass* Value = Cast<UClass>(CastProp->LoadObjectPropertyValue(ValueAddr));
1139   Вызывает PYCONVERSION_PROPERTY_RETURN(PythonizeClass(Value, OutPyObj, SetErrorState))
1142 Если (const FObjectPropertyBase* CastProp = CastField<FObjectPropertyBase>(Prop))
1144   Объявляет — UObject* Value = CastProp->LoadObjectPropertyValue(ValueAddr);
1145   Вызывает PYCONVERSION_PROPERTY_RETURN(Pythonize(Value, OutPyObj, SetErrorState))
1148 Если (const FInterfaceProperty* CastProp = CastField<FInterfaceProperty>(Prop))
1150   Объявляет — UObject* Value = CastProp->GetPropertyValue(ValueAddr).GetObject();
1151   Если (Value)
1153     Записывает в OutPyObj значение (PyObject*)FPyWrapperObjectFactory::Get().CreateInstance(CastProp->InterfaceClass, Value)
1155   Иначе
1157     Вызывает Py_INCREF(Py_None)
1158     Записывает в OutPyObj значение Py_None
1160   Возвращает FPyConversionResult::Success()
1163 Если (const FStructProperty* CastProp = CastField<FStructProperty>(Prop))
1165   Записывает в OutPyObj значение (PyObject*)FPyWrapperStructFactory::Get().CreateInstance(CastProp->Struct, (void*)ValueAddr, OwnerContext, ConversionMethod)
1166   Возвращает FPyConversionResult::Success()
1169 Если (const FDelegateProperty* CastProp = CastField<FDelegateProperty>(Prop))
1171   Объявляет — const FScriptDelegate* Value = CastProp->GetPropertyValuePtr(ValueAddr);
1172   Записывает в OutPyObj значение (PyObject*)FPyWrapperDelegateFactory::Get().CreateInstance(CastProp->SignatureFunction, (FScriptDelegate*)Value, OwnerContext, ConversionMethod)
1173   Возвращает FPyConversionResult::Success()
1176 Если (const FMulticastDelegateProperty* CastProp = CastField<FMulticastDelegateProperty>(Prop))
1178   Объявляет — const FMulticastScriptDelegate* Value = CastProp->GetMulticastDelegate(ValueAddr);
1179   Записывает в OutPyObj значение (PyObject*)FPyWrapperMulticastDelegateFactory::Get().CreateInstance(CastProp->SignatureFunction, (FMulticastScriptDelegate*)Value, OwnerContext, ConversionMethod)
1180   Возвращает FPyConversionResult::Success()
1191 Если (const FArrayProperty* CastProp = CastField<FArrayProperty>(Prop))
1193   Записывает в OutPyObj значение (PyObject*)FPyWrapperArrayFactory::Get().CreateInstance((void*)ValueAddr, CastProp, OwnerContext, ConversionMethod)
1194   Возвращает FPyConversionResult::Success()
1197 Если (const FSetProperty* CastProp = CastField<FSetProperty>(Prop))
1199   Записывает в OutPyObj значение (PyObject*)FPyWrapperSetFactory::Get().CreateInstance((void*)ValueAddr, CastProp, OwnerContext, ConversionMethod)
1200   Возвращает FPyConversionResult::Success()
1203 Если (const FMapProperty* CastProp = CastField<FMapProperty>(Prop))
1205   Записывает в OutPyObj значение (PyObject*)FPyWrapperMapFactory::Get().CreateInstance((void*)ValueAddr, CastProp, OwnerContext, ConversionMethod)
1206   Возвращает FPyConversionResult::Success()
1209 Если (const FOptionalProperty* CastProp = CastField<FOptionalProperty>(Prop))
1211   Если (CastProp->IsSet(ValueAddr))
1213     Вызывает PYCONVERSION_PROPERTY_RETURN(PythonizeProperty_Direct(CastProp->GetValueProperty(), CastProp->GetValuePointerForRead(ValueAddr), OutPyObj, ConversionMethod, OwnerPyObj, SetErrorState))
1215   Иначе
1217     Вызывает Py_INCREF(Py_None)
1218     Записывает в OutPyObj значение Py_None
1219     Возвращает FPyConversionResult::Success()
1223 Операция — #undef PYTHONIZE_GETTER_PROPERTY
1225 Вызывает PYCONVERSION_RETURN(FPyConversionResult::Failure(), TEXT("PythonizeProperty"), *FString::Printf(TEXT("Cannot pythonize '%s' (%s). %s conversion not implemented!"), *Prop->GetName(), *Prop->GetClass()->GetName(), *Prop->GetClass()->GetName()))
1227 Операция — #undef PYCONVERSION_PROPERTY_RETURN
```

<a id="sym-314654"></a>

## PyConversion::NativizeProperty_InContainer

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 1230 · function

```
FPyConversionResult PyConversion::NativizeProperty_InContainer(PyObject * PyObj,const FProperty * Prop,void * BaseAddr,const int32 ArrayIndex,const TConstArrayView<void * > & InArchetypeInstBaseAddrs,const FPropertyAccessChangeNotify * InChangeNotify,const ESetErrorState SetErrorState)
```

AST · строки 1230–1241

```
1232 Объявляет — TArray<void*> ArchetypeInstValueAddrs;
1233 Вызывает ArchetypeInstValueAddrs.Reserve(InArchetypeInstBaseAddrs.Num())
1234 Перебор — for (void* ContainerAddr : InArchetypeInstBaseAddrs)
1236   Вызывает ArchetypeInstValueAddrs.Add(Prop->ContainerPtrToValuePtr<void>(ContainerAddr, ArrayIndex))
1239 Вызывает check(ArrayIndex < Prop->ArrayDim)
1240 Возвращает NativizeProperty(PyObj, Prop, Prop->ContainerPtrToValuePtr<void>(BaseAddr, ArrayIndex), ArchetypeInstValueAddrs, InChangeNotify, SetErrorState)
```

<a id="sym-314655"></a>

## PyConversion::PythonizeProperty_InContainer

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 1243 · function

```
FPyConversionResult PyConversion::PythonizeProperty_InContainer(const FProperty * Prop,const void * BaseAddr,const int32 ArrayIndex,PyObject * & OutPyObj,const EPyConversionMethod ConversionMethod,PyObject * OwnerPyObj,const ESetErrorState SetErrorState)
```

AST · строки 1243–1247

```
1245 Вызывает check(ArrayIndex < Prop->ArrayDim)
1246 Возвращает PythonizeProperty(Prop, Prop->ContainerPtrToValuePtr<void>(BaseAddr, ArrayIndex), OutPyObj, ConversionMethod, OwnerPyObj, SetErrorState)
```

<a id="sym-314656"></a>

## PyConversion::EmitPropertyChangeNotifications

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.cpp, строка 1249 · function

```
void PyConversion::EmitPropertyChangeNotifications(const FPropertyAccessChangeNotify * InChangeNotify,const bool bIdenticalValue,const TFunctionRef<void ()> & InDoChangeFunc)
```

AST с фрагментами · строки 1249–1259

```
1251 Объявляет — Py_BEGIN_ALLOW_THREADS PropertyAccessUtil::EmitPreChangeNotify(InChangeNotify, bIdenticalValue);
1253 Если (!bIdenticalValue)
1255   Вызывает InDoChangeFunc()
1257 Вызывает PropertyAccessUtil::EmitPostChangeNotify(InChangeNotify, bIdenticalValue)
1258 Операция — Py_END_ALLOW_THREADS
```

<a id="sym-314657"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 25 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,bool & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314586)

Комментарий исходника

```
bool overload
```

<a id="sym-314658"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 26 · prototype

```
FPyConversionResult PyConversion::Pythonize(const bool Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314587)

<a id="sym-314659"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 29 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,int8 & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314588)

Комментарий исходника

```
int8 overload
```

<a id="sym-314660"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 30 · prototype

```
FPyConversionResult PyConversion::Pythonize(const int8 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314589)

<a id="sym-314661"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 33 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,uint8 & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314590)

Комментарий исходника

```
uint8 overload
```

<a id="sym-314662"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 34 · prototype

```
FPyConversionResult PyConversion::Pythonize(const uint8 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314591)

<a id="sym-314663"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 37 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,int16 & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314592)

Комментарий исходника

```
int16 overload
```

<a id="sym-314664"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 38 · prototype

```
FPyConversionResult PyConversion::Pythonize(const int16 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314593)

<a id="sym-314665"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 41 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,uint16 & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314594)

Комментарий исходника

```
uint16 overload
```

<a id="sym-314666"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 42 · prototype

```
FPyConversionResult PyConversion::Pythonize(const uint16 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314595)

<a id="sym-314667"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 45 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,int32 & OutVal,const ESetErrorState ErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314596)

Комментарий исходника

```
int32 overload
```

<a id="sym-314668"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 46 · prototype

```
FPyConversionResult PyConversion::Pythonize(const int32 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314597)

<a id="sym-314669"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 49 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,uint32 & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314598)

Комментарий исходника

```
uint32 overload
```

<a id="sym-314670"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 50 · prototype

```
FPyConversionResult PyConversion::Pythonize(const uint32 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314599)

<a id="sym-314671"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 53 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,int64 & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314600)

Комментарий исходника

```
int64 overload
```

<a id="sym-314672"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 54 · prototype

```
FPyConversionResult PyConversion::Pythonize(const int64 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314601)

<a id="sym-314673"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 57 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,uint64 & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314602)

Комментарий исходника

```
uint64 overload
```

<a id="sym-314674"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 58 · prototype

```
FPyConversionResult PyConversion::Pythonize(const uint64 Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314603)

<a id="sym-314675"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 61 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,float & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314604)

Комментарий исходника

```
float overload
```

<a id="sym-314676"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 62 · prototype

```
FPyConversionResult PyConversion::Pythonize(const float Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314605)

<a id="sym-314677"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 65 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,double & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314606)

Комментарий исходника

```
double overload
```

<a id="sym-314678"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 66 · prototype

```
FPyConversionResult PyConversion::Pythonize(const double Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314607)

<a id="sym-314679"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 69 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,FString & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314608)

Комментарий исходника

```
FString overload
```

<a id="sym-314680"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 70 · prototype

```
FPyConversionResult PyConversion::Pythonize(const FString & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314609)

<a id="sym-314681"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 73 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,FName & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314610)

Комментарий исходника

```
FName overload
```

<a id="sym-314682"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 74 · prototype

```
FPyConversionResult PyConversion::Pythonize(const FName & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314611)

<a id="sym-314683"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 77 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,FText & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314612)

Комментарий исходника

```
FText overload
```

<a id="sym-314684"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 78 · prototype

```
FPyConversionResult PyConversion::Pythonize(const FText & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314613)

<a id="sym-314685"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 81 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,FFieldPath & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314614)

Комментарий исходника

```
FFieldPath overload
```

<a id="sym-314686"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 82 · prototype

```
FPyConversionResult PyConversion::Pythonize(const FFieldPath & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314615)

<a id="sym-314687"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 85 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,void * & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314616)

Комментарий исходника

```
void* overload
```

<a id="sym-314688"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 86 · prototype

```
FPyConversionResult PyConversion::Pythonize(void * Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314617)

<a id="sym-314689"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 89 · prototype

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,UObject * & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314618)

Комментарий исходника

```
UObject overload
```

<a id="sym-314690"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 90 · prototype

```
FPyConversionResult PyConversion::Pythonize(UObject * Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314619)

<a id="sym-314691"></a>

## PyConversion::NativizeObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 93 · prototype

```
FPyConversionResult PyConversion::NativizeObject(PyObject * PyObj,UObject * & OutVal,UClass * ExpectedType,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314620)

Комментарий исходника

```
Conversion for object types, including optional type checking
```

<a id="sym-314692"></a>

## PyConversion::PythonizeObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 94 · prototype

```
FPyConversionResult PyConversion::PythonizeObject(UObject * Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314622)

<a id="sym-314693"></a>

## PyConversion::PythonizeObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 95 · prototype

```
PyObject * PyConversion::PythonizeObject(UObject * Val,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314623)

<a id="sym-314694"></a>

## PyConversion::NativizeClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 98 · prototype

```
FPyConversionResult PyConversion::NativizeClass(PyObject * PyObj,UClass * & OutVal,UClass * ExpectedType,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314624)

Комментарий исходника

```
Conversion for class types, including optional type checking
```

<a id="sym-314695"></a>

## PyConversion::PythonizeClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 99 · prototype

```
FPyConversionResult PyConversion::PythonizeClass(UClass * Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314625)

<a id="sym-314696"></a>

## PyConversion::PythonizeClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 100 · prototype

```
PyObject * PyConversion::PythonizeClass(UClass * Val,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314626)

<a id="sym-314697"></a>

## PyConversion::NativizeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 103 · prototype

```
FPyConversionResult PyConversion::NativizeStruct(PyObject * PyObj,UScriptStruct * & OutVal,UScriptStruct * ExpectedType,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314627)

Комментарий исходника

```
Conversion for struct types, including optional type checking
```

<a id="sym-314698"></a>

## PyConversion::PythonizeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 104 · prototype

```
FPyConversionResult PyConversion::PythonizeStruct(UScriptStruct * Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314628)

<a id="sym-314699"></a>

## PyConversion::PythonizeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 105 · prototype

```
PyObject * PyConversion::PythonizeStruct(UScriptStruct * Val,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314629)

<a id="sym-314700"></a>

## PyConversion::NativizeEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 108 · prototype

```
FPyConversionResult PyConversion::NativizeEnumEntry(PyObject * PyObj,const UEnum * EnumType,int64 & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314631)

Комментарий исходника

```
Conversion for enum entries
```

<a id="sym-314701"></a>

## PyConversion::PythonizeEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 109 · prototype

```
FPyConversionResult PyConversion::PythonizeEnumEntry(const int64 Val,const UEnum * EnumType,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314632)

<a id="sym-314702"></a>

## PyConversion::PythonizeEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 110 · prototype

```
PyObject * PyConversion::PythonizeEnumEntry(const int64 Val,const UEnum * EnumType,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314633)

<a id="sym-314703"></a>

## PyConversion::Internal::NativizeStructInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 115 · prototype

```
FPyConversionResult PyConversion::Internal::NativizeStructInstance(PyObject * PyObj,UScriptStruct * StructType,void * StructInstance,const ESetErrorState SetErrorState)
```

[Разбор связанной реализации](symbols-0315.md#sym-314578)

Комментарий исходника

```
Internal version of NativizeStructInstance/PythonizeStructInstance that work on the type-erased data
```

<a id="sym-314704"></a>

## PyConversion::Internal::PythonizeStructInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 116 · prototype

```
FPyConversionResult PyConversion::Internal::PythonizeStructInstance(UScriptStruct * StructType,const void * StructInstance,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

[Разбор связанной реализации](symbols-0315.md#sym-314579)

<a id="sym-314705"></a>

## PyConversion::Internal::FTypeConv::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 122 · function

```
FPyConversionResult PyConversion::Internal::FTypeConv::Nativize(PyObject * PyObj,T & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 122–126

```
124 Вызывает ensureAlwaysMsgf(false, TEXT("Nativize not implemented for type"))
125 Возвращает FPyConversionResult::Failure()
```

<a id="sym-314706"></a>

## PyConversion::Internal::FTypeConv::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 128 · function

```
FPyConversionResult PyConversion::Internal::FTypeConv::Pythonize(const T & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 128–132

```
130 Вызывает ensureAlwaysMsgf(false, TEXT("Pythonize not implemented for type"))
131 Возвращает FPyConversionResult::Failure()
```

<a id="sym-314707"></a>

## PyConversion::Internal::FTypeConv::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 139 · function

```
FPyConversionResult PyConversion::Internal::FTypeConv::Nativize(PyObject * PyObj,T & OutVal,const ESetErrorState SetErrorState)
```

AST · строки 139–142

```
141 Возвращает PyConversion::NativizeObject(PyObj, (UObject*&)OutVal, TRemovePointer<T>::Type::StaticClass(), SetErrorState)
```

<a id="sym-314708"></a>

## PyConversion::Internal::FTypeConv::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 144 · function

```
FPyConversionResult PyConversion::Internal::FTypeConv::Pythonize(const T & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState)
```

AST · строки 144–147

```
146 Возвращает PyConversion::PythonizeObject((UObject*)Val, OutPyObj, SetErrorState)
```

<a id="sym-314709"></a>

## PyConversion::Nativize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 156 · function

```
FPyConversionResult PyConversion::Nativize(PyObject * PyObj,T & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

AST · строки 156–159

```
158 Возвращает Internal::FTypeConv<T>::Nativize(PyObj, OutVal, SetErrorState)
```

<a id="sym-314710"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 166 · function

```
FPyConversionResult PyConversion::Pythonize(const T & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

AST · строки 166–169

```
168 Возвращает Internal::FTypeConv<T>::Pythonize(Val, OutPyObj, SetErrorState)
```

<a id="sym-314711"></a>

## PyConversion::Pythonize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 173 · function

```
PyObject * PyConversion::Pythonize(const T & Val,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

AST · строки 173–178

```
175 Объявляет — PyObject* Obj = nullptr;
176 Вызывает Pythonize(Val, Obj, SetErrorState)
177 Возвращает Obj
```

<a id="sym-314712"></a>

## PyConversion::NativizeStructInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 182 · function

```
FPyConversionResult PyConversion::NativizeStructInstance(PyObject * PyObj,T & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

AST · строки 182–185

```
184 Возвращает Internal::NativizeStructInstance(PyObj, TBaseStructure<T>::Get(), &OutVal, SetErrorState)
```

<a id="sym-314713"></a>

## PyConversion::PythonizeStructInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 189 · function

```
FPyConversionResult PyConversion::PythonizeStructInstance(const T & Val,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

AST · строки 189–192

```
191 Возвращает Internal::PythonizeStructInstance(TBaseStructure<T>::Get(), &Val, OutPyObj, SetErrorState)
```

<a id="sym-314714"></a>

## PyConversion::PythonizeStructInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 196 · function

```
PyObject * PyConversion::PythonizeStructInstance(const T & Val,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

AST · строки 196–201

```
198 Объявляет — PyObject* Obj = nullptr;
199 Вызывает Internal::PythonizeStructInstance(TBaseStructure<T>::Get(), &Val, Obj, SetErrorState)
200 Возвращает Obj
```

<a id="sym-314715"></a>

## PyConversion::NativizeEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 205 · function

```
FPyConversionResult PyConversion::NativizeEnumEntry(PyObject * PyObj,const UEnum * EnumType,T & OutVal,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

AST · строки 205–214

```
207 Объявляет — int64 OutTmpVal = 0;
208 Объявляет — FPyConversionResult Result = NativizeEnumEntry(PyObj, EnumType, OutTmpVal, SetErrorState);
209 Если (Result)
211   Записывает в OutVal значение (T)OutTmpVal
213 Возвращает Result
```

<a id="sym-314716"></a>

## PyConversion::PythonizeEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 218 · function

```
FPyConversionResult PyConversion::PythonizeEnumEntry(const T & Val,const UEnum * EnumType,PyObject * & OutPyObj,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

AST · строки 218–222

```
220 Объявляет — const int64 TmpVal = (int64)Val;
221 Возвращает PythonizeEnumEntry(TmpVal, EnumType, OutPyObj, SetErrorState)
```

<a id="sym-314717"></a>

## PyConversion::NativizeProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 225 · prototype

```
FPyConversionResult PyConversion::NativizeProperty(PyObject * PyObj,const FProperty * Prop,void * ValueAddr,const TConstArrayView<void * > & ArchetypeInstValueAddrs=TArray<void * > (),const FPropertyAccessChangeNotify * InChangeNotify=nullptr,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314634)

Комментарий исходника

```
Conversion for property instances (including fixed arrays) - ValueAddr should point to the property data
```

<a id="sym-314718"></a>

## PyConversion::PythonizeProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 226 · prototype

```
FPyConversionResult PyConversion::PythonizeProperty(const FProperty * Prop,const void * ValueAddr,PyObject * & OutPyObj,const EPyConversionMethod ConversionMethod=EPyConversionMethod::Copy,PyObject * OwnerPyObj=nullptr,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314636)

<a id="sym-314719"></a>

## PyConversion::NativizeProperty_Direct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 229 · prototype

```
FPyConversionResult PyConversion::NativizeProperty_Direct(PyObject * PyObj,const FProperty * Prop,void * ValueAddr,const TConstArrayView<void * > & ArchetypeInstValueAddrs=TArray<void * > (),const FPropertyAccessChangeNotify * InChangeNotify=nullptr,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314637)

Комментарий исходника

```
Conversion for single property instances - ValueAddr should point to the property data
```

<a id="sym-314720"></a>

## PyConversion::PythonizeProperty_Direct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 230 · prototype

```
FPyConversionResult PyConversion::PythonizeProperty_Direct(const FProperty * Prop,const void * ValueAddr,PyObject * & OutPyObj,const EPyConversionMethod ConversionMethod=EPyConversionMethod::Copy,PyObject * OwnerPyObj=nullptr,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314653)

<a id="sym-314721"></a>

## PyConversion::NativizeProperty_InContainer

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 233 · prototype

```
FPyConversionResult PyConversion::NativizeProperty_InContainer(PyObject * PyObj,const FProperty * Prop,void * BaseAddr,const int32 ArrayIndex,const TConstArrayView<void * > & ArchetypeInstBaseAddrs=TArray<void * > (),const FPropertyAccessChangeNotify * InChangeNotify=nullptr,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314654)

Комментарий исходника

```
Conversion for property instances within a structure (including fixed arrays) - BaseAddr should point to the structure data
```

<a id="sym-314722"></a>

## PyConversion::PythonizeProperty_InContainer

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 234 · prototype

```
FPyConversionResult PyConversion::PythonizeProperty_InContainer(const FProperty * Prop,const void * BaseAddr,const int32 ArrayIndex,PyObject * & OutPyObj,const EPyConversionMethod ConversionMethod=EPyConversionMethod::Copy,PyObject * OwnerPyObj=nullptr,const ESetErrorState SetErrorState=ESetErrorState::Yes)
```

[Разбор связанной реализации](symbols-0315.md#sym-314655)

<a id="sym-314723"></a>

## PyConversion::EmitPropertyChangeNotifications

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversion.h, строка 241 · prototype

```
void PyConversion::EmitPropertyChangeNotifications(const FPropertyAccessChangeNotify * InChangeNotify,const bool bIdenticalValue,const TFunctionRef<void ()> & InDoChangeFunc)
```

[Разбор связанной реализации](symbols-0315.md#sym-314656)

Комментарий исходника

```
Helper function used to emit property change notifications as value changes are made
This function should be called when you know the value will actually change (or know you want to emit the notifications for it changing) and will do 
the pre-change notify, invoke the passed delegate to perform the change, then do the post-change notify
```

<a id="sym-314724"></a>

## AssertValidPyConversionOwner

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionMethod.h, строка 20 · function

```
void AssertValidPyConversionOwner(PyObject * InPyOwner,const EPyConversionMethod InMethod)
```

AST · строки 20–23

```
22 Вызывает checkf(InPyOwner || InMethod != EPyConversionMethod::Reference, TEXT("EPyConversionMethod::Reference requires a valid owner object"))
```

<a id="sym-314725"></a>

## FPyConversionResult::FPyConversionResult

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 25 · function

```
FPyConversionResult::FPyConversionResult()
```

AST · строки 25–28

```
26 Инициализирует — : State(EPyConversionResultState::Failure)
27 Пустое тело функции.
```

<a id="sym-314726"></a>

## FPyConversionResult::FPyConversionResult

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 31 · function

```
FPyConversionResult::FPyConversionResult(const EPyConversionResultState InState)
```

AST · строки 31–34

```
32 Инициализирует — : State(InState)
33 Пустое тело функции.
```

<a id="sym-314727"></a>

## FPyConversionResult::Failure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 37 · function

```
FPyConversionResult FPyConversionResult::Failure()
```

Возвращает результат FPyConversionResult с аргументами EPyConversionResultState::Failure. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FPyConversionResult(EPyConversionResultState::Failure)
```

<a id="sym-314728"></a>

## FPyConversionResult::Success

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 43 · function

```
FPyConversionResult FPyConversionResult::Success()
```

Возвращает результат FPyConversionResult с аргументами EPyConversionResultState::Success. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FPyConversionResult(EPyConversionResultState::Success)
```

<a id="sym-314729"></a>

## FPyConversionResult::SuccessWithCoercion

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 49 · function

```
FPyConversionResult FPyConversionResult::SuccessWithCoercion()
```

Возвращает результат FPyConversionResult с аргументами EPyConversionResultState::SuccessWithCoercion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FPyConversionResult(EPyConversionResultState::SuccessWithCoercion)
```

<a id="sym-314730"></a>

## FPyConversionResult::operator bool

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 55 · function

```
FPyConversionResult::operator bool() const
```

Возвращает результат Succeeded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–58

```
57 Возвращает Succeeded()
```

<a id="sym-314731"></a>

## FPyConversionResult::Succeeded

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 61 · function

```
bool FPyConversionResult::Succeeded() const
```

Результат определяет оператор != для левого операнда State и правого операнда EPyConversionResultState::Failure.

AST · строки 61–64

```
63 Возвращает State != EPyConversionResultState::Failure
```

<a id="sym-314732"></a>

## FPyConversionResult::Failed

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 67 · function

```
bool FPyConversionResult::Failed() const
```

Результат определяет оператор == для левого операнда State и правого операнда EPyConversionResultState::Failure.

AST · строки 67–70

```
69 Возвращает State == EPyConversionResultState::Failure
```

<a id="sym-314733"></a>

## FPyConversionResult::GetState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 73 · function

```
EPyConversionResultState FPyConversionResult::GetState() const
```

AST · строки 73–76

```
75 Возвращает State
```

<a id="sym-314734"></a>

## FPyConversionResult::SetState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 79 · function

```
void FPyConversionResult::SetState(const EPyConversionResultState InState)
```

Выполняет присваивание State из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в State значение InState
```

<a id="sym-314735"></a>

## SetOptionalPyConversionResult

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyConversionResult.h, строка 90 · function

```
void SetOptionalPyConversionResult(const FPyConversionResult & InResult,FPyConversionResult * OutResult)
```

AST · строки 90–96

```
92 Если (OutResult)
94   Записывает в *OutResult значение InResult
```

<a id="sym-314736"></a>

## PyCoreUtil::RegisterTickerCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 40 · function

```
FPyTickerDelegateHandle * PyCoreUtil::RegisterTickerCallback(const float InDelay,PyObject * InPyCallable)
```

AST · строки 40–75

```
43 Объявляет — FTSTicker::FDelegateHandle TickerDelegateHandle = FTSTicker::GetCoreTicker().AddTicker(TEXT("PythonTicker"), InDelay, [PyCallable = FPyAutoGILPtr(FPyObjectPtr::NewReference(InPyCallable))](const float InDeltaTime) mutable { if (!PyUtil::CanTickPython()) { return true; } FPyScopedGIL GIL; FPyObjectPtr PyArgs = FPyObjectPtr::StealReference(PyTuple_New(1)); PyTuple_SetItem(PyArgs, 0, PyConversion::Pythonize(InDeltaTime)); // SetItem steals the reference bool bContinue = true; FPyObjectPtr Result = FPyObjectPtr::StealReference(PyObject_CallObject(PyCallable.Get().GetPtr(), PyArgs)); if (Result) { PyConversion::Nativize(Result, bContinue, PyConversion::ESetErrorState::No); } else { PyUtil::LogPythonError(); } return bContinue; });
69 Если (TickerDelegateHandle.IsValid())
71   Вызывает PythonTickerCallbackHandles.Add(TickerDelegateHandle)
74 Возвращает FPyTickerDelegateHandle::CreateInstance(TickerDelegateHandle)
```

<a id="sym-314737"></a>

## PyCoreUtil::RegisterTickerCallback::__anon5abf056a0102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 44 · function

```
PyCoreUtil::RegisterTickerCallback::__anon5abf056a0102(const float InDeltaTime)
```

Лямбда AST · строки 44–67

```
43 Захват лямбды — [PyCallable = FPyAutoGILPtr(FPyObjectPtr::NewReference(InPyCallable))]
45 Если (!PyUtil::CanTickPython())
47   Возвращает true
50 Объявляет — FPyScopedGIL GIL;
52 Объявляет — FPyObjectPtr PyArgs = FPyObjectPtr::StealReference(PyTuple_New(1));
53 Вызывает PyTuple_SetItem(PyArgs, 0, PyConversion::Pythonize(InDeltaTime))
55 Объявляет — bool bContinue = true;
56 Объявляет — FPyObjectPtr Result = FPyObjectPtr::StealReference(PyObject_CallObject(PyCallable.Get().GetPtr(), PyArgs));
57 Если (Result)
59   Вызывает PyConversion::Nativize(Result, bContinue, PyConversion::ESetErrorState::No)
61 Иначе
63   Вызывает PyUtil::LogPythonError()
66 Возвращает bContinue
```

<a id="sym-314738"></a>

## PyCoreUtil::UnregisterTickerCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 77 · function

```
bool PyCoreUtil::UnregisterTickerCallback(PyObject * InCallbackHandle)
```

AST · строки 77–93

```
79 Объявляет — FPyTickerDelegateHandlePtr PyTickerDelegateHandle = FPyTickerDelegateHandlePtr::StealReference(FPyTickerDelegateHandle::CastPyObject(InCallbackHandle));
80 Если (!PyTickerDelegateHandle)
82   Возвращает false
85 Объявляет — FTSTicker::FDelegateHandle& TickerDelegateHandle = PyTickerDelegateHandle->Value;
86 Если (TickerDelegateHandle.IsValid())
88   Вызывает PythonTickerCallbackHandles.Remove(TickerDelegateHandle)
89   Вызывает FTSTicker::RemoveTicker(TickerDelegateHandle)
92 Возвращает true
```

<a id="sym-314739"></a>

## PyCoreUtil::ClearTickerCallbacks

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 95 · function

```
void PyCoreUtil::ClearTickerCallbacks()
```

AST · строки 95–106

```
97 Если (PythonTickerCallbackHandles.Num() > 0)
99   Объявляет — FTSTicker& CoreTicker = FTSTicker::GetCoreTicker();
100   Перебор — for (const FTSTicker::FDelegateHandle& Handle : PythonTickerCallbackHandles)
102     Вызывает CoreTicker.RemoveTicker(Handle)
104   Вызывает PythonTickerCallbackHandles.Empty()
```

<a id="sym-314740"></a>

## PyCoreUtil::ConvertOptionalString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 108 · function

```
bool PyCoreUtil::ConvertOptionalString(PyObject * InObj,FString & OutString,const TCHAR * InErrorCtxt,const TCHAR * InErrorMsg)
```

AST · строки 108–120

```
110 Вызывает OutString.Reset()
111 Если (InObj && InObj != Py_None)
113   Если (!PyConversion::Nativize(InObj, OutString))
115     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, InErrorMsg)
116     Возвращает false
119 Возвращает true
```

<a id="sym-314741"></a>

## PyCoreUtil::ConvertOptionalFunctionFlag

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 122 · function

```
bool PyCoreUtil::ConvertOptionalFunctionFlag(PyObject * InObj,EPyUFunctionDefFlags & OutFlags,const EPyUFunctionDefFlags InTrueFlagBit,const EPyUFunctionDefFlags InFalseFlagBit,const TCHAR * InErrorCtxt,const TCHAR * InErrorMsg)
```

AST · строки 122–135

```
124 Если (InObj && InObj != Py_None)
126   Объявляет — bool bFlagValue = false;
127   Если (!PyConversion::Nativize(InObj, bFlagValue))
129     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, InErrorMsg)
130     Возвращает false
132   Обновляет OutFlags операцией |= с (bFlagValue ? InTrueFlagBit : InFalseFlagBit)
134 Возвращает true
```

<a id="sym-314742"></a>

## PyCoreUtil::ApplyMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 137 · function

```
void PyCoreUtil::ApplyMetaData(PyObject * InMetaData,const TFunctionRef<void (const FString &,const FString &)> & InPredicate)
```

AST · строки 137–151

```
139 Если (PyDict_Check(InMetaData))
141   Объявляет — PyObject* MetaDataKey = nullptr;
142   Объявляет — PyObject* MetaDataValue = nullptr;
143   Объявляет — Py_ssize_t MetaDataIndex = 0;
144   Цикл с условием — while (PyDict_Next(InMetaData, &MetaDataIndex, &MetaDataKey, &MetaDataValue))
146     Объявляет — const FString MetaDataKeyStr = PyUtil::PyObjectToUEString(MetaDataKey);
147     Объявляет — const FString MetaDataValueStr = PyUtil::PyObjectToUEString(MetaDataValue);
148     Вызывает InPredicate(MetaDataKeyStr, MetaDataValueStr)
```

<a id="sym-314743"></a>

## GetPythonTypeContainerSingleton

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 155 · function

```
TStrongObjectPtr<UPackage> & GetPythonTypeContainerSingleton()
```

Границы Ctags · строки 155–159

```
157 Объявляет — static TStrongObjectPtr<UPackage> PythonTypeContainer;
158 Возвращает PythonTypeContainer
```

<a id="sym-314744"></a>

## GetPythonTypeContainer

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 161 · function

```
UObject * GetPythonTypeContainer()
```

AST · строки 161–164

```
163 Возвращает GetPythonTypeContainerSingleton().Get()
```

<a id="sym-314745"></a>

## CreatePythonTypeLegacyRedirector

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 166 · function

```
UObjectRedirector * CreatePythonTypeLegacyRedirector(const FString & ShortName,const FTopLevelAssetPath & GeneratedPathName)
```

AST · строки 166–191

```
168 Объявляет — UObject* RedirectorOuter = GetPythonTypeContainer();
169 Объявляет — UObject* ExistingObject = FindObject<UObject>(RedirectorOuter, *ShortName);
170 Объявляет — UObjectRedirector* Redirector = Cast<UObjectRedirector>(ExistingObject);
173 Если (FTopLevelAssetPath(RedirectorOuter->GetFName(), *ShortName) == GeneratedPathName)
175   Если (Redirector)
177     Записывает в Redirector->DestinationObject значение nullptr
178     Вызывает Redirector->ClearFlags(RF_Public | RF_Standalone)
179     Вызывает Redirector->Rename(*FString::Printf(TEXT("%s_DELETED"), *ShortName), nullptr, REN_DontCreateRedirectors)
181   Возвращает nullptr
186 Если (!Redirector && !ExistingObject)
188   Записывает в Redirector значение NewObject<UObjectRedirector>(RedirectorOuter, *ShortName, RF_Public | RF_Transient)
190 Возвращает Redirector
```

<a id="sym-314746"></a>

## FPyDelegateHandle::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 194 · function

```
FPyDelegateHandle * FPyDelegateHandle::CreateInstance(const FDelegateHandle & InValue)
```

AST · строки 194–206

```
196 Объявляет — FPyDelegateHandlePtr NewInstance = FPyDelegateHandlePtr::StealReference(FPyDelegateHandle::New(&PyDelegateHandleType));
197 Если (NewInstance)
199   Если (FPyDelegateHandle::Init(NewInstance, InValue) != 0)
201     Вызывает PyUtil::LogPythonError()
202     Возвращает nullptr
205 Возвращает NewInstance.Release()
```

<a id="sym-314747"></a>

## FPyDelegateHandle::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 208 · function

```
FPyDelegateHandle * FPyDelegateHandle::CastPyObject(PyObject * InPyObject)
```

AST · строки 208–217

```
210 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyDelegateHandleType) == 1)
212   Вызывает Py_INCREF(InPyObject)
213   Возвращает (FPyDelegateHandle*)InPyObject
216 Возвращает nullptr
```

<a id="sym-314748"></a>

## FPyTickerDelegateHandle::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 220 · function

```
FPyTickerDelegateHandle * FPyTickerDelegateHandle::CreateInstance(const FTSTicker::FDelegateHandle & InValue)
```

AST · строки 220–232

```
222 Объявляет — FPyTickerDelegateHandlePtr NewInstance = FPyTickerDelegateHandlePtr::StealReference(FPyTickerDelegateHandle::New(&PyTickerDelegateHandleType));
223 Если (NewInstance)
225   Если (FPyTickerDelegateHandle::Init(NewInstance, InValue) != 0)
227     Вызывает PyUtil::LogPythonError()
228     Возвращает nullptr
231 Возвращает NewInstance.Release()
```

<a id="sym-314749"></a>

## FPyTickerDelegateHandle::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 234 · function

```
FPyTickerDelegateHandle * FPyTickerDelegateHandle::CastPyObject(PyObject * InPyObject)
```

AST · строки 234–243

```
236 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyTickerDelegateHandleType) == 1)
238   Вызывает Py_INCREF(InPyObject)
239   Возвращает (FPyTickerDelegateHandle*)InPyObject
242 Возвращает nullptr
```

<a id="sym-314750"></a>

## FPyScopedSlowTask::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 246 · function

```
FPyScopedSlowTask * FPyScopedSlowTask::New(PyTypeObject * InType)
```

AST · строки 246–254

```
248 Объявляет — FPyScopedSlowTask* Self = (FPyScopedSlowTask*)InType->tp_alloc(InType, 0);
249 Если (Self)
251   Записывает в Self->SlowTask значение nullptr
253 Возвращает Self
```

<a id="sym-314751"></a>

## FPyScopedSlowTask::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 256 · function

```
void FPyScopedSlowTask::Free(FPyScopedSlowTask * InSelf)
```

AST · строки 256–261

```
258 Вызывает Deinit(InSelf)
260 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-314752"></a>

## FPyScopedSlowTask::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 263 · function

```
int FPyScopedSlowTask::Init(FPyScopedSlowTask * InSelf,const float InAmountOfWork,const FText & InDefaultMessage,const bool InEnabled)
```

AST · строки 263–270

```
265 Вызывает Deinit(InSelf)
267 Записывает в InSelf->SlowTask значение new FSlowTask(InAmountOfWork, InDefaultMessage, InEnabled)
269 Возвращает 0
```

<a id="sym-314753"></a>

## FPyScopedSlowTask::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 272 · function

```
void FPyScopedSlowTask::Deinit(FPyScopedSlowTask * InSelf)
```

AST · строки 272–276

```
274 Операция — delete InSelf->SlowTask
275 Записывает в InSelf->SlowTask значение nullptr
```

<a id="sym-314754"></a>

## FPyScopedSlowTask::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 278 · function

```
bool FPyScopedSlowTask::ValidateInternalState(FPyScopedSlowTask * InSelf)
```

AST · строки 278–287

```
280 Если (!InSelf->SlowTask)
282   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - SlowTask is null!"))
283   Возвращает false
286 Возвращает true
```

<a id="sym-314755"></a>

## PyTypeIterator_PassesFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 291 · function

```
bool PyTypeIterator_PassesFilter(SelfType * InSelf)
```

AST · строки 291–296

```
293 Объявляет — FPersistentThreadSafeObjectIterator& Iter = *InSelf->Iterator;
294 Объявляет — ObjectType* IterObj = CastChecked<ObjectType>(*Iter);
295 Возвращает !InSelf->IteratorFilter || IterObj->IsChildOf(InSelf->IteratorFilter)
```

<a id="sym-314756"></a>

## FPyClassIterator::PassesFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 299 · function

```
bool FPyClassIterator::PassesFilter(FPyClassIterator * InSelf)
```

AST · строки 299–302

```
301 Возвращает PyTypeIterator_PassesFilter<UClass, FPyClassIterator>(InSelf)
```

<a id="sym-314757"></a>

## FPyClassIterator::ExtractFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 304 · function

```
UClass * FPyClassIterator::ExtractFilter(FPyClassIterator * InSelf,PyObject * InPyFilter)
```

AST · строки 304–312

```
306 Объявляет — UClass* IterFilter = nullptr;
307 Если (!PyConversion::NativizeClass(InPyFilter, IterFilter, nullptr))
309   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Class'"), *PyUtil::GetFriendlyTypename(InPyFilter)))
311 Возвращает IterFilter
```

<a id="sym-314758"></a>

## FPyStructIterator::PassesFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 315 · function

```
bool FPyStructIterator::PassesFilter(FPyStructIterator * InSelf)
```

AST · строки 315–318

```
317 Возвращает PyTypeIterator_PassesFilter<UScriptStruct, FPyStructIterator>(InSelf)
```

<a id="sym-314759"></a>

## FPyStructIterator::ExtractFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 320 · function

```
UScriptStruct * FPyStructIterator::ExtractFilter(FPyStructIterator * InSelf,PyObject * InPyFilter)
```

AST · строки 320–328

```
322 Объявляет — UScriptStruct* IterFilter = nullptr;
323 Если (!PyConversion::NativizeStruct(InPyFilter, IterFilter, nullptr))
325   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Struct'"), *PyUtil::GetFriendlyTypename(InPyFilter)))
327 Возвращает IterFilter
```

<a id="sym-314760"></a>

## FPyTypeIterator::GetIterValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 331 · function

```
PyObject * FPyTypeIterator::GetIterValue(FPyTypeIterator * InSelf)
```

AST · строки 331–349

```
333 Объявляет — FPersistentThreadSafeObjectIterator& Iter = *InSelf->Iterator;
334 Объявляет — UStruct* IterObj = CastChecked<UStruct>(*Iter);
336 Объявляет — PyTypeObject* IterType = nullptr;
337 Если (const UClass* IterClass = Cast<UClass>(IterObj))
339   Записывает в IterType значение FPyWrapperTypeRegistry::Get().GetWrappedClassType(IterClass)
341 Если (const UScriptStruct* IterStruct = Cast<UScriptStruct>(IterObj))
343   Записывает в IterType значение FPyWrapperTypeRegistry::Get().GetWrappedStructType(IterStruct)
345 Вызывает check(IterType)
347 Вызывает Py_INCREF(IterType)
348 Возвращает (PyObject*)IterType
```

<a id="sym-314761"></a>

## FPyTypeIterator::PassesFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 351 · function

```
bool FPyTypeIterator::PassesFilter(FPyTypeIterator * InSelf)
```

AST · строки 351–371

```
353 Если (!PyTypeIterator_PassesFilter<UStruct, FPyTypeIterator>(InSelf))
355   Возвращает false
358 Объявляет — FPersistentThreadSafeObjectIterator& Iter = *InSelf->Iterator;
359 Объявляет — UStruct* IterObj = CastChecked<UStruct>(*Iter);
361 Если (const UClass* IterClass = Cast<UClass>(IterObj))
363   Возвращает FPyWrapperTypeRegistry::Get().HasWrappedClassType(IterClass)
365 Если (const UScriptStruct* IterStruct = Cast<UScriptStruct>(IterObj))
367   Возвращает FPyWrapperTypeRegistry::Get().HasWrappedStructType(IterStruct)
370 Возвращает false
```

<a id="sym-314762"></a>

## FPyTypeIterator::ExtractFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 373 · function

```
UStruct * FPyTypeIterator::ExtractFilter(FPyTypeIterator * InSelf,PyObject * InPyFilter)
```

AST · строки 373–396

```
375 Объявляет — UStruct* IterFilter = nullptr;
376 Если (PyType_Check(InPyFilter))
378   Если (PyType_IsSubtype((PyTypeObject*)InPyFilter, &PyWrapperObjectType))
380     Записывает в IterFilter значение FPyWrapperObjectMetaData::GetClass((PyTypeObject*)InPyFilter)
382   Иначе
382     Если (PyType_IsSubtype((PyTypeObject*)InPyFilter, &PyWrapperStructType))
384       Записывает в IterFilter значение FPyWrapperStructMetaData::GetStruct((PyTypeObject*)InPyFilter)
387 Иначе
389   Вызывает PyConversion::NativizeObject(InPyFilter, (UObject*&)IterFilter, nullptr)
391 Если (!IterFilter || !(IterFilter->IsA<UClass>() || IterFilter->IsA<UScriptStruct>()))
393   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Class' or 'Struct'"), *PyUtil::GetFriendlyTypename(InPyFilter)))
395 Возвращает IterFilter
```

<a id="sym-314763"></a>

## FPyUValueDef::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 399 · function

```
FPyUValueDef * FPyUValueDef::New(PyTypeObject * InType)
```

AST · строки 399–408

```
401 Объявляет — FPyUValueDef* Self = (FPyUValueDef*)InType->tp_alloc(InType, 0);
402 Если (Self)
404   Записывает в Self->Value значение nullptr
405   Записывает в Self->MetaData значение nullptr
407 Возвращает Self
```

<a id="sym-314764"></a>

## FPyUValueDef::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 410 · function

```
void FPyUValueDef::Free(FPyUValueDef * InSelf)
```

AST · строки 410–414

```
412 Вызывает Deinit(InSelf)
413 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-314765"></a>

## FPyUValueDef::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 416 · function

```
int FPyUValueDef::Init(FPyUValueDef * InSelf,PyObject * InValue,PyObject * InMetaData)
```

AST · строки 416–427

```
418 Вызывает Deinit(InSelf)
420 Вызывает Py_INCREF(InValue)
421 Записывает в InSelf->Value значение InValue
423 Вызывает Py_INCREF(InMetaData)
424 Записывает в InSelf->MetaData значение InMetaData
426 Возвращает 0
```

<a id="sym-314766"></a>

## FPyUValueDef::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 429 · function

```
void FPyUValueDef::Deinit(FPyUValueDef * InSelf)
```

AST · строки 429–436

```
431 Вызывает Py_XDECREF(InSelf->Value)
432 Записывает в InSelf->Value значение nullptr
434 Вызывает Py_XDECREF(InSelf->MetaData)
435 Записывает в InSelf->MetaData значение nullptr
```

<a id="sym-314767"></a>

## FPyUValueDef::ApplyMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 438 · function

```
void FPyUValueDef::ApplyMetaData(FPyUValueDef * InSelf,const TFunctionRef<void (const FString &,const FString &)> & InPredicate)
```

Передаёт управление PyCoreUtil::ApplyMetaData с аргументами InSelf->MetaData, InPredicate. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает PyCoreUtil::ApplyMetaData(InSelf->MetaData, InPredicate)
```

<a id="sym-314768"></a>

## FPyFPropertyDef::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 444 · function

```
FPyFPropertyDef * FPyFPropertyDef::New(PyTypeObject * InType)
```

AST · строки 444–455

```
446 Объявляет — FPyFPropertyDef* Self = (FPyFPropertyDef*)InType->tp_alloc(InType, 0);
447 Если (Self)
449   Записывает в Self->PropType значение nullptr
450   Записывает в Self->MetaData значение nullptr
451   Операция — new(&Self->GetterFuncName) FString()
452   Операция — new(&Self->SetterFuncName) FString()
454 Возвращает Self
```

<a id="sym-314769"></a>

## FPyFPropertyDef::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 457 · function

```
void FPyFPropertyDef::Free(FPyFPropertyDef * InSelf)
```

AST · строки 457–464

```
459 Вызывает Deinit(InSelf)
461 Вызывает InSelf->GetterFuncName.~FString()
462 Вызывает InSelf->SetterFuncName.~FString()
463 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-314770"></a>

## FPyFPropertyDef::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 466 · function

```
int FPyFPropertyDef::Init(FPyFPropertyDef * InSelf,PyObject * InPropType,PyObject * InMetaData,FString InGetterFuncName,FString InSetterFuncName)
```

AST · строки 466–480

```
468 Вызывает Deinit(InSelf)
470 Вызывает Py_INCREF(InPropType)
471 Записывает в InSelf->PropType значение InPropType
473 Вызывает Py_INCREF(InMetaData)
474 Записывает в InSelf->MetaData значение InMetaData
476 Записывает в InSelf->GetterFuncName значение MoveTemp(InGetterFuncName)
477 Записывает в InSelf->SetterFuncName значение MoveTemp(InSetterFuncName)
479 Возвращает 0
```

<a id="sym-314771"></a>

## FPyFPropertyDef::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 482 · function

```
void FPyFPropertyDef::Deinit(FPyFPropertyDef * InSelf)
```

AST · строки 482–492

```
484 Вызывает Py_XDECREF(InSelf->PropType)
485 Записывает в InSelf->PropType значение nullptr
487 Вызывает Py_XDECREF(InSelf->MetaData)
488 Записывает в InSelf->MetaData значение nullptr
490 Вызывает InSelf->GetterFuncName.Reset()
491 Вызывает InSelf->SetterFuncName.Reset()
```

<a id="sym-314772"></a>

## FPyFPropertyDef::ApplyMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 494 · function

```
void FPyFPropertyDef::ApplyMetaData(FPyFPropertyDef * InSelf,FProperty * InProp)
```

AST · строки 494–500

```
496 Вызывает PyCoreUtil::ApplyMetaData(InSelf->MetaData, [InProp](const FString& InMetaDataKey, const FString& InMetaDataValue) { InProp->SetMetaData(*InMetaDataKey, *InMetaDataValue); })
```

<a id="sym-314773"></a>

## FPyFPropertyDef::ApplyMetaData::__anon5abf056a0202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 497 · function

```
FPyFPropertyDef::ApplyMetaData::__anon5abf056a0202(const FString& InMetaDataKey, const FString& InMetaDataValue)
```

Лямбда AST · строки 497–499

```
496 Захват лямбды — [InProp]
498 Вызывает InProp->SetMetaData(*InMetaDataKey, *InMetaDataValue)
```

<a id="sym-314774"></a>

## FPyUFunctionDef::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 503 · function

```
FPyUFunctionDef * FPyUFunctionDef::New(PyTypeObject * InType)
```

AST · строки 503–515

```
505 Объявляет — FPyUFunctionDef* Self = (FPyUFunctionDef*)InType->tp_alloc(InType, 0);
506 Если (Self)
508   Записывает в Self->Func значение nullptr
509   Записывает в Self->FuncRetType значение nullptr
510   Записывает в Self->FuncParamTypes значение nullptr
511   Записывает в Self->MetaData значение nullptr
512   Записывает в Self->FuncFlags значение EPyUFunctionDefFlags::None
514 Возвращает Self
```

<a id="sym-314775"></a>

## FPyUFunctionDef::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 517 · function

```
void FPyUFunctionDef::Free(FPyUFunctionDef * InSelf)
```

AST · строки 517–522

```
519 Вызывает Deinit(InSelf)
521 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-314776"></a>

## FPyUFunctionDef::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 524 · function

```
int FPyUFunctionDef::Init(FPyUFunctionDef * InSelf,PyObject * InFunc,PyObject * InFuncRetType,PyObject * InFuncParamTypes,PyObject * InMetaData,EPyUFunctionDefFlags InFuncFlags)
```

AST · строки 524–543

```
526 Вызывает Deinit(InSelf)
528 Вызывает Py_INCREF(InFunc)
529 Записывает в InSelf->Func значение InFunc
531 Вызывает Py_INCREF(InFuncRetType)
532 Записывает в InSelf->FuncRetType значение InFuncRetType
534 Вызывает Py_INCREF(InFuncParamTypes)
535 Записывает в InSelf->FuncParamTypes значение InFuncParamTypes
537 Вызывает Py_INCREF(InMetaData)
538 Записывает в InSelf->MetaData значение InMetaData
540 Записывает в InSelf->FuncFlags значение InFuncFlags
542 Возвращает 0
```

<a id="sym-314777"></a>

## FPyUFunctionDef::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 545 · function

```
void FPyUFunctionDef::Deinit(FPyUFunctionDef * InSelf)
```

AST · строки 545–560

```
547 Вызывает Py_XDECREF(InSelf->Func)
548 Записывает в InSelf->Func значение nullptr
550 Вызывает Py_XDECREF(InSelf->FuncRetType)
551 Записывает в InSelf->FuncRetType значение nullptr
553 Вызывает Py_XDECREF(InSelf->FuncParamTypes)
554 Записывает в InSelf->FuncParamTypes значение nullptr
556 Вызывает Py_XDECREF(InSelf->MetaData)
557 Записывает в InSelf->MetaData значение nullptr
559 Записывает в InSelf->FuncFlags значение EPyUFunctionDefFlags::None
```

<a id="sym-314778"></a>

## FPyUFunctionDef::ApplyMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 562 · function

```
void FPyUFunctionDef::ApplyMetaData(FPyUFunctionDef * InSelf,UFunction * InFunc)
```

AST · строки 562–568

```
564 Вызывает PyCoreUtil::ApplyMetaData(InSelf->MetaData, [InFunc](const FString& InMetaDataKey, const FString& InMetaDataValue) { InFunc->SetMetaData(*InMetaDataKey, *InMetaDataValue); })
```

<a id="sym-314779"></a>

## FPyUFunctionDef::ApplyMetaData::__anon5abf056a0302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 565 · function

```
FPyUFunctionDef::ApplyMetaData::__anon5abf056a0302(const FString& InMetaDataKey, const FString& InMetaDataValue)
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — [InFunc]
566 Вызывает InFunc->SetMetaData(*InMetaDataKey, *InMetaDataValue)
```

<a id="sym-314780"></a>

## InitializePyScopedSlowTaskType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 571 · function

```
PyTypeObject InitializePyScopedSlowTaskType()
```

AST с фрагментами · строки 571–813

```
573 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyScopedSlowTask::New(InType); } static void Dealloc(FPyScopedSlowTask* InSelf) { FPyScopedSlowTask::Free(InSelf); } static int Init(FPyScopedSlowTask* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyWorkObj = nullptr; PyObject* PyDescObj = nullptr; PyObject* PyEnabledObj = nullptr; static const char *ArgsKwdList[] = { "work", "desc", "enabled", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|OO:call", (char**)ArgsKwdList, &PyWorkObj, &PyDescObj, &PyEnabledObj)) { return -1; } float Work = 0.0f; if (!PyConversion::Nativize(PyWorkObj, Work)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'work' (%s) to 'float'"), *PyUtil::GetFriendlyTypename(PyWorkObj))); return -1; } FText Desc; if (PyDescObj && !PyConversion::Nativize(PyDescObj, Desc)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'desc' (%s) to 'Text'"), *PyUtil::GetFriendlyTypename(PyDescObj))); return -1; } bool bEnabled = true; if (PyEnabledObj && !PyConversion::Nativize(PyEnabledObj, bEnabled)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'enabled' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyEnabledObj))); return -1; } return FPyScopedSlowTask::Init(InSelf, Work, Desc, bEnabled); } }
622 Операция — struct FMethods { static PyObject* EnterScope(FPyScopedSlowTask* InSelf) { if (!FPyScopedSlowTask::ValidateInternalState(InSelf)) { return nullptr; } InSelf->SlowTask->Initialize(); Py_INCREF(InSelf); return (PyObject*)InSelf; } static PyObject* ExitScope(FPyScopedSlowTask* InSelf, PyObject* InArgs, PyObject* InKwds) { if (!FPyScopedSlowTask::ValidateInternalState(InSelf)) { return nullptr; } InSelf->SlowTask->Destroy(); Py_RETURN_NONE; } static PyObject* MakeDialogDelayed(FPyScopedSlowTask* InSelf, PyObject* InArgs, PyObject* InKwds) { if (!FPyScopedSlowTask::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyDelayObj = nullptr; PyObject* PyCanCancelObj = nullptr; PyObject* PyAllowInPIEObj = nullptr; static const char *ArgsKwdList[] = { "delay", "can_cancel", "allow_in_pie", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|OO:make_dialog_delayed", (char**)ArgsKwdList, &PyDelayObj, &PyCanCancelObj, &PyAllowInPIEObj)) { return nullptr; } float Delay = 0.0f; if (!PyConversion::Nativize(PyDelayObj, Delay)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'delay' (%s) to 'float'"), *PyUtil::GetFriendlyTypename(PyDelayObj))); return nullptr; } bool bCanCancel = false; if (PyCanCancelObj && !PyConversion::Nativize(PyCanCancelObj, bCanCancel)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'can_cancel' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyCanCancelObj))); return nullptr; } bool bAllowInPIE = false; if (PyAllowInPIEObj && !PyConversion::Nativize(PyAllowInPIEObj, bAllowInPIE)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'allow_in_pie' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyAllowInPIEObj))); return nullptr; } InSelf->SlowTask->MakeDialogDelayed(Delay, bCanCancel, bAllowInPIE); Py_RETURN_NONE; } static PyObject* MakeDialog(FPyScopedSlowTask* InSelf, PyObject* InArgs, PyObject* InKwds) { if (!FPyScopedSlowTask::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyCanCancelObj = nullptr; PyObject* PyAllowInPIEObj = nullptr; static const char *ArgsKwdList[] = { "can_cancel", "allow_in_pie", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|OO:make_dialog", (char**)ArgsKwdList, &PyCanCancelObj, &PyAllowInPIEObj)) { return nullptr; } bool bCanCancel = false; if (PyCanCancelObj && !PyConversion::Nativize(PyCanCancelObj, bCanCancel)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'can_cancel' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyCanCancelObj))); return nullptr; } bool bAllowInPIE = false; if (PyAllowInPIEObj && !PyConversion::Nativize(PyAllowInPIEObj, bAllowInPIE)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'allow_in_pie' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyAllowInPIEObj))); return nullptr; } InSelf->SlowTask->MakeDialog(bCanCancel, bAllowInPIE); Py_RETURN_NONE; } static PyObject* EnterProgressFrame(FPyScopedSlowTask* InSelf, PyObject* InArgs, PyObject* InKwds) { if (!FPyScopedSlowTask::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyWorkObj = nullptr; PyObject* PyDescObj = nullptr; static const char *ArgsKwdList[] = { "work", "desc", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|OO:enter_progress_frame", (char**)ArgsKwdList, &PyWorkObj, &PyDescObj)) { return nullptr; } float Work = 1.0f; if (PyWorkObj && !PyConversion::Nativize(PyWorkObj, Work)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'work' (%s) to 'float'"), *PyUtil::GetFriendlyTypename(PyWorkObj))); return nullptr; } FText Desc; if (PyDescObj && !PyConversion::Nativize(PyDescObj, Desc)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'description' (%s) to 'Text'"), *PyUtil::GetFriendlyTypename(PyDescObj))); return nullptr; } InSelf->SlowTask->EnterProgressFrame(Work, Desc); Py_RETURN_NONE; } static PyObject* ShouldCancel(FPyScopedSlowTask* InSelf) { if (!FPyScopedSlowTask::ValidateInternalState(InSelf)) { return nullptr; } const bool bShouldCancel = InSelf->SlowTask->ShouldCancel(); return PyConversion::Pythonize(bShouldCancel); } static PyObject* TickProgress(FPyScopedSlowTask* InSelf) { if (!FPyScopedSlowTask::ValidateInternalState(InSelf)) { return nullptr; } InSelf->SlowTask->TickProgress(); Py_RETURN_NONE; } }
786 Объявляет — static PyMethodDef PyMethods[] = { { "__enter__", PyCFunctionCast(&FMethods::EnterScope), METH_NOARGS, "__enter__(self) -> ScopedSlowTask -- begin this slow task" }, { "__exit__", PyCFunctionCast(&FMethods::ExitScope), METH_VARARGS | METH_KEYWORDS, "__exit__(self, type: Optional[Type[BaseException]], value: Optional[BaseException], traceback: Optional[TracebackType]) -> bool -- end this slow task" }, { "make_dialog_delayed", PyCFunctionCast(&FMethods::MakeDialogDelayed), METH_VARARGS | METH_KEYWORDS, "make_dialog_delayed(self, delay: float, can_cancel: bool = False, allow_in_pie: bool = False) -> None -- creates a new dialog for this slow task after the given time delay (in seconds). If the task completes before this time, no dialog will be shown" }, { "make_dialog", PyCFunctionCast(&FMethods::MakeDialog), METH_VARARGS | METH_KEYWORDS, "make_dialog(self, can_cancel: bool = False, allow_in_pie: bool = False) -> None -- creates a new dialog for this slow task, if there is currently not one open" }, { "enter_progress_frame", PyCFunctionCast(&FMethods::EnterProgressFrame), METH_VARARGS | METH_KEYWORDS, "enter_progress_frame(self, work: float = 1.0, desc: Union[Text, str] = \"\") -> None -- indicate that we are to enter a frame that will take up the specified amount of work (completes any previous frames)" }, { "should_cancel", PyCFunctionCast(&FMethods::ShouldCancel), METH_NOARGS, "should_cancel(self) -> bool -- True if the user has requested that the slow task be canceled" }, { "tick_progress", PyCFunctionCast(&FMethods::TickProgress), METH_NOARGS, "tick_progress(self) -> None -- Let the UI refresh but doesn't advance progress" }, { nullptr, nullptr, 0, nullptr } };
797 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "ScopedSlowTask", /* tp_name */ sizeof(FPyScopedSlowTask), /* tp_basicsize */ };
803 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
804 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
805 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
807 Записывает в PyType.tp_methods значение PyMethods
809 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
810 Записывает в PyType.tp_doc значение "Type used to create and managed a scoped slow task in Python"
812 Возвращает PyType
```

<a id="sym-314781"></a>

## InitializePyScopedSlowTaskType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 575 · function

```
PyObject * InitializePyScopedSlowTaskType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 575–578

```
577 Возвращает (PyObject*)FPyScopedSlowTask::New(InType)
```

<a id="sym-314782"></a>

## InitializePyScopedSlowTaskType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 580 · function

```
void InitializePyScopedSlowTaskType::FFuncs::Dealloc(FPyScopedSlowTask * InSelf)
```

Передаёт управление FPyScopedSlowTask::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 580–583

```
582 Вызывает FPyScopedSlowTask::Free(InSelf)
```

<a id="sym-314783"></a>

## InitializePyScopedSlowTaskType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 585 · function

```
int InitializePyScopedSlowTaskType::FFuncs::Init(FPyScopedSlowTask * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 585–619

```
587 Объявляет — PyObject* PyWorkObj = nullptr;
588 Объявляет — PyObject* PyDescObj = nullptr;
589 Объявляет — PyObject* PyEnabledObj = nullptr;
591 Объявляет — static const char *ArgsKwdList[] = { "work", "desc", "enabled", nullptr };
592 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|OO:call", (char**)ArgsKwdList, &PyWorkObj, &PyDescObj, &PyEnabledObj))
594   Возвращает -1
597 Объявляет — float Work = 0.0f;
598 Если (!PyConversion::Nativize(PyWorkObj, Work))
600   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'work' (%s) to 'float'"), *PyUtil::GetFriendlyTypename(PyWorkObj)))
601   Возвращает -1
604 Объявляет — FText Desc;
605 Если (PyDescObj && !PyConversion::Nativize(PyDescObj, Desc))
607   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'desc' (%s) to 'Text'"), *PyUtil::GetFriendlyTypename(PyDescObj)))
608   Возвращает -1
611 Объявляет — bool bEnabled = true;
612 Если (PyEnabledObj && !PyConversion::Nativize(PyEnabledObj, bEnabled))
614   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'enabled' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyEnabledObj)))
615   Возвращает -1
618 Возвращает FPyScopedSlowTask::Init(InSelf, Work, Desc, bEnabled)
```

<a id="sym-314784"></a>

## InitializePyScopedSlowTaskType::FMethods::EnterScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 624 · function

```
PyObject * InitializePyScopedSlowTaskType::FMethods::EnterScope(FPyScopedSlowTask * InSelf)
```

AST · строки 624–635

```
626 Если (!FPyScopedSlowTask::ValidateInternalState(InSelf))
628   Возвращает nullptr
631 Вызывает InSelf->SlowTask->Initialize()
633 Вызывает Py_INCREF(InSelf)
634 Возвращает (PyObject*)InSelf
```

<a id="sym-314785"></a>

## InitializePyScopedSlowTaskType::FMethods::ExitScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 637 · function

```
PyObject * InitializePyScopedSlowTaskType::FMethods::ExitScope(FPyScopedSlowTask * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 637–647

```
639 Если (!FPyScopedSlowTask::ValidateInternalState(InSelf))
641   Возвращает nullptr
644 Вызывает InSelf->SlowTask->Destroy()
646 Операция — Py_RETURN_NONE
```

<a id="sym-314786"></a>

## InitializePyScopedSlowTaskType::FMethods::MakeDialogDelayed

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 649 · function

```
PyObject * InitializePyScopedSlowTaskType::FMethods::MakeDialogDelayed(FPyScopedSlowTask * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 649–690

```
651 Если (!FPyScopedSlowTask::ValidateInternalState(InSelf))
653   Возвращает nullptr
656 Объявляет — PyObject* PyDelayObj = nullptr;
657 Объявляет — PyObject* PyCanCancelObj = nullptr;
658 Объявляет — PyObject* PyAllowInPIEObj = nullptr;
660 Объявляет — static const char *ArgsKwdList[] = { "delay", "can_cancel", "allow_in_pie", nullptr };
661 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|OO:make_dialog_delayed", (char**)ArgsKwdList, &PyDelayObj, &PyCanCancelObj, &PyAllowInPIEObj))
663   Возвращает nullptr
666 Объявляет — float Delay = 0.0f;
667 Если (!PyConversion::Nativize(PyDelayObj, Delay))
669   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'delay' (%s) to 'float'"), *PyUtil::GetFriendlyTypename(PyDelayObj)))
670   Возвращает nullptr
673 Объявляет — bool bCanCancel = false;
674 Если (PyCanCancelObj && !PyConversion::Nativize(PyCanCancelObj, bCanCancel))
676   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'can_cancel' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyCanCancelObj)))
677   Возвращает nullptr
680 Объявляет — bool bAllowInPIE = false;
681 Если (PyAllowInPIEObj && !PyConversion::Nativize(PyAllowInPIEObj, bAllowInPIE))
683   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'allow_in_pie' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyAllowInPIEObj)))
684   Возвращает nullptr
687 Вызывает InSelf->SlowTask->MakeDialogDelayed(Delay, bCanCancel, bAllowInPIE)
689 Операция — Py_RETURN_NONE
```

<a id="sym-314787"></a>

## InitializePyScopedSlowTaskType::FMethods::MakeDialog

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 692 · function

```
PyObject * InitializePyScopedSlowTaskType::FMethods::MakeDialog(FPyScopedSlowTask * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 692–725

```
694 Если (!FPyScopedSlowTask::ValidateInternalState(InSelf))
696   Возвращает nullptr
699 Объявляет — PyObject* PyCanCancelObj = nullptr;
700 Объявляет — PyObject* PyAllowInPIEObj = nullptr;
702 Объявляет — static const char *ArgsKwdList[] = { "can_cancel", "allow_in_pie", nullptr };
703 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|OO:make_dialog", (char**)ArgsKwdList, &PyCanCancelObj, &PyAllowInPIEObj))
705   Возвращает nullptr
708 Объявляет — bool bCanCancel = false;
709 Если (PyCanCancelObj && !PyConversion::Nativize(PyCanCancelObj, bCanCancel))
711   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'can_cancel' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyCanCancelObj)))
712   Возвращает nullptr
715 Объявляет — bool bAllowInPIE = false;
716 Если (PyAllowInPIEObj && !PyConversion::Nativize(PyAllowInPIEObj, bAllowInPIE))
718   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'allow_in_pie' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyAllowInPIEObj)))
719   Возвращает nullptr
722 Вызывает InSelf->SlowTask->MakeDialog(bCanCancel, bAllowInPIE)
724 Операция — Py_RETURN_NONE
```

<a id="sym-314788"></a>

## InitializePyScopedSlowTaskType::FMethods::EnterProgressFrame

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 727 · function

```
PyObject * InitializePyScopedSlowTaskType::FMethods::EnterProgressFrame(FPyScopedSlowTask * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 727–760

```
729 Если (!FPyScopedSlowTask::ValidateInternalState(InSelf))
731   Возвращает nullptr
734 Объявляет — PyObject* PyWorkObj = nullptr;
735 Объявляет — PyObject* PyDescObj = nullptr;
737 Объявляет — static const char *ArgsKwdList[] = { "work", "desc", nullptr };
738 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|OO:enter_progress_frame", (char**)ArgsKwdList, &PyWorkObj, &PyDescObj))
740   Возвращает nullptr
743 Объявляет — float Work = 1.0f;
744 Если (PyWorkObj && !PyConversion::Nativize(PyWorkObj, Work))
746   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'work' (%s) to 'float'"), *PyUtil::GetFriendlyTypename(PyWorkObj)))
747   Возвращает nullptr
750 Объявляет — FText Desc;
751 Если (PyDescObj && !PyConversion::Nativize(PyDescObj, Desc))
753   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'description' (%s) to 'Text'"), *PyUtil::GetFriendlyTypename(PyDescObj)))
754   Возвращает nullptr
757 Вызывает InSelf->SlowTask->EnterProgressFrame(Work, Desc)
759 Операция — Py_RETURN_NONE
```

<a id="sym-314789"></a>

## InitializePyScopedSlowTaskType::FMethods::ShouldCancel

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 762 · function

```
PyObject * InitializePyScopedSlowTaskType::FMethods::ShouldCancel(FPyScopedSlowTask * InSelf)
```

AST · строки 762–771

```
764 Если (!FPyScopedSlowTask::ValidateInternalState(InSelf))
766   Возвращает nullptr
769 Объявляет — const bool bShouldCancel = InSelf->SlowTask->ShouldCancel();
770 Возвращает PyConversion::Pythonize(bShouldCancel)
```

<a id="sym-314790"></a>

## InitializePyScopedSlowTaskType::FMethods::TickProgress

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 773 · function

```
PyObject * InitializePyScopedSlowTaskType::FMethods::TickProgress(FPyScopedSlowTask * InSelf)
```

AST · строки 773–783

```
775 Если (!FPyScopedSlowTask::ValidateInternalState(InSelf))
777   Возвращает nullptr
780 Вызывает InSelf->SlowTask->TickProgress()
782 Операция — Py_RETURN_NONE
```

<a id="sym-314791"></a>

## InitializePyObjectIteratorType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 816 · function

```
PyTypeObject InitializePyObjectIteratorType()
```

AST с фрагментами · строки 816–885

```
818 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyObjectIterator::New(InType); } static void Dealloc(FPyObjectIterator* InSelf) { FPyObjectIterator::Free(InSelf); } static int Init(FPyObjectIterator* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyTypeObj = nullptr; static const char *ArgsKwdList[] = { "type", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|O:call", (char**)ArgsKwdList, &PyTypeObj)) { return -1; } UClass* IterClass = UObject::StaticClass(); if (PyTypeObj) { if (PyTypeObj == Py_None) { PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("'type' cannot be 'None'")); return -1; } if (!PyConversion::NativizeClass(PyTypeObj, IterClass, nullptr)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Class'"), *PyUtil::GetFriendlyTypename(PyTypeObj))); return -1; } } return FPyObjectIterator::Init(InSelf, IterClass, nullptr); } static FPyObjectIterator* GetIter(FPyObjectIterator* InSelf) { return FPyObjectIterator::GetIter(InSelf); } static PyObject* IterNext(FPyObjectIterator* InSelf) { return FPyObjectIterator::IterNext(InSelf); } }
869 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "ObjectIterator", /* tp_name */ sizeof(FPyObjectIterator), /* tp_basicsize */ };
875 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
876 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
877 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
878 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
879 Записывает в PyType.tp_iternext значение (iternextfunc)&FFuncs::IterNext
881 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
882 Записывает в PyType.tp_doc значение "Type for iterating Unreal Object instances"
884 Возвращает PyType
```

<a id="sym-314792"></a>

## InitializePyObjectIteratorType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 820 · function

```
PyObject * InitializePyObjectIteratorType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 820–823

```
822 Возвращает (PyObject*)FPyObjectIterator::New(InType)
```

<a id="sym-314793"></a>

## InitializePyObjectIteratorType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 825 · function

```
void InitializePyObjectIteratorType::FFuncs::Dealloc(FPyObjectIterator * InSelf)
```

Передаёт управление FPyObjectIterator::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 825–828

```
827 Вызывает FPyObjectIterator::Free(InSelf)
```

<a id="sym-314794"></a>

## InitializePyObjectIteratorType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 830 · function

```
int InitializePyObjectIteratorType::FFuncs::Init(FPyObjectIterator * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 830–856

```
832 Объявляет — PyObject* PyTypeObj = nullptr;
834 Объявляет — static const char *ArgsKwdList[] = { "type", nullptr };
835 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|O:call", (char**)ArgsKwdList, &PyTypeObj))
837   Возвращает -1
840 Объявляет — UClass* IterClass = UObject::StaticClass();
841 Если (PyTypeObj)
843   Если (PyTypeObj == Py_None)
845     Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("'type' cannot be 'None'"))
846     Возвращает -1
848   Если (!PyConversion::NativizeClass(PyTypeObj, IterClass, nullptr))
850     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Class'"), *PyUtil::GetFriendlyTypename(PyTypeObj)))
851     Возвращает -1
855 Возвращает FPyObjectIterator::Init(InSelf, IterClass, nullptr)
```

<a id="sym-314795"></a>

## InitializePyObjectIteratorType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 858 · function

```
FPyObjectIterator * InitializePyObjectIteratorType::FFuncs::GetIter(FPyObjectIterator * InSelf)
```

Возвращает результат FPyObjectIterator::GetIter с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–861

```
860 Возвращает FPyObjectIterator::GetIter(InSelf)
```

<a id="sym-314796"></a>

## InitializePyObjectIteratorType::FFuncs::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 863 · function

```
PyObject * InitializePyObjectIteratorType::FFuncs::IterNext(FPyObjectIterator * InSelf)
```

Возвращает результат FPyObjectIterator::IterNext с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает FPyObjectIterator::IterNext(InSelf)
```

<a id="sym-314797"></a>

## InitializePyTypeIteratorType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 889 · function

```
PyTypeObject InitializePyTypeIteratorType(const char * InTypeName,const char * InTypeDoc)
```

AST с фрагментами · строки 889–949

```
891 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)SelfType::New(InType); } static void Dealloc(SelfType* InSelf) { SelfType::Free(InSelf); } static int Init(SelfType* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyTypeObj = nullptr; static const char *ArgsKwdList[] = { "type", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:call", (char**)ArgsKwdList, &PyTypeObj)) { return -1; } ObjectType* IterFilter = SelfType::ExtractFilter(InSelf, PyTypeObj); if (!IterFilter) { return -1; } return SelfType::Init(InSelf, ObjectType::StaticClass(), IterFilter); } static SelfType* GetIter(SelfType* InSelf) { return SelfType::GetIter(InSelf); } static PyObject* IterNext(SelfType* InSelf) { return SelfType::IterNext(InSelf); } }
933 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) InTypeName, /* tp_name */ sizeof(SelfType), /* tp_basicsize */ };
939 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
940 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
941 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
942 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
943 Записывает в PyType.tp_iternext значение (iternextfunc)&FFuncs::IterNext
945 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
946 Записывает в PyType.tp_doc значение InTypeDoc
948 Возвращает PyType
```

<a id="sym-314798"></a>

## InitializePyTypeIteratorType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 893 · function

```
PyObject * InitializePyTypeIteratorType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 893–896

```
895 Возвращает (PyObject*)SelfType::New(InType)
```

<a id="sym-314799"></a>

## InitializePyTypeIteratorType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 898 · function

```
void InitializePyTypeIteratorType::FFuncs::Dealloc(SelfType * InSelf)
```

Передаёт управление SelfType::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 898–901

```
900 Вызывает SelfType::Free(InSelf)
```

<a id="sym-314800"></a>

## InitializePyTypeIteratorType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 903 · function

```
int InitializePyTypeIteratorType::FFuncs::Init(SelfType * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 903–920

```
905 Объявляет — PyObject* PyTypeObj = nullptr;
907 Объявляет — static const char *ArgsKwdList[] = { "type", nullptr };
908 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:call", (char**)ArgsKwdList, &PyTypeObj))
910   Возвращает -1
913 Объявляет — ObjectType* IterFilter = SelfType::ExtractFilter(InSelf, PyTypeObj);
914 Если (!IterFilter)
916   Возвращает -1
919 Возвращает SelfType::Init(InSelf, ObjectType::StaticClass(), IterFilter)
```

<a id="sym-314801"></a>

## InitializePyTypeIteratorType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 922 · function

```
SelfType * InitializePyTypeIteratorType::FFuncs::GetIter(SelfType * InSelf)
```

Возвращает результат SelfType::GetIter с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–925

```
924 Возвращает SelfType::GetIter(InSelf)
```

<a id="sym-314802"></a>

## InitializePyTypeIteratorType::FFuncs::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 927 · function

```
PyObject * InitializePyTypeIteratorType::FFuncs::IterNext(SelfType * InSelf)
```

Возвращает результат SelfType::IterNext с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–930

```
929 Возвращает SelfType::IterNext(InSelf)
```

<a id="sym-314803"></a>

## InitializePyUValueDefType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 952 · function

```
PyTypeObject InitializePyUValueDefType()
```

AST с фрагментами · строки 952–1001

```
954 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyUValueDef::New(InType); } static void Dealloc(FPyUValueDef* InSelf) { FPyUValueDef::Free(InSelf); } static int Init(FPyUValueDef* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyValueObj = nullptr; PyObject* PyMetaObj = nullptr; static const char *ArgsKwdList[] = { "val", "meta", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyValueObj, &PyMetaObj)) { return -1; } if (PyValueObj == Py_None) { PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("'val' cannot be 'None'")); return -1; } return FPyUValueDef::Init(InSelf, PyValueObj, PyMetaObj); } }
987 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "ValueDef", /* tp_name */ sizeof(FPyUValueDef), /* tp_basicsize */ };
993 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
994 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
995 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
997 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
998 Записывает в PyType.tp_doc значение "Type used to define constant values from Python"
1000 Возвращает PyType
```

<a id="sym-314804"></a>

## InitializePyUValueDefType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 956 · function

```
PyObject * InitializePyUValueDefType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 956–959

```
958 Возвращает (PyObject*)FPyUValueDef::New(InType)
```

<a id="sym-314805"></a>

## InitializePyUValueDefType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 961 · function

```
void InitializePyUValueDefType::FFuncs::Dealloc(FPyUValueDef * InSelf)
```

Передаёт управление FPyUValueDef::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 961–964

```
963 Вызывает FPyUValueDef::Free(InSelf)
```

<a id="sym-314806"></a>

## InitializePyUValueDefType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 966 · function

```
int InitializePyUValueDefType::FFuncs::Init(FPyUValueDef * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 966–984

```
968 Объявляет — PyObject* PyValueObj = nullptr;
969 Объявляет — PyObject* PyMetaObj = nullptr;
971 Объявляет — static const char *ArgsKwdList[] = { "val", "meta", nullptr };
972 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyValueObj, &PyMetaObj))
974   Возвращает -1
977 Если (PyValueObj == Py_None)
979   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("'val' cannot be 'None'"))
980   Возвращает -1
983 Возвращает FPyUValueDef::Init(InSelf, PyValueObj, PyMetaObj)
```

<a id="sym-314807"></a>

## InitializePyFPropertyDefType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1004 · function

```
PyTypeObject InitializePyFPropertyDefType()
```

AST с фрагментами · строки 1004–1063

```
1006 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyFPropertyDef::New(InType); } static void Dealloc(FPyFPropertyDef* InSelf) { FPyFPropertyDef::Free(InSelf); } static int Init(FPyFPropertyDef* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyPropTypeObj = nullptr; PyObject* PyMetaObj = nullptr; PyObject* PyPropGetterObj = nullptr; PyObject* PyPropSetterObj = nullptr; static const char *ArgsKwdList[] = { "type", "meta", "getter", "setter", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OOOO:call", (char**)ArgsKwdList, &PyPropTypeObj, &PyMetaObj, &PyPropGetterObj, &PyPropSetterObj)) { return -1; } const FString ErrorCtxt = PyUtil::GetErrorContext(InSelf); FString PropGetter; if (!PyCoreUtil::ConvertOptionalString(PyPropGetterObj, PropGetter, *ErrorCtxt, TEXT("Failed to convert parameter 'getter' to a string (expected 'None' or 'str')"))) { return -1; } FString PropSetter; if (!PyCoreUtil::ConvertOptionalString(PyPropSetterObj, PropSetter, *ErrorCtxt, TEXT("Failed to convert parameter 'setter' to a string (expected 'None' or 'str')"))) { return -1; } return FPyFPropertyDef::Init(InSelf, PyPropTypeObj, PyMetaObj, MoveTemp(PropGetter), MoveTemp(PropSetter)); } }
1049 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "PropertyDef", /* tp_name */ sizeof(FPyFPropertyDef), /* tp_basicsize */ };
1055 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1056 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1057 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1059 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
1060 Записывает в PyType.tp_doc значение "Type used to define FProperty fields from Python"
1062 Возвращает PyType
```

<a id="sym-314808"></a>

## InitializePyFPropertyDefType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1008 · function

```
PyObject * InitializePyFPropertyDefType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1008–1011

```
1010 Возвращает (PyObject*)FPyFPropertyDef::New(InType)
```

<a id="sym-314809"></a>

## InitializePyFPropertyDefType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1013 · function

```
void InitializePyFPropertyDefType::FFuncs::Dealloc(FPyFPropertyDef * InSelf)
```

Передаёт управление FPyFPropertyDef::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 1013–1016

```
1015 Вызывает FPyFPropertyDef::Free(InSelf)
```

<a id="sym-314810"></a>

## InitializePyFPropertyDefType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1018 · function

```
int InitializePyFPropertyDefType::FFuncs::Init(FPyFPropertyDef * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1018–1046

```
1020 Объявляет — PyObject* PyPropTypeObj = nullptr;
1021 Объявляет — PyObject* PyMetaObj = nullptr;
1022 Объявляет — PyObject* PyPropGetterObj = nullptr;
1023 Объявляет — PyObject* PyPropSetterObj = nullptr;
1025 Объявляет — static const char *ArgsKwdList[] = { "type", "meta", "getter", "setter", nullptr };
1026 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OOOO:call", (char**)ArgsKwdList, &PyPropTypeObj, &PyMetaObj, &PyPropGetterObj, &PyPropSetterObj))
1028   Возвращает -1
1031 Объявляет — const FString ErrorCtxt = PyUtil::GetErrorContext(InSelf);
1033 Объявляет — FString PropGetter;
1034 Если (!PyCoreUtil::ConvertOptionalString(PyPropGetterObj, PropGetter, *ErrorCtxt, TEXT("Failed to convert parameter 'getter' to a string (expected 'None' or 'str')")))
1036   Возвращает -1
1039 Объявляет — FString PropSetter;
1040 Если (!PyCoreUtil::ConvertOptionalString(PyPropSetterObj, PropSetter, *ErrorCtxt, TEXT("Failed to convert parameter 'setter' to a string (expected 'None' or 'str')")))
1042   Возвращает -1
1045 Возвращает FPyFPropertyDef::Init(InSelf, PyPropTypeObj, PyMetaObj, MoveTemp(PropGetter), MoveTemp(PropSetter))
```

<a id="sym-314811"></a>

## InitializePyUFunctionDefType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1066 · function

```
PyTypeObject InitializePyUFunctionDefType()
```

AST с фрагментами · строки 1066–1140

```
1068 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyUFunctionDef::New(InType); } static void Dealloc(FPyUFunctionDef* InSelf) { FPyUFunctionDef::Free(InSelf); } static int Init(FPyUFunctionDef* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyFuncObj = nullptr; PyObject* PyMetaObj = nullptr; PyObject* PyFuncRetTypeObj = nullptr; PyObject* PyFuncParamTypesObj = nullptr; PyObject* PyFuncOverrideObj = nullptr; PyObject* PyFuncStaticObj = nullptr; PyObject* PyFuncPureObj = nullptr; PyObject* PyFuncGetterObj = nullptr; PyObject* PyFuncSetterObj = nullptr; static const char *ArgsKwdList[] = { "func", "meta", "ret", "params", "override", "static", "pure", "getter", "setter", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OOOOOOOOO:call", (char**)ArgsKwdList, &PyFuncObj, &PyMetaObj, &PyFuncRetTypeObj, &PyFuncParamTypesObj, &PyFuncOverrideObj, &PyFuncStaticObj, &PyFuncPureObj, &PyFuncGetterObj, &PyFuncSetterObj)) { return -1; } const FString ErrorCtxt = PyUtil::GetErrorContext(InSelf); EPyUFunctionDefFlags FuncFlags = EPyUFunctionDefFlags::None; if (!PyCoreUtil::ConvertOptionalFunctionFlag(PyFuncOverrideObj, FuncFlags, EPyUFunctionDefFlags::Override, EPyUFunctionDefFlags::None, *ErrorCtxt, TEXT("Failed to convert parameter 'override' to a flag (expected 'None' or 'bool')"))) { return -1; } if (!PyCoreUtil::ConvertOptionalFunctionFlag(PyFuncStaticObj, FuncFlags, EPyUFunctionDefFlags::Static, EPyUFunctionDefFlags::None, *ErrorCtxt, TEXT("Failed to convert parameter 'static' to a flag (expected 'None' or 'bool')"))) { return -1; } if (!PyCoreUtil::ConvertOptionalFunctionFlag(PyFuncPureObj, FuncFlags, EPyUFunctionDefFlags::Pure, EPyUFunctionDefFlags::Impure, *ErrorCtxt, TEXT("Failed to convert parameter 'pure' to a flag (expected 'None' or 'bool')"))) { return -1; } if (!PyCoreUtil::ConvertOptionalFunctionFlag(PyFuncGetterObj, FuncFlags, EPyUFunctionDefFlags::Getter, EPyUFunctionDefFlags::None, *ErrorCtxt, TEXT("Failed to convert parameter 'getter' to a flag (expected 'None' or 'bool')"))) { return -1; } if (!PyCoreUtil::ConvertOptionalFunctionFlag(PyFuncSetterObj, FuncFlags, EPyUFunctionDefFlags::Setter, EPyUFunctionDefFlags::None, *ErrorCtxt, TEXT("Failed to convert parameter 'setter' to a flag (expected 'None' or 'bool')"))) { return -1; } return FPyUFunctionDef::Init(InSelf, PyFuncObj, PyFuncRetTypeObj, PyFuncParamTypesObj, PyMetaObj, FuncFlags); } }
1126 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "FunctionDef", /* tp_name */ sizeof(FPyUFunctionDef), /* tp_basicsize */ };
1132 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1133 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1134 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1136 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
1137 Записывает в PyType.tp_doc значение "Type used to define UFunction fields from Python"
1139 Возвращает PyType
```

<a id="sym-314812"></a>

## InitializePyUFunctionDefType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1070 · function

```
PyObject * InitializePyUFunctionDefType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1070–1073

```
1072 Возвращает (PyObject*)FPyUFunctionDef::New(InType)
```

<a id="sym-314813"></a>

## InitializePyUFunctionDefType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1075 · function

```
void InitializePyUFunctionDefType::FFuncs::Dealloc(FPyUFunctionDef * InSelf)
```

Передаёт управление FPyUFunctionDef::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 1075–1078

```
1077 Вызывает FPyUFunctionDef::Free(InSelf)
```

<a id="sym-314814"></a>

## InitializePyUFunctionDefType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1080 · function

```
int InitializePyUFunctionDefType::FFuncs::Init(FPyUFunctionDef * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1080–1123

```
1082 Объявляет — PyObject* PyFuncObj = nullptr;
1083 Объявляет — PyObject* PyMetaObj = nullptr;
1084 Объявляет — PyObject* PyFuncRetTypeObj = nullptr;
1085 Объявляет — PyObject* PyFuncParamTypesObj = nullptr;
1086 Объявляет — PyObject* PyFuncOverrideObj = nullptr;
1087 Объявляет — PyObject* PyFuncStaticObj = nullptr;
1088 Объявляет — PyObject* PyFuncPureObj = nullptr;
1089 Объявляет — PyObject* PyFuncGetterObj = nullptr;
1090 Объявляет — PyObject* PyFuncSetterObj = nullptr;
1092 Объявляет — static const char *ArgsKwdList[] = { "func", "meta", "ret", "params", "override", "static", "pure", "getter", "setter", nullptr };
1093 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OOOOOOOOO:call", (char**)ArgsKwdList, &PyFuncObj, &PyMetaObj, &PyFuncRetTypeObj, &PyFuncParamTypesObj, &PyFuncOverrideObj, &PyFuncStaticObj, &PyFuncPureObj, &PyFuncGetterObj, &PyFuncSetterObj))
1095   Возвращает -1
1098 Объявляет — const FString ErrorCtxt = PyUtil::GetErrorContext(InSelf);
1100 Объявляет — EPyUFunctionDefFlags FuncFlags = EPyUFunctionDefFlags::None;
1101 Если (!PyCoreUtil::ConvertOptionalFunctionFlag(PyFuncOverrideObj, FuncFlags, EPyUFunctionDefFlags::Override, EPyUFunctionDefFlags::None, *ErrorCtxt, TEXT("Failed to convert parameter 'override' to a flag (expected 'None' or 'bool')")))
1103   Возвращает -1
1105 Если (!PyCoreUtil::ConvertOptionalFunctionFlag(PyFuncStaticObj, FuncFlags, EPyUFunctionDefFlags::Static, EPyUFunctionDefFlags::None, *ErrorCtxt, TEXT("Failed to convert parameter 'static' to a flag (expected 'None' or 'bool')")))
1107   Возвращает -1
1109 Если (!PyCoreUtil::ConvertOptionalFunctionFlag(PyFuncPureObj, FuncFlags, EPyUFunctionDefFlags::Pure, EPyUFunctionDefFlags::Impure, *ErrorCtxt, TEXT("Failed to convert parameter 'pure' to a flag (expected 'None' or 'bool')")))
1111   Возвращает -1
1113 Если (!PyCoreUtil::ConvertOptionalFunctionFlag(PyFuncGetterObj, FuncFlags, EPyUFunctionDefFlags::Getter, EPyUFunctionDefFlags::None, *ErrorCtxt, TEXT("Failed to convert parameter 'getter' to a flag (expected 'None' or 'bool')")))
1115   Возвращает -1
1117 Если (!PyCoreUtil::ConvertOptionalFunctionFlag(PyFuncSetterObj, FuncFlags, EPyUFunctionDefFlags::Setter, EPyUFunctionDefFlags::None, *ErrorCtxt, TEXT("Failed to convert parameter 'setter' to a flag (expected 'None' or 'bool')")))
1119   Возвращает -1
1122 Возвращает FPyUFunctionDef::Init(InSelf, PyFuncObj, PyFuncRetTypeObj, PyFuncParamTypesObj, PyMetaObj, FuncFlags)
```

<a id="sym-314815"></a>

## PyCore::ShouldLog

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1158 · function

```
bool PyCore::ShouldLog(const FString & InLogMessage)
```

AST · строки 1158–1174

```
1160 Если (InLogMessage.IsEmpty())
1162   Возвращает false
1165 Перебор — for (const TCHAR LogChar : InLogMessage)
1167   Если (!FChar::IsWhitespace(LogChar))
1169     Возвращает true
1173 Возвращает false
```

<a id="sym-314816"></a>

## PyCore::Log

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1176 · function

```
PyObject * PyCore::Log(PyObject * InSelf,PyObject * InArgs)
```

AST с фрагментами · строки 1176–1194

```
1178 Объявляет — PyObject* PyObj = nullptr;
1179 Если (PyArg_ParseTuple(InArgs, "O:log", &PyObj))
1181   Объявляет — const FString LogMessage = PyUtil::PyObjectToUEString(PyObj);
1182   Если (ShouldLog(LogMessage))
1184     Объявляет — Py_BEGIN_ALLOW_THREADS UE_LOGF(LogPython, Log, "%ls", *LogMessage);
1186     Объявляет — Py_END_ALLOW_THREADS GetPythonLogCapture().Broadcast(EPythonLogOutputType::Info, *LogMessage);
1190   Операция — Py_RETURN_NONE
1193 Возвращает nullptr
```

<a id="sym-314817"></a>

## PyCore::LogWarning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1196 · function

```
PyObject * PyCore::LogWarning(PyObject * InSelf,PyObject * InArgs)
```

AST с фрагментами · строки 1196–1214

```
1198 Объявляет — PyObject* PyObj = nullptr;
1199 Если (PyArg_ParseTuple(InArgs, "O:log_warning", &PyObj))
1201   Объявляет — const FString LogMessage = PyUtil::PyObjectToUEString(PyObj);
1202   Если (ShouldLog(LogMessage))
1204     Объявляет — Py_BEGIN_ALLOW_THREADS UE_LOGF(LogPython, Warning, "%ls", *LogMessage);
1206     Объявляет — Py_END_ALLOW_THREADS GetPythonLogCapture().Broadcast(EPythonLogOutputType::Warning, *LogMessage);
1210   Операция — Py_RETURN_NONE
1213 Возвращает nullptr
```

<a id="sym-314818"></a>

## PyCore::LogError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1216 · function

```
PyObject * PyCore::LogError(PyObject * InSelf,PyObject * InArgs)
```

AST с фрагментами · строки 1216–1234

```
1218 Объявляет — PyObject* PyObj = nullptr;
1219 Если (PyArg_ParseTuple(InArgs, "O:log_error", &PyObj))
1221   Объявляет — const FString LogMessage = PyUtil::PyObjectToUEString(PyObj);
1222   Если (ShouldLog(LogMessage))
1224     Объявляет — Py_BEGIN_ALLOW_THREADS UE_LOGF(LogPython, Error, "%ls", *LogMessage);
1226     Объявляет — Py_END_ALLOW_THREADS GetPythonLogCapture().Broadcast(EPythonLogOutputType::Error, *LogMessage);
1230   Операция — Py_RETURN_NONE
1233 Возвращает nullptr
```

<a id="sym-314819"></a>

## PyCore::LogFlush

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1236 · function

```
PyObject * PyCore::LogFlush(PyObject * InSelf)
```

AST с фрагментами · строки 1236–1246

```
1238 Если (GLog)
1240   Объявляет — Py_BEGIN_ALLOW_THREADS GLog->Flush();
1242   Операция — Py_END_ALLOW_THREADS
1245 Операция — Py_RETURN_NONE
```

<a id="sym-314820"></a>

## PyCore::Reload

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1248 · function

```
PyObject * PyCore::Reload(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1248–1269

```
1250 Объявляет — PyObject* PyObj = nullptr;
1251 Если (!PyArg_ParseTuple(InArgs, "O:reload", &PyObj))
1253   Возвращает nullptr
1256 Объявляет — FString ModuleName;
1257 Если (!PyConversion::Nativize(PyObj, ModuleName))
1259   Возвращает nullptr
1262 Объявляет — FPythonScriptPlugin* PythonScriptPlugin = FPythonScriptPlugin::Get();
1263 Если (PythonScriptPlugin)
1265   Вызывает PythonScriptPlugin->ImportUnrealModule(*ModuleName)
1268 Операция — Py_RETURN_NONE
```

<a id="sym-314821"></a>

## PyCore::LoadModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1271 · function

```
PyObject * PyCore::LoadModule(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1271–1302

```
1273 Объявляет — PyObject* PyObj = nullptr;
1274 Если (!PyArg_ParseTuple(InArgs, "O:load_module", &PyObj))
1276   Возвращает nullptr
1279 Объявляет — FString ModuleName;
1280 Если (!PyConversion::Nativize(PyObj, ModuleName))
1282   Возвращает nullptr
1285 Если (!FModuleManager::Get().ModuleExists(*ModuleName))
1287   Вызывает PyUtil::SetPythonError(PyExc_KeyError, TEXT("load_module"), *FString::Printf(TEXT("'%s' isn't a known module name"), *ModuleName))
1288   Возвращает nullptr
1291 Объявляет — IModuleInterface* ModulePtr = FModuleManager::Get().LoadModule(*ModuleName);
1292 Если (ModulePtr)
1294   Объявляет — FPythonScriptPlugin* PythonScriptPlugin = FPythonScriptPlugin::Get();
1295   Если (PythonScriptPlugin)
1297     Вызывает PythonScriptPlugin->ImportUnrealModule(*ModuleName)
1301 Операция — Py_RETURN_NONE
```

<a id="sym-314822"></a>

## PyCore::FindOrLoadObjectImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1304 · function

```
PyObject * PyCore::FindOrLoadObjectImpl(PyObject * InSelf,PyObject * InArgs,PyObject * InKwds,const TCHAR * InFuncName,const TFunctionRef<UObject * (UClass *,UObject *,const TCHAR *)> & InFunc)
```

AST · строки 1304–1367

```
1306 Объявляет — PyObject* PyOuterObj = nullptr;
1307 Объявляет — PyObject* PyNameObj = nullptr;
1308 Объявляет — PyObject* PyTypeObj = nullptr;
1309 Объявляет — PyObject* PyFollowRedirectorsObj = nullptr;
1311 Объявляет — static const char *ArgsKwdList[] = { "outer", "name", "type", "follow_redirectors", nullptr };
1312 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, TCHAR_TO_UTF8(*FString::Printf(TEXT("OO|OO:%s"), InFuncName)), (char**)ArgsKwdList, &PyOuterObj, &PyNameObj, &PyTypeObj, &PyFollowRedirectorsObj))
1314   Возвращает nullptr
1317 Объявляет — UObject* ObjectOuter = nullptr;
1318 Если (!PyConversion::Nativize(PyOuterObj, ObjectOuter))
1320   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InFuncName, *FString::Printf(TEXT("Failed to convert 'outer' (%s) to 'Object'"), *PyUtil::GetFriendlyTypename(PyOuterObj)))
1321   Возвращает nullptr
1324 Объявляет — FString ObjectName;
1325 Если (!PyConversion::Nativize(PyNameObj, ObjectName))
1327   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InFuncName, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'String'"), *PyUtil::GetFriendlyTypename(PyNameObj)))
1328   Возвращает nullptr
1331 Объявляет — UClass* ObjectType = nullptr;
1332 Если (PyTypeObj && !PyConversion::NativizeClass(PyTypeObj, ObjectType, nullptr))
1334   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InFuncName, *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Class'"), *PyUtil::GetFriendlyTypename(PyTypeObj)))
1335   Возвращает nullptr
1337 Если (!ObjectType)
1339   Записывает в ObjectType значение UObject::StaticClass()
1342 Объявляет — bool bFollowRedirectors = true;
1343 Если (PyFollowRedirectorsObj && !PyConversion::Nativize(PyFollowRedirectorsObj, bFollowRedirectors))
1345   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InFuncName, *FString::Printf(TEXT("Failed to convert 'follow_redirectors' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyFollowRedirectorsObj)))
1346   Возвращает nullptr
1349 Объявляет — UObject* PotentialObject = InFunc(UObject::StaticClass(), ObjectOuter, *ObjectName);
1352 Если (bFollowRedirectors)
1354   Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(PotentialObject))
1356     Записывает в PotentialObject значение Redirector->DestinationObject
1361 Если (PotentialObject && !PotentialObject->IsA(ObjectType))
1363   Записывает в PotentialObject значение nullptr
1366 Возвращает PyConversion::Pythonize(PotentialObject)
```

<a id="sym-314823"></a>

## PyCore::NewObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1369 · function

```
PyObject * PyCore::NewObject(PyObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1369–1424

```
1371 Объявляет — UClass* ObjectType = nullptr;
1372 Объявляет — UObject* ObjectOuter = GetTransientPackage();
1373 Объявляет — FName ObjectName;
1374 Объявляет — UClass* ObjectBaseType = nullptr;
1378 Объявляет — PyObject* PyTypeObj = nullptr;
1379 Объявляет — PyObject* PyOuterObj = nullptr;
1380 Объявляет — PyObject* PyNameObj = nullptr;
1381 Объявляет — PyObject* PyBaseTypeObj = nullptr;
1383 Объявляет — static const char* ArgsKwdList[] = { "type", "outer", "name", "base_type", nullptr };
1384 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|OOO:new_object", (char**)ArgsKwdList, &PyTypeObj, &PyOuterObj, &PyNameObj, &PyBaseTypeObj))
1386   Возвращает nullptr
1389 Если (!PyConversion::NativizeClass(PyTypeObj, ObjectType, UObject::StaticClass()))
1391   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("new_object"), *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Class'"), *PyUtil::GetFriendlyTypename(PyTypeObj)))
1392   Возвращает nullptr
1396 Если (PyOuterObj && PyOuterObj != Py_None && !PyConversion::Nativize(PyOuterObj, ObjectOuter))
1398   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("new_object"), *FString::Printf(TEXT("Failed to convert 'outer' (%s) to 'Object'"), *PyUtil::GetFriendlyTypename(PyOuterObj)))
1399   Возвращает nullptr
1402 Если (PyNameObj && !PyConversion::Nativize(PyNameObj, ObjectName))
1404   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("new_object"), *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj)))
1405   Возвращает nullptr
1408 Если (PyBaseTypeObj && !PyConversion::NativizeClass(PyBaseTypeObj, ObjectBaseType, UObject::StaticClass()))
1410   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("new_object"), *FString::Printf(TEXT("Failed to convert 'base_type' (%s) to 'Class'"), *PyUtil::GetFriendlyTypename(PyBaseTypeObj)))
1411   Возвращает nullptr
1416 Объявляет — UObject* ObjectInstance = PyUtil::NewObject(ObjectType, ObjectOuter, ObjectName, ObjectBaseType, TEXT("new_object"));
1417 Если (!ObjectInstance)
1420   Возвращает nullptr
1423 Возвращает PyConversion::Pythonize(ObjectInstance)
```

<a id="sym-314824"></a>

## PyCore::FindObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1426 · function

```
PyObject * PyCore::FindObject(PyObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST с фрагментами · строки 1426–1436

```
1428 Возвращает FindOrLoadObjectImpl(InSelf, InArgs, InKwds, TEXT("find_object"), [](UClass* ObjectType, UObject* ObjectOuter, const TCHAR* ObjectName) { UObject* Object = nullptr; Py_BEGIN_ALLOW_THREADS Object = ::StaticFindObject(ObjectType, ObjectOuter, ObjectName); Py_END_ALLOW_THREADS return Object; })
```

<a id="sym-314825"></a>

## PyCore::FindObject::__anon5abf056a0402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1429 · function

```
PyCore::FindObject::__anon5abf056a0402(UClass* ObjectType, UObject* ObjectOuter, const TCHAR* ObjectName)
```

Лямбда AST с фрагментами · строки 1429–1435

```
1428 Захват лямбды — []
1430 Объявляет — UObject* Object = nullptr;
1431 Объявляет — Py_BEGIN_ALLOW_THREADS Object = ::StaticFindObject(ObjectType, ObjectOuter, ObjectName);
1433 Объявляет — Py_END_ALLOW_THREADS return Object;
```

<a id="sym-314826"></a>

## PyCore::LoadObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1438 · function

```
PyObject * PyCore::LoadObject(PyObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST с фрагментами · строки 1438–1448

```
1440 Возвращает FindOrLoadObjectImpl(InSelf, InArgs, InKwds, TEXT("load_object"), [](UClass* ObjectType, UObject* ObjectOuter, const TCHAR* ObjectName) { UObject* Object = nullptr; Py_BEGIN_ALLOW_THREADS Object = ::StaticLoadObject(ObjectType, ObjectOuter, ObjectName); Py_END_ALLOW_THREADS return Object; })
```

<a id="sym-314827"></a>

## PyCore::LoadObject::__anon5abf056a0502

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1441 · function

```
PyCore::LoadObject::__anon5abf056a0502(UClass* ObjectType, UObject* ObjectOuter, const TCHAR* ObjectName)
```

Лямбда AST с фрагментами · строки 1441–1447

```
1440 Захват лямбды — []
1442 Объявляет — UObject* Object = nullptr;
1443 Объявляет — Py_BEGIN_ALLOW_THREADS Object = ::StaticLoadObject(ObjectType, ObjectOuter, ObjectName);
1445 Объявляет — Py_END_ALLOW_THREADS return Object;
```

<a id="sym-314828"></a>

## PyCore::LoadClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1450 · function

```
PyObject * PyCore::LoadClass(PyObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST с фрагментами · строки 1450–1492

```
1452 Объявляет — PyObject* PyOuterObj = nullptr;
1453 Объявляет — PyObject* PyNameObj = nullptr;
1454 Объявляет — PyObject* PyTypeObj = nullptr;
1456 Объявляет — static const char *ArgsKwdList[] = { "outer", "name", "type", nullptr };
1457 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO|O:load_class", (char**)ArgsKwdList, &PyOuterObj, &PyNameObj, &PyTypeObj))
1459   Возвращает nullptr
1462 Объявляет — UObject* ObjectOuter = nullptr;
1463 Если (!PyConversion::Nativize(PyOuterObj, ObjectOuter))
1465   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("load_class"), *FString::Printf(TEXT("Failed to convert 'outer' (%s) to 'Object'"), *PyUtil::GetFriendlyTypename(PyOuterObj)))
1466   Возвращает nullptr
1469 Объявляет — FString ObjectName;
1470 Если (!PyConversion::Nativize(PyNameObj, ObjectName))
1472   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("load_class"), *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'String'"), *PyUtil::GetFriendlyTypename(PyNameObj)))
1473   Возвращает nullptr
1476 Объявляет — UClass* ObjectType = nullptr;
1477 Если (PyTypeObj && !PyConversion::NativizeClass(PyTypeObj, ObjectType, nullptr))
1479   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("load_class"), *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Class'"), *PyUtil::GetFriendlyTypename(PyTypeObj)))
1480   Возвращает nullptr
1482 Если (!ObjectType)
1484   Записывает в ObjectType значение UObject::StaticClass()
1487 Объявляет — UClass* PotentialClass = nullptr;
1488 Объявляет — Py_BEGIN_ALLOW_THREADS PotentialClass = ::StaticLoadClass(ObjectType, ObjectOuter, *ObjectName);
1490 Объявляет — Py_END_ALLOW_THREADS return PyConversion::PythonizeClass(PotentialClass);
```

<a id="sym-314829"></a>

## PyCore::FindOrLoadAssetImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1494 · function

```
PyObject * PyCore::FindOrLoadAssetImpl(PyObject * InSelf,PyObject * InArgs,PyObject * InKwds,const TCHAR * InFuncName,const TFunctionRef<UObject * (UClass *,UObject *,const TCHAR *)> & InFunc)
```

AST · строки 1494–1555

```
1496 Объявляет — PyObject* PyNameObj = nullptr;
1497 Объявляет — PyObject* PyTypeObj = nullptr;
1498 Объявляет — PyObject* PyFollowRedirectorsObj = nullptr;
1500 Объявляет — static const char *ArgsKwdList[] = { "name", "type", "follow_redirectors", nullptr };
1501 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, TCHAR_TO_UTF8(*FString::Printf(TEXT("O|OO:%s"), InFuncName)), (char**)ArgsKwdList, &PyNameObj, &PyTypeObj, &PyFollowRedirectorsObj))
1503   Возвращает nullptr
1506 Объявляет — FString ObjectName;
1507 Если (!PyConversion::Nativize(PyNameObj, ObjectName))
1509   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InFuncName, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'String'"), *PyUtil::GetFriendlyTypename(PyNameObj)))
1510   Возвращает nullptr
1513 Объявляет — UClass* ObjectType = nullptr;
1514 Если (PyTypeObj && !PyConversion::NativizeClass(PyTypeObj, ObjectType, nullptr))
1516   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InFuncName, *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Class'"), *PyUtil::GetFriendlyTypename(PyTypeObj)))
1517   Возвращает nullptr
1519 Если (!ObjectType)
1521   Записывает в ObjectType значение UObject::StaticClass()
1524 Объявляет — bool bFollowRedirectors = true;
1525 Если (PyFollowRedirectorsObj && !PyConversion::Nativize(PyFollowRedirectorsObj, bFollowRedirectors))
1527   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InFuncName, *FString::Printf(TEXT("Failed to convert 'follow_redirectors' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyFollowRedirectorsObj)))
1528   Возвращает nullptr
1531 Объявляет — UObject* PotentialAsset = InFunc(UObject::StaticClass(), nullptr, *ObjectName);
1534 Если (UPackage* FoundPackage = Cast<UPackage>(PotentialAsset))
1536   Записывает в PotentialAsset значение InFunc(UObject::StaticClass(), FoundPackage, *FPackageName::GetShortName(FoundPackage))
1540 Если (bFollowRedirectors)
1542   Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(PotentialAsset))
1544     Записывает в PotentialAsset значение Redirector->DestinationObject
1549 Если (PotentialAsset && (!PotentialAsset->IsAsset() || !PotentialAsset->IsA(ObjectType)))
1551   Записывает в PotentialAsset значение nullptr
1554 Возвращает PyConversion::Pythonize(PotentialAsset)
```

<a id="sym-314830"></a>

## PyCore::FindAsset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1557 · function

```
PyObject * PyCore::FindAsset(PyObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST с фрагментами · строки 1557–1567

```
1559 Возвращает FindOrLoadAssetImpl(InSelf, InArgs, InKwds, TEXT("find_asset"), [](UClass* ObjectType, UObject* ObjectOuter, const TCHAR* ObjectName) { UObject* Object = nullptr; Py_BEGIN_ALLOW_THREADS Object = ::StaticFindObject(ObjectType, ObjectOuter, ObjectName); Py_END_ALLOW_THREADS return Object; })
```

<a id="sym-314831"></a>

## PyCore::FindAsset::__anon5abf056a0602

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1560 · function

```
PyCore::FindAsset::__anon5abf056a0602(UClass* ObjectType, UObject* ObjectOuter, const TCHAR* ObjectName)
```

Лямбда AST с фрагментами · строки 1560–1566

```
1559 Захват лямбды — []
1561 Объявляет — UObject* Object = nullptr;
1562 Объявляет — Py_BEGIN_ALLOW_THREADS Object = ::StaticFindObject(ObjectType, ObjectOuter, ObjectName);
1564 Объявляет — Py_END_ALLOW_THREADS return Object;
```

<a id="sym-314832"></a>

## PyCore::LoadAsset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1569 · function

```
PyObject * PyCore::LoadAsset(PyObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST с фрагментами · строки 1569–1579

```
1571 Возвращает FindOrLoadAssetImpl(InSelf, InArgs, InKwds, TEXT("load_asset"), [](UClass* ObjectType, UObject* ObjectOuter, const TCHAR* ObjectName) { UObject* Object = nullptr; Py_BEGIN_ALLOW_THREADS Object = ::StaticLoadObject(ObjectType, ObjectOuter, ObjectName); Py_END_ALLOW_THREADS return Object; })
```

<a id="sym-314833"></a>

## PyCore::LoadAsset::__anon5abf056a0702

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1572 · function

```
PyCore::LoadAsset::__anon5abf056a0702(UClass* ObjectType, UObject* ObjectOuter, const TCHAR* ObjectName)
```

Лямбда AST с фрагментами · строки 1572–1578

```
1571 Захват лямбды — []
1573 Объявляет — UObject* Object = nullptr;
1574 Объявляет — Py_BEGIN_ALLOW_THREADS Object = ::StaticLoadObject(ObjectType, ObjectOuter, ObjectName);
1576 Объявляет — Py_END_ALLOW_THREADS return Object;
```

<a id="sym-314834"></a>

## PyCore::FindOrLoadPackageImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1581 · function

```
PyObject * PyCore::FindOrLoadPackageImpl(PyObject * InSelf,PyObject * InArgs,const TCHAR * InFuncName,const TFunctionRef<UPackage * (const TCHAR *)> & InFunc)
```

AST · строки 1581–1598

```
1583 Объявляет — PyObject* PyNameObj = nullptr;
1585 Если (!PyArg_ParseTuple(InArgs, TCHAR_TO_UTF8(*FString::Printf(TEXT("O:%s"), InFuncName)), &PyNameObj))
1587   Возвращает nullptr
1590 Объявляет — FString PackageName;
1591 Если (!PyConversion::Nativize(PyNameObj, PackageName))
1593   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InFuncName, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'String'"), *PyUtil::GetFriendlyTypename(PyNameObj)))
1594   Возвращает nullptr
1597 Возвращает PyConversion::Pythonize(InFunc(*PackageName))
```

<a id="sym-314835"></a>

## PyCore::FindPackage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1600 · function

```
PyObject * PyCore::FindPackage(PyObject * InSelf,PyObject * InArgs)
```

AST с фрагментами · строки 1600–1610

```
1602 Возвращает FindOrLoadPackageImpl(InSelf, InArgs, TEXT("find_package"), [](const TCHAR* PackageName) { UPackage* Package = nullptr; Py_BEGIN_ALLOW_THREADS Package = ::FindPackage(nullptr, PackageName); Py_END_ALLOW_THREADS return Package; })
```

<a id="sym-314836"></a>

## PyCore::FindPackage::__anon5abf056a0802

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1603 · function

```
PyCore::FindPackage::__anon5abf056a0802(const TCHAR* PackageName)
```

Лямбда AST с фрагментами · строки 1603–1609

```
1602 Захват лямбды — []
1604 Объявляет — UPackage* Package = nullptr;
1605 Объявляет — Py_BEGIN_ALLOW_THREADS Package = ::FindPackage(nullptr, PackageName);
1607 Объявляет — Py_END_ALLOW_THREADS return Package;
```

<a id="sym-314837"></a>

## PyCore::LoadPackage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1612 · function

```
PyObject * PyCore::LoadPackage(PyObject * InSelf,PyObject * InArgs)
```

AST с фрагментами · строки 1612–1622

```
1614 Возвращает FindOrLoadPackageImpl(InSelf, InArgs, TEXT("load_package"), [](const TCHAR* PackageName) { UPackage* Package = nullptr; Py_BEGIN_ALLOW_THREADS Package = ::LoadPackage(nullptr, PackageName, LOAD_None); Py_END_ALLOW_THREADS return Package; })
```

<a id="sym-314838"></a>

## PyCore::LoadPackage::__anon5abf056a0902

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1615 · function

```
PyCore::LoadPackage::__anon5abf056a0902(const TCHAR* PackageName)
```

Лямбда AST с фрагментами · строки 1615–1621

```
1614 Захват лямбды — []
1616 Объявляет — UPackage* Package = nullptr;
1617 Объявляет — Py_BEGIN_ALLOW_THREADS Package = ::LoadPackage(nullptr, PackageName, LOAD_None);
1619 Объявляет — Py_END_ALLOW_THREADS return Package;
```

<a id="sym-314839"></a>

## PyCore::GetDefaultObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1624 · function

```
PyObject * PyCore::GetDefaultObject(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1624–1640

```
1626 Объявляет — PyObject* PyObj = nullptr;
1627 Если (!PyArg_ParseTuple(InArgs, "O:get_default_object", &PyObj))
1629   Возвращает nullptr
1632 Объявляет — UClass* Class = nullptr;
1633 Если (!PyConversion::NativizeClass(PyObj, Class, nullptr))
1635   Возвращает nullptr
1638 Объявляет — UObject* CDO = Class ? ::GetMutableDefault<UObject>(Class) : nullptr;
1639 Возвращает PyConversion::Pythonize(CDO)
```

<a id="sym-314840"></a>

## PyCore::PurgeObjectReferences

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1642 · function

```
PyObject * PyCore::PurgeObjectReferences(PyObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1642–1670

```
1644 Объявляет — PyObject* PyObj = nullptr;
1645 Объявляет — PyObject* PyIncludeInnersObj = nullptr;
1647 Объявляет — static const char *ArgsKwdList[] = { "obj", "include_inners", nullptr };
1648 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:purge_object_references", (char**)ArgsKwdList, &PyObj, &PyIncludeInnersObj))
1650   Возвращает nullptr
1653 Объявляет — UObject* Object = nullptr;
1654 Если (!PyConversion::Nativize(PyObj, Object))
1656   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("purge_object_references"), *FString::Printf(TEXT("Failed to convert 'obj' (%s) to 'Object'"), *PyUtil::GetFriendlyTypename(PyObj)))
1657   Возвращает nullptr
1660 Объявляет — bool bIncludeInners = true;
1661 Если (PyIncludeInnersObj && !PyConversion::Nativize(PyIncludeInnersObj, bIncludeInners))
1663   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("purge_object_references"), *FString::Printf(TEXT("Failed to convert 'include_inners' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyIncludeInnersObj)))
1664   Возвращает nullptr
1667 Вызывает FPyReferenceCollector::Get().PurgeUnrealObjectReferences(Object, bIncludeInners)
1669 Операция — Py_RETURN_NONE
```

<a id="sym-314841"></a>

## PyCore::GenerateClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1672 · function

```
PyObject * PyCore::GenerateClass(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1672–1702

```
1674 Объявляет — PyObject* PyObj = nullptr;
1675 Если (!PyArg_ParseTuple(InArgs, "O:generate_class", &PyObj))
1677   Возвращает nullptr
1679 Вызывает check(PyObj)
1681 Если (!PyType_Check(PyObj))
1683   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("generate_class"), *FString::Printf(TEXT("Parameter must be a 'type' not '%s'"), *PyUtil::GetFriendlyTypename(PyObj)))
1684   Возвращает nullptr
1687 Объявляет — PyTypeObject* PyType = (PyTypeObject*)PyObj;
1688 Если (!PyType_IsSubtype(PyType, &PyWrapperObjectType))
1690   Вызывает PyUtil::SetPythonError(PyExc_Exception, TEXT("generate_class"), *FString::Printf(TEXT("Type '%s' does not derive from an Unreal class type"), *PyUtil::GetFriendlyTypename(PyType)))
1691   Возвращает nullptr
1695 Если (!FPyWrapperObjectMetaData::GetMetaData(PyType) && !UPythonGeneratedClass::GenerateClass(PyType))
1697   Вызывает PyUtil::SetPythonError(PyExc_Exception, TEXT("generate_class"), *FString::Printf(TEXT("Failed to generate an Unreal class for the Python type '%s'"), *PyUtil::GetFriendlyTypename(PyType)))
1698   Возвращает nullptr
1701 Операция — Py_RETURN_NONE
```

<a id="sym-314842"></a>

## PyCore::GenerateStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1704 · function

```
PyObject * PyCore::GenerateStruct(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1704–1734

```
1706 Объявляет — PyObject* PyObj = nullptr;
1707 Если (!PyArg_ParseTuple(InArgs, "O:generate_struct", &PyObj))
1709   Возвращает nullptr
1711 Вызывает check(PyObj)
1713 Если (!PyType_Check(PyObj))
1715   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("generate_struct"), *FString::Printf(TEXT("Parameter must be a 'type' not '%s'"), *PyUtil::GetFriendlyTypename(PyObj)))
1716   Возвращает nullptr
1719 Объявляет — PyTypeObject* PyType = (PyTypeObject*)PyObj;
1720 Если (!PyType_IsSubtype(PyType, &PyWrapperStructType))
1722   Вызывает PyUtil::SetPythonError(PyExc_Exception, TEXT("generate_struct"), *FString::Printf(TEXT("Type '%s' does not derive from an Unreal struct type"), *PyUtil::GetFriendlyTypename(PyType)))
1723   Возвращает nullptr
1727 Если (!FPyWrapperStructMetaData::GetMetaData(PyType) && !UPythonGeneratedStruct::GenerateStruct(PyType))
1729   Вызывает PyUtil::SetPythonError(PyExc_Exception, TEXT("generate_struct"), *FString::Printf(TEXT("Failed to generate an Unreal struct for the Python type '%s'"), *PyUtil::GetFriendlyTypename(PyType)))
1730   Возвращает nullptr
1733 Операция — Py_RETURN_NONE
```

<a id="sym-314843"></a>

## PyCore::GenerateEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1736 · function

```
PyObject * PyCore::GenerateEnum(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1736–1766

```
1738 Объявляет — PyObject* PyObj = nullptr;
1739 Если (!PyArg_ParseTuple(InArgs, "O:generate_enum", &PyObj))
1741   Возвращает nullptr
1743 Вызывает check(PyObj)
1745 Если (!PyType_Check(PyObj))
1747   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("generate_enum"), *FString::Printf(TEXT("Parameter must be a 'type' not '%s'"), *PyUtil::GetFriendlyTypename(PyObj)))
1748   Возвращает nullptr
1751 Объявляет — PyTypeObject* PyType = (PyTypeObject*)PyObj;
1752 Если (!PyType_IsSubtype(PyType, &PyWrapperEnumType))
1754   Вызывает PyUtil::SetPythonError(PyExc_Exception, TEXT("generate_enum"), *FString::Printf(TEXT("Type '%s' does not derive from the Unreal enum type"), *PyUtil::GetFriendlyTypename(PyType)))
1755   Возвращает nullptr
1759 Если (!FPyWrapperEnumMetaData::GetMetaData(PyType) && !UPythonGeneratedEnum::GenerateEnum(PyType))
1761   Вызывает PyUtil::SetPythonError(PyExc_Exception, TEXT("generate_enum"), *FString::Printf(TEXT("Failed to generate an Unreal enum for the Python type '%s'"), *PyUtil::GetFriendlyTypename(PyType)))
1762   Возвращает nullptr
1765 Операция — Py_RETURN_NONE
```

<a id="sym-314844"></a>

## PyCore::FlushGeneratedTypeReinstancing

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1768 · function

```
PyObject * PyCore::FlushGeneratedTypeReinstancing(PyObject * InSelf)
```

AST с фрагментами · строки 1768–1775

```
1770 Объявляет — Py_BEGIN_ALLOW_THREADS FPyWrapperTypeReinstancer::Get().ProcessPending();
1772 Объявляет — Py_END_ALLOW_THREADS Py_RETURN_NONE;
```

<a id="sym-314845"></a>

## PyCore::CollectGarbage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1777 · function

```
PyObject * PyCore::CollectGarbage(PyObject * InSelf)
```

AST · строки 1777–1784

```
1779 Вызывает Py_BEGIN_ALLOW_THREADS ::CollectGarbage(IsRunningCommandlet() ? RF_NoFlags : GARBAGE_COLLECTION_KEEPFLAGS)
1781 Объявляет — Py_END_ALLOW_THREADS Py_RETURN_NONE;
```

<a id="sym-314846"></a>

## PyCore::GetTypeFromClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1786 · function

```
PyObject * PyCore::GetTypeFromClass(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1786–1805

```
1788 Объявляет — PyObject* PyObj = nullptr;
1789 Если (!PyArg_ParseTuple(InArgs, "O:get_type_from_class", &PyObj))
1791   Возвращает nullptr
1793 Вызывает check(PyObj)
1795 Объявляет — UClass* Class = nullptr;
1796 Если (!PyConversion::NativizeClass(PyObj, Class, nullptr))
1798   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("get_type_from_class"), *FString::Printf(TEXT("Parameter must be a 'Class' not '%s'"), *PyUtil::GetFriendlyTypename(PyObj)))
1799   Возвращает nullptr
1802 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedClassType(Class);
1803 Вызывает Py_INCREF(PyType)
1804 Возвращает (PyObject*)PyType
```

<a id="sym-314847"></a>

## PyCore::GetTypeFromStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1807 · function

```
PyObject * PyCore::GetTypeFromStruct(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1807–1826

```
1809 Объявляет — PyObject* PyObj = nullptr;
1810 Если (!PyArg_ParseTuple(InArgs, "O:get_type_from_struct", &PyObj))
1812   Возвращает nullptr
1814 Вызывает check(PyObj)
1816 Объявляет — UScriptStruct* Struct = nullptr;
1817 Если (!PyConversion::NativizeStruct(PyObj, Struct, nullptr))
1819   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("get_type_from_struct"), *FString::Printf(TEXT("Parameter must be a 'Struct' not '%s'"), *PyUtil::GetFriendlyTypename(PyObj)))
1820   Возвращает nullptr
1823 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedStructType(Struct);
1824 Вызывает Py_INCREF(PyType)
1825 Возвращает (PyObject*)PyType
```

<a id="sym-314848"></a>

## PyCore::GetTypeFromEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1828 · function

```
PyObject * PyCore::GetTypeFromEnum(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1828–1847

```
1830 Объявляет — PyObject* PyObj = nullptr;
1831 Если (!PyArg_ParseTuple(InArgs, "O:get_type_from_enum", &PyObj))
1833   Возвращает nullptr
1835 Вызывает check(PyObj)
1837 Объявляет — UEnum* Enum = nullptr;
1838 Если (!PyConversion::Nativize(PyObj, Enum))
1840   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("get_type_from_enum"), *FString::Printf(TEXT("Parameter must be a 'Enum' not '%s'"), *PyUtil::GetFriendlyTypename(PyObj)))
1841   Возвращает nullptr
1844 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedEnumType(Enum);
1845 Вызывает Py_INCREF(PyType)
1846 Возвращает (PyObject*)PyType
```

<a id="sym-314849"></a>

## PyCore::CreateLocalizedText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1849 · function

```
PyObject * PyCore::CreateLocalizedText(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1849–1878

```
1851 Объявляет — PyObject* PyNamespaceObj = nullptr;
1852 Объявляет — PyObject* PyKeyObj = nullptr;
1853 Объявляет — PyObject* PySourceObj = nullptr;
1854 Если (!PyArg_ParseTuple(InArgs, "OOO:NSLOCTEXT", &PyNamespaceObj, &PyKeyObj, &PySourceObj))
1856   Возвращает nullptr
1859 Объявляет — FString Namespace;
1860 Если (!PyConversion::Nativize(PyNamespaceObj, Namespace))
1862   Возвращает nullptr
1865 Объявляет — FString Key;
1866 Если (!PyConversion::Nativize(PyKeyObj, Key))
1868   Возвращает nullptr
1871 Объявляет — FString Source;
1872 Если (!PyConversion::Nativize(PySourceObj, Source))
1874   Возвращает nullptr
1877 Возвращает PyConversion::Pythonize(FText::AsLocalizable_Advanced(Namespace, Key, MoveTemp(Source)))
```

<a id="sym-314850"></a>

## PyCore::CreateLocalizedTextFromStringTable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1880 · function

```
PyObject * PyCore::CreateLocalizedTextFromStringTable(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1880–1902

```
1882 Объявляет — PyObject* PyIdObj = nullptr;
1883 Объявляет — PyObject* PyKeyObj = nullptr;
1884 Если (!PyArg_ParseTuple(InArgs, "OO:LOCTABLE", &PyIdObj, &PyKeyObj))
1886   Возвращает nullptr
1889 Объявляет — FName Id;
1890 Если (!PyConversion::Nativize(PyIdObj, Id))
1892   Возвращает nullptr
1895 Объявляет — FString Key;
1896 Если (!PyConversion::Nativize(PyKeyObj, Key))
1898   Возвращает nullptr
1901 Возвращает PyConversion::Pythonize(FText::FromStringTable(Id, Key))
```

<a id="sym-314851"></a>

## PyCore::IsEditor

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1904 · function

```
PyObject * PyCore::IsEditor()
```

Возвращает результат PyConversion::Pythonize с аргументами GIsEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1904–1907

```
1906 Возвращает PyConversion::Pythonize(GIsEditor)
```

<a id="sym-314852"></a>

## PyCore::GetInterpreterExecutablePath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1909 · function

```
PyObject * PyCore::GetInterpreterExecutablePath()
```

AST · строки 1909–1913

```
1911 Объявляет — const FString PythonPath = PyUtil::GetInterpreterExecutablePath();
1912 Возвращает PyConversion::Pythonize(PythonPath)
```

<a id="sym-314853"></a>

## PyCore::CreatePythonObjectHandle

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1915 · function

```
PyObject * PyCore::CreatePythonObjectHandle(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1915–1925

```
1917 Объявляет — PyObject* PyObj = nullptr;
1918 Если (!PyArg_ParseTuple(InArgs, "O:create_python_object_handle", &PyObj))
1920   Возвращает nullptr
1923 Объявляет — UPythonObjectHandle* Handle = UPythonObjectHandle::Create(PyObj);
1924 Возвращает PyConversion::Pythonize(Handle)
```

<a id="sym-314854"></a>

## PyCore::ResolvePythonObjectHandle

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1927 · function

```
PyObject * PyCore::ResolvePythonObjectHandle(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1927–1951

```
1929 Объявляет — PyObject* PyHandle = nullptr;
1930 Если (!PyArg_ParseTuple(InArgs, "O:resolve_python_object_handle", &PyHandle))
1932   Возвращает nullptr
1934 Вызывает check(PyHandle)
1936 Объявляет — UPythonObjectHandle* Handle = nullptr;
1937 Если (!PyConversion::Nativize(PyHandle, Handle))
1939   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("resolve_python_object_handle"), *FString::Printf(TEXT("Parameter must be a 'PythonObjectHandle' not '%s'"), *PyUtil::GetFriendlyTypename(PyHandle)))
1940   Возвращает nullptr
1943 Если (Handle)
1945   Объявляет — PyObject* PyObj = Handle->Resolve();
1946   Вызывает Py_INCREF(PyObj)
1947   Возвращает PyObj
1950 Операция — Py_RETURN_NONE
```

<a id="sym-314855"></a>

## PyCore::DestroyPythonObjectHandle

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1953 · function

```
PyObject * PyCore::DestroyPythonObjectHandle(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1953–1975

```
1955 Объявляет — PyObject* PyHandle = nullptr;
1956 Если (!PyArg_ParseTuple(InArgs, "O:destroy_python_object_handle", &PyHandle))
1958   Возвращает nullptr
1960 Вызывает check(PyHandle)
1962 Объявляет — UPythonObjectHandle* Handle = nullptr;
1963 Если (!PyConversion::Nativize(PyHandle, Handle))
1965   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("destroy_python_object_handle"), *FString::Printf(TEXT("Parameter must be a 'PythonObjectHandle' not '%s'"), *PyUtil::GetFriendlyTypename(PyHandle)))
1966   Возвращает nullptr
1969 Если (Handle)
1971   Вызывает Handle->ReleasePythonResources()
1974 Операция — Py_RETURN_NONE
```

<a id="sym-314856"></a>

## PyCore::RegisterPythonShutdownCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1977 · function

```
PyObject * PyCore::RegisterPythonShutdownCallback(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1977–1996

```
1979 Объявляет — PyObject* PyObj = nullptr;
1980 Если (!PyArg_ParseTuple(InArgs, "O:register_python_shutdown_callback", &PyObj))
1982   Возвращает nullptr
1984 Вызывает check(PyObj)
1986 Объявляет — FDelegateHandle PythonShutdownDelegateHandle = FPythonScriptPlugin::Get()->OnPythonShutdown().AddLambda([PyCallable = FPyAutoGILPtr(FPyObjectPtr::NewReference(PyObj))]() mutable { FPyObjectPtr Result = FPyObjectPtr::StealReference(PyObject_CallObject(PyCallable.Get().GetPtr(), nullptr)); if (!Result) { PyUtil::LogPythonError(); } });
1995 Возвращает (PyObject*)FPyDelegateHandle::CreateInstance(PythonShutdownDelegateHandle)
```

<a id="sym-314857"></a>

## PyCore::RegisterPythonShutdownCallback::__anon5abf056a0a02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1987 · function

```
PyCore::RegisterPythonShutdownCallback::__anon5abf056a0a02()
```

Лямбда AST · строки 1987–1993

```
1986 Захват лямбды — [PyCallable = FPyAutoGILPtr(FPyObjectPtr::NewReference(PyObj))]
1988 Объявляет — FPyObjectPtr Result = FPyObjectPtr::StealReference(PyObject_CallObject(PyCallable.Get().GetPtr(), nullptr));
1989 Если (!Result)
1991   Вызывает PyUtil::LogPythonError()
```

<a id="sym-314858"></a>

## PyCore::UnregisterPythonShutdownCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 1998 · function

```
PyObject * PyCore::UnregisterPythonShutdownCallback(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 1998–2020

```
2000 Объявляет — PyObject* PyObj = nullptr;
2001 Если (!PyArg_ParseTuple(InArgs, "O:unregister_python_shutdown_callback", &PyObj))
2003   Возвращает nullptr
2005 Вызывает check(PyObj)
2007 Объявляет — FPyDelegateHandlePtr PythonEventDelegateHandle = FPyDelegateHandlePtr::StealReference(FPyDelegateHandle::CastPyObject(PyObj));
2008 Если (!PythonEventDelegateHandle)
2010   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("unregister_python_shutdown_callback"), *FString::Printf(TEXT("Failed to convert argument '%s' to '_DelegateHandle'"), *PyUtil::GetFriendlyTypename(PyObj)))
2011   Возвращает nullptr
2014 Если (PythonEventDelegateHandle->Value.IsValid())
2016   Вызывает FPythonScriptPlugin::Get()->OnPythonShutdown().Remove(PythonEventDelegateHandle->Value)
2019 Операция — Py_RETURN_NONE
```

<a id="sym-314859"></a>

## PyCore::RegisterTickerCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 2022 · function

```
PyObject * PyCore::RegisterTickerCallback(PyObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 2022–2042

```
2024 Объявляет — PyObject* PyCallableObj = nullptr;
2025 Объявляет — PyObject* PyDelayObj = nullptr;
2027 Объявляет — static const char* ArgsKwdList[] = { "callable", "delay", nullptr };
2028 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:register_ticker_callback", (char**)ArgsKwdList, &PyCallableObj, &PyDelayObj))
2030   Возвращает nullptr
2032 Вызывает check(PyCallableObj)
2034 Объявляет — float Delay = 0.0f;
2035 Если (PyDelayObj && !PyConversion::Nativize(PyDelayObj, Delay))
2037   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("register_ticker_callback"), *FString::Printf(TEXT("Failed to convert 'delay' (%s) to 'float'"), *PyUtil::GetFriendlyTypename(PyDelayObj)))
2038   Возвращает nullptr
2041 Возвращает (PyObject*)PyCoreUtil::RegisterTickerCallback(Delay, PyCallableObj)
```

<a id="sym-314860"></a>

## PyCore::UnregisterTickerCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 2044 · function

```
PyObject * PyCore::UnregisterTickerCallback(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 2044–2060

```
2046 Объявляет — PyObject* PyCallableObj = nullptr;
2047 Если (!PyArg_ParseTuple(InArgs, "O:unregister_ticker_callback", &PyCallableObj))
2049   Возвращает nullptr
2051 Вызывает check(PyCallableObj)
2053 Если (!PyCoreUtil::UnregisterTickerCallback(PyCallableObj))
2055   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("unregister_ticker_callback"), *FString::Printf(TEXT("Failed to convert argument '%s' to '_TickerDelegateHandle'"), *PyUtil::GetFriendlyTypename(PyCallableObj)))
2056   Возвращает nullptr
2059 Операция — Py_RETURN_NONE
```

<a id="sym-314861"></a>

## PyCore::InitializeModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 2104 · function

```
void PyCore::InitializeModule()
```

AST · строки 2104–2172

```
2106 Вызывает GetPythonTypeContainerSingleton().Reset(::NewObject<UPackage>(nullptr, TEXT("/Engine/PythonTypes"), RF_Public | RF_Transient))
2107 Вызывает GetPythonTypeContainerSingleton()->SetPackageFlags(PKG_ContainsScript)
2109 Объявляет — PyGenUtil::FNativePythonModule NativePythonModule;
2110 Записывает в NativePythonModule.PyModuleMethods значение PyCoreMethods
2112 Записывает в NativePythonModule.PyModule значение PyImport_AddModule("_unreal_core")
2113 Вызывает PyModule_AddFunctions(NativePythonModule.PyModule, PyCoreMethods)
2114 Вызывает PyType_Ready(&PyDelegateHandleType)
2115 Вызывает PyType_Ready(&PyTickerDelegateHandleType)
2117 Если (PyType_Ready(&PyScopedSlowTaskType) == 0)
2119   Вызывает NativePythonModule.AddType(&PyScopedSlowTaskType)
2122 Если (PyType_Ready(&PyObjectIteratorType) == 0)
2124   Вызывает NativePythonModule.AddType(&PyObjectIteratorType)
2127 Если (PyType_Ready(&PyClassIteratorType) == 0)
2129   Вызывает NativePythonModule.AddType(&PyClassIteratorType)
2132 Если (PyType_Ready(&PyStructIteratorType) == 0)
2134   Вызывает NativePythonModule.AddType(&PyStructIteratorType)
2137 Если (PyType_Ready(&PyTypeIteratorType) == 0)
2139   Вызывает NativePythonModule.AddType(&PyTypeIteratorType)
2142 Если (PyType_Ready(&PyUValueDefType) == 0)
2144   Вызывает NativePythonModule.AddType(&PyUValueDefType)
2147 Если (PyType_Ready(&PyFPropertyDefType) == 0)
2149   Вызывает NativePythonModule.AddType(&PyFPropertyDefType)
2152 Если (PyType_Ready(&PyUFunctionDefType) == 0)
2154   Вызывает NativePythonModule.AddType(&PyUFunctionDefType)
2157 Вызывает InitializePyWrapperBase(NativePythonModule)
2158 Вызывает InitializePyWrapperEnum(NativePythonModule)
2159 Вызывает InitializePyWrapperObject(NativePythonModule)
2160 Вызывает InitializePyWrapperStruct(NativePythonModule)
2161 Вызывает InitializePyWrapperDelegate(NativePythonModule)
2162 Вызывает InitializePyWrapperName(NativePythonModule)
2163 Вызывает InitializePyWrapperText(NativePythonModule)
2164 Вызывает InitializePyWrapperArray(NativePythonModule)
2165 Вызывает InitializePyWrapperFixedArray(NativePythonModule)
2166 Вызывает InitializePyWrapperSet(NativePythonModule)
2167 Вызывает InitializePyWrapperMap(NativePythonModule)
2168 Вызывает InitializePyWrapperFieldPath(NativePythonModule)
2169 Вызывает InitializePyWrapperMath(NativePythonModule)
2171 Вызывает FPyWrapperTypeRegistry::Get().RegisterNativePythonModule(MoveTemp(NativePythonModule))
```

<a id="sym-314862"></a>

## PyCore::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 2174 · function

```
void PyCore::ShutdownModule()
```

AST · строки 2174–2189

```
2176 Вызывает PyCoreUtil::ClearTickerCallbacks()
2177 Если (GetPythonTypeContainerSingleton().IsValid())
2179   Объявляет — UObject* PythonTypesPackage = GetPythonTypeContainerSingleton().Get();
2180   Вызывает PythonTypesPackage->Rename(TEXT("PythonTypes_Garbage"), nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
2181   Вызывает PythonTypesPackage->MarkAsGarbage()
2182   Если (PythonTypesPackage->IsRooted())
2184     Вызывает PythonTypesPackage->RemoveFromRoot()
2186   Вызывает PythonTypesPackage->ClearFlags(RF_Public | RF_Standalone)
2187   Вызывает GetPythonTypeContainerSingleton().Reset()
```

<a id="sym-314863"></a>

## PyCore::GetPythonLogCapture

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.cpp, строка 2191 · function

```
FPythonLogCapture & PyCore::GetPythonLogCapture()
```

Границы Ctags · строки 2191–2195

```
2193 Объявляет — static FPythonLogCapture PythonLogCapture;
2194 Возвращает PythonLogCapture
```

<a id="sym-314864"></a>

## GetPythonTypeContainer

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 22 · prototype

```
UObject * GetPythonTypeContainer()
```

[Разбор связанной реализации](symbols-0315.md#sym-314744)

Комментарий исходника

```
Get the object that Python created types should be outered to
```

<a id="sym-314865"></a>

## CreatePythonTypeLegacyRedirector

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 32 · prototype

```
UObjectRedirector * CreatePythonTypeLegacyRedirector(const FString & ShortName,const FTopLevelAssetPath & GeneratedPathName)
```

[Разбор связанной реализации](symbols-0315.md#sym-314745)

Комментарий исходника

```
Create a redirector for a Python type, if needed.
This is for backwards compatability, as all types were historically generated under GetPythonTypeContainer() using their short name.
@note The caller must set DestinationObject to point at the generated type.

@param ShortName			The short name of the Python generated type.
@param GeneratedPathName The path name that the Python generated type will actually use.
```

<a id="sym-314866"></a>

## FPyDelegateHandle::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 70 · prototype

```
FPyDelegateHandle * FPyDelegateHandle::CreateInstance(const FDelegateHandle & InValue)
```

[Разбор связанной реализации](symbols-0315.md#sym-314746)

Комментарий исходника

```
Create and initialize a new wrapper instance from the given native instance
```

<a id="sym-314867"></a>

## FPyDelegateHandle::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 73 · prototype

```
FPyDelegateHandle * FPyDelegateHandle::CastPyObject(PyObject * InPyObject)
```

[Разбор связанной реализации](symbols-0315.md#sym-314747)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-314868"></a>

## FPyTickerDelegateHandle::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 82 · prototype

```
FPyTickerDelegateHandle * FPyTickerDelegateHandle::CreateInstance(const FTSTicker::FDelegateHandle & InValue)
```

[Разбор связанной реализации](symbols-0315.md#sym-314748)

Комментарий исходника

```
Create and initialize a new wrapper instance from the given native instance
```

<a id="sym-314869"></a>

## FPyTickerDelegateHandle::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 85 · prototype

```
FPyTickerDelegateHandle * FPyTickerDelegateHandle::CastPyObject(PyObject * InPyObject)
```

[Разбор связанной реализации](symbols-0315.md#sym-314749)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-314870"></a>

## FPyScopedSlowTask::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 98 · prototype

```
FPyScopedSlowTask * FPyScopedSlowTask::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0315.md#sym-314750)

Комментарий исходника

```
New this instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-314871"></a>

## FPyScopedSlowTask::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 101 · prototype

```
void FPyScopedSlowTask::Free(FPyScopedSlowTask * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314751)

Комментарий исходника

```
Free this instance (called via tp_dealloc for Python)
```

<a id="sym-314872"></a>

## FPyScopedSlowTask::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 104 · prototype

```
int FPyScopedSlowTask::Init(FPyScopedSlowTask * InSelf,const float InAmountOfWork,const FText & InDefaultMessage,const bool InEnabled)
```

[Разбор связанной реализации](symbols-0315.md#sym-314752)

Комментарий исходника

```
Initialize this instance (called via tp_init for Python, or directly in C++)
```

<a id="sym-314873"></a>

## FPyScopedSlowTask::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 107 · prototype

```
void FPyScopedSlowTask::Deinit(FPyScopedSlowTask * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314753)

Комментарий исходника

```
Deinitialize this instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-314874"></a>

## FPyScopedSlowTask::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 110 · prototype

```
bool FPyScopedSlowTask::ValidateInternalState(FPyScopedSlowTask * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314754)

Комментарий исходника

```
Called to validate the internal state of this instance prior to operating on it (should be called by all functions that expect to operate on an initialized type; will set an error state on failure)
```

<a id="sym-314875"></a>

## TPyObjectIterator::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 127 · function

```
SelfType * TPyObjectIterator::New(PyTypeObject * InType)
```

AST · строки 127–136

```
129 Объявляет — SelfType* Self = (SelfType*)InType->tp_alloc(InType, 0);
130 Если (Self)
132   Записывает в Self->Iterator значение nullptr
133   Записывает в Self->IteratorFilter значение nullptr
135 Возвращает Self
```

<a id="sym-314876"></a>

## TPyObjectIterator::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 139 · function

```
void TPyObjectIterator::Free(SelfType * InSelf)
```

AST · строки 139–143

```
141 Вызывает Deinit(InSelf)
142 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-314877"></a>

## TPyObjectIterator::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 146 · function

```
int TPyObjectIterator::Init(SelfType * InSelf,UClass * InClass,ObjectType * InIteratorFilter)
```

AST · строки 146–160

```
148 Вызывает Deinit(InSelf)
150 Записывает в InSelf->Iterator значение new FPersistentThreadSafeObjectIterator(InClass)
151 Записывает в InSelf->IteratorFilter значение InIteratorFilter
153 Объявляет — FPersistentThreadSafeObjectIterator& Iter = *InSelf->Iterator;
154 Цикл с условием — while (*Iter && !SelfType::PassesFilter(InSelf))
156   Операция — ++Iter
159 Возвращает 0
```

<a id="sym-314878"></a>

## TPyObjectIterator::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 163 · function

```
void TPyObjectIterator::Deinit(SelfType * InSelf)
```

AST · строки 163–169

```
165 Операция — delete InSelf->Iterator
166 Записывает в InSelf->Iterator значение nullptr
168 Записывает в InSelf->IteratorFilter значение nullptr
```

<a id="sym-314879"></a>

## TPyObjectIterator::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 172 · function

```
bool TPyObjectIterator::ValidateInternalState(SelfType * InSelf)
```

AST · строки 172–181

```
174 Если (!InSelf->Iterator)
176   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - Iterator is null!"))
177   Возвращает false
180 Возвращает true
```

<a id="sym-314880"></a>

## TPyObjectIterator::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 184 · function

```
SelfType * TPyObjectIterator::GetIter(SelfType * InSelf)
```

AST · строки 184–188

```
186 Вызывает Py_INCREF(InSelf)
187 Возвращает InSelf
```

<a id="sym-314881"></a>

## TPyObjectIterator::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 191 · function

```
PyObject * TPyObjectIterator::IterNext(SelfType * InSelf)
```

AST · строки 191–212

```
193 Если (!ValidateInternalState(InSelf))
195   Возвращает nullptr
198 Объявляет — FPersistentThreadSafeObjectIterator& Iter = *InSelf->Iterator;
199 Если (*Iter)
201   Объявляет — PyObject* PyIterObj = SelfType::GetIterValue(InSelf);
202   Тело цикла — do
204     Операция — ++Iter
202   Условие продолжения — (*Iter && !SelfType::PassesFilter(InSelf))
207   Возвращает PyIterObj
210 Вызывает PyErr_SetObject(PyExc_StopIteration, Py_None)
211 Возвращает nullptr
```

<a id="sym-314882"></a>

## TPyObjectIterator::GetIterValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 215 · function

```
PyObject * TPyObjectIterator::GetIterValue(SelfType * InSelf)
```

AST · строки 215–219

```
217 Объявляет — FPersistentThreadSafeObjectIterator& Iter = *InSelf->Iterator;
218 Возвращает PyConversion::Pythonize(*Iter)
```

<a id="sym-314883"></a>

## TPyObjectIterator::PassesFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 222 · function

```
bool TPyObjectIterator::PassesFilter(SelfType * InSelf)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 222–225

```
224 Возвращает true
```

<a id="sym-314884"></a>

## FPyClassIterator::PassesFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 240 · prototype

```
bool FPyClassIterator::PassesFilter(FPyClassIterator * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314756)

Комментарий исходника

```
True if the current iterator value passes the filter
```

<a id="sym-314885"></a>

## FPyClassIterator::ExtractFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 243 · prototype

```
UClass * FPyClassIterator::ExtractFilter(FPyClassIterator * InSelf,PyObject * InPyFilter)
```

[Разбор связанной реализации](symbols-0315.md#sym-314757)

Комментарий исходника

```
Extract the filter from the given Python object
```

<a id="sym-314886"></a>

## FPyStructIterator::PassesFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 252 · prototype

```
bool FPyStructIterator::PassesFilter(FPyStructIterator * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314758)

Комментарий исходника

```
True if the current iterator value passes the filter
```

<a id="sym-314887"></a>

## FPyStructIterator::ExtractFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 255 · prototype

```
UScriptStruct * FPyStructIterator::ExtractFilter(FPyStructIterator * InSelf,PyObject * InPyFilter)
```

[Разбор связанной реализации](symbols-0315.md#sym-314759)

Комментарий исходника

```
Extract the filter from the given Python object
```

<a id="sym-314888"></a>

## FPyTypeIterator::GetIterValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 264 · prototype

```
PyObject * FPyTypeIterator::GetIterValue(FPyTypeIterator * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314760)

Комментарий исходника

```
Convert the current iterator value to a Python object
```

<a id="sym-314889"></a>

## FPyTypeIterator::PassesFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 267 · prototype

```
bool FPyTypeIterator::PassesFilter(FPyTypeIterator * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314761)

Комментарий исходника

```
True if the current iterator value passes the filter
```

<a id="sym-314890"></a>

## FPyTypeIterator::ExtractFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 270 · prototype

```
UStruct * FPyTypeIterator::ExtractFilter(FPyTypeIterator * InSelf,PyObject * InPyFilter)
```

[Разбор связанной реализации](symbols-0315.md#sym-314762)

Комментарий исходника

```
Extract the filter from the given Python object
```

<a id="sym-314891"></a>

## FPyUValueDef::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 286 · prototype

```
FPyUValueDef * FPyUValueDef::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0315.md#sym-314763)

Комментарий исходника

```
New this instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-314892"></a>

## FPyUValueDef::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 289 · prototype

```
void FPyUValueDef::Free(FPyUValueDef * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314764)

Комментарий исходника

```
Free this instance (called via tp_dealloc for Python)
```

<a id="sym-314893"></a>

## FPyUValueDef::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 292 · prototype

```
int FPyUValueDef::Init(FPyUValueDef * InSelf,PyObject * InValue,PyObject * InMetaData)
```

[Разбор связанной реализации](symbols-0315.md#sym-314765)

Комментарий исходника

```
Initialize this instance (called via tp_init for Python, or directly in C++)
```

<a id="sym-314894"></a>

## FPyUValueDef::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 295 · prototype

```
void FPyUValueDef::Deinit(FPyUValueDef * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314766)

Комментарий исходника

```
Deinitialize this instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-314895"></a>

## FPyUValueDef::ApplyMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 298 · prototype

```
void FPyUValueDef::ApplyMetaData(FPyUValueDef * InSelf,const TFunctionRef<void (const FString &,const FString &)> & InPredicate)
```

[Разбор связанной реализации](symbols-0315.md#sym-314767)

Комментарий исходника

```
Apply the meta-data on this instance via the given predicate
```

<a id="sym-314896"></a>

## FPyFPropertyDef::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 320 · prototype

```
FPyFPropertyDef * FPyFPropertyDef::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0315.md#sym-314768)

Комментарий исходника

```
New this instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-314897"></a>

## FPyFPropertyDef::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 323 · prototype

```
void FPyFPropertyDef::Free(FPyFPropertyDef * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314769)

Комментарий исходника

```
Free this instance (called via tp_dealloc for Python)
```

<a id="sym-314898"></a>

## FPyFPropertyDef::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 326 · prototype

```
int FPyFPropertyDef::Init(FPyFPropertyDef * InSelf,PyObject * InPropType,PyObject * InMetaData,FString InGetterFuncName,FString InSetterFuncName)
```

[Разбор связанной реализации](symbols-0315.md#sym-314770)

Комментарий исходника

```
Initialize this instance (called via tp_init for Python, or directly in C++)
```

<a id="sym-314899"></a>

## FPyFPropertyDef::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 329 · prototype

```
void FPyFPropertyDef::Deinit(FPyFPropertyDef * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314771)

Комментарий исходника

```
Deinitialize this instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-314900"></a>

## FPyFPropertyDef::ApplyMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 332 · prototype

```
void FPyFPropertyDef::ApplyMetaData(FPyFPropertyDef * InSelf,FProperty * InProp)
```

[Разбор связанной реализации](symbols-0315.md#sym-314772)

Комментарий исходника

```
Apply the meta-data on this instance to the given property
```

<a id="sym-314901"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 346 · prototype

```
ENUM_CLASS_FLAGS(EPyUFunctionDefFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-314902"></a>

## FPyUFunctionDef::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 370 · prototype

```
FPyUFunctionDef * FPyUFunctionDef::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0315.md#sym-314774)

Комментарий исходника

```
New this instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-314903"></a>

## FPyUFunctionDef::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 373 · prototype

```
void FPyUFunctionDef::Free(FPyUFunctionDef * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314775)

Комментарий исходника

```
Free this instance (called via tp_dealloc for Python)
```

<a id="sym-314904"></a>

## FPyUFunctionDef::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 376 · prototype

```
int FPyUFunctionDef::Init(FPyUFunctionDef * InSelf,PyObject * InFunc,PyObject * InFuncRetType,PyObject * InFuncParamTypes,PyObject * InMetaData,EPyUFunctionDefFlags InFuncFlags)
```

[Разбор связанной реализации](symbols-0315.md#sym-314776)

Комментарий исходника

```
Initialize this instance (called via tp_init for Python, or directly in C++)
```

<a id="sym-314905"></a>

## FPyUFunctionDef::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 379 · prototype

```
void FPyUFunctionDef::Deinit(FPyUFunctionDef * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314777)

Комментарий исходника

```
Deinitialize this instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-314906"></a>

## FPyUFunctionDef::ApplyMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 382 · prototype

```
void FPyUFunctionDef::ApplyMetaData(FPyUFunctionDef * InSelf,UFunction * InFunc)
```

[Разбор связанной реализации](symbols-0315.md#sym-314778)

Комментарий исходника

```
Apply the meta-data on this instance to the given function
```

<a id="sym-314907"></a>

## PyCore::InitializeModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 398 · prototype

```
void PyCore::InitializeModule()
```

[Разбор связанной реализации](symbols-0315.md#sym-314861)

<a id="sym-314908"></a>

## PyCore::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 399 · prototype

```
void PyCore::ShutdownModule()
```

[Разбор связанной реализации](symbols-0315.md#sym-314862)

<a id="sym-314909"></a>

## PyCore::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 401 · prototype

```
PyCore::DECLARE_MULTICAST_DELEGATE_TwoParams(FPythonLogCapture,EPythonLogOutputType,const TCHAR *)
```

Явное объявление · строки 401–401

```
Объявляет многоадресный делегат. Аргументы объявления — (FPythonLogCapture,EPythonLogOutputType,const TCHAR *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-314910"></a>

## PyCore::GetPythonLogCapture

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyCore.h, строка 402 · prototype

```
FPythonLogCapture & PyCore::GetPythonLogCapture()
```

[Разбор связанной реализации](symbols-0315.md#sym-314863)

<a id="sym-314911"></a>

## FPyScopedEditorTransaction::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 17 · function

```
FPyScopedEditorTransaction * FPyScopedEditorTransaction::New(PyTypeObject * InType)
```

AST · строки 17–26

```
19 Объявляет — FPyScopedEditorTransaction* Self = (FPyScopedEditorTransaction*)InType->tp_alloc(InType, 0);
20 Если (Self)
22   Операция — new(&Self->Description) FText()
23   Записывает в Self->PendingTransactionId значение INDEX_NONE
25 Возвращает Self
```

<a id="sym-314912"></a>

## FPyScopedEditorTransaction::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 28 · function

```
void FPyScopedEditorTransaction::Free(FPyScopedEditorTransaction * InSelf)
```

AST · строки 28–34

```
30 Вызывает Deinit(InSelf)
32 Вызывает InSelf->Description.~FText()
33 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-314913"></a>

## FPyScopedEditorTransaction::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 36 · function

```
int FPyScopedEditorTransaction::Init(FPyScopedEditorTransaction * InSelf,const FText & InDescription)
```

AST · строки 36–43

```
38 Вызывает Deinit(InSelf)
40 Записывает в InSelf->Description значение InDescription
42 Возвращает 0
```

<a id="sym-314914"></a>

## FPyScopedEditorTransaction::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 45 · function

```
void FPyScopedEditorTransaction::Deinit(FPyScopedEditorTransaction * InSelf)
```

AST · строки 45–49

```
47 Записывает в InSelf->Description значение FText()
48 Записывает в InSelf->PendingTransactionId значение INDEX_NONE
```

<a id="sym-314915"></a>

## InitializePyScopedEditorTransactionType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 51 · function

```
PyTypeObject InitializePyScopedEditorTransactionType()
```

AST с фрагментами · строки 51–143

```
53 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyScopedEditorTransaction::New(InType); } static void Dealloc(FPyScopedEditorTransaction* InSelf) { FPyScopedEditorTransaction::Free(InSelf); } static int Init(FPyScopedEditorTransaction* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyDescObj = nullptr; static const char *ArgsKwdList[] = { "desc", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:call", (char**)ArgsKwdList, &PyDescObj)) { return -1; } FText Desc; if (!PyConversion::Nativize(PyDescObj, Desc)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'desc' (%s) to 'Text'"), *PyUtil::GetFriendlyTypename(PyDescObj))); return -1; } return FPyScopedEditorTransaction::Init(InSelf, Desc); } }
86 Операция — struct FMethods { static PyObject* EnterScope(FPyScopedEditorTransaction* InSelf) { ensure(InSelf->PendingTransactionId == INDEX_NONE); InSelf->PendingTransactionId = GEditor->BeginTransaction(InSelf->Description); Py_INCREF(InSelf); return (PyObject*)InSelf; } static PyObject* ExitScope(FPyScopedEditorTransaction* InSelf, PyObject* InArgs, PyObject* InKwds) { if (InSelf->PendingTransactionId != INDEX_NONE) { GEditor->EndTransaction(); InSelf->PendingTransactionId = INDEX_NONE; } Py_RETURN_NONE; } static PyObject* Cancel(FPyScopedEditorTransaction* InSelf) { if (InSelf->PendingTransactionId != INDEX_NONE) { GEditor->CancelTransaction(InSelf->PendingTransactionId); InSelf->PendingTransactionId = INDEX_NONE; } Py_RETURN_NONE; } }
120 Объявляет — static PyMethodDef PyMethods[] = { { "__enter__", PyCFunctionCast(&FMethods::EnterScope), METH_NOARGS, "__enter__(self) -> ScopedEditorTransaction -- begin this transaction" }, { "__exit__", PyCFunctionCast(&FMethods::ExitScope), METH_VARARGS | METH_KEYWORDS, "__exit__(self, type: Optional[Type[BaseException]], value: Optional[BaseException], traceback: Optional[TracebackType]) -> bool -- end this transaction" }, { "cancel", PyCFunctionCast(&FMethods::Cancel), METH_NOARGS, "cancel(self) -> None -- cancel this transaction" }, { nullptr, nullptr, 0, nullptr } };
127 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "ScopedEditorTransaction", /* tp_name */ sizeof(FPyScopedEditorTransaction), /* tp_basicsize */ };
133 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
134 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
135 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
137 Записывает в PyType.tp_methods значение PyMethods
139 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
140 Записывает в PyType.tp_doc значение "Type used to create and managed a scoped editor transaction in Python"
142 Возвращает PyType
```

<a id="sym-314916"></a>

## InitializePyScopedEditorTransactionType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 55 · function

```
PyObject * InitializePyScopedEditorTransactionType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 55–58

```
57 Возвращает (PyObject*)FPyScopedEditorTransaction::New(InType)
```

<a id="sym-314917"></a>

## InitializePyScopedEditorTransactionType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 60 · function

```
void InitializePyScopedEditorTransactionType::FFuncs::Dealloc(FPyScopedEditorTransaction * InSelf)
```

Передаёт управление FPyScopedEditorTransaction::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает FPyScopedEditorTransaction::Free(InSelf)
```

<a id="sym-314918"></a>

## InitializePyScopedEditorTransactionType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 65 · function

```
int InitializePyScopedEditorTransactionType::FFuncs::Init(FPyScopedEditorTransaction * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 65–83

```
67 Объявляет — PyObject* PyDescObj = nullptr;
69 Объявляет — static const char *ArgsKwdList[] = { "desc", nullptr };
70 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:call", (char**)ArgsKwdList, &PyDescObj))
72   Возвращает -1
75 Объявляет — FText Desc;
76 Если (!PyConversion::Nativize(PyDescObj, Desc))
78   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'desc' (%s) to 'Text'"), *PyUtil::GetFriendlyTypename(PyDescObj)))
79   Возвращает -1
82 Возвращает FPyScopedEditorTransaction::Init(InSelf, Desc)
```

<a id="sym-314919"></a>

## InitializePyScopedEditorTransactionType::FMethods::EnterScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 88 · function

```
PyObject * InitializePyScopedEditorTransactionType::FMethods::EnterScope(FPyScopedEditorTransaction * InSelf)
```

AST · строки 88–95

```
90 Вызывает ensure(InSelf->PendingTransactionId == INDEX_NONE)
91 Записывает в InSelf->PendingTransactionId значение GEditor->BeginTransaction(InSelf->Description)
93 Вызывает Py_INCREF(InSelf)
94 Возвращает (PyObject*)InSelf
```

<a id="sym-314920"></a>

## InitializePyScopedEditorTransactionType::FMethods::ExitScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 97 · function

```
PyObject * InitializePyScopedEditorTransactionType::FMethods::ExitScope(FPyScopedEditorTransaction * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 97–106

```
99 Если (InSelf->PendingTransactionId != INDEX_NONE)
101   Вызывает GEditor->EndTransaction()
102   Записывает в InSelf->PendingTransactionId значение INDEX_NONE
105 Операция — Py_RETURN_NONE
```

<a id="sym-314921"></a>

## InitializePyScopedEditorTransactionType::FMethods::Cancel

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 108 · function

```
PyObject * InitializePyScopedEditorTransactionType::FMethods::Cancel(FPyScopedEditorTransaction * InSelf)
```

AST · строки 108–117

```
110 Если (InSelf->PendingTransactionId != INDEX_NONE)
112   Вызывает GEditor->CancelTransaction(InSelf->PendingTransactionId)
113   Записывает в InSelf->PendingTransactionId значение INDEX_NONE
116 Операция — Py_RETURN_NONE
```

<a id="sym-314922"></a>

## PyEditor::GetEngineSubsystem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 150 · function

```
PyObject * PyEditor::GetEngineSubsystem(FPyScopedEditorTransaction * InSelf,PyObject * InArgs)
```

AST · строки 150–175

```
152 Объявляет — PyObject* PyObj = nullptr;
153 Если (!PyArg_ParseTuple(InArgs, "O:get_engine_subsystem", &PyObj))
155   Возвращает nullptr
157 Вызывает check(PyObj)
159 Объявляет — UClass* Class = nullptr;
160 Если (!PyConversion::NativizeClass(PyObj, Class, UEngineSubsystem::StaticClass()))
162   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("get_engine_subsystem"), *FString::Printf(TEXT("Parameter must be a 'Class' not '%s'"), *PyUtil::GetFriendlyTypename(PyObj)))
163   Возвращает nullptr
166 Если (GEditor)
168   Если (USubsystem* Subsystem = GEditor->GetEngineSubsystemBase(Class))
170     Возвращает PyConversion::Pythonize(Subsystem)
174 Операция — Py_RETURN_NONE
```

<a id="sym-314923"></a>

## PyEditor::GetEditorSubsystem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 177 · function

```
PyObject * PyEditor::GetEditorSubsystem(FPyScopedEditorTransaction * InSelf,PyObject * InArgs)
```

AST · строки 177–202

```
179 Объявляет — PyObject* PyObj = nullptr;
180 Если (!PyArg_ParseTuple(InArgs, "O:get_editor_subsystem", &PyObj))
182   Возвращает nullptr
184 Вызывает check(PyObj)
186 Объявляет — UClass* Class = nullptr;
187 Если (!PyConversion::NativizeClass(PyObj, Class, UEditorSubsystem::StaticClass()))
189   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("get_editor_subsystem"), *FString::Printf(TEXT("Parameter must be a 'Class' not '%s'"), *PyUtil::GetFriendlyTypename(PyObj)))
190   Возвращает nullptr
193 Если (GEditor)
195   Если (USubsystem* Subsystem = GEditor->GetEditorSubsystemBase(Class))
197     Возвращает PyConversion::Pythonize(Subsystem)
201 Операция — Py_RETURN_NONE
```

<a id="sym-314924"></a>

## PyEditor::InitializeModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 210 · function

```
void PyEditor::InitializeModule()
```

AST · строки 210–224

```
212 Объявляет — PyGenUtil::FNativePythonModule NativePythonModule;
213 Записывает в NativePythonModule.PyModuleMethods значение PyEditorMethods
215 Записывает в NativePythonModule.PyModule значение PyImport_AddModule("_unreal_editor")
216 Вызывает PyModule_AddFunctions(NativePythonModule.PyModule, PyEditorMethods)
218 Если (PyType_Ready(&PyScopedEditorTransactionType) == 0)
220   Вызывает NativePythonModule.AddType(&PyScopedEditorTransactionType)
223 Вызывает FPyWrapperTypeRegistry::Get().RegisterNativePythonModule(MoveTemp(NativePythonModule))
```

<a id="sym-314925"></a>

## PyEditor::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.cpp, строка 226 · function

```
void PyEditor::ShutdownModule()
```

AST · строки 226–228

```
227 Пустое тело функции.
```

<a id="sym-314926"></a>

## FPyScopedEditorTransaction::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.h, строка 29 · prototype

```
FPyScopedEditorTransaction * FPyScopedEditorTransaction::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0315.md#sym-314911)

Комментарий исходника

```
New this instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-314927"></a>

## FPyScopedEditorTransaction::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.h, строка 32 · prototype

```
void FPyScopedEditorTransaction::Free(FPyScopedEditorTransaction * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314912)

Комментарий исходника

```
Free this instance (called via tp_dealloc for Python)
```

<a id="sym-314928"></a>

## FPyScopedEditorTransaction::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.h, строка 35 · prototype

```
int FPyScopedEditorTransaction::Init(FPyScopedEditorTransaction * InSelf,const FText & InDescription)
```

[Разбор связанной реализации](symbols-0315.md#sym-314913)

Комментарий исходника

```
Initialize this instance (called via tp_init for Python, or directly in C++)
```

<a id="sym-314929"></a>

## FPyScopedEditorTransaction::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.h, строка 38 · prototype

```
void FPyScopedEditorTransaction::Deinit(FPyScopedEditorTransaction * InSelf)
```

[Разбор связанной реализации](symbols-0315.md#sym-314914)

Комментарий исходника

```
Deinitialize this instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-314930"></a>

## PyEditor::InitializeModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.h, строка 45 · prototype

```
void PyEditor::InitializeModule()
```

[Разбор связанной реализации](symbols-0315.md#sym-314924)

<a id="sym-314931"></a>

## PyEditor::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEditor.h, строка 46 · prototype

```
void PyEditor::ShutdownModule()
```

[Разбор связанной реализации](symbols-0315.md#sym-314925)

<a id="sym-314932"></a>

## InitializePyActorIteratorType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.cpp, строка 12 · function

```
PyTypeObject InitializePyActorIteratorType(const char * InTypeName,const char * InTypeDoc)
```

AST с фрагментами · строки 12–86

```
14 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)SelfType::New(InType); } static void Dealloc(SelfType* InSelf) { SelfType::Free(InSelf); } static int Init(SelfType* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyWorldObj = nullptr; PyObject* PyTypeObj = nullptr; static const char *ArgsKwdList[] = { "world", "type", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:call", (char**)ArgsKwdList, &PyWorldObj, &PyTypeObj)) { return -1; } UWorld* IterWorld = nullptr; if (!PyConversion::Nativize(PyWorldObj, IterWorld)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'world' (%s) to 'World'"), *PyUtil::GetFriendlyTypename(PyWorldObj))); return -1; } if (!IterWorld) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("'world' cannot be 'None'")); return -1; } UClass* IterClass = AActor::StaticClass(); if (PyTypeObj && !PyConversion::NativizeClass(PyTypeObj, IterClass, AActor::StaticClass())) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Class'"), *PyUtil::GetFriendlyTypename(PyTypeObj))); return -1; } return SelfType::Init(InSelf, IterWorld, IterClass); } static SelfType* GetIter(SelfType* InSelf) { return SelfType::GetIter(InSelf); } static PyObject* IterNext(SelfType* InSelf) { return SelfType::IterNext(InSelf); } }
70 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) InTypeName, /* tp_name */ sizeof(SelfType), /* tp_basicsize */ };
76 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
77 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
78 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
79 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
80 Записывает в PyType.tp_iternext значение (iternextfunc)&FFuncs::IterNext
82 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
83 Записывает в PyType.tp_doc значение InTypeDoc
85 Возвращает PyType
```

<a id="sym-314933"></a>

## InitializePyActorIteratorType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.cpp, строка 16 · function

```
PyObject * InitializePyActorIteratorType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 16–19

```
18 Возвращает (PyObject*)SelfType::New(InType)
```

<a id="sym-314934"></a>

## InitializePyActorIteratorType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.cpp, строка 21 · function

```
void InitializePyActorIteratorType::FFuncs::Dealloc(SelfType * InSelf)
```

Передаёт управление SelfType::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает SelfType::Free(InSelf)
```

<a id="sym-314935"></a>

## InitializePyActorIteratorType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.cpp, строка 26 · function

```
int InitializePyActorIteratorType::FFuncs::Init(SelfType * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 26–57

```
28 Объявляет — PyObject* PyWorldObj = nullptr;
29 Объявляет — PyObject* PyTypeObj = nullptr;
31 Объявляет — static const char *ArgsKwdList[] = { "world", "type", nullptr };
32 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:call", (char**)ArgsKwdList, &PyWorldObj, &PyTypeObj))
34   Возвращает -1
37 Объявляет — UWorld* IterWorld = nullptr;
38 Если (!PyConversion::Nativize(PyWorldObj, IterWorld))
40   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'world' (%s) to 'World'"), *PyUtil::GetFriendlyTypename(PyWorldObj)))
41   Возвращает -1
43 Если (!IterWorld)
45   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("'world' cannot be 'None'"))
46   Возвращает -1
49 Объявляет — UClass* IterClass = AActor::StaticClass();
50 Если (PyTypeObj && !PyConversion::NativizeClass(PyTypeObj, IterClass, AActor::StaticClass()))
52   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'type' (%s) to 'Class'"), *PyUtil::GetFriendlyTypename(PyTypeObj)))
53   Возвращает -1
56 Возвращает SelfType::Init(InSelf, IterWorld, IterClass)
```

<a id="sym-314936"></a>

## InitializePyActorIteratorType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.cpp, строка 59 · function

```
SelfType * InitializePyActorIteratorType::FFuncs::GetIter(SelfType * InSelf)
```

Возвращает результат SelfType::GetIter с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает SelfType::GetIter(InSelf)
```

<a id="sym-314937"></a>

## InitializePyActorIteratorType::FFuncs::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.cpp, строка 64 · function

```
PyObject * InitializePyActorIteratorType::FFuncs::IterNext(SelfType * InSelf)
```

Возвращает результат SelfType::IterNext с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает SelfType::IterNext(InSelf)
```

<a id="sym-314938"></a>

## PyEngine::GetBlueprintGeneratedTypes

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.cpp, строка 96 · function

```
PyObject * PyEngine::GetBlueprintGeneratedTypes(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 96–201

```
98 Объявляет — TArray<FString> AssetsToGenerate;
101 Если (InArgs)
103   Объявляет — const Py_ssize_t ArgsLen = PyTuple_Size(InArgs);
104   Цикл — for (Py_ssize_t ArgIndex = 0; ArgIndex < ArgsLen; ++ArgIndex)
106     Объявляет — PyObject* PyArg = PyTuple_GetItem(InArgs, ArgIndex);
107     Если (PyArg)
110       Объявляет — const bool bIsStringType = static_cast<bool>(PyUnicode_Check(PyArg));
111       Если (!bIsStringType && PyUtil::HasLength(PyArg))
113         Объявляет — const Py_ssize_t SequenceLen = PyObject_Length(PyArg);
114         Вызывает check(SequenceLen != -1)
116         Объявляет — FPyObjectPtr PyObjIter = FPyObjectPtr::StealReference(PyObject_GetIter(PyArg));
117         Если (PyObjIter)
120           Цикл — for (Py_ssize_t SequenceIndex = 0; SequenceIndex < SequenceLen; ++SequenceIndex)
122             Объявляет — FPyObjectPtr ValueItem = FPyObjectPtr::StealReference(PyIter_Next(PyObjIter));
123             Если (!ValueItem)
125               Возвращает nullptr
128             Объявляет — FString& AssetToGenerate = AssetsToGenerate.AddDefaulted_GetRef();
129             Если (!PyConversion::Nativize(ValueItem, AssetToGenerate))
131               Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("get_blueprint_generated_types"), *FString::Printf(TEXT("Cannot convert argument %zd (%s) at index %zd to 'string'"), ArgIndex, *PyUtil::GetFriendlyTypename(PyArg), SequenceIndex))
132               Возвращает nullptr
137       Иначе
139         Объявляет — FString& AssetToGenerate = AssetsToGenerate.AddDefaulted_GetRef();
140         Если (!PyConversion::Nativize(PyArg, AssetToGenerate))
142           Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("get_blueprint_generated_types"), *FString::Printf(TEXT("Cannot convert argument %zd (%s) to 'string'"), ArgIndex, *PyUtil::GetFriendlyTypename(PyArg)))
143           Возвращает nullptr
150 Если (AssetsToGenerate.Num() == 0)
152   Операция — Py_RETURN_NONE
155 Объявляет — FPyWrapperTypeRegistry& PyWrapperTypeRegistry = FPyWrapperTypeRegistry::Get();
156 Объявляет — FPyWrapperTypeRegistry::FGeneratedWrappedTypeReferences GeneratedWrappedTypeReferences;
157 Объявляет — TSet<FName> DirtyModules;
160 Объявляет — TArray<PyTypeObject*> WrappedAssets;
161 Перебор — for (const FString& AssetToGenerate : AssetsToGenerate)
163   Объявляет — const UObject* LoadedAsset = StaticLoadObject(UObject::StaticClass(), nullptr, *AssetToGenerate);
164   Если (!LoadedAsset)
166     Вызывает PyUtil::SetPythonError(PyExc_RuntimeError, TEXT("get_blueprint_generated_types"), *FString::Printf(TEXT("Cannot find asset for '%s'"), *AssetToGenerate))
167     Возвращает nullptr
169   Записывает в LoadedAsset значение PyGenUtil::GetAssetTypeRegistryType(LoadedAsset)
171   Объявляет — PyTypeObject* WrappedAsset = WrappedAssets.Add_GetRef(PyWrapperTypeRegistry.GenerateWrappedTypeForObject(LoadedAsset, GeneratedWrappedTypeReferences, DirtyModules, EPyTypeGenerationFlags::IncludeBlueprintGeneratedTypes));
172   Если (!WrappedAsset)
174     Вызывает PyUtil::SetPythonError(PyExc_RuntimeError, TEXT("get_blueprint_generated_types"), *FString::Printf(TEXT("Asset '%s' (%s) cannot be wrapped for Python"), *AssetToGenerate, *LoadedAsset->GetName()))
175     Возвращает nullptr
178 Вызывает check(AssetsToGenerate.Num() == WrappedAssets.Num())
180 Вызывает PyWrapperTypeRegistry.GenerateWrappedTypesForReferences(GeneratedWrappedTypeReferences, DirtyModules)
181 Вызывает PyWrapperTypeRegistry.NotifyModulesDirtied(DirtyModules)
183 Вызывает check(WrappedAssets.Num() > 0)
184 Если (WrappedAssets.Num() == 1)
187   Вызывает Py_INCREF(WrappedAssets[0])
188   Возвращает (PyObject*)WrappedAssets[0]
190 Иначе
193   Объявляет — FPyObjectPtr PyWrappedAssets = FPyObjectPtr::StealReference(PyTuple_New(WrappedAssets.Num()));
194   Цикл — for (int32 WrappedAssetIndex = 0; WrappedAssetIndex < WrappedAssets.Num(); ++WrappedAssetIndex)
196     Вызывает Py_INCREF(WrappedAssets[WrappedAssetIndex])
197     Вызывает PyTuple_SetItem(PyWrappedAssets, WrappedAssetIndex, (PyObject*)WrappedAssets[WrappedAssetIndex])
199   Возвращает PyWrappedAssets.Release()
```

<a id="sym-314939"></a>

## PyEngine::InitializeModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.cpp, строка 208 · function

```
void PyEngine::InitializeModule()
```

AST · строки 208–227

```
210 Объявляет — PyGenUtil::FNativePythonModule NativePythonModule;
211 Записывает в NativePythonModule.PyModuleMethods значение PyEngineMethods
213 Записывает в NativePythonModule.PyModule значение PyImport_AddModule("_unreal_engine")
214 Вызывает PyModule_AddFunctions(NativePythonModule.PyModule, PyEngineMethods)
216 Если (PyType_Ready(&PyActorIteratorType) == 0)
218   Вызывает NativePythonModule.AddType(&PyActorIteratorType)
221 Если (PyType_Ready(&PySelectedActorIteratorType) == 0)
223   Вызывает NativePythonModule.AddType(&PySelectedActorIteratorType)
226 Вызывает FPyWrapperTypeRegistry::Get().RegisterNativePythonModule(MoveTemp(NativePythonModule))
```

<a id="sym-314940"></a>

## PyEngine::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.cpp, строка 229 · function

```
void PyEngine::ShutdownModule()
```

AST · строки 229–231

```
230 Пустое тело функции.
```

<a id="sym-314941"></a>

## TPyActorIterator::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.h, строка 33 · function

```
SelfType * TPyActorIterator::New(PyTypeObject * InType)
```

AST · строки 33–41

```
35 Объявляет — SelfType* Self = (SelfType*)InType->tp_alloc(InType, 0);
36 Если (Self)
38   Записывает в Self->Iterator значение nullptr
40 Возвращает Self
```

<a id="sym-314942"></a>

## TPyActorIterator::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.h, строка 44 · function

```
void TPyActorIterator::Free(SelfType * InSelf)
```

AST · строки 44–48

```
46 Вызывает Deinit(InSelf)
47 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-314943"></a>

## TPyActorIterator::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.h, строка 51 · function

```
int TPyActorIterator::Init(SelfType * InSelf,UWorld * InWorld,UClass * InClass)
```

AST · строки 51–58

```
53 Вызывает Deinit(InSelf)
55 Записывает в InSelf->Iterator значение new IteratorType(InWorld, InClass)
57 Возвращает 0
```

<a id="sym-314944"></a>

## TPyActorIterator::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.h, строка 61 · function

```
void TPyActorIterator::Deinit(SelfType * InSelf)
```

AST · строки 61–65

```
63 Операция — delete InSelf->Iterator
64 Записывает в InSelf->Iterator значение nullptr
```

<a id="sym-314945"></a>

## TPyActorIterator::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.h, строка 68 · function

```
bool TPyActorIterator::ValidateInternalState(SelfType * InSelf)
```

AST · строки 68–77

```
70 Если (!InSelf->Iterator)
72   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - Iterator is null!"))
73   Возвращает false
76 Возвращает true
```

<a id="sym-314946"></a>

## TPyActorIterator::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.h, строка 80 · function

```
SelfType * TPyActorIterator::GetIter(SelfType * InSelf)
```

AST · строки 80–84

```
82 Вызывает Py_INCREF(InSelf)
83 Возвращает InSelf
```

<a id="sym-314947"></a>

## TPyActorIterator::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.h, строка 87 · function

```
PyObject * TPyActorIterator::IterNext(SelfType * InSelf)
```

AST · строки 87–104

```
89 Если (!ValidateInternalState(InSelf))
91   Возвращает nullptr
94 Объявляет — IteratorType& Iter = *InSelf->Iterator;
95 Если (Iter)
97   Объявляет — PyObject* PyIterObj = PyConversion::Pythonize(*Iter);
98   Операция — ++Iter
99   Возвращает PyIterObj
102 Вызывает PyErr_SetObject(PyExc_StopIteration, Py_None)
103 Возвращает nullptr
```

<a id="sym-314948"></a>

## PyEngine::InitializeModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.h, строка 124 · prototype

```
void PyEngine::InitializeModule()
```

[Разбор связанной реализации](symbols-0315.md#sym-314939)

<a id="sym-314949"></a>

## PyEngine::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyEngine.h, строка 125 · prototype

```
void PyEngine::ShutdownModule()
```

[Разбор связанной реализации](symbols-0315.md#sym-314940)

<a id="sym-314950"></a>

## FPyFileWriter::FPyFileWriter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 8 · function

```
FPyFileWriter::FPyFileWriter()
```

AST · строки 8–11

```
9 Инициализирует — : Indentation(0)
10 Пустое тело функции.
```

<a id="sym-314951"></a>

## FPyFileWriter::WriteLine

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 13 · function

```
void FPyFileWriter::WriteLine(const TCHAR * InStr)
```

AST · строки 13–18

```
15 Вызывает WriteIndentation()
16 Вызывает Write(InStr)
17 Вызывает WriteNewLine()
```

<a id="sym-314952"></a>

## FPyFileWriter::WriteLine

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 20 · function

```
void FPyFileWriter::WriteLine(const FString & InStr)
```

AST · строки 20–25

```
22 Вызывает WriteIndentation()
23 Вызывает Write(InStr)
24 Вызывает WriteNewLine()
```

<a id="sym-314953"></a>

## FPyFileWriter::WriteIndentation

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 27 · function

```
void FPyFileWriter::WriteIndentation()
```

AST · строки 27–33

```
29 Цикл — for (int32 Idx = 0; Idx < Indentation; ++Idx)
31   Обновляет FileContents операцией += с TEXT("    ")
```

<a id="sym-314954"></a>

## FPyFileWriter::WriteNewLine

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 35 · function

```
void FPyFileWriter::WriteNewLine()
```

AST · строки 35–38

```
37 Обновляет FileContents операцией += с LINE_TERMINATOR
```

<a id="sym-314955"></a>

## FPyFileWriter::Write

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 40 · function

```
void FPyFileWriter::Write(const TCHAR * InStr)
```

AST · строки 40–43

```
42 Обновляет FileContents операцией += с InStr
```

<a id="sym-314956"></a>

## FPyFileWriter::Write

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 45 · function

```
void FPyFileWriter::Write(const FString & InStr)
```

AST · строки 45–48

```
47 Обновляет FileContents операцией += с InStr
```

<a id="sym-314957"></a>

## FPyFileWriter::WriteDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 50 · function

```
void FPyFileWriter::WriteDocString(const TCHAR * InDocString)
```

AST · строки 50–56

```
52 Если (InDocString && *InDocString)
54   Вызывает WriteDocString(FString(InDocString))
```

<a id="sym-314958"></a>

## FPyFileWriter::WriteDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 58 · function

```
void FPyFileWriter::WriteDocString(const FString & InDocString)
```

AST · строки 58–74

```
60 Если (InDocString.IsEmpty())
62   Завершает вызов без значения
65 Объявляет — TArray<FString> DocStringLines;
66 Вызывает InDocString.ParseIntoArrayLines(DocStringLines, false)
68 Вызывает WriteLine(TEXT("r\"\"\""))
69 Перебор — for (const FString& DocStringLine : DocStringLines)
71   Вызывает WriteLine(DocStringLine)
73 Вызывает WriteLine(TEXT("\"\"\""))
```

<a id="sym-314959"></a>

## FPyFileWriter::IncreaseIndent

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 76 · function

```
void FPyFileWriter::IncreaseIndent(const int32 InCount)
```

AST · строки 76–79

```
78 Обновляет Indentation операцией += с InCount
```

<a id="sym-314960"></a>

## FPyFileWriter::DecreaseIndent

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 81 · function

```
void FPyFileWriter::DecreaseIndent(const int32 InCount)
```

AST · строки 81–85

```
83 Обновляет Indentation операцией -= с InCount
84 Вызывает check(Indentation >= 0)
```

<a id="sym-314961"></a>

## FPyFileWriter::SaveFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.cpp, строка 87 · function

```
bool FPyFileWriter::SaveFile(const TCHAR * InFilename)
```

Возвращает результат PyGenUtil::SaveGeneratedTextFile с аргументами InFilename, FileContents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает PyGenUtil::SaveGeneratedTextFile(InFilename, FileContents)
```

<a id="sym-314962"></a>

## FPyFileWriter::FPyFileWriter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 16 · prototype

```
FPyFileWriter::FPyFileWriter()
```

[Разбор связанной реализации](symbols-0315.md#sym-314950)

<a id="sym-314963"></a>

## FPyFileWriter::WriteLine

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 19 · prototype

```
void FPyFileWriter::WriteLine(const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0315.md#sym-314951)

Комментарий исходника

```
Write a single line to the file - this is equivalent to calling WriteIndentation, Write, then WriteNewLine
```

<a id="sym-314964"></a>

## FPyFileWriter::WriteLine

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 22 · prototype

```
void FPyFileWriter::WriteLine(const FString & InStr)
```

[Разбор связанной реализации](symbols-0315.md#sym-314952)

Комментарий исходника

```
Write a single line to the file - this is equivalent to calling WriteIndentation, Write, then WriteNewLine
```

<a id="sym-314965"></a>

## FPyFileWriter::WriteIndentation

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 25 · prototype

```
void FPyFileWriter::WriteIndentation()
```

[Разбор связанной реализации](symbols-0315.md#sym-314953)

Комментарий исходника

```
Write the current indentation level to the file
```

<a id="sym-314966"></a>

## FPyFileWriter::WriteNewLine

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 28 · prototype

```
void FPyFileWriter::WriteNewLine()
```

[Разбор связанной реализации](symbols-0315.md#sym-314954)

Комментарий исходника

```
Write a new-line to the file
```

<a id="sym-314967"></a>

## FPyFileWriter::Write

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 31 · prototype

```
void FPyFileWriter::Write(const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0315.md#sym-314955)

Комментарий исходника

```
Write the given string to the file
```

<a id="sym-314968"></a>

## FPyFileWriter::Write

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 34 · prototype

```
void FPyFileWriter::Write(const FString & InStr)
```

[Разбор связанной реализации](symbols-0315.md#sym-314956)

Комментарий исходника

```
Write the given string to the file
```

<a id="sym-314969"></a>

## FPyFileWriter::WriteDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 37 · prototype

```
void FPyFileWriter::WriteDocString(const TCHAR * InDocString)
```

[Разбор связанной реализации](symbols-0315.md#sym-314957)

Комментарий исходника

```
Write a doc string to the file
```

<a id="sym-314970"></a>

## FPyFileWriter::WriteDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 40 · prototype

```
void FPyFileWriter::WriteDocString(const FString & InDocString)
```

[Разбор связанной реализации](symbols-0315.md#sym-314958)

Комментарий исходника

```
Write a doc string to the file
```

<a id="sym-314971"></a>

## FPyFileWriter::IncreaseIndent

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 43 · prototype

```
void FPyFileWriter::IncreaseIndent(const int32 InCount=1)
```

[Разбор связанной реализации](symbols-0315.md#sym-314959)

Комментарий исходника

```
Increase the indentation level
```

<a id="sym-314972"></a>

## FPyFileWriter::DecreaseIndent

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 46 · prototype

```
void FPyFileWriter::DecreaseIndent(const int32 InCount=1)
```

[Разбор связанной реализации](symbols-0315.md#sym-314960)

Комментарий исходника

```
Decrease the indentation level
```

<a id="sym-314973"></a>

## FPyFileWriter::SaveFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyFileWriter.h, строка 49 · prototype

```
bool FPyFileWriter::SaveFile(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-0315.md#sym-314961)

Комментарий исходника

```
Save the file to disk
```

<a id="sym-314974"></a>

## FPyScopedGIL::FPyScopedGIL

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 15 · function

```
FPyScopedGIL::FPyScopedGIL()
```

AST · строки 15–18

```
16 Инициализирует — : GILState(PyGILState_Ensure())
17 Пустое тело функции.
```

<a id="sym-314975"></a>

## FPyScopedGIL::~FPyScopedGIL

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 21 · function

```
FPyScopedGIL::~FPyScopedGIL()
```

Передаёт управление PyGILState_Release с аргументами GILState. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает PyGILState_Release(GILState)
```

<a id="sym-314976"></a>

## FPyScopedGIL::FPyScopedGIL

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 27 · prototype

```
FPyScopedGIL::FPyScopedGIL(const FPyScopedGIL &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-314977"></a>

## FPyScopedGIL::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 28 · prototype

```
FPyScopedGIL & FPyScopedGIL::operator =(const FPyScopedGIL &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-314978"></a>

## TPyAutoGILPtr::TPyAutoGILPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 40 · prototype

```
TPyAutoGILPtr::TPyAutoGILPtr()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-314979"></a>

## TPyAutoGILPtr::TPyAutoGILPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 42 · function

```
TPyAutoGILPtr::TPyAutoGILPtr(TPyPtr<TPythonType> && InPtr)
```

AST · строки 42–45

```
43 Инициализирует — : Ptr(MoveTemp(InPtr))
44 Пустое тело функции.
```

<a id="sym-314980"></a>

## TPyAutoGILPtr::TPyAutoGILPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 47 · function

```
TPyAutoGILPtr::TPyAutoGILPtr(const TPyAutoGILPtr & InOther)
```

AST · строки 47–55

```
50 Если (Py_IsInitialized())
52   Объявляет — FPyScopedGIL GIL;
53   Записывает в Ptr значение InOther.Ptr
```

<a id="sym-314981"></a>

## TPyAutoGILPtr::TPyAutoGILPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 57 · function

```
TPyAutoGILPtr::TPyAutoGILPtr(TPyAutoGILPtr && InOther)
```

AST · строки 57–65

```
60 Если (Py_IsInitialized())
62   Объявляет — FPyScopedGIL GIL;
63   Записывает в Ptr значение MoveTemp(InOther.Ptr)
```

<a id="sym-314982"></a>

## TPyAutoGILPtr::~TPyAutoGILPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 67 · function

```
TPyAutoGILPtr::~TPyAutoGILPtr()
```

AST · строки 67–80

```
70 Если (Py_IsInitialized())
72   Объявляет — FPyScopedGIL GIL;
73   Вызывает Ptr.Reset()
75 Иначе
78   Вызывает Ptr.Release()
```

<a id="sym-314983"></a>

## TPyAutoGILPtr::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 82 · function

```
TPyAutoGILPtr & TPyAutoGILPtr::operator =(const TPyAutoGILPtr & InOther)
```

Границы Ctags · строки 82–99

```
84 Если (this != &InOther)
87   Если (Py_IsInitialized())
89     Объявляет — FPyScopedGIL GIL;
90     Записывает в Ptr значение InOther.Ptr
92   Иначе
95     Вызывает Ptr.Release()
98 Возвращает *this
```

<a id="sym-314984"></a>

## TPyAutoGILPtr::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 101 · function

```
TPyAutoGILPtr & TPyAutoGILPtr::operator =(TPyAutoGILPtr && InOther)
```

Границы Ctags · строки 101–118

```
103 Если (this != &InOther)
106   Если (Py_IsInitialized())
108     Объявляет — FPyScopedGIL GIL;
109     Записывает в Ptr значение MoveTemp(InOther.Ptr)
111   Иначе
114     Вызывает Ptr.Release()
117 Возвращает *this
```

<a id="sym-314985"></a>

## TPyAutoGILPtr::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 120 · function

```
TPyPtr<TPythonType> & TPyAutoGILPtr::Get()
```

Границы Ctags · строки 120–123

```
122 Возвращает Ptr
```

<a id="sym-314986"></a>

## TPyAutoGILPtr::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGIL.h, строка 125 · function

```
const TPyPtr<TPythonType> & TPyAutoGILPtr::Get() const
```

Границы Ctags · строки 125–128

```
127 Возвращает Ptr
```

<a id="sym-314987"></a>

## PyGenUtil::FCaseSensitiveStringSetFuncs::GetSetKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 44 · function

```
const FString & PyGenUtil::FCaseSensitiveStringSetFuncs::GetSetKey(const FString & Element)
```

Границы Ctags · строки 44–47

```
46 Возвращает Element
```

<a id="sym-314988"></a>

## PyGenUtil::FCaseSensitiveStringSetFuncs::Matches

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 48 · function

```
bool PyGenUtil::FCaseSensitiveStringSetFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-314989"></a>

## PyGenUtil::FCaseSensitiveStringSetFuncs::GetKeyHash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 52 · function

```
uint32 PyGenUtil::FCaseSensitiveStringSetFuncs::GetKeyHash(const FString & Key)
```

AST · строки 52–55

```
54 Возвращает FCrc::StrCrc32<TCHAR>(*Key)
```

<a id="sym-314990"></a>

## PyGenUtil::FMultithreadedGenerationContext::FMultithreadedGenerationContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 96 · function

```
PyGenUtil::FMultithreadedGenerationContext::FMultithreadedGenerationContext()
```

AST · строки 96–101

```
98 Вызывает check(IsInGameThread())
99 Вызывает check(GetMultithreadedGenerationRef() == false)
100 Записывает в GetMultithreadedGenerationRef() значение true
```

<a id="sym-314991"></a>

## PyGenUtil::FMultithreadedGenerationContext::~FMultithreadedGenerationContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 103 · function

```
PyGenUtil::FMultithreadedGenerationContext::~FMultithreadedGenerationContext()
```

AST · строки 103–107

```
105 Вызывает check(MultithreadedGenerationImpl::GameThreadTasks.IsEmpty())
106 Записывает в GetMultithreadedGenerationRef() значение false
```

<a id="sym-314992"></a>

## PyGenUtil::FMultithreadedGenerationContext::IsMultithreadedGenerationActive

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 109 · function

```
bool PyGenUtil::FMultithreadedGenerationContext::IsMultithreadedGenerationActive()
```

Возвращает результат GetMultithreadedGenerationRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает GetMultithreadedGenerationRef()
```

<a id="sym-314993"></a>

## PyGenUtil::FMultithreadedGenerationContext::EnqueueGameThreadTask

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 114 · function

```
void PyGenUtil::FMultithreadedGenerationContext::EnqueueGameThreadTask(TFunction<void ()> && Task)
```

AST · строки 114–126

```
116 Если (IsInGameThread())
118   Вызывает Task()
120 Иначе
122   Вызывает check(IsMultithreadedGenerationActive())
123   Вызывает MultithreadedGenerationImpl::GameThreadTasks.ProduceItem(MoveTemp(Task))
124   Вызывает MultithreadedGenerationImpl::EventCount.Notify()
```

<a id="sym-314994"></a>

## PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTask

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 128 · function

```
void PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTask(TFunctionRef<void ()> Task)
```

AST · строки 128–148

```
130 Если (IsInGameThread())
132   Вызывает Task()
134 Иначе
136   Вызывает check(IsMultithreadedGenerationActive())
137   Объявляет — UE::FManualResetEvent Event;
138   Вызывает MultithreadedGenerationImpl::GameThreadTasks.ProduceItem( [&Task, &Event]() { Task(); Event.Notify(); } )
145   Вызывает MultithreadedGenerationImpl::EventCount.Notify()
146   Вызывает Event.Wait()
```

<a id="sym-314995"></a>

## PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTask::__anon4a51ce590102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 140 · function

```
PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTask::__anon4a51ce590102()
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — [&Task, &Event]
141 Вызывает Task()
142 Вызывает Event.Notify()
```

<a id="sym-314996"></a>

## PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTasksAndWait

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 150 · function

```
void PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTasksAndWait()
```

AST · строки 150–162

```
152 Объявляет — bool bWasEmpty = !ExecuteGameThreadTasks();
154 Если (bWasEmpty)
156   Объявляет — UE::FEventCountToken Token = MultithreadedGenerationImpl::EventCount.PrepareWait();
157   Если (MultithreadedGenerationImpl::GameThreadTasks.IsEmpty())
159     Вызывает MultithreadedGenerationImpl::EventCount.Wait(Token)
```

<a id="sym-314997"></a>

## PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTasks

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 164 · function

```
bool PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTasks()
```

AST · строки 164–180

```
166 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMultithreadedGenerationContext::ExecuteGameThreadTasks)
168 Вызывает check(IsInGameThread())
170 Объявляет — bool bHadTasks = false;
171 Вызывает MultithreadedGenerationImpl::GameThreadTasks.ConsumeAllLifo( [&bHadTasks](TFunction<void()> Function) { Function(); bHadTasks = true; } )
179 Возвращает bHadTasks
```

<a id="sym-314998"></a>

## PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTasks::__anon4a51ce590202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 173 · function

```
PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTasks::__anon4a51ce590202(TFunction<void()> Function)
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [&bHadTasks]
174 Вызывает Function()
175 Записывает в bHadTasks значение true
```

<a id="sym-314999"></a>

## PyGenUtil::FMultithreadedGenerationContext::GetMultithreadedGenerationRef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 182 · function

```
bool & PyGenUtil::FMultithreadedGenerationContext::GetMultithreadedGenerationRef()
```

Границы Ctags · строки 182–186

```
184 Объявляет — static bool bMultithreadedGeneration = false;
185 Возвращает bMultithreadedGeneration
```

<a id="sym-315000"></a>

## PyGenUtil::FNativePythonModule::AddType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 188 · function

```
void PyGenUtil::FNativePythonModule::AddType(PyTypeObject * InType)
```

AST · строки 188–193

```
190 Вызывает Py_INCREF(InType)
191 Вызывает PyModule_AddObject(PyModule, InType->tp_name, (PyObject*)InType)
192 Вызывает PyModuleTypes.Add(InType)
```

