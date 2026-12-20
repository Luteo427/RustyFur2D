# Записи 1865001–1866000

[По модулям](README.md) · [Предыдущий том](symbols-1865.md) · [Следующий том](symbols-1867.md)

<a id="sym-1865001"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchArrayVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 127 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchArrayVertices(int array) const
```

Комментарий исходника

```
\brief Returns the control vertex indices for the patches in \p array
```

<a id="sym-1865002"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchParams

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 130 · prototype

```
ConstPatchParamArray const OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchParams(int array) const
```

Комментарий исходника

```
\brief Returns the PatchParams for the patches in \p array
```

<a id="sym-1865003"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumLocalPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 144 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumLocalPoints() const
```

Комментарий исходника

```
\brief Returns the number of local vertex points.
```

<a id="sym-1865004"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 147 · prototype

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointStencilTable() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865097)

Комментарий исходника

```
\brief Returns the stencil table to compute local point vertex values
```

<a id="sym-1865005"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 151 · prototype

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointStencilTable() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865100)

Комментарий исходника

```
\brief Returns the stencil table to compute local point vertex values
```

<a id="sym-1865006"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointStencilPrecisionMatchesType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 155 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointStencilPrecisionMatchesType() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1866.md#sym-1865091) · [вариант 2](symbols-1866.md#sym-1865094)

Комментарий исходника

```
\brief Tests if the precision of the stencil table to compute local point
vertex values matches the given floating point type \<REAL\>.
```

<a id="sym-1865007"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 170 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValues(T const * src,T * dst) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865103)

Комментарий исходника

```
\brief Updates local point vertex values.

@param src       Buffer with primvar data for the base and refined
vertex values

@param dst       Destination buffer for the computed local point
vertex values

For more flexibility computing local vertex points, retrieval of
the local point stencil table and use of its public methods is
recommended or often required.
```

<a id="sym-1865008"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumLocalPointsVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 174 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumLocalPointsVarying() const
```

Комментарий исходника

```
\brief Returns the number of local varying points.
```

<a id="sym-1865009"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointVaryingStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 177 · prototype

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointVaryingStencilTable() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865098)

Комментарий исходника

```
\brief Returns the stencil table to compute local point varying values
```

<a id="sym-1865010"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointVaryingStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 181 · prototype

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointVaryingStencilTable() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865101)

Комментарий исходника

```
\brief Returns the stencil table to compute local point varying values
```

<a id="sym-1865011"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointVaryingStencilPrecisionMatchesType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 185 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointVaryingStencilPrecisionMatchesType() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1866.md#sym-1865092) · [вариант 2](symbols-1866.md#sym-1865095)

Комментарий исходника

```
\brief Tests if the precision of the stencil table to compute local point
varying values matches the given floating point type \<REAL\>.
```

<a id="sym-1865012"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValuesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 200 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValuesVarying(T const * src,T * dst) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865104)

Комментарий исходника

```
\brief Updates local point varying values.

@param src       Buffer with primvar data for the base and refined
varying values

@param dst       Destination buffer for the computed local point
varying values

For more flexibility computing local varying points, retrieval of
the local point varying stencil table and use of its public methods
is recommended or often required.
```

<a id="sym-1865013"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumLocalPointsFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 204 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumLocalPointsFaceVarying(int channel=0) const
```

Комментарий исходника

```
\brief Returns the number of local face-varying points for \p channel
```

<a id="sym-1865014"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointFaceVaryingStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 207 · prototype

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointFaceVaryingStencilTable(int channel=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865099)

Комментарий исходника

```
\brief Returns the stencil table to compute local point face-varying values
```

<a id="sym-1865015"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointFaceVaryingStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 211 · prototype

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointFaceVaryingStencilTable(int channel=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865102)

Комментарий исходника

```
\brief Returns the stencil table to compute local point face-varying values
```

<a id="sym-1865016"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointFaceVaryingStencilPrecisionMatchesType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 215 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointFaceVaryingStencilPrecisionMatchesType() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1866.md#sym-1865093) · [вариант 2](symbols-1866.md#sym-1865096)

Комментарий исходника

```
\brief Tests if the precision of the stencil table to compute local point
face-varying values matches the given floating point type \<REAL\>.
```

<a id="sym-1865017"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValuesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 232 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValuesFaceVarying(T const * src,T * dst,int channel=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865105)

Комментарий исходника

```
\brief Updates local point face-varying values.

@param src       Buffer with primvar data for the base and refined
face-varying values

@param dst       Destination buffer for the computed local point
face-varying values

@param channel   face-varying channel

For more flexibility computing local face-varying points, retrieval
of the local point face-varying stencil table and use of its public
methods is recommended or often required.
```

<a id="sym-1865018"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchQuadOffsets

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 245 · prototype

```
ConstQuadOffsetsArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchQuadOffsets(PatchHandle const & handle) const
```

Комментарий исходника

```
\brief Returns the 'QuadOffsets' for the Gregory patch identified by \p handle
```

<a id="sym-1865019"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetVertexValenceTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 250 · function

```
VertexValenceTable const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetVertexValenceTable() const
```

Границы Ctags · строки 250–252

```
251 Возвращает _vertexValenceTable
```

<a id="sym-1865020"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetSingleCreasePatchSharpnessValue

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 266 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetSingleCreasePatchSharpnessValue(PatchHandle const & handle) const
```

Комментарий исходника

```
\brief Returns the crease sharpness for the patch identified by \p handle
if it is a single-crease patch, or 0.0f
```

<a id="sym-1865021"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetSingleCreasePatchSharpnessValue

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 270 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetSingleCreasePatchSharpnessValue(int array,int patch) const
```

Комментарий исходника

```
\brief Returns the crease sharpness for the \p patch in \p array
if it is a single-crease patch, or 0.0f
```

<a id="sym-1865022"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetVaryingPatchDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 283 · prototype

```
PatchDescriptor OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetVaryingPatchDescriptor() const
```

Комментарий исходника

```
\brief Returns the varying patch descriptor
```

<a id="sym-1865023"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchVaryingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 286 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchVaryingVertices(PatchHandle const & handle) const
```

Комментарий исходника

```
\brief Returns the varying vertex indices for a given patch
```

<a id="sym-1865024"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchVaryingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 289 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchVaryingVertices(int array,int patch) const
```

Комментарий исходника

```
\brief Returns the varying vertex indices for a given patch
```

<a id="sym-1865025"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchArrayVaryingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 292 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchArrayVaryingVertices(int array) const
```

Комментарий исходника

```
\brief Returns the varying vertex indices for the patches in \p array
```

<a id="sym-1865026"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetVaryingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 295 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetVaryingVertices() const
```

Комментарий исходника

```
\brief Returns an array of varying vertex indices for the patches.
```

<a id="sym-1865027"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 308 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumFVarChannels() const
```

Комментарий исходника

```
\brief Returns the number of face-varying channels
```

<a id="sym-1865028"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarPatchDescriptorRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 311 · prototype

```
PatchDescriptor OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarPatchDescriptorRegular(int channel=0) const
```

Комментарий исходника

```
\brief Returns the regular patch descriptor for \p channel
```

<a id="sym-1865029"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarPatchDescriptorIrregular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 314 · prototype

```
PatchDescriptor OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarPatchDescriptorIrregular(int channel=0) const
```

Комментарий исходника

```
\brief Returns the irregular patch descriptor for \p channel
```

<a id="sym-1865030"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarPatchDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 317 · prototype

```
PatchDescriptor OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarPatchDescriptor(int channel=0) const
```

Комментарий исходника

```
\brief Returns the default/irregular patch descriptor for \p channel
```

<a id="sym-1865031"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 320 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchFVarValues(PatchHandle const & handle,int channel=0) const
```

Комментарий исходника

```
\brief Returns the value indices for a given patch in \p channel
```

<a id="sym-1865032"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 323 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchFVarValues(int array,int patch,int channel=0) const
```

Комментарий исходника

```
\brief Returns the value indices for a given patch in \p channel
```

<a id="sym-1865033"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchArrayFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 326 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchArrayFVarValues(int array,int channel=0) const
```

Комментарий исходника

```
\brief Returns the value indices for the patches in \p array in \p channel
```

<a id="sym-1865034"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 329 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarValues(int channel=0) const
```

Комментарий исходника

```
\brief Returns an array of value indices for the patches in \p channel
```

<a id="sym-1865035"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarValueStride

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 332 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarValueStride(int channel=0) const
```

Комментарий исходника

```
\brief Returns the stride between patches in the value index array of \p channel
```

<a id="sym-1865036"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchFVarPatchParam

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 335 · prototype

```
PatchParam OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchFVarPatchParam(PatchHandle const & handle,int channel=0) const
```

Комментарий исходника

```
\brief Returns the value indices for a given patch in \p channel
```

<a id="sym-1865037"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchFVarPatchParam

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 338 · prototype

```
PatchParam OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchFVarPatchParam(int array,int patch,int channel=0) const
```

Комментарий исходника

```
\brief Returns the face-varying params for a given patch \p channel
```

<a id="sym-1865038"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchArrayFVarPatchParams

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 341 · prototype

```
ConstPatchParamArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchArrayFVarPatchParams(int array,int channel=0) const
```

Комментарий исходника

```
\brief Returns the face-varying for a given patch in \p array in \p channel
```

<a id="sym-1865039"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarPatchParams

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 344 · prototype

```
ConstPatchParamArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarPatchParams(int channel=0) const
```

Комментарий исходника

```
\brief Returns an array of face-varying patch param for \p channel
```

<a id="sym-1865040"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarChannelLinearInterpolation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 347 · prototype

```
Sdc::Options::FVarLinearInterpolation OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetFVarChannelLinearInterpolation(int channel=0) const
```

Комментарий исходника

```
\brief Deprecated @see PatchTable#GetFVarPatchDescriptor
```

<a id="sym-1865041"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchControlVerticesTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 361 · function

```
PatchVertsTable const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchControlVerticesTable() const
```

Границы Ctags · строки 361–361

```
361 Возвращает _patchVerts
```

<a id="sym-1865042"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchParamTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 364 · function

```
PatchParamTable const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchParamTable() const
```

Границы Ctags · строки 364–364

```
364 Возвращает _paramTable
```

<a id="sym-1865043"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetSharpnessIndexTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 367 · function

```
std::vector<Index> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetSharpnessIndexTable() const
```

Границы Ctags · строки 367–367

```
367 Возвращает _sharpnessIndices
```

<a id="sym-1865044"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetSharpnessValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 370 · function

```
std::vector<float> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetSharpnessValues() const
```

Границы Ctags · строки 370–370

```
370 Возвращает _sharpnessValues
```

<a id="sym-1865045"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetQuadOffsetsTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 375 · function

```
QuadOffsetsTable const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetQuadOffsetsTable() const
```

Границы Ctags · строки 375–377

```
376 Возвращает _quadOffsetsTable
```

<a id="sym-1865046"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::print

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 381 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::print() const
```

Комментарий исходника

```
debug helper
```

<a id="sym-1865047"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasis

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 412 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasis(PatchHandle const & handle,REAL u,REAL v,REAL wP[],REAL wDu[]=0,REAL wDv[]=0,REAL wDuu[]=0,REAL wDuv[]=0,REAL wDvv[]=0) const
```

Комментарий исходника

```
\brief Evaluate basis functions for position and derivatives at a
given (u,v) parametric location of a patch.

@param handle  A patch handle identifying the sub-patch containing the
(u,v) location

@param u       Patch coordinate (in base face normalized space)

@param v       Patch coordinate (in base face normalized space)

@param wP      Weights (evaluated basis functions) for the position

@param wDu     Weights (evaluated basis functions) for derivative wrt u

@param wDv     Weights (evaluated basis functions) for derivative wrt v

@param wDuu    Weights (evaluated basis functions) for 2nd derivative wrt u

@param wDuv    Weights (evaluated basis functions) for 2nd derivative wrt u and v

@param wDvv    Weights (evaluated basis functions) for 2nd derivative wrt v
```

<a id="sym-1865048"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasis

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 418 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasis(PatchHandle const & handle,float u,float v,float wP[],float wDu[]=0,float wDv[]=0,float wDuu[]=0,float wDuv[]=0,float wDvv[]=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865106)

Комментарий исходника

```
\brief  An overloaded version to assist template parameter resolution
when explicitly declaring unused array arguments as 0.
```

<a id="sym-1865049"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasis

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 424 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasis(PatchHandle const & handle,double u,double v,double wP[],double wDu[]=0,double wDv[]=0,double wDuu[]=0,double wDuv[]=0,double wDvv[]=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865107)

Комментарий исходника

```
\brief  An overloaded version to assist template parameter resolution
when explicitly declaring unused array arguments as 0.
```

<a id="sym-1865050"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 451 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisVarying(PatchHandle const & handle,REAL u,REAL v,REAL wP[],REAL wDu[]=0,REAL wDv[]=0,REAL wDuu[]=0,REAL wDuv[]=0,REAL wDvv[]=0) const
```

Комментарий исходника

```
\brief Evaluate basis functions for a varying value and
derivatives at a given (u,v) parametric location of a patch.

@param handle  A patch handle identifying the sub-patch containing the
(u,v) location

@param u       Patch coordinate (in base face normalized space)

@param v       Patch coordinate (in base face normalized space)

@param wP      Weights (evaluated basis functions) for the position

@param wDu     Weights (evaluated basis functions) for derivative wrt u

@param wDv     Weights (evaluated basis functions) for derivative wrt v

@param wDuu    Weights (evaluated basis functions) for 2nd derivative wrt u

@param wDuv    Weights (evaluated basis functions) for 2nd derivative wrt u and v

@param wDvv    Weights (evaluated basis functions) for 2nd derivative wrt v
```

<a id="sym-1865051"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 457 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisVarying(PatchHandle const & handle,float u,float v,float wP[],float wDu[]=0,float wDv[]=0,float wDuu[]=0,float wDuv[]=0,float wDvv[]=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865108)

Комментарий исходника

```
\brief  An overloaded version to assist template parameter resolution
when explicitly declaring unused array arguments as 0.
```

<a id="sym-1865052"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 463 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisVarying(PatchHandle const & handle,double u,double v,double wP[],double wDu[]=0,double wDv[]=0,double wDuu[]=0,double wDuv[]=0,double wDvv[]=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865109)

Комментарий исходника

```
\brief  An overloaded version to assist template parameter resolution
when explicitly declaring unused array arguments as 0.
```

<a id="sym-1865053"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 492 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisFaceVarying(PatchHandle const & handle,REAL u,REAL v,REAL wP[],REAL wDu[]=0,REAL wDv[]=0,REAL wDuu[]=0,REAL wDuv[]=0,REAL wDvv[]=0,int channel=0) const
```

Комментарий исходника

```
\brief Evaluate basis functions for a face-varying value and
derivatives at a given (u,v) parametric location of a patch.

@param handle  A patch handle identifying the sub-patch containing the
(u,v) location

@param u       Patch coordinate (in base face normalized space)

@param v       Patch coordinate (in base face normalized space)

@param wP      Weights (evaluated basis functions) for the position

@param wDu     Weights (evaluated basis functions) for derivative wrt u

@param wDv     Weights (evaluated basis functions) for derivative wrt v

@param wDuu    Weights (evaluated basis functions) for 2nd derivative wrt u

@param wDuv    Weights (evaluated basis functions) for 2nd derivative wrt u and v

@param wDvv    Weights (evaluated basis functions) for 2nd derivative wrt v

@param channel face-varying channel
```

<a id="sym-1865054"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 499 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisFaceVarying(PatchHandle const & handle,float u,float v,float wP[],float wDu[]=0,float wDv[]=0,float wDuu[]=0,float wDuv[]=0,float wDvv[]=0,int channel=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865110)

Комментарий исходника

```
\brief  An overloaded version to assist template parameter resolution
when explicitly declaring unused array arguments as 0.
```

<a id="sym-1865055"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 506 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisFaceVarying(PatchHandle const & handle,double u,double v,double wP[],double wDu[]=0,double wDv[]=0,double wDuu[]=0,double wDuv[]=0,double wDvv[]=0,int channel=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865111)

Комментарий исходника

```
\brief  An overloaded version to assist template parameter resolution
when explicitly declaring unused array arguments as 0.
```

<a id="sym-1865056"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::PatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 517 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::PatchTable(int maxvalence)
```

Комментарий исходника

```
Factory constructor
```

<a id="sym-1865057"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 519 · prototype

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchIndex(int array,int patch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1865058"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchParams

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 521 · prototype

```
PatchParamArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchParams(int arrayIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865059"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getSharpnessIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 523 · prototype

```
Index * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getSharpnessIndices(Index arrayIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865060"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getSharpnessValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 524 · prototype

```
float * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getSharpnessValues(Index arrayIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865061"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::PatchArray::PatchArray

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 532 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::PatchArray::PatchArray(PatchDescriptor d,int np,Index v,Index p,Index qo)
```

AST · строки 532–534

```
532 Инициализирует — : desc(d), numPatches(np), vertIndex(v), patchIndex(p), quadOffsetIndex (qo)
534 Пустое тело функции.
```

<a id="sym-1865062"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::PatchArray::print

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 536 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::PatchArray::print() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1865063"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchArray

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 549 · prototype

```
PatchArray & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchArray(Index arrayIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865064"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchArray

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 550 · prototype

```
PatchArray const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchArray(Index arrayIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1865065"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::reservePatchArrays

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 552 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::reservePatchArrays(int numPatchArrays)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865066"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::pushPatchArray

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 553 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::pushPatchArray(PatchDescriptor desc,int npatches,Index * vidx,Index * pidx,Index * qoidx=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865067"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchArrayVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 556 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchArrayVertices(int arrayIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865068"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::findPatchArray

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 558 · prototype

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::findPatchArray(PatchDescriptor desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865069"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchArrayVaryingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 564 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchArrayVaryingVertices(int arrayIndex)
```

Комментарий исходника

```

Varying patch arrays
```

<a id="sym-1865070"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::allocateVaryingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 566 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::allocateVaryingVertices(PatchDescriptor desc,int numPatches)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865071"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::populateVaryingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 568 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::populateVaryingVertices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1865072"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getFVarPatchChannel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 611 · prototype

```
FVarPatchChannel & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getFVarPatchChannel(int channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865073"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getFVarPatchChannel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 612 · prototype

```
FVarPatchChannel const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getFVarPatchChannel(int channel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1865074"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::allocateFVarPatchChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 614 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::allocateFVarPatchChannels(int numChannels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865075"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::allocateFVarPatchChannelValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 615 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::allocateFVarPatchChannelValues(PatchDescriptor regDesc,PatchDescriptor irregDesc,int numPatches,int channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865076"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::setFVarPatchChannelLinearInterpolation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 620 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::setFVarPatchChannelLinearInterpolation(Sdc::Options::FVarLinearInterpolation interpolation,int channel)
```

Комментарий исходника

```
deprecated
```

<a id="sym-1865077"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 623 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getFVarValues(int channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865078"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 624 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchFVarValues(int patch,int channel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1865079"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getFVarPatchParams

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 626 · prototype

```
PatchParamArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getFVarPatchParams(int channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865080"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchFVarPatchParam

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 627 · prototype

```
PatchParam OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::getPatchFVarPatchParam(int patch,int channel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1865081"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::StencilTablePtr

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 648 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::StencilTablePtr()
```

Выполняет присваивание _fPtr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 648–648

```
648 Записывает в _fPtr значение 0
```

<a id="sym-1865082"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::StencilTablePtr

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 649 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::StencilTablePtr(float_type * ptr)
```

Выполняет присваивание _fPtr из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 649–649

```
649 Записывает в _fPtr значение ptr
```

<a id="sym-1865083"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::StencilTablePtr

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 650 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::StencilTablePtr(double_type * ptr)
```

Выполняет присваивание _dPtr из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 650–650

```
650 Записывает в _dPtr значение ptr
```

<a id="sym-1865084"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::operator bool

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 652 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::operator bool() const
```

Результат определяет оператор != для левого операнда _fPtr и правого операнда 0.

Границы Ctags · строки 652–652

```
652 Возвращает _fPtr != 0
```

<a id="sym-1865085"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Set

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 654 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Set()
```

Выполняет присваивание _fPtr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 654–654

```
654 Записывает в _fPtr значение 0
```

<a id="sym-1865086"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Set

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 655 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Set(float_type * ptr)
```

Выполняет присваивание _fPtr из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 655–655

```
655 Записывает в _fPtr значение ptr
```

<a id="sym-1865087"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Set

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 656 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Set(double_type * ptr)
```

Выполняет присваивание _dPtr из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 656–656

```
656 Записывает в _dPtr значение ptr
```

<a id="sym-1865088"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Get

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 658 · prototype

```
StencilTableReal<REAL> * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Get() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1865089"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Get

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 726 · function

```
StencilTableReal<float> * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Get() const
```

Границы Ctags · строки 726–726

```
726 Возвращает _fPtr
```

<a id="sym-1865090"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Get

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 729 · function

```
StencilTableReal<double> * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::StencilTablePtr::Get() const
```

Границы Ctags · строки 729–729

```
729 Возвращает _dPtr
```

<a id="sym-1865091"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointStencilPrecisionMatchesType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 732 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointStencilPrecisionMatchesType() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_FAR_PATCH_TABLE_H
```

Возвращает результат применения оператора ! к _vertexPrecisionIsDouble.

Границы Ctags · строки 732–734

```
733 Возвращает !_vertexPrecisionIsDouble
```

<a id="sym-1865092"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointVaryingStencilPrecisionMatchesType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 736 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointVaryingStencilPrecisionMatchesType() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_FAR_PATCH_TABLE_H
```

Возвращает результат применения оператора ! к _varyingPrecisionIsDouble.

Границы Ctags · строки 736–738

```
737 Возвращает !_varyingPrecisionIsDouble
```

<a id="sym-1865093"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointFaceVaryingStencilPrecisionMatchesType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 740 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointFaceVaryingStencilPrecisionMatchesType() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_FAR_PATCH_TABLE_H
```

Возвращает результат применения оператора ! к _faceVaryingPrecisionIsDouble.

Границы Ctags · строки 740–742

```
741 Возвращает !_faceVaryingPrecisionIsDouble
```

<a id="sym-1865094"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointStencilPrecisionMatchesType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 745 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointStencilPrecisionMatchesType() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_FAR_PATCH_TABLE_H
```

Границы Ctags · строки 745–747

```
746 Возвращает _vertexPrecisionIsDouble
```

<a id="sym-1865095"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointVaryingStencilPrecisionMatchesType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 749 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointVaryingStencilPrecisionMatchesType() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_FAR_PATCH_TABLE_H
```

Границы Ctags · строки 749–751

```
750 Возвращает _varyingPrecisionIsDouble
```

<a id="sym-1865096"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointFaceVaryingStencilPrecisionMatchesType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 753 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::LocalPointFaceVaryingStencilPrecisionMatchesType() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_FAR_PATCH_TABLE_H
```

Границы Ctags · строки 753–755

```
754 Возвращает _faceVaryingPrecisionIsDouble
```

<a id="sym-1865097"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 761 · function

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointStencilTable() const
```

AST · строки 761–764

```
762 Вызывает assert(LocalPointStencilPrecisionMatchesType<float>())
763 Возвращает reinterpret_cast<StencilTable const *>(_localPointStencils.Get<float>())
```

<a id="sym-1865098"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointVaryingStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 766 · function

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointVaryingStencilTable() const
```

AST · строки 766–770

```
767 Вызывает assert(LocalPointVaryingStencilPrecisionMatchesType<float>())
768 Возвращает reinterpret_cast<StencilTable const *>( _localPointVaryingStencils.Get<float>())
```

<a id="sym-1865099"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointFaceVaryingStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 772 · function

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointFaceVaryingStencilTable(int channel) const
```

AST · строки 772–779

```
773 Вызывает assert(LocalPointFaceVaryingStencilPrecisionMatchesType<float>())
774 Если (channel >= 0 && channel < (int)_localPointFaceVaryingStencils.size())
775   Возвращает reinterpret_cast<StencilTable const *>( _localPointFaceVaryingStencils[channel].Get<float>())
778 Возвращает NULL
```

<a id="sym-1865100"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 783 · function

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointStencilTable() const
```

AST · строки 783–786

```
784 Вызывает assert(LocalPointStencilPrecisionMatchesType<REAL>())
785 Возвращает _localPointStencils.Get<REAL>()
```

<a id="sym-1865101"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointVaryingStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 789 · function

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointVaryingStencilTable() const
```

AST · строки 789–792

```
790 Вызывает assert(LocalPointVaryingStencilPrecisionMatchesType<REAL>())
791 Возвращает _localPointVaryingStencils.Get<REAL>()
```

<a id="sym-1865102"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointFaceVaryingStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 795 · function

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetLocalPointFaceVaryingStencilTable(int channel) const
```

AST · строки 795–801

```
796 Вызывает assert(LocalPointFaceVaryingStencilPrecisionMatchesType<REAL>())
797 Если (channel >= 0 && channel < (int)_localPointFaceVaryingStencils.size())
798   Возвращает _localPointFaceVaryingStencils[channel].Get<REAL>()
800 Возвращает NULL
```

<a id="sym-1865103"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 809 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValues(T const * src,T * dst) const
```

AST · строки 809–814

```
810 Вызывает assert(LocalPointStencilPrecisionMatchesType<float>())
811 Если (_localPointStencils)
812   Вызывает _localPointStencils.Get<float>()->UpdateValues(src, dst)
```

<a id="sym-1865104"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValuesVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 818 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValuesVarying(T const * src,T * dst) const
```

AST · строки 818–823

```
819 Вызывает assert(LocalPointVaryingStencilPrecisionMatchesType<float>())
820 Если (_localPointVaryingStencils)
821   Вызывает _localPointVaryingStencils.Get<float>()->UpdateValues(src, dst)
```

<a id="sym-1865105"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValuesFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 827 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::ComputeLocalPointValuesFaceVarying(T const * src,T * dst,int channel) const
```

AST · строки 827–834

```
828 Вызывает assert(LocalPointFaceVaryingStencilPrecisionMatchesType<float>())
829 Если (channel >= 0 && channel < (int)_localPointFaceVaryingStencils.size())
830   Если (_localPointFaceVaryingStencils[channel])
831     Вызывает _localPointFaceVaryingStencils[channel].Get<float>()->UpdateValues(src, dst)
```

<a id="sym-1865106"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasis

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 841 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasis(PatchHandle const & handle,float u,float v,float wP[],float wDu[],float wDv[],float wDuu[],float wDuv[],float wDvv[]) const
```

AST · строки 841–846

```
845 Вызывает EvaluateBasis<float>(handle, u, v, wP, wDu, wDv, wDuu, wDuv, wDvv)
```

<a id="sym-1865107"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasis

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 848 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasis(PatchHandle const & handle,double u,double v,double wP[],double wDu[],double wDv[],double wDuu[],double wDuv[],double wDvv[]) const
```

AST · строки 848–853

```
852 Вызывает EvaluateBasis<double>(handle, u, v, wP, wDu, wDv, wDuu, wDuv, wDvv)
```

<a id="sym-1865108"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 856 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisVarying(PatchHandle const & handle,float u,float v,float wP[],float wDu[],float wDv[],float wDuu[],float wDuv[],float wDvv[]) const
```

AST · строки 856–861

```
860 Вызывает EvaluateBasisVarying<float>(handle, u, v, wP, wDu, wDv, wDuu, wDuv, wDvv)
```

<a id="sym-1865109"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 863 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisVarying(PatchHandle const & handle,double u,double v,double wP[],double wDu[],double wDv[],double wDuu[],double wDuv[],double wDvv[]) const
```

AST · строки 863–868

```
867 Вызывает EvaluateBasisVarying<double>(handle, u, v, wP, wDu, wDv, wDuu, wDuv, wDvv)
```

<a id="sym-1865110"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 871 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisFaceVarying(PatchHandle const & handle,float u,float v,float wP[],float wDu[],float wDv[],float wDuu[],float wDuv[],float wDvv[],int channel) const
```

AST · строки 871–876

```
875 Вызывает EvaluateBasisFaceVarying<float>(handle, u, v, wP, wDu, wDv, wDuu, wDuv, wDvv, channel)
```

<a id="sym-1865111"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 878 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::EvaluateBasisFaceVarying(PatchHandle const & handle,double u,double v,double wP[],double wDu[],double wDv[],double wDuu[],double wDuv[],double wDvv[],int channel) const
```

AST · строки 878–883

```
882 Вызывает EvaluateBasisFaceVarying<double>(handle, u, v, wP, wDu, wDv, wDuu, wDuv, wDvv, channel)
```

<a id="sym-1865112"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::Options

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 46 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::Options(unsigned int maxIsolation=10)
```

AST · строки 46–65

```
46 Инициализирует — : generateAllLevels(false), includeBaseLevelIndices(true), includeFVarBaseLevelIndices(false), triangulateQuads(false), useSingleCreasePatch(false), useInfSharpPatch(false), maxIsolationLevel(maxIsolation & 0xf), endCapType(ENDCAP_GREGORY_BASIS), shareEndCapPatchPoints(true), generateVaryingTables(true), generateVaryingLocalPoints(true), generateFVarTables(false), patchPrecisionDouble(false), fvarPatchPrecisionDouble(false), generateFVarLegacyLinearPatches(true), generateLegacySharpCornerPatches(true), numFVarChannels(-1), fvarChannelIndices(0)
65 Пустое тело функции.
```

<a id="sym-1865113"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::GetEndCapType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 68 · function

```
EndCapType OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::GetEndCapType() const
```

AST · строки 68–68

```
68 Возвращает (EndCapType)endCapType
```

<a id="sym-1865114"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetEndCapType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 71 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetEndCapType(EndCapType e)
```

AST · строки 71–71

```
71 Записывает в endCapType значение e & 0x7
```

<a id="sym-1865115"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetMaxIsolationLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 74 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetMaxIsolationLevel(unsigned int level)
```

AST · строки 74–74

```
74 Записывает в maxIsolationLevel значение level & 0xf
```

<a id="sym-1865116"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetPatchPrecision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 77 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetPatchPrecision()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1866.md#sym-1865124) · [вариант 2](symbols-1866.md#sym-1865126)

Комментарий исходника

```
\brief Set precision of vertex patches
```

<a id="sym-1865117"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetFVarPatchPrecision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 80 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetFVarPatchPrecision()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1866.md#sym-1865125) · [вариант 2](symbols-1866.md#sym-1865127)

Комментарий исходника

```
\brief Set precision of face-varying patches
```

<a id="sym-1865118"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::GetRefineAdaptiveOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 83 · function

```
TopologyRefiner::AdaptiveOptions OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::GetRefineAdaptiveOptions() const
```

AST · строки 83–91

```
84 Объявляет — TopologyRefiner::AdaptiveOptions adaptiveOptions(maxIsolationLevel);
86 Записывает в adaptiveOptions.useInfSharpPatch значение useInfSharpPatch
87 Записывает в adaptiveOptions.useSingleCreasePatch значение useSingleCreasePatch
88 Записывает в adaptiveOptions.considerFVarChannels значение generateFVarTables && !generateFVarLegacyLinearPatches
90 Возвращает adaptiveOptions
```

<a id="sym-1865119"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 158 · prototype

```
PatchTable * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Create(TopologyRefiner const & refiner,Options options=Options (),ConstIndexArray selectedFaces=ConstIndexArray ())
```

Комментарий исходника

```
\brief Instantiates a PatchTable from a client-provided TopologyRefiner.

A PatchTable can be constructed from a TopologyRefiner that has been
either adaptively or uniformly refined.  In both cases, the resulting
patches reference vertices in the various refined levels by index,
and those indices accumulate with the levels in different ways.

For adaptively refined patches, patches are defined at different levels,
including the base level, so the indices of patch vertices include
vertices from all levels.  A sparse set of patches can be created by
restricting the patches generated to those descending from a given set
of faces at the base level.  This sparse set of base faces is expected
to be a subset of the faces that were adaptively refined in the given
TopologyRefiner, otherwise results are undefined.

For uniformly refined patches, all patches are completely defined within
the last level.  There is often no use for intermediate levels and they
can usually be ignored.  Indices of patch vertices might therefore be
expected to be defined solely within the last level.  While this is true
for face-varying patches, for historical reasons it is not the case for
vertex and varying patches.  Indices for vertex and varying patches include
the base level in addition to the last level while indices for face-varying
patches include only the last level.

@param refiner        TopologyRefiner from which to generate patches

@param options        Options controlling the creation of the table

@param selectedFaces  Only create patches for the given set of base faces.

@return               A new instance of PatchTable
```

<a id="sym-1865120"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::PatchFaceTag::clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 186 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::PatchFaceTag::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1865121"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::PatchFaceTag::assignBoundaryPropertiesFromEdgeMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 187 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::PatchFaceTag::assignBoundaryPropertiesFromEdgeMask(int boundaryEdgeMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865122"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::PatchFaceTag::assignBoundaryPropertiesFromVertexMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 188 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::PatchFaceTag::assignBoundaryPropertiesFromVertexMask(int boundaryVertexMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865123"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::PatchFaceTag::assignTransitionPropertiesFromEdgeMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 189 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::PatchFaceTag::assignTransitionPropertiesFromEdgeMask(int boundaryVertexMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865124"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetPatchPrecision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 195 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetPatchPrecision()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_FAR_PATCH_TABLE_FACTORY_H
```

Выполняет присваивание patchPrecisionDouble из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 195–197

```
196 Записывает в patchPrecisionDouble значение false
```

<a id="sym-1865125"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetFVarPatchPrecision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 198 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetFVarPatchPrecision()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_FAR_PATCH_TABLE_FACTORY_H
```

Выполняет присваивание fvarPatchPrecisionDouble из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 198–200

```
199 Записывает в fvarPatchPrecisionDouble значение false
```

<a id="sym-1865126"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetPatchPrecision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 202 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetPatchPrecision()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_FAR_PATCH_TABLE_FACTORY_H
```

Выполняет присваивание patchPrecisionDouble из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 202–204

```
203 Записывает в patchPrecisionDouble значение true
```

<a id="sym-1865127"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetFVarPatchPrecision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTableFactory.h, строка 205 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTableFactory::Options::SetFVarPatchPrecision()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENSUBDIV3_FAR_PATCH_TABLE_FACTORY_H
```

Выполняет присваивание fvarPatchPrecisionDouble из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 205–207

```
206 Записывает в fvarPatchPrecisionDouble значение true
```

<a id="sym-1865128"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::PrimvarRefinerReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 42 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::PrimvarRefinerReal(TopologyRefiner const & refiner)
```

AST · строки 42–42

```
42 Инициализирует — : _refiner(refiner)
42 Пустое тело функции.
```

<a id="sym-1865129"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::~PrimvarRefinerReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 43 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::~PrimvarRefinerReal()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1865130"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::GetTopologyRefiner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 45 · function

```
TopologyRefiner const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::GetTopologyRefiner() const
```

Границы Ctags · строки 45–45

```
45 Возвращает _refiner
```

<a id="sym-1865131"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Interpolate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 96 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Interpolate(int level,T const & src,U & dst) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865164)

Комментарий исходника

```
\brief Apply vertex interpolation weights to a primvar buffer for a single
level of refinement.

The destination buffer must allocate an array of data for all the
refined vertices, i.e. at least refiner.GetLevel(level).GetNumVertices()

@param level  The refinement level

@param src    Source primvar buffer (\ref templating control vertex data)

@param dst    Destination primvar buffer (\ref templating refined vertex data)
```

<a id="sym-1865132"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 113 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateVarying(int level,T const & src,U & dst) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865170)

Комментарий исходника

```
\brief Apply only varying interpolation weights to a primvar buffer
for a single level of refinement.

This method can useful if the varying primvar data does not need to be
re-computed over time.

The destination buffer must allocate an array of data for all the
refined vertices, i.e. at least refiner.GetLevel(level).GetNumVertices()

@param level  The refinement level

@param src    Source primvar buffer (\ref templating control vertex data)

@param dst    Destination primvar buffer (\ref templating refined vertex data)
```

<a id="sym-1865133"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateFaceUniform

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 131 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateFaceUniform(int level,T const & src,U & dst) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865169)

Комментарий исходника

```
\brief Refine uniform (per-face) primvar data between levels.

Data is simply copied from a parent face to its child faces and does not involve
any weighting.  Setting the source primvar data for the base level to be the index
of each face allows the propagation of the base face to primvar data for child
faces in all levels.

The destination buffer must allocate an array of data for all the refined faces,
i.e. at least refiner.GetLevel(level).GetNumFaces()

@param level  The refinement level

@param src    Source primvar buffer

@param dst    Destination primvar buffer
```

<a id="sym-1865134"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 144 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateFaceVarying(int level,T const & src,U & dst,int channel=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865165)

Комментарий исходника

```
\brief Apply face-varying interpolation weights to a primvar buffer
associated with a particular face-varying channel.

Unlike vertex and varying primvar buffers, there is not a 1-to-1 correspondence
between vertices and face-varying values -- typically there are more face-varying
values than vertices.  Each face-varying channel is also independent in how its
values relate to the vertices.

The destination buffer must allocate an array of data for all the refined values,
i.e. at least refiner.GetLevel(level).GetNumFVarValues(channel).
```

<a id="sym-1865135"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Limit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 158 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Limit(T const & src,U & dstPos) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865166)

Комментарий исходника

```
\brief Apply limit weights to a primvar buffer

The source buffer must refer to an array of previously interpolated
vertex data for the last refinement level.  The destination buffer
must allocate an array for all vertices at the last refinement level,
i.e. at least refiner.GetLevel(refiner.GetMaxLevel()).GetNumVertices()

@param src     Source primvar buffer (refined data) for last level

@param dstPos  Destination primvar buffer (data at the limit)
```

<a id="sym-1865136"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Limit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 161 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Limit(T const & src,U & dstPos,U1 & dstTan1,U2 & dstTan2) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865167)

<a id="sym-1865137"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::LimitFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 163 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::LimitFaceVarying(T const & src,U & dst,int channel=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865168)

<a id="sym-1865138"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::PrimvarRefinerReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 171 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::PrimvarRefinerReal(PrimvarRefinerReal const & src)
```

AST · строки 171–171

```
171 Инициализирует — : _refiner(src._refiner)
171 Пустое тело функции.
```

<a id="sym-1865139"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 172 · function

```
PrimvarRefinerReal & OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::operator =(PrimvarRefinerReal const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 172–172

```
172 Возвращает *this
```

<a id="sym-1865140"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 174 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromFaces(int,T const &,U &) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865171)

<a id="sym-1865141"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 175 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromEdges(int,T const &,U &) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865172)

<a id="sym-1865142"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromVerts

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 176 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromVerts(int,T const &,U &) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865173)

<a id="sym-1865143"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 178 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromFaces(int,T const &,U &,int) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865174)

<a id="sym-1865144"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 179 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromEdges(int,T const &,U &,int) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865175)

<a id="sym-1865145"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromVerts

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 180 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromVerts(int,T const &,U &,int) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865176)

<a id="sym-1865146"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::limit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 183 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::limit(T const & src,U & pos,U1 * tan1,U2 * tan2) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865177)

<a id="sym-1865147"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::limitFVar

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 186 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::limitFVar(T const & src,U & dst,int channel) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865178)

<a id="sym-1865148"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::Mask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 200 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::Mask(Weight * v,Weight * e,Weight * f)
```

AST · строки 200–204

```
200 Инициализирует — : _vertWeights(v), _edgeWeights(e), _faceWeights(f), _vertCount(0), _edgeCount(0), _faceCount(0), _faceWeightsForFaceCenters(false)
204 Пустое тело функции.
```

<a id="sym-1865149"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::~Mask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 206 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::~Mask()
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-1865150"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::GetNumVertexWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 209 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::GetNumVertexWeights() const
```

AST · строки 209–209

```
209 Возвращает _vertCount
```

<a id="sym-1865151"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::GetNumEdgeWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 210 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::GetNumEdgeWeights() const
```

AST · строки 210–210

```
210 Возвращает _edgeCount
```

<a id="sym-1865152"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::GetNumFaceWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 211 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::GetNumFaceWeights() const
```

AST · строки 211–211

```
211 Возвращает _faceCount
```

<a id="sym-1865153"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::SetNumVertexWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 213 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::SetNumVertexWeights(int count)
```

Выполняет присваивание _vertCount из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–213

```
213 Записывает в _vertCount значение count
```

<a id="sym-1865154"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::SetNumEdgeWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 214 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::SetNumEdgeWeights(int count)
```

Выполняет присваивание _edgeCount из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–214

```
214 Записывает в _edgeCount значение count
```

<a id="sym-1865155"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::SetNumFaceWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 215 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::SetNumFaceWeights(int count)
```

Выполняет присваивание _faceCount из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–215

```
215 Записывает в _faceCount значение count
```

<a id="sym-1865156"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::VertexWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 217 · function

```
Weight const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::VertexWeight(int index) const
```

Возвращает результат индексирования _vertWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _vertWeights.

Границы Ctags · строки 217–217

```
217 Возвращает _vertWeights[index]
```

<a id="sym-1865157"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::EdgeWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 218 · function

```
Weight const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::EdgeWeight(int index) const
```

Возвращает результат индексирования _edgeWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _edgeWeights.

Границы Ctags · строки 218–218

```
218 Возвращает _edgeWeights[index]
```

<a id="sym-1865158"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::FaceWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 219 · function

```
Weight const & OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::FaceWeight(int index) const
```

Возвращает результат индексирования _faceWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _faceWeights.

Границы Ctags · строки 219–219

```
219 Возвращает _faceWeights[index]
```

<a id="sym-1865159"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::VertexWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 221 · function

```
Weight & OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::VertexWeight(int index)
```

Возвращает результат индексирования _vertWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _vertWeights.

Границы Ctags · строки 221–221

```
221 Возвращает _vertWeights[index]
```

<a id="sym-1865160"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::EdgeWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 222 · function

```
Weight & OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::EdgeWeight(int index)
```

Возвращает результат индексирования _edgeWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _edgeWeights.

Границы Ctags · строки 222–222

```
222 Возвращает _edgeWeights[index]
```

<a id="sym-1865161"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::FaceWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 223 · function

```
Weight & OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::FaceWeight(int index)
```

Возвращает результат индексирования _faceWeights значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _faceWeights.

Границы Ctags · строки 223–223

```
223 Возвращает _faceWeights[index]
```

<a id="sym-1865162"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::AreFaceWeightsForFaceCenters

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 225 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::AreFaceWeightsForFaceCenters() const
```

AST · строки 225–225

```
225 Возвращает _faceWeightsForFaceCenters
```

<a id="sym-1865163"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::SetFaceWeightsForFaceCenters

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 226 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Mask::SetFaceWeightsForFaceCenters(bool on)
```

Выполняет присваивание _faceWeightsForFaceCenters из on. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–226

```
226 Записывает в _faceWeightsForFaceCenters значение on
```

<a id="sym-1865164"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Interpolate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 250 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Interpolate(int level,T const & src,U & dst) const
```

AST · строки 250–271

```
252 Вызывает assert(level>0 && level<=(int)_refiner._refinements.size())
254 Выбор ветви — switch (_refiner._subdivType)
255   Ветка Sdc::SCHEME_CATMARK
256     Вызывает interpFromFaces<Sdc::SCHEME_CATMARK>(level, src, dst)
257     Вызывает interpFromEdges<Sdc::SCHEME_CATMARK>(level, src, dst)
258     Вызывает interpFromVerts<Sdc::SCHEME_CATMARK>(level, src, dst)
259     Выходит из ближайшего цикла или switch — break;
260   Ветка Sdc::SCHEME_LOOP
261     Вызывает interpFromFaces<Sdc::SCHEME_LOOP>(level, src, dst)
262     Вызывает interpFromEdges<Sdc::SCHEME_LOOP>(level, src, dst)
263     Вызывает interpFromVerts<Sdc::SCHEME_LOOP>(level, src, dst)
264     Выходит из ближайшего цикла или switch — break;
265   Ветка Sdc::SCHEME_BILINEAR
266     Вызывает interpFromFaces<Sdc::SCHEME_BILINEAR>(level, src, dst)
267     Вызывает interpFromEdges<Sdc::SCHEME_BILINEAR>(level, src, dst)
268     Вызывает interpFromVerts<Sdc::SCHEME_BILINEAR>(level, src, dst)
269     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1865165"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 276 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateFaceVarying(int level,T const & src,U & dst,int channel) const
```

AST · строки 276–297

```
278 Вызывает assert(level>0 && level<=(int)_refiner._refinements.size())
280 Выбор ветви — switch (_refiner._subdivType)
281   Ветка Sdc::SCHEME_CATMARK
282     Вызывает interpFVarFromFaces<Sdc::SCHEME_CATMARK>(level, src, dst, channel)
283     Вызывает interpFVarFromEdges<Sdc::SCHEME_CATMARK>(level, src, dst, channel)
284     Вызывает interpFVarFromVerts<Sdc::SCHEME_CATMARK>(level, src, dst, channel)
285     Выходит из ближайшего цикла или switch — break;
286   Ветка Sdc::SCHEME_LOOP
287     Вызывает interpFVarFromFaces<Sdc::SCHEME_LOOP>(level, src, dst, channel)
288     Вызывает interpFVarFromEdges<Sdc::SCHEME_LOOP>(level, src, dst, channel)
289     Вызывает interpFVarFromVerts<Sdc::SCHEME_LOOP>(level, src, dst, channel)
290     Выходит из ближайшего цикла или switch — break;
291   Ветка Sdc::SCHEME_BILINEAR
292     Вызывает interpFVarFromFaces<Sdc::SCHEME_BILINEAR>(level, src, dst, channel)
293     Вызывает interpFVarFromEdges<Sdc::SCHEME_BILINEAR>(level, src, dst, channel)
294     Вызывает interpFVarFromVerts<Sdc::SCHEME_BILINEAR>(level, src, dst, channel)
295     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1865166"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Limit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 302 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Limit(T const & src,U & dst) const
```

AST · строки 302–322

```
304 Если (_refiner.getLevel(_refiner.GetMaxLevel()).getNumVertexEdgesTotal() == 0)
305   Вызывает Error(FAR_RUNTIME_ERROR, "Failure in PrimvarRefiner::Limit() -- " "last level of refinement does not include full topology.")
308   Завершает вызов без значения
311 Выбор ветви — switch (_refiner._subdivType)
312   Ветка Sdc::SCHEME_CATMARK
313     Вызывает limit<Sdc::SCHEME_CATMARK>(src, dst, (U*)0, (U*)0)
314     Выходит из ближайшего цикла или switch — break;
315   Ветка Sdc::SCHEME_LOOP
316     Вызывает limit<Sdc::SCHEME_LOOP>(src, dst, (U*)0, (U*)0)
317     Выходит из ближайшего цикла или switch — break;
318   Ветка Sdc::SCHEME_BILINEAR
319     Вызывает limit<Sdc::SCHEME_BILINEAR>(src, dst, (U*)0, (U*)0)
320     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1865167"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Limit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 327 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::Limit(T const & src,U & dstPos,U1 & dstTan1,U2 & dstTan2) const
```

AST · строки 327–347

```
329 Если (_refiner.getLevel(_refiner.GetMaxLevel()).getNumVertexEdgesTotal() == 0)
330   Вызывает Error(FAR_RUNTIME_ERROR, "Failure in PrimvarRefiner::Limit() -- " "last level of refinement does not include full topology.")
333   Завершает вызов без значения
336 Выбор ветви — switch (_refiner._subdivType)
337   Ветка Sdc::SCHEME_CATMARK
338     Вызывает limit<Sdc::SCHEME_CATMARK>(src, dstPos, &dstTan1, &dstTan2)
339     Выходит из ближайшего цикла или switch — break;
340   Ветка Sdc::SCHEME_LOOP
341     Вызывает limit<Sdc::SCHEME_LOOP>(src, dstPos, &dstTan1, &dstTan2)
342     Выходит из ближайшего цикла или switch — break;
343   Ветка Sdc::SCHEME_BILINEAR
344     Вызывает limit<Sdc::SCHEME_BILINEAR>(src, dstPos, &dstTan1, &dstTan2)
345     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1865168"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::LimitFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 352 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::LimitFaceVarying(T const & src,U & dst,int channel) const
```

AST · строки 352–372

```
354 Если (_refiner.getLevel(_refiner.GetMaxLevel()).getNumVertexEdgesTotal() == 0)
355   Вызывает Error(FAR_RUNTIME_ERROR, "Failure in PrimvarRefiner::LimitFaceVarying() -- " "last level of refinement does not include full topology.")
358   Завершает вызов без значения
361 Выбор ветви — switch (_refiner._subdivType)
362   Ветка Sdc::SCHEME_CATMARK
363     Вызывает limitFVar<Sdc::SCHEME_CATMARK>(src, dst, channel)
364     Выходит из ближайшего цикла или switch — break;
365   Ветка Sdc::SCHEME_LOOP
366     Вызывает limitFVar<Sdc::SCHEME_LOOP>(src, dst, channel)
367     Выходит из ближайшего цикла или switch — break;
368   Ветка Sdc::SCHEME_BILINEAR
369     Вызывает limitFVar<Sdc::SCHEME_BILINEAR>(src, dst, channel)
370     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1865169"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateFaceUniform

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 377 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateFaceUniform(int level,T const & src,U & dst) const
```

AST · строки 377–390

```
379 Вызывает assert(level>0 && level<=(int)_refiner._refinements.size())
381 Объявляет — Vtr::internal::Refinement const & refinement = _refiner.getRefinement(level-1);
382 Объявляет — Vtr::internal::Level const & child = refinement.child();
384 Цикл — for (int cFace = 0; cFace < child.getNumFaces(); ++cFace)
386   Объявляет — Vtr::Index pFace = refinement.getChildFaceParentFace(cFace);
388   Записывает в dst[cFace] значение src[pFace]
```

<a id="sym-1865170"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 395 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::InterpolateVarying(int level,T const & src,U & dst) const
```

AST · строки 395–448

```
397 Вызывает assert(level>0 && level<=(int)_refiner._refinements.size())
399 Объявляет — Vtr::internal::Refinement const & refinement = _refiner.getRefinement(level-1);
400 Объявляет — Vtr::internal::Level const & parent = refinement.parent();
406 Если (refinement.getNumChildVerticesFromFaces() > 0)
408   Цикл — for (int face = 0; face < parent.getNumFaces(); ++face)
410     Объявляет — Vtr::Index cVert = refinement.getFaceChildVertex(face);
411     Если (Vtr::IndexIsValid(cVert))
414       Объявляет — ConstIndexArray fVerts = parent.getFaceVertices(face);
416       Объявляет — Weight fVaryingWeight = 1.0f / (Weight) fVerts.size();
418       Вызывает dst[cVert].Clear()
419       Цикл — for (int i = 0; i < fVerts.size(); ++i)
420         Вызывает dst[cVert].AddWithWeight(src[fVerts[i]], fVaryingWeight)
425 Цикл — for (int edge = 0; edge < parent.getNumEdges(); ++edge)
427   Объявляет — Vtr::Index cVert = refinement.getEdgeChildVertex(edge);
428   Если (Vtr::IndexIsValid(cVert))
431     Объявляет — ConstIndexArray eVerts = parent.getEdgeVertices(edge);
433     Вызывает dst[cVert].Clear()
434     Вызывает dst[cVert].AddWithWeight(src[eVerts[0]], 0.5f)
435     Вызывает dst[cVert].AddWithWeight(src[eVerts[1]], 0.5f)
438 Цикл — for (int vert = 0; vert < parent.getNumVertices(); ++vert)
440   Объявляет — Vtr::Index cVert = refinement.getVertexChildVertex(vert);
441   Если (Vtr::IndexIsValid(cVert))
444     Вызывает dst[cVert].Clear()
445     Вызывает dst[cVert].AddWithWeight(src[vert], 1.0f)
```

<a id="sym-1865171"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 458 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromFaces(int level,T const & src,U & dst) const
```

AST · строки 458–491

```
460 Объявляет — Vtr::internal::Refinement const & refinement = _refiner.getRefinement(level-1);
461 Объявляет — Vtr::internal::Level const & parent = refinement.parent();
463 Если (refinement.getNumChildVerticesFromFaces() == 0)
463   Завершает вызов без значения
465 Объявляет — Sdc::Scheme<SCHEME> scheme(_refiner._subdivOptions);
467 Объявляет — Vtr::internal::StackBuffer<Weight,16> fVertWeights(parent.getMaxValence());
469 Цикл — for (int face = 0; face < parent.getNumFaces(); ++face)
471   Объявляет — Vtr::Index cVert = refinement.getFaceChildVertex(face);
472   Если (!Vtr::IndexIsValid(cVert))
473     Переходит к следующей итерации — continue;
476   Объявляет — ConstIndexArray fVerts = parent.getFaceVertices(face);
478   Объявляет — Mask fMask(fVertWeights, 0, 0);
479   Объявляет — Vtr::internal::FaceInterface fHood(fVerts.size());
481   Вызывает scheme.ComputeFaceVertexMask(fHood, fMask)
484   Вызывает dst[cVert].Clear()
486   Цикл — for (int i = 0; i < fVerts.size(); ++i)
488     Вызывает dst[cVert].AddWithWeight(src[fVerts[i]], fVertWeights[i])
```

<a id="sym-1865172"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 496 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromEdges(int level,T const & src,U & dst) const
```

AST · строки 496–561

```
498 Объявляет — Vtr::internal::Refinement const & refinement = _refiner.getRefinement(level-1);
499 Объявляет — Vtr::internal::Level const & parent = refinement.parent();
500 Объявляет — Vtr::internal::Level const & child = refinement.child();
502 Объявляет — Sdc::Scheme<SCHEME> scheme(_refiner._subdivOptions);
504 Объявляет — Vtr::internal::EdgeInterface eHood(parent);
506 Объявляет — Weight eVertWeights[2];
507 Объявляет — Vtr::internal::StackBuffer<Weight,8> eFaceWeights(parent.getMaxEdgeFaces());
509 Цикл — for (int edge = 0; edge < parent.getNumEdges(); ++edge)
511   Объявляет — Vtr::Index cVert = refinement.getEdgeChildVertex(edge);
512   Если (!Vtr::IndexIsValid(cVert))
513     Переходит к следующей итерации — continue;
516   Объявляет — ConstIndexArray eVerts = parent.getEdgeVertices(edge), eFaces = parent.getEdgeFaces(edge);
519   Объявляет — Mask eMask(eVertWeights, 0, eFaceWeights);
521   Вызывает eHood.SetIndex(edge)
523   Объявляет — Sdc::Crease::Rule pRule = (parent.getEdgeSharpness(edge) > 0.0f) ? Sdc::Crease::RULE_CREASE : Sdc::Crease::RULE_SMOOTH;
524   Объявляет — Sdc::Crease::Rule cRule = child.getVertexRule(cVert);
526   Вызывает scheme.ComputeEdgeVertexMask(eHood, eMask, pRule, cRule)
530   Вызывает dst[cVert].Clear()
531   Вызывает dst[cVert].AddWithWeight(src[eVerts[0]], eVertWeights[0])
532   Вызывает dst[cVert].AddWithWeight(src[eVerts[1]], eVertWeights[1])
534   Если (eMask.GetNumFaceWeights() > 0)
536     Цикл — for (int i = 0; i < eFaces.size(); ++i)
538       Если (eMask.AreFaceWeightsForFaceCenters())
539         Вызывает assert(refinement.getNumChildVerticesFromFaces() > 0)
540         Объявляет — Vtr::Index cVertOfFace = refinement.getFaceChildVertex(eFaces[i]);
542         Вызывает assert(Vtr::IndexIsValid(cVertOfFace))
543         Вызывает dst[cVert].AddWithWeight(dst[cVertOfFace], eFaceWeights[i])
544       Иначе
545         Объявляет — Vtr::Index pFace = eFaces[i];
546         Объявляет — ConstIndexArray pFaceEdges = parent.getFaceEdges(pFace), pFaceVerts = parent.getFaceVertices(pFace);
549         Объявляет — int eInFace = 0;
550         Цикл — for ( ; pFaceEdges[eInFace] != edge; ++eInFace )
550           Операция — ;
552         Объявляет — int vInFace = eInFace + 2;
553         Если (vInFace >= pFaceVerts.size())
553           Обновляет vInFace операцией -= с pFaceVerts.size()
555         Объявляет — Vtr::Index pVertNext = pFaceVerts[vInFace];
556         Вызывает dst[cVert].AddWithWeight(src[pVertNext], eFaceWeights[i])
```

<a id="sym-1865173"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromVerts

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 566 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFromVerts(int level,T const & src,U & dst) const
```

AST · строки 566–631

```
568 Объявляет — Vtr::internal::Refinement const & refinement = _refiner.getRefinement(level-1);
569 Объявляет — Vtr::internal::Level const & parent = refinement.parent();
570 Объявляет — Vtr::internal::Level const & child = refinement.child();
572 Объявляет — Sdc::Scheme<SCHEME> scheme(_refiner._subdivOptions);
574 Объявляет — Vtr::internal::VertexInterface vHood(parent, child);
576 Объявляет — Vtr::internal::StackBuffer<Weight,32> weightBuffer(2*parent.getMaxValence());
578 Цикл — for (int vert = 0; vert < parent.getNumVertices(); ++vert)
580   Объявляет — Vtr::Index cVert = refinement.getVertexChildVertex(vert);
581   Если (!Vtr::IndexIsValid(cVert))
582     Переходит к следующей итерации — continue;
585   Объявляет — ConstIndexArray vEdges = parent.getVertexEdges(vert), vFaces = parent.getVertexFaces(vert);
588   Объявляет — Weight vVertWeight, * vEdgeWeights = weightBuffer, * vFaceWeights = vEdgeWeights + vEdges.size();
592   Объявляет — Mask vMask(&vVertWeight, vEdgeWeights, vFaceWeights);
594   Вызывает vHood.SetIndex(vert, cVert)
596   Объявляет — Sdc::Crease::Rule pRule = parent.getVertexRule(vert);
597   Объявляет — Sdc::Crease::Rule cRule = child.getVertexRule(cVert);
599   Вызывает scheme.ComputeVertexVertexMask(vHood, vMask, pRule, cRule)
607   Вызывает dst[cVert].Clear()
609   Если (vMask.GetNumFaceWeights() > 0)
610     Вызывает assert(vMask.AreFaceWeightsForFaceCenters())
612     Цикл — for (int i = 0; i < vFaces.size(); ++i)
614       Объявляет — Vtr::Index cVertOfFace = refinement.getFaceChildVertex(vFaces[i]);
615       Вызывает assert(Vtr::IndexIsValid(cVertOfFace))
616       Вызывает dst[cVert].AddWithWeight(dst[cVertOfFace], vFaceWeights[i])
619   Если (vMask.GetNumEdgeWeights() > 0)
621     Цикл — for (int i = 0; i < vEdges.size(); ++i)
623       Объявляет — ConstIndexArray eVerts = parent.getEdgeVertices(vEdges[i]);
624       Объявляет — Vtr::Index pVertOppositeEdge = (eVerts[0] == vert) ? eVerts[1] : eVerts[0];
626       Вызывает dst[cVert].AddWithWeight(src[pVertOppositeEdge], vEdgeWeights[i])
629   Вызывает dst[cVert].AddWithWeight(src[vert], vVertWeight)
```

<a id="sym-1865174"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 640 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromFaces(int level,T const & src,U & dst,int channel) const
```

AST · строки 640–684

```
642 Объявляет — Vtr::internal::Refinement const & refinement = _refiner.getRefinement(level-1);
644 Если (refinement.getNumChildVerticesFromFaces() == 0)
644   Завершает вызов без значения
646 Объявляет — Sdc::Scheme<SCHEME> scheme(_refiner._subdivOptions);
648 Объявляет — Vtr::internal::Level const & parentLevel = refinement.parent();
649 Объявляет — Vtr::internal::Level const & childLevel = refinement.child();
651 Объявляет — Vtr::internal::FVarLevel const & parentFVar = parentLevel.getFVarLevel(channel);
652 Объявляет — Vtr::internal::FVarLevel const & childFVar = childLevel.getFVarLevel(channel);
654 Объявляет — Vtr::internal::StackBuffer<Weight,16> fValueWeights(parentLevel.getMaxValence());
656 Цикл — for (int face = 0; face < parentLevel.getNumFaces(); ++face)
658   Объявляет — Vtr::Index cVert = refinement.getFaceChildVertex(face);
659   Если (!Vtr::IndexIsValid(cVert))
660     Переходит к следующей итерации — continue;
662   Объявляет — Vtr::Index cVertValue = childFVar.getVertexValueOffset(cVert);
670   Объявляет — ConstIndexArray fValues = parentFVar.getFaceValues(face);
672   Объявляет — Mask fMask(fValueWeights, 0, 0);
673   Объявляет — Vtr::internal::FaceInterface fHood(fValues.size());
675   Вызывает scheme.ComputeFaceVertexMask(fHood, fMask)
678   Вызывает dst[cVertValue].Clear()
680   Цикл — for (int i = 0; i < fValues.size(); ++i)
681     Вызывает dst[cVertValue].AddWithWeight(src[fValues[i]], fValueWeights[i])
```

<a id="sym-1865175"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 689 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromEdges(int level,T const & src,U & dst,int channel) const
```

AST · строки 689–829

```
691 Объявляет — Vtr::internal::Refinement const & refinement = _refiner.getRefinement(level-1);
693 Объявляет — Sdc::Scheme<SCHEME> scheme(_refiner._subdivOptions);
695 Объявляет — Vtr::internal::Level const & parentLevel = refinement.parent();
696 Объявляет — Vtr::internal::Level const & childLevel = refinement.child();
698 Объявляет — Vtr::internal::FVarRefinement const & refineFVar = refinement.getFVarRefinement(channel);
699 Объявляет — Vtr::internal::FVarLevel const & parentFVar = parentLevel.getFVarLevel(channel);
700 Объявляет — Vtr::internal::FVarLevel const & childFVar = childLevel.getFVarLevel(channel);
706 Объявляет — Weight eVertWeights[2];
707 Объявляет — Vtr::internal::StackBuffer<Weight,8> eFaceWeights(parentLevel.getMaxEdgeFaces());
709 Объявляет — Mask eMask(eVertWeights, 0, eFaceWeights);
711 Объявляет — bool isLinearFVar = parentFVar.isLinear() || (_refiner._subdivType == Sdc::SCHEME_BILINEAR);
712 Если (isLinearFVar)
713   Вызывает eMask.SetNumVertexWeights(2)
714   Вызывает eMask.SetNumEdgeWeights(0)
715   Вызывает eMask.SetNumFaceWeights(0)
717   Записывает в eVertWeights[0] значение 0.5f
718   Записывает в eVertWeights[1] значение 0.5f
721 Объявляет — Vtr::internal::EdgeInterface eHood(parentLevel);
723 Цикл — for (int edge = 0; edge < parentLevel.getNumEdges(); ++edge)
725   Объявляет — Vtr::Index cVert = refinement.getEdgeChildVertex(edge);
726   Если (!Vtr::IndexIsValid(cVert))
727     Переходит к следующей итерации — continue;
729   Объявляет — ConstIndexArray cVertValues = childFVar.getVertexValues(cVert);
731   Объявляет — bool fvarEdgeVertMatchesVertex = childFVar.valueTopologyMatches(cVertValues[0]);
732   Если (fvarEdgeVertMatchesVertex)
736     Если (!isLinearFVar)
737       Вызывает eHood.SetIndex(edge)
739       Объявляет — Sdc::Crease::Rule pRule = (parentLevel.getEdgeSharpness(edge) > 0.0f) ? Sdc::Crease::RULE_CREASE : Sdc::Crease::RULE_SMOOTH;
741       Объявляет — Sdc::Crease::Rule cRule = childLevel.getVertexRule(cVert);
743       Вызывает scheme.ComputeEdgeVertexMask(eHood, eMask, pRule, cRule)
766     Объявляет — Vtr::Index eVertValues[2];
768     Вызывает parentFVar.getEdgeFaceValues(edge, 0, eVertValues)
770     Объявляет — Index cVertValue = cVertValues[0];
772     Вызывает dst[cVertValue].Clear()
773     Вызывает dst[cVertValue].AddWithWeight(src[eVertValues[0]], eVertWeights[0])
774     Вызывает dst[cVertValue].AddWithWeight(src[eVertValues[1]], eVertWeights[1])
776     Если (eMask.GetNumFaceWeights() > 0)
778       Объявляет — ConstIndexArray eFaces = parentLevel.getEdgeFaces(edge);
780       Цикл — for (int i = 0; i < eFaces.size(); ++i)
781         Если (eMask.AreFaceWeightsForFaceCenters())
783           Объявляет — Vtr::Index cVertOfFace = refinement.getFaceChildVertex(eFaces[i]);
784           Вызывает assert(Vtr::IndexIsValid(cVertOfFace))
786           Объявляет — Vtr::Index cValueOfFace = childFVar.getVertexValueOffset(cVertOfFace);
787           Вызывает dst[cVertValue].AddWithWeight(dst[cValueOfFace], eFaceWeights[i])
788         Иначе
789           Объявляет — Vtr::Index pFace = eFaces[i];
790           Объявляет — ConstIndexArray pFaceEdges = parentLevel.getFaceEdges(pFace), pFaceVerts = parentLevel.getFaceVertices(pFace);
793           Объявляет — int eInFace = 0;
794           Цикл — for ( ; pFaceEdges[eInFace] != edge; ++eInFace )
794             Операция — ;
797           Объявляет — int vInFace = eInFace + 2;
798           Если (vInFace >= pFaceVerts.size())
798             Обновляет vInFace операцией -= с pFaceVerts.size()
800           Объявляет — Vtr::Index pValueNext = parentFVar.getFaceValues(pFace)[vInFace];
801           Вызывает dst[cVertValue].AddWithWeight(src[pValueNext], eFaceWeights[i])
805   Иначе
814     Цикл — for (int i = 0; i < cVertValues.size(); ++i)
815       Объявляет — Vtr::Index eVertValues[2];
816       Объявляет — int eFaceIndex = refineFVar.getChildValueParentSource(cVert, i);
817       Вызывает assert(eFaceIndex == i)
819       Вызывает parentFVar.getEdgeFaceValues(edge, eFaceIndex, eVertValues)
821       Объявляет — Index cVertValue = cVertValues[i];
823       Вызывает dst[cVertValue].Clear()
824       Вызывает dst[cVertValue].AddWithWeight(src[eVertValues[0]], 0.5)
825       Вызывает dst[cVertValue].AddWithWeight(src[eVertValues[1]], 0.5)
```

<a id="sym-1865176"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromVerts

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 834 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::interpFVarFromVerts(int level,T const & src,U & dst,int channel) const
```

AST · строки 834–1002

```
836 Объявляет — Vtr::internal::Refinement const & refinement = _refiner.getRefinement(level-1);
838 Объявляет — Sdc::Scheme<SCHEME> scheme(_refiner._subdivOptions);
840 Объявляет — Vtr::internal::Level const & parentLevel = refinement.parent();
841 Объявляет — Vtr::internal::Level const & childLevel = refinement.child();
843 Объявляет — Vtr::internal::FVarRefinement const & refineFVar = refinement.getFVarRefinement(channel);
844 Объявляет — Vtr::internal::FVarLevel const & parentFVar = parentLevel.getFVarLevel(channel);
845 Объявляет — Vtr::internal::FVarLevel const & childFVar = childLevel.getFVarLevel(channel);
847 Объявляет — bool isLinearFVar = parentFVar.isLinear() || (_refiner._subdivType == Sdc::SCHEME_BILINEAR);
849 Объявляет — Vtr::internal::StackBuffer<Weight,32> weightBuffer(2*parentLevel.getMaxValence());
851 Объявляет — Vtr::internal::StackBuffer<Vtr::Index,16> vEdgeValues(parentLevel.getMaxValence());
853 Объявляет — Vtr::internal::VertexInterface vHood(parentLevel, childLevel);
855 Цикл — for (int vert = 0; vert < parentLevel.getNumVertices(); ++vert)
857   Объявляет — Vtr::Index cVert = refinement.getVertexChildVertex(vert);
858   Если (!Vtr::IndexIsValid(cVert))
859     Переходит к следующей итерации — continue;
861   Объявляет — ConstIndexArray pVertValues = parentFVar.getVertexValues(vert), cVertValues = childFVar.getVertexValues(cVert);
864   Объявляет — bool fvarVertVertMatchesVertex = childFVar.valueTopologyMatches(cVertValues[0]);
865   Если (isLinearFVar && fvarVertVertMatchesVertex)
866     Вызывает dst[cVertValues[0]].Clear()
867     Вызывает dst[cVertValues[0]].AddWithWeight(src[pVertValues[0]], 1.0f)
868     Переходит к следующей итерации — continue;
871   Если (fvarVertVertMatchesVertex)
878     Объявляет — ConstIndexArray vEdges = parentLevel.getVertexEdges(vert);
880     Объявляет — Weight vVertWeight;
881     Объявляет — Weight * vEdgeWeights = weightBuffer;
882     Объявляет — Weight * vFaceWeights = vEdgeWeights + vEdges.size();
884     Объявляет — Mask vMask(&vVertWeight, vEdgeWeights, vFaceWeights);
886     Вызывает vHood.SetIndex(vert, cVert)
888     Объявляет — Sdc::Crease::Rule pRule = parentLevel.getVertexRule(vert);
889     Объявляет — Sdc::Crease::Rule cRule = childLevel.getVertexRule(cVert);
891     Вызывает scheme.ComputeVertexVertexMask(vHood, vMask, pRule, cRule)
917     Объявляет — Vtr::Index pVertValue = pVertValues[0];
918     Объявляет — Vtr::Index cVertValue = cVertValues[0];
920     Вызывает dst[cVertValue].Clear()
921     Если (vMask.GetNumFaceWeights() > 0)
922       Вызывает assert(vMask.AreFaceWeightsForFaceCenters())
924       Объявляет — ConstIndexArray vFaces = parentLevel.getVertexFaces(vert);
926       Цикл — for (int i = 0; i < vFaces.size(); ++i)
928         Объявляет — Vtr::Index cVertOfFace = refinement.getFaceChildVertex(vFaces[i]);
929         Вызывает assert(Vtr::IndexIsValid(cVertOfFace))
931         Объявляет — Vtr::Index cValueOfFace = childFVar.getVertexValueOffset(cVertOfFace);
932         Вызывает dst[cVertValue].AddWithWeight(dst[cValueOfFace], vFaceWeights[i])
935     Если (vMask.GetNumEdgeWeights() > 0)
937       Вызывает parentFVar.getVertexEdgeValues(vert, vEdgeValues)
939       Цикл — for (int i = 0; i < vEdges.size(); ++i)
940         Вызывает dst[cVertValue].AddWithWeight(src[vEdgeValues[i]], vEdgeWeights[i])
943     Вызывает dst[cVertValue].AddWithWeight(src[pVertValue], vVertWeight)
944   Иначе
952     Объявляет — Vtr::internal::FVarLevel::ConstValueTagArray pValueTags = parentFVar.getVertexValueTags(vert);
953     Объявляет — Vtr::internal::FVarLevel::ConstValueTagArray cValueTags = childFVar.getVertexValueTags(cVert);
955     Цикл — for (int cSiblingIndex = 0; cSiblingIndex < cVertValues.size(); ++cSiblingIndex)
956       Объявляет — int pSiblingIndex = refineFVar.getChildValueParentSource(cVert, cSiblingIndex);
957       Вызывает assert(pSiblingIndex == cSiblingIndex)
959       Операция — typedef Vtr::internal::FVarLevel::Sibling SiblingIntType;
961       Объявляет — SiblingIntType cSibling = (SiblingIntType) cSiblingIndex;
962       Объявляет — SiblingIntType pSibling = (SiblingIntType) pSiblingIndex;
964       Объявляет — Vtr::Index pVertValue = pVertValues[pSibling];
965       Объявляет — Vtr::Index cVertValue = cVertValues[cSibling];
967       Вызывает dst[cVertValue].Clear()
968       Если (isLinearFVar || cValueTags[cSibling].isCorner())
969         Вызывает dst[cVertValue].AddWithWeight(src[pVertValue], 1.0f)
970       Иначе
975         Объявляет — Index pEndValues[2];
976         Вызывает parentFVar.getVertexCreaseEndValues(vert, pSibling, pEndValues)
978         Объявляет — Weight vWeight = 0.75f;
979         Объявляет — Weight eWeight = 0.125f;
986         Если (pValueTags[pSibling].isSemiSharp())
987           Объявляет — Weight wCorner = pValueTags[pSibling].isDepSharp() ? refineFVar.getFractionalWeight(vert, !pSibling, cVert, !cSibling) : refineFVar.getFractionalWeight(vert, pSibling, cVert, cSibling);
990           Объявляет — Weight wCrease = 1.0f - wCorner;
992           Записывает в vWeight значение wCrease * 0.75f + wCorner
993           Записывает в eWeight значение wCrease * 0.125f
995         Вызывает dst[cVertValue].AddWithWeight(src[pEndValues[0]], eWeight)
996         Вызывает dst[cVertValue].AddWithWeight(src[pEndValues[1]], eWeight)
997         Вызывает dst[cVertValue].AddWithWeight(src[pVertValue], vWeight)
```

<a id="sym-1865177"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::limit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 1007 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::limit(T const & src,U & dstPos,U1 * dstTan1Ptr,U2 * dstTan2Ptr) const
```

AST · строки 1007–1137

```
1009 Объявляет — Sdc::Scheme<SCHEME> scheme(_refiner._subdivOptions);
1011 Объявляет — Vtr::internal::Level const & level = _refiner.getLevel(_refiner.GetMaxLevel());
1013 Объявляет — int maxWeightsPerMask = 1 + 2 * level.getMaxValence();
1014 Объявляет — bool hasTangents = (dstTan1Ptr && dstTan2Ptr);
1015 Объявляет — int numMasks = 1 + (hasTangents ? 2 : 0);
1017 Объявляет — Vtr::internal::StackBuffer<Index,33> indexBuffer(maxWeightsPerMask);
1018 Объявляет — Vtr::internal::StackBuffer<Weight,99> weightBuffer(numMasks * maxWeightsPerMask);
1020 Объявляет — Weight * vPosWeights = weightBuffer, * ePosWeights = vPosWeights + 1, * fPosWeights = ePosWeights + level.getMaxValence();
1023 Объявляет — Weight * vTan1Weights = vPosWeights + maxWeightsPerMask, * eTan1Weights = ePosWeights + maxWeightsPerMask, * fTan1Weights = fPosWeights + maxWeightsPerMask;
1026 Объявляет — Weight * vTan2Weights = vTan1Weights + maxWeightsPerMask, * eTan2Weights = eTan1Weights + maxWeightsPerMask, * fTan2Weights = fTan1Weights + maxWeightsPerMask;
1030 Объявляет — Mask posMask( vPosWeights, ePosWeights, fPosWeights);
1031 Объявляет — Mask tan1Mask(vTan1Weights, eTan1Weights, fTan1Weights);
1032 Объявляет — Mask tan2Mask(vTan2Weights, eTan2Weights, fTan2Weights);
1036 Объявляет — Vtr::internal::VertexInterface vHood(level, level);
1038 Цикл — for (int vert = 0; vert < level.getNumVertices(); ++vert)
1039   Объявляет — ConstIndexArray vEdges = level.getVertexEdges(vert);
1044   Если (level.getVertexTag(vert)._incomplete || (vEdges.size() == 0))
1045     Вызывает dstPos[vert].Clear()
1046     Вызывает dstPos[vert].AddWithWeight(src[vert], 1.0)
1047     Если (hasTangents)
1048       Вызывает (*dstTan1Ptr)[vert].Clear()
1049       Вызывает (*dstTan2Ptr)[vert].Clear()
1051     Переходит к следующей итерации — continue;
1059   Объявляет — Sdc::Crease::Rule vRule = level.getVertexRule(vert);
1062   Вызывает vHood.SetIndex(vert, vert)
1064   Если (hasTangents)
1065     Вызывает scheme.ComputeVertexLimitMask(vHood, posMask, tan1Mask, tan2Mask, vRule)
1066   Иначе
1067     Вызывает scheme.ComputeVertexLimitMask(vHood, posMask, vRule)
1074   Объявляет — Index * eIndices = indexBuffer;
1075   Объявляет — Index * fIndices = indexBuffer + vEdges.size();
1077   Цикл — for (int i = 0; i < vEdges.size(); ++i)
1078     Объявляет — ConstIndexArray eVerts = level.getEdgeVertices(vEdges[i]);
1080     Записывает в eIndices[i] значение (eVerts[0] == vert) ? eVerts[1] : eVerts[0]
1082   Если (posMask.GetNumFaceWeights() || (hasTangents && tan1Mask.GetNumFaceWeights()))
1083     Объявляет — ConstIndexArray vFaces = level.getVertexFaces(vert);
1084     Объявляет — ConstLocalIndexArray vInFace = level.getVertexFaceLocalIndices(vert);
1086     Цикл — for (int i = 0; i < vFaces.size(); ++i)
1087       Объявляет — ConstIndexArray fVerts = level.getFaceVertices(vFaces[i]);
1089       Объявляет — LocalIndex vOppInFace = (vInFace[i] + 2);
1090       Если (vOppInFace >= fVerts.size())
1090         Обновляет vOppInFace операцией -= с (LocalIndex)fVerts.size()
1092       Записывает в fIndices[i] значение level.getFaceVertices(vFaces[i])[vOppInFace]
1102   Вызывает dstPos[vert].Clear()
1103   Цикл — for (int i = 0; i < posMask.GetNumFaceWeights(); ++i)
1104     Вызывает dstPos[vert].AddWithWeight(src[fIndices[i]], fPosWeights[i])
1106   Цикл — for (int i = 0; i < posMask.GetNumEdgeWeights(); ++i)
1107     Вызывает dstPos[vert].AddWithWeight(src[eIndices[i]], ePosWeights[i])
1109   Вызывает dstPos[vert].AddWithWeight(src[vert], vPosWeights[0])
1116   Если (hasTangents)
1117     Вызывает assert(tan1Mask.GetNumFaceWeights() == tan2Mask.GetNumFaceWeights())
1118     Вызывает assert(tan1Mask.GetNumEdgeWeights() == tan2Mask.GetNumEdgeWeights())
1120     Объявляет — U1 & dstTan1 = *dstTan1Ptr;
1121     Объявляет — U2 & dstTan2 = *dstTan2Ptr;
1123     Вызывает dstTan1[vert].Clear()
1124     Вызывает dstTan2[vert].Clear()
1125     Цикл — for (int i = 0; i < tan1Mask.GetNumFaceWeights(); ++i)
1126       Вызывает dstTan1[vert].AddWithWeight(src[fIndices[i]], fTan1Weights[i])
1127       Вызывает dstTan2[vert].AddWithWeight(src[fIndices[i]], fTan2Weights[i])
1129     Цикл — for (int i = 0; i < tan1Mask.GetNumEdgeWeights(); ++i)
1130       Вызывает dstTan1[vert].AddWithWeight(src[eIndices[i]], eTan1Weights[i])
1131       Вызывает dstTan2[vert].AddWithWeight(src[eIndices[i]], eTan2Weights[i])
1133     Вызывает dstTan1[vert].AddWithWeight(src[vert], vTan1Weights[0])
1134     Вызывает dstTan2[vert].AddWithWeight(src[vert], vTan2Weights[0])
```

<a id="sym-1865178"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::limitFVar

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 1142 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefinerReal::limitFVar(T const & src,U & dst,int channel) const
```

AST · строки 1142–1246

```
1144 Объявляет — Sdc::Scheme<SCHEME> scheme(_refiner._subdivOptions);
1146 Объявляет — Vtr::internal::Level const & level = _refiner.getLevel(_refiner.GetMaxLevel());
1147 Объявляет — Vtr::internal::FVarLevel const & fvarChannel = level.getFVarLevel(channel);
1149 Объявляет — int maxWeightsPerMask = 1 + 2 * level.getMaxValence();
1151 Объявляет — Vtr::internal::StackBuffer<Weight,33> weightBuffer(maxWeightsPerMask);
1152 Объявляет — Vtr::internal::StackBuffer<Index,16> vEdgeBuffer(level.getMaxValence());
1155 Объявляет — Vtr::internal::VertexInterface vHood(level, level);
1157 Цикл — for (int vert = 0; vert < level.getNumVertices(); ++vert)
1159   Объявляет — ConstIndexArray vEdges = level.getVertexEdges(vert);
1160   Объявляет — ConstIndexArray vValues = fvarChannel.getVertexValues(vert);
1168   Объявляет — bool isIncomplete = (level.getVertexTag(vert)._incomplete || (vEdges.size() == 0));
1169   Если (isIncomplete || fvarChannel.isLinear())
1170     Цикл — for (int i = 0; i < vValues.size(); ++i)
1171       Объявляет — Vtr::Index vValue = vValues[i];
1173       Вызывает dst[vValue].Clear()
1174       Вызывает dst[vValue].AddWithWeight(src[vValue], 1.0f)
1176     Переходит к следующей итерации — continue;
1179   Объявляет — bool fvarVertMatchesVertex = fvarChannel.valueTopologyMatches(vValues[0]);
1180   Если (fvarVertMatchesVertex)
1184     Объявляет — Weight * vWeights = weightBuffer, * eWeights = vWeights + 1, * fWeights = eWeights + vEdges.size();
1188     Объявляет — Mask vMask(vWeights, eWeights, fWeights);
1190     Вызывает vHood.SetIndex(vert, vert)
1192     Вызывает scheme.ComputeVertexLimitMask(vHood, vMask, level.getVertexRule(vert))
1197     Объявляет — Vtr::Index vValue = vValues[0];
1199     Вызывает dst[vValue].Clear()
1200     Если (vMask.GetNumFaceWeights() > 0)
1201       Вызывает assert(!vMask.AreFaceWeightsForFaceCenters())
1203       Объявляет — ConstIndexArray vFaces = level.getVertexFaces(vert);
1204       Объявляет — ConstLocalIndexArray vInFace = level.getVertexFaceLocalIndices(vert);
1206       Цикл — for (int i = 0; i < vFaces.size(); ++i)
1207         Объявляет — ConstIndexArray faceValues = fvarChannel.getFaceValues(vFaces[i]);
1208         Объявляет — LocalIndex vOppInFace = vInFace[i] + 2;
1209         Если (vOppInFace >= faceValues.size())
1209           Обновляет vOppInFace операцией -= с faceValues.size()
1211         Объявляет — Index vValueOppositeFace = faceValues[vOppInFace];
1213         Вызывает dst[vValue].AddWithWeight(src[vValueOppositeFace], fWeights[i])
1216     Если (vMask.GetNumEdgeWeights() > 0)
1217       Объявляет — Index * vEdgeValues = vEdgeBuffer;
1218       Вызывает fvarChannel.getVertexEdgeValues(vert, vEdgeValues)
1220       Цикл — for (int i = 0; i < vEdges.size(); ++i)
1221         Вызывает dst[vValue].AddWithWeight(src[vEdgeValues[i]], eWeights[i])
1224     Вызывает dst[vValue].AddWithWeight(src[vValue], vWeights[0])
1225   Иначе
1229     Цикл — for (int i = 0; i < vValues.size(); ++i)
1230       Объявляет — Vtr::Index vValue = vValues[i];
1232       Вызывает dst[vValue].Clear()
1233       Если (fvarChannel.getValueTag(vValue).isCorner())
1234         Вызывает dst[vValue].AddWithWeight(src[vValue], 1.0f)
1235       Иначе
1236         Объявляет — Index vEndValues[2];
1237         Вызывает fvarChannel.getVertexCreaseEndValues(vert, i, vEndValues)
1239         Вызывает dst[vValue].AddWithWeight(src[vEndValues[0]], 1.0f/6.0f)
1240         Вызывает dst[vValue].AddWithWeight(src[vEndValues[1]], 1.0f/6.0f)
1241         Вызывает dst[vValue].AddWithWeight(src[vValue], 2.0f/3.0f)
```

<a id="sym-1865179"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefiner::PrimvarRefiner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/primvarRefiner.h, строка 1250 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PrimvarRefiner::PrimvarRefiner(TopologyRefiner const & refiner)
```

AST · строки 1250–1251

```
1251 Инициализирует — : PrimvarRefinerReal<float>(refiner)
1251 Пустое тело функции.
```

<a id="sym-1865180"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::PtexIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/ptexIndices.h, строка 34 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::PtexIndices(TopologyRefiner const & refiner)
```

Комментарий исходника

```
\brief Constructor
```

<a id="sym-1865181"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::~PtexIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/ptexIndices.h, строка 37 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::~PtexIndices()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-1865182"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::GetNumFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/ptexIndices.h, строка 46 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::GetNumFaces() const
```

Комментарий исходника

```
\brief Returns the number of ptex faces in the mesh
```

<a id="sym-1865183"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::GetFaceId

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/ptexIndices.h, строка 50 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::GetFaceId(Index f) const
```

Комментарий исходника

```
\brief Returns the ptex face index given a coarse face 'f' or -1
```

<a id="sym-1865184"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::GetAdjacency

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/ptexIndices.h, строка 66 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::GetAdjacency(TopologyRefiner const & refiner,int face,int quadrant,int adjFaces[4],int adjEdges[4]) const
```

Комментарий исходника

```
\brief Returns ptex face adjacency information for a given coarse face

@param refiner   refiner used to build this PtexIndices object.

@param face      coarse face index

@param quadrant  quadrant index if 'face' is not a quad (the local ptex
sub-face index). Must be less than the number of face
vertices.

@param adjFaces  ptex face indices of adjacent faces

@param adjEdges  ptex edge indices of adjacent faces
```

<a id="sym-1865185"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::initializePtexIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/ptexIndices.h, строка 75 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PtexIndices::initializePtexIndices(TopologyRefiner const & refiner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865186"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::StencilReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 40 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::StencilReal()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1865187"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::StencilReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 50 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::StencilReal(int * size,Index * indices,REAL * weights)
```

AST · строки 50–51

```
51 Инициализирует — : _size(size), _indices(indices), _weights(weights)
51 Пустое тело функции.
```

<a id="sym-1865188"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::StencilReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 54 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::StencilReal(StencilReal const & other)
```

AST · строки 54–58

```
55 Записывает в _size значение other._size
56 Записывает в _indices значение other._indices
57 Записывает в _weights значение other._weights
```

<a id="sym-1865189"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::GetSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 61 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::GetSize() const
```

AST · строки 61–63

```
62 Возвращает *_size
```

<a id="sym-1865190"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::GetSizePtr

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 66 · function

```
int * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::GetSizePtr() const
```

AST · строки 66–68

```
67 Возвращает _size
```

<a id="sym-1865191"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::GetVertexIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 71 · function

```
Index const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::GetVertexIndices() const
```

AST · строки 71–73

```
72 Возвращает _indices
```

<a id="sym-1865192"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::GetWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 76 · function

```
REAL const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::GetWeights() const
```

AST · строки 76–78

```
77 Возвращает _weights
```

<a id="sym-1865193"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::Next

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 81 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilReal::Next()
```

AST · строки 81–86

```
82 Объявляет — int stride = *_size;
83 Операция — ++_size
84 Обновляет _indices операцией += с stride
85 Обновляет _weights операцией += с stride
```

<a id="sym-1865194"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::Stencil::Stencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 104 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::Stencil::Stencil()
```

AST · строки 104–104

```
104 Инициализирует — : BaseStencil()
104 Пустое тело функции.
```

<a id="sym-1865195"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::Stencil::Stencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 105 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::Stencil::Stencil(BaseStencil const & other)
```

AST · строки 105–105

```
105 Инициализирует — : BaseStencil(other)
105 Пустое тело функции.
```

<a id="sym-1865196"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::Stencil::Stencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 106 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::Stencil::Stencil(int * size,Index * indices,float * weights)
```

AST · строки 106–107

```
107 Инициализирует — : BaseStencil(size, indices, weights)
107 Пустое тело функции.
```

<a id="sym-1865197"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::StencilTableReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 126 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::StencilTableReal(int numControlVerts,std::vector<int> const & offsets,std::vector<int> const & sizes,std::vector<int> const & sources,std::vector<REAL> const & weights,bool includeCoarseVerts,size_t firstOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865198"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::~StencilTableReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 136 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::~StencilTableReal()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1865199"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetNumStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 139 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetNumStencils() const
```

AST · строки 139–141

```
140 Возвращает (int)_sizes.size()
```

<a id="sym-1865200"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetNumControlVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 144 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetNumControlVertices() const
```

AST · строки 144–146

```
145 Возвращает _numControlVertices
```

<a id="sym-1865201"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 149 · prototype

```
StencilReal<REAL> OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetStencil(Index i) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865263)

Комментарий исходника

```
\brief Returns a Stencil at index i in the table
```

<a id="sym-1865202"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetSizes

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 152 · function

```
std::vector<int> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetSizes() const
```

Границы Ctags · строки 152–154

```
153 Возвращает _sizes
```

<a id="sym-1865203"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetOffsets

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 157 · function

```
std::vector<Index> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetOffsets() const
```

Границы Ctags · строки 157–159

```
158 Возвращает _offsets
```

<a id="sym-1865204"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetControlIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 162 · function

```
std::vector<Index> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetControlIndices() const
```

Границы Ctags · строки 162–164

```
163 Возвращает _indices
```

<a id="sym-1865205"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 167 · function

```
std::vector<REAL> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetWeights() const
```

Границы Ctags · строки 167–169

```
168 Возвращает _weights
```

<a id="sym-1865206"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::operator [] 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 172 · prototype

```
StencilReal<REAL> OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::operator [] (Index index) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865264)

Комментарий исходника

```
\brief Returns the stencil at index i in the table
```

<a id="sym-1865207"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::UpdateValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 188 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::UpdateValues(T const & srcValues,U & dstValues,Index start=-1,Index end=-1) const
```

Передаёт управление this->update с аргументами srcValues, dstValues, _weights, start, end. Сам вызов записан как отдельная инструкция.

AST · строки 188–190

```
189 Вызывает this->update(srcValues, dstValues, _weights, start, end)
```

<a id="sym-1865208"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::UpdateValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 193 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::UpdateValues(T1 const & srcBase,int numBase,T2 const & srcRef,U & dstValues,Index start=-1,Index end=-1) const
```

Передаёт управление this->update с аргументами srcBase, numBase, srcRef, dstValues, _weights, start, end. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает this->update(srcBase, numBase, srcRef, dstValues, _weights, start, end)
```

<a id="sym-1865209"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::UpdateValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 200 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::UpdateValues(T const * src,U * dst,Index start=-1,Index end=-1) const
```

Передаёт управление this->update с аргументами src, dst, _weights, start, end. Сам вызов записан как отдельная инструкция.

AST · строки 200–202

```
201 Вызывает this->update(src, dst, _weights, start, end)
```

<a id="sym-1865210"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::UpdateValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 204 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::UpdateValues(T1 const * srcBase,int numBase,T2 const * srcRef,U * dst,Index start=-1,Index end=-1) const
```

Передаёт управление this->update с аргументами srcBase, numBase, srcRef, dst, _weights, start, end. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает this->update(srcBase, numBase, srcRef, dst, _weights, start, end)
```

<a id="sym-1865211"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::Clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 210 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::Clear()
```

Комментарий исходника

```
\brief Clears the stencils from the table
```

<a id="sym-1865212"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::update

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 216 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::update(T const & srcValues,U & dstValues,std::vector<REAL> const & valueWeights,Index start,Index end) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865257)

Комментарий исходника

```
Update values by applying cached stencil weights to new control values
```

<a id="sym-1865213"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::update

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 219 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::update(T1 const & srcBase,int numBase,T2 const & srcRef,U & dstValues,std::vector<REAL> const & valueWeights,Index start,Index end) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865256)

<a id="sym-1865214"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::generateOffsets

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 223 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::generateOffsets()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865258)

Комментарий исходника

```
Populate the offsets table from the stencil sizes in _sizes (factory helper)
```

<a id="sym-1865215"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::resize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 226 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::resize(int nstencils,int nelems)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865259)

Комментарий исходника

```
Resize the table arrays (factory helper)
```

<a id="sym-1865216"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::reserve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 229 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::reserve(int nstencils,int nelems)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865260)

Комментарий исходника

```
Reserves the table arrays (factory helper)
```

<a id="sym-1865217"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::shrinkToFit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 232 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::shrinkToFit()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865261)

Комментарий исходника

```
Reallocates the table arrays to remove excess capacity (factory helper)
```

<a id="sym-1865218"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::finalize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 235 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::finalize()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865262)

Комментарий исходника

```
Performs any final operations on internal tables (factory helper)
```

<a id="sym-1865219"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::StencilTableReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 238 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::StencilTableReal()
```

AST · строки 238–238

```
238 Инициализирует — : _numControlVertices(0)
238 Пустое тело функции.
```

<a id="sym-1865220"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::StencilTableReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 239 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::StencilTableReal(int numControlVerts)
```

AST · строки 239–241

```
240 Инициализирует — : _numControlVertices(numControlVerts)
241 Пустое тело функции.
```

<a id="sym-1865221"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTable::GetStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 261 · function

```
Stencil OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTable::GetStencil(Index index) const
```

AST · строки 261–263

```
262 Возвращает Stencil(BaseTable::GetStencil(index))
```

<a id="sym-1865222"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTable::operator [] 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 264 · function

```
Stencil OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTable::operator [] (Index index) const
```

AST · строки 264–266

```
265 Возвращает Stencil(BaseTable::GetStencil(index))
```

<a id="sym-1865223"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTable::StencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 269 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTable::StencilTable()
```

AST · строки 269–269

```
269 Инициализирует — : BaseTable()
269 Пустое тело функции.
```

<a id="sym-1865224"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTable::StencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 270 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTable::StencilTable(int numControlVerts)
```

AST · строки 270–270

```
270 Инициализирует — : BaseTable(numControlVerts)
270 Пустое тело функции.
```

<a id="sym-1865225"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTable::StencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 271 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTable::StencilTable(int numControlVerts,std::vector<int> const & offsets,std::vector<int> const & sizes,std::vector<int> const & sources,std::vector<float> const & weights,bool includeCoarseVerts,size_t firstOffset)
```

AST · строки 271–279

```
278 Инициализирует — : BaseTable(numControlVerts, offsets, sizes, sources, weights, includeCoarseVerts, firstOffset)
279 Пустое тело функции.
```

<a id="sym-1865226"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::LimitStencilReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 307 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::LimitStencilReal(int * size,Index * indices,REAL * weights,REAL * duWeights=0,REAL * dvWeights=0,REAL * duuWeights=0,REAL * duvWeights=0,REAL * dvvWeights=0)
```

AST · строки 307–321

```
315 Инициализирует — : StencilReal<REAL>(size, indices, weights), _duWeights(duWeights), _dvWeights(dvWeights), _duuWeights(duuWeights), _duvWeights(duvWeights), _dvvWeights(dvvWeights)
320 Пустое тело функции.
```

<a id="sym-1865227"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::GetDuWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 324 · function

```
REAL const * OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::GetDuWeights() const
```

AST · строки 324–326

```
325 Возвращает _duWeights
```

<a id="sym-1865228"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::GetDvWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 329 · function

```
REAL const * OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::GetDvWeights() const
```

AST · строки 329–331

```
330 Возвращает _dvWeights
```

<a id="sym-1865229"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::GetDuuWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 334 · function

```
REAL const * OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::GetDuuWeights() const
```

AST · строки 334–336

```
335 Возвращает _duuWeights
```

<a id="sym-1865230"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::GetDuvWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 339 · function

```
REAL const * OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::GetDuvWeights() const
```

AST · строки 339–341

```
340 Возвращает _duvWeights
```

<a id="sym-1865231"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::GetDvvWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 344 · function

```
REAL const * OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::GetDvvWeights() const
```

AST · строки 344–346

```
345 Возвращает _dvvWeights
```

<a id="sym-1865232"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::Next

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 349 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilReal::Next()
```

AST · строки 349–359

```
350 Объявляет — int stride = *this->_size;
351 Операция — ++this->_size
352 Обновляет this->_indices операцией += с stride
353 Обновляет this->_weights операцией += с stride
354 Если (_duWeights)
354   Обновляет _duWeights операцией += с stride
355 Если (_dvWeights)
355   Обновляет _dvWeights операцией += с stride
356 Если (_duuWeights)
356   Обновляет _duuWeights операцией += с stride
357 Если (_duvWeights)
357   Обновляет _duvWeights операцией += с stride
358 Если (_dvvWeights)
358   Обновляет _dvvWeights операцией += с stride
```

<a id="sym-1865233"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencil::LimitStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 380 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencil::LimitStencil(BaseStencil const & other)
```

AST · строки 380–380

```
380 Инициализирует — : BaseStencil(other)
380 Пустое тело функции.
```

<a id="sym-1865234"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencil::LimitStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 381 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencil::LimitStencil(int * size,Index * indices,float * weights,float * duWeights=0,float * dvWeights=0,float * duuWeights=0,float * duvWeights=0,float * dvvWeights=0)
```

AST · строки 381–385

```
384 Инициализирует — : BaseStencil(size, indices, weights, duWeights, dvWeights, duuWeights, duvWeights, dvvWeights)
385 Пустое тело функции.
```

<a id="sym-1865235"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::LimitStencilTableReal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 394 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::LimitStencilTableReal(int numControlVerts,std::vector<int> const & offsets,std::vector<int> const & sizes,std::vector<int> const & sources,std::vector<REAL> const & weights,std::vector<REAL> const & duWeights,std::vector<REAL> const & dvWeights,std::vector<REAL> const & duuWeights,std::vector<REAL> const & duvWeights,std::vector<REAL> const & dvvWeights,bool includeCoarseVerts,size_t firstOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865236"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetLimitStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 411 · prototype

```
LimitStencilReal<REAL> OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetLimitStencil(Index i) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865266)

Комментарий исходника

```
\brief Returns a LimitStencil at index i in the table
```

<a id="sym-1865237"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::operator [] 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 414 · prototype

```
LimitStencilReal<REAL> OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::operator [] (Index index) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865267)

Комментарий исходника

```
\brief Returns the limit stencil at index i in the table
```

<a id="sym-1865238"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetDuWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 417 · function

```
std::vector<REAL> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetDuWeights() const
```

Границы Ctags · строки 417–419

```
418 Возвращает _duWeights
```

<a id="sym-1865239"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetDvWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 422 · function

```
std::vector<REAL> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetDvWeights() const
```

Границы Ctags · строки 422–424

```
423 Возвращает _dvWeights
```

<a id="sym-1865240"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetDuuWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 427 · function

```
std::vector<REAL> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetDuuWeights() const
```

Границы Ctags · строки 427–429

```
428 Возвращает _duuWeights
```

<a id="sym-1865241"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetDuvWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 432 · function

```
std::vector<REAL> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetDuvWeights() const
```

Границы Ctags · строки 432–434

```
433 Возвращает _duvWeights
```

<a id="sym-1865242"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetDvvWeights

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 437 · function

```
std::vector<REAL> const & OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetDvvWeights() const
```

Границы Ctags · строки 437–439

```
438 Возвращает _dvvWeights
```

<a id="sym-1865243"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::UpdateDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 459 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::UpdateDerivs(T const & srcValues,U & uderivs,U & vderivs,int start=-1,int end=-1) const
```

AST · строки 459–464

```
462 Вызывает this->update(srcValues, uderivs, _duWeights, start, end)
463 Вызывает this->update(srcValues, vderivs, _dvWeights, start, end)
```

<a id="sym-1865244"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::UpdateDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 467 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::UpdateDerivs(T1 const & srcBase,int numBase,T2 const & srcRef,U & uderivs,U & vderivs,int start=-1,int end=-1) const
```

AST · строки 467–472

```
470 Вызывает this->update(srcBase, numBase, srcRef, uderivs, _duWeights, start, end)
471 Вызывает this->update(srcBase, numBase, srcRef, vderivs, _dvWeights, start, end)
```

<a id="sym-1865245"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::UpdateDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 476 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::UpdateDerivs(T const * src,U * uderivs,U * vderivs,int start=-1,int end=-1) const
```

AST · строки 476–481

```
479 Вызывает this->update(src, uderivs, _duWeights, start, end)
480 Вызывает this->update(src, vderivs, _dvWeights, start, end)
```

<a id="sym-1865246"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::UpdateDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 483 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::UpdateDerivs(T1 const * srcBase,int numBase,T2 const * srcRef,U * uderivs,U * vderivs,int start=-1,int end=-1) const
```

AST · строки 483–488

```
486 Вызывает this->update(srcBase, numBase, srcRef, uderivs, _duWeights, start, end)
487 Вызывает this->update(srcBase, numBase, srcRef, vderivs, _dvWeights, start, end)
```

<a id="sym-1865247"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::Update2ndDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 511 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::Update2ndDerivs(T const & srcValues,U & uuderivs,U & uvderivs,U & vvderivs,int start=-1,int end=-1) const
```

AST · строки 511–518

```
515 Вызывает this->update(srcValues, uuderivs, _duuWeights, start, end)
516 Вызывает this->update(srcValues, uvderivs, _duvWeights, start, end)
517 Вызывает this->update(srcValues, vvderivs, _dvvWeights, start, end)
```

<a id="sym-1865248"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::Update2ndDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 521 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::Update2ndDerivs(T1 const & srcBase,int numBase,T2 const & srcRef,U & uuderivs,U & uvderivs,U & vvderivs,int start=-1,int end=-1) const
```

AST · строки 521–527

```
524 Вызывает this->update(srcBase, numBase, srcRef, uuderivs, _duuWeights, start, end)
525 Вызывает this->update(srcBase, numBase, srcRef, uvderivs, _duvWeights, start, end)
526 Вызывает this->update(srcBase, numBase, srcRef, vvderivs, _dvvWeights, start, end)
```

<a id="sym-1865249"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::Update2ndDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 531 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::Update2ndDerivs(T const * src,T * uuderivs,U * uvderivs,U * vvderivs,int start=-1,int end=-1) const
```

AST · строки 531–537

```
534 Вызывает this->update(src, uuderivs, _duuWeights, start, end)
535 Вызывает this->update(src, uvderivs, _duvWeights, start, end)
536 Вызывает this->update(src, vvderivs, _dvvWeights, start, end)
```

<a id="sym-1865250"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::Update2ndDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 539 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::Update2ndDerivs(T1 const * srcBase,int numBase,T2 const * srcRef,U * uuderivs,U * uvderivs,U * vvderivs,int start=-1,int end=-1) const
```

AST · строки 539–545

```
542 Вызывает this->update(srcBase, numBase, srcRef, uuderivs, _duuWeights, start, end)
543 Вызывает this->update(srcBase, numBase, srcRef, uvderivs, _duvWeights, start, end)
544 Вызывает this->update(srcBase, numBase, srcRef, vvderivs, _dvvWeights, start, end)
```

<a id="sym-1865251"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::Clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 548 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::Clear()
```

Комментарий исходника

```
\brief Clears the stencils from the table
```

<a id="sym-1865252"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::resize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 554 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::resize(int nstencils,int nelems)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865265)

Комментарий исходника

```
Resize the table arrays (factory helper)
```

<a id="sym-1865253"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTable::GetLimitStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 571 · function

```
LimitStencil OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTable::GetLimitStencil(Index index) const
```

AST · строки 571–573

```
572 Возвращает LimitStencil(BaseTable::GetLimitStencil(index))
```

<a id="sym-1865254"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTable::operator [] 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 574 · function

```
LimitStencil OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTable::operator [] (Index index) const
```

AST · строки 574–576

```
575 Возвращает LimitStencil(BaseTable::GetLimitStencil(index))
```

<a id="sym-1865255"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTable::LimitStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 579 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTable::LimitStencilTable(int numControlVerts,std::vector<int> const & offsets,std::vector<int> const & sizes,std::vector<int> const & sources,std::vector<float> const & weights,std::vector<float> const & duWeights,std::vector<float> const & dvWeights,std::vector<float> const & duuWeights,std::vector<float> const & duvWeights,std::vector<float> const & dvvWeights,bool includeCoarseVerts,size_t firstOffset)
```

AST · строки 579–594

```
591 Инициализирует — : BaseTable(numControlVerts, offsets, sizes, sources, weights, duWeights, dvWeights, duuWeights, duvWeights, dvvWeights, includeCoarseVerts, firstOffset)
594 Пустое тело функции.
```

<a id="sym-1865256"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::update

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 601 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::update(T1 const & srcBase,int numBase,T2 const & srcRef,U & dstValues,std::vector<REAL> const & valueWeights,Index start,Index end) const
```

AST · строки 601–630

```
605 Объявляет — int const * sizes = &_sizes.at(0);
606 Объявляет — Index const * indices = &_indices.at(0);
607 Объявляет — REAL const * weights = &valueWeights.at(0);
609 Если (start > 0)
610   Вызывает assert(start < (Index)_offsets.size())
611   Обновляет sizes операцией += с start
612   Обновляет indices операцией += с _offsets[start]
613   Обновляет weights операцией += с _offsets[start]
614 Иначе
615   Записывает в start значение 0
618 Объявляет — int nstencils = ((end < start) ? GetNumStencils() : end) - start;
620 Цикл — for (int i = 0; i < nstencils; ++i, ++sizes)
621   Вызывает dstValues[start + i].Clear()
622   Цикл — for (int j = 0; j < *sizes; ++j, ++indices, ++weights)
623     Если (*indices < numBase)
624       Вызывает dstValues[start + i].AddWithWeight(srcBase[*indices], *weights)
625     Иначе
626       Вызывает dstValues[start + i].AddWithWeight(srcRef[*indices - numBase], *weights)
```

<a id="sym-1865257"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::update

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 633 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::update(T const & srcValues,U & dstValues,std::vector<REAL> const & valueWeights,Index start,Index end) const
```

AST · строки 633–657

```
636 Объявляет — int const * sizes = &_sizes.at(0);
637 Объявляет — Index const * indices = &_indices.at(0);
638 Объявляет — REAL const * weights = &valueWeights.at(0);
640 Если (start > 0)
641   Вызывает assert(start < (Index)_offsets.size())
642   Обновляет sizes операцией += с start
643   Обновляет indices операцией += с _offsets[start]
644   Обновляет weights операцией += с _offsets[start]
645 Иначе
646   Записывает в start значение 0
649 Объявляет — int nstencils = ((end < start) ? GetNumStencils() : end) - start;
651 Цикл — for (int i = 0; i < nstencils; ++i, ++sizes)
652   Вызывает dstValues[start + i].Clear()
653   Цикл — for (int j = 0; j < *sizes; ++j, ++indices, ++weights)
654     Вызывает dstValues[start + i].AddWithWeight(srcValues[*indices], *weights)
```

<a id="sym-1865258"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::generateOffsets

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 661 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::generateOffsets()
```

AST · строки 661–669

```
662 Объявляет — Index offset=0;
663 Объявляет — int noffsets = (int)_sizes.size();
664 Вызывает _offsets.resize(noffsets)
665 Цикл — for (int i=0; i<(int)_sizes.size(); ++i )
666   Записывает в _offsets[i] значение offset
667   Обновляет offset операцией += с _sizes[i]
```

<a id="sym-1865259"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::resize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 673 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::resize(int nstencils,int nelems)
```

AST · строки 673–677

```
674 Вызывает _sizes.resize(nstencils)
675 Вызывает _indices.resize(nelems)
676 Вызывает _weights.resize(nelems)
```

<a id="sym-1865260"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::reserve

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 681 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::reserve(int nstencils,int nelems)
```

AST · строки 681–685

```
682 Вызывает _sizes.reserve(nstencils)
683 Вызывает _indices.reserve(nelems)
684 Вызывает _weights.reserve(nelems)
```

<a id="sym-1865261"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::shrinkToFit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 689 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::shrinkToFit()
```

AST · строки 689–693

```
690 Вызывает std::vector<int>(_sizes).swap(_sizes)
691 Вызывает std::vector<Index>(_indices).swap(_indices)
692 Вызывает std::vector<REAL>(_weights).swap(_weights)
```

<a id="sym-1865262"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::finalize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 697 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::finalize()
```

AST · строки 697–700

```
698 Вызывает shrinkToFit()
699 Вызывает generateOffsets()
```

<a id="sym-1865263"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 705 · function

```
StencilReal<REAL> OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::GetStencil(Index i) const
```

AST · строки 705–713

```
706 Вызывает assert((! _offsets.empty()) && i<(int)_offsets.size())
708 Объявляет — Index ofs = _offsets[i];
710 Возвращает StencilReal<REAL>(const_cast<int*>(&_sizes[i]), const_cast<Index*>(&_indices[ofs]), const_cast<REAL*>(&_weights[ofs]))
```

<a id="sym-1865264"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::operator [] 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 717 · function

```
StencilReal<REAL> OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableReal::operator [] (Index index) const
```

Возвращает результат GetStencil с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–719

```
718 Возвращает GetStencil(index)
```

<a id="sym-1865265"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::resize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 723 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::resize(int nstencils,int nelems)
```

AST · строки 723–727

```
724 Вызывает StencilTableReal<REAL>::resize(nstencils, nelems)
725 Вызывает _duWeights.resize(nelems)
726 Вызывает _dvWeights.resize(nelems)
```

<a id="sym-1865266"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetLimitStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 732 · function

```
LimitStencilReal<REAL> OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::GetLimitStencil(Index i) const
```

AST · строки 732–761

```
733 Вызывает assert((! this->GetOffsets().empty()) && i<(int)this->GetOffsets().size())
735 Объявляет — Index ofs = this->GetOffsets()[i];
737 Если (!_duWeights.empty() && !_dvWeights.empty() && !_duuWeights.empty() && !_duvWeights.empty() && !_dvvWeights.empty())
739   Возвращает LimitStencilReal<REAL>( const_cast<int *>(&this->GetSizes()[i]), const_cast<Index *>(&this->GetControlIndices()[ofs]), const_cast<REAL *>(&this->GetWeights()[ofs]), const_cast<REAL *>(&GetDuWeights()[ofs]), const_cast<REAL *>(&GetDvWeights()[ofs]), const_cast<REAL *>(&GetDuuWeights()[ofs]), const_cast<REAL *>(&GetDuvWeights()[ofs]), const_cast<REAL *>(&GetDvvWeights()[ofs]) )
748 Иначе
748   Если (!_duWeights.empty() && !_dvWeights.empty())
749     Возвращает LimitStencilReal<REAL>( const_cast<int *>(&this->GetSizes()[i]), const_cast<Index *>(&this->GetControlIndices()[ofs]), const_cast<REAL *>(&this->GetWeights()[ofs]), const_cast<REAL *>(&GetDuWeights()[ofs]), const_cast<REAL *>(&GetDvWeights()[ofs]) )
755   Иначе
756     Возвращает LimitStencilReal<REAL>( const_cast<int *>(&this->GetSizes()[i]), const_cast<Index *>(&this->GetControlIndices()[ofs]), const_cast<REAL *>(&this->GetWeights()[ofs]) )
```

<a id="sym-1865267"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::operator [] 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTable.h, строка 765 · function

```
LimitStencilReal<REAL> OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableReal::operator [] (Index index) const
```

Возвращает результат GetLimitStencil с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–767

```
766 Возвращает GetLimitStencil(index)
```

<a id="sym-1865268"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::Options::Options

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 46 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::Options::Options()
```

AST · строки 46–52

```
46 Инициализирует — : interpolationMode(INTERPOLATE_VERTEX), generateOffsets(false), generateControlVerts(false), generateIntermediateLevels(true), factorizeIntermediateLevels(true), maxLevel(10), fvarChannel(0)
52 Пустое тело функции.
```

<a id="sym-1865269"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 77 · prototype

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::Create(TopologyRefiner const & refiner,Options options=Options ())
```

Комментарий исходника

```
\brief Instantiates StencilTable from TopologyRefiner that have been
refined uniformly or adaptively.

\note The factory only creates stencils for vertices that have already
been refined in the TopologyRefiner. Use RefineUniform() or
RefineAdaptive() before constructing the stencils.

@param refiner  The TopologyRefiner containing the topology

@param options  Options controlling the creation of the table
```

<a id="sym-1865270"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 93 · prototype

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::Create(int numTables,StencilTableReal<REAL> const ** tables)
```

Комментарий исходника

```
\brief Instantiates StencilTable by concatenating an array of existing
stencil tables.

\note This factory checks that the stencil tables point to the same set
of supporting control vertices - no re-indexing is done.
GetNumControlVertices() *must* return the same value for all input
tables.

@param numTables Number of input StencilTables

@param tables    Array of input StencilTables
```

<a id="sym-1865271"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::AppendLocalPointStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 111 · prototype

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::AppendLocalPointStencilTable(TopologyRefiner const & refiner,StencilTableReal<REAL> const * baseStencilTable,StencilTableReal<REAL> const * localPointStencilTable,bool factorize=true)
```

Комментарий исходника

```
\brief Utility function for stencil splicing for local point stencils.

@param refiner              The TopologyRefiner containing the topology

@param baseStencilTable     Input StencilTable for refined vertices

@param localPointStencilTable
StencilTable for the change of basis patch points.

@param factorize            If factorize is set to true, endcap stencils will be
factorized with supporting vertices from baseStencil
table so that the endcap points can be computed
directly from control vertices.
```

<a id="sym-1865272"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::AppendLocalPointStencilTableVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 131 · function

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::AppendLocalPointStencilTableVarying(TopologyRefiner const & refiner,StencilTableReal<REAL> const * baseStencilTable,StencilTableReal<REAL> const * localPointStencilTable,bool factorize=true)
```

Возвращает результат AppendLocalPointStencilTable с аргументами  refiner, baseStencilTable, localPointStencilTable, factorize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–138

```
136 Возвращает AppendLocalPointStencilTable( refiner, baseStencilTable, localPointStencilTable, factorize)
```

<a id="sym-1865273"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::AppendLocalPointStencilTableFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 157 · prototype

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::AppendLocalPointStencilTableFaceVarying(TopologyRefiner const & refiner,StencilTableReal<REAL> const * baseStencilTable,StencilTableReal<REAL> const * localPointStencilTable,int channel=0,bool factorize=true)
```

Комментарий исходника

```
\brief Utility function for stencil splicing for local point
face-varying stencils.

@param refiner              The TopologyRefiner containing the topology

@param baseStencilTable     Input StencilTable for refined vertices

@param localPointStencilTable
StencilTable for the change of basis patch points.

@param channel              face-varying channel

@param factorize            If factorize is set to true, endcap stencils will be
factorized with supporting vertices from baseStencil
table so that the endcap points can be computed
directly from control vertices.
```

<a id="sym-1865274"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::generateControlVertStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 167 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::generateControlVertStencils(int numControlVerts,StencilReal<REAL> & dst)
```

Комментарий исходника

```
Generate stencils for the coarse control-vertices (single weight = 1.0f)
```

<a id="sym-1865275"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::appendLocalPointStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 172 · prototype

```
StencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactoryReal::appendLocalPointStencilTable(TopologyRefiner const & refiner,StencilTableReal<REAL> const * baseStencilTable,StencilTableReal<REAL> const * localPointStencilTable,int channel,bool factorize)
```

Комментарий исходника

```
Internal method to splice local point stencils
```

<a id="sym-1865276"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableFactoryReal::Options::Options

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 204 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableFactoryReal::Options::Options()
```

AST · строки 204–207

```
204 Инициализирует — : interpolationMode(INTERPOLATE_VERTEX), generate1stDerivatives(true), generate2ndDerivatives(false), fvarChannel(0)
207 Пустое тело функции.
```

<a id="sym-1865277"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableFactoryReal::LocationArray::LocationArray

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 218 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableFactoryReal::LocationArray::LocationArray()
```

AST · строки 218–218

```
218 Инициализирует — : ptexIdx(-1), numLocations(0), s(0), t(0)
218 Пустое тело функции.
```

<a id="sym-1865278"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableFactoryReal::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 252 · prototype

```
LimitStencilTableReal<REAL> const * OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableFactoryReal::Create(TopologyRefiner const & refiner,LocationArrayVec const & locationArrays,StencilTableReal<REAL> const * cvStencils=0,PatchTable const * patchTable=0,Options options=Options ())
```

Комментарий исходника

```
\brief Instantiates LimitStencilTable from a TopologyRefiner that has
been refined either uniformly or adaptively.

@param refiner          The TopologyRefiner containing the topology

@param locationArrays   An array of surface location descriptors
(see LocationArray)

@param cvStencils       A StencilTable generated from the TopologyRefiner
(Optional: prevents redundant instantiation of the
table if available. The given table must at least
contain stencils for all control points and all
refined points -- any stencils for local points of
a PatchTable must match the PatchTable provided or
internally generated)

@param patchTable       A PatchTable generated from the TopologyRefiner
(Optional: prevents redundant instantiation of the
table if available. The given table must match
the optional StencilTable if also provided)

@param options          Options controlling the creation of the table
```

<a id="sym-1865279"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactory::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 276 · function

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactory::Create(TopologyRefiner const & refiner,Options options=Options ())
```

AST · строки 276–281

```
279 Возвращает reinterpret_cast<StencilTable const *>( BaseFactory::Create(refiner, options))
```

<a id="sym-1865280"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactory::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 283 · function

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactory::Create(int numTables,StencilTable const ** tables)
```

AST · строки 283–289

```
286 Возвращает reinterpret_cast<StencilTable const *>( BaseFactory::Create(numTables, reinterpret_cast<BaseTable const **>(tables)))
```

<a id="sym-1865281"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactory::AppendLocalPointStencilTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 291 · function

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactory::AppendLocalPointStencilTable(TopologyRefiner const & refiner,StencilTable const * baseStencilTable,StencilTable const * localPointStencilTable,bool factorize=true)
```

AST · строки 291–302

```
297 Возвращает reinterpret_cast<StencilTable const *>( BaseFactory::AppendLocalPointStencilTable(refiner, static_cast<BaseTable const *>(baseStencilTable), static_cast<BaseTable const *>(localPointStencilTable), factorize))
```

<a id="sym-1865282"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactory::AppendLocalPointStencilTableVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 304 · function

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactory::AppendLocalPointStencilTableVarying(TopologyRefiner const & refiner,StencilTable const * baseStencilTable,StencilTable const * localPointStencilTable,bool factorize=true)
```

AST · строки 304–315

```
310 Возвращает reinterpret_cast<StencilTable const *>( BaseFactory::AppendLocalPointStencilTableVarying(refiner, static_cast<BaseTable const *>(baseStencilTable), static_cast<BaseTable const *>(localPointStencilTable), factorize))
```

<a id="sym-1865283"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactory::AppendLocalPointStencilTableFaceVarying

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 317 · function

```
StencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::StencilTableFactory::AppendLocalPointStencilTableFaceVarying(TopologyRefiner const & refiner,StencilTable const * baseStencilTable,StencilTable const * localPointStencilTable,int channel=0,bool factorize=true)
```

AST · строки 317–329

```
324 Возвращает reinterpret_cast<StencilTable const *>( BaseFactory::AppendLocalPointStencilTableFaceVarying(refiner, static_cast<BaseTable const *>(baseStencilTable), static_cast<BaseTable const *>(localPointStencilTable), channel, factorize))
```

<a id="sym-1865284"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableFactory::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/stencilTableFactory.h, строка 343 · function

```
LimitStencilTable const * OpenSubdiv::OPENSUBDIV_VERSION::Far::LimitStencilTableFactory::Create(TopologyRefiner const & refiner,LocationArrayVec const & locationArrays,StencilTable const * cvStencils=0,PatchTable const * patchTable=0,Options options=Options ())
```

AST · строки 343–357

```
350 Возвращает reinterpret_cast<LimitStencilTable const *>( BaseFactory::Create( refiner, locationArrays, static_cast<BaseTable const *>(cvStencils), patchTable, options))
```

<a id="sym-1865285"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyDescriptor::FVarChannel::FVarChannel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyDescriptor.h, строка 61 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyDescriptor::FVarChannel::FVarChannel()
```

AST · строки 61–61

```
61 Инициализирует — : numValues(0), valueIndices(0)
61 Пустое тело функции.
```

<a id="sym-1865286"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyDescriptor::TopologyDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyDescriptor.h, строка 67 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyDescriptor::TopologyDescriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1865287"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::resizeComponentTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyDescriptor.h, строка 79 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::resizeComponentTopology(TopologyRefiner & refiner,TopologyDescriptor const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865288"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyDescriptor.h, строка 84 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTopology(TopologyRefiner & refiner,TopologyDescriptor const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865289"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyDescriptor.h, строка 89 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTags(TopologyRefiner & refiner,TopologyDescriptor const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865290"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignFaceVaryingTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyDescriptor.h, строка 94 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignFaceVaryingTopology(TopologyRefiner & refiner,TopologyDescriptor const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865291"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::reportInvalidTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyDescriptor.h, строка 99 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::reportInvalidTopology(TopologyError errCode,char const * msg,TopologyDescriptor const & desc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 319](symbols-1866.md#sym-1865422)

<a id="sym-1865292"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 45 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumVertices() const
```

Возвращает результат _level->getNumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает _level->getNumVertices()
```

<a id="sym-1865293"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 48 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumFaces() const
```

Возвращает результат _level->getNumFaces без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает _level->getNumFaces()
```

<a id="sym-1865294"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 51 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumEdges() const
```

Возвращает результат _level->getNumEdges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает _level->getNumEdges()
```

<a id="sym-1865295"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 54 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumFaceVertices() const
```

Возвращает результат _level->getNumFaceVerticesTotal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает _level->getNumFaceVerticesTotal()
```

<a id="sym-1865296"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 76 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceVertices(Index f) const
```

Возвращает результат _level->getFaceVertices с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает _level->getFaceVertices(f)
```

<a id="sym-1865297"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 79 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceEdges(Index f) const
```

Возвращает результат _level->getFaceEdges с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает _level->getFaceEdges(f)
```

<a id="sym-1865298"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 82 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeVertices(Index e) const
```

Возвращает результат _level->getEdgeVertices с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает _level->getEdgeVertices(e)
```

<a id="sym-1865299"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 85 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeFaces(Index e) const
```

Возвращает результат _level->getEdgeFaces с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает _level->getEdgeFaces(e)
```

<a id="sym-1865300"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 88 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexFaces(Index v) const
```

Возвращает результат _level->getVertexFaces с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает _level->getVertexFaces(v)
```

<a id="sym-1865301"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 91 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexEdges(Index v) const
```

Возвращает результат _level->getVertexEdges с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает _level->getVertexEdges(v)
```

<a id="sym-1865302"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 94 · function

```
ConstLocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexFaceLocalIndices(Index v) const
```

Возвращает результат _level->getVertexFaceLocalIndices с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает _level->getVertexFaceLocalIndices(v)
```

<a id="sym-1865303"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexEdgeLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 97 · function

```
ConstLocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexEdgeLocalIndices(Index v) const
```

Возвращает результат _level->getVertexEdgeLocalIndices с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает _level->getVertexEdgeLocalIndices(v)
```

<a id="sym-1865304"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 100 · function

```
ConstLocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeFaceLocalIndices(Index e) const
```

Возвращает результат _level->getEdgeFaceLocalIndices с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает _level->getEdgeFaceLocalIndices(e)
```

<a id="sym-1865305"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::FindEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 103 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::FindEdge(Index v0,Index v1) const
```

Возвращает результат _level->findEdge с аргументами v0, v1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает _level->findEdge(v0, v1)
```

<a id="sym-1865306"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsEdgeNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 111 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsEdgeNonManifold(Index e) const
```

Возвращает результат _level->isEdgeNonManifold с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает _level->isEdgeNonManifold(e)
```

<a id="sym-1865307"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 114 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexNonManifold(Index v) const
```

Возвращает результат _level->isVertexNonManifold с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает _level->isVertexNonManifold(v)
```

<a id="sym-1865308"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsEdgeBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 117 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsEdgeBoundary(Index e) const
```

AST · строки 117–117

```
117 Возвращает _level->getEdgeTag(e)._boundary
```

<a id="sym-1865309"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 120 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexBoundary(Index v) const
```

AST · строки 120–120

```
120 Возвращает _level->getVertexTag(v)._boundary
```

<a id="sym-1865310"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexCorner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 123 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexCorner(Index v) const
```

AST · строки 123–123

```
123 Возвращает (_level->getNumVertexFaces(v) == 1)
```

<a id="sym-1865311"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexValenceRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 145 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexValenceRegular(Index v) const
```

AST · строки 145–145

```
145 Возвращает !_level->getVertexTag(v)._xordinary || IsVertexCorner(v)
```

<a id="sym-1865312"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 156 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeSharpness(Index e) const
```

Возвращает результат _level->getEdgeSharpness с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает _level->getEdgeSharpness(e)
```

<a id="sym-1865313"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 159 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexSharpness(Index v) const
```

Возвращает результат _level->getVertexSharpness с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает _level->getVertexSharpness(v)
```

<a id="sym-1865314"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsEdgeInfSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 162 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsEdgeInfSharp(Index e) const
```

AST · строки 162–162

```
162 Возвращает _level->getEdgeTag(e)._infSharp
```

<a id="sym-1865315"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexInfSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 165 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexInfSharp(Index v) const
```

AST · строки 165–165

```
165 Возвращает _level->getVertexTag(v)._infSharp
```

<a id="sym-1865316"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsEdgeSemiSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 168 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsEdgeSemiSharp(Index e) const
```

AST · строки 168–168

```
168 Возвращает _level->getEdgeTag(e)._semiSharp
```

<a id="sym-1865317"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexSemiSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 171 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsVertexSemiSharp(Index v) const
```

AST · строки 171–171

```
171 Возвращает _level->getVertexTag(v)._semiSharp
```

<a id="sym-1865318"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsFaceHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 174 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::IsFaceHole(Index f) const
```

Возвращает результат _level->isFaceHole с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает _level->isFaceHole(f)
```

<a id="sym-1865319"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexRule

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 177 · function

```
Sdc::Crease::Rule OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexRule(Index v) const
```

Возвращает результат _level->getVertexRule с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает _level->getVertexRule(v)
```

<a id="sym-1865320"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 213 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumFVarChannels() const
```

Возвращает результат _level->getNumFVarChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает _level->getNumFVarChannels()
```

<a id="sym-1865321"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 217 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetNumFVarValues(int channel=0) const
```

Возвращает результат _level->getNumFVarValues с аргументами channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает _level->getNumFVarValues(channel)
```

<a id="sym-1865322"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 220 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceFVarValues(Index f,int channel=0) const
```

Возвращает результат _level->getFaceFVarValues с аргументами f, channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–222

```
221 Возвращает _level->getFaceFVarValues(f, channel)
```

<a id="sym-1865323"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::DoesVertexFVarTopologyMatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 225 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::DoesVertexFVarTopologyMatch(Index v,int channel=0) const
```

Возвращает результат _level->doesVertexFVarTopologyMatch с аргументами v, channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–227

```
226 Возвращает _level->doesVertexFVarTopologyMatch(v, channel)
```

<a id="sym-1865324"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::DoesEdgeFVarTopologyMatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 230 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::DoesEdgeFVarTopologyMatch(Index e,int channel=0) const
```

Возвращает результат _level->doesEdgeFVarTopologyMatch с аргументами e, channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–232

```
231 Возвращает _level->doesEdgeFVarTopologyMatch(e, channel)
```

<a id="sym-1865325"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::DoesFaceFVarTopologyMatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 235 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::DoesFaceFVarTopologyMatch(Index f,int channel=0) const
```

Возвращает результат _level->doesFaceFVarTopologyMatch с аргументами f, channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–237

```
236 Возвращает _level->doesFaceFVarTopologyMatch(f, channel)
```

<a id="sym-1865326"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceChildFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 245 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceChildFaces(Index f) const
```

Возвращает результат _refToChild->getFaceChildFaces с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает _refToChild->getFaceChildFaces(f)
```

<a id="sym-1865327"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceChildEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 248 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceChildEdges(Index f) const
```

Возвращает результат _refToChild->getFaceChildEdges с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает _refToChild->getFaceChildEdges(f)
```

<a id="sym-1865328"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeChildEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 251 · function

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeChildEdges(Index e) const
```

Возвращает результат _refToChild->getEdgeChildEdges с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает _refToChild->getEdgeChildEdges(e)
```

<a id="sym-1865329"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceChildVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 254 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceChildVertex(Index f) const
```

Возвращает результат _refToChild->getFaceChildVertex с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает _refToChild->getFaceChildVertex(f)
```

<a id="sym-1865330"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeChildVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 257 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetEdgeChildVertex(Index e) const
```

Возвращает результат _refToChild->getEdgeChildVertex с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает _refToChild->getEdgeChildVertex(e)
```

<a id="sym-1865331"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexChildVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 260 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetVertexChildVertex(Index v) const
```

Возвращает результат _refToChild->getVertexChildVertex с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает _refToChild->getVertexChildVertex(v)
```

<a id="sym-1865332"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceParentFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 263 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::GetFaceParentFace(Index f) const
```

Возвращает результат _refToParent->getChildFaceParentFace с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает _refToParent->getChildFaceParentFace(f)
```

<a id="sym-1865333"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::ValidateTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 269 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::ValidateTopology() const
```

Возвращает результат _level->validateTopology без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает _level->validateTopology()
```

<a id="sym-1865334"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::PrintTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 270 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::PrintTopology(bool children=true) const
```

AST · строки 270–270

```
270 Вызывает _level->print((children && _refToChild) ? _refToChild : 0)
```

<a id="sym-1865335"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::TopologyLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 283 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::TopologyLevel()
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1865336"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::~TopologyLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyLevel.h, строка 284 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyLevel::~TopologyLevel()
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1865337"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::TopologyRefiner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 39 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::TopologyRefiner(Sdc::SchemeType type,Sdc::Options options=Sdc::Options ())
```

Комментарий исходника

```
\brief Constructor
```

<a id="sym-1865338"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::~TopologyRefiner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 42 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::~TopologyRefiner()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-1865339"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetSchemeType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 45 · function

```
Sdc::SchemeType OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetSchemeType() const
```

AST · строки 45–45

```
45 Возвращает _subdivType
```

<a id="sym-1865340"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetSchemeOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 48 · function

```
Sdc::Options OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetSchemeOptions() const
```

AST · строки 48–48

```
48 Возвращает _subdivOptions
```

<a id="sym-1865341"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::IsUniform

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 51 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::IsUniform() const
```

AST · строки 51–51

```
51 Возвращает _isUniform
```

<a id="sym-1865342"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumLevels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 54 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumLevels() const
```

AST · строки 54–54

```
54 Возвращает (int)_farLevels.size()
```

<a id="sym-1865343"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetMaxLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 57 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetMaxLevel() const
```

AST · строки 57–57

```
57 Возвращает _maxLevel
```

<a id="sym-1865344"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetMaxValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 60 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetMaxValence() const
```

AST · строки 60–60

```
60 Возвращает _maxValence
```

<a id="sym-1865345"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::HasHoles

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 63 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::HasHoles() const
```

AST · строки 63–63

```
63 Возвращает _hasHoles
```

<a id="sym-1865346"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumVerticesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 66 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumVerticesTotal() const
```

AST · строки 66–66

```
66 Возвращает _totalVertices
```

<a id="sym-1865347"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumEdgesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 69 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumEdgesTotal() const
```

AST · строки 69–69

```
69 Возвращает _totalEdges
```

<a id="sym-1865348"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumFacesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 72 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumFacesTotal() const
```

AST · строки 72–72

```
72 Возвращает _totalFaces
```

<a id="sym-1865349"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumFaceVerticesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 75 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumFaceVerticesTotal() const
```

AST · строки 75–75

```
75 Возвращает _totalFaceVertices
```

<a id="sym-1865350"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 78 · function

```
TopologyLevel const & OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetLevel(int level) const
```

Возвращает результат индексирования _farLevels значением level. Проверка допустимости индекса внутри оператора [] зависит от типа _farLevels.

Границы Ctags · строки 78–78

```
78 Возвращает _farLevels[level]
```

<a id="sym-1865351"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::UniformOptions::UniformOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 103 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::UniformOptions::UniformOptions(int level)
```

AST · строки 103–106

```
103 Инициализирует — : refinementLevel(level & 0xf), orderVerticesFromFacesFirst(false), fullTopologyInLastLevel(false)
106 Пустое тело функции.
```

<a id="sym-1865352"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::UniformOptions::SetRefinementLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 109 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::UniformOptions::SetRefinementLevel(int level)
```

AST · строки 109–109

```
109 Записывает в refinementLevel значение level & 0xf
```

<a id="sym-1865353"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::RefineUniform

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 129 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::RefineUniform(UniformOptions options)
```

Комментарий исходника

```
\brief Refine the topology uniformly

This method applies uniform refinement to the level specified in the
given UniformOptions.

Note the impact of the UniformOption to generate fullTopologyInLastLevel
and be sure it is assigned to satisfy the needs of the resulting refinement.

@param options   Options controlling uniform refinement
```

<a id="sym-1865354"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetUniformOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 132 · function

```
UniformOptions OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetUniformOptions() const
```

AST · строки 132–132

```
132 Возвращает _uniformOptions
```

<a id="sym-1865355"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::AdaptiveOptions::AdaptiveOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 141 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::AdaptiveOptions::AdaptiveOptions(int level)
```

AST · строки 141–147

```
141 Инициализирует — : isolationLevel(level & 0xf), secondaryLevel(0xf), useSingleCreasePatch(false), useInfSharpPatch(false), considerFVarChannels(false), orderVerticesFromFacesFirst(false)
147 Пустое тело функции.
```

<a id="sym-1865356"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::AdaptiveOptions::SetIsolationLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 150 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::AdaptiveOptions::SetIsolationLevel(int level)
```

AST · строки 150–150

```
150 Записывает в isolationLevel значение level & 0xf
```

<a id="sym-1865357"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::AdaptiveOptions::SetSecondaryLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 153 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::AdaptiveOptions::SetSecondaryLevel(int level)
```

AST · строки 153–153

```
153 Записывает в secondaryLevel значение level & 0xf
```

<a id="sym-1865358"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::RefineAdaptive

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 175 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::RefineAdaptive(AdaptiveOptions options,ConstIndexArray selectedFaces=ConstIndexArray ())
```

Комментарий исходника

```
\brief Feature Adaptive topology refinement

@param options         Options controlling adaptive refinement

@param selectedFaces   Limit adaptive refinement to the specified faces
```

<a id="sym-1865359"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetAdaptiveOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 179 · function

```
AdaptiveOptions OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetAdaptiveOptions() const
```

AST · строки 179–179

```
179 Возвращает _adaptiveOptions
```

<a id="sym-1865360"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::Unrefine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 182 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::Unrefine()
```

Комментарий исходника

```
\brief Unrefine the topology, keeping only the base level.
```

<a id="sym-1865361"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 190 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumFVarChannels() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865378)

Комментарий исходника

```
\brief Returns the number of face-varying channels in the tables
```

<a id="sym-1865362"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetFVarLinearInterpolation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 193 · prototype

```
Sdc::Options::FVarLinearInterpolation OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetFVarLinearInterpolation(int channel=0) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865379)

Комментарий исходника

```
\brief Returns the face-varying interpolation rule set for a given channel
```

<a id="sym-1865363"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumFVarValuesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 196 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumFVarValuesTotal(int channel=0) const
```

Комментарий исходника

```
\brief Returns the total number of face-varying values in all levels
```

<a id="sym-1865364"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::TopologyRefiner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 215 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::TopologyRefiner(TopologyRefiner const & source)
```

Комментарий исходника

```
Copy constructor exposed via the factory class:
```

<a id="sym-1865365"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::getLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 219 · function

```
Vtr::internal::Level & OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::getLevel(int l)
```

Границы Ctags · строки 219–219

```
219 Возвращает *_levels[l]
```

<a id="sym-1865366"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::getLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 220 · function

```
Vtr::internal::Level const & OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::getLevel(int l) const
```

Границы Ctags · строки 220–220

```
220 Возвращает *_levels[l]
```

<a id="sym-1865367"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::getRefinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 222 · function

```
Vtr::internal::Refinement & OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::getRefinement(int l)
```

Границы Ctags · строки 222–222

```
222 Возвращает *_refinements[l]
```

<a id="sym-1865368"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::getRefinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 223 · function

```
Vtr::internal::Refinement const & OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::getRefinement(int l) const
```

Границы Ctags · строки 223–223

```
223 Возвращает *_refinements[l]
```

<a id="sym-1865369"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::TopologyRefiner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 227 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::TopologyRefiner()
```

AST · строки 227–227

```
227 Инициализирует — : _uniformOptions(0), _adaptiveOptions(0)
227 Пустое тело функции.
```

<a id="sym-1865370"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 228 · function

```
TopologyRefiner & OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::operator =(TopologyRefiner const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 228–228

```
228 Возвращает *this
```

<a id="sym-1865371"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::selectFeatureAdaptiveComponents

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 230 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::selectFeatureAdaptiveComponents(Vtr::internal::SparseSelector & selector,internal::FeatureMask const & mask,ConstIndexArray selectedFaces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865372"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::selectLinearIrregularFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 233 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::selectLinearIrregularFaces(Vtr::internal::SparseSelector & selector,ConstIndexArray selectedFaces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865373"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::initializeInventory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 236 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::initializeInventory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1865374"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::updateInventory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 237 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::updateInventory(Vtr::internal::Level const & newLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865375"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::appendLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 239 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::appendLevel(Vtr::internal::Level & newLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865376"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::appendRefinement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 240 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::appendRefinement(Vtr::internal::Refinement & newRefinement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865377"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::assembleFarLevels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 241 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::assembleFarLevels()
```

Реализация для этой записи пока не установлена.

<a id="sym-1865378"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 276 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetNumFVarChannels() const
```

AST · строки 276–279

```
278 Возвращает _levels[0]->getNumFVarChannels()
```

<a id="sym-1865379"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetFVarLinearInterpolation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefiner.h, строка 281 · function

```
Sdc::Options::FVarLinearInterpolation OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefiner::GetFVarLinearInterpolation(int channel) const
```

AST · строки 281–284

```
283 Возвращает _levels[0]->getFVarOptions(channel).GetFVarLinearInterpolation()
```

<a id="sym-1865380"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactoryBase::prepareComponentTopologySizing

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 39 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactoryBase::prepareComponentTopologySizing(TopologyRefiner & refiner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865381"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactoryBase::prepareComponentTopologyAssignment

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 40 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactoryBase::prepareComponentTopologyAssignment(TopologyRefiner & refiner,bool fullValidation,TopologyCallback callback,void const * callbackData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865382"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactoryBase::prepareComponentTagsAndSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 42 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactoryBase::prepareComponentTagsAndSharpness(TopologyRefiner & refiner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865383"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactoryBase::prepareFaceVaryingChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 43 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactoryBase::prepareFaceVaryingChannels(TopologyRefiner & refiner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1865384"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::Options::Options

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 69 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::Options::Options(Sdc::SchemeType sdcType=Sdc::SCHEME_CATMARK,Sdc::Options sdcOptions=Sdc::Options ())
```

AST · строки 69–72

```
69 Инициализирует — : schemeType(sdcType), schemeOptions(sdcOptions), validateFullTopology(false)
72 Пустое тело функции.
```

<a id="sym-1865385"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 96 · prototype

```
TopologyRefiner * OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::Create(MESH const & mesh,Options options=Options ())
```

[Разбор связанной реализации](symbols-1866.md#sym-1865423)

Комментарий исходника

```
\brief Instantiates a TopologyRefiner from client-provided topological
representation.

If only the face-vertices topological relationships are specified
with this factory, edge relationships have to be inferred, which
requires additional processing. If the client topological rep can
provide this information, it is highly recommended to do so.

@param mesh       Client's topological representation (or a converter)

@param options    Options controlling the creation of the TopologyRefiner

@return           A new instance of TopologyRefiner or 0 for failure
```

<a id="sym-1865386"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 111 · prototype

```
TopologyRefiner * OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::Create(TopologyRefiner const & baseLevel)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865424)

Комментарий исходника

```
\brief Instantiates a TopologyRefiner from the base level of an
existing instance.

This allows lightweight copies of the same topology to be refined
differently for each new instance.  As with other classes that refer
to an existing TopologyRefiner, it must generally exist for the entire
lifetime of the new instance.  In this case, the base level of the
original instance must be preserved.

@param baseLevel  An existing TopologyRefiner to share base level.

@return           A new instance of TopologyRefiner or 0 for failure
```

<a id="sym-1865387"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::resizeComponentTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 134 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::resizeComponentTopology(TopologyRefiner & newRefiner,MESH const & mesh)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865455)

Комментарий исходника

```
\brief  Specify the number of vertices, faces, face-vertices, etc.
```

<a id="sym-1865388"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 138 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTopology(TopologyRefiner & newRefiner,MESH const & mesh)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865456)

Комментарий исходника

```
\brief  Specify the relationships between vertices, faces, etc. ie the
face-vertices, vertex-faces, edge-vertices, etc.
```

<a id="sym-1865389"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 141 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTags(TopologyRefiner & newRefiner,MESH const & mesh)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865458)

Комментарий исходника

```
\brief  (Optional) Specify edge or vertex sharpness or face holes
```

<a id="sym-1865390"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignFaceVaryingTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 144 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignFaceVaryingTopology(TopologyRefiner & newRefiner,MESH const & mesh)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865457)

Комментарий исходника

```
\brief  (Optional) Specify face-varying data per face
```

<a id="sym-1865391"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::reportInvalidTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 147 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::reportInvalidTopology(TopologyError errCode,char const * msg,MESH const & mesh)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865459)

Комментарий исходника

```
\brief  (Optional) Control run-time topology validation and error reporting
```

<a id="sym-1865392"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 172 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertices(TopologyRefiner & newRefiner,int count)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865428)

Комментарий исходника

```
\brief Specify the number of vertices to be accommodated
```

<a id="sym-1865393"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 175 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseFaces(TopologyRefiner & newRefiner,int count)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865426)

Комментарий исходника

```
\brief Specify the number of faces to be accommodated
```

<a id="sym-1865394"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 178 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseEdges(TopologyRefiner & newRefiner,int count)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865427)

Комментарий исходника

```
\brief Specify the number of edges to be accommodated
```

<a id="sym-1865395"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 181 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseFaceVertices(TopologyRefiner & newRefiner,Index f,int count)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865432)

Комментарий исходника

```
\brief Specify the number of vertices incident each face
```

<a id="sym-1865396"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 184 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseEdgeFaces(TopologyRefiner & newRefiner,Index e,int count)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865433)

Комментарий исходника

```
\brief Specify the number of faces incident each edge
```

<a id="sym-1865397"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 187 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertexFaces(TopologyRefiner & newRefiner,Index v,int count)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865434)

Комментарий исходника

```
\brief Specify the number of faces incident each vertex
```

<a id="sym-1865398"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 190 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertexEdges(TopologyRefiner & newRefiner,Index v,int count)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865435)

Комментарий исходника

```
\brief Specify the number of edges incident each vertex
```

<a id="sym-1865399"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 192 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseVertices(TopologyRefiner const & newRefiner)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865431)

<a id="sym-1865400"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 193 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseFaces(TopologyRefiner const & newRefiner)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865429)

<a id="sym-1865401"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 194 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseEdges(TopologyRefiner const & newRefiner)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865430)

<a id="sym-1865402"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 222 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceVertices(TopologyRefiner & newRefiner,Index f)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865436)

Комментарий исходника

```
\brief Assign the vertices incident each face
```

<a id="sym-1865403"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 225 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceEdges(TopologyRefiner & newRefiner,Index f)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865437)

Комментарий исходника

```
\brief Assign the edges incident each face
```

<a id="sym-1865404"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 228 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeVertices(TopologyRefiner & newRefiner,Index e)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865438)

Комментарий исходника

```
\brief Assign the vertices incident each edge
```

<a id="sym-1865405"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 231 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeFaces(TopologyRefiner & newRefiner,Index e)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865439)

Комментарий исходника

```
\brief Assign the faces incident each edge
```

<a id="sym-1865406"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 234 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexFaces(TopologyRefiner & newRefiner,Index v)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865440)

Комментарий исходника

```
\brief Assign the faces incident each vertex
```

<a id="sym-1865407"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 237 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexEdges(TopologyRefiner & newRefiner,Index v)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865441)

Комментарий исходника

```
\brief Assign the edges incident each vertex
```

<a id="sym-1865408"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 240 · prototype

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexFaceLocalIndices(TopologyRefiner & newRefiner,Index v)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865443)

Комментарий исходника

```
\brief Assign the local indices of a vertex within each of its incident faces
```

<a id="sym-1865409"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexEdgeLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 242 · prototype

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexEdgeLocalIndices(TopologyRefiner & newRefiner,Index v)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865444)

Комментарий исходника

```
\brief Assign the local indices of a vertex within each of its incident edges
```

<a id="sym-1865410"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 244 · prototype

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeFaceLocalIndices(TopologyRefiner & newRefiner,Index e)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865442)

Комментарий исходника

```
\brief Assign the local indices of an edge within each of its incident faces
```

<a id="sym-1865411"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::populateBaseLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 247 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::populateBaseLocalIndices(TopologyRefiner & newRefiner)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865446)

Комментарий исходника

```
\brief Determine all local indices by inspection (only for pure manifold meshes)
```

<a id="sym-1865412"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseEdgeNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 250 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseEdgeNonManifold(TopologyRefiner & newRefiner,Index e,bool b)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865447)

Комментарий исходника

```
\brief Tag an edge as non-manifold
```

<a id="sym-1865413"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseVertexNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 253 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseVertexNonManifold(TopologyRefiner & newRefiner,Index v,bool b)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865448)

Комментарий исходника

```
\brief Tag a vertex as non-manifold
```

<a id="sym-1865414"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::findBaseEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 268 · prototype

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::findBaseEdge(TopologyRefiner const & newRefiner,Index v0,Index v1)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865445)

Комментарий исходника

```
\brief Identify an edge to be assigned a sharpness value given a vertex pair
```

<a id="sym-1865415"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 271 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseEdgeSharpness(TopologyRefiner & newRefiner,Index e,float sharpness)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865449)

Комментарий исходника

```
\brief Assign a sharpness value to a given edge
```

<a id="sym-1865416"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 274 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseVertexSharpness(TopologyRefiner & newRefiner,Index v,float sharpness)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865450)

Комментарий исходника

```
\brief Assign a sharpness value to a given vertex
```

<a id="sym-1865417"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseFaceHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 277 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseFaceHole(TopologyRefiner & newRefiner,Index f,bool isHole)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865451)

Комментарий исходника

```
\brief Tag a face as a hole
```

<a id="sym-1865418"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::createBaseFVarChannel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 293 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::createBaseFVarChannel(TopologyRefiner & newRefiner,int numValues)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865452)

Комментарий исходника

```
\brief  Create a new face-varying channel with the given number of values
```

<a id="sym-1865419"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::createBaseFVarChannel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 296 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::createBaseFVarChannel(TopologyRefiner & newRefiner,int numValues,Sdc::Options const & fvarOptions)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865453)

Комментарий исходника

```
\brief  Create a new face-varying channel with the given number of values and independent interpolation options
```

<a id="sym-1865420"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 299 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceFVarValues(TopologyRefiner & newRefiner,Index face,int channel=0)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865454)

Комментарий исходника

```
\brief Assign the face-varying values for the corners of each face
```

<a id="sym-1865421"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::populateBaseLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 307 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::populateBaseLevel(TopologyRefiner & refiner,MESH const & mesh,Options options)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865425)

Комментарий исходника

```

Not to be specialized:
```

<a id="sym-1865422"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::reportInvalidTopologyAdapter

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 318 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::reportInvalidTopologyAdapter(TopologyError errCode,char const * msg,MESH const * mesh)
```

Передаёт управление reportInvalidTopology с аргументами errCode, msg, *mesh. Сам вызов записан как отдельная инструкция.

AST · строки 318–320

```
319 Вызывает reportInvalidTopology(errCode, msg, *mesh)
```

<a id="sym-1865423"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 329 · function

```
TopologyRefiner * OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::Create(MESH const & mesh,Options options)
```

AST · строки 329–343

```
331 Объявляет — TopologyRefiner * refiner = new TopologyRefiner(options.schemeType, options.schemeOptions);
333 Если (! populateBaseLevel(*refiner, mesh, options))
334   Операция — delete refiner
335   Возвращает 0
342 Возвращает refiner
```

<a id="sym-1865424"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::Create

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 347 · function

```
TopologyRefiner * OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::Create(TopologyRefiner const & source)
```

AST · строки 347–350

```
349 Возвращает new TopologyRefiner(source)
```

<a id="sym-1865425"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::populateBaseLevel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 354 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::populateBaseLevel(TopologyRefiner & refiner,MESH const & mesh,Options options)
```

AST · строки 354–399

```
370 Если (! resizeComponentTopology(refiner, mesh))
370   Возвращает false
371 Если (! prepareComponentTopologySizing(refiner))
371   Возвращает false
378 Объявляет — bool validate = options.validateFullTopology;
379 Объявляет — TopologyCallback callback = reinterpret_cast<TopologyCallback>(reportInvalidTopologyAdapter);
380 Объявляет — void const * userData = &mesh;
382 Если (! assignComponentTopology(refiner, mesh))
382   Возвращает false
383 Если (! prepareComponentTopologyAssignment(refiner, validate, callback, userData))
383   Возвращает false
389 Если (! assignComponentTags(refiner, mesh))
389   Возвращает false
390 Если (! prepareComponentTagsAndSharpness(refiner))
390   Возвращает false
395 Если (! assignFaceVaryingTopology(refiner, mesh))
395   Возвращает false
396 Если (! prepareFaceVaryingChannels(refiner))
396   Возвращает false
398 Возвращает true
```

<a id="sym-1865426"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 403 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseFaces(TopologyRefiner & newRefiner,int count)
```

AST · строки 403–405

```
404 Вызывает newRefiner._levels[0]->resizeFaces(count)
```

<a id="sym-1865427"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 408 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseEdges(TopologyRefiner & newRefiner,int count)
```

AST · строки 408–410

```
409 Вызывает newRefiner._levels[0]->resizeEdges(count)
```

<a id="sym-1865428"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 413 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertices(TopologyRefiner & newRefiner,int count)
```

AST · строки 413–415

```
414 Вызывает newRefiner._levels[0]->resizeVertices(count)
```

<a id="sym-1865429"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 419 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseFaces(TopologyRefiner const & newRefiner)
```

AST · строки 419–421

```
420 Возвращает newRefiner._levels[0]->getNumFaces()
```

<a id="sym-1865430"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 424 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseEdges(TopologyRefiner const & newRefiner)
```

AST · строки 424–426

```
425 Возвращает newRefiner._levels[0]->getNumEdges()
```

<a id="sym-1865431"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 429 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getNumBaseVertices(TopologyRefiner const & newRefiner)
```

AST · строки 429–431

```
430 Возвращает newRefiner._levels[0]->getNumVertices()
```

<a id="sym-1865432"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 435 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseFaceVertices(TopologyRefiner & newRefiner,Index f,int count)
```

AST · строки 435–438

```
436 Вызывает newRefiner._levels[0]->resizeFaceVertices(f, count)
437 Записывает в newRefiner._hasIrregFaces значение newRefiner._hasIrregFaces || (count != newRefiner._regFaceSize)
```

<a id="sym-1865433"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 441 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseEdgeFaces(TopologyRefiner & newRefiner,Index e,int count)
```

AST · строки 441–443

```
442 Вызывает newRefiner._levels[0]->resizeEdgeFaces(e, count)
```

<a id="sym-1865434"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 446 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertexFaces(TopologyRefiner & newRefiner,Index v,int count)
```

AST · строки 446–448

```
447 Вызывает newRefiner._levels[0]->resizeVertexFaces(v, count)
```

<a id="sym-1865435"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 451 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setNumBaseVertexEdges(TopologyRefiner & newRefiner,Index v,int count)
```

AST · строки 451–453

```
452 Вызывает newRefiner._levels[0]->resizeVertexEdges(v, count)
```

<a id="sym-1865436"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 457 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceVertices(TopologyRefiner & newRefiner,Index f)
```

AST · строки 457–459

```
458 Возвращает newRefiner._levels[0]->getFaceVertices(f)
```

<a id="sym-1865437"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 462 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceEdges(TopologyRefiner & newRefiner,Index f)
```

AST · строки 462–464

```
463 Возвращает newRefiner._levels[0]->getFaceEdges(f)
```

<a id="sym-1865438"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 467 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeVertices(TopologyRefiner & newRefiner,Index e)
```

AST · строки 467–469

```
468 Возвращает newRefiner._levels[0]->getEdgeVertices(e)
```

<a id="sym-1865439"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 472 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeFaces(TopologyRefiner & newRefiner,Index e)
```

AST · строки 472–474

```
473 Возвращает newRefiner._levels[0]->getEdgeFaces(e)
```

<a id="sym-1865440"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 477 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexFaces(TopologyRefiner & newRefiner,Index v)
```

AST · строки 477–479

```
478 Возвращает newRefiner._levels[0]->getVertexFaces(v)
```

<a id="sym-1865441"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 482 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexEdges(TopologyRefiner & newRefiner,Index v)
```

AST · строки 482–484

```
483 Возвращает newRefiner._levels[0]->getVertexEdges(v)
```

<a id="sym-1865442"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 488 · function

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseEdgeFaceLocalIndices(TopologyRefiner & newRefiner,Index e)
```

AST · строки 488–490

```
489 Возвращает newRefiner._levels[0]->getEdgeFaceLocalIndices(e)
```

<a id="sym-1865443"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexFaceLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 493 · function

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexFaceLocalIndices(TopologyRefiner & newRefiner,Index v)
```

AST · строки 493–495

```
494 Возвращает newRefiner._levels[0]->getVertexFaceLocalIndices(v)
```

<a id="sym-1865444"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexEdgeLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 498 · function

```
LocalIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseVertexEdgeLocalIndices(TopologyRefiner & newRefiner,Index v)
```

AST · строки 498–500

```
499 Возвращает newRefiner._levels[0]->getVertexEdgeLocalIndices(v)
```

<a id="sym-1865445"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::findBaseEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 504 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::findBaseEdge(TopologyRefiner const & newRefiner,Index v0,Index v1)
```

AST · строки 504–506

```
505 Возвращает newRefiner._levels[0]->findEdge(v0, v1)
```

<a id="sym-1865446"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::populateBaseLocalIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 510 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::populateBaseLocalIndices(TopologyRefiner & newRefiner)
```

AST · строки 510–512

```
511 Вызывает newRefiner._levels[0]->populateLocalIndices()
```

<a id="sym-1865447"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseEdgeNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 516 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseEdgeNonManifold(TopologyRefiner & newRefiner,Index e,bool b)
```

AST · строки 516–518

```
517 Вызывает newRefiner._levels[0]->setEdgeNonManifold(e, b)
```

<a id="sym-1865448"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseVertexNonManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 521 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseVertexNonManifold(TopologyRefiner & newRefiner,Index v,bool b)
```

AST · строки 521–523

```
522 Вызывает newRefiner._levels[0]->setVertexNonManifold(v, b)
```

<a id="sym-1865449"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 527 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseEdgeSharpness(TopologyRefiner & newRefiner,Index e,float s)
```

AST · строки 527–529

```
528 Записывает в newRefiner._levels[0]->getEdgeSharpness(e) значение s
```

<a id="sym-1865450"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 532 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseVertexSharpness(TopologyRefiner & newRefiner,Index v,float s)
```

AST · строки 532–534

```
533 Записывает в newRefiner._levels[0]->getVertexSharpness(v) значение s
```

<a id="sym-1865451"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseFaceHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 537 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::setBaseFaceHole(TopologyRefiner & newRefiner,Index f,bool b)
```

AST · строки 537–540

```
538 Вызывает newRefiner._levels[0]->setFaceHole(f, b)
539 Записывает в newRefiner._hasHoles значение newRefiner._hasHoles || b
```

<a id="sym-1865452"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::createBaseFVarChannel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 544 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::createBaseFVarChannel(TopologyRefiner & newRefiner,int numValues)
```

AST · строки 544–546

```
545 Возвращает newRefiner._levels[0]->createFVarChannel(numValues, newRefiner._subdivOptions)
```

<a id="sym-1865453"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::createBaseFVarChannel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 549 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::createBaseFVarChannel(TopologyRefiner & newRefiner,int numValues,Sdc::Options const & fvarOptions)
```

AST · строки 549–553

```
550 Объявляет — Sdc::Options newOptions = newRefiner._subdivOptions;
551 Вызывает newOptions.SetFVarLinearInterpolation(fvarOptions.GetFVarLinearInterpolation())
552 Возвращает newRefiner._levels[0]->createFVarChannel(numValues, newOptions)
```

<a id="sym-1865454"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceFVarValues

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 556 · function

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::getBaseFaceFVarValues(TopologyRefiner & newRefiner,Index face,int channel)
```

AST · строки 556–558

```
557 Возвращает newRefiner._levels[0]->getFaceFVarValues(face, channel)
```

<a id="sym-1865455"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::resizeComponentTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 563 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::resizeComponentTopology(TopologyRefiner &,MESH const &)
```

AST · строки 563–600

```
565 Вызывает Error(FAR_RUNTIME_ERROR, "Failure in TopologyRefinerFactory<>::resizeComponentTopology() -- no specialization provided.")
599 Возвращает false
```

<a id="sym-1865456"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 604 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTopology(TopologyRefiner &,MESH const &)
```

AST · строки 604–653

```
606 Вызывает Error(FAR_RUNTIME_ERROR, "Failure in TopologyRefinerFactory<>::assignComponentTopology() -- no specialization provided.")
652 Возвращает false
```

<a id="sym-1865457"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignFaceVaryingTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 657 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignFaceVaryingTopology(TopologyRefiner &,MESH const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 657–669

```
668 Возвращает true
```

<a id="sym-1865458"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 673 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::assignComponentTags(TopologyRefiner &,MESH const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 673–686

```
685 Возвращает true
```

<a id="sym-1865459"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::reportInvalidTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/topologyRefinerFactory.h, строка 690 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::TopologyRefinerFactory::reportInvalidTopology(TopologyError,char const *,MESH const &)
```

AST · строки 690–698

```
691 Пустое тело функции.
```

<a id="sym-1865460"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::IndexIsValid

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/types.h, строка 33 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::IndexIsValid(Index index)
```

Возвращает результат Vtr::IndexIsValid с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Vtr::IndexIsValid(index)
```

<a id="sym-1865461"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::HbrAllocator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 27 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::HbrAllocator(size_t * memorystat,int blocksize,void (* increment)(size_t bytes),void (* decrement)(size_t bytes),size_t elemsize=sizeof (T))
```

[Разбор связанной реализации](symbols-1866.md#sym-1865468)

Комментарий исходника

```
Constructor
```

<a id="sym-1865462"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::~HbrAllocator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 30 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::~HbrAllocator()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865469)

Комментарий исходника

```
Destructor
```

<a id="sym-1865463"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Allocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 33 · prototype

```
T * OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Allocate()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865471)

Комментарий исходника

```
Create an allocated object
```

<a id="sym-1865464"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Deallocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 36 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Deallocate(T *)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865472)

Комментарий исходника

```
Return an allocated object to the block allocator
```

<a id="sym-1865465"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 39 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Clear()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865470)

Комментарий исходника

```
Clear the allocator, deleting all allocated objects.
```

<a id="sym-1865466"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::SetMemStatsIncrement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 41 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::SetMemStatsIncrement(void (* increment)(size_t bytes))
```

Выполняет присваивание m_increment из increment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в m_increment значение increment
```

<a id="sym-1865467"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::SetMemStatsDecrement

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 43 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::SetMemStatsDecrement(void (* decrement)(size_t bytes))
```

Выполняет присваивание m_decrement из decrement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в m_decrement значение decrement
```

<a id="sym-1865468"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::HbrAllocator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 67 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::HbrAllocator(size_t * memorystat,int blocksize,void (* increment)(size_t bytes),void (* decrement)(size_t bytes),size_t elemsize)
```

AST · строки 67–69

```
68 Инициализирует — : m_memorystat(memorystat), m_blocksize(blocksize), m_elemsize((int)elemsize), m_blocks(0), m_nblocks(0), m_blockCapacity(0), m_freecount(0), m_increment(increment), m_decrement(decrement)
68 Пустое тело функции.
```

<a id="sym-1865469"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::~HbrAllocator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 72 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::~HbrAllocator()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
73 Вызывает Clear()
```

<a id="sym-1865470"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 77 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Clear()
```

AST · строки 77–96

```
78 Цикл — for (int i = 0; i < m_nblocks; ++i)
80   Объявляет — T* blockptr = m_blocks[i];
81   Объявляет — T* startblock = blockptr;
82   Цикл — for (int j = 0; j < m_blocksize; ++j)
83     Вызывает blockptr->~T()
84     Записывает в blockptr значение (T*) ((char*) blockptr + m_elemsize)
86   Вызывает free(startblock)
87   Если (m_decrement)
87     Вызывает m_decrement(m_blocksize * m_elemsize)
88   Обновляет *m_memorystat операцией -= с m_blocksize * m_elemsize
90 Вызывает free(m_blocks)
91 Записывает в m_blocks значение 0
92 Записывает в m_nblocks значение 0
93 Записывает в m_blockCapacity значение 0
94 Записывает в m_freecount значение 0
95 Записывает в m_freelist значение NULL
```

<a id="sym-1865471"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Allocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 100 · function

```
T * OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Allocate()
```

AST · строки 100–139

```
101 Если (!m_freecount)
104   Объявляет — T* block = (T*) malloc(m_blocksize * m_elemsize);
105   Объявляет — T* blockptr = block;
107   Цикл — for (int i = 0; i < m_blocksize; ++i)
108     Операция — new (blockptr) T()
109     Записывает в blockptr значение (T*) ((char*) blockptr + m_elemsize)
111   Если (m_increment)
111     Вызывает m_increment(m_blocksize * m_elemsize)
112   Обновляет *m_memorystat операцией += с m_blocksize * m_elemsize
115   Записывает в blockptr значение block
116   Цикл — for (int i = 0; i < m_blocksize - 1; ++i)
117     Объявляет — T* next = (T*) ((char*) blockptr + m_elemsize);
118     Записывает в blockptr->GetNext() значение next
119     Записывает в blockptr значение next
121   Записывает в blockptr->GetNext() значение 0
122   Записывает в m_freelist значение block
125   Если (m_nblocks + 1 >= m_blockCapacity)
126     Записывает в m_blockCapacity значение m_blockCapacity * 2
127     Если (m_blockCapacity < 1)
127       Записывает в m_blockCapacity значение 1
128     Записывает в m_blocks значение (T**) realloc(m_blocks, m_blockCapacity * sizeof(T*))
130   Записывает в m_blocks[m_nblocks] значение block
131   Операция — m_nblocks++
132   Обновляет m_freecount операцией += с m_blocksize
134 Объявляет — T* obj = m_freelist;
135 Записывает в m_freelist значение obj->GetNext()
136 Записывает в obj->GetNext() значение 0
137 Операция — m_freecount--
138 Возвращает obj
```

<a id="sym-1865472"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Deallocate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/allocator.h, строка 143 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrAllocator::Deallocate(T * obj)
```

AST · строки 143–148

```
144 Вызывает assert(!obj->GetNext())
145 Записывает в obj->GetNext() значение m_freelist
146 Записывает в m_freelist значение obj
147 Операция — m_freecount++
```

<a id="sym-1865473"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HbrBilinearSubdivision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 22 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HbrBilinearSubdivision()
```

AST · строки 22–23

```
23 Инициализирует — : HbrSubdivision<T>()
23 Пустое тело функции.
```

<a id="sym-1865474"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Clone

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 25 · function

```
HbrSubdivision<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Clone() const
```

AST · строки 25–27

```
26 Возвращает new HbrBilinearSubdivision<T>()
```

<a id="sym-1865475"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 29 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Refine(HbrMesh<T> * mesh,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865492)

<a id="sym-1865476"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::RefineFaceAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 30 · prototype

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::RefineFaceAtVertex(HbrMesh<T> * mesh,HbrFace<T> * face,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865493)

<a id="sym-1865477"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::GuaranteeNeighbor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 31 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::GuaranteeNeighbor(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865494)

<a id="sym-1865478"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::GuaranteeNeighbors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 32 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::GuaranteeNeighbors(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865495)

<a id="sym-1865479"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 34 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit(HbrMesh<T> * mesh,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865496)

<a id="sym-1865480"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 35 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865497)

<a id="sym-1865481"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 36 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865498)

<a id="sym-1865482"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 38 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide(HbrMesh<T> * mesh,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865499)

<a id="sym-1865483"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 39 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865500)

<a id="sym-1865484"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 40 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865501)

<a id="sym-1865485"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::VertexIsExtraordinary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 42 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::VertexIsExtraordinary(HbrMesh<T> const *,HbrVertex<T> * vertex)
```

AST · строки 42–42

```
42 Возвращает vertex->GetValence() != 4
```

<a id="sym-1865486"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::FaceIsExtraordinary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 43 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::FaceIsExtraordinary(HbrMesh<T> const *,HbrFace<T> * face)
```

AST · строки 43–43

```
43 Возвращает face->GetNumVertices() != 4
```

<a id="sym-1865487"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::GetFaceChildrenCount

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 45 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::GetFaceChildrenCount(int nvertices) const
```

AST · строки 45–45

```
45 Возвращает nvertices
```

<a id="sym-1865488"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::transferFVarToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 50 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::transferFVarToChild(HbrMesh<T> * mesh,HbrFace<T> * face,HbrFace<T> * child,int index)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865490)

Комментарий исходника

```
Transfers facevarying data from a parent face to a child face
```

<a id="sym-1865489"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::transferEditsToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 53 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::transferEditsToChild(HbrFace<T> * face,HbrFace<T> * child,int index)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865491)

Комментарий исходника

```
Transfers vertex and edge edits from a parent face to a child face
```

<a id="sym-1865490"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::transferFVarToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 58 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::transferFVarToChild(HbrMesh<T> * mesh,HbrFace<T> * face,HbrFace<T> * child,int index)
```

AST · строки 58–373

```
60 Объявляет — typename HbrMesh<T>::InterpolateBoundaryMethod fvarinterp = mesh->GetFVarInterpolateBoundaryMethod();
61 Объявляет — const int fvarcount = mesh->GetFVarCount();
62 Объявляет — int fvarindex = 0;
63 Объявляет — const int nv = face->GetNumVertices();
64 Объявляет — bool extraordinary = (nv != 4);
65 Объявляет — HbrVertex<T> *v = face->GetVertex(index), *childVertex;
66 Объявляет — HbrHalfedge<T>* edge;
70 Объявляет — float weight = 1.0f / nv;
80 Объявляет — HbrFVarData<T>& fv2 = child->GetFVarData(extraordinary ? 2 : (index+2)%4);
81 Если (!fv2.IsInitialized())
82   Объявляет — const int totalfvarwidth = mesh->GetTotalFVarWidth();
83   Вызывает fv2.ClearAll(totalfvarwidth)
84   Цикл — for (int j = 0; j < nv; ++j)
85     Вызывает fv2.AddWithWeightAll(face->GetFVarData(j), totalfvarwidth, weight)
88 Вызывает assert(fv2.IsInitialized())
90 Вызывает v->GuaranteeNeighbors()
97 Объявляет — bool fv0IsSmooth, fv1IsSmooth, fv3IsSmooth;
99 Записывает в childVertex значение child->GetVertex(extraordinary ? 0 : (index+0)%4)
100 Записывает в fv0IsSmooth значение v->IsFVarAllSmooth()
101 Если (!fv0IsSmooth)
102   Вызывает childVertex->NewFVarData(child)
104 Объявляет — HbrFVarData<T>& fv0 = childVertex->GetFVarData(child);
106 Записывает в edge значение face->GetEdge(index)
107 Вызывает GuaranteeNeighbor(mesh, edge)
108 Вызывает assert(edge->GetOrgVertex() == v)
109 Записывает в childVertex значение child->GetVertex(extraordinary ? 1 : (index+1)%4)
110 Записывает в fv1IsSmooth значение !edge->IsFVarInfiniteSharpAnywhere()
111 Если (!fv1IsSmooth)
112   Вызывает childVertex->NewFVarData(child)
114 Объявляет — HbrFVarData<T>& fv1 = childVertex->GetFVarData(child);
116 Записывает в edge значение edge->GetPrev()
117 Вызывает GuaranteeNeighbor(mesh, edge)
118 Вызывает assert(edge == face->GetEdge((index + nv - 1) % nv))
119 Вызывает assert(edge->GetDestVertex() == v)
120 Записывает в childVertex значение child->GetVertex(extraordinary ? 3 : (index+3)%4)
121 Записывает в fv3IsSmooth значение !edge->IsFVarInfiniteSharpAnywhere()
122 Если (!fv3IsSmooth)
123   Вызывает childVertex->NewFVarData(child)
125 Объявляет — HbrFVarData<T>& fv3 = childVertex->GetFVarData(child);
126 Записывает в fvarindex значение 0
127 Цикл — for (int fvaritem = 0; fvaritem < fvarcount; ++fvaritem)
141   Объявляет — bool infcorner = false;
142   Объявляет — const int fvarwidth = mesh->GetFVarWidths()[fvaritem];
143   Объявляет — const unsigned char fvarmask = v->GetFVarMask(fvaritem);
144   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryEdgeAndCorner)
145     Если (fvarmask >= HbrVertex<T>::k_Corner)
146       Записывает в infcorner значение true
147     Иначе
147       Если (mesh->GetFVarPropagateCorners())
148         Если (v->IsFVarCorner(fvaritem))
149           Записывает в infcorner значение true
151       Иначе
152         Если (face->GetEdge(index)->GetFVarSharpness(fvaritem, true) && face->GetEdge(index)->GetPrev()->GetFVarSharpness(fvaritem, true))
153           Записывает в infcorner значение true
164   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryNone || (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryAlwaysSharp && fvarmask >= 1) || v->GetSharpness() > HbrVertex<T>::k_Smooth || infcorner)
169     Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 1.0f)
174   Иначе
174     Если (fvarmask == 1)
175       Вызывает assert(!v->OnBoundary())
178       Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.75f)
183       Объявляет — HbrHalfedge<T>* start = v->GetIncidentEdge(), *nextedge;
184       Записывает в edge значение start
185       Цикл с условием — while (edge)
186         Если (edge->GetFVarSharpness(fvaritem))
187           Выходит из ближайшего цикла или switch — break;
189         Записывает в nextedge значение v->GetNextEdge(edge)
190         Если (nextedge == start)
191           Вызывает assert(0)
192           Выходит из ближайшего цикла или switch — break;
193         Иначе
193           Если (!nextedge)
197             Вызывает assert(0)
198             Записывает в edge значение edge->GetPrev()
199             Выходит из ближайшего цикла или switch — break;
200           Иначе
201             Записывает в edge значение nextedge
204       Объявляет — HbrVertex<T>* w = edge->GetDestVertex();
205       Объявляет — HbrFace<T>* bestface = edge->GetLeftFace();
206       Объявляет — int j;
207       Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
208         Если (bestface->GetVertex(j) == w)
208           Выходит из ближайшего цикла или switch — break;
210       Вызывает assert(j != bestface->GetNumVertices())
211       Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
212       Записывает в bestface значение edge->GetRightFace()
213       Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
214         Если (bestface->GetVertex(j) == w)
214           Выходит из ближайшего цикла или switch — break;
216       Вызывает assert(j != bestface->GetNumVertices())
217       Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
220     Иначе
220       Если (fvarmask != 0)
223         Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.75f)
231         Объявляет — HbrFace<T>* bestface = face;
232         Объявляет — HbrHalfedge<T>* bestedge = face->GetEdge(index)->GetPrev();
233         Объявляет — HbrHalfedge<T>* starte = bestedge->GetOpposite();
234         Объявляет — HbrVertex<T>* w = 0;
235         Если (!starte)
236           Записывает в w значение face->GetEdge(index)->GetPrev()->GetOrgVertex()
237         Иначе
238           Объявляет — HbrHalfedge<T>* e = starte, *next;
239           Вызывает assert(starte->GetOrgVertex() == v)
240           Тело цикла — do
241             Если (e->GetFVarSharpness(fvaritem) || !e->GetLeftFace())
242               Записывает в bestface значение e->GetRightFace()
243               Записывает в bestedge значение e
244               Выходит из ближайшего цикла или switch — break;
246             Записывает в next значение v->GetNextEdge(e)
247             Если (!next)
248               Записывает в bestface значение e->GetLeftFace()
249               Записывает в w значение e->GetPrev()->GetOrgVertex()
250               Выходит из ближайшего цикла или switch — break;
252             Записывает в e значение next
240           Условие продолжения — (e && e != starte)
255         Если (!w)
255           Записывает в w значение bestedge->GetDestVertex()
256         Объявляет — int j;
257         Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
258           Если (bestface->GetVertex(j) == w)
258             Выходит из ближайшего цикла или switch — break;
260         Вызывает assert(j != bestface->GetNumVertices())
261         Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
264         Записывает в bestface значение face
265         Записывает в bestedge значение face->GetEdge(index)
266         Записывает в starte значение bestedge
267         Записывает в w значение 0
268         Если (HbrHalfedge<T>* e = starte)
269           Вызывает assert(starte->GetOrgVertex() == v)
270           Тело цикла — do
271             Если (e->GetFVarSharpness(fvaritem) || !e->GetRightFace())
272               Записывает в bestface значение e->GetLeftFace()
273               Записывает в bestedge значение e
274               Выходит из ближайшего цикла или switch — break;
276             Вызывает assert(e->GetOpposite())
277             Записывает в e значение v->GetPreviousEdge(e)
270           Условие продолжения — (e && e != starte)
280         Если (!w)
280           Записывает в w значение bestedge->GetDestVertex()
281         Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
282           Если (bestface->GetVertex(j) == w)
282             Выходит из ближайшего цикла или switch — break;
284         Вызывает assert(j != bestface->GetNumVertices())
285         Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
291       Иначе
291         Если (!fv0IsSmooth || !fv0.IsInitialized())
292           Объявляет — int valence = v->GetValence();
293           Объявляет — float invvalencesquared = 1.0f / (valence * valence);
296           Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, invvalencesquared * valence * (valence - 2))
300           Объявляет — HbrHalfedge<T>* start = v->GetIncidentEdge(), *edge;
301           Записывает в edge значение start
302           Цикл с условием — while (edge)
303             Объявляет — HbrFace<T>* g = edge->GetLeftFace();
304             Записывает в weight значение invvalencesquared / g->GetNumVertices()
310             Цикл — for (int j = 0; j < g->GetNumVertices(); ++j)
311               Вызывает fv0.AddWithWeight(g->GetFVarData(j), fvarindex, fvarwidth, weight)
312               Если (g->GetEdge(j)->GetOrgVertex() == v)
313                 Вызывает fv0.AddWithWeight(g->GetFVarData((j + 1) % g->GetNumVertices()), fvarindex, fvarwidth, invvalencesquared)
316             Записывает в edge значение v->GetNextEdge(edge)
317             Если (edge == start)
317               Выходит из ближайшего цикла или switch — break;
322   Записывает в edge значение face->GetEdge(index)
324   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryNone || edge->GetFVarSharpness(fvaritem) || edge->IsBoundary())
328     Вызывает fv1.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.5f)
329     Вызывает fv1.AddWithWeight(face->GetFVarData((index + 1) % nv), fvarindex, fvarwidth, 0.5f)
330   Иначе
330     Если (!fv1IsSmooth || !fv1.IsInitialized())
332       Вызывает fv1.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.25f)
333       Вызывает fv1.AddWithWeight(face->GetFVarData((index + 1) % nv), fvarindex, fvarwidth, 0.25f)
335       Вызывает fv1.AddWithWeight(fv2, fvarindex, fvarwidth, 0.25f)
337       Объявляет — HbrFace<T>* oppFace = edge->GetRightFace();
338       Записывает в weight значение 0.25f / oppFace->GetNumVertices()
339       Цикл — for (int j = 0; j < oppFace->GetNumVertices(); ++j)
340         Вызывает fv1.AddWithWeight(oppFace->GetFVarData(j), fvarindex, fvarwidth, weight)
346   Записывает в edge значение edge->GetPrev()
348   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryNone || edge->GetFVarSharpness(fvaritem) || edge->IsBoundary())
352     Вызывает fv3.SetWithWeight(face->GetFVarData((index + nv - 1) % nv), fvarindex, fvarwidth, 0.5f)
353     Вызывает fv3.AddWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.5f)
354   Иначе
354     Если (!fv3IsSmooth || !fv3.IsInitialized())
356       Вызывает fv3.SetWithWeight(face->GetFVarData((index + nv - 1) % nv), fvarindex, fvarwidth, 0.25f)
357       Вызывает fv3.AddWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.25f)
359       Вызывает fv3.AddWithWeight(fv2, fvarindex, fvarwidth, 0.25f)
361       Объявляет — HbrFace<T>* oppFace = edge->GetRightFace();
362       Записывает в weight значение 0.25f / oppFace->GetNumVertices()
363       Цикл — for (int j = 0; j < oppFace->GetNumVertices(); ++j)
364         Вызывает fv3.AddWithWeight(oppFace->GetFVarData(j), fvarindex, fvarwidth, weight)
368   Обновляет fvarindex операцией += с fvarwidth
370 Вызывает fv0.SetInitialized()
371 Вызывает fv1.SetInitialized()
372 Вызывает fv3.SetInitialized()
```

<a id="sym-1865491"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::transferEditsToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 377 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::transferEditsToChild(HbrFace<T> * face,HbrFace<T> * child,int index)
```

AST · строки 377–394

```
380 Вызывает child->SetHole(face->IsHole())
383 Если (HbrHierarchicalEdit<T>** edits = face->GetHierarchicalEdits())
384   Цикл с условием — while (HbrHierarchicalEdit<T>* edit = *edits)
385     Если (!edit->IsRelevantToFace(face))
385       Выходит из ближайшего цикла или switch — break;
386     Если (edit->GetNSubfaces() > face->GetDepth() && (edit->GetSubface(face->GetDepth()) == index))
388       Вызывает child->SetHierarchicalEdits(edits)
389       Выходит из ближайшего цикла или switch — break;
391     Операция — edits++
```

<a id="sym-1865492"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 399 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Refine(HbrMesh<T> * mesh,HbrFace<T> * face)
```

AST · строки 399–467

```
402 Объявляет — HbrFace<T>* child;
403 Объявляет — HbrVertex<T>* vertices[4];
404 Объявляет — HbrHalfedge<T>* edge = face->GetFirstEdge();
405 Объявляет — HbrHalfedge<T>* prevedge = edge->GetPrev();
406 Объявляет — HbrHalfedge<T>* childedge;
407 Объявляет — int nv = face->GetNumVertices();
408 Объявляет — float sharpness;
409 Объявляет — bool extraordinary = (nv != 4);
414 Цикл — for (int i = 0; i < nv; ++i)
415   Если (!face->GetChild(i))
416     Ветка препроцессора — #ifdef HBR_DEBUG
417       Операция — std::cerr << "Kid " << i << "\n"
419     Объявляет — HbrVertex<T>* vertex = edge->GetOrgVertex();
420     Если (extraordinary)
421       Записывает в vertices[0] значение vertex->Subdivide()
422       Записывает в vertices[1] значение edge->Subdivide()
423       Записывает в vertices[2] значение face->Subdivide()
424       Записывает в vertices[3] значение prevedge->Subdivide()
425     Иначе
426       Записывает в vertices[i] значение vertex->Subdivide()
427       Записывает в vertices[(i+1)%4] значение edge->Subdivide()
428       Записывает в vertices[(i+2)%4] значение face->Subdivide()
429       Записывает в vertices[(i+3)%4] значение prevedge->Subdivide()
431     Записывает в child значение mesh->NewFace(4, vertices, face, i)
432     Ветка препроцессора — #ifdef HBR_DEBUG
433       Операция — std::cerr << "Creating face " << *child << " during refine\n"
437     Записывает в childedge значение vertex->Subdivide()->GetEdge(edge->Subdivide())
438     Вызывает assert(childedge)
439     Если ((sharpness = edge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
440       Вызывает HbrSubdivision<T>::SubdivideCreaseWeight(edge, edge->GetOrgVertex(), childedge)
442     Вызывает childedge->CopyFVarInfiniteSharpness(edge)
444     Записывает в childedge значение prevedge->Subdivide()->GetEdge(vertex->Subdivide())
445     Вызывает assert(childedge)
446     Если ((sharpness = prevedge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
447       Вызывает HbrSubdivision<T>::SubdivideCreaseWeight(prevedge, prevedge->GetDestVertex(), childedge)
449     Вызывает childedge->CopyFVarInfiniteSharpness(prevedge)
451     Если (mesh->GetTotalFVarWidth())
452       Вызывает transferFVarToChild(mesh, face, child, i)
458     Если (face->GetNumVertices() != 4 && face->GetPtexIndex() != -1)
459       Вызывает child->SetPtexIndex(face->GetPtexIndex() + i)
462     Вызывает transferEditsToChild(face, child, i)
464   Записывает в prevedge значение edge
465   Записывает в edge значение edge->GetNext()
```

<a id="sym-1865493"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::RefineFaceAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 471 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::RefineFaceAtVertex(HbrMesh<T> * mesh,HbrFace<T> * face,HbrVertex<T> * vertex)
```

AST · строки 471–551

```
473 Ветка препроцессора — #ifdef HBR_DEBUG
474   Операция — std::cerr << "    forcing refine on " << *face << " at " << *vertex << '\n'
478 Объявляет — HbrHalfedge<T>* edge = face->GetFirstEdge();
479 Объявляет — HbrHalfedge<T>* prevedge = edge->GetPrev();
480 Объявляет — HbrHalfedge<T>* childedge;
481 Объявляет — int nv = face->GetNumVertices();
482 Объявляет — float sharpness;
483 Объявляет — bool extraordinary = (nv != 4);
488 Цикл — for (int i = 0; i < nv; ++i)
489   Если (edge->GetOrgVertex() == vertex)
490     Если (!face->GetChild(i))
491       Объявляет — HbrFace<T>* child;
492       Объявляет — HbrVertex<T>* vertices[4];
493       Если (extraordinary)
494         Записывает в vertices[0] значение vertex->Subdivide()
495         Записывает в vertices[1] значение edge->Subdivide()
496         Записывает в vertices[2] значение face->Subdivide()
497         Записывает в vertices[3] значение prevedge->Subdivide()
498       Иначе
499         Записывает в vertices[i] значение vertex->Subdivide()
500         Записывает в vertices[(i+1)%4] значение edge->Subdivide()
501         Записывает в vertices[(i+2)%4] значение face->Subdivide()
502         Записывает в vertices[(i+3)%4] значение prevedge->Subdivide()
504       Ветка препроцессора — #ifdef HBR_DEBUG
505         Операция — std::cerr << "Kid " << i << "\n"
506         Операция — std::cerr << "  subdivision created " << *vertices[0] << '\n'
507         Операция — std::cerr << "  subdivision created " << *vertices[1] << '\n'
508         Операция — std::cerr << "  subdivision created " << *vertices[2] << '\n'
509         Операция — std::cerr << "  subdivision created " << *vertices[3] << '\n'
511       Записывает в child значение mesh->NewFace(4, vertices, face, i)
512       Ветка препроцессора — #ifdef HBR_DEBUG
513         Операция — std::cerr << "Creating face " << *child << " during refine\n"
516       Записывает в childedge значение vertex->Subdivide()->GetEdge(edge->Subdivide())
517       Вызывает assert(childedge)
518       Если ((sharpness = edge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
519         Вызывает HbrSubdivision<T>::SubdivideCreaseWeight(edge, edge->GetOrgVertex(), childedge)
521       Вызывает childedge->CopyFVarInfiniteSharpness(edge)
523       Записывает в childedge значение prevedge->Subdivide()->GetEdge(vertex->Subdivide())
524       Вызывает assert(childedge)
525       Если ((sharpness = prevedge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
526         Вызывает HbrSubdivision<T>::SubdivideCreaseWeight(prevedge, prevedge->GetDestVertex(), childedge)
528       Вызывает childedge->CopyFVarInfiniteSharpness(prevedge)
530       Если (mesh->GetTotalFVarWidth())
531         Вызывает transferFVarToChild(mesh, face, child, i)
537       Если (face->GetNumVertices() != 4 && face->GetPtexIndex() != -1)
538         Вызывает child->SetPtexIndex(face->GetPtexIndex() + i)
541       Вызывает transferEditsToChild(face, child, i)
542       Возвращает child
543     Иначе
544       Возвращает face->GetChild(i)
547   Записывает в prevedge значение edge
548   Записывает в edge значение edge->GetNext()
550 Возвращает 0
```

<a id="sym-1865494"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::GuaranteeNeighbor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 555 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::GuaranteeNeighbor(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

AST · строки 555–647

```
556 Если (edge->GetOpposite())
557   Завершает вызов без значения
565 Объявляет — bool destParentWasEdge = true;
566 Объявляет — HbrFace<T>* parentFace = edge->GetOrgVertex()->GetParentFace();
567 Объявляет — HbrHalfedge<T>* parentEdge = edge->GetDestVertex()->GetParentEdge();
568 Если (!parentFace)
569   Записывает в destParentWasEdge значение false
570   Записывает в parentFace значение edge->GetDestVertex()->GetParentFace()
571   Записывает в parentEdge значение edge->GetOrgVertex()->GetParentEdge()
574 Если (parentFace)
578   Если (parentEdge->GetFace() != parentFace)
579     Записывает в parentEdge значение parentEdge->GetOpposite()
583   Вызывает assert(parentEdge && parentEdge->GetFace() == parentFace)
584   Ветка препроцессора — #ifdef HBR_DEBUG
585     Операция — std::cerr << "\nparent edge is " << *parentEdge << "\n"
591   Если (destParentWasEdge)
592     Вызывает RefineFaceAtVertex(mesh, parentFace, parentEdge->GetOrgVertex())
593   Иначе
594     Вызывает RefineFaceAtVertex(mesh, parentFace, parentEdge->GetDestVertex())
599   Вызывает assert(edge->GetOpposite())
600 Иначе
601   Объявляет — HbrVertex<T>* parentVertex = edge->GetOrgVertex()->GetParentVertex();
602   Записывает в parentEdge значение edge->GetDestVertex()->GetParentEdge()
603   Если (!parentVertex)
604     Записывает в parentVertex значение edge->GetDestVertex()->GetParentVertex()
605     Записывает в parentEdge значение edge->GetOrgVertex()->GetParentEdge()
608   Если (parentVertex)
610     Вызывает assert(parentEdge)
612     Ветка препроцессора — #ifdef HBR_DEBUG
613       Операция — std::cerr << "\nparent edge is " << *parentEdge << "\n"
618     Записывает в parentFace значение edge->GetFace()->GetParent()
619     Ветка препроцессора — #ifdef HBR_DEBUG
620       Операция — std::cerr << "\nparent face is " << *parentFace << "\n"
624     Если (parentFace)
630       Если (parentEdge->GetFace() != parentFace)
631         Записывает в parentEdge значение parentEdge->GetOpposite()
632       Вызывает assert(parentEdge->GetFace() == parentFace)
635       Вызывает GuaranteeNeighbor(mesh, parentEdge)
638       Если (parentEdge->GetRightFace())
639         Вызывает RefineFaceAtVertex(mesh, parentEdge->GetRightFace(), parentVertex)
642         Вызывает assert(edge->GetOpposite())
```

<a id="sym-1865495"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::GuaranteeNeighbors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 651 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::GuaranteeNeighbors(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

AST · строки 651–725

```
653 Ветка препроцессора — #ifdef HBR_DEBUG
654   Операция — std::cerr << "\n\nneighbor guarantee at " << *vertex << " invoked\n"
660 Объявляет — HbrFace<T>* parentFace = vertex->GetParentFace();
661 Если (parentFace)
663   Ветка препроцессора — #ifdef HBR_DEBUG
664     Операция — std::cerr << "  forcing full refine on parent face\n"
666   Вызывает Refine(mesh, parentFace)
667   Завершает вызов без значения
674 Объявляет — HbrHalfedge<T>* parentEdge = vertex->GetParentEdge();
675 Если (parentEdge)
677   Ветка препроцессора — #ifdef HBR_DEBUG
678     Операция — std::cerr << "  forcing full refine on adjacent faces of parent edge\n"
680   Объявляет — HbrVertex<T>* dest = parentEdge->GetDestVertex();
681   Объявляет — HbrVertex<T>* org = parentEdge->GetOrgVertex();
682   Вызывает GuaranteeNeighbor(mesh, parentEdge)
683   Записывает в parentFace значение parentEdge->GetLeftFace()
684   Вызывает RefineFaceAtVertex(mesh, parentFace, dest)
685   Вызывает RefineFaceAtVertex(mesh, parentFace, org)
687   Ветка препроцессора — #ifdef HBR_DEBUG
688     Операция — std::cerr << "    on the right face?\n"
690   Записывает в parentFace значение parentEdge->GetRightFace()
693   Если (parentFace)
694     Вызывает RefineFaceAtVertex(mesh, parentFace, dest)
695     Вызывает RefineFaceAtVertex(mesh, parentFace, org)
697   Ветка препроцессора — #ifdef HBR_DEBUG
698     Операция — std::cerr << "  end force\n"
700   Завершает вызов без значения
706 Объявляет — HbrVertex<T>* parentVertex = vertex->GetParentVertex();
707 Если (parentVertex)
709   Ветка препроцессора — #ifdef HBR_DEBUG
710     Операция — std::cerr << "  recursive parent vertex guarantee call\n"
712   Вызывает parentVertex->GuaranteeNeighbors()
716   Объявляет — HbrHalfedge<T>* start = parentVertex->GetIncidentEdge(), *edge;
717   Записывает в edge значение start
718   Цикл с условием — while (edge)
719     Объявляет — HbrFace<T>* f = edge->GetLeftFace();
720     Вызывает RefineFaceAtVertex(mesh, f, parentVertex)
721     Записывает в edge значение parentVertex->GetNextEdge(edge)
722     Если (edge == start)
722       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1865496"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 729 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit(HbrMesh<T> * mesh,HbrFace<T> * face)
```

AST · строки 729–739

```
731 Если (face->IsHole())
731   Возвращает false
733 Цикл — for (int i = 0; i < face->GetNumVertices(); ++i)
734   Если (!HasLimit(mesh, face->GetEdge(i)))
735     Возвращает false
738 Возвращает true
```

<a id="sym-1865497"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 743 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit(HbrMesh<T> *,HbrHalfedge<T> *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 743–745

```
744 Возвращает true
```

<a id="sym-1865498"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 749 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::HasLimit(HbrMesh<T> *,HbrVertex<T> * vertex)
```

AST · строки 749–761

```
750 Вызывает vertex->GuaranteeNeighbors()
751 Выбор ветви — switch (vertex->GetMask(false))
752   Ветка HbrVertex<T>::k_Smooth
753   Ветка HbrVertex<T>::k_Dart
754     Возвращает !vertex->OnBoundary()
755     Выходит из ближайшего цикла или switch — break;
756   Ветка HbrVertex<T>::k_Crease
757   Ветка HbrVertex<T>::k_Corner
758   Ветка default
759     Возвращает true
```

<a id="sym-1865499"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 765 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide(HbrMesh<T> * mesh,HbrFace<T> * face)
```

AST · строки 765–797

```
768 Объявляет — HbrVertex<T>* v = mesh->NewVertex();
769 Объявляет — T& data = v->GetData();
770 Объявляет — int nv = face->GetNumVertices();
771 Объявляет — float weight = 1.0f / nv;
773 Объявляет — HbrHalfedge<T>* edge = face->GetFirstEdge();
774 Цикл — for (int i = 0; i < face->GetNumVertices(); ++i)
775   Объявляет — HbrVertex<T>* w = edge->GetOrgVertex();
778   Если (mesh->HasVertexEdits())
779     Вызывает w->GuaranteeNeighbors()
781   Вызывает data.AddWithWeight(w->GetData(), weight)
782   Вызывает data.AddVaryingWithWeight(w->GetData(), weight)
783   Записывает в edge значение edge->GetNext()
785 Ветка препроцессора — #ifdef HBR_DEBUG
786   Операция — std::cerr << "Subdividing at " << *face << "\n"
791 Если (nv != 4)
791   Вызывает v->SetExtraordinary()
793 Ветка препроцессора — #ifdef HBR_DEBUG
794   Операция — std::cerr << "  created " << *v << "\n"
796 Возвращает v
```

<a id="sym-1865500"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 801 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

AST · строки 801–837

```
803 Ветка препроцессора — #ifdef HBR_DEBUG
804   Объявляет — float esharp = edge->GetSharpness();
805   Операция — std::cerr << "Subdividing at " << *edge << " (sharpness = " << esharp << ")"
808 Объявляет — HbrVertex<T>* v = mesh->NewVertex();
809 Объявляет — T& data = v->GetData();
814 Если (mesh->HasCreaseEdits())
815   Вызывает edge->GuaranteeNeighbor()
820 Если (mesh->HasVertexEdits())
821   Вызывает edge->GetOrgVertex()->GuaranteeNeighbors()
822   Вызывает edge->GetDestVertex()->GuaranteeNeighbors()
826 Вызывает data.AddWithWeight(edge->GetOrgVertex()->GetData(), 0.5f)
827 Вызывает data.AddWithWeight(edge->GetDestVertex()->GetData(), 0.5f)
830 Вызывает data.AddVaryingWithWeight(edge->GetOrgVertex()->GetData(), 0.5f)
831 Вызывает data.AddVaryingWithWeight(edge->GetDestVertex()->GetData(), 0.5f)
833 Ветка препроцессора — #ifdef HBR_DEBUG
834   Операция — std::cerr << "  created " << *v << "\n"
836 Возвращает v
```

<a id="sym-1865501"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/bilinear.h, строка 841 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrBilinearSubdivision::Subdivide(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

AST · строки 841–885

```
843 Объявляет — HbrVertex<T>* v;
849 Если (mesh->HasVertexEdits())
850   Вызывает vertex->GuaranteeNeighbors()
852   Записывает в v значение mesh->NewVertex()
853   Объявляет — T& data = v->GetData();
856   Вызывает data.AddWithWeight(vertex->GetData(), 1.0f)
859   Вызывает data.AddVaryingWithWeight(vertex->GetData(), 1.0f)
861 Иначе
863   Записывает в v значение mesh->NewVertex(vertex->GetData())
866 Ветка препроцессора — #ifdef HBR_DEBUG
867   Операция — std::cerr << "Subdividing at " << *vertex << "\n"
868   Операция — std::cerr << "  created " << *v << "\n"
871 Если (vertex->IsExtraordinary())
871   Вызывает v->SetExtraordinary()
872 Объявляет — float sharp = vertex->GetSharpness();
873 Если (sharp >= HbrVertex<T>::k_InfinitelySharp)
874   Вызывает v->SetSharpness(HbrVertex<T>::k_InfinitelySharp)
875 Иначе
875   Если (sharp > HbrVertex<T>::k_Smooth)
876     Обновляет sharp операцией -= с 1.0f
877     Если (sharp < (float) HbrVertex<T>::k_Smooth)
878       Записывает в sharp значение (float) HbrVertex<T>::k_Smooth
880     Вызывает v->SetSharpness(sharp)
881   Иначе
882     Вызывает v->SetSharpness(HbrVertex<T>::k_Smooth)
884 Возвращает v
```

<a id="sym-1865502"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HbrCatmarkSubdivision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 22 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HbrCatmarkSubdivision()
```

AST · строки 22–23

```
23 Инициализирует — : HbrSubdivision<T>(), triangleSubdivision(k_Normal)
23 Пустое тело функции.
```

<a id="sym-1865503"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HbrCatmarkSubdivision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 25 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HbrCatmarkSubdivision(const HbrCatmarkSubdivision<T> & old)
```

AST · строки 25–26

```
26 Инициализирует — : HbrSubdivision<T>(), triangleSubdivision(old.triangleSubdivision)
26 Пустое тело функции.
```

<a id="sym-1865504"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Clone

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 28 · function

```
HbrSubdivision<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Clone() const
```

AST · строки 28–30

```
29 Возвращает new HbrCatmarkSubdivision<T>(*this)
```

<a id="sym-1865505"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 32 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Refine(HbrMesh<T> * mesh,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865524)

<a id="sym-1865506"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::RefineFaceAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 33 · prototype

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::RefineFaceAtVertex(HbrMesh<T> * mesh,HbrFace<T> * face,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865525)

<a id="sym-1865507"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GuaranteeNeighbor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 34 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GuaranteeNeighbor(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865526)

<a id="sym-1865508"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GuaranteeNeighbors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 35 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GuaranteeNeighbors(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865527)

<a id="sym-1865509"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 37 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit(HbrMesh<T> * mesh,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865528)

<a id="sym-1865510"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 38 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865529)

<a id="sym-1865511"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 39 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865530)

<a id="sym-1865512"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 41 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide(HbrMesh<T> * mesh,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865531)

<a id="sym-1865513"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 42 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865532)

<a id="sym-1865514"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 43 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865533)

<a id="sym-1865515"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::VertexIsExtraordinary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 45 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::VertexIsExtraordinary(HbrMesh<T> const *,HbrVertex<T> * vertex)
```

AST · строки 45–45

```
45 Возвращает vertex->GetValence() != 4
```

<a id="sym-1865516"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::FaceIsExtraordinary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 46 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::FaceIsExtraordinary(HbrMesh<T> const *,HbrFace<T> * face)
```

AST · строки 46–46

```
46 Возвращает face->GetNumVertices() != 4
```

<a id="sym-1865517"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GetTriangleSubdivisionMethod

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 62 · function

```
TriangleSubdivision OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GetTriangleSubdivisionMethod() const
```

AST · строки 62–62

```
62 Возвращает triangleSubdivision
```

<a id="sym-1865518"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::SetTriangleSubdivisionMethod

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 63 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::SetTriangleSubdivisionMethod(TriangleSubdivision method)
```

Выполняет присваивание triangleSubdivision из method. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в triangleSubdivision значение method
```

<a id="sym-1865519"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GetFaceChildrenCount

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 65 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GetFaceChildrenCount(int nvertices) const
```

AST · строки 65–65

```
65 Возвращает nvertices
```

<a id="sym-1865520"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::transferFVarToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 70 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::transferFVarToChild(HbrMesh<T> * mesh,HbrFace<T> * face,HbrFace<T> * child,int index)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865522)

Комментарий исходника

```
Transfers facevarying data from a parent face to a child face
```

<a id="sym-1865521"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::transferEditsToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 73 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::transferEditsToChild(HbrFace<T> * face,HbrFace<T> * child,int index)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865523)

Комментарий исходника

```
Transfers vertex and edge edits from a parent face to a child face
```

<a id="sym-1865522"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::transferFVarToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 80 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::transferFVarToChild(HbrMesh<T> * mesh,HbrFace<T> * face,HbrFace<T> * child,int index)
```

AST · строки 80–395

```
82 Объявляет — typename HbrMesh<T>::InterpolateBoundaryMethod fvarinterp = mesh->GetFVarInterpolateBoundaryMethod();
83 Объявляет — const int fvarcount = mesh->GetFVarCount();
84 Объявляет — int fvarindex = 0;
85 Объявляет — const int nv = face->GetNumVertices();
86 Объявляет — bool extraordinary = (nv != 4);
87 Объявляет — HbrVertex<T> *v = face->GetVertex(index), *childVertex;
88 Объявляет — HbrHalfedge<T>* edge;
92 Объявляет — float weight = 1.0f / nv;
101 Объявляет — HbrFVarData<T>& fv2 = child->GetFVarData(extraordinary ? 2 : (index+2)%4);
102 Если (!fv2.IsInitialized())
103   Объявляет — const int totalfvarwidth = mesh->GetTotalFVarWidth();
104   Вызывает fv2.ClearAll(totalfvarwidth)
105   Цикл — for (int j = 0; j < nv; ++j)
106     Вызывает fv2.AddWithWeightAll(face->GetFVarData(j), totalfvarwidth, weight)
109 Вызывает assert(fv2.IsInitialized())
111 Вызывает v->GuaranteeNeighbors()
118 Объявляет — bool fv0IsSmooth, fv1IsSmooth, fv3IsSmooth;
120 Записывает в childVertex значение child->GetVertex(extraordinary ? 0 : (index+0)%4)
121 Записывает в fv0IsSmooth значение v->IsFVarAllSmooth()
122 Если (!fv0IsSmooth)
123   Вызывает childVertex->NewFVarData(child)
125 Объявляет — HbrFVarData<T>& fv0 = childVertex->GetFVarData(child);
127 Записывает в edge значение face->GetEdge(index)
128 Вызывает GuaranteeNeighbor(mesh, edge)
129 Вызывает assert(edge->GetOrgVertex() == v)
130 Записывает в childVertex значение child->GetVertex(extraordinary ? 1 : (index+1)%4)
131 Записывает в fv1IsSmooth значение !edge->IsFVarInfiniteSharpAnywhere()
132 Если (!fv1IsSmooth)
133   Вызывает childVertex->NewFVarData(child)
135 Объявляет — HbrFVarData<T>& fv1 = childVertex->GetFVarData(child);
137 Записывает в edge значение edge->GetPrev()
138 Вызывает GuaranteeNeighbor(mesh, edge)
139 Вызывает assert(edge == face->GetEdge((index + nv - 1) % nv))
140 Вызывает assert(edge->GetDestVertex() == v)
141 Записывает в childVertex значение child->GetVertex(extraordinary ? 3 : (index+3)%4)
142 Записывает в fv3IsSmooth значение !edge->IsFVarInfiniteSharpAnywhere()
143 Если (!fv3IsSmooth)
144   Вызывает childVertex->NewFVarData(child)
146 Объявляет — HbrFVarData<T>& fv3 = childVertex->GetFVarData(child);
147 Записывает в fvarindex значение 0
148 Цикл — for (int fvaritem = 0; fvaritem < fvarcount; ++fvaritem)
162   Объявляет — bool infcorner = false;
163   Объявляет — const int fvarwidth = mesh->GetFVarWidths()[fvaritem];
164   Объявляет — const unsigned char fvarmask = v->GetFVarMask(fvaritem);
165   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryEdgeAndCorner)
166     Если (fvarmask >= HbrVertex<T>::k_Corner)
167       Записывает в infcorner значение true
168     Иначе
168       Если (mesh->GetFVarPropagateCorners())
169         Если (v->IsFVarCorner(fvaritem))
170           Записывает в infcorner значение true
172       Иначе
173         Если (face->GetEdge(index)->GetFVarSharpness(fvaritem, true) && face->GetEdge(index)->GetPrev()->GetFVarSharpness(fvaritem, true))
174           Записывает в infcorner значение true
185   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryNone || (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryAlwaysSharp && fvarmask >= 1) || v->GetSharpness() > HbrVertex<T>::k_Smooth || infcorner)
190     Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 1.0f)
195   Иначе
195     Если (fvarmask == 1)
196       Вызывает assert(!v->OnBoundary())
199       Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.75f)
204       Объявляет — HbrHalfedge<T>* start = v->GetIncidentEdge(), *nextedge;
205       Записывает в edge значение start
206       Цикл с условием — while (edge)
207         Если (edge->GetFVarSharpness(fvaritem))
208           Выходит из ближайшего цикла или switch — break;
210         Записывает в nextedge значение v->GetNextEdge(edge)
211         Если (nextedge == start)
212           Вызывает assert(0)
213           Выходит из ближайшего цикла или switch — break;
214         Иначе
214           Если (!nextedge)
218             Вызывает assert(0)
219             Записывает в edge значение edge->GetPrev()
220             Выходит из ближайшего цикла или switch — break;
221           Иначе
222             Записывает в edge значение nextedge
225       Объявляет — HbrVertex<T>* w = edge->GetDestVertex();
226       Объявляет — HbrFace<T>* bestface = edge->GetLeftFace();
227       Объявляет — int j;
228       Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
229         Если (bestface->GetVertex(j) == w)
229           Выходит из ближайшего цикла или switch — break;
231       Вызывает assert(j != bestface->GetNumVertices())
232       Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
233       Записывает в bestface значение edge->GetRightFace()
234       Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
235         Если (bestface->GetVertex(j) == w)
235           Выходит из ближайшего цикла или switch — break;
237       Вызывает assert(j != bestface->GetNumVertices())
238       Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
241     Иначе
241       Если (fvarmask != 0)
244         Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.75f)
252         Объявляет — HbrFace<T>* bestface = face;
253         Объявляет — HbrHalfedge<T>* bestedge = face->GetEdge(index)->GetPrev();
254         Объявляет — HbrHalfedge<T>* starte = bestedge->GetOpposite();
255         Объявляет — HbrVertex<T>* w = 0;
256         Если (!starte)
257           Записывает в w значение face->GetEdge(index)->GetPrev()->GetOrgVertex()
258         Иначе
259           Объявляет — HbrHalfedge<T>* e = starte, *next;
260           Вызывает assert(starte->GetOrgVertex() == v)
261           Тело цикла — do
262             Если (e->GetFVarSharpness(fvaritem) || !e->GetLeftFace())
263               Записывает в bestface значение e->GetRightFace()
264               Записывает в bestedge значение e
265               Выходит из ближайшего цикла или switch — break;
267             Записывает в next значение v->GetNextEdge(e)
268             Если (!next)
269               Записывает в bestface значение e->GetLeftFace()
270               Записывает в w значение e->GetPrev()->GetOrgVertex()
271               Выходит из ближайшего цикла или switch — break;
273             Записывает в e значение next
261           Условие продолжения — (e && e != starte)
276         Если (!w)
276           Записывает в w значение bestedge->GetDestVertex()
277         Объявляет — int j;
278         Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
279           Если (bestface->GetVertex(j) == w)
279             Выходит из ближайшего цикла или switch — break;
281         Вызывает assert(j != bestface->GetNumVertices())
282         Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
285         Записывает в bestface значение face
286         Записывает в bestedge значение face->GetEdge(index)
287         Записывает в starte значение bestedge
288         Записывает в w значение 0
289         Если (HbrHalfedge<T>* e = starte)
290           Вызывает assert(starte->GetOrgVertex() == v)
291           Тело цикла — do
292             Если (e->GetFVarSharpness(fvaritem) || !e->GetRightFace())
293               Записывает в bestface значение e->GetLeftFace()
294               Записывает в bestedge значение e
295               Выходит из ближайшего цикла или switch — break;
297             Вызывает assert(e->GetOpposite())
298             Записывает в e значение v->GetPreviousEdge(e)
291           Условие продолжения — (e && e != starte)
301         Если (!w)
301           Записывает в w значение bestedge->GetDestVertex()
302         Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
303           Если (bestface->GetVertex(j) == w)
303             Выходит из ближайшего цикла или switch — break;
305         Вызывает assert(j != bestface->GetNumVertices())
306         Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
312       Иначе
312         Если (!fv0IsSmooth || !fv0.IsInitialized())
313           Объявляет — int valence = v->GetValence();
314           Объявляет — float invvalencesquared = 1.0f / (valence * valence);
317           Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, invvalencesquared * valence * (valence - 2))
321           Объявляет — HbrHalfedge<T>* start = v->GetIncidentEdge(), *edge;
322           Записывает в edge значение start
323           Цикл с условием — while (edge)
324             Объявляет — HbrFace<T>* g = edge->GetLeftFace();
325             Записывает в weight значение invvalencesquared / g->GetNumVertices()
331             Цикл — for (int j = 0; j < g->GetNumVertices(); ++j)
332               Вызывает fv0.AddWithWeight(g->GetFVarData(j), fvarindex, fvarwidth, weight)
333               Если (g->GetEdge(j)->GetOrgVertex() == v)
334                 Вызывает fv0.AddWithWeight(g->GetFVarData((j + 1) % g->GetNumVertices()), fvarindex, fvarwidth, invvalencesquared)
337             Записывает в edge значение v->GetNextEdge(edge)
338             Если (edge == start)
338               Выходит из ближайшего цикла или switch — break;
343   Записывает в edge значение face->GetEdge(index)
345   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryNone || edge->GetFVarSharpness(fvaritem) || edge->IsBoundary())
349     Вызывает fv1.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.5f)
350     Вызывает fv1.AddWithWeight(face->GetFVarData((index + 1) % nv), fvarindex, fvarwidth, 0.5f)
351   Иначе
351     Если (!fv1IsSmooth || !fv1.IsInitialized())
353       Вызывает fv1.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.25f)
354       Вызывает fv1.AddWithWeight(face->GetFVarData((index + 1) % nv), fvarindex, fvarwidth, 0.25f)
356       Вызывает fv1.AddWithWeight(fv2, fvarindex, fvarwidth, 0.25f)
358       Объявляет — HbrFace<T>* oppFace = edge->GetRightFace();
359       Записывает в weight значение 0.25f / oppFace->GetNumVertices()
360       Цикл — for (int j = 0; j < oppFace->GetNumVertices(); ++j)
361         Вызывает fv1.AddWithWeight(oppFace->GetFVarData(j), fvarindex, fvarwidth, weight)
367   Записывает в edge значение edge->GetPrev()
369   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryNone || edge->GetFVarSharpness(fvaritem) || edge->IsBoundary())
373     Вызывает fv3.SetWithWeight(face->GetFVarData((index + nv - 1) % nv), fvarindex, fvarwidth, 0.5f)
374     Вызывает fv3.AddWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.5f)
375   Иначе
375     Если (!fv3IsSmooth || !fv3.IsInitialized())
377       Вызывает fv3.SetWithWeight(face->GetFVarData((index + nv - 1) % nv), fvarindex, fvarwidth, 0.25f)
378       Вызывает fv3.AddWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.25f)
380       Вызывает fv3.AddWithWeight(fv2, fvarindex, fvarwidth, 0.25f)
382       Объявляет — HbrFace<T>* oppFace = edge->GetRightFace();
383       Записывает в weight значение 0.25f / oppFace->GetNumVertices()
384       Цикл — for (int j = 0; j < oppFace->GetNumVertices(); ++j)
385         Вызывает fv3.AddWithWeight(oppFace->GetFVarData(j), fvarindex, fvarwidth, weight)
389   Обновляет fvarindex операцией += с fvarwidth
391 Вызывает fv0.SetInitialized()
392 Вызывает fv1.SetInitialized()
393 Вызывает fv3.SetInitialized()
```

<a id="sym-1865523"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::transferEditsToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 399 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::transferEditsToChild(HbrFace<T> * face,HbrFace<T> * child,int index)
```

AST · строки 399–416

```
402 Вызывает child->SetHole(face->IsHole())
405 Если (HbrHierarchicalEdit<T>** edits = face->GetHierarchicalEdits())
406   Цикл с условием — while (HbrHierarchicalEdit<T>* edit = *edits)
407     Если (!edit->IsRelevantToFace(face))
407       Выходит из ближайшего цикла или switch — break;
408     Если (edit->GetNSubfaces() > face->GetDepth() && (edit->GetSubface(face->GetDepth()) == index))
410       Вызывает child->SetHierarchicalEdits(edits)
411       Выходит из ближайшего цикла или switch — break;
413     Операция — edits++
```

<a id="sym-1865524"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 421 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Refine(HbrMesh<T> * mesh,HbrFace<T> * face)
```

AST · строки 421–491

```
424 Объявляет — HbrFace<T>* child;
425 Объявляет — HbrVertex<T>* vertices[4];
426 Объявляет — HbrHalfedge<T>* edge = face->GetFirstEdge();
427 Объявляет — HbrHalfedge<T>* prevedge = edge->GetPrev();
428 Объявляет — HbrHalfedge<T>* childedge;
429 Объявляет — int nv = face->GetNumVertices();
430 Объявляет — float sharpness;
431 Объявляет — bool extraordinary = (nv != 4);
436 Цикл — for (int i = 0; i < nv; ++i)
437   Если (!face->GetChild(i))
438     Ветка препроцессора — #ifdef HBR_DEBUG
439       Операция — std::cerr << "Kid " << i << "\n"
441     Объявляет — HbrVertex<T>* vertex = edge->GetOrgVertex();
442     Если (extraordinary)
443       Записывает в vertices[0] значение vertex->Subdivide()
444       Записывает в vertices[1] значение edge->Subdivide()
445       Записывает в vertices[2] значение face->Subdivide()
446       Записывает в vertices[3] значение prevedge->Subdivide()
447     Иначе
448       Записывает в vertices[i] значение vertex->Subdivide()
449       Записывает в vertices[(i+1)%4] значение edge->Subdivide()
450       Записывает в vertices[(i+2)%4] значение face->Subdivide()
451       Записывает в vertices[(i+3)%4] значение prevedge->Subdivide()
453     Записывает в child значение mesh->NewFace(4, vertices, face, i)
454     Ветка препроцессора — #ifdef HBR_DEBUG
455       Операция — std::cerr << "Creating face " << *child << " during refine\n"
459     Записывает в childedge значение vertex->Subdivide()->GetEdge(edge->Subdivide())
460     Вызывает assert(childedge)
461     Если ((sharpness = edge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
462       Вызывает HbrSubdivision<T>::SubdivideCreaseWeight( edge, edge->GetOrgVertex(), childedge)
465     Вызывает childedge->CopyFVarInfiniteSharpness(edge)
467     Записывает в childedge значение prevedge->Subdivide()->GetEdge(vertex->Subdivide())
468     Вызывает assert(childedge)
469     Если ((sharpness = prevedge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
470       Вызывает HbrSubdivision<T>::SubdivideCreaseWeight( prevedge, prevedge->GetDestVertex(), childedge)
473     Вызывает childedge->CopyFVarInfiniteSharpness(prevedge)
475     Если (mesh->GetTotalFVarWidth())
476       Вызывает transferFVarToChild(mesh, face, child, i)
482     Если (face->GetNumVertices() != 4 && face->GetPtexIndex() != -1)
483       Вызывает child->SetPtexIndex(face->GetPtexIndex() + i)
486     Вызывает transferEditsToChild(face, child, i)
488   Записывает в prevedge значение edge
489   Записывает в edge значение edge->GetNext()
```

<a id="sym-1865525"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::RefineFaceAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 495 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::RefineFaceAtVertex(HbrMesh<T> * mesh,HbrFace<T> * face,HbrVertex<T> * vertex)
```

AST · строки 495–577

```
497 Ветка препроцессора — #ifdef HBR_DEBUG
498   Операция — std::cerr << "    forcing refine on " << *face << " at " << *vertex << '\n'
502 Объявляет — HbrHalfedge<T>* edge = face->GetFirstEdge();
503 Объявляет — HbrHalfedge<T>* prevedge = edge->GetPrev();
504 Объявляет — HbrHalfedge<T>* childedge;
505 Объявляет — int nv = face->GetNumVertices();
506 Объявляет — float sharpness;
507 Объявляет — bool extraordinary = (nv != 4);
512 Цикл — for (int i = 0; i < nv; ++i)
513   Если (edge->GetOrgVertex() == vertex)
514     Если (!face->GetChild(i))
515       Объявляет — HbrFace<T>* child;
516       Объявляет — HbrVertex<T>* vertices[4];
517       Если (extraordinary)
518         Записывает в vertices[0] значение vertex->Subdivide()
519         Записывает в vertices[1] значение edge->Subdivide()
520         Записывает в vertices[2] значение face->Subdivide()
521         Записывает в vertices[3] значение prevedge->Subdivide()
522       Иначе
523         Записывает в vertices[i] значение vertex->Subdivide()
524         Записывает в vertices[(i+1)%4] значение edge->Subdivide()
525         Записывает в vertices[(i+2)%4] значение face->Subdivide()
526         Записывает в vertices[(i+3)%4] значение prevedge->Subdivide()
528       Ветка препроцессора — #ifdef HBR_DEBUG
529         Операция — std::cerr << "Kid " << i << "\n"
530         Операция — std::cerr << "  subdivision created " << *vertices[0] << '\n'
531         Операция — std::cerr << "  subdivision created " << *vertices[1] << '\n'
532         Операция — std::cerr << "  subdivision created " << *vertices[2] << '\n'
533         Операция — std::cerr << "  subdivision created " << *vertices[3] << '\n'
535       Записывает в child значение mesh->NewFace(4, vertices, face, i)
536       Ветка препроцессора — #ifdef HBR_DEBUG
537         Операция — std::cerr << "Creating face " << *child << " during refine\n"
540       Записывает в childedge значение vertex->Subdivide()->GetEdge(edge->Subdivide())
541       Вызывает assert(childedge)
542       Если ((sharpness = edge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
543         Вызывает HbrSubdivision<T>::SubdivideCreaseWeight( edge, edge->GetOrgVertex(), childedge)
546       Вызывает childedge->CopyFVarInfiniteSharpness(edge)
548       Записывает в childedge значение prevedge->Subdivide()->GetEdge(vertex->Subdivide())
549       Вызывает assert(childedge)
550       Если ((sharpness = prevedge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
551         Вызывает HbrSubdivision<T>::SubdivideCreaseWeight( prevedge, prevedge->GetDestVertex(), childedge)
554       Вызывает childedge->CopyFVarInfiniteSharpness(prevedge)
556       Если (mesh->GetTotalFVarWidth())
557         Вызывает transferFVarToChild(mesh, face, child, i)
563       Если (face->GetNumVertices() != 4 && face->GetPtexIndex() != -1)
564         Вызывает child->SetPtexIndex(face->GetPtexIndex() + i)
567       Вызывает transferEditsToChild(face, child, i)
568       Возвращает child
569     Иначе
570       Возвращает face->GetChild(i)
573   Записывает в prevedge значение edge
574   Записывает в edge значение edge->GetNext()
576 Возвращает 0
```

<a id="sym-1865526"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GuaranteeNeighbor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 581 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GuaranteeNeighbor(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

AST · строки 581–673

```
582 Если (edge->GetOpposite())
583   Завершает вызов без значения
591 Объявляет — bool destParentWasEdge = true;
592 Объявляет — HbrFace<T>* parentFace = edge->GetOrgVertex()->GetParentFace();
593 Объявляет — HbrHalfedge<T>* parentEdge = edge->GetDestVertex()->GetParentEdge();
594 Если (!parentFace)
595   Записывает в destParentWasEdge значение false
596   Записывает в parentFace значение edge->GetDestVertex()->GetParentFace()
597   Записывает в parentEdge значение edge->GetOrgVertex()->GetParentEdge()
600 Если (parentFace)
604   Если (parentEdge->GetFace() != parentFace)
605     Записывает в parentEdge значение parentEdge->GetOpposite()
609   Вызывает assert(parentEdge && parentEdge->GetFace() == parentFace)
610   Ветка препроцессора — #ifdef HBR_DEBUG
611     Операция — std::cerr << "\nparent edge is " << *parentEdge << "\n"
617   Если (destParentWasEdge)
618     Вызывает RefineFaceAtVertex(mesh, parentFace, parentEdge->GetOrgVertex())
619   Иначе
620     Вызывает RefineFaceAtVertex(mesh, parentFace, parentEdge->GetDestVertex())
625   Вызывает assert(edge->GetOpposite())
626 Иначе
627   Объявляет — HbrVertex<T>* parentVertex = edge->GetOrgVertex()->GetParentVertex();
628   Записывает в parentEdge значение edge->GetDestVertex()->GetParentEdge()
629   Если (!parentVertex)
630     Записывает в parentVertex значение edge->GetDestVertex()->GetParentVertex()
631     Записывает в parentEdge значение edge->GetOrgVertex()->GetParentEdge()
634   Если (parentVertex)
636     Вызывает assert(parentEdge)
638     Ветка препроцессора — #ifdef HBR_DEBUG
639       Операция — std::cerr << "\nparent edge is " << *parentEdge << "\n"
644     Записывает в parentFace значение edge->GetFace()->GetParent()
645     Ветка препроцессора — #ifdef HBR_DEBUG
646       Операция — std::cerr << "\nparent face is " << *parentFace << "\n"
650     Если (parentFace)
656       Если (parentEdge->GetFace() != parentFace)
657         Записывает в parentEdge значение parentEdge->GetOpposite()
658       Вызывает assert(parentEdge->GetFace() == parentFace)
661       Вызывает GuaranteeNeighbor(mesh, parentEdge)
664       Если (parentEdge->GetRightFace())
665         Вызывает RefineFaceAtVertex(mesh, parentEdge->GetRightFace(), parentVertex)
668         Вызывает assert(edge->GetOpposite())
```

<a id="sym-1865527"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GuaranteeNeighbors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 677 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::GuaranteeNeighbors(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

AST · строки 677–751

```
679 Ветка препроцессора — #ifdef HBR_DEBUG
680   Операция — std::cerr << "\n\nneighbor guarantee at " << *vertex << " invoked\n"
686 Объявляет — HbrFace<T>* parentFace = vertex->GetParentFace();
687 Если (parentFace)
689   Ветка препроцессора — #ifdef HBR_DEBUG
690     Операция — std::cerr << "  forcing full refine on parent face\n"
692   Вызывает Refine(mesh, parentFace)
693   Завершает вызов без значения
700 Объявляет — HbrHalfedge<T>* parentEdge = vertex->GetParentEdge();
701 Если (parentEdge)
703   Ветка препроцессора — #ifdef HBR_DEBUG
704     Операция — std::cerr << "  forcing full refine on adjacent faces of parent edge\n"
706   Объявляет — HbrVertex<T>* dest = parentEdge->GetDestVertex();
707   Объявляет — HbrVertex<T>* org = parentEdge->GetOrgVertex();
708   Вызывает GuaranteeNeighbor(mesh, parentEdge)
709   Записывает в parentFace значение parentEdge->GetLeftFace()
710   Вызывает RefineFaceAtVertex(mesh, parentFace, dest)
711   Вызывает RefineFaceAtVertex(mesh, parentFace, org)
713   Ветка препроцессора — #ifdef HBR_DEBUG
714     Операция — std::cerr << "    on the right face?\n"
716   Записывает в parentFace значение parentEdge->GetRightFace()
719   Если (parentFace)
720     Вызывает RefineFaceAtVertex(mesh, parentFace, dest)
721     Вызывает RefineFaceAtVertex(mesh, parentFace, org)
723   Ветка препроцессора — #ifdef HBR_DEBUG
724     Операция — std::cerr << "  end force\n"
726   Завершает вызов без значения
732 Объявляет — HbrVertex<T>* parentVertex = vertex->GetParentVertex();
733 Если (parentVertex)
735   Ветка препроцессора — #ifdef HBR_DEBUG
736     Операция — std::cerr << "  recursive parent vertex guarantee call\n"
738   Вызывает parentVertex->GuaranteeNeighbors()
742   Объявляет — HbrHalfedge<T>* start = parentVertex->GetIncidentEdge(), *edge;
743   Записывает в edge значение start
744   Цикл с условием — while (edge)
745     Объявляет — HbrFace<T>* f = edge->GetLeftFace();
746     Вызывает RefineFaceAtVertex(mesh, f, parentVertex)
747     Записывает в edge значение parentVertex->GetNextEdge(edge)
748     Если (edge == start)
748       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1865528"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 755 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit(HbrMesh<T> * mesh,HbrFace<T> * face)
```

AST · строки 755–765

```
757 Если (face->IsHole())
757   Возвращает false
759 Цикл — for (int i = 0; i < face->GetNumVertices(); ++i)
760   Если (!HasLimit(mesh, face->GetEdge(i)))
761     Возвращает false
764 Возвращает true
```

<a id="sym-1865529"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 769 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

AST · строки 769–779

```
774 Если (edge->GetSharpness() >= HbrHalfedge<T>::k_InfinitelySharp)
774   Возвращает true
776 Если (!HasLimit(mesh, edge->GetOrgVertex()) || !HasLimit(mesh, edge->GetDestVertex()))
776   Возвращает false
778 Возвращает !edge->IsBoundary()
```

<a id="sym-1865530"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 783 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::HasLimit(HbrMesh<T> *,HbrVertex<T> * vertex)
```

AST · строки 783–817

```
784 Вызывает vertex->GuaranteeNeighbors()
785 Выбор ветви — switch (vertex->GetMask(false))
786   Ветка HbrVertex<T>::k_Smooth
787   Ветка HbrVertex<T>::k_Dart
788     Возвращает !vertex->OnBoundary()
789     Выходит из ближайшего цикла или switch — break;
790   Ветка HbrVertex<T>::k_Crease
791   Ветка HbrVertex<T>::k_Corner
792   Ветка default
793     Если (vertex->IsVolatile())
795       Объявляет — HbrHalfedge<T>* start = vertex->GetIncidentEdge(), *edge, *next;
796       Записывает в edge значение start
797       Цикл с условием — while (edge)
798         Если (edge->IsBoundary() && edge->GetSharpness() < HbrHalfedge<T>::k_InfinitelySharp)
799           Возвращает false
801         Записывает в next значение vertex->GetNextEdge(edge)
802         Если (next == start)
803           Выходит из ближайшего цикла или switch — break;
804         Иначе
804           Если (!next)
805             Записывает в edge значение edge->GetPrev()
806             Если (edge->IsBoundary() && edge->GetSharpness() < HbrHalfedge<T>::k_InfinitelySharp)
807               Возвращает false
809             Выходит из ближайшего цикла или switch — break;
810           Иначе
811             Записывает в edge значение next
815     Возвращает true
```

<a id="sym-1865531"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 821 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide(HbrMesh<T> * mesh,HbrFace<T> * face)
```

AST · строки 821–853

```
824 Объявляет — HbrVertex<T>* v = mesh->NewVertex();
825 Объявляет — T& data = v->GetData();
826 Объявляет — int nv = face->GetNumVertices();
827 Объявляет — float weight = 1.0f / nv;
829 Объявляет — HbrHalfedge<T>* edge = face->GetFirstEdge();
830 Цикл — for (int i = 0; i < face->GetNumVertices(); ++i)
831   Объявляет — HbrVertex<T>* w = edge->GetOrgVertex();
834   Если (mesh->HasVertexEdits())
835     Вызывает w->GuaranteeNeighbors()
837   Вызывает data.AddWithWeight(w->GetData(), weight)
838   Вызывает data.AddVaryingWithWeight(w->GetData(), weight)
839   Записывает в edge значение edge->GetNext()
841 Ветка препроцессора — #ifdef HBR_DEBUG
842   Операция — std::cerr << "Subdividing at " << *face << "\n"
847 Если (nv != 4)
847   Вызывает v->SetExtraordinary()
849 Ветка препроцессора — #ifdef HBR_DEBUG
850   Операция — std::cerr << "  created " << *v << "\n"
852 Возвращает v
```

<a id="sym-1865532"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 928 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

AST · строки 928–1008

```
931 Вызывает GuaranteeNeighbor(mesh, edge)
933 Объявляет — float esharp = edge->GetSharpness();
935 Ветка препроцессора — #ifdef HBR_DEBUG
936   Операция — std::cerr << "Subdividing at " << *edge << " (sharpness = " << esharp << ")"
939 Объявляет — HbrVertex<T>* v = mesh->NewVertex();
940 Объявляет — T& data = v->GetData();
944 Если (mesh->HasVertexEdits())
945   Вызывает edge->GetOrgVertex()->GuaranteeNeighbors()
946   Вызывает edge->GetDestVertex()->GuaranteeNeighbors()
949 Если (!edge->IsBoundary() && esharp <= 1.0f)
959   Если (edge->GetOpposite() && edge->GetOpposite()->GetFace()->GetPath() < edge->GetFace()->GetPath())
960     Записывает в edge значение edge->GetOpposite()
968   Объявляет — float leftWeight, rightWeight, faceWeight, vertWeight;
969   Объявляет — HbrFace<T>* rf = edge->GetRightFace();
970   Объявляет — HbrFace<T>* lf = edge->GetLeftFace();
976   Записывает в leftWeight значение (triangleSubdivision == k_New && lf->GetNumVertices() == 3) ? HBR_SMOOTH_TRI_EDGE_WEIGHT : 0.25f
977   Записывает в rightWeight значение (triangleSubdivision == k_New && rf->GetNumVertices() == 3) ? HBR_SMOOTH_TRI_EDGE_WEIGHT : 0.25f
978   Записывает в faceWeight значение 0.5f * (leftWeight + rightWeight)
979   Записывает в vertWeight значение 0.5f * (1.0f - 2.0f * faceWeight)
983   Обновляет faceWeight операцией *= с (1.0f - esharp)
987   Записывает в vertWeight значение 0.5f * esharp + (1.0f - esharp) * vertWeight
989   Вызывает data.AddWithWeight(edge->GetOrgVertex()->GetData(), vertWeight)
990   Вызывает data.AddWithWeight(edge->GetDestVertex()->GetData(), vertWeight)
992   Вызывает data.AddWithWeight(lf->Subdivide()->GetData(), faceWeight)
993   Вызывает data.AddWithWeight(rf->Subdivide()->GetData(), faceWeight)
994 Иначе
996   Вызывает data.AddWithWeight(edge->GetOrgVertex()->GetData(), 0.5f)
997   Вызывает data.AddWithWeight(edge->GetDestVertex()->GetData(), 0.5f)
1001 Вызывает data.AddVaryingWithWeight(edge->GetOrgVertex()->GetData(), 0.5f)
1002 Вызывает data.AddVaryingWithWeight(edge->GetDestVertex()->GetData(), 0.5f)
1004 Ветка препроцессора — #ifdef HBR_DEBUG
1005   Операция — std::cerr << "  created " << *v << "\n"
1007 Возвращает v
```

<a id="sym-1865533"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/catmark.h, строка 1012 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrCatmarkSubdivision::Subdivide(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

AST · строки 1012–1107

```
1016 Вызывает vertex->GuaranteeNeighbors()
1018 Объявляет — float valence = static_cast<float>(vertex->GetValence());
1019 Объявляет — float invvalencesquared = 1.0f / (valence * valence);
1022 Объявляет — HbrVertex<T>* v = mesh->NewVertex();
1023 Объявляет — T& data = v->GetData();
1027 Объявляет — int masks[2];
1028 Объявляет — float weights[2];
1029 Объявляет — int passes;
1030 Записывает в masks[0] значение vertex->GetMask(false)
1031 Записывает в masks[1] значение vertex->GetMask(true)
1036 Если (masks[0] != masks[1])
1037   Записывает в weights[1] значение vertex->GetFractionalMask()
1038   Записывает в weights[0] значение 1.0f - weights[1]
1039   Записывает в passes значение 2
1040 Иначе
1041   Записывает в weights[0] значение 1.0f
1042   Записывает в weights[1] значение 0.0f
1043   Записывает в passes значение 1
1045 Цикл — for (int i = 0; i < passes; ++i)
1046   Выбор ветви — switch (masks[i])
1047     Ветка HbrVertex<T>::k_Smooth
1048     Ветка HbrVertex<T>::k_Dart
1050       Вызывает data.AddWithWeight(vertex->GetData(), weights[i] * invvalencesquared * valence * (valence - 2))
1053       Вызывает HbrSubdivision<T>::AddSurroundingVerticesWithWeight( mesh, vertex, weights[i] * invvalencesquared, &data)
1056       Объявляет — HbrHalfedge<T>* start = vertex->GetIncidentEdge(), *edge;
1057       Записывает в edge значение start
1058       Цикл с условием — while (edge)
1059         Объявляет — HbrFace<T>* f = edge->GetLeftFace();
1060         Вызывает data.AddWithWeight(f->Subdivide()->GetData(), weights[i] * invvalencesquared)
1061         Записывает в edge значение vertex->GetNextEdge(edge)
1062         Если (edge == start)
1062           Выходит из ближайшего цикла или switch — break;
1064       Выходит из ближайшего цикла или switch — break;
1066     Ветка HbrVertex<T>::k_Crease
1068       Вызывает data.AddWithWeight(vertex->GetData(), weights[i] * 0.75f)
1072       Вызывает HbrSubdivision<T>::AddCreaseEdgesWithWeight( mesh, vertex, i == 1, weights[i] * 0.125f, &data)
1074       Выходит из ближайшего цикла или switch — break;
1076     Ветка HbrVertex<T>::k_Corner
1077     Ветка default
1079       Вызывает data.AddWithWeight(vertex->GetData(), weights[i])
1080       Выходит из ближайшего цикла или switch — break;
1086 Вызывает data.AddVaryingWithWeight(vertex->GetData(), 1.0f)
1088 Ветка препроцессора — #ifdef HBR_DEBUG
1089   Операция — std::cerr << "Subdividing at " << *vertex << "\n"
1090   Операция — std::cerr << "  created " << *v << "\n"
1093 Если (vertex->IsExtraordinary())
1093   Вызывает v->SetExtraordinary()
1094 Объявляет — float sharp = vertex->GetSharpness();
1095 Если (sharp >= HbrVertex<T>::k_InfinitelySharp)
1096   Вызывает v->SetSharpness(HbrVertex<T>::k_InfinitelySharp)
1097 Иначе
1097   Если (sharp > HbrVertex<T>::k_Smooth)
1098     Обновляет sharp операцией -= с 1.0f
1099     Если (sharp < (float) HbrVertex<T>::k_Smooth)
1100       Записывает в sharp значение (float) HbrVertex<T>::k_Smooth
1102     Вызывает v->SetSharpness(sharp)
1103   Иначе
1104     Вызывает v->SetSharpness(HbrVertex<T>::k_Smooth)
1106 Возвращает v
```

<a id="sym-1865534"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/cornerEdit.h, строка 19 · function

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrCornerEdit<T> & path)
```

Границы Ctags · строки 19–25

```
20 Операция — out << "vertex path = (" << path.faceid << ' '
21 Цикл — for (int i = 0; i < path.nsubfaces; ++i)
22   Операция — out << static_cast<int>(path.subfaces[i]) << ' '
24 Возвращает out << static_cast<int>(path.vertexid) << "), sharpness = " << path.sharpness
```

<a id="sym-1865535"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCornerEdit::HbrCornerEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/cornerEdit.h, строка 32 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrCornerEdit::HbrCornerEdit(int _faceid,int _nsubfaces,unsigned char * _subfaces,unsigned char _vertexid,typename HbrHierarchicalEdit<T>::Operation _op,float _sharpness)
```

AST · строки 32–34

```
33 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), vertexid(_vertexid), op(_op), sharpness(_sharpness)
33 Пустое тело функции.
```

<a id="sym-1865536"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCornerEdit::HbrCornerEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/cornerEdit.h, строка 36 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrCornerEdit::HbrCornerEdit(int _faceid,int _nsubfaces,int * _subfaces,int _vertexid,typename HbrHierarchicalEdit<T>::Operation _op,float _sharpness)
```

AST · строки 36–38

```
37 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), vertexid(static_cast<unsigned char>(_vertexid)), op(_op), sharpness(_sharpness)
37 Пустое тело функции.
```

<a id="sym-1865537"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCornerEdit::~HbrCornerEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/cornerEdit.h, строка 40 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrCornerEdit::~HbrCornerEdit()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1865538"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCornerEdit::ApplyEditToFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/cornerEdit.h, строка 44 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCornerEdit::ApplyEditToFace(HbrFace<T> * face)
```

AST · строки 44–64

```
45 Если (HbrHierarchicalEdit<T>::GetNSubfaces() == face->GetDepth())
48   Объявляет — float sharp = 0.0f;
49   Если (op == HbrHierarchicalEdit<T>::Set)
50     Записывает в sharp значение sharpness
51   Иначе
51     Если (op == HbrHierarchicalEdit<T>::Add)
52       Записывает в sharp значение face->GetVertex(vertexid)->GetSharpness() + sharpness
53     Иначе
53       Если (op == HbrHierarchicalEdit<T>::Subtract)
54         Записывает в sharp значение face->GetVertex(vertexid)->GetSharpness() - sharpness
56   Если (sharp < HbrVertex<T>::k_Smooth)
57     Записывает в sharp значение HbrVertex<T>::k_Smooth
59   Если (sharp > HbrVertex<T>::k_InfinitelySharp)
60     Записывает в sharp значение HbrVertex<T>::k_InfinitelySharp
62   Вызывает face->GetVertex(vertexid)->SetSharpness(sharp)
```

<a id="sym-1865539"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/creaseEdit.h, строка 19 · function

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrCreaseEdit<T> & path)
```

Границы Ctags · строки 19–25

```
20 Операция — out << "edge path = (" << path.faceid << ' '
21 Цикл — for (int i = 0; i < path.nsubfaces; ++i)
22   Операция — out << static_cast<int>(path.subfaces[i]) << ' '
24 Возвращает out << static_cast<int>(path.edgeid) << "), sharpness = " << path.sharpness
```

<a id="sym-1865540"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCreaseEdit::HbrCreaseEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/creaseEdit.h, строка 32 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrCreaseEdit::HbrCreaseEdit(int _faceid,int _nsubfaces,unsigned char * _subfaces,unsigned char _edgeid,typename HbrHierarchicalEdit<T>::Operation _op,float _sharpness)
```

AST · строки 32–34

```
33 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), edgeid(_edgeid), op(_op), sharpness(_sharpness)
33 Пустое тело функции.
```

<a id="sym-1865541"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCreaseEdit::HbrCreaseEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/creaseEdit.h, строка 36 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrCreaseEdit::HbrCreaseEdit(int _faceid,int _nsubfaces,int * _subfaces,int _edgeid,typename HbrHierarchicalEdit<T>::Operation _op,float _sharpness)
```

AST · строки 36–38

```
37 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), edgeid(static_cast<unsigned char>(_edgeid)), op(_op), sharpness(_sharpness)
37 Пустое тело функции.
```

<a id="sym-1865542"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCreaseEdit::~HbrCreaseEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/creaseEdit.h, строка 40 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrCreaseEdit::~HbrCreaseEdit()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1865543"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrCreaseEdit::ApplyEditToFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/creaseEdit.h, строка 44 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrCreaseEdit::ApplyEditToFace(HbrFace<T> * face)
```

AST · строки 44–66

```
45 Если (HbrHierarchicalEdit<T>::GetNSubfaces() == face->GetDepth())
47   Объявляет — float sharp=0.0f;
48   Если (op == HbrHierarchicalEdit<T>::Set)
49     Записывает в sharp значение sharpness
50   Иначе
50     Если (op == HbrHierarchicalEdit<T>::Add)
51       Записывает в sharp значение face->GetEdge(edgeid)->GetSharpness() + sharpness
52     Иначе
52       Если (op == HbrHierarchicalEdit<T>::Subtract)
53         Записывает в sharp значение face->GetEdge(edgeid)->GetSharpness() - sharpness
55   Если (sharp < HbrHalfedge<T>::k_Smooth)
56     Записывает в sharp значение HbrHalfedge<T>::k_Smooth
57   Если (sharp > HbrHalfedge<T>::k_InfinitelySharp)
58     Записывает в sharp значение HbrHalfedge<T>::k_InfinitelySharp
63   Вызывает face->GetEdge(edgeid)->GuaranteeNeighbor()
64   Вызывает face->GetEdge(edgeid)->SetSharpness(sharp)
```

<a id="sym-1865544"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 36 · prototype

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrFace<T> & face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865623)

<a id="sym-1865545"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFacePath::Print

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 40 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFacePath::Print() const
```

AST · строки 40–46

```
41 Вызывает printf("%d", topface)
42 Цикл — for (std::vector<int>::const_reverse_iterator i = remainder.rbegin(); i != remainder.rend(); ++i)
43   Вызывает printf(" %d", *i)
45 Вызывает printf("\n")
```

<a id="sym-1865546"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 54 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::operator <(const HbrFacePath & x,const HbrFacePath & y)
```

AST · строки 54–67

```
55 Если (x.topface != y.topface)
56   Возвращает x.topface < y.topface
57 Иначе
57   Если (x.remainder.size() != y.remainder.size())
58     Возвращает x.remainder.size() < y.remainder.size()
59   Иначе
60     Объявляет — std::vector<int>::const_reverse_iterator i = x.remainder.rbegin();
61     Объявляет — std::vector<int>::const_reverse_iterator j = y.remainder.rbegin();
62     Цикл — for ( ; i != x.remainder.rend(); ++i, ++j)
63       Если (*i != *j)
63         Возвращает (*i < *j)
65     Возвращает true
```

<a id="sym-1865547"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceChildren::operator []

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 74 · function

```
HbrFace<T> * & OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceChildren::operator [](const int index)
```

Возвращает результат индексирования children значением index. Проверка допустимости индекса внутри оператора [] зависит от типа children.

Границы Ctags · строки 74–76

```
75 Возвращает children[index]
```

<a id="sym-1865548"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceChildren::operator []

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 78 · function

```
const HbrFace<T> * & OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceChildren::operator [](const int index) const
```

Возвращает результат индексирования children значением index. Проверка допустимости индекса внутри оператора [] зависит от типа children.

Границы Ctags · строки 78–80

```
79 Возвращает children[index]
```

<a id="sym-1865549"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceChildren::GetNext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 87 · function

```
HbrFaceChildren<T> * & OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceChildren::GetNext()
```

Границы Ctags · строки 87–87

```
87 Возвращает (HbrFaceChildren<T>*&) children
```

<a id="sym-1865550"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceChildren::HbrFaceChildren

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 89 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceChildren::HbrFaceChildren()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1865551"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceChildren::~HbrFaceChildren

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 91 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceChildren::~HbrFaceChildren()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1865552"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HbrFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 101 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HbrFace()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865605)

<a id="sym-1865553"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::~HbrFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 102 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::~HbrFace()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865607)

<a id="sym-1865554"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Initialize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 106 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Initialize(HbrMesh<T> * mesh,HbrFace<T> * parent,int childindex,int id,int uindex,int nvertices,HbrVertex<T> ** vertices,int fvarwidth=0,int depth=0)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865606)

<a id="sym-1865555"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Destroy

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 107 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Destroy()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865608)

<a id="sym-1865556"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 110 · function

```
HbrMesh<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetMesh() const
```

AST · строки 110–110

```
110 Возвращает mesh
```

<a id="sym-1865557"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 113 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetNumVertices() const
```

AST · строки 113–113

```
113 Возвращает nvertices
```

<a id="sym-1865558"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 116 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetID() const
```

AST · строки 116–116

```
116 Возвращает id
```

<a id="sym-1865559"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetFirstEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 119 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetFirstEdge() const
```

AST · строки 119–125

```
120 Если (nvertices > 4)
121   Возвращает (HbrHalfedge<T>*)(extraedges)
122 Иначе
123   Возвращает const_cast<HbrHalfedge<T>*>(&edges[0])
```

<a id="sym-1865560"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 129 · prototype

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetEdge(int index) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865609)

Комментарий исходника

```
Return the halfedge which originates at the vertex with the
indicated origin index
```

<a id="sym-1865561"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 132 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetVertex(int index) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865610)

Комментарий исходника

```
Return the vertex with the indicated index
```

<a id="sym-1865562"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetVertexID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 135 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetVertexID(int index) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865611)

Комментарий исходника

```
Return the ID of the vertex with the indicated index
```

<a id="sym-1865563"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetParent

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 138 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetParent() const
```

AST · строки 138–141

```
139 Если (parent == -1)
139   Возвращает NULL
140 Возвращает mesh->GetFace(parent)
```

<a id="sym-1865564"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 144 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetChild(int index,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865612)

Комментарий исходника

```
Set the child
```

<a id="sym-1865565"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 147 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetChild(int index) const
```

AST · строки 147–155

```
148 Объявляет — int nchildren = mesh->GetSubdivision()->GetFaceChildrenCount(nvertices);
149 Если (!children.children || index < 0 || index >= nchildren)
149   Возвращает 0
150 Если (nchildren > 4)
151   Возвращает children.extrachildren[index]
152 Иначе
153   Возвращает (*children.children)[index]
```

<a id="sym-1865566"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 158 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Subdivide()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865613)

Комментарий исходника

```
Subdivide the face into a vertex if needed and return
```

<a id="sym-1865567"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HasChildVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 160 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HasChildVertex() const
```

Результат определяет оператор != для левого операнда vchild и правого операнда -1.

AST · строки 160–160

```
160 Возвращает vchild!=-1
```

<a id="sym-1865568"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::RemoveChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 163 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::RemoveChild()
```

Выполняет присваивание vchild из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в vchild значение -1
```

<a id="sym-1865569"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::IsHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 166 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::IsHole() const
```

AST · строки 166–166

```
166 Возвращает hole
```

<a id="sym-1865570"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 167 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetHole(bool h=1)
```

Выполняет присваивание hole из h. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в hole значение h
```

<a id="sym-1865571"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::IsCoarse

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 171 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::IsCoarse() const
```

AST · строки 171–171

```
171 Возвращает coarse
```

<a id="sym-1865572"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetCoarse

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 172 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetCoarse()
```

Выполняет присваивание coarse из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в coarse значение 1
```

<a id="sym-1865573"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::IsProtected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 176 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::IsProtected() const
```

AST · строки 176–176

```
176 Возвращает protect
```

<a id="sym-1865574"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetProtected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 177 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetProtected()
```

Выполняет присваивание protect из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в protect значение 1
```

<a id="sym-1865575"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::ClearProtected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 178 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::ClearProtected()
```

Выполняет присваивание protect из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–178

```
178 Записывает в protect значение 0
```

<a id="sym-1865576"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::IsCollected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 181 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::IsCollected() const
```

AST · строки 181–181

```
181 Возвращает collected
```

<a id="sym-1865577"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetCollected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 182 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetCollected()
```

Выполняет присваивание collected из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в collected значение 1
```

<a id="sym-1865578"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::ClearCollected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 183 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::ClearCollected()
```

Выполняет присваивание collected из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–183

```
183 Записывает в collected значение 0
```

<a id="sym-1865579"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 186 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Refine()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865614)

Комментарий исходника

```
Refine the face
```

<a id="sym-1865580"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Unrefine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 189 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Unrefine()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865615)

Комментарий исходника

```
Unrefine the face
```

<a id="sym-1865581"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 192 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HasLimit()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865616)

Комментарий исходника

```
Returns true if the face has a limit surface
```

<a id="sym-1865582"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetMemStats

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 195 · prototype

```
unsigned long OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetMemStats() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865617)

Комментарий исходника

```
Returns memory statistics
```

<a id="sym-1865583"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetFVarData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 204 · function

```
HbrFVarData<T> & OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetFVarData(int index)
```

Границы Ctags · строки 204–206

```
205 Возвращает GetVertex(index)->GetFVarData(this)
```

<a id="sym-1865584"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::MarkUsage

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 211 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::MarkUsage()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865618)

Комментарий исходника

```
Mark this face as being used, which in turn increments the
usage counter of all vertices in the support for the face. A
used face can not be garbage collected
```

<a id="sym-1865585"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::ClearUsage

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 216 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::ClearUsage()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865619)

Комментарий исходника

```
Clears the usage of this face, which in turn decrements the
usage counter of all vertices in the support for the face and
marks the face as a candidate for garbage collection
```

<a id="sym-1865586"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GarbageCollectable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 221 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GarbageCollectable() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865620)

Комментарий исходника

```
A face can be cleaned if all of its vertices are not being
used; has no children; and (for top level faces) deletion of
its edges will not leave singular vertices
```

<a id="sym-1865587"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetHierarchicalEdits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 224 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetHierarchicalEdits(HbrHierarchicalEdit<T> ** edits)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865621)

Комментарий исходника

```
Connect this face to a list of hierarchical edits
```

<a id="sym-1865588"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetHierarchicalEdits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 227 · function

```
HbrHierarchicalEdit<T> ** OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetHierarchicalEdits() const
```

AST · строки 227–232

```
228 Если (editOffset == -1)
229   Возвращает NULL
231 Возвращает mesh->GetHierarchicalEditsAtOffset(editOffset)
```

<a id="sym-1865589"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HasVertexEdits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 236 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HasVertexEdits() const
```

AST · строки 236–236

```
236 Возвращает hasVertexEdits
```

<a id="sym-1865590"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::MarkVertexEdits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 237 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::MarkVertexEdits()
```

Выполняет присваивание hasVertexEdits из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–237

```
237 Записывает в hasVertexEdits значение 1
```

<a id="sym-1865591"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetDepth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 240 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetDepth() const
```

AST · строки 240–240

```
240 Возвращает static_cast<int>(depth)
```

<a id="sym-1865592"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetUniformIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 244 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetUniformIndex() const
```

AST · строки 244–244

```
244 Возвращает uindex
```

<a id="sym-1865593"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetUniformIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 247 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetUniformIndex(int i)
```

Выполняет присваивание uindex из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–247

```
247 Записывает в uindex значение i
```

<a id="sym-1865594"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetPtexIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 250 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetPtexIndex() const
```

AST · строки 250–250

```
250 Возвращает ptexindex
```

<a id="sym-1865595"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetPtexIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 253 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetPtexIndex(int i)
```

Выполняет присваивание ptexindex из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–253

```
253 Записывает в ptexindex значение i
```

<a id="sym-1865596"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetNext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 256 · function

```
HbrFace<T> * & OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetNext()
```

Границы Ctags · строки 256–256

```
256 Возвращает (HbrFace<T>*&) mesh
```

<a id="sym-1865597"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetPath

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 258 · function

```
HbrFacePath OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetPath() const
```

AST · строки 258–285

```
259 Объявляет — HbrFacePath path;
260 Вызывает path.remainder.reserve(GetDepth())
261 Объявляет — const HbrFace<T>* f = this, *p = GetParent();
262 Цикл с условием — while (p)
263   Объявляет — int nchildren = mesh->GetSubdivision()->GetFaceChildrenCount(p->nvertices);
264   Если (nchildren > 4)
265     Цикл — for (int i = 0; i < nchildren; ++i)
266       Если (p->children.extrachildren[i] == f)
267         Вызывает path.remainder.push_back(i)
268         Выходит из ближайшего цикла или switch — break;
271   Иначе
272     Цикл — for (int i = 0; i < nchildren; ++i)
273       Если ((*p->children.children)[i] == f)
274         Вызывает path.remainder.push_back(i)
275         Выходит из ближайшего цикла или switch — break;
279   Записывает в f значение p
280   Записывает в p значение f->GetParent()
282 Записывает в path.topface значение f->GetID()
283 Вызывает assert(GetDepth() == 0 || static_cast<int>(path.remainder.size()) == GetDepth())
284 Возвращает path
```

<a id="sym-1865598"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::PrintPath

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 287 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::PrintPath() const
```

AST · строки 287–289

```
288 Вызывает GetPath().Print()
```

<a id="sym-1865599"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetClientData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 292 · function

```
void * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetClientData() const
```

Возвращает результат mesh->GetFaceClientData с аргументами id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–294

```
293 Возвращает mesh->GetFaceClientData(id)
```

<a id="sym-1865600"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetClientData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 297 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetClientData(void * data)
```

Передаёт управление mesh->SetFaceClientData с аргументами id, data. Сам вызов записан как отдельная инструкция.

AST · строки 297–299

```
298 Вызывает mesh->SetFaceClientData(id, data)
```

<a id="sym-1865601"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetSupportingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 302 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetSupportingVertices(std::vector<int> & support)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865622)

Комментарий исходника

```
Gets the list of vertices which are in the support for the face.
```

<a id="sym-1865602"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::AdaptiveFlags::AdaptiveFlags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 389 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::AdaptiveFlags::AdaptiveFlags()
```

AST · строки 389–389

```
389 Инициализирует — : patchType(0), transitionType(5), rots(0), brots(0), bverts(0), isCritical(0), isExtraordinary(0), isTagged(0)
389 Пустое тело функции.
```

<a id="sym-1865603"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::isTransitionPatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 394 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::isTransitionPatch() const
```

AST · строки 394–396

```
395 Возвращает (_adaptiveFlags.transitionType!=kNone)
```

<a id="sym-1865604"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::hasTaggedVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 398 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::hasTaggedVertices()
```

AST · строки 398–405

```
399 Объявляет — int nv = GetNumVertices();
400 Цикл — for (int i=0; i<nv; ++i)
401   Если (GetVertex(i)->_adaptiveFlags.wasTagged)
402     Возвращает true
404 Возвращает false
```

<a id="sym-1865605"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HbrFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 420 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HbrFace()
```

AST · строки 420–427

```
421 Инициализирует — : mesh(0), id(-1), uindex(-1), ptexindex(-1), nvertices(0), extraedges(0), fvarbits(0), parent(-1), vchild(-1), #ifdef HBRSTITCH stitchEdges(0), #endif editOffset(-1), depth(0), hole(0), coarse(0), protect(0), collected(0), hasVertexEdits(0), initialized(0), destroyed(0)
426 Записывает в children.children значение 0
```

<a id="sym-1865606"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Initialize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 431 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Initialize(HbrMesh<T> * m,HbrFace<T> * _parent,int childindex,int fid,int _uindex,int nv,HbrVertex<T> ** vertices,int,int _depth)
```

AST · строки 431–546

```
432 Записывает в mesh значение m
433 Записывает в id значение fid
434 Записывает в uindex значение _uindex
435 Записывает в ptexindex значение -1
436 Записывает в nvertices значение nv
437 Записывает в extraedges значение 0
438 Записывает в children.children значение 0
439 Записывает в vchild значение -1
440 Записывает в fvarbits значение 0
441 Ветка препроцессора — #ifdef HBRSTITCH
442   Записывает в stitchEdges значение 0
444 Записывает в editOffset значение -1
445 Записывает в depth значение static_cast<unsigned char>(_depth)
446 Записывает в hole значение 0
447 Записывает в coarse значение 0
448 Записывает в protect значение 0
449 Записывает в collected значение 0
450 Записывает в hasVertexEdits значение 0
451 Записывает в initialized значение 1
452 Записывает в destroyed значение 0
454 Объявляет — int i;
455 Объявляет — const int fvarcount = mesh->GetFVarCount();
456 Объявляет — int fvarbitsSizePerEdge = ((fvarcount + 15) / 16);
458 Если (nv > 4)
463   Ветка препроцессора — #ifdef HBRSTITCH
464     Если (mesh->GetStitchCount())
465       Объявляет — const size_t buffersize = nv * (mesh->GetStitchCount() * sizeof(StitchEdge*));
466       Объявляет — char *buffer = (char *) malloc(buffersize);
467       Вызывает memset(buffer, 0, buffersize)
468       Записывает в stitchEdges значение (StitchEdge**) buffer
471   Если (fvarcount)
475     Объявляет — const size_t fvarbitsSize = nv * (fvarbitsSizePerEdge * sizeof(unsigned int));
476     Объявляет — char *buffer = (char*) malloc(fvarbitsSize);
477     Записывает в fvarbits значение (unsigned int*) buffer
482   Объявляет — const size_t edgesize = sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*);
483   Записывает в extraedges значение (char *) malloc(nv * edgesize)
484   Цикл — for (i = 0; i < nv; ++i)
485     Объявляет — HbrHalfedge<T>* edge = (HbrHalfedge<T>*)(extraedges + i * edgesize);
486     Операция — new (edge) HbrHalfedge<T>()
489 Иначе
493   Объявляет — char *buffer = ((char *) this + sizeof(*this));
494   Ветка препроцессора — #ifdef HBRSTITCH
495     Если (mesh->GetStitchCount())
496       Объявляет — const size_t buffersize = 4 * (mesh->GetStitchCount() * sizeof(StitchEdge*));
497       Вызывает memset(buffer, 0, buffersize)
498       Записывает в stitchEdges значение (StitchEdge**) buffer
499       Обновляет buffer операцией += с buffersize
502   Если (fvarcount)
503     Записывает в fvarbits значение (unsigned int*) buffer
508 Если (_parent)
509   Вызывает _parent->SetChild(childindex, this)
516 Объявляет — int next;
517 Объявляет — unsigned int *curfvarbits = fvarbits;
518 Объявляет — HbrHalfedge<T>* edge;
519 Объявляет — size_t edgesize;
520 Если (nv > 4)
521   Записывает в edge значение (HbrHalfedge<T>*)(extraedges)
522   Записывает в edgesize значение sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*)
523 Иначе
524   Записывает в edge значение edges
525   Записывает в edgesize значение sizeof(HbrHalfedge<T>)
527 Цикл — for (i = 0, next = 1; i < nv; ++i, ++next)
528   Если (next == nv)
528     Записывает в next значение 0
529   Объявляет — HbrHalfedge<T>* opposite = vertices[next]->GetEdge(vertices[i]->GetID());
530   Вызывает edge->Initialize(opposite, i, vertices[i], curfvarbits, this)
531   Если (opposite)
531     Вызывает opposite->SetOpposite(edge)
532   Если (fvarbits)
533     Записывает в curfvarbits значение curfvarbits + fvarbitsSizePerEdge
535   Записывает в edge значение (HbrHalfedge<T>*)((char *) edge + edgesize)
537 Если (nv > 4)
538   Записывает в edge значение (HbrHalfedge<T>*)(extraedges)
539 Иначе
540   Записывает в edge значение edges
542 Цикл — for (i = 0; i < nv; ++i)
543   Вызывает vertices[i]->AddIncidentEdge(edge)
544   Записывает в edge значение (HbrHalfedge<T>*)((char *) edge + edgesize)
```

<a id="sym-1865607"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::~HbrFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 549 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::~HbrFace()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 549–551

```
550 Вызывает Destroy()
```

<a id="sym-1865608"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Destroy

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 555 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Destroy()
```

AST с фрагментами · строки 555–697

```
556 Если (initialized && !destroyed)
557   Объявляет — int i;
558   Ветка препроцессора — #ifdef HBRSTITCH
559     Объявляет — const int stitchCount = mesh->GetStitchCount();
563   Если (children.children)
564     Объявляет — int nchildren = mesh->GetSubdivision()->GetFaceChildrenCount(nvertices);
565     Если (nchildren > 4)
566       Цикл — for (i = 0; i < nchildren; ++i)
567         Если (children.extrachildren[i])
568           Записывает в children.extrachildren[i]->parent значение -1
569           Записывает в children.extrachildren[i] значение 0
572       Операция — delete[] children.extrachildren
573       Записывает в children.extrachildren значение 0
574     Иначе
575       Цикл — for (i = 0; i < nchildren; ++i)
576         Если ((*children.children)[i])
577           Записывает в (*children.children)[i]->parent значение -1
578           Записывает в (*children.children)[i] значение 0
581       Вызывает mesh->DeleteFaceChildren(children.children)
582       Записывает в children.children значение 0
592   Объявляет — HbrHalfedge<T>* edge;
593   Объявляет — size_t edgesize;
594   Если (nvertices > 4)
595     Записывает в edge значение (HbrHalfedge<T>*)(extraedges)
596     Записывает в edgesize значение sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*)
597   Иначе
598     Записывает в edge значение edges
599     Записывает в edgesize значение sizeof(HbrHalfedge<T>)
601   Цикл — for (i = 0; i < nvertices; ++i)
602     Ветка препроцессора — #ifdef HBRSTITCH
603       Вызывает edge->DestroyStitchEdges(stitchCount)
605     Объявляет — HbrVertex<T>* vertex = mesh->GetVertex(edge->GetOrgVertexID());
606     Если (fvarbits)
607       Объявляет — HbrFVarData<T>& fvt = vertex->GetFVarData(this);
608       Если (fvt.GetFaceID() == GetID())
609         Вызывает fvt.SetFaceID(-1)
612     Вызывает vertex->RemoveIncidentEdge(edge)
613     Вызывает vertex->UnGuaranteeNeighbors()
614     Записывает в edge значение (HbrHalfedge<T>*)((char *) edge + edgesize)
616   Если (extraedges)
617     Записывает в edge значение (HbrHalfedge<T>*)(extraedges)
618     Цикл — for (i = 0; i < nvertices; ++i)
619       Операция — edge->~HbrHalfedge<T>()
620       Записывает в edge значение (HbrHalfedge<T>*)((char *) edge + edgesize)
622     Вызывает free(extraedges)
623     Записывает в extraedges значение 0
627   Объявляет — HbrFace<T> *parentFace = GetParent();
628   Если (parentFace)
629     Объявляет — bool parentHasOtherKids = false;
630     Объявляет — int nchildren = mesh->GetSubdivision()->GetFaceChildrenCount(parentFace->nvertices);
631     Если (nchildren > 4)
632       Цикл — for (i = 0; i < nchildren; ++i)
633         Если (parentFace->children.extrachildren[i] == this)
634           Записывает в parentFace->children.extrachildren[i] значение 0
635         Иначе
635           Если (parentFace->children.extrachildren[i])
635             Записывает в parentHasOtherKids значение true
639       Если (!parentHasOtherKids)
640         Операция — delete[] parentFace->children.extrachildren
641         Записывает в parentFace->children.extrachildren значение 0
642         Если (parentFace->GarbageCollectable())
643           Вызывает mesh->DeleteFace(parentFace)
646     Иначе
647       Цикл — for (i = 0; i < nchildren; ++i)
648         Если ((*parentFace->children.children)[i] == this)
649           Записывает в (*parentFace->children.children)[i] значение 0
650         Иначе
650           Если ((*parentFace->children.children)[i])
650             Записывает в parentHasOtherKids значение true
654       Если (!parentHasOtherKids)
655         Вызывает mesh->DeleteFaceChildren(parentFace->children.children)
656         Записывает в parentFace->children.children значение 0
657         Если (parentFace->GarbageCollectable())
658           Вызывает mesh->DeleteFace(parentFace)
662     Записывает в parent значение -1
666   Если (vchild != -1)
667     Объявляет — HbrVertex<T> *vchildVert = mesh->GetVertex(vchild);
668     Вызывает vchildVert->SetParent(static_cast<HbrFace*>(0))
669     Записывает в vchild значение -1
672   Если (nvertices > 4 && fvarbits)
673     Вызывает free(fvarbits)
674     Ветка препроцессора — #ifdef HBRSTITCH
675       Если (stitchEdges)
676         Вызывает free(stitchEdges)
680   Записывает в fvarbits значение 0
681   Ветка препроцессора — #ifdef HBRSTITCH
682     Записывает в stitchEdges значение 0
687   Если (nvertices <= 4)
688     Цикл — for (i = 0; i < nvertices; ++i)
689       Вызывает edges[i].Clear()
692   Записывает в nvertices значение 0
693   Записывает в initialized значение 0
694   Записывает в mesh значение 0
695   Записывает в destroyed значение 1
```

<a id="sym-1865609"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 701 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetEdge(int index) const
```

AST · строки 701–709

```
702 Вызывает assert(index >= 0 && index < nvertices)
703 Если (nvertices > 4)
704   Объявляет — const size_t edgesize = sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*);
705   Возвращает (HbrHalfedge<T>*)(extraedges + index * edgesize)
706 Иначе
707   Возвращает const_cast<HbrHalfedge<T>*>(edges + index)
```

<a id="sym-1865610"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 713 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetVertex(int index) const
```

AST · строки 713–723

```
714 Вызывает assert(index >= 0 && index < nvertices)
715 Если (nvertices > 4)
716   Объявляет — const size_t edgesize = sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*);
717   Объявляет — HbrHalfedge<T>* edge = (HbrHalfedge<T>*)(extraedges + index * edgesize);
719   Возвращает mesh->GetVertex(edge->GetOrgVertexID())
720 Иначе
721   Возвращает mesh->GetVertex(edges[index].GetOrgVertexID())
```

<a id="sym-1865611"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetVertexID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 727 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetVertexID(int index) const
```

AST · строки 727–737

```
728 Вызывает assert(index >= 0 && index < nvertices)
729 Если (nvertices > 4)
730   Объявляет — const size_t edgesize = sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*);
731   Объявляет — HbrHalfedge<T>* edge = (HbrHalfedge<T>*)(extraedges + index * edgesize);
733   Возвращает edge->GetOrgVertexID()
734 Иначе
735   Возвращает edges[index].GetOrgVertexID()
```

<a id="sym-1865612"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 741 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetChild(int index,HbrFace<T> * face)
```

AST с фрагментами · строки 741–765

```
742 Вызывает assert(id != -1)
743 Объявляет — int nchildren = mesh->GetSubdivision()->GetFaceChildrenCount(nvertices);
745 Если (!children.children)
746   Объявляет — int i;
747   Если (nchildren > 4)
748     Записывает в children.extrachildren значение new HbrFace<T>
749     Цикл — for (i = 0; i < nchildren; ++i)
750       Записывает в children.extrachildren[i] значение 0
752   Иначе
753     Записывает в children.children значение mesh->NewFaceChildren()
754     Цикл — for (i = 0; i < nchildren; ++i)
755       Записывает в (*children.children)[i] значение 0
759 Если (nchildren > 4)
760   Записывает в children.extrachildren[index] значение face
761 Иначе
762   Записывает в (*children.children)[index] значение face
764 Записывает в face->parent значение this->id
```

<a id="sym-1865613"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 769 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Subdivide()
```

AST · строки 769–775

```
770 Если (vchild != -1)
770   Возвращает mesh->GetVertex(vchild)
771 Объявляет — HbrVertex<T>* vchildVert = mesh->GetSubdivision()->Subdivide(mesh, this);
772 Записывает в vchild значение vchildVert->GetID()
773 Вызывает vchildVert->SetParent(this)
774 Возвращает vchildVert
```

<a id="sym-1865614"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 779 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Refine()
```

AST · строки 779–781

```
780 Вызывает mesh->GetSubdivision()->Refine(mesh, this)
```

<a id="sym-1865615"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Unrefine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 785 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::Unrefine()
```

AST · строки 785–804

```
788 Если (children.children)
789   Объявляет — int nchildren = mesh->GetSubdivision()->GetFaceChildrenCount(nvertices);
790   Если (nchildren > 4)
791     Цикл — for (int i = 0; i < nchildren; ++i)
792       Если (children.extrachildren[i])
792         Вызывает mesh->DeleteFace(children.extrachildren[i])
794     Операция — delete[] children.extrachildren
795     Записывает в children.extrachildren значение 0
796   Иначе
797     Цикл — for (int i = 0; i < nchildren; ++i)
798       Если ((*children.children)[i])
798         Вызывает mesh->DeleteFace((*children.children)[i])
800     Вызывает mesh->DeleteFaceChildren(children.children)
801     Записывает в children.children значение 0
```

<a id="sym-1865616"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 808 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::HasLimit()
```

AST · строки 808–810

```
809 Возвращает mesh->GetSubdivision()->HasLimit(mesh, this)
```

<a id="sym-1865617"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetMemStats

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 814 · function

```
unsigned long OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetMemStats() const
```

Возвращает результат sizeof с аргументами HbrFace<T>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 814–816

```
815 Возвращает sizeof(HbrFace<T>)
```

<a id="sym-1865618"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::MarkUsage

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 820 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::MarkUsage()
```

AST · строки 820–861

```
827 Объявляет — HbrVertex<T>* v;
828 Объявляет — HbrHalfedge<T>* e, *ee, *eee, *start;
829 Объявляет — size_t edgesize, eedgesize;
830 Если (nvertices > 4)
831   Записывает в e значение (HbrHalfedge<T>*)(extraedges)
832   Записывает в edgesize значение sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*)
833 Иначе
834   Записывает в e значение edges
835   Записывает в edgesize значение sizeof(HbrHalfedge<T>)
837 Цикл — for (int i = 0; i < nvertices; ++i)
838   Записывает в v значение mesh->GetVertex(e->GetOrgVertexID())
839   Вызывает v->GuaranteeNeighbors()
840   Записывает в start значение v->GetIncidentEdge()
841   Записывает в ee значение start
842   Тело цикла — do
843     Объявляет — HbrFace<T>* f = ee->GetLeftFace();
844     Объявляет — int nv = f->GetNumVertices();
845     Если (nv > 4)
846       Записывает в eee значение (HbrHalfedge<T>*)(f->extraedges)
847       Записывает в eedgesize значение sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*)
848     Иначе
849       Записывает в eee значение f->edges
850       Записывает в eedgesize значение sizeof(HbrHalfedge<T>)
852     Цикл — for (int j = 0; j < nv; ++j)
853       Вызывает mesh->GetVertex(eee->GetOrgVertexID())->IncrementUsage()
854       Записывает в eee значение (HbrHalfedge<T>*)((char *) eee + eedgesize)
856     Записывает в ee значение v->GetNextEdge(ee)
857     Если (ee == start)
857       Выходит из ближайшего цикла или switch — break;
842   Условие продолжения — (ee)
859   Записывает в e значение (HbrHalfedge<T>*)((char *) e + edgesize)
```

<a id="sym-1865619"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::ClearUsage

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 865 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::ClearUsage()
```

AST · строки 865–907

```
866 Объявляет — bool gc = false;
868 Объявляет — HbrVertex<T>* v, *vv;
869 Объявляет — HbrHalfedge<T>* e, *ee, *eee, *start;
870 Объявляет — size_t edgesize, eedgesize;
871 Если (nvertices > 4)
872   Записывает в e значение (HbrHalfedge<T>*)(extraedges)
873   Записывает в edgesize значение sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*)
874 Иначе
875   Записывает в e значение edges
876   Записывает в edgesize значение sizeof(HbrHalfedge<T>)
878 Цикл — for (int i = 0; i < nvertices; ++i)
879   Записывает в v значение mesh->GetVertex(e->GetOrgVertexID())
880   Записывает в start значение v->GetIncidentEdge()
881   Записывает в ee значение start
882   Тело цикла — do
883     Объявляет — HbrFace<T>* f = ee->GetLeftFace();
884     Объявляет — int nv = f->GetNumVertices();
885     Если (nv > 4)
886       Записывает в eee значение (HbrHalfedge<T>*)(f->extraedges)
887       Записывает в eedgesize значение sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*)
888     Иначе
889       Записывает в eee значение f->edges
890       Записывает в eedgesize значение sizeof(HbrHalfedge<T>)
892     Цикл — for (int j = 0; j < nv; ++j)
893       Объявляет — HbrVertex<T>* vert = mesh->GetVertex(eee->GetOrgVertexID());
894       Вызывает vert->DecrementUsage()
895       Если (!vert->IsUsed())
896         Вызывает mesh->AddGarbageCollectableVertex(vert)
897         Записывает в gc значение true
899       Записывает в eee значение (HbrHalfedge<T>*)((char *) eee + eedgesize)
901     Записывает в ee значение v->GetNextEdge(ee)
902     Если (ee == start)
902       Выходит из ближайшего цикла или switch — break;
882   Условие продолжения — (ee)
904   Записывает в e значение (HbrHalfedge<T>*)((char *) e + edgesize)
906 Если (gc)
906   Вызывает mesh->GarbageCollect()
```

<a id="sym-1865620"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GarbageCollectable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 911 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GarbageCollectable() const
```

AST · строки 911–922

```
912 Если (children.children || protect)
912   Возвращает false
913 Цикл — for (int i = 0; i < nvertices; ++i)
914   Объявляет — HbrHalfedge<T>* edge = GetEdge(i);
915   Объявляет — HbrVertex<T>* vertex = edge->GetOrgVertex(mesh);
916   Если (vertex->IsUsed())
916     Возвращает false
917   Если (!GetParent() && vertex->EdgeRemovalWillMakeSingular(edge))
918     Возвращает false
921 Возвращает true
```

<a id="sym-1865621"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetHierarchicalEdits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 926 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::SetHierarchicalEdits(HbrHierarchicalEdit<T> ** edits)
```

AST · строки 926–937

```
927 Объявляет — HbrHierarchicalEdit<T>** faceedits = edits;
928 Объявляет — HbrHierarchicalEdit<T>** baseedit = mesh->GetHierarchicalEditsAtOffset(0);
929 Записывает в editOffset значение int(faceedits - baseedit)
932 Цикл с условием — while (HbrHierarchicalEdit<T>* edit = *faceedits)
933   Если (!edit->IsRelevantToFace(this))
933     Выходит из ближайшего цикла или switch — break;
934   Вызывает edit->ApplyEditToFace(this)
935   Операция — faceedits++
```

<a id="sym-1865622"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetSupportingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 941 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFace::GetSupportingVertices(std::vector<int> & support)
```

AST · строки 941–982

```
942 Вызывает support.reserve(16)
943 Объявляет — HbrVertex<T>* v;
944 Объявляет — HbrHalfedge<T>* e, *ee, *eee, *start;
945 Объявляет — size_t edgesize, eedgesize;
946 Если (nvertices > 4)
947   Записывает в e значение (HbrHalfedge<T>*)(extraedges)
948   Записывает в edgesize значение sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*)
949 Иначе
950   Записывает в e значение edges
951   Записывает в edgesize значение sizeof(HbrHalfedge<T>)
953 Цикл — for (int i = 0; i < nvertices; ++i)
954   Записывает в v значение mesh->GetVertex(e->GetOrgVertexID())
955   Вызывает v->GuaranteeNeighbors()
956   Записывает в start значение v->GetIncidentEdge()
957   Записывает в ee значение start
958   Тело цикла — do
959     Объявляет — HbrFace<T>* f = ee->GetLeftFace();
960     Объявляет — int nv = f->GetNumVertices();
961     Если (nv > 4)
962       Записывает в eee значение (HbrHalfedge<T>*)(f->extraedges)
963       Записывает в eedgesize значение sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*)
964     Иначе
965       Записывает в eee значение f->edges
966       Записывает в eedgesize значение sizeof(HbrHalfedge<T>)
968     Цикл — for (int j = 0; j < nv; ++j)
969       Объявляет — int id = eee->GetOrgVertexID();
970       Объявляет — std::vector<int>::iterator vi = std::lower_bound(support.begin(), support.end(), id);
972       Если (vi == support.end() || *vi != id)
973         Вызывает support.insert(vi, id)
975       Записывает в eee значение (HbrHalfedge<T>*)((char *) eee + eedgesize)
977     Записывает в ee значение v->GetNextEdge(ee)
978     Если (ee == start)
978       Выходит из ближайшего цикла или switch — break;
958   Условие продолжения — (ee)
980   Записывает в e значение (HbrHalfedge<T>*)((char *) e + edgesize)
```

<a id="sym-1865623"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 985 · function

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrFace<T> & face)
```

Границы Ctags · строки 985–998

```
986 Операция — out << "face " << face.GetID() << ", " << face.GetNumVertices() << " vertices ("
987 Цикл — for (int i = 0; i < face.GetNumVertices(); ++i)
988   Объявляет — HbrHalfedge<T>* e = face.GetEdge(i);
989   Операция — out << *(e->GetOrgVertex())
990   Если (e->IsBoundary())
991     Операция — out << " -/-> "
992   Иначе
993     Операция — out << " ---> "
996 Операция — out << ")"
997 Возвращает out
```

<a id="sym-1865624"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceOperator::operator () 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 1003 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceOperator::operator () (HbrFace<T> & face)
```

Явное объявление · строки 1003–1003

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1865625"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceOperator::~HbrFaceOperator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/face.h, строка 1004 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceOperator::~HbrFaceOperator()
```

AST · строки 1004–1004

```
1004 Пустое тело функции.
```

<a id="sym-1865626"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 21 · function

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrFaceEdit<T> & path)
```

Границы Ctags · строки 21–27

```
22 Операция — out << "face path = (" << path.faceid << ' '
23 Цикл — for (int i = 0; i < path.nsubfaces; ++i)
24   Операция — out << static_cast<int>(path.subfaces[i]) << ' '
26 Возвращает out << ")"
```

<a id="sym-1865627"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::HbrFaceEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 34 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::HbrFaceEdit(int _faceid,int _nsubfaces,unsigned char * _subfaces,int _index,int _width,typename HbrHierarchicalEdit<T>::Operation _op,float * _edit)
```

AST · строки 34–38

```
35 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), index(_index), width(_width), op(_op)
36 Записывает в edit значение new float[width]
37 Вызывает memcpy(edit, _edit, width * sizeof(float))
```

<a id="sym-1865628"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::HbrFaceEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 40 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::HbrFaceEdit(int _faceid,int _nsubfaces,int * _subfaces,int _index,int _width,typename HbrHierarchicalEdit<T>::Operation _op,float * _edit)
```

AST · строки 40–44

```
41 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), index(_index), width(_width), op(_op)
42 Записывает в edit значение new float[width]
43 Вызывает memcpy(edit, _edit, width * sizeof(float))
```

<a id="sym-1865629"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::HbrFaceEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 47 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::HbrFaceEdit(int _faceid,int _nsubfaces,unsigned char * _subfaces,int _index,int _width,typename HbrHierarchicalEdit<T>::Operation _op,RtToken _edit)
```

AST · строки 47–52

```
48 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), index(_index), width(_width), op(_op)
49 Записывает в edit значение new float[width]
50 Объявляет — RtString* sedit = (RtString*) edit;
51 Записывает в *sedit значение _edit
```

<a id="sym-1865630"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::HbrFaceEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 54 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::HbrFaceEdit(int _faceid,int _nsubfaces,int * _subfaces,int _index,int _width,typename HbrHierarchicalEdit<T>::Operation _op,RtToken _edit)
```

AST · строки 54–59

```
55 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), index(_index), width(_width), op(_op)
56 Записывает в edit значение new float[width]
57 Объявляет — RtString* sedit = (RtString*) edit;
58 Записывает в *sedit значение _edit
```

<a id="sym-1865631"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::~HbrFaceEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 62 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::~HbrFaceEdit()
```

AST · строки 62–64

```
63 Операция — delete[] edit
```

<a id="sym-1865632"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::GetIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 69 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::GetIndex() const
```

AST · строки 69–69

```
69 Возвращает index
```

<a id="sym-1865633"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::GetWidth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 72 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::GetWidth() const
```

AST · строки 72–72

```
72 Возвращает width
```

<a id="sym-1865634"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::GetEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 75 · function

```
const float * OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::GetEdit() const
```

AST · строки 75–75

```
75 Возвращает edit
```

<a id="sym-1865635"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::GetOperation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 78 · function

```
HbrHierarchicalEdit<T>::Operation OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::GetOperation() const
```

AST · строки 78–78

```
78 Возвращает op
```

<a id="sym-1865636"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::ApplyEditToFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/faceEdit.h, строка 80 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFaceEdit::ApplyEditToFace(HbrFace<T> * face)
```

AST · строки 80–93

```
81 Если (HbrHierarchicalEdit<T>::GetNSubfaces() == face->GetDepth())
83   Объявляет — int oldUniformIndex = face->GetUniformIndex();
86   Если (face->GetDepth() > 0)
87     Вызывает face->SetUniformIndex(face->GetMesh()->NewUniformIndex())
91   Вызывает face->GetVertex(0)->GetData().ApplyFaceEdit(oldUniformIndex, face->GetUniformIndex(), *const_cast<const HbrFaceEdit<T>*>(this))
```

<a id="sym-1865637"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::HbrFVarData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 29 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::HbrFVarData()
```

AST · строки 29–31

```
30 Инициализирует — : faceid(0), initialized(0)
30 Пустое тело функции.
```

<a id="sym-1865638"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::~HbrFVarData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 33 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::~HbrFVarData()
```

Передаёт управление Uninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–35

```
34 Вызывает Uninitialize()
```

<a id="sym-1865639"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::HbrFVarData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 37 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::HbrFVarData(const HbrFVarData &)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1865640"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::SetFaceID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 42 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::SetFaceID(int id)
```

Выполняет присваивание faceid из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–44

```
43 Записывает в faceid значение id
```

<a id="sym-1865641"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::GetFaceID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 47 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::GetFaceID() const
```

AST · строки 47–49

```
48 Возвращает faceid
```

<a id="sym-1865642"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::Uninitialize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 52 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::Uninitialize()
```

AST · строки 52–55

```
53 Записывает в initialized значение 0
54 Записывает в faceid значение 0
```

<a id="sym-1865643"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::IsInitialized

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 58 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::IsInitialized() const
```

AST · строки 58–60

```
59 Возвращает initialized
```

<a id="sym-1865644"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::SetInitialized

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 63 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::SetInitialized()
```

Выполняет присваивание initialized из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–65

```
64 Записывает в initialized значение 1
```

<a id="sym-1865645"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::GetData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 68 · function

```
float * OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::GetData(int item)
```

AST · строки 68–68

```
68 Возвращает data + item
```

<a id="sym-1865646"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::Clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 71 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::Clear(int startindex,int width)
```

AST · строки 71–73

```
72 Вызывает memset(data + startindex, 0, width * sizeof(float))
```

<a id="sym-1865647"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::ClearAll

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 76 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::ClearAll(int width)
```

AST · строки 76–79

```
77 Записывает в initialized значение 1
78 Вызывает memset(data, 0, width * sizeof(float))
```

<a id="sym-1865648"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::SetWithWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 83 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::SetWithWeight(const HbrFVarData & fvvi,int startindex,int width,float weight)
```

AST · строки 83–89

```
84 Объявляет — float *dst = data + startindex;
85 Объявляет — const float *src = fvvi.data + startindex;
86 Цикл — for (int i = 0; i < width; ++i)
87   Записывает в *dst++ значение weight * *src++
```

<a id="sym-1865649"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::AddWithWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 93 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::AddWithWeight(const HbrFVarData & fvvi,int startindex,int width,float weight)
```

AST · строки 93–99

```
94 Объявляет — float *dst = data + startindex;
95 Объявляет — const float *src = fvvi.data + startindex;
96 Цикл — for (int i = 0; i < width; ++i)
97   Обновляет *dst++ операцией += с weight * *src++
```

<a id="sym-1865650"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::AddWithWeightAll

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 103 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::AddWithWeightAll(const HbrFVarData & fvvi,int width,float weight)
```

AST · строки 103–109

```
104 Объявляет — float *dst = data;
105 Объявляет — const float *src = fvvi.data;
106 Цикл — for (int i = 0; i < width; ++i)
107   Обновляет *dst++ операцией += с weight * *src++
```

<a id="sym-1865651"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::CompareAll

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 113 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::CompareAll(int width,const float * values,float tolerance=0.0f) const
```

AST · строки 113–119

```
114 Если (!initialized)
114   Возвращает false
115 Цикл — for (int i = 0; i < width; ++i)
116   Если (fabsf(values[i] - data[i]) > tolerance)
116     Возвращает false
118 Возвращает true
```

<a id="sym-1865652"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::SetAllData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 122 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::SetAllData(int width,const float * values)
```

AST · строки 122–125

```
123 Записывает в initialized значение 1
124 Вызывает memcpy(data, values, width * sizeof(float))
```

<a id="sym-1865653"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::Compare

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 129 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::Compare(const HbrFVarData & fvvi,int startindex,int width,float tolerance=0.0f) const
```

AST · строки 129–134

```
130 Цикл — for (int i = 0; i < width; ++i)
131   Если (fabsf(data[startindex + i] - fvvi.data[startindex + i]) > tolerance)
131     Возвращает false
133 Возвращает true
```

<a id="sym-1865654"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::ApplyFVarEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 137 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::ApplyFVarEdit(const HbrFVarEdit<T> & edit)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865655)

Комментарий исходника

```
Modify the data of the item with an edit
```

<a id="sym-1865655"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::ApplyFVarEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarData.h, строка 159 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarData::ApplyFVarEdit(const HbrFVarEdit<T> & edit)
```

AST · строки 159–175

```
160 Объявляет — float *dst = data + edit.GetIndex() + edit.GetOffset();
161 Объявляет — const float *src = edit.GetEdit();
162 Цикл — for (int i = 0; i < edit.GetWidth(); ++i)
163   Выбор ветви — switch(edit.GetOperation())
164     Ветка HbrVertexEdit<T>::Set
165       Записывает в *dst++ значение *src++
166       Выходит из ближайшего цикла или switch — break;
167     Ветка HbrVertexEdit<T>::Add
168       Обновляет *dst++ операцией += с *src++
169       Выходит из ближайшего цикла или switch — break;
170     Ветка HbrVertexEdit<T>::Subtract
171       Обновляет *dst++ операцией -= с *src++
174 Записывает в initialized значение 1
```

<a id="sym-1865656"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 22 · function

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrFVarEdit<T> & path)
```

Границы Ctags · строки 22–28

```
23 Операция — out << "vertex path = (" << path.faceid << ' '
24 Цикл — for (int i = 0; i < path.nsubfaces; ++i)
25   Операция — out << static_cast<int>(path.subfaces[i]) << ' '
27 Возвращает out << static_cast<int>(path.vertexid) << "), edit = (" << path.edit[0] << ',' << path.edit[1] << ',' << path.edit[2] << ')'
```

<a id="sym-1865657"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::HbrFVarEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 35 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::HbrFVarEdit(int _faceid,int _nsubfaces,unsigned char * _subfaces,unsigned char _vertexid,int _index,int _width,int _offset,typename HbrHierarchicalEdit<T>::Operation _op,float * _edit)
```

AST · строки 35–39

```
36 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), vertexid(_vertexid), index(_index), width(_width), offset(_offset), op(_op)
37 Записывает в edit значение new float[width]
38 Вызывает memcpy(edit, _edit, width * sizeof(float))
```

<a id="sym-1865658"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::HbrFVarEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 41 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::HbrFVarEdit(int _faceid,int _nsubfaces,int * _subfaces,int _vertexid,int _index,int _width,int _offset,typename HbrHierarchicalEdit<T>::Operation _op,float * _edit)
```

AST · строки 41–45

```
42 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces), vertexid(_vertexid), index(_index), width(_width), offset(_offset), op(_op)
43 Записывает в edit значение new float[width]
44 Вызывает memcpy(edit, _edit, width * sizeof(float))
```

<a id="sym-1865659"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::~HbrFVarEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 47 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::~HbrFVarEdit()
```

AST · строки 47–49

```
48 Операция — delete[] edit
```

<a id="sym-1865660"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetVertexID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 52 · function

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetVertexID() const
```

AST · строки 52–52

```
52 Возвращает vertexid
```

<a id="sym-1865661"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 57 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetIndex() const
```

AST · строки 57–57

```
57 Возвращает index
```

<a id="sym-1865662"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetWidth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 60 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetWidth() const
```

AST · строки 60–60

```
60 Возвращает width
```

<a id="sym-1865663"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetOffset

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 63 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetOffset() const
```

AST · строки 63–63

```
63 Возвращает offset
```

<a id="sym-1865664"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 66 · function

```
const float * OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetEdit() const
```

AST · строки 66–66

```
66 Возвращает edit
```

<a id="sym-1865665"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetOperation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 69 · function

```
HbrHierarchicalEdit<T>::Operation OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::GetOperation() const
```

AST · строки 69–69

```
69 Возвращает op
```

<a id="sym-1865666"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::ApplyEditToFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/fvarEdit.h, строка 71 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrFVarEdit::ApplyEditToFace(HbrFace<T> * face)
```

AST · строки 71–87

```
72 Если (HbrHierarchicalEdit<T>::GetNSubfaces() == face->GetDepth())
77   Объявляет — HbrFVarData<T> &fvt = face->GetVertex(vertexid)->GetFVarData(face);
78   Если (fvt.GetFaceID() != face->GetID())
80     Объявляет — HbrFVarData<T> &newfvt = face->GetVertex(vertexid)->NewFVarData(face);
81     Вызывает newfvt.SetAllData(face->GetMesh()->GetTotalFVarWidth(), fvt.GetData(0))
82     Вызывает newfvt.ApplyFVarEdit(*const_cast<const HbrFVarEdit<T>*>(this))
83   Иначе
84     Вызывает fvt.ApplyFVarEdit(*const_cast<const HbrFVarEdit<T>*>(this))
```

<a id="sym-1865667"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 32 · prototype

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrHalfedge<T> & edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865735)

<a id="sym-1865668"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::HbrHalfedge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 37 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::HbrHalfedge()
```

AST · строки 37–43

```
37 Инициализирует — : opposite(0), incidentVertex(-1), vchild(-1), sharpness(0.0f) #ifdef HBRSTITCH , stitchccw(1), raystitchccw(1) #endif , coarse(1)
42 Пустое тело функции.
```

<a id="sym-1865669"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::HbrHalfedge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 45 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::HbrHalfedge(const HbrHalfedge &)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1865670"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::~HbrHalfedge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 47 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::~HbrHalfedge()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865728)

<a id="sym-1865671"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 49 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Clear()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865729)

<a id="sym-1865672"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Initialize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 53 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Initialize(HbrHalfedge<T> * opposite,int index,HbrVertex<T> * origin,unsigned int * fvarbits,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865727)

Комментарий исходника

```
Finish the initialization of the halfedge. Should only be
called by HbrFace
```

<a id="sym-1865673"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetOpposite

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 57 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetOpposite() const
```

AST · строки 57–57

```
57 Возвращает opposite
```

<a id="sym-1865674"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetOpposite

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 60 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetOpposite(HbrHalfedge<T> * opposite)
```

AST · строки 60–60

```
60 Записывает в this->opposite значение opposite
60 Записывает в sharpness значение opposite->sharpness
```

<a id="sym-1865675"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetNext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 63 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetNext() const
```

AST · строки 63–78

```
64 Если (m_index == 4)
65   Объявляет — const size_t edgesize = sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*);
66   Если (lastedge)
67     Возвращает (HbrHalfedge<T>*) ((char*) this - (GetFace()->GetNumVertices() - 1) * edgesize)
68   Иначе
69     Возвращает (HbrHalfedge<T>*) ((char*) this + edgesize)
71 Иначе
72   Если (lastedge)
73     Возвращает (HbrHalfedge<T>*) ((char*) this - (m_index) * sizeof(HbrHalfedge<T>))
74   Иначе
75     Возвращает (HbrHalfedge<T>*) ((char*) this + sizeof(HbrHalfedge<T>))
```

<a id="sym-1865676"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetPrev

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 81 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetPrev() const
```

AST · строки 81–90

```
82 Объявляет — const size_t edgesize = (m_index == 4) ? (sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*)) : sizeof(HbrHalfedge<T>);
85 Если (firstedge)
86   Возвращает (HbrHalfedge<T>*) ((char*) this + (GetFace()->GetNumVertices() - 1) * edgesize)
87 Иначе
88   Возвращает (HbrHalfedge<T>*) ((char*) this - edgesize)
```

<a id="sym-1865677"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 93 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetVertex() const
```

AST · строки 93–95

```
94 Возвращает GetMesh()->GetVertex(incidentVertex)
```

<a id="sym-1865678"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 98 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetVertex(HbrMesh<T> * mesh) const
```

Возвращает результат mesh->GetVertex с аргументами incidentVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает mesh->GetVertex(incidentVertex)
```

<a id="sym-1865679"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetVertexID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 103 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetVertexID() const
```

AST · строки 103–105

```
104 Возвращает incidentVertex
```

<a id="sym-1865680"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetOrgVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 108 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetOrgVertex() const
```

Возвращает результат GetVertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–110

```
109 Возвращает GetVertex()
```

<a id="sym-1865681"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetOrgVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 113 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetOrgVertex(HbrMesh<T> * mesh) const
```

Возвращает результат GetVertex с аргументами mesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает GetVertex(mesh)
```

<a id="sym-1865682"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetOrgVertexID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 118 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetOrgVertexID() const
```

AST · строки 118–120

```
119 Возвращает incidentVertex
```

<a id="sym-1865683"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetOrgVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 123 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetOrgVertex(HbrVertex<T> * v)
```

AST · строки 123–123

```
123 Записывает в incidentVertex значение v->GetID()
```

<a id="sym-1865684"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetDestVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 126 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetDestVertex() const
```

AST · строки 126–126

```
126 Возвращает GetNext()->GetOrgVertex()
```

<a id="sym-1865685"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetDestVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 129 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetDestVertex(HbrMesh<T> * mesh) const
```

AST · строки 129–129

```
129 Возвращает GetNext()->GetOrgVertex(mesh)
```

<a id="sym-1865686"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetDestVertexID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 132 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetDestVertexID() const
```

AST · строки 132–132

```
132 Возвращает GetNext()->GetOrgVertexID()
```

<a id="sym-1865687"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 135 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetFace() const
```

AST · строки 135–143

```
136 Если (m_index == 4)
138   Возвращает *(HbrFace<T>**)((char *) this + sizeof(HbrHalfedge<T>))
139 Иначе
140   Возвращает (HbrFace<T>*) ((char*) this - (m_index) * sizeof(HbrHalfedge<T>) - offsetof(HbrFace<T>, edges))
```

<a id="sym-1865688"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 146 · function

```
HbrMesh<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetMesh() const
```

AST · строки 146–146

```
146 Возвращает GetFace()->GetMesh()
```

<a id="sym-1865689"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetRightFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 149 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetRightFace() const
```

AST · строки 149–149

```
149 Возвращает opposite ? opposite->GetLeftFace() : NULL
```

<a id="sym-1865690"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetLeftFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 152 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetLeftFace() const
```

Возвращает результат GetFace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает GetFace()
```

<a id="sym-1865691"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 155 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsBoundary() const
```

Результат определяет оператор == для левого операнда opposite и правого операнда 0.

AST · строки 155–155

```
155 Возвращает opposite == 0
```

<a id="sym-1865692"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetFVarInfiniteSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 158 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetFVarInfiniteSharp(int datum,bool infsharp)
```

AST · строки 158–165

```
159 Объявляет — int intindex = datum >> 4;
160 Объявляет — unsigned int bits = infsharp << ((datum & 15) * 2);
161 Обновляет getFVarInfSharp()[intindex] операцией |= с bits
162 Если (opposite)
163   Обновляет opposite->getFVarInfSharp()[intindex] операцией |= с bits
```

<a id="sym-1865693"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::CopyFVarInfiniteSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 168 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::CopyFVarInfiniteSharpness(HbrHalfedge<T> * edge)
```

AST · строки 168–180

```
169 Объявляет — unsigned int *fvarinfsharp = getFVarInfSharp();
170 Если (fvarinfsharp)
171   Объявляет — const int fvarcount = GetMesh()->GetFVarCount();
172   Объявляет — int fvarbitsSizePerEdge = ((fvarcount + 15) / 16);
174   Если (edge->IsSharp(true))
175     Вызывает memset(fvarinfsharp, 0x55555555, fvarbitsSizePerEdge * sizeof(unsigned int))
176   Иначе
177     Вызывает memcpy(fvarinfsharp, edge->getFVarInfSharp(), fvarbitsSizePerEdge * sizeof(unsigned int))
```

<a id="sym-1865694"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetFVarInfiniteSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 184 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetFVarInfiniteSharp(int datum)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865732)

Комментарий исходника

```
Returns whether the edge is infinitely sharp in facevarying for
a particular facevarying datum
```

<a id="sym-1865695"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsFVarInfiniteSharpAnywhere

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 188 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsFVarInfiniteSharpAnywhere()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865733)

Комментарий исходника

```
Returns whether the edge is infinitely sharp in any facevarying
datum
```

<a id="sym-1865696"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetFVarSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 191 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetFVarSharpness(int datum,bool ignoreGeometry=false)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865734)

Комментарий исходника

```
Get the sharpness relative to facevarying data
```

<a id="sym-1865697"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 194 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetSharpness() const
```

AST · строки 194–194

```
194 Возвращает sharpness
```

<a id="sym-1865698"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 197 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetSharpness(float sharp)
```

AST · строки 197–197

```
197 Записывает в sharpness значение sharp
197 Если (opposite)
197   Записывает в opposite->sharpness значение sharp
197 Вызывает ClearMask()
```

<a id="sym-1865699"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 202 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsSharp(bool next) const
```

AST · строки 202–202

```
202 Возвращает (next ? (sharpness > 0.0f) : (sharpness >= 1.0f))
```

<a id="sym-1865700"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::ClearMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 206 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::ClearMask()
```

AST · строки 206–206

```
206 Вызывает GetOrgVertex()->ClearMask()
206 Вызывает GetDestVertex()->ClearMask()
```

<a id="sym-1865701"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 209 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Subdivide()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865730)

Комментарий исходника

```
Subdivide the edge into a vertex if needed and return
```

<a id="sym-1865702"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GuaranteeNeighbor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 212 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GuaranteeNeighbor()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865731)

Комментарий исходника

```
Make sure the edge has its opposite face
```

<a id="sym-1865703"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::HasChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 215 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::HasChild() const
```

Результат определяет оператор != для левого операнда vchild и правого операнда -1.

AST · строки 215–215

```
215 Возвращает vchild!=-1
```

<a id="sym-1865704"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::RemoveChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 218 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::RemoveChild()
```

Выполняет присваивание vchild из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–218

```
218 Записывает в vchild значение -1
```

<a id="sym-1865705"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetStitchEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 228 · function

```
StitchEdge * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetStitchEdge(int i)
```

AST · строки 228–248

```
229 Объявляет — StitchEdge **stitchEdge = getStitchEdges();
233 Если (stitchEdge[i])
234   Если (opposite)
235     Записывает в opposite->getStitchEdges()[i] значение 0
237   Возвращает StitchGetEdge(&stitchEdge[i])
241 Иначе
242   Вызывает StitchGetEdge(&stitchEdge[i])
243   Если (opposite)
244     Записывает в opposite->getStitchEdges()[i] значение stitchEdge[i]
246   Возвращает stitchEdge[i]
```

<a id="sym-1865706"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::DestroyStitchEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 252 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::DestroyStitchEdges(int stitchcount)
```

AST · строки 252–262

```
253 Если (!opposite)
254   Объявляет — StitchEdge **stitchEdge = getStitchEdges();
255   Цикл — for (int i = 0; i < stitchcount; ++i)
256     Если (stitchEdge[i])
257       Вызывает StitchFreeEdge(stitchEdge[i])
258       Записывает в stitchEdge[i] значение 0
```

<a id="sym-1865707"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetRayStitchEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 264 · function

```
StitchEdge * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetRayStitchEdge(int i)
```

Возвращает результат GetStitchEdge с аргументами i + 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–266

```
265 Возвращает GetStitchEdge(i + 2)
```

<a id="sym-1865708"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SplitStitchEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 270 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SplitStitchEdge(int i)
```

AST · строки 270–307

```
271 Объявляет — StitchEdge* se = GetStitchEdge(i);
272 Объявляет — HbrHalfedge<T>* ea = GetOrgVertex()->Subdivide()->GetEdge(Subdivide());
273 Объявляет — HbrHalfedge<T>* eb = Subdivide()->GetEdge(GetDestVertex()->Subdivide());
274 Объявляет — StitchEdge **ease = ea->getStitchEdges();
275 Объявляет — StitchEdge **ebse = eb->getStitchEdges();
276 Если (i >= 2)
277   Если (!raystitchccw)
278     Вызывает StitchSplitEdge(se, &ease[i], &ebse[i], false, 0, 0, 0)
279   Иначе
280     Вызывает StitchSplitEdge(se, &ebse[i], &ease[i], true, 0, 0, 0)
282   Записывает в ea->raystitchccw значение eb->raystitchccw = raystitchccw
283   Если (eb->opposite)
284     Записывает в eb->opposite->getStitchEdges()[i] значение ebse[i]
285     Записывает в eb->opposite->raystitchccw значение raystitchccw
287   Если (ea->opposite)
288     Записывает в ea->opposite->getStitchEdges()[i] значение ease[i]
289     Записывает в ea->opposite->raystitchccw значение raystitchccw
291 Иначе
292   Если (!stitchccw)
293     Вызывает StitchSplitEdge(se, &ease[i], &ebse[i], false, 0, 0, 0)
294   Иначе
295     Вызывает StitchSplitEdge(se, &ebse[i], &ease[i], true, 0, 0, 0)
297   Записывает в ea->stitchccw значение eb->stitchccw = stitchccw
298   Если (eb->opposite)
299     Записывает в eb->opposite->getStitchEdges()[i] значение ebse[i]
300     Записывает в eb->opposite->stitchccw значение stitchccw
302   Если (ea->opposite)
303     Записывает в ea->opposite->getStitchEdges()[i] значение ease[i]
304     Записывает в ea->opposite->stitchccw значение stitchccw
```

<a id="sym-1865709"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SplitRayStitchEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 309 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SplitRayStitchEdge(int i)
```

Передаёт управление SplitStitchEdge с аргументами i + 2. Сам вызов записан как отдельная инструкция.

AST · строки 309–311

```
310 Вызывает SplitStitchEdge(i + 2)
```

<a id="sym-1865710"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetStitchEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 313 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetStitchEdge(int i,StitchEdge * edge)
```

AST · строки 313–319

```
314 Объявляет — StitchEdge **stitchEdges = getStitchEdges();
315 Записывает в stitchEdges[i] значение edge
316 Если (opposite)
317   Записывает в opposite->getStitchEdges()[i] значение edge
```

<a id="sym-1865711"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetRayStitchEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 321 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetRayStitchEdge(int i,StitchEdge * edge)
```

AST · строки 321–327

```
322 Объявляет — StitchEdge **stitchEdges = getStitchEdges();
323 Записывает в stitchEdges[i+2] значение edge
324 Если (opposite)
325   Записывает в opposite->getStitchEdges()[i+2] значение edge
```

<a id="sym-1865712"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetStitchData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 329 · function

```
void * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetStitchData() const
```

AST · строки 329–332

```
330 Если (stitchdatavalid)
330   Возвращает GetMesh()->GetStitchData(this)
331 Иначе
331   Возвращает 0
```

<a id="sym-1865713"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetStitchData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 334 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetStitchData(void * data)
```

AST · строки 334–341

```
335 Вызывает GetMesh()->SetStitchData(this, data)
336 Записывает в stitchdatavalid значение data ? 1 : 0
337 Если (opposite)
338   Вызывает opposite->GetMesh()->SetStitchData(opposite, data)
339   Записывает в opposite->stitchdatavalid значение stitchdatavalid
```

<a id="sym-1865714"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetStitchCCW

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 343 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetStitchCCW(bool raytraced) const
```

Выбирает возвращаемое выражение по условию raytraced. При истинном условии вычисляется raystitchccw, при ложном — stitchccw.

AST · строки 343–343

```
343 Возвращает raytraced ? raystitchccw : stitchccw
```

<a id="sym-1865715"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::ClearStitchCCW

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 345 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::ClearStitchCCW(bool raytraced)
```

AST · строки 345–353

```
346 Если (raytraced)
347   Записывает в raystitchccw значение 0
348   Если (opposite)
348     Записывает в opposite->raystitchccw значение 0
349 Иначе
350   Записывает в stitchccw значение 0
351   Если (opposite)
351     Записывает в opposite->stitchccw значение 0
```

<a id="sym-1865716"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::ToggleStitchCCW

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 355 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::ToggleStitchCCW(bool raytraced)
```

AST · строки 355–363

```
356 Если (raytraced)
357   Записывает в raystitchccw значение 1 - raystitchccw
358   Если (opposite)
358     Записывает в opposite->raystitchccw значение raystitchccw
359 Иначе
360   Записывает в stitchccw значение 1 - stitchccw
361   Если (opposite)
361     Записывает в opposite->stitchccw значение stitchccw
```

<a id="sym-1865717"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetCoarse

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 370 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::SetCoarse(bool c)
```

Выполняет присваивание coarse из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–370

```
370 Записывает в coarse значение c
```

<a id="sym-1865718"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsCoarse

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 371 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsCoarse() const
```

AST · строки 371–371

```
371 Возвращает coarse
```

<a id="sym-1865719"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::getIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 402 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::getIndex() const
```

AST · строки 402–413

```
403 Если (m_index < 4)
404   Возвращает m_index
405 Иначе
409   Объявляет — HbrFace<T>* incidentFace = *(HbrFace<T>**)((char *) this + sizeof(HbrHalfedge<T>));
410   Возвращает int(((char *) this - incidentFace->extraedges) / (sizeof(HbrHalfedge<T>) + sizeof(HbrFace<T>*)))
```

<a id="sym-1865720"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::getFVarInfSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 419 · function

```
unsigned int * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::getFVarInfSharp()
```

AST · строки 419–427

```
420 Объявляет — unsigned int *fvarbits = GetFace()->fvarbits;
421 Если (fvarbits)
422   Объявляет — int fvarbitsSizePerEdge = ((GetMesh()->GetFVarCount() + 15) / 16);
423   Возвращает fvarbits + getIndex() * fvarbitsSizePerEdge
424 Иначе
425   Возвращает 0
```

<a id="sym-1865721"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::getStitchEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 430 · function

```
StitchEdge ** OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::getStitchEdges()
```

AST · строки 430–432

```
431 Возвращает GetFace()->stitchEdges + GetMesh()->GetStitchCount() * getIndex()
```

<a id="sym-1865722"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::adaptiveFlags::adaptiveFlags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 442 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::adaptiveFlags::adaptiveFlags()
```

AST · строки 442–442

```
442 Инициализирует — : isTransition(0),isTriangleHead(0),isWatertightCritical(0)
442 Пустое тело функции.
```

<a id="sym-1865723"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsInsideHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 447 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsInsideHole() const
```

AST · строки 447–458

```
449 Объявляет — HbrFace<T> * left = GetLeftFace();
450 Если (left and (not left->IsHole()))
451   Возвращает false
453 Объявляет — HbrFace<T> * right = GetRightFace();
454 Если (right and (not right->IsHole()))
455   Возвращает false
457 Возвращает true
```

<a id="sym-1865724"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsTransition

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 460 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsTransition() const
```

AST · строки 460–460

```
460 Возвращает _adaptiveFlags.isTransition
```

<a id="sym-1865725"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsTriangleHead

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 462 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsTriangleHead() const
```

AST · строки 462–462

```
462 Возвращает _adaptiveFlags.isTriangleHead
```

<a id="sym-1865726"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsWatertightCritical

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 464 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsWatertightCritical() const
```

AST · строки 464–464

```
464 Возвращает _adaptiveFlags.isWatertightCritical
```

<a id="sym-1865727"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Initialize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 470 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Initialize(HbrHalfedge<T> * opposite,int index,HbrVertex<T> * origin,unsigned int * fvarbits,HbrFace<T> * face)
```

AST · строки 470–525

```
472 Объявляет — HbrMesh<T> *mesh = face->GetMesh();
473 Если (face->GetNumVertices() <= 4)
474   Записывает в m_index значение index
475 Иначе
476   Записывает в m_index значение 4
480   Записывает в *(HbrFace<T>**)((char *) this + sizeof(HbrHalfedge<T>)) значение face
483 Записывает в this->opposite значение opposite
484 Записывает в incidentVertex значение origin->GetID()
485 Записывает в lastedge значение (index == face->GetNumVertices() - 1)
486 Записывает в firstedge значение (index == 0)
487 Если (opposite)
488   Записывает в sharpness значение opposite->sharpness
489   Ветка препроцессора — #ifdef HBRSTITCH
490     Объявляет — StitchEdge **stitchEdges = face->stitchEdges + mesh->GetStitchCount() * index;
492     Цикл — for (int i = 0; i < mesh->GetStitchCount(); ++i)
493       Записывает в stitchEdges[i] значение opposite->getStitchEdges()[i]
495     Записывает в stitchccw значение opposite->stitchccw
496     Записывает в raystitchccw значение opposite->raystitchccw
497     Записывает в stitchdatavalid значение 0
498     Если (stitchEdges && opposite->GetStitchData())
499       Вызывает mesh->SetStitchData(this, opposite->GetStitchData())
500       Записывает в stitchdatavalid значение 1
503   Если (fvarbits)
504     Объявляет — const int fvarcount = mesh->GetFVarCount();
505     Объявляет — int fvarbitsSizePerEdge = ((fvarcount + 15) / 16);
506     Вызывает memcpy(fvarbits, opposite->getFVarInfSharp(), fvarbitsSizePerEdge * sizeof(unsigned int))
508 Иначе
509   Записывает в sharpness значение 0.0f
510   Ветка препроцессора — #ifdef HBRSTITCH
511     Объявляет — StitchEdge **stitchEdges = getStitchEdges();
512     Цикл — for (int i = 0; i < mesh->GetStitchCount(); ++i)
513       Записывает в stitchEdges[i] значение 0
515     Записывает в stitchccw значение 1
516     Записывает в raystitchccw значение 1
517     Записывает в stitchdatavalid значение 0
519   Если (fvarbits)
520     Объявляет — const int fvarcount = mesh->GetFVarCount();
521     Объявляет — int fvarbitsSizePerEdge = ((fvarcount + 15) / 16);
522     Вызывает memset(fvarbits, 0xff, fvarbitsSizePerEdge * sizeof(unsigned int))
```

<a id="sym-1865728"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::~HbrHalfedge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 528 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::~HbrHalfedge()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 528–530

```
529 Вызывает Clear()
```

<a id="sym-1865729"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 534 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Clear()
```

AST · строки 534–555

```
535 Если (opposite)
536   Записывает в opposite->opposite значение 0
537   Если (vchild != -1)
539     Записывает в opposite->vchild значение vchild
541     Объявляет — HbrVertex<T> *vchildVert = GetMesh()->GetVertex(vchild);
543     Вызывает vchildVert->SetParent(static_cast<HbrHalfedge*>(0))
544     Вызывает vchildVert->SetParent(opposite)
545     Записывает в vchild значение -1
547   Записывает в opposite значение 0
550 Иначе
550   Если (vchild != -1)
551     Объявляет — HbrVertex<T> *vchildVert = GetMesh()->GetVertex(vchild);
552     Вызывает vchildVert->SetParent(static_cast<HbrHalfedge*>(0))
553     Записывает в vchild значение -1
```

<a id="sym-1865730"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 559 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::Subdivide()
```

AST · строки 559–569

```
560 Объявляет — HbrMesh<T>* mesh = GetMesh();
561 Если (vchild != -1)
561   Возвращает mesh->GetVertex(vchild)
564 Если (opposite && opposite->vchild != -1)
564   Возвращает mesh->GetVertex(opposite->vchild)
565 Объявляет — HbrVertex<T>* vchildVert = mesh->GetSubdivision()->Subdivide(mesh, this);
566 Записывает в vchild значение vchildVert->GetID()
567 Вызывает vchildVert->SetParent(this)
568 Возвращает vchildVert
```

<a id="sym-1865731"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GuaranteeNeighbor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 573 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GuaranteeNeighbor()
```

AST · строки 573–576

```
574 Объявляет — HbrMesh<T>* mesh = GetMesh();
575 Вызывает mesh->GetSubdivision()->GuaranteeNeighbor(mesh, this)
```

<a id="sym-1865732"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetFVarInfiniteSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 584 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetFVarInfiniteSharp(int datum)
```

AST · строки 584–649

```
587 Объявляет — int intindex = datum >> 4;
588 Объявляет — int shift = (datum & 15) << 1;
589 Объявляет — unsigned int *fvarinfsharp = getFVarInfSharp();
590 Объявляет — unsigned int bits = (fvarinfsharp[intindex] >> shift) & 0x3;
591 Если (bits != 3)
592   Вызывает assert (bits != 2)
593   Возвращает bits ? true : false
597 Объявляет — const int fvarwidth = GetMesh()->GetTotalFVarWidth();
598 Если (!fvarwidth)
599   Записывает в bits значение ~(0x3 << shift)
600   Обновляет fvarinfsharp[intindex] операцией &= с bits
601   Если (opposite)
601     Обновляет opposite->getFVarInfSharp()[intindex] операцией &= с bits
602   Возвращает false
607 Объявляет — HbrFace<T>* left = GetLeftFace(), *right = GetRightFace();
608 Если (!left || !right)
609   Записывает в bits значение ~(0x2 << shift)
610   Обновляет fvarinfsharp[intindex] операцией &= с bits
611   Если (opposite)
611     Обновляет opposite->getFVarInfSharp()[intindex] операцией &= с bits
612   Возвращает true
617 Объявляет — int lorg = -1, ldst = -1, rorg = -1, rdst = -1, i, nv;
618 Объявляет — HbrHalfedge<T>* e;
619 Записывает в e значение left->GetFirstEdge()
620 Записывает в nv значение left->GetNumVertices()
621 Цикл — for (i = 0; i < nv; ++i)
622   Если (e->GetOrgVertex() == GetOrgVertex())
622     Записывает в lorg значение i
623   Если (e->GetOrgVertex() == GetDestVertex())
623     Записывает в ldst значение i
624   Записывает в e значение e->GetNext()
626 Записывает в e значение right->GetFirstEdge()
627 Записывает в nv значение right->GetNumVertices()
628 Цикл — for (i = 0; i < nv; ++i)
629   Если (e->GetOrgVertex() == GetOrgVertex())
629     Записывает в rorg значение i
630   Если (e->GetOrgVertex() == GetDestVertex())
630     Записывает в rdst значение i
631   Записывает в e значение e->GetNext()
633 Вызывает assert(lorg >= 0 && ldst >= 0 && rorg >= 0 && rdst >= 0)
635 Объявляет — const int startindex = GetMesh()->GetFVarIndices()[datum];
636 Объявляет — const int width = GetMesh()->GetFVarWidths()[datum];
637 Если (!right->GetFVarData(rorg).Compare(left->GetFVarData(lorg), startindex, width, 0.001f) || !right->GetFVarData(rdst).Compare(left->GetFVarData(ldst), startindex, width, 0.001f))
639   Записывает в bits значение ~(0x2 << shift)
640   Обновляет fvarinfsharp[intindex] операцией &= с bits
641   Если (opposite)
641     Обновляет opposite->getFVarInfSharp()[intindex] операцией &= с bits
642   Возвращает true
645 Записывает в bits значение ~(0x3 << shift)
646 Обновляет fvarinfsharp[intindex] операцией &= с bits
647 Если (opposite)
647   Обновляет opposite->getFVarInfSharp()[intindex] операцией &= с bits
648 Возвращает false
```

<a id="sym-1865733"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsFVarInfiniteSharpAnywhere

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 653 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::IsFVarInfiniteSharpAnywhere()
```

AST · строки 653–663

```
655 Если (sharpness > k_Smooth)
656   Возвращает true
659 Цикл — for (int i = 0; i < GetMesh()->GetFVarCount(); ++i)
660   Если (GetFVarInfiniteSharp(i))
660     Возвращает true
662 Возвращает false
```

<a id="sym-1865734"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetFVarSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 667 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedge::GetFVarSharpness(int datum,bool ignoreGeometry)
```

AST · строки 667–680

```
669 Если (GetFVarInfiniteSharp(datum))
669   Возвращает k_InfinitelySharp
671 Если (!ignoreGeometry)
674   Если (sharpness > k_Smooth)
675     Вызывает SetFVarInfiniteSharp(datum, true)
676     Возвращает k_InfinitelySharp
679 Возвращает k_Smooth
```

<a id="sym-1865735"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 685 · function

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrHalfedge<T> & edge)
```

AST · строки 685–699

```
686 Если (edge.IsBoundary())
686   Операция — out << "boundary "
687 Операция — out << "edge connecting "
688 Если (edge.GetOrgVertex())
689   Операция — out << *edge.GetOrgVertex()
690 Иначе
691   Операция — out << "(none)"
692 Операция — out << " to "
693 Если (edge.GetDestVertex())
694   Операция — out << *edge.GetDestVertex()
695 Иначе
696   Операция — out << "(none)"
698 Возвращает out
```

<a id="sym-1865736"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedgeCompare::operator () 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 706 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedgeCompare::operator () (const HbrHalfedge<T> * a,HbrHalfedge<T> * b) const
```

AST · строки 706–708

```
707 Возвращает (a->GetFace()->GetPath() < b->GetFace()->GetPath())
```

<a id="sym-1865737"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedgeOperator::operator () 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 714 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedgeOperator::operator () (HbrHalfedge<T> & edge)
```

Явное объявление · строки 714–714

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1865738"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedgeOperator::~HbrHalfedgeOperator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/halfedge.h, строка 715 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHalfedgeOperator::~HbrHalfedgeOperator()
```

AST · строки 715–715

```
715 Пустое тело функции.
```

<a id="sym-1865739"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::HbrHierarchicalEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 32 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::HbrHierarchicalEdit(int _faceid,int _nsubfaces,unsigned char * _subfaces)
```

AST · строки 32–38

```
33 Инициализирует — : faceid(_faceid), nsubfaces(_nsubfaces)
34 Записывает в subfaces значение new unsigned char[_nsubfaces]
35 Цикл — for (int i = 0; i < nsubfaces; ++i)
36   Записывает в subfaces[i] значение _subfaces[i]
```

<a id="sym-1865740"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::HbrHierarchicalEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 40 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::HbrHierarchicalEdit(int _faceid,int _nsubfaces,int * _subfaces)
```

AST · строки 40–46

```
41 Инициализирует — : faceid(_faceid), nsubfaces(_nsubfaces)
42 Записывает в subfaces значение new unsigned char[_nsubfaces]
43 Цикл — for (int i = 0; i < nsubfaces; ++i)
44   Записывает в subfaces[i] значение static_cast<unsigned char>(_subfaces[i])
```

<a id="sym-1865741"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::~HbrHierarchicalEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 49 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::~HbrHierarchicalEdit()
```

AST · строки 49–51

```
50 Операция — delete[] subfaces
```

<a id="sym-1865742"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::operator <

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 53 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::operator <(const HbrHierarchicalEdit & p) const
```

AST · строки 53–63

```
54 Если (faceid < p.faceid)
54   Возвращает true
55 Если (faceid > p.faceid)
55   Возвращает false
56 Объявляет — int minlength = nsubfaces;
57 Если (minlength > p.nsubfaces)
57   Записывает в minlength значение p.nsubfaces
58 Цикл — for (int i = 0; i < minlength; ++i)
59   Если (subfaces[i] < p.subfaces[i])
59     Возвращает true
60   Если (subfaces[i] > p.subfaces[i])
60     Возвращает false
62 Возвращает (nsubfaces < p.nsubfaces)
```

<a id="sym-1865743"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::GetFaceID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 66 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::GetFaceID() const
```

AST · строки 66–66

```
66 Возвращает faceid
```

<a id="sym-1865744"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::GetNSubfaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 69 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::GetNSubfaces() const
```

AST · строки 69–69

```
69 Возвращает nsubfaces
```

<a id="sym-1865745"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::GetSubface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 72 · function

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::GetSubface(int index) const
```

Возвращает результат индексирования subfaces значением index. Проверка допустимости индекса внутри оператора [] зависит от типа subfaces.

AST · строки 72–72

```
72 Возвращает subfaces[index]
```

<a id="sym-1865746"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::IsRelevantToFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 76 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::IsRelevantToFace(HbrFace<T> * face) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865751)

Комментарий исходника

```
Determines whether this hierarchical edit is relevant to the
face in question
```

<a id="sym-1865747"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::ApplyEditToFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 79 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::ApplyEditToFace(HbrFace<T> *)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1865748"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::ApplyEditToVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 82 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::ApplyEditToVertex(HbrFace<T> *,HbrVertex<T> *)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1865749"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::ApplyToBound

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 87 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::ApplyToBound(struct bbox &,RtMatrix *) const
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1865750"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEditComparator::operator () 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 104 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEditComparator::operator () (const HbrHierarchicalEdit<T> * path1,const HbrHierarchicalEdit<T> * path2) const
```

AST · строки 104–106

```
105 Возвращает (*path1 < *path2)
```

<a id="sym-1865751"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::IsRelevantToFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/hierarchicalEdit.h, строка 122 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrHierarchicalEdit::IsRelevantToFace(HbrFace<T> * face) const
```

AST · строки 122–147

```
131 Объявляет — HbrHierarchicalEdit<T>* p = *face->GetHierarchicalEdits();
132 Если (!p)
132   Возвращает false
134 Если (this == p)
134   Возвращает true
136 Если (faceid != p->faceid)
136   Возвращает false
141 Если (nsubfaces < face->GetDepth())
141   Возвращает false
143 Если (memcmp(subfaces, p->subfaces, face->GetDepth() * sizeof(unsigned char)) != 0)
144   Возвращает false
146 Возвращает true
```

<a id="sym-1865752"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::operator <<

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/holeEdit.h, строка 19 · function

```
std::ostream & OpenSubdiv::OPENSUBDIV_VERSION::operator <<(std::ostream & out,const HbrHoleEdit<T> & path)
```

Границы Ctags · строки 19–25

```
20 Операция — out << "edge path = (" << path.faceid << ' '
21 Цикл — for (int i = 0; i < path.nsubfaces; ++i)
22   Операция — out << static_cast<int>(path.subfaces[i]) << ' '
24 Возвращает out << ")"
```

<a id="sym-1865753"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHoleEdit::HbrHoleEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/holeEdit.h, строка 32 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHoleEdit::HbrHoleEdit(int _faceid,int _nsubfaces,unsigned char * _subfaces)
```

AST · строки 32–34

```
33 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces)
33 Пустое тело функции.
```

<a id="sym-1865754"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHoleEdit::HbrHoleEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/holeEdit.h, строка 36 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHoleEdit::HbrHoleEdit(int _faceid,int _nsubfaces,int * _subfaces)
```

AST · строки 36–38

```
37 Инициализирует — : HbrHierarchicalEdit<T>(_faceid, _nsubfaces, _subfaces)
37 Пустое тело функции.
```

<a id="sym-1865755"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHoleEdit::~HbrHoleEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/holeEdit.h, строка 40 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrHoleEdit::~HbrHoleEdit()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1865756"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrHoleEdit::ApplyEditToFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/holeEdit.h, строка 44 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrHoleEdit::ApplyEditToFace(HbrFace<T> * face)
```

AST · строки 44–48

```
45 Если (HbrHierarchicalEdit<T>::GetNSubfaces() == face->GetDepth())
46   Вызывает face->SetHole()
```

<a id="sym-1865757"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HbrLoopSubdivision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 27 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HbrLoopSubdivision()
```

AST · строки 27–28

```
28 Инициализирует — : HbrSubdivision<T>()
28 Пустое тело функции.
```

<a id="sym-1865758"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Clone

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 30 · function

```
HbrSubdivision<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Clone() const
```

AST · строки 30–32

```
31 Возвращает new HbrLoopSubdivision<T>()
```

<a id="sym-1865759"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 34 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Refine(HbrMesh<T> * mesh,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865777)

<a id="sym-1865760"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::RefineFaceAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 35 · prototype

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::RefineFaceAtVertex(HbrMesh<T> * mesh,HbrFace<T> * face,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865778)

<a id="sym-1865761"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::GuaranteeNeighbor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 36 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::GuaranteeNeighbor(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865779)

<a id="sym-1865762"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::GuaranteeNeighbors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 37 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::GuaranteeNeighbors(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865780)

<a id="sym-1865763"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 39 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit(HbrMesh<T> * mesh,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865781)

<a id="sym-1865764"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 40 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865782)

<a id="sym-1865765"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 41 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865783)

<a id="sym-1865766"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 43 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide(HbrMesh<T> * mesh,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865784)

<a id="sym-1865767"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 44 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865785)

<a id="sym-1865768"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 45 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865786)

<a id="sym-1865769"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::VertexIsExtraordinary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 47 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::VertexIsExtraordinary(HbrMesh<T> const *,HbrVertex<T> * vertex)
```

AST · строки 47–47

```
47 Возвращает vertex->GetValence() != 6
```

<a id="sym-1865770"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::FaceIsExtraordinary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 48 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::FaceIsExtraordinary(HbrMesh<T> const *,HbrFace<T> * face)
```

AST · строки 48–48

```
48 Возвращает face->GetNumVertices() != 3
```

<a id="sym-1865771"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::GetFaceChildrenCount

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 50 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::GetFaceChildrenCount(int) const
```

AST · строки 50–50

```
50 Возвращает 4
```

<a id="sym-1865772"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::transferFVarToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 55 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::transferFVarToChild(HbrMesh<T> * mesh,HbrFace<T> * face,HbrFace<T> * child,int index)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865775)

Комментарий исходника

```
Transfers facevarying data from a parent face to a child face
```

<a id="sym-1865773"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::transferEditsToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 58 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::transferEditsToChild(HbrFace<T> * face,HbrFace<T> * child,int index)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865776)

Комментарий исходника

```
Transfers vertex and edge edits from a parent face to a child face
```

<a id="sym-1865774"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::refineFaceAtMiddle

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 62 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::refineFaceAtMiddle(HbrMesh<T> * mesh,HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865787)

Комментарий исходника

```
Generates the fourth child of a triangle: the triangle in the
middle whose vertices have parents which are all edges
```

<a id="sym-1865775"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::transferFVarToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 68 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::transferFVarToChild(HbrMesh<T> * mesh,HbrFace<T> * face,HbrFace<T> * child,int index)
```

AST · строки 68–410

```
69 Объявляет — typename HbrMesh<T>::InterpolateBoundaryMethod fvarinterp = mesh->GetFVarInterpolateBoundaryMethod();
70 Объявляет — HbrVertex<T>* childVertex;
74 Если (index == 3)
75   Объявляет — const int fvarcount = mesh->GetFVarCount();
76   Цикл — for (int i = 0; i < 3; ++i)
77     Объявляет — HbrHalfedge<T> *edge = face->GetEdge(i);
78     Вызывает GuaranteeNeighbor(mesh, edge)
79     Записывает в childVertex значение child->GetVertex((i + 2) % 3)
80     Объявляет — bool fvIsSmooth = !edge->IsFVarInfiniteSharpAnywhere();
81     Если (!fvIsSmooth)
82       Вызывает childVertex->NewFVarData(child)
84     Объявляет — HbrFVarData<T>& fv = childVertex->GetFVarData(child);
85     Объявляет — int fvarindex = 0;
86     Цикл — for (int fvaritem = 0; fvaritem < fvarcount; ++fvaritem)
87       Объявляет — const int fvarwidth = mesh->GetFVarWidths()[fvaritem];
89       Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryNone || face->GetEdge(i)->GetFVarSharpness(fvaritem) || face->GetEdge(i)->IsBoundary())
93         Вызывает fv.SetWithWeight(face->GetFVarData(i), fvarindex, fvarwidth, 0.5f)
94         Вызывает fv.AddWithWeight(face->GetFVarData((i + 1) % 3), fvarindex, fvarwidth, 0.5f)
95       Иначе
95         Если (!fvIsSmooth || !fv.IsInitialized())
97           Вызывает fv.SetWithWeight(face->GetFVarData(i), fvarindex, fvarwidth, 0.375f)
98           Вызывает fv.AddWithWeight(face->GetFVarData((i + 1) % 3), fvarindex, fvarwidth, 0.375f)
100           Вызывает fv.AddWithWeight(face->GetFVarData((i + 2) % 3), fvarindex, fvarwidth, 0.125f)
101           Объявляет — HbrFace<T>* oppFace = face->GetEdge(i)->GetRightFace();
102           Цикл — for (int j = 0; j < oppFace->GetNumVertices(); ++j)
103             Если (oppFace->GetVertex(j) == face->GetVertex(i))
104               Вызывает fv.AddWithWeight(oppFace->GetFVarData((j+1)%oppFace->GetNumVertices()), fvarindex, fvarwidth, 0.125f)
105               Выходит из ближайшего цикла или switch — break;
109       Обновляет fvarindex операцией += с fvarwidth
111     Вызывает fv.SetInitialized()
113   Завершает вызов без значения
116 Объявляет — HbrHalfedge<T>* edge;
117 Объявляет — HbrVertex<T>* v = face->GetVertex(index);
140 Вызывает v->GuaranteeNeighbors()
143 Объявляет — bool fv0IsSmooth, fv1IsSmooth, fv2IsSmooth;
145 Записывает в childVertex значение child->GetVertex(index)
146 Записывает в fv0IsSmooth значение v->IsFVarAllSmooth()
147 Если (!fv0IsSmooth)
148   Вызывает childVertex->NewFVarData(child)
150 Объявляет — HbrFVarData<T>& fv0 = childVertex->GetFVarData(child);
152 Записывает в edge значение face->GetEdge(index)
153 Вызывает GuaranteeNeighbor(mesh, edge)
154 Вызывает assert(edge->GetOrgVertex() == v)
155 Записывает в childVertex значение child->GetVertex((index + 1) % 3)
156 Записывает в fv1IsSmooth значение !edge->IsFVarInfiniteSharpAnywhere()
157 Если (!fv1IsSmooth)
158   Вызывает childVertex->NewFVarData(child)
160 Объявляет — HbrFVarData<T>& fv1 = childVertex->GetFVarData(child);
162 Записывает в edge значение edge->GetPrev()
163 Вызывает GuaranteeNeighbor(mesh, edge)
164 Вызывает assert(edge == face->GetEdge((index + 2) % 3))
165 Вызывает assert(edge->GetDestVertex() == v)
166 Записывает в childVertex значение child->GetVertex((index + 2) % 3)
167 Записывает в fv2IsSmooth значение !edge->IsFVarInfiniteSharpAnywhere()
168 Если (!fv2IsSmooth)
169   Вызывает childVertex->NewFVarData(child)
171 Объявляет — HbrFVarData<T>& fv2 = childVertex->GetFVarData(child);
173 Объявляет — const int fvarcount = mesh->GetFVarCount();
174 Объявляет — int fvarindex = 0;
175 Цикл — for (int fvaritem = 0; fvaritem < fvarcount; ++fvaritem)
176   Объявляет — bool infcorner = false;
177   Объявляет — const int fvarwidth = mesh->GetFVarWidths()[fvaritem];
178   Объявляет — const char fvarmask = v->GetFVarMask(fvaritem);
179   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryEdgeAndCorner)
180     Если (fvarmask >= HbrVertex<T>::k_Corner)
181       Записывает в infcorner значение true
182     Иначе
182       Если (mesh->GetFVarPropagateCorners())
183         Если (v->IsFVarCorner(fvaritem))
184           Записывает в infcorner значение true
186       Иначе
187         Если (face->GetEdge(index)->GetFVarSharpness(fvaritem, true) && face->GetEdge(index)->GetPrev()->GetFVarSharpness(fvaritem, true))
188           Записывает в infcorner значение true
199   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryNone || (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryAlwaysSharp && fvarmask >= 1) || v->GetSharpness() > HbrVertex<T>::k_Smooth || infcorner)
204     Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 1.0f)
209   Иначе
209     Если (fvarmask == 1)
211       Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.75f)
216       Объявляет — HbrHalfedge<T>* start = v->GetIncidentEdge(), *edge, *nextedge;
217       Записывает в edge значение start
218       Цикл с условием — while (edge)
219         Если (edge->GetFVarSharpness(fvaritem))
220           Выходит из ближайшего цикла или switch — break;
222         Записывает в nextedge значение v->GetNextEdge(edge)
223         Если (nextedge == start)
224           Вызывает assert(0)
225           Выходит из ближайшего цикла или switch — break;
226         Иначе
226           Если (!nextedge)
230             Вызывает assert(0)
231             Записывает в edge значение edge->GetPrev()
232             Выходит из ближайшего цикла или switch — break;
233           Иначе
234             Записывает в edge значение nextedge
237       Объявляет — HbrVertex<T>* w = edge->GetDestVertex();
238       Объявляет — HbrFace<T>* bestface = edge->GetLeftFace();
239       Объявляет — int j;
240       Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
241         Если (bestface->GetVertex(j) == w)
241           Выходит из ближайшего цикла или switch — break;
243       Вызывает assert(j != bestface->GetNumVertices())
244       Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
245       Записывает в bestface значение edge->GetRightFace()
246       Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
247         Если (bestface->GetVertex(j) == w)
247           Выходит из ближайшего цикла или switch — break;
249       Вызывает assert(j != bestface->GetNumVertices())
250       Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
254     Иначе
254       Если (fvarmask != 0)
257         Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.75f)
265         Объявляет — HbrFace<T>* bestface = face;
266         Объявляет — HbrHalfedge<T>* bestedge = face->GetEdge(index)->GetPrev();
267         Объявляет — HbrHalfedge<T>* starte = bestedge->GetOpposite();
268         Объявляет — HbrVertex<T>* w = 0;
269         Если (!starte)
270           Записывает в w значение face->GetEdge(index)->GetPrev()->GetOrgVertex()
271         Иначе
272           Объявляет — HbrHalfedge<T>* e = starte, *next;
273           Вызывает assert(starte->GetOrgVertex() == v)
274           Тело цикла — do
275             Если (e->GetFVarSharpness(fvaritem) || !e->GetLeftFace())
276               Записывает в bestface значение e->GetRightFace()
277               Записывает в bestedge значение e
278               Выходит из ближайшего цикла или switch — break;
280             Записывает в next значение v->GetNextEdge(e)
281             Если (!next)
282               Записывает в bestface значение e->GetLeftFace()
283               Записывает в w значение e->GetPrev()->GetOrgVertex()
284               Выходит из ближайшего цикла или switch — break;
286             Записывает в e значение next
274           Условие продолжения — (e && e != starte)
289         Если (!w)
289           Записывает в w значение bestedge->GetDestVertex()
290         Объявляет — int j;
291         Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
292           Если (bestface->GetVertex(j) == w)
292             Выходит из ближайшего цикла или switch — break;
294         Вызывает assert(j != bestface->GetNumVertices())
295         Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
298         Записывает в bestface значение face
299         Записывает в bestedge значение face->GetEdge(index)
300         Записывает в starte значение bestedge
301         Записывает в w значение 0
302         Если (HbrHalfedge<T>* e = starte)
303           Вызывает assert(starte->GetOrgVertex() == v)
304           Тело цикла — do
305             Если (e->GetFVarSharpness(fvaritem) || !e->GetRightFace())
306               Записывает в bestface значение e->GetLeftFace()
307               Записывает в bestedge значение e
308               Выходит из ближайшего цикла или switch — break;
310             Вызывает assert(e->GetOpposite())
311             Записывает в e значение v->GetPreviousEdge(e)
304           Условие продолжения — (e && e != starte)
314         Если (!w)
314           Записывает в w значение bestedge->GetDestVertex()
315         Цикл — for (j = 0; j < bestface->GetNumVertices(); ++j)
316           Если (bestface->GetVertex(j) == w)
316             Выходит из ближайшего цикла или switch — break;
318         Вызывает assert(j != bestface->GetNumVertices())
319         Вызывает fv0.AddWithWeight(bestface->GetFVarData(j), fvarindex, fvarwidth, 0.125f)
323       Иначе
323         Если (!fv0IsSmooth || !fv0.IsInitialized())
324           Объявляет — int valence = v->GetValence();
325           Объявляет — float invvalence = 1.0f / valence;
326           Объявляет — float beta = 0.25f * cosf((float)M_PI * 2.0f * invvalence) + 0.375f;
327           Записывает в beta значение beta * beta
328           Записывает в beta значение (0.625f - beta) * invvalence
331           Вызывает fv0.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 1 - (beta * valence))
335           Объявляет — HbrHalfedge<T>* start = v->GetIncidentEdge(), *edge;
336           Записывает в edge значение start
337           Цикл с условием — while (edge)
338             Объявляет — HbrFace<T>* g = edge->GetLeftFace();
344             Цикл — for (int j = 0; j < g->GetNumVertices(); ++j)
345               Если (g->GetEdge(j)->GetOrgVertex() == v)
346                 Вызывает fv0.AddWithWeight(g->GetFVarData((j + 1) % g->GetNumVertices()), fvarindex, fvarwidth, beta)
347                 Выходит из ближайшего цикла или switch — break;
350             Записывает в edge значение v->GetNextEdge(edge)
351             Если (edge == start)
351               Выходит из ближайшего цикла или switch — break;
356   Объявляет — HbrHalfedge<T>* edge = face->GetEdge(index);
358   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryNone || edge->GetFVarSharpness(fvaritem) || edge->IsBoundary())
362     Вызывает fv1.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.5f)
363     Вызывает fv1.AddWithWeight(face->GetFVarData((index + 1) % 3), fvarindex, fvarwidth, 0.5f)
364   Иначе
364     Если (!fv1IsSmooth || !fv1.IsInitialized())
366       Вызывает fv1.SetWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.375f)
367       Вызывает fv1.AddWithWeight(face->GetFVarData((index + 1) % 3), fvarindex, fvarwidth, 0.375f)
369       Вызывает fv1.AddWithWeight(face->GetFVarData((index + 2) % 3), fvarindex, fvarwidth, 0.125f)
370       Объявляет — HbrFace<T>* oppFace = edge->GetRightFace();
371       Цикл — for (int j = 0; j < oppFace->GetNumVertices(); ++j)
372         Если (oppFace->GetVertex(j) == v)
373           Вызывает fv1.AddWithWeight(oppFace->GetFVarData((j+1)%oppFace->GetNumVertices()), fvarindex, fvarwidth, 0.125f)
374           Выходит из ближайшего цикла или switch — break;
381   Записывает в edge значение edge->GetPrev()
383   Если (fvarinterp == HbrMesh<T>::k_InterpolateBoundaryNone || edge->GetFVarSharpness(fvaritem) || edge->IsBoundary())
387     Вызывает fv2.SetWithWeight(face->GetFVarData((index + 2) % 3), fvarindex, fvarwidth, 0.5f)
388     Вызывает fv2.AddWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.5f)
389   Иначе
389     Если (!fv2IsSmooth || !fv2.IsInitialized())
391       Вызывает fv2.SetWithWeight(face->GetFVarData((index + 2) % 3), fvarindex, fvarwidth, 0.375f)
392       Вызывает fv2.AddWithWeight(face->GetFVarData(index), fvarindex, fvarwidth, 0.375f)
394       Вызывает fv2.AddWithWeight(face->GetFVarData((index + 1) % 3), fvarindex, fvarwidth, 0.125f)
396       Объявляет — HbrFace<T>* oppFace = edge->GetRightFace();
397       Цикл — for (int j = 0; j < oppFace->GetNumVertices(); ++j)
398         Если (oppFace->GetVertex(j) == v)
399           Вызывает fv2.AddWithWeight(oppFace->GetFVarData((j+2)%oppFace->GetNumVertices()), fvarindex, fvarwidth, 0.125f)
400           Выходит из ближайшего цикла или switch — break;
405   Обновляет fvarindex операцией += с fvarwidth
407 Вызывает fv0.SetInitialized()
408 Вызывает fv1.SetInitialized()
409 Вызывает fv2.SetInitialized()
```

<a id="sym-1865776"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::transferEditsToChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 414 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::transferEditsToChild(HbrFace<T> * face,HbrFace<T> * child,int index)
```

AST · строки 414–431

```
417 Вызывает child->SetHole(face->IsHole())
420 Если (HbrHierarchicalEdit<T>** edits = face->GetHierarchicalEdits())
421   Цикл с условием — while (HbrHierarchicalEdit<T>* edit = *edits)
422     Если (!edit->IsRelevantToFace(face))
422       Выходит из ближайшего цикла или switch — break;
423     Если (edit->GetNSubfaces() > face->GetDepth() && (edit->GetSubface(face->GetDepth()) == index))
425       Вызывает child->SetHierarchicalEdits(edits)
426       Выходит из ближайшего цикла или switch — break;
428     Операция — edits++
```

<a id="sym-1865777"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 435 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Refine(HbrMesh<T> * mesh,HbrFace<T> * face)
```

AST · строки 435–492

```
437 Ветка препроцессора — #ifdef HBR_DEBUG
438   Операция — std::cerr << "\n\nRefining face " << *face << "\n"
441 Вызывает assert(face->GetNumVertices() == 3)
443 Объявляет — HbrHalfedge<T>* edge = face->GetFirstEdge();
444 Объявляет — HbrHalfedge<T>* prevedge = edge->GetPrev();
445 Цикл — for (int i = 0; i < 3; ++i)
446   Объявляет — HbrVertex<T>* vertex = edge->GetOrgVertex();
447   Если (!face->GetChild(i))
448     Ветка препроцессора — #ifdef HBR_DEBUG
449       Операция — std::cerr << "Kid " << i << "\n"
451     Объявляет — HbrFace<T>* child;
452     Объявляет — HbrVertex<T>* vertices[3];
454     Записывает в vertices[i] значение vertex->Subdivide()
455     Записывает в vertices[(i + 1) % 3] значение edge->Subdivide()
456     Записывает в vertices[(i + 2) % 3] значение prevedge->Subdivide()
457     Записывает в child значение mesh->NewFace(3, vertices, face, i)
458     Ветка препроцессора — #ifdef HBR_DEBUG
459       Операция — std::cerr << "Creating face " << *child << " during refine\n"
463     Объявляет — float sharpness;
464     Объявляет — HbrHalfedge<T>* childedge;
466     Записывает в childedge значение child->GetEdge(i)
467     Если ((sharpness = edge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
468       Вызывает HbrSubdivision<T>::SubdivideCreaseWeight( edge, edge->GetOrgVertex(), childedge)
471     Вызывает childedge->CopyFVarInfiniteSharpness(edge)
473     Записывает в childedge значение child->GetEdge((i+2)%3)
474     Если ((sharpness = prevedge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
475       Вызывает HbrSubdivision<T>::SubdivideCreaseWeight( prevedge, prevedge->GetDestVertex(), childedge)
478     Вызывает childedge->CopyFVarInfiniteSharpness(prevedge)
480     Если (mesh->GetTotalFVarWidth())
481       Вызывает transferFVarToChild(mesh, face, child, i)
484     Вызывает transferEditsToChild(face, child, i)
487   Записывает в prevedge значение edge
488   Записывает в edge значение edge->GetNext()
491 Вызывает refineFaceAtMiddle(mesh, face)
```

<a id="sym-1865778"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::RefineFaceAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 496 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::RefineFaceAtVertex(HbrMesh<T> * mesh,HbrFace<T> * face,HbrVertex<T> * vertex)
```

AST · строки 496–554

```
498 Ветка препроцессора — #ifdef HBR_DEBUG
499   Операция — std::cerr << "    forcing refine on " << *face << " at " << *vertex << '\n'
501 Объявляет — HbrHalfedge<T>* edge = face->GetFirstEdge();
502 Объявляет — HbrHalfedge<T>* prevedge = edge->GetPrev();
504 Цикл — for (int i = 0; i < 3; ++i)
505   Если (edge->GetOrgVertex() == vertex)
506     Если (!face->GetChild(i))
507       Ветка препроцессора — #ifdef HBR_DEBUG
508         Операция — std::cerr << "Kid " << i << "\n"
510       Объявляет — HbrFace<T>* child;
511       Объявляет — HbrVertex<T>* vertices[3];
513       Записывает в vertices[i] значение vertex->Subdivide()
514       Записывает в vertices[(i + 1) % 3] значение edge->Subdivide()
515       Записывает в vertices[(i + 2) % 3] значение prevedge->Subdivide()
516       Записывает в child значение mesh->NewFace(3, vertices, face, i)
517       Ветка препроцессора — #ifdef HBR_DEBUG
518         Операция — std::cerr << "Creating face " << *child << " during refine\n"
522       Объявляет — float sharpness;
523       Объявляет — HbrHalfedge<T>* childedge;
525       Записывает в childedge значение child->GetEdge(i)
526       Если ((sharpness = edge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
527         Вызывает HbrSubdivision<T>::SubdivideCreaseWeight( edge, edge->GetOrgVertex(), childedge)
530       Вызывает childedge->CopyFVarInfiniteSharpness(edge)
532       Записывает в childedge значение child->GetEdge((i+2)%3)
533       Если ((sharpness = prevedge->GetSharpness()) > HbrHalfedge<T>::k_Smooth)
534         Вызывает HbrSubdivision<T>::SubdivideCreaseWeight( prevedge, prevedge->GetDestVertex(), childedge)
537       Вызывает childedge->CopyFVarInfiniteSharpness(prevedge)
539       Если (mesh->GetTotalFVarWidth())
540         Вызывает transferFVarToChild(mesh, face, child, i)
543       Вызывает transferEditsToChild(face, child, i)
545       Возвращает child
546     Иначе
547       Возвращает face->GetChild(i)
550   Записывает в prevedge значение edge
551   Записывает в edge значение edge->GetNext()
553 Возвращает 0
```

<a id="sym-1865779"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::GuaranteeNeighbor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 558 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::GuaranteeNeighbor(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

AST · строки 558–627

```
559 Если (edge->GetOpposite())
560   Завершает вызов без значения
563 Ветка препроцессора — #ifdef HBR_DEBUG
564   Операция — std::cerr << "\n\nneighbor guarantee at " << *edge << " invoked\n"
587 Объявляет — HbrHalfedge<T>* parentEdge1 = edge->GetOrgVertex()->GetParentEdge();
588 Объявляет — HbrHalfedge<T>* parentEdge2 = edge->GetDestVertex()->GetParentEdge();
589 Если (parentEdge1 && parentEdge2)
590   Ветка препроцессора — #ifdef HBR_DEBUG
591     Операция — std::cerr << "two parent edge situation\n"
593   Объявляет — HbrFace<T>* parentFace = parentEdge1->GetFace();
594   Вызывает assert(parentFace == parentEdge2->GetFace())
595   Если (parentEdge1->GetOrgVertex() == parentEdge2->GetDestVertex())
596     Вызывает refineFaceAtMiddle(mesh, parentFace)
597   Иначе
598     Вызывает RefineFaceAtVertex(mesh, parentFace, parentEdge1->GetOrgVertex())
600   Вызывает assert(edge->GetOpposite())
601   Завершает вызов без значения
606 Если (parentEdge1)
607   Ветка препроцессора — #ifdef HBR_DEBUG
608     Операция — std::cerr << "parent edge 1 " << *parentEdge1 << "\n"
610   Объявляет — HbrVertex<T>* parentVertex2 = edge->GetDestVertex()->GetParentVertex();
611   Вызывает assert(parentVertex2)
612   Вызывает RefineFaceAtVertex(mesh, parentEdge1->GetLeftFace(), parentVertex2)
613   Если (parentEdge1->GetRightFace())
614     Вызывает RefineFaceAtVertex(mesh, parentEdge1->GetRightFace(), parentVertex2)
616 Иначе
616   Если (parentEdge2)
617     Ветка препроцессора — #ifdef HBR_DEBUG
618       Операция — std::cerr << "parent edge 2 " << *parentEdge2 << "\n"
620     Объявляет — HbrVertex<T>* parentVertex1 = edge->GetOrgVertex()->GetParentVertex();
621     Вызывает assert(parentVertex1)
622     Вызывает RefineFaceAtVertex(mesh, parentEdge2->GetLeftFace(), parentVertex1)
623     Если (parentEdge2->GetRightFace())
624       Вызывает RefineFaceAtVertex(mesh, parentEdge2->GetRightFace(), parentVertex1)
```

<a id="sym-1865780"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::GuaranteeNeighbors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 631 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::GuaranteeNeighbors(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

AST · строки 631–689

```
633 Ветка препроцессора — #ifdef HBR_DEBUG
634   Операция — std::cerr << "\n\nneighbor guarantee at " << *vertex << " invoked\n"
637 Вызывает assert(vertex->GetParentFace() == 0)
645 Объявляет — HbrHalfedge<T>* parentEdge = vertex->GetParentEdge();
646 Если (parentEdge)
647   Ветка препроцессора — #ifdef HBR_DEBUG
648     Операция — std::cerr << "parent edge situation " << *parentEdge << "\n"
650   Объявляет — HbrVertex<T>* dest = parentEdge->GetDestVertex();
651   Объявляет — HbrVertex<T>* org = parentEdge->GetOrgVertex();
652   Вызывает GuaranteeNeighbor(mesh, parentEdge)
653   Объявляет — HbrFace<T>* parentFace = parentEdge->GetLeftFace();
654   Вызывает RefineFaceAtVertex(mesh, parentFace, dest)
655   Вызывает RefineFaceAtVertex(mesh, parentFace, org)
656   Вызывает refineFaceAtMiddle(mesh, parentFace)
657   Записывает в parentFace значение parentEdge->GetRightFace()
660   Если (parentFace)
661     Вызывает RefineFaceAtVertex(mesh, parentFace, dest)
662     Вызывает RefineFaceAtVertex(mesh, parentFace, org)
663     Вызывает refineFaceAtMiddle(mesh, parentFace)
665   Завершает вызов без значения
671 Объявляет — HbrVertex<T>* parentVertex = vertex->GetParentVertex();
672 Если (parentVertex)
673   Ветка препроцессора — #ifdef HBR_DEBUG
674     Операция — std::cerr << "parent vertex situation " << *parentVertex << "\n"
676   Вызывает parentVertex->GuaranteeNeighbors()
680   Объявляет — HbrHalfedge<T>* start = parentVertex->GetIncidentEdge(), *edge;
681   Записывает в edge значение start
682   Цикл с условием — while (edge)
683     Объявляет — HbrFace<T>* f = edge->GetLeftFace();
684     Вызывает RefineFaceAtVertex(mesh, f, parentVertex)
685     Записывает в edge значение parentVertex->GetNextEdge(edge)
686     Если (edge == start)
686       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1865781"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 693 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit(HbrMesh<T> * mesh,HbrFace<T> * face)
```

AST · строки 693–703

```
695 Если (face->IsHole())
695   Возвращает false
697 Цикл — for (int i = 0; i < face->GetNumVertices(); ++i)
698   Если (!HasLimit(mesh, face->GetEdge(i)))
699     Возвращает false
702 Возвращает true
```

<a id="sym-1865782"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 707 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

AST · строки 707–717

```
712 Если (edge->GetSharpness() >= HbrHalfedge<T>::k_InfinitelySharp)
712   Возвращает true
714 Если (!HasLimit(mesh, edge->GetOrgVertex()) || !HasLimit(mesh, edge->GetDestVertex()))
714   Возвращает false
716 Возвращает !edge->IsBoundary()
```

<a id="sym-1865783"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 721 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::HasLimit(HbrMesh<T> *,HbrVertex<T> * vertex)
```

AST · строки 721–755

```
722 Вызывает vertex->GuaranteeNeighbors()
723 Выбор ветви — switch (vertex->GetMask(false))
724   Ветка HbrVertex<T>::k_Smooth
725   Ветка HbrVertex<T>::k_Dart
726     Возвращает !vertex->OnBoundary()
727     Выходит из ближайшего цикла или switch — break;
728   Ветка HbrVertex<T>::k_Crease
729   Ветка HbrVertex<T>::k_Corner
730   Ветка default
731     Если (vertex->IsVolatile())
733       Объявляет — HbrHalfedge<T>* start = vertex->GetIncidentEdge(), *edge, *next;
734       Записывает в edge значение start
735       Цикл с условием — while (edge)
736         Если (edge->IsBoundary() && edge->GetSharpness() < HbrHalfedge<T>::k_InfinitelySharp)
737           Возвращает false
739         Записывает в next значение vertex->GetNextEdge(edge)
740         Если (next == start)
741           Выходит из ближайшего цикла или switch — break;
742         Иначе
742           Если (!next)
743             Записывает в edge значение edge->GetPrev()
744             Если (edge->IsBoundary() && edge->GetSharpness() < HbrHalfedge<T>::k_InfinitelySharp)
745               Возвращает false
747             Выходит из ближайшего цикла или switch — break;
748           Иначе
749             Записывает в edge значение next
753     Возвращает true
```

<a id="sym-1865784"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 759 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide(HbrMesh<T> *,HbrFace<T> *)
```

AST · строки 759–763

```
761 Вызывает assert(0)
762 Возвращает 0
```

<a id="sym-1865785"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 767 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

AST · строки 767–837

```
769 Ветка препроцессора — #ifdef HBR_DEBUG
770   Операция — std::cerr << "Subdividing at " << *edge << "\n"
773 Вызывает GuaranteeNeighbor(mesh, edge)
775 Объявляет — float esharp = edge->GetSharpness();
776 Объявляет — HbrVertex<T>* v = mesh->NewVertex();
777 Объявляет — T& data = v->GetData();
781 Если (mesh->HasVertexEdits())
782   Вызывает edge->GetOrgVertex()->GuaranteeNeighbors()
783   Вызывает edge->GetDestVertex()->GuaranteeNeighbors()
786 Если (!edge->IsBoundary() && esharp <= 1.0f)
796   Если (edge->GetOpposite() && edge->GetOpposite()->GetFace()->GetPath() < edge->GetFace()->GetPath())
797     Записывает в edge значение edge->GetOpposite()
807   Объявляет — float endPtWeight = 0.375f + esharp * (0.5f - 0.375f);
808   Вызывает data.AddWithWeight(edge->GetOrgVertex()->GetData(), endPtWeight)
809   Вызывает data.AddWithWeight(edge->GetDestVertex()->GetData(), endPtWeight)
813   Объявляет — float oppPtWeight = 0.125f * (1 - esharp);
814   Объявляет — HbrHalfedge<T>* ee = edge->GetNext();
815   Вызывает data.AddWithWeight(ee->GetDestVertex()->GetData(), oppPtWeight)
816   Записывает в ee значение edge->GetOpposite()->GetNext()
817   Вызывает data.AddWithWeight(ee->GetDestVertex()->GetData(), oppPtWeight)
818 Иначе
820   Вызывает data.AddWithWeight(edge->GetOrgVertex()->GetData(), 0.5f)
821   Вызывает data.AddWithWeight(edge->GetDestVertex()->GetData(), 0.5f)
825 Вызывает data.AddVaryingWithWeight(edge->GetOrgVertex()->GetData(), 0.5f)
826 Вызывает data.AddVaryingWithWeight(edge->GetDestVertex()->GetData(), 0.5f)
828 Ветка препроцессора — #ifdef HBR_DEBUG
829   Операция — std::cerr << "  created " << *v << "\n"
833 Если (edge->IsBoundary())
834   Вызывает v->SetExtraordinary()
836 Возвращает v
```

<a id="sym-1865786"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 841 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::Subdivide(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

AST · строки 841–924

```
845 Вызывает vertex->GuaranteeNeighbors()
847 Объявляет — float valence = static_cast<float>(vertex->GetValence());
848 Объявляет — float invvalence = 1.0f / valence;
850 Объявляет — HbrVertex<T>* v = mesh->NewVertex();
851 Объявляет — T& data = v->GetData();
855 Объявляет — int masks[2];
856 Объявляет — float weights[2];
857 Объявляет — int passes;
858 Записывает в masks[0] значение vertex->GetMask(false)
859 Записывает в masks[1] значение vertex->GetMask(true)
864 Если (masks[0] != masks[1])
865   Записывает в weights[1] значение vertex->GetFractionalMask()
866   Записывает в weights[0] значение 1.0f - weights[1]
867   Записывает в passes значение 2
868 Иначе
869   Записывает в weights[0] значение 1.0f
870   Записывает в weights[1] значение 0.0f
871   Записывает в passes значение 1
873 Цикл — for (int i = 0; i < passes; ++i)
874   Выбор ветви — switch (masks[i])
875     Ветка HbrVertex<T>::k_Smooth
876     Ветка HbrVertex<T>::k_Dart
877       Объявляет — float beta = 0.25f * cosf((float)M_PI * 2.0f * invvalence) + 0.375f;
878       Записывает в beta значение beta * beta
879       Записывает в beta значение (0.625f - beta) * invvalence
881       Вызывает data.AddWithWeight(vertex->GetData(), weights[i] * (1 - (beta * valence)))
883       Вызывает HbrSubdivision<T>::AddSurroundingVerticesWithWeight( mesh, vertex, weights[i] * beta, &data)
885       Выходит из ближайшего цикла или switch — break;
887     Ветка HbrVertex<T>::k_Crease
889       Вызывает data.AddWithWeight(vertex->GetData(), weights[i] * 0.75f)
893       Вызывает HbrSubdivision<T>::AddCreaseEdgesWithWeight( mesh, vertex, i == 1, weights[i] * 0.125f, &data)
895       Выходит из ближайшего цикла или switch — break;
897     Ветка HbrVertex<T>::k_Corner
898     Ветка default
900       Вызывает data.AddWithWeight(vertex->GetData(), weights[i])
901       Выходит из ближайшего цикла или switch — break;
907 Вызывает data.AddVaryingWithWeight(vertex->GetData(), 1.0f)
909 Ветка препроцессора — #ifdef HBR_DEBUG
910   Операция — std::cerr << "Subdividing at " << *vertex << "\n"
911   Операция — std::cerr << "  created " << *v << "\n"
914 Если (vertex->IsExtraordinary())
914   Вызывает v->SetExtraordinary()
915 Объявляет — float sharp = vertex->GetSharpness();
916 Если (sharp >= HbrVertex<T>::k_InfinitelySharp)
917   Вызывает v->SetSharpness(HbrVertex<T>::k_InfinitelySharp)
918 Иначе
918   Если (sharp > HbrVertex<T>::k_Smooth)
919     Вызывает v->SetSharpness(std::max((float) HbrVertex<T>::k_Smooth, sharp - 1.0f))
920   Иначе
921     Вызывает v->SetSharpness(HbrVertex<T>::k_Smooth)
923 Возвращает v
```

<a id="sym-1865787"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::refineFaceAtMiddle

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/loop.h, строка 928 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrLoopSubdivision::refineFaceAtMiddle(HbrMesh<T> * mesh,HbrFace<T> * face)
```

AST · строки 928–955

```
930 Ветка препроцессора — #ifdef HBR_DEBUG
931   Операция — std::cerr << "Refining middle face of " << *face << "\n"
934 Если (!face->GetChild(3))
935   Объявляет — HbrFace<T>* child;
936   Объявляет — HbrVertex<T>* vertices[3];
942   Записывает в vertices[0] значение face->GetEdge(1)->Subdivide()
943   Записывает в vertices[1] значение face->GetEdge(2)->Subdivide()
944   Записывает в vertices[2] значение face->GetEdge(0)->Subdivide()
945   Записывает в child значение mesh->NewFace(3, vertices, face, 3)
946   Ветка препроцессора — #ifdef HBR_DEBUG
947     Операция — std::cerr << "Creating face " << *child << "\n"
949   Если (mesh->GetTotalFVarWidth())
950     Вызывает transferFVarToChild(mesh, face, child, 3)
953   Вызывает transferEditsToChild(face, child, 3)
```

<a id="sym-1865788"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::HbrMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 43 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::HbrMesh(HbrSubdivision<T> * subdivision=0,int fvarcount=0,const int * fvarindices=0,const int * fvarwidths=0,int totalfvarwidth=0,int stitchCount=0)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865843)

<a id="sym-1865789"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::~HbrMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 48 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::~HbrMesh()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865844)

<a id="sym-1865790"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 51 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex(int id,const T & data)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865845)

Комментарий исходника

```
Create vertex with the indicated ID and data
```

<a id="sym-1865791"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 55 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex(const T & data)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865846)

Комментарий исходника

```
Create vertex with the indicated data. The ID will be assigned
by the mesh.
```

<a id="sym-1865792"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 59 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865847)

Комментарий исходника

```
Create vertex without an ID - one will be assigned by the mesh,
and the data implicitly created will share the same id
```

<a id="sym-1865793"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 62 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetVertex(int id) const
```

AST · строки 62–68

```
63 Если (id >= nvertices)
64   Возвращает 0
65 Иначе
66   Возвращает vertices[id]
```

<a id="sym-1865794"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetVertexClientData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 71 · function

```
void * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetVertexClientData(int id) const
```

AST · строки 71–77

```
72 Если (id >= vertexClientData.size())
73   Возвращает 0
74 Иначе
75   Возвращает vertexClientData[id]
```

<a id="sym-1865795"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetVertexClientData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 80 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetVertexClientData(int id,void * data)
```

AST · строки 80–89

```
81 Если (id >= vertexClientData.size())
82   Объявляет — size_t oldsize = vertexClientData.size();
83   Вызывает vertexClientData.resize(nvertices)
84   Если (s_memStatsIncrement)
85     Вызывает s_memStatsIncrement((vertexClientData.size() - oldsize) * sizeof(void*))
88 Записывает в vertexClientData[id] значение data
```

<a id="sym-1865796"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 92 · prototype

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewFace(int nvertices,const int * vtx,int uindex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865848)

Комментарий исходника

```
Create face from a list of vertex IDs
```

<a id="sym-1865797"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 95 · prototype

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewFace(int nvertices,HbrVertex<T> ** vtx,HbrFace<T> * parent,int childindex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865849)

Комментарий исходника

```
Create face from a list of vertices
```

<a id="sym-1865798"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewUniformIndex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 98 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewUniformIndex()
```

AST · строки 98–98

```
98 Возвращает ++maxUniformIndex
```

<a id="sym-1865799"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::Finish

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 101 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::Finish()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865850)

Комментарий исходника

```
Finishes initialization of the mesh
```

<a id="sym-1865800"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::DeleteFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 104 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::DeleteFace(HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865851)

Комментарий исходника

```
Remove the indicated face from the mesh
```

<a id="sym-1865801"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::DeleteVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 107 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::DeleteVertex(HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865852)

Комментарий исходника

```
Remove the indicated vertex from the mesh
```

<a id="sym-1865802"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 110 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumVertices() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865853)

Комментарий исходника

```
Returns number of vertices in the mesh
```

<a id="sym-1865803"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumDisconnectedVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 113 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumDisconnectedVertices() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865854)

Комментарий исходника

```
Returns number of disconnected vertices in the mesh
```

<a id="sym-1865804"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 116 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumFaces() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865855)

Комментарий исходника

```
Returns number of faces in the mesh
```

<a id="sym-1865805"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumCoarseFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 119 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumCoarseFaces() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865856)

Комментарий исходника

```
Returns number of coarse faces in the mesh
```

<a id="sym-1865806"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 122 · prototype

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFace(int id) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865857)

Комментарий исходника

```
Ask for face with the indicated ID
```

<a id="sym-1865807"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFaceClientData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 125 · function

```
void * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFaceClientData(int id) const
```

AST · строки 125–131

```
126 Если (id >= faceClientData.size())
127   Возвращает 0
128 Иначе
129   Возвращает faceClientData[id]
```

<a id="sym-1865808"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetFaceClientData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 134 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetFaceClientData(int id,void * data)
```

AST · строки 134–143

```
135 Если (id >= faceClientData.size())
136   Объявляет — size_t oldsize = faceClientData.size();
137   Вызывает faceClientData.resize(nfaces)
138   Если (s_memStatsIncrement)
139     Вызывает s_memStatsIncrement((faceClientData.size() - oldsize) * sizeof(void*))
142 Записывает в faceClientData[id] значение data
```

<a id="sym-1865809"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 149 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetVertices(OutputIterator vertices) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865858)

Комментарий исходника

```
Returns a collection of all vertices in the mesh. This function
requires an output iterator; to get the vertices into a
std::vector, use GetVertices(std::back_inserter(myvector))
```

<a id="sym-1865810"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::ApplyOperatorAllVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 152 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::ApplyOperatorAllVertices(HbrVertexOperator<T> & op) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865859)

Комментарий исходника

```
Applies operator to all vertices
```

<a id="sym-1865811"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 158 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFaces(OutputIterator faces) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865860)

Комментарий исходника

```
Returns a collection of all faces in the mesh.  This function
requires an output iterator; to get the faces into a
std::vector, use GetFaces(std::back_inserter(myvector))
```

<a id="sym-1865812"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetSubdivision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 161 · function

```
HbrSubdivision<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetSubdivision() const
```

AST · строки 161–161

```
161 Возвращает subdivision
```

<a id="sym-1865813"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFVarCount

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 164 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFVarCount() const
```

AST · строки 164–164

```
164 Возвращает fvarcount
```

<a id="sym-1865814"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFVarIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 167 · function

```
const int * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFVarIndices() const
```

AST · строки 167–167

```
167 Возвращает fvarindices
```

<a id="sym-1865815"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFVarWidths

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 170 · function

```
const int * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFVarWidths() const
```

AST · строки 170–170

```
170 Возвращает fvarwidths
```

<a id="sym-1865816"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetTotalFVarWidth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 173 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetTotalFVarWidth() const
```

AST · строки 173–173

```
173 Возвращает totalfvarwidth
```

<a id="sym-1865817"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetStitchCount

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 176 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetStitchCount() const
```

AST · строки 176–176

```
176 Возвращает stitchCount
```

<a id="sym-1865818"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::PrintStats

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 179 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::PrintStats(std::ostream & out)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865861)

<a id="sym-1865819"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetMemStats

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 182 · function

```
size_t OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetMemStats() const
```

AST · строки 182–182

```
182 Возвращает m_memory
```

<a id="sym-1865820"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetInterpolateBoundaryMethod

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 192 · function

```
InterpolateBoundaryMethod OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetInterpolateBoundaryMethod() const
```

AST · строки 192–192

```
192 Возвращает interpboundarymethod
```

<a id="sym-1865821"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetInterpolateBoundaryMethod

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 193 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetInterpolateBoundaryMethod(InterpolateBoundaryMethod method)
```

Выполняет присваивание interpboundarymethod из method. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–193

```
193 Записывает в interpboundarymethod значение method
```

<a id="sym-1865822"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFVarInterpolateBoundaryMethod

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 194 · function

```
InterpolateBoundaryMethod OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFVarInterpolateBoundaryMethod() const
```

AST · строки 194–194

```
194 Возвращает fvarinterpboundarymethod
```

<a id="sym-1865823"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetFVarInterpolateBoundaryMethod

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 195 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetFVarInterpolateBoundaryMethod(InterpolateBoundaryMethod method)
```

Выполняет присваивание fvarinterpboundarymethod из method. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–195

```
195 Записывает в fvarinterpboundarymethod значение method
```

<a id="sym-1865824"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFVarPropagateCorners

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 197 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFVarPropagateCorners() const
```

AST · строки 197–197

```
197 Возвращает fvarpropagatecorners
```

<a id="sym-1865825"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetFVarPropagateCorners

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 198 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetFVarPropagateCorners(bool p)
```

Выполняет присваивание fvarpropagatecorners из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–198

```
198 Записывает в fvarpropagatecorners значение p
```

<a id="sym-1865826"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::RegisterMemoryRoutines

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 201 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::RegisterMemoryRoutines(void (* increment)(unsigned long bytes),void (* decrement)(unsigned long bytes))
```

AST · строки 201–208

```
202 Вызывает m_faceAllocator.SetMemStatsIncrement(increment)
203 Вызывает m_faceAllocator.SetMemStatsDecrement(decrement)
204 Вызывает m_vertexAllocator.SetMemStatsIncrement(increment)
205 Вызывает m_vertexAllocator.SetMemStatsDecrement(decrement)
206 Записывает в s_memStatsIncrement значение increment
207 Записывает в s_memStatsDecrement значение decrement
```

<a id="sym-1865827"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::AddGarbageCollectableVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 213 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::AddGarbageCollectableVertex(HbrVertex<T> * vertex)
```

AST · строки 213–220

```
214 Если (!m_transientMode)
215   Вызывает assert(vertex)
216   Если (!vertex->IsCollected())
217     Вызывает gcVertices.push_back(vertex)
217     Вызывает vertex->SetCollected()
```

<a id="sym-1865828"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GarbageCollect

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 223 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GarbageCollect()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865862)

Комментарий исходника

```
Apply garbage collection to the mesh
```

<a id="sym-1865829"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::AddHierarchicalEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 226 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::AddHierarchicalEdit(HbrHierarchicalEdit<T> * edit)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865863)

Комментарий исходника

```
Add a new hierarchical edit to the mesh
```

<a id="sym-1865830"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetHierarchicalEdits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 229 · function

```
const std::vector<HbrHierarchicalEdit<T> * > & OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetHierarchicalEdits() const
```

Границы Ctags · строки 229–231

```
230 Возвращает hierarchicalEdits
```

<a id="sym-1865831"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetHierarchicalEditsAtOffset

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 235 · function

```
HbrHierarchicalEdit<T> ** OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetHierarchicalEditsAtOffset(int offset)
```

AST · строки 235–237

```
236 Возвращает &hierarchicalEdits[offset]
```

<a id="sym-1865832"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::HasVertexEdits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 240 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::HasVertexEdits() const
```

AST · строки 240–240

```
240 Возвращает hasVertexEdits
```

<a id="sym-1865833"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::HasCreaseEdits

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 241 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::HasCreaseEdits() const
```

AST · строки 241–241

```
241 Возвращает hasCreaseEdits
```

<a id="sym-1865834"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::Unrefine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 243 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::Unrefine(int numCoarseVerts,int numCoarseFaces)
```

AST · строки 243–258

```
245 Цикл — for (int i = numCoarseFaces; i < maxFaceID; ++i)
246   Объявляет — HbrFace<T>* f = GetFace(i);
247   Если (f and not f->IsCoarse())
248     Вызывает DeleteFace(f)
251 Записывает в maxFaceID значение numCoarseFaces
253 Цикл — for(int i=numCoarseVerts; i<(int)vertices.size(); ++i )
254   Объявляет — HbrVertex<T>* v = GetVertex(i);
255   Если (v and not v->IsReferenced())
256     Вызывает DeleteVertex(v)
```

<a id="sym-1865835"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetTransientMode

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 270 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetTransientMode(bool mode)
```

Выполняет присваивание m_transientMode из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 270–272

```
271 Записывает в m_transientMode значение mode
```

<a id="sym-1865836"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::FreeTransientData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 276 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::FreeTransientData()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865864)

Комментарий исходника

```
Frees transient subdivision data; returns the mesh to a
checkpointed state prior to a call to SetTransientMode.
```

<a id="sym-1865837"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewFaceChildren

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 279 · function

```
HbrFaceChildren<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewFaceChildren()
```

Возвращает результат m_faceChildrenAllocator.Allocate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–281

```
280 Возвращает m_faceChildrenAllocator.Allocate()
```

<a id="sym-1865838"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::DeleteFaceChildren

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 284 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::DeleteFaceChildren(HbrFaceChildren<T> * facechildren)
```

Передаёт управление m_faceChildrenAllocator.Deallocate с аргументами facechildren. Сам вызов записан как отдельная инструкция.

AST · строки 284–286

```
285 Вызывает m_faceChildrenAllocator.Deallocate(facechildren)
```

<a id="sym-1865839"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetStitchData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 289 · function

```
void * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetStitchData(const HbrHalfedge<T> * edge) const
```

AST · строки 289–297

```
290 Объявляет — typename TgHashMap<const HbrHalfedge<T>*, void *>::const_iterator i = stitchData.find(edge);
292 Если (i != stitchData.end())
293   Возвращает i->second
294 Иначе
295   Возвращает NULL
```

<a id="sym-1865840"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetStitchData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 299 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::SetStitchData(const HbrHalfedge<T> * edge,void * data)
```

AST · строки 299–301

```
300 Записывает в stitchData[edge] значение data
```

<a id="sym-1865841"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetSplitVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 413 · function

```
std::vector<std::pair<int,int>> const & OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetSplitVertices() const
```

Границы Ctags · строки 413–415

```
414 Возвращает m_splitVertices
```

<a id="sym-1865842"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::addSplitVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 420 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::addSplitVertex(int splitIdx,int orgIdx)
```

AST · строки 420–422

```
421 Вызывает m_splitVertices.push_back(std::pair<int,int>(splitIdx, orgIdx))
```

<a id="sym-1865843"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::HbrMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 442 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::HbrMesh(HbrSubdivision<T> * s,int _fvarcount,const int * _fvarindices,const int * _fvarwidths,int _totalfvarwidth,int _stitchCount)
```

AST · строки 442–473

```
447 Инициализирует — : subdivision(s), fvarcount(_fvarcount), fvarindices(_fvarindices), fvarwidths(_fvarwidths), totalfvarwidth(_totalfvarwidth), #ifdef HBRSTITCH stitchCount(_stitchCount), #endif nvertices(0), nfaces(0), maxVertexID(0), maxFaceID(0), maxUniformIndex(0), interpboundarymethod(k_InterpolateBoundaryNone), fvarinterpboundarymethod(k_InterpolateBoundaryNone), fvarpropagatecorners(false), s_memStatsIncrement(0), s_memStatsDecrement(0), m_faceSize(sizeof(HbrFace<T>) + 4 * ((fvarcount + 15) / 16 * sizeof(unsigned int) #ifdef HBRSTITCH + stitchCount * sizeof(StitchEdge*) #endif )), m_faceAllocator(&m_memory, 512, 0, 0, m_faceSize), m_vertexSize(sizeof(HbrVertex<T>) + (totalfvarwidth ? (sizeof(HbrFVarData<T>) + (totalfvarwidth - 1) * sizeof(float)) : 0)), m_vertexAllocator(&m_memory, 512, 0, 0, m_vertexSize), m_faceChildrenAllocator(&m_memory, 512, 0, 0), m_memory(0), m_numCoarseFaces(-1), hasVertexEdits(0), hasCreaseEdits(0), m_transientMode(false)
472 Пустое тело функции.
```

<a id="sym-1865844"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::~HbrMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 476 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::~HbrMesh()
```

AST · строки 476–512

```
477 Вызывает GarbageCollect()
479 Объявляет — int i;
480 Если (!faces.empty())
481   Цикл — for (i = 0; i < nfaces; ++i)
482     Если (faces[i])
483       Вызывает faces[i]->Destroy()
484       Вызывает m_faceAllocator.Deallocate(faces[i])
487   Если (s_memStatsDecrement)
488     Вызывает s_memStatsDecrement(faces.size() * sizeof(HbrFace<T>*))
491 Если (!vertices.empty())
492   Цикл — for (i = 0; i < nvertices; ++i)
493     Если (vertices[i])
494       Вызывает vertices[i]->Destroy(this)
495       Вызывает m_vertexAllocator.Deallocate(vertices[i])
498   Если (s_memStatsDecrement)
499     Вызывает s_memStatsDecrement(vertices.size() * sizeof(HbrVertex<T>*))
502 Если (!vertexClientData.empty() && s_memStatsDecrement)
503   Вызывает s_memStatsDecrement(vertexClientData.size() * sizeof(void*))
505 Если (!faceClientData.empty() && s_memStatsDecrement)
506   Вызывает s_memStatsDecrement(faceClientData.size() * sizeof(void*))
508 Цикл — for (typename std::vector<HbrHierarchicalEdit<T>* >::iterator hi = hierarchicalEdits.begin(); hi != hierarchicalEdits.end(); ++hi)
510   Операция — delete *hi
```

<a id="sym-1865845"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 516 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex(int id,const T & data)
```

AST · строки 516–552

```
517 Объявляет — HbrVertex<T>* v = 0;
518 Если (nvertices <= id)
519   Цикл с условием — while (nvertices <= maxVertexID)
520     Обновляет nvertices операцией *= с 2
521     Если (nvertices < 1)
521       Записывает в nvertices значение 1
523   Объявляет — size_t oldsize = vertices.size();
524   Вызывает vertices.resize(nvertices)
525   Если (s_memStatsIncrement)
526     Вызывает s_memStatsIncrement((vertices.size() - oldsize) * sizeof(HbrVertex<T>*))
529 Записывает в v значение vertices[id]
530 Если (v)
531   Вызывает v->Destroy(this)
532 Иначе
533   Записывает в v значение m_vertexAllocator.Allocate()
535 Вызывает v->Initialize(id, data, GetTotalFVarWidth())
536 Записывает в vertices[id] значение v
538 Если (id >= maxVertexID)
539   Записывает в maxVertexID значение id + 1
545 Вызывает AddGarbageCollectableVertex(v)
548 Если (m_transientMode)
549   Вызывает m_transientVertices.push_back(v)
551 Возвращает v
```

<a id="sym-1865846"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 556 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex(const T & data)
```

AST · строки 556–568

```
559 Объявляет — int id = maxVertexID;
560 Если (!recycleIDs.empty())
561   Записывает в id значение *recycleIDs.begin()
562   Вызывает recycleIDs.erase(recycleIDs.begin())
564 Если (id >= maxVertexID)
565   Записывает в maxVertexID значение id + 1
567 Возвращает NewVertex(id, data)
```

<a id="sym-1865847"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 572 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewVertex()
```

AST · строки 572–586

```
575 Объявляет — int id = maxVertexID;
576 Если (!recycleIDs.empty())
577   Записывает в id значение *recycleIDs.begin()
578   Вызывает recycleIDs.erase(recycleIDs.begin())
580 Если (id >= maxVertexID)
581   Записывает в maxVertexID значение id + 1
583 Объявляет — T data(id);
584 Вызывает data.Clear()
585 Возвращает NewVertex(id, data)
```

<a id="sym-1865848"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 590 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewFace(int nv,const int * vtx,int uindex)
```

AST · строки 590–629

```
591 Объявляет — HbrVertex<T>** facevertices = reinterpret_cast<HbrVertex<T>**>(alloca(sizeof(HbrVertex<T>*) * nv));
592 Объявляет — int i;
593 Цикл — for (i = 0; i < nv; ++i)
594   Записывает в facevertices[i] значение GetVertex(vtx[i])
595   Если (!facevertices[i])
596     Возвращает 0
599 Объявляет — HbrFace<T> *f = 0;
601 Если (nfaces <= maxFaceID)
602   Цикл с условием — while (nfaces <= maxFaceID)
603     Обновляет nfaces операцией *= с 2
604     Если (nfaces < 1)
604       Записывает в nfaces значение 1
606   Объявляет — size_t oldsize = faces.size();
607   Вызывает faces.resize(nfaces)
608   Если (s_memStatsIncrement)
609     Вызывает s_memStatsIncrement((faces.size() - oldsize) * sizeof(HbrVertex<T>*))
612 Записывает в f значение faces[maxFaceID]
613 Если (f)
614   Вызывает f->Destroy()
615 Иначе
616   Записывает в f значение m_faceAllocator.Allocate()
618 Вызывает f->Initialize(this, NULL, -1, maxFaceID, uindex, nv, facevertices, totalfvarwidth, 0)
619 Записывает в faces[maxFaceID] значение f
620 Операция — maxFaceID++
622 Если (uindex > maxUniformIndex)
622   Записывает в maxUniformIndex значение uindex
625 Если (m_transientMode)
626   Вызывает m_transientFaces.push_back(f)
628 Возвращает f
```

<a id="sym-1865849"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 633 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::NewFace(int nv,HbrVertex<T> ** vtx,HbrFace<T> * parent,int childindex)
```

AST · строки 633–665

```
634 Объявляет — HbrFace<T> *f = 0;
636 Если (nfaces <= maxFaceID)
637   Цикл с условием — while (nfaces <= maxFaceID)
638     Обновляет nfaces операцией *= с 2
639     Если (nfaces < 1)
639       Записывает в nfaces значение 1
641   Объявляет — size_t oldsize = faces.size();
642   Вызывает faces.resize(nfaces)
643   Если (s_memStatsIncrement)
644     Вызывает s_memStatsIncrement((faces.size() - oldsize) * sizeof(HbrVertex<T>*))
647 Записывает в f значение faces[maxFaceID]
648 Если (f)
649   Вызывает f->Destroy()
650 Иначе
651   Записывает в f значение m_faceAllocator.Allocate()
653 Вызывает f->Initialize(this, parent, childindex, maxFaceID, parent ? parent->GetUniformIndex() : 0, nv, vtx, totalfvarwidth, parent ? parent->GetDepth() + 1 : 0)
654 Если (parent)
655   Вызывает f->SetPtexIndex(parent->GetPtexIndex())
657 Записывает в faces[maxFaceID] значение f
658 Операция — maxFaceID++
661 Если (m_transientMode)
662   Вызывает m_transientFaces.push_back(f)
664 Возвращает f
```

<a id="sym-1865850"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::Finish

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 669 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::Finish()
```

AST · строки 669–736

```
670 Объявляет — int i, j;
671 Записывает в m_numCoarseFaces значение 0
672 Цикл — for (i = 0; i < nfaces; ++i)
673   Если (faces[i])
674     Вызывает faces[i]->SetCoarse()
675     Операция — m_numCoarseFaces++
679 Объявляет — std::vector<HbrVertex<T>*> vertexlist;
680 Вызывает GetVertices(std::back_inserter(vertexlist))
681 Цикл — for (typename std::vector<HbrVertex<T>*>::iterator vi = vertexlist.begin(); vi != vertexlist.end(); ++vi)
683   Объявляет — HbrVertex<T>* vertex = *vi;
684   Если (vertex->IsConnected())
684     Вызывает vertex->Finish()
687 Вызывает vertexlist.clear()
688 Вызывает GetVertices(std::back_inserter(vertexlist))
691 Если (interpboundarymethod == k_InterpolateBoundaryEdgeOnly || interpboundarymethod == k_InterpolateBoundaryEdgeAndCorner)
692   Цикл — for (i = 0; i < nfaces; ++i)
693     Если (HbrFace<T>* face = faces[i])
694       Объявляет — int nv = face->GetNumVertices();
695       Цикл — for (int k = 0; k < nv; ++k)
696         Объявляет — HbrHalfedge<T>* edge = face->GetEdge(k);
697         Если (edge->IsBoundary())
698           Вызывает edge->SetSharpness(HbrHalfedge<T>::k_InfinitelySharp)
705 Если (interpboundarymethod == k_InterpolateBoundaryEdgeAndCorner)
706   Цикл — for (typename std::vector<HbrVertex<T>*>::iterator vi = vertexlist.begin(); vi != vertexlist.end(); ++vi)
708     Объявляет — HbrVertex<T>* vertex = *vi;
709     Если (vertex && vertex->IsConnected() && vertex->OnBoundary() && vertex->GetCoarseValence() == 2)
710       Вызывает vertex->SetSharpness(HbrVertex<T>::k_InfinitelySharp)
716 Если (!hierarchicalEdits.empty())
717   Объявляет — HbrHierarchicalEditComparator<T> cmp;
718   Объявляет — int nHierarchicalEdits = (int)hierarchicalEdits.size();
719   Вызывает std::sort(hierarchicalEdits.begin(), hierarchicalEdits.end(), cmp)
722   Вызывает hierarchicalEdits.push_back(0)
723   Записывает в j значение 0
725   Цикл — for (i = 0; i < nfaces; ++i)
726     Если (faces[i])
727       Цикл с условием — while (j < nHierarchicalEdits && hierarchicalEdits[j]->GetFaceID() < i)
728         Операция — ++j
730       Если (j < nHierarchicalEdits && hierarchicalEdits[j]->GetFaceID() == i)
731         Вызывает faces[i]->SetHierarchicalEdits(&hierarchicalEdits[j])
```

<a id="sym-1865851"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::DeleteFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 740 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::DeleteFace(HbrFace<T> * face)
```

AST · строки 740–749

```
741 Если (face->GetID() < nfaces)
742   Объявляет — HbrFace<T>* f = faces[face->GetID()];
743   Если (f == face)
744     Записывает в faces[face->GetID()] значение 0
745     Вызывает face->Destroy()
746     Вызывает m_faceAllocator.Deallocate(face)
```

<a id="sym-1865852"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::DeleteVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 753 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::DeleteVertex(HbrVertex<T> * vertex)
```

AST · строки 753–762

```
754 Объявляет — HbrVertex<T> *v = GetVertex(vertex->GetID());
755 Если (v == vertex)
756   Вызывает recycleIDs.insert(vertex->GetID())
757   Объявляет — int id = vertex->GetID();
758   Записывает в vertices[id] значение 0
759   Вызывает vertex->Destroy(this)
760   Вызывает m_vertexAllocator.Deallocate(vertex)
```

<a id="sym-1865853"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 766 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumVertices() const
```

AST · строки 766–772

```
767 Объявляет — int count = 0;
768 Цикл — for (int i = 0; i < nvertices; ++i)
769   Если (vertices[i])
769     Операция — count++
771 Возвращает count
```

<a id="sym-1865854"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumDisconnectedVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 776 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumDisconnectedVertices() const
```

AST · строки 776–786

```
777 Объявляет — int disconnected = 0;
778 Цикл — for (int i = 0; i < nvertices; ++i)
779   Если (HbrVertex<T>* v = vertices[i])
780     Если (!v->IsConnected())
781       Операция — disconnected++
785 Возвращает disconnected
```

<a id="sym-1865855"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 790 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumFaces() const
```

AST · строки 790–796

```
791 Объявляет — int count = 0;
792 Цикл — for (int i = 0; i < nfaces; ++i)
793   Если (faces[i])
793     Операция — count++
795 Возвращает count
```

<a id="sym-1865856"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumCoarseFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 800 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetNumCoarseFaces() const
```

AST · строки 800–809

```
802 Если (m_numCoarseFaces >= 0)
802   Возвращает m_numCoarseFaces
804 Объявляет — int count = 0;
805 Цикл — for (int i = 0; i < nfaces; ++i)
806   Если (faces[i] && faces[i]->IsCoarse())
806     Операция — count++
808 Возвращает count
```

<a id="sym-1865857"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 813 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFace(int id) const
```

AST · строки 813–818

```
814 Если (id < nfaces)
815   Возвращает faces[id]
817 Возвращает 0
```

<a id="sym-1865858"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 823 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetVertices(OutputIterator lvertices) const
```

AST · строки 823–827

```
824 Цикл — for (int i = 0; i < nvertices; ++i)
825   Если (vertices[i])
825     Записывает в *lvertices++ значение vertices[i]
```

<a id="sym-1865859"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::ApplyOperatorAllVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 831 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::ApplyOperatorAllVertices(HbrVertexOperator<T> & op) const
```

AST · строки 831–835

```
832 Цикл — for (int i = 0; i < nvertices; ++i)
833   Если (vertices[i])
833     Вызывает op(*vertices[i])
```

<a id="sym-1865860"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 840 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GetFaces(OutputIterator lfaces) const
```

AST · строки 840–844

```
841 Цикл — for (int i = 0; i < nfaces; ++i)
842   Если (faces[i])
842     Записывает в *lfaces++ значение faces[i]
```

<a id="sym-1865861"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::PrintStats

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 848 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::PrintStats(std::ostream & out)
```

AST · строки 848–887

```
849 Объявляет — int singular = 0;
850 Объявляет — int sumvalence = 0;
851 Объявляет — int i, nv = 0;
852 Объявляет — int disconnected = 0;
853 Объявляет — int extraordinary = 0;
854 Цикл — for (i = 0; i < nvertices; ++i)
855   Если (HbrVertex<T>* v = vertices[i])
856     Операция — nv++
857     Если (v->IsSingular())
858       Операция — out << "  singular: " << *v << "\n"
859       Операция — singular++
860     Иначе
860       Если (!v->IsConnected())
861         Операция — out << "  disconnected: " << *v << "\n"
862         Операция — disconnected++
863       Иначе
864         Если (v->IsExtraordinary())
865           Операция — extraordinary++
867         Обновляет sumvalence операцией += с v->GetValence()
871 Операция — out << "Mesh has " << nv << " vertices\n"
872 Операция — out << "Total singular vertices " << singular << "\n"
873 Операция — out << "Total disconnected vertices " << disconnected << "\n"
874 Операция — out << "Total extraordinary vertices " << extraordinary << "\n"
875 Операция — out << "Average valence " << (float) sumvalence / nv << "\n"
877 Объявляет — int sumsides = 0;
878 Объявляет — int numfaces = 0;
879 Цикл — for (i = 0; i < nfaces; ++i)
880   Если (HbrFace<T>* f = faces[i])
881     Операция — numfaces++
882     Обновляет sumsides операцией += с f->GetNumVertices()
885 Операция — out << "Mesh has " << nfaces << " faces\n"
886 Операция — out << "Average sidedness " << (float) sumsides / nfaces << "\n"
```

<a id="sym-1865862"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GarbageCollect

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 891 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::GarbageCollect()
```

AST · строки 891–943

```
892 Если (gcVertices.empty())
892   Завершает вызов без значения
894 Объявляет — static const size_t gcthreshold = 4096;
896 Если (gcVertices.size() <= gcthreshold)
896   Завершает вызов без значения
900 Объявляет — std::vector<HbrFace<T>*> killlist;
901 Объявляет — std::vector<HbrVertex<T>*> vlist;
906 Объявляет — int numprocessed = (int)gcVertices.size() - gcthreshold / 2;
907 Цикл — for (int i = 0; i < numprocessed; ++i)
908   Объявляет — HbrVertex<T>* v = gcVertices[i];
909   Вызывает v->ClearCollected()
910   Если (v->IsUsed())
910     Переходит к следующей итерации — continue;
911   Вызывает vlist.push_back(v)
912   Объявляет — HbrHalfedge<T>* start = v->GetIncidentEdge(), *edge;
913   Записывает в edge значение start
914   Цикл с условием — while (edge)
915     Объявляет — HbrFace<T>* f = edge->GetLeftFace();
916     Если (!f->IsCollected())
917       Вызывает f->SetCollected()
918       Вызывает killlist.push_back(f)
920     Записывает в edge значение v->GetNextEdge(edge)
921     Если (edge == start)
921       Выходит из ближайшего цикла или switch — break;
925 Вызывает gcVertices.erase(gcVertices.begin(), gcVertices.begin() + numprocessed)
928 Цикл — for (typename std::vector<HbrFace<T>*>::iterator fi = killlist.begin(); fi != killlist.end(); ++fi)
929   Если ((*fi)->GarbageCollectable())
930     Вызывает DeleteFace(*fi)
931   Иначе
932     Вызывает (*fi)->ClearCollected()
937 Цикл — for (typename std::vector<HbrVertex<T>*>::iterator vi = vlist.begin(); vi != vlist.end(); ++vi)
938   Объявляет — HbrVertex<T>* v = *vi;
939   Если (!v->IsReferenced())
940     Вызывает DeleteVertex(v)
```

<a id="sym-1865863"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::AddHierarchicalEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 947 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::AddHierarchicalEdit(HbrHierarchicalEdit<T> * edit)
```

AST · строки 947–955

```
948 Вызывает hierarchicalEdits.push_back(edit)
949 Если (dynamic_cast<HbrVertexEdit<T>*>(edit) || dynamic_cast<HbrMovingVertexEdit<T>*>(edit))
951   Записывает в hasVertexEdits значение 1
952 Иначе
952   Если (dynamic_cast<HbrCreaseEdit<T>*>(edit))
953     Записывает в hasCreaseEdits значение 1
```

<a id="sym-1865864"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::FreeTransientData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/mesh.h, строка 959 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrMesh::FreeTransientData()
```

AST · строки 959–988

```
961 Цикл — for (typename std::vector<HbrFace<T>*>::iterator fi = m_transientFaces.begin(); fi != m_transientFaces.end(); ++fi)
963   Вызывает DeleteFace(*fi)
967 Цикл — for (typename std::vector<HbrVertex<T>*>::iterator vi = m_transientVertices.begin(); vi != m_transientVertices.end(); ++vi)
969   Вызывает DeleteVertex(*vi)
971 Вызывает m_transientVertices.clear()
972 Вызывает m_transientFaces.clear()
974 Объявляет — int i;
975 Цикл — for (i = nfaces - 1; i >= 0; --i)
976   Если (faces[i])
977     Записывает в maxFaceID значение i + 1
978     Выходит из ближайшего цикла или switch — break;
982 Цикл — for (i = nvertices - 1; i >= 0; --i)
983   Если (vertices[i])
984     Записывает в maxVertexID значение i + 1
985     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1865865"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::HbrSubdivision

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 22 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::HbrSubdivision()
```

AST · строки 22–23

```
23 Инициализирует — : creaseSubdivision(k_CreaseNormal)
23 Пустое тело функции.
```

<a id="sym-1865866"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::Clone

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 27 · prototype

```
HbrSubdivision<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::Clone() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1865867"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 30 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::Refine(HbrMesh<T> * mesh,HbrFace<T> * face)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1865868"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::RefineFaceAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 33 · prototype

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::RefineFaceAtVertex(HbrMesh<T> * mesh,HbrFace<T> * face,HbrVertex<T> * vertex)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1865869"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::RefineAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 36 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::RefineAtVertex(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865892)

Комментарий исходника

```
Refine all faces around a particular vertex
```

<a id="sym-1865870"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::GuaranteeNeighbor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 40 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::GuaranteeNeighbor(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1865871"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::GuaranteeNeighbors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 44 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::GuaranteeNeighbors(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1865872"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 48 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::HasLimit(HbrMesh<T> *,HbrFace<T> *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-1865873"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 49 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::HasLimit(HbrMesh<T> *,HbrHalfedge<T> *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1865874"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::HasLimit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 50 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::HasLimit(HbrMesh<T> *,HbrVertex<T> *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1865875"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 53 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::Subdivide(HbrMesh<T> * mesh,HbrFace<T> * face)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1865876"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 54 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::Subdivide(HbrMesh<T> * mesh,HbrHalfedge<T> * edge)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1865877"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 55 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::Subdivide(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1865878"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::VertexIsExtraordinary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 58 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::VertexIsExtraordinary(HbrMesh<T> const *,HbrVertex<T> *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1865879"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::FaceIsExtraordinary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 61 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::FaceIsExtraordinary(HbrMesh<T> const *,HbrFace<T> *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1865880"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::GetCreaseSubdivisionMethod

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 75 · function

```
CreaseSubdivision OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::GetCreaseSubdivisionMethod() const
```

AST · строки 75–75

```
75 Возвращает creaseSubdivision
```

<a id="sym-1865881"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SetCreaseSubdivisionMethod

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 76 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SetCreaseSubdivisionMethod(CreaseSubdivision method)
```

Выполняет присваивание creaseSubdivision из method. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в creaseSubdivision значение method
```

<a id="sym-1865882"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SubdivideCreaseWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 84 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SubdivideCreaseWeight(HbrHalfedge<T> * edge,HbrVertex<T> * vertex,HbrHalfedge<T> * subedge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865893)

Комментарий исходника

```
Figures out how to assign a crease weight on an edge to its
subedge. The subedge must be a child of the parent edge
(either subedge->GetOrgVertex() or subedge->GetDestVertex()
== edge->Subdivide()). The vertex supplied must NOT be
a parent of the subedge; it is either the origin or
destination vertex of edge.
```

<a id="sym-1865883"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::GetFaceChildrenCount

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 88 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::GetFaceChildrenCount(int nvertices) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1865884"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::AddSurroundingVerticesWithWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 95 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::AddSurroundingVerticesWithWeight(HbrMesh<T> * mesh,HbrVertex<T> * vertex,float weight,T * data)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865896)

Комментарий исходника

```
Helper routine for subclasses: for a given vertex, sums
contributions from surrounding vertices
```

<a id="sym-1865885"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::AddCreaseEdgesWithWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 99 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::AddCreaseEdgesWithWeight(HbrMesh<T> * mesh,HbrVertex<T> * vertex,bool next,float weight,T * data)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865897)

Комментарий исходника

```
Helper routine for subclasses: for a given vertex with a crease
mask, adds contributions from the two crease edges
```

<a id="sym-1865886"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SmoothSubdivisionVertexOperator::SmoothSubdivisionVertexOperator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 105 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SmoothSubdivisionVertexOperator::SmoothSubdivisionVertexOperator(T * data,bool meshHasEdits,float weight)
```

AST · строки 105–110

```
106 Инициализирует — : m_data(data), m_meshHasEdits(meshHasEdits), m_weight(weight)
109 Пустое тело функции.
```

<a id="sym-1865887"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SmoothSubdivisionVertexOperator::operator () 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 111 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SmoothSubdivisionVertexOperator::operator () (HbrVertex<T> & vertex)
```

AST · строки 111–117

```
113 Если (m_meshHasEdits)
114   Вызывает vertex.GuaranteeNeighbors()
116 Вызывает m_data->AddWithWeight(vertex.GetData(), m_weight)
```

<a id="sym-1865888"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::CreaseSubdivisionHalfedgeOperator::CreaseSubdivisionHalfedgeOperator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 127 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::CreaseSubdivisionHalfedgeOperator::CreaseSubdivisionHalfedgeOperator(HbrVertex<T> * vertex,T * data,bool meshHasEdits,bool next,float weight)
```

AST · строки 127–135

```
128 Инициализирует — : m_vertex(vertex), m_data(data), m_meshHasEdits(meshHasEdits), m_next(next), m_weight(weight), m_count(0)
134 Пустое тело функции.
```

<a id="sym-1865889"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::CreaseSubdivisionHalfedgeOperator::operator () 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 136 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::CreaseSubdivisionHalfedgeOperator::operator () (HbrHalfedge<T> & edge)
```

AST · строки 136–147

```
137 Если (m_count < 2 && edge.IsSharp(m_next))
138   Объявляет — HbrVertex<T>* a = edge.GetDestVertex();
139   Если (a == m_vertex)
139     Записывает в a значение edge.GetOrgVertex()
141   Если (m_meshHasEdits)
142     Вызывает a->GuaranteeNeighbors()
144   Вызывает m_data->AddWithWeight(a->GetData(), m_weight)
145   Операция — m_count++
```

<a id="sym-1865890"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::RefineFaceAtVertexOperator::RefineFaceAtVertexOperator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 161 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::RefineFaceAtVertexOperator::RefineFaceAtVertexOperator(HbrSubdivision<T> * subdivision,HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

AST · строки 161–166

```
162 Инициализирует — : m_subdivision(subdivision), m_mesh(mesh), m_vertex(vertex)
165 Пустое тело функции.
```

<a id="sym-1865891"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::RefineFaceAtVertexOperator::operator () 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 167 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::RefineFaceAtVertexOperator::operator () (HbrFace<T> & face)
```

Передаёт управление m_subdivision->RefineFaceAtVertex с аргументами m_mesh, &face, m_vertex. Сам вызов записан как отдельная инструкция.

AST · строки 167–169

```
168 Вызывает m_subdivision->RefineFaceAtVertex(m_mesh, &face, m_vertex)
```

<a id="sym-1865892"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::RefineAtVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 180 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::RefineAtVertex(HbrMesh<T> * mesh,HbrVertex<T> * vertex)
```

AST · строки 180–184

```
181 Вызывает GuaranteeNeighbors(mesh, vertex)
182 Объявляет — RefineFaceAtVertexOperator op(this, mesh, vertex);
183 Вызывает vertex->ApplyOperatorSurroundingFaces(op)
```

<a id="sym-1865893"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SubdivideCreaseWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 188 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SubdivideCreaseWeight(HbrHalfedge<T> * edge,HbrVertex<T> * vertex,HbrHalfedge<T> * subedge)
```

AST · строки 188–255

```
190 Объявляет — float sharpness = edge->GetSharpness();
194 Если (sharpness >= HbrHalfedge<T>::k_InfinitelySharp)
195   Вызывает subedge->SetSharpness(HbrHalfedge<T>::k_InfinitelySharp)
200 Иначе
200   Если (creaseSubdivision == HbrSubdivision<T>::k_CreaseChaikin)
202     Объявляет — float childsharp = 0.0f;
204     Объявляет — int n = 0;
208     Операция — class ChaikinEdgeCreaseOperator : public HbrHalfedgeOperator<T> { public: ChaikinEdgeCreaseOperator( HbrHalfedge<T> const * edge, float & childsharp, int & count) : m_edge(edge), m_childsharp(childsharp), m_count(count) { } virtual void operator() (HbrHalfedge<T> &edge) { // Skip original edge or it's opposite if ((&edge==m_edge) || (&edge==m_edge->GetOpposite())) return; if (edge.GetSharpness() > HbrHalfedge<T>::k_Smooth) { m_childsharp += edge.GetSharpness(); ++m_count; } } private: HbrHalfedge<T> const * m_edge; float & m_childsharp; int & m_count; }
232     Объявляет — ChaikinEdgeCreaseOperator op(edge, childsharp, n);
233     Вызывает vertex->GuaranteeNeighbors()
234     Вызывает vertex->ApplyOperatorSurroundingEdges(op)
236     Если (n)
237       Записывает в childsharp значение childsharp * 0.25f / float(n)
241     Обновляет childsharp операцией += с sharpness * 0.75f
242     Обновляет childsharp операцией -= с 1.0f
243     Если (childsharp < (float) HbrHalfedge<T>::k_Smooth)
244       Записывает в childsharp значение (float) HbrHalfedge<T>::k_Smooth
246     Вызывает subedge->SetSharpness(childsharp)
248   Иначе
249     Обновляет sharpness операцией -= с 1.0f
250     Если (sharpness < (float) HbrHalfedge<T>::k_Smooth)
251       Записывает в sharpness значение (float) HbrHalfedge<T>::k_Smooth
253     Вызывает subedge->SetSharpness(sharpness)
```

<a id="sym-1865894"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SubdivideCreaseWeight::ChaikinEdgeCreaseOperator::ChaikinEdgeCreaseOperator

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 211 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SubdivideCreaseWeight::ChaikinEdgeCreaseOperator::ChaikinEdgeCreaseOperator(HbrHalfedge<T> const * edge,float & childsharp,int & count)
```

AST · строки 211–213

```
212 Инициализирует — : m_edge(edge), m_childsharp(childsharp), m_count(count)
213 Пустое тело функции.
```

<a id="sym-1865895"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SubdivideCreaseWeight::ChaikinEdgeCreaseOperator::operator () 

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 215 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::SubdivideCreaseWeight::ChaikinEdgeCreaseOperator::operator () (HbrHalfedge<T> & edge)
```

AST · строки 215–224

```
218 Если ((&edge==m_edge) || (&edge==m_edge->GetOpposite()))
219   Завершает вызов без значения
220 Если (edge.GetSharpness() > HbrHalfedge<T>::k_Smooth)
221   Обновляет m_childsharp операцией += с edge.GetSharpness()
222   Операция — ++m_count
```

<a id="sym-1865896"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::AddSurroundingVerticesWithWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 259 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::AddSurroundingVerticesWithWeight(HbrMesh<T> * mesh,HbrVertex<T> * vertex,float weight,T * data)
```

AST · строки 259–262

```
260 Объявляет — SmoothSubdivisionVertexOperator op(data, mesh->HasVertexEdits(), weight);
261 Вызывает vertex->ApplyOperatorSurroundingVertices(op)
```

<a id="sym-1865897"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::AddCreaseEdgesWithWeight

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/subdivision.h, строка 266 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrSubdivision::AddCreaseEdgesWithWeight(HbrMesh<T> * mesh,HbrVertex<T> * vertex,bool next,float weight,T * data)
```

AST · строки 266–269

```
267 Объявляет — CreaseSubdivisionHalfedgeOperator op(vertex, data, mesh->HasVertexEdits(), next, weight);
268 Вызывает vertex->ApplyOperatorSurroundingEdges(op)
```

<a id="sym-1865898"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::HbrVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 33 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::HbrVertex()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865976)

<a id="sym-1865899"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::HbrVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 34 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::HbrVertex(int vid,const T & data,int fvarwidth)
```

Передаёт управление Initialize с аргументами vid, data, fvarwidth. Сам вызов записан как отдельная инструкция.

AST · строки 34–36

```
35 Вызывает Initialize(vid, data, fvarwidth)
```

<a id="sym-1865900"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Initialize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 37 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Initialize(int vid,const T & data,int fvarwidth)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865977)

<a id="sym-1865901"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::~HbrVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 38 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::~HbrVertex()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865978)

<a id="sym-1865902"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Destroy

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 39 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Destroy(HbrMesh<T> * mesh=0)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865979)

<a id="sym-1865903"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::AddIncidentEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 42 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::AddIncidentEdge(HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865980)

Комментарий исходника

```
Registers an incident edge with the vertex
```

<a id="sym-1865904"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::RemoveIncidentEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 45 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::RemoveIncidentEdge(HbrHalfedge<T> * edge)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865981)

Комментарий исходника

```
Unregister an incident edge with the vertex
```

<a id="sym-1865905"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::EdgeRemovalWillMakeSingular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 49 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::EdgeRemovalWillMakeSingular(HbrHalfedge<T> * edge) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865982)

Комментарий исходника

```
Checks if removal of the indicated incident edge will result
in a singular vertex
```

<a id="sym-1865906"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Finish

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 52 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Finish()
```

[Разбор связанной реализации](symbols-1866.md#sym-1865983)

Комментарий исходника

```
Sets up vertex flags after the vertex has been bound to a mesh
```

<a id="sym-1865907"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 55 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetValence() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865984)

Комментарий исходника

```
Compute the valence of this vertex
```

<a id="sym-1865908"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetCoarseValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 59 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetCoarseValence() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865985)

Комментарий исходника

```
Compute the valence of this vertex including only edges which
are "coarse" (highest level edges)
```

<a id="sym-1865909"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 62 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetID() const
```

AST · строки 62–62

```
62 Возвращает id
```

<a id="sym-1865910"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 65 · function

```
T & OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetData()
```

Границы Ctags · строки 65–65

```
65 Возвращает data
```

<a id="sym-1865911"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 68 · function

```
const T & OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetData() const
```

Границы Ctags · строки 68–68

```
68 Возвращает data
```

<a id="sym-1865912"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFVarData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 77 · prototype

```
HbrFVarData<T> & OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFVarData(const HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865986)

Комментарий исходника

```
Returns the facevarying data which is matched to the face.
This may either be the "generic" facevarying item (fvardata, so
data.GetFace() == face) or one specifically registered to the
face (in the middle of morefvardata, so data.GetFace() ==
face). If we require storage for a facevarying data designed to
store discontinuous values for this face, we must have called
NewFVarData before GetFVarData will give it to us.
```

<a id="sym-1865913"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::NewFVarData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 80 · prototype

```
HbrFVarData<T> & OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::NewFVarData(const HbrFace<T> * face)
```

[Разбор связанной реализации](symbols-1866.md#sym-1865987)

Комментарий исходника

```
Returns new facevarying data matched to the face
```

<a id="sym-1865914"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 83 · prototype

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFace() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865988)

Комментарий исходника

```
Return any incident face attached to the vertex
```

<a id="sym-1865915"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 86 · prototype

```
HbrMesh<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMesh() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865989)

Комментарий исходника

```
Return the mesh to which this vertex belongs
```

<a id="sym-1865916"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 89 · prototype

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetEdge(const HbrVertex<T> * dest) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865990)

Комментарий исходника

```
Return an edge connected to dest
```

<a id="sym-1865917"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 92 · prototype

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetEdge(int dest) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865991)

Комментарий исходника

```
Return an edge connected to vertex with id dest
```

<a id="sym-1865918"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetNextEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 101 · prototype

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetNextEdge(const HbrHalfedge<T> * edge) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865992)

Комментарий исходника

```
Given an edge, returns the next edge in counterclockwise order
around this vertex. Note well: this is only the next halfedge,
which means that all edges returned by this function are
guaranteed to have the same origin vertex (ie this vertex).  In
boundary cases if you are interested in all edges you will not
get the last edge with this function. For that reason,
GetSurroundingEdges is preferred.
```

<a id="sym-1865919"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetPreviousEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 105 · prototype

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetPreviousEdge(const HbrHalfedge<T> * edge) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865993)

Комментарий исходника

```
Given an edge, returns the previous edge (ie going clockwise)
around this vertex
```

<a id="sym-1865920"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEONext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 114 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEONext(const HbrVertex<T> * dest) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865994)

Комментарий исходника

```
Quadedge-like algebra subset. Since we are dealing with
halfedges and not symmetric edges, these functions accept a
destination vertex which indicates the (possibly imaginary)
halfedge we are considering, and return the destination vertex
of the desired (also possibly imaginary) halfedge. Also,
currently they are potentially very inefficient and should be
avoided.
```

<a id="sym-1865921"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEONext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 115 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEONext(const HbrHalfedge<T> * edge) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865995)

<a id="sym-1865922"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEOPrev

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 116 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEOPrev(const HbrHalfedge<T> * edge) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865997)

<a id="sym-1865923"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEOPrev

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 117 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEOPrev(const HbrVertex<T> * dest) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865996)

<a id="sym-1865924"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQELNext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 118 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQELNext(const HbrVertex<T> * dest) const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865998)

<a id="sym-1865925"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::OnBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 121 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::OnBoundary() const
```

[Разбор связанной реализации](symbols-1866.md#sym-1865999)

Комментарий исходника

```
Returns true if the vertex is on a boundary edge
```

<a id="sym-1865926"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarSmooth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 125 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarSmooth(int datum)
```

[Разбор связанной реализации](symbols-1866.md#sym-1866000)

Комментарий исходника

```
Returns true if the vertex has a facevarying mask which is
smooth (0).
```

<a id="sym-1865927"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarAllSmooth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 129 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarAllSmooth()
```

[Разбор связанной реализации](symbols-1867.md#sym-1866001)

Комментарий исходника

```
Returns true if all facevarying data has facevarying mask which
is smooth
```

<a id="sym-1865928"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarDart

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 133 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarDart(int datum)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866002)

Комментарий исходника

```
Returns true if the vertex has a facevarying mask which is dart
(1).
```

<a id="sym-1865929"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarCorner

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 139 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarCorner(int datum)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866003)

Комментарий исходника

```
Returns true if the vertex is a facevarying corner for any
incident face, where "cornerness" is defined as having two
incident edges that make up a face both being facevarying
edges.
```

<a id="sym-1865930"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 142 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetSharpness() const
```

AST · строки 142–142

```
142 Возвращает sharpness
```

<a id="sym-1865931"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 145 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetSharpness(float sharp)
```

AST · строки 145–145

```
145 Записывает в sharpness значение sharp
145 Вызывает ClearMask()
```

<a id="sym-1865932"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 150 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsSharp(bool next) const
```

AST · строки 150–150

```
150 Возвращает (next ? (sharpness > 0.0f) : (sharpness >= 1.0f))
```

<a id="sym-1865933"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ClearMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 154 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ClearMask()
```

AST · строки 154–156

```
155 Записывает в mask0 значение mask1 = 0
155 Записывает в validmask значение 0
155 Записывает в volatil значение 0
```

<a id="sym-1865934"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 161 · prototype

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMask(bool next)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866004)

Комментарий исходника

```
Returns the integer mask of the vertex at the current level of
subdivision (next = false) or at the next level of subdivision
(next = true)
```

<a id="sym-1865935"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFVarMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 164 · prototype

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFVarMask(int datum)
```

[Разбор связанной реализации](symbols-1867.md#sym-1866005)

Комментарий исходника

```
Returns the facevarying integer mask of the vertex
```

<a id="sym-1865936"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFractionalMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 170 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFractionalMask() const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866006)

Комментарий исходника

```
Computes the "fractional mask" of the vertex at the current
subdivision level, based on the fractional sharpnesses of any
adjacent sharp edges. The fractional mask is a value between 0
and 1
```

<a id="sym-1865937"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsSingular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 174 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsSingular() const
```

Результат определяет оператор > для левого операнда nIncidentEdges и правого операнда 1.

AST · строки 174–174

```
174 Возвращает nIncidentEdges > 1
```

<a id="sym-1865938"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetSurroundingEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 182 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetSurroundingEdges(OutputIterator edges) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866007)

Комментарий исходника

```
Collect the ring of edges around this vertex. Note well: not
all edges in this list will have an orientation where the
origin of the edge is this vertex!  This function requires an
output iterator; to get the edges into a std::vector, use
GetSurroundingEdges(std::back_inserter(myvector))
```

<a id="sym-1865939"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingEdges

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 186 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingEdges(HbrHalfedgeOperator<T> & op) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866008)

Комментарий исходника

```
Apply an edge operator to each edge in the ring of edges
around this vertex
```

<a id="sym-1865940"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetSurroundingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 193 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetSurroundingVertices(OutputIterator vertices) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866009)

Комментарий исходника

```
Collect the ring of vertices around this vertex (the ones that
share an edge with this vertex). This function requires an
output iterator; to get the vertices into a std::vector, use
GetSurroundingVertices(std::back_inserter(myvector))
```

<a id="sym-1865941"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 197 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingVertices(HbrVertexOperator<T> & op) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866010)

Комментарий исходника

```
Apply a vertex operator to each vertex in the ring of vertices
around this vertex
```

<a id="sym-1865942"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 200 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ApplyOperatorSurroundingFaces(HbrFaceOperator<T> & op) const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866011)

Комментарий исходника

```
Applys an operator to the ring of faces around this vertex
```

<a id="sym-1865943"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetParentEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 203 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetParentEdge() const
```

AST · строки 203–203

```
203 Возвращает (parentType == k_ParentEdge ? parent.edge : 0)
```

<a id="sym-1865944"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetParentFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 204 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetParentFace() const
```

AST · строки 204–204

```
204 Возвращает (parentType == k_ParentFace ? parent.face : 0)
```

<a id="sym-1865945"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetParentVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 205 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetParentVertex() const
```

AST · строки 205–205

```
205 Возвращает (parentType == k_ParentVertex ? parent.vertex : 0)
```

<a id="sym-1865946"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetParent

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 208 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetParent(HbrHalfedge<T> * edge)
```

AST · строки 208–208

```
208 Вызывает assert(!edge || !parent.vertex)
208 Записывает в parentType значение k_ParentEdge
208 Записывает в parent.edge значение edge
```

<a id="sym-1865947"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetParent

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 209 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetParent(HbrFace<T> * face)
```

AST · строки 209–209

```
209 Вызывает assert(!face || !parent.vertex)
209 Записывает в parentType значение k_ParentFace
209 Записывает в parent.face значение face
```

<a id="sym-1865948"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetParent

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 210 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetParent(HbrVertex<T> * vertex)
```

AST · строки 210–210

```
210 Вызывает assert(!vertex || !parent.vertex)
210 Записывает в parentType значение k_ParentVertex
210 Записывает в parent.vertex значение vertex
```

<a id="sym-1865949"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Subdivide

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 213 · prototype

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Subdivide()
```

[Разбор связанной реализации](symbols-1867.md#sym-1866012)

Комментарий исходника

```
Subdivides the vertex and returns the child vertex
```

<a id="sym-1865950"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Refine

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 216 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Refine()
```

[Разбор связанной реализации](symbols-1867.md#sym-1866013)

Комментарий исходника

```
Refines the ring of faces around this vertex
```

<a id="sym-1865951"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GuaranteeNeighbors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 219 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GuaranteeNeighbors()
```

[Разбор связанной реализации](symbols-1867.md#sym-1866014)

Комментарий исходника

```
Make sure the vertex has all faces in the ring around it
```

<a id="sym-1865952"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::UnGuaranteeNeighbors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 223 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::UnGuaranteeNeighbors()
```

AST · строки 223–227

```
224 Записывает в neighborsguaranteed значение 0
226 Записывает в validmask значение 0
```

<a id="sym-1865953"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::HasChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 230 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::HasChild() const
```

Результат определяет оператор != для левого операнда vchild и правого операнда -1.

AST · строки 230–230

```
230 Возвращает vchild!=-1
```

<a id="sym-1865954"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::RemoveChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 233 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::RemoveChild()
```

Выполняет присваивание vchild из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–233

```
233 Записывает в vchild значение -1
```

<a id="sym-1865955"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsReferenced

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 237 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsReferenced() const
```

Результат определяет оператор != для левого операнда references и правого операнда 0.

AST · строки 237–237

```
237 Возвращает references != 0
```

<a id="sym-1865956"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsExtraordinary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 240 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsExtraordinary() const
```

AST · строки 240–240

```
240 Возвращает extraordinary
```

<a id="sym-1865957"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetExtraordinary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 243 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetExtraordinary()
```

Выполняет присваивание extraordinary из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–243

```
243 Записывает в extraordinary значение 1
```

<a id="sym-1865958"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsVolatile

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 247 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsVolatile()
```

AST · строки 247–247

```
247 Если (!validmask)
247   Вызывает GetMask(false)
247 Возвращает volatil
```

<a id="sym-1865959"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsCollected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 250 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsCollected() const
```

AST · строки 250–250

```
250 Возвращает collected
```

<a id="sym-1865960"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetCollected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 251 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetCollected()
```

Выполняет присваивание collected из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–251

```
251 Записывает в collected значение 1
```

<a id="sym-1865961"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ClearCollected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 252 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ClearCollected()
```

Выполняет присваивание collected из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–252

```
252 Записывает в collected значение 0
```

<a id="sym-1865962"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::HasVertexEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 255 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::HasVertexEdit() const
```

AST · строки 255–255

```
255 Возвращает hasvertexedit
```

<a id="sym-1865963"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetVertexEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 256 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetVertexEdit()
```

Выполняет присваивание hasvertexedit из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–256

```
256 Записывает в hasvertexedit значение 1
```

<a id="sym-1865964"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ClearVertexEdit

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 257 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::ClearVertexEdit()
```

Выполняет присваивание hasvertexedit из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–257

```
257 Записывает в hasvertexedit значение 0
```

<a id="sym-1865965"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMemStats

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 260 · prototype

```
unsigned long OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMemStats() const
```

[Разбор связанной реализации](symbols-1867.md#sym-1866015)

Комментарий исходника

```
Returns memory statistics
```

<a id="sym-1865966"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsConnected

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 264 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsConnected() const
```

Результат определяет оператор > для левого операнда nIncidentEdges и правого операнда 0.

AST · строки 264–264

```
264 Возвращает nIncidentEdges > 0
```

<a id="sym-1865967"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetIncidentEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 268 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetIncidentEdge() const
```

AST · строки 268–276

```
269 Если (nIncidentEdges > 1)
270   Возвращает incident.edges[0]
271 Иначе
271   Если (nIncidentEdges == 1)
272     Возвращает incident.edge
273   Иначе
274     Возвращает 0
```

<a id="sym-1865968"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IncrementUsage

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 288 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IncrementUsage()
```

AST · строки 288–288

```
288 Операция — used++
```

<a id="sym-1865969"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::DecrementUsage

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 291 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::DecrementUsage()
```

AST · строки 291–291

```
291 Операция — used--
```

<a id="sym-1865970"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsUsed

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 294 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsUsed() const
```

AST · строки 294–294

```
294 Возвращает used || (vchild != -1)
```

<a id="sym-1865971"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetNext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 297 · function

```
HbrVertex<T> * & OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetNext()
```

Границы Ctags · строки 297–297

```
297 Возвращает parent.vertex
```

<a id="sym-1865972"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetClientData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 300 · function

```
void * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetClientData(HbrMesh<T> * mesh) const
```

Возвращает результат mesh->GetVertexClientData с аргументами id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–302

```
301 Возвращает mesh->GetVertexClientData(id)
```

<a id="sym-1865973"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetClientData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 305 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::SetClientData(HbrMesh<T> * mesh,void * data)
```

Передаёт управление mesh->SetVertexClientData с аргументами id, data. Сам вызов записан как отдельная инструкция.

AST · строки 305–307

```
306 Вызывает mesh->SetVertexClientData(id, data)
```

<a id="sym-1865974"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::splitSingular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 315 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::splitSingular()
```

[Разбор связанной реализации](symbols-1867.md#sym-1866016)

Комментарий исходника

```
Splits a singular vertex into multiple nonsingular vertices
```

<a id="sym-1865975"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::adaptiveFlags::adaptiveFlags

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 401 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::adaptiveFlags::adaptiveFlags()
```

AST · строки 401–401

```
401 Инициализирует — : isTagged(0), wasTagged(0)
401 Пустое тело функции.
```

<a id="sym-1865976"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::HbrVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 409 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::HbrVertex()
```

AST · строки 409–417

```
409 Инициализирует — : morefvar(0), id(-1), references(0), used(0), sharpness(0.0f), vchild(-1), nIncidentEdges(0), extraordinary(0), validmask(0), volatil(0), neighborsguaranteed(0), collected(0), hasvertexedit(0), editsapplied(0), destroyed(0), parentType(k_ParentNone)
414 Вызывает ClearMask()
415 Записывает в parent.vertex значение 0
416 Записывает в incident.edge значение 0
```

<a id="sym-1865977"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Initialize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 421 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Initialize(int vid,const T & vdata,int fvarwidth)
```

AST · строки 421–449

```
422 Записывает в data значение vdata
423 Записывает в morefvar значение 0
424 Записывает в id значение vid
425 Записывает в references значение 0
426 Записывает в used значение 0
427 Записывает в extraordinary значение 0
428 Вызывает ClearMask()
429 Записывает в neighborsguaranteed значение 0
430 Записывает в collected значение 0
431 Записывает в hasvertexedit значение 0
432 Записывает в editsapplied значение 0
433 Записывает в destroyed значение 0
434 Записывает в sharpness значение 0.0f
435 Записывает в nIncidentEdges значение 0
436 Записывает в vchild значение -1
437 Вызывает assert(!parent.vertex)
438 Записывает в parentType значение k_ParentVertex
439 Записывает в parent.vertex значение 0
441 Если (fvarwidth)
446   Объявляет — char *buffer = ((char*) this + sizeof(*this));
447   Операция — new (buffer) HbrFVarData<T>()
```

<a id="sym-1865978"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::~HbrVertex

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 452 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::~HbrVertex()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 452–454

```
453 Вызывает Destroy()
```

<a id="sym-1865979"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Destroy

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 458 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Destroy(HbrMesh<T> * mesh)
```

AST · строки 458–492

```
459 Если (!destroyed)
462   Вызывает assert(references == 0)
465   Если (parentType == k_ParentEdge && parent.edge)
466     Вызывает parent.edge->RemoveChild()
467     Записывает в parent.edge значение 0
468   Иначе
468     Если (parentType == k_ParentFace && parent.face)
469       Вызывает parent.face->RemoveChild()
470       Записывает в parent.face значение 0
471     Иначе
471       Если (parentType == k_ParentVertex && parent.vertex)
472         Вызывает parent.vertex->RemoveChild()
473         Записывает в parent.vertex значение 0
477   Если (vchild != -1)
478     Если (mesh)
479       Объявляет — HbrVertex<T> *vchildVert = mesh->GetVertex(vchild);
480       Вызывает vchildVert->SetParent(static_cast<HbrVertex*>(0))
482     Записывает в vchild значение -1
487   Если (morefvar)
488     Вызывает free(morefvar)
490   Записывает в destroyed значение 1
```

<a id="sym-1865980"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::AddIncidentEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 496 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::AddIncidentEdge(HbrHalfedge<T> * edge)
```

AST с фрагментами · строки 496–664

```
497 Вызывает assert(edge->GetOrgVertex() == this)
503 Объявляет — int i;
504 Объявляет — unsigned short newEdgeCount = 0;
505 Объявляет — bool edgeFound = false;
506 Объявляет — HbrHalfedge<T>** incidentEdges = (nIncidentEdges > 1) ? incident.edges : &incident.edge;
509 Цикл — for (i = 0; i < nIncidentEdges; ++i)
510   Если (incidentEdges[i] == edge)
511     Записывает в edgeFound значение true
513   Если (incidentEdges[i]->IsBoundary())
514     Записывает в incidentEdges[newEdgeCount++] значение incidentEdges[i]
515   Иначе
521     Объявляет — HbrHalfedge<T>* start = incidentEdges[i];
522     Объявляет — HbrHalfedge<T>* edge = start;
523     Объявляет — bool prevmatch = false;
524     Тело цикла — do
525       Записывает в edge значение GetNextEdge(edge)
529       Цикл — for (int j = 0; j < i; ++j)
530         Если (incidentEdges[j] == edge)
531           Записывает в prevmatch значение true
532           Выходит из ближайшего цикла или switch — break;
524     Условие продолжения — (!prevmatch && edge && edge != start)
536     Если (!prevmatch && edge && edge == start)
538       Записывает в incidentEdges[newEdgeCount++] значение incidentEdges[i]
548 Если (newEdgeCount == 0)
549   Если (!(edgeFound && nIncidentEdges == 1))
550     Если (nIncidentEdges > 1)
551       Операция — delete [] incidentEdges
553     Записывает в incidentEdges значение &incident.edge
554     Записывает в incidentEdges[0] значение edge
555     Записывает в nIncidentEdges значение 1
562 Иначе
562   Если (edge->IsBoundary())
563     Если (!edgeFound)
565       Если (newEdgeCount + 1 != nIncidentEdges)
566         Объявляет — HbrHalfedge<T>** newIncidentEdges = 0;
567         Если (newEdgeCount + 1 > 1)
568           Записывает в newIncidentEdges значение new HbrHalfedge<T>
569         Иначе
570           Записывает в newIncidentEdges значение &incident.edge
572         Цикл — for (i = 0; i < newEdgeCount; ++i)
573           Записывает в newIncidentEdges[i] значение incidentEdges[i]
575         Если (nIncidentEdges > 1)
576           Операция — delete[] incidentEdges
578         Записывает в nIncidentEdges значение newEdgeCount + 1
579         Записывает в incidentEdges значение newIncidentEdges
580         Если (nIncidentEdges > 1)
581           Записывает в incident.edges значение newIncidentEdges
584       Записывает в incidentEdges[newEdgeCount] значение edge
585     Иначе
589       Если (newEdgeCount != nIncidentEdges)
590         Объявляет — HbrHalfedge<T>** newIncidentEdges = 0;
591         Если (newEdgeCount > 1)
592           Записывает в newIncidentEdges значение new HbrHalfedge<T>
593         Иначе
594           Записывает в newIncidentEdges значение &incident.edge
596         Цикл — for (i = 0; i < newEdgeCount; ++i)
597           Записывает в newIncidentEdges[i] значение incidentEdges[i]
599         Если (nIncidentEdges > 1)
600           Операция — delete[] incidentEdges
602         Записывает в nIncidentEdges значение newEdgeCount
603         Записывает в incidentEdges значение newIncidentEdges
604         Если (nIncidentEdges > 1)
605           Записывает в incident.edges значение newIncidentEdges
610   Иначе
613     Если (newEdgeCount != nIncidentEdges)
614       Объявляет — HbrHalfedge<T>** newIncidentEdges = 0;
615       Если (newEdgeCount > 1)
616         Записывает в newIncidentEdges значение new HbrHalfedge<T>
617       Иначе
618         Записывает в newIncidentEdges значение &incident.edge
620       Цикл — for (i = 0; i < newEdgeCount; ++i)
621         Записывает в newIncidentEdges[i] значение incidentEdges[i]
623       Если (nIncidentEdges > 1)
624         Операция — delete[] incidentEdges
626       Записывает в nIncidentEdges значение newEdgeCount
627       Записывает в incidentEdges значение newIncidentEdges
628       Если (nIncidentEdges > 1)
629         Записывает в incident.edges значение newIncidentEdges
638 Если (!incidentEdges[0]->IsBoundary())
639   Объявляет — HbrHalfedge<T>* start = GetIncidentEdge();
640   Записывает в incidentEdges[0] значение start
641   Объявляет — HbrFacePath incidentEdgePath = incidentEdges[0]->GetFace()->GetPath();
642   Объявляет — HbrHalfedge<T>* e = GetNextEdge(start);
643   Цикл с условием — while (e)
644     Если (e == start)
644       Выходит из ближайшего цикла или switch — break;
645     Объявляет — HbrFacePath ePath = e->GetFace()->GetPath();
646     Если (ePath < incidentEdgePath)
647       Записывает в incidentEdges[0] значение e
648       Записывает в incidentEdgePath значение ePath
650     Объявляет — HbrHalfedge<T>* next = GetNextEdge(e);
651     Если (!next)
652       Записывает в e значение e->GetPrev()
653       Если (e->GetFace()->GetPath() < incidentEdges[0]->GetFace()->GetPath())
654         Записывает в incidentEdges[0] значение e
656       Выходит из ближайшего цикла или switch — break;
657     Иначе
658       Записывает в e значение next
663 Операция — references++
```

<a id="sym-1865981"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::RemoveIncidentEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 668 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::RemoveIncidentEdge(HbrHalfedge<T> * edge)
```

AST с фрагментами · строки 668–779

```
670 Объявляет — int i, j;
671 Объявляет — HbrHalfedge<T>** incidentEdges = (nIncidentEdges > 1) ? incident.edges : &incident.edge;
674 Операция — references--
675 Если (references)
677   Объявляет — HbrHalfedge<T>* next;
681   Объявляет — bool edgeFound = false;
682   Записывает в next значение GetNextEdge(edge)
684   Цикл — for (i = 0; i < nIncidentEdges; ++i)
685     Если (incidentEdges[i] == edge)
689       Если (next)
690         Записывает в incidentEdges[i] значение next
692         Завершает вызов без значения
697       Записывает в edgeFound значение true
698       Выходит из ближайшего цикла или switch — break;
703   Если (edgeFound)
704     Вызывает assert(nIncidentEdges > 1)
706     Объявляет — HbrHalfedge<T>** newIncidentEdges = 0;
707     Если (nIncidentEdges - 1 > 1)
708       Записывает в newIncidentEdges значение new HbrHalfedge<T>
709     Иначе
710       Записывает в newIncidentEdges значение &incident.edge
712     Записывает в j значение 0
713     Цикл — for (i = 0; i < nIncidentEdges; ++i)
714       Если (incidentEdges[i] != edge)
715         Записывает в newIncidentEdges[j++] значение incidentEdges[i]
718     Вызывает assert(j == nIncidentEdges - 1)
719     Если (nIncidentEdges > 1)
720       Операция — delete[] incidentEdges
722     Операция — nIncidentEdges--
723     Если (nIncidentEdges > 1)
724       Записывает в incident.edges значение newIncidentEdges
726     Завершает вызов без значения
733   Иначе
733     Если (nIncidentEdges == 1 && !incidentEdges[0]->IsBoundary())
734       Если (next)
735         Записывает в incidentEdges[0] значение next
736       Иначе
739         Операция — std::cout << "Could not split cycle!\n"
740         Вызывает assert(0)
753     Иначе
753       Если (!edge->IsBoundary() && next)
754         Объявляет — HbrHalfedge<T>** newIncidentEdges = 0;
755         Если (nIncidentEdges + 1 > 1)
756           Записывает в newIncidentEdges значение new HbrHalfedge<T>
757         Иначе
758           Записывает в newIncidentEdges значение &incident.edge
760         Цикл — for (i = 0; i < nIncidentEdges; ++i)
761           Записывает в newIncidentEdges[i] значение incidentEdges[i]
763         Записывает в newIncidentEdges[nIncidentEdges] значение next
764         Если (nIncidentEdges > 1)
765           Операция — delete[] incidentEdges
767         Операция — nIncidentEdges++
768         Если (nIncidentEdges > 1)
769           Записывает в incident.edges значение newIncidentEdges
772 Иначе
774   Если (nIncidentEdges > 1)
775     Операция — delete[] incidentEdges
777   Записывает в nIncidentEdges значение 0
```

<a id="sym-1865982"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::EdgeRemovalWillMakeSingular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 783 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::EdgeRemovalWillMakeSingular(HbrHalfedge<T> * edge) const
```

AST · строки 783–814

```
785 Если (references <= 1 || nIncidentEdges <= 0)
786   Возвращает false
792 Иначе
792   Если (nIncidentEdges > 1)
793     Возвращает true
798   Иначе
798     Если (nIncidentEdges == 1 && incident.edge == edge)
799       Возвращает false
807     Иначе
807       Если (!GetIncidentEdge()->IsBoundary())
808         Возвращает false
809       Иначе
809         Если (GetNextEdge(edge))
810           Возвращает true
811         Иначе
812           Возвращает false
```

<a id="sym-1865983"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Finish

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 818 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::Finish()
```

AST · строки 818–827

```
819 Записывает в extraordinary значение false
820 Если (HbrMesh<T>* mesh = GetMesh())
821   Если (IsSingular())
821     Вызывает splitSingular()
822   Вызывает assert(!IsSingular())
823   Если (mesh->GetSubdivision())
824     Записывает в extraordinary значение mesh->GetSubdivision()->VertexIsExtraordinary(mesh, this)
```

<a id="sym-1865984"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 831 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetValence() const
```

AST · строки 831–845

```
832 Объявляет — int valence = 0;
833 Вызывает assert(!IsSingular())
834 Объявляет — HbrHalfedge<T>* start = (nIncidentEdges > 1) ? incident.edges[0] : incident.edge;
836 Объявляет — HbrHalfedge<T>* edge = start;
837 Если (edge)
837   Тело цикла — do
838     Операция — valence++
839     Записывает в edge значение GetNextEdge(edge)
837   Условие продолжения — (edge && edge != start)
843 Если (!edge)
843   Операция — valence++
844 Возвращает valence
```

<a id="sym-1865985"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetCoarseValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 849 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetCoarseValence() const
```

AST · строки 849–866

```
850 Объявляет — int valence = 0;
851 Вызывает assert(!IsSingular())
852 Объявляет — HbrHalfedge<T>* start = (nIncidentEdges > 1) ? incident.edges[0] : incident.edge;
854 Объявляет — HbrHalfedge<T>* edge = start;
855 Если (edge)
855   Тело цикла — do
856     Если (edge->IsCoarse())
857       Операция — valence++
859     Записывает в edge значение GetNextEdge(edge)
855   Условие продолжения — (edge && edge != start)
864 Если (!edge)
864   Операция — valence++
865 Возвращает valence
```

<a id="sym-1865986"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFVarData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 870 · function

```
HbrFVarData<T> & OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFVarData(const HbrFace<T> * face)
```

AST · строки 870–886

```
873 Если (morefvar)
874   Объявляет — size_t fvtsize = sizeof(HbrFVarData<T>) + sizeof(float) * (GetMesh()->GetTotalFVarWidth() - 1);
875   Объявляет — HbrFVarData<T> *fvt = (HbrFVarData<T> *)((char *) morefvar + sizeof(int));
876   Цикл — for (int i = 0; i < morefvar->count; ++i)
877     Если (fvt->GetFaceID() == face->GetID())
878       Возвращает *fvt
880     Записывает в fvt значение (HbrFVarData<T>*)((char*) fvt + fvtsize)
885 Возвращает *((HbrFVarData<T>*) ((char*) this + sizeof(*this)))
```

<a id="sym-1865987"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::NewFVarData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 890 · function

```
HbrFVarData<T> & OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::NewFVarData(const HbrFace<T> * face)
```

AST · строки 890–919

```
891 Объявляет — const int fvarwidth = GetMesh()->GetTotalFVarWidth();
892 Объявляет — size_t fvtsize = sizeof(HbrFVarData<T>) + (fvarwidth - 1) * sizeof(float);
893 Если (morefvar)
894   Объявляет — struct morefvardata *newmorefvar = (struct morefvardata *) malloc(sizeof(int) + (morefvar->count + 1) * fvtsize);
896   Объявляет — HbrFVarData<T> *newfvt = (HbrFVarData<T> *)((char *) newmorefvar + sizeof(int));
897   Объявляет — HbrFVarData<T> *oldfvt = (HbrFVarData<T> *)((char *) morefvar + sizeof(int));
898   Цикл — for (int i = 0; i < morefvar->count; ++i)
899     Операция — new (newfvt) HbrFVarData<T>()
900     Вызывает newfvt->SetAllData(fvarwidth, oldfvt->GetData(0))
901     Вызывает newfvt->SetFaceID(oldfvt->GetFaceID())
902     Записывает в oldfvt значение (HbrFVarData<T>*)((char*) oldfvt + fvtsize)
903     Записывает в newfvt значение (HbrFVarData<T>*)((char*) newfvt + fvtsize)
905   Операция — new (newfvt) HbrFVarData<T>()
906   Вызывает newfvt->SetFaceID(face->GetID())
907   Записывает в newmorefvar->count значение morefvar->count + 1
908   Вызывает free(morefvar)
909   Записывает в morefvar значение newmorefvar
910   Возвращает *newfvt
911 Иначе
912   Записывает в morefvar значение (struct morefvardata *) malloc(sizeof(int) + fvtsize)
913   Объявляет — HbrFVarData<T> *newfvt = (HbrFVarData<T> *)((char *) morefvar + sizeof(int));
914   Операция — new (newfvt) HbrFVarData<T>()
915   Вызывает newfvt->SetFaceID(face->GetID())
916   Записывает в morefvar->count значение 1
917   Возвращает *newfvt
```

<a id="sym-1865988"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 925 · function

```
HbrFace<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetFace() const
```

AST · строки 925–927

```
926 Возвращает GetIncidentEdge()->GetFace()
```

<a id="sym-1865989"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 931 · function

```
HbrMesh<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetMesh() const
```

AST · строки 931–933

```
932 Возвращает GetFace()->GetMesh()
```

<a id="sym-1865990"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 937 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetEdge(const HbrVertex<T> * dest) const
```

AST · строки 937–951

```
939 Цикл — for (int i = 0; i < nIncidentEdges; ++i)
940   Объявляет — HbrHalfedge<T>* cycle = (nIncidentEdges > 1) ? incident.edges[i] : incident.edge;
942   Объявляет — HbrHalfedge<T>* edge = cycle;
943   Если (edge)
943     Тело цикла — do
944       Если (edge->GetDestVertex() == dest)
945         Возвращает edge
947       Записывает в edge значение GetNextEdge(edge)
943     Условие продолжения — (edge && edge != cycle)
950 Возвращает 0
```

<a id="sym-1865991"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 955 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetEdge(int dest) const
```

AST · строки 955–969

```
957 Цикл — for (int i = 0; i < nIncidentEdges; ++i)
958   Объявляет — HbrHalfedge<T>* cycle = (nIncidentEdges > 1) ? incident.edges[i] : incident.edge;
960   Объявляет — HbrHalfedge<T>* edge = cycle;
961   Если (edge)
961     Тело цикла — do
962       Если (edge->GetDestVertexID() == dest)
963         Возвращает edge
965       Записывает в edge значение GetNextEdge(edge)
961     Условие продолжения — (edge && edge != cycle)
968 Возвращает 0
```

<a id="sym-1865992"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetNextEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 973 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetNextEdge(const HbrHalfedge<T> * edge) const
```

AST · строки 973–977

```
976 Возвращает edge->GetPrev()->GetOpposite()
```

<a id="sym-1865993"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetPreviousEdge

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 981 · function

```
HbrHalfedge<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetPreviousEdge(const HbrHalfedge<T> * edge) const
```

AST · строки 981–985

```
984 Возвращает edge->GetOpposite()->GetNext()
```

<a id="sym-1865994"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEONext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 989 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEONext(const HbrVertex<T> * dest) const
```

AST · строки 989–1019

```
990 Объявляет — HbrHalfedge<T>* edge = GetEdge(dest);
991 Если (edge)
992   Возвращает edge->GetPrev()->GetOrgVertex()
994 Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *next;
995 Записывает в edge значение start
996 Цикл с условием — while (edge)
997   Записывает в next значение GetNextEdge(edge)
998   Если (edge->GetDestVertex() == dest)
999     Если (!next)
1000       Возвращает edge->GetPrev()->GetOrgVertex()
1001     Иначе
1002       Возвращает next->GetDestVertex()
1005   Если (next == start)
1006     Возвращает 0
1007   Иначе
1007     Если (!next)
1008       Если (edge->GetPrev()->GetOrgVertex() == dest)
1009         Возвращает start->GetDestVertex()
1010       Иначе
1011         Возвращает 0
1013     Иначе
1014       Записывает в edge значение next
1018 Возвращает 0
```

<a id="sym-1865995"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEONext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1023 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEONext(const HbrHalfedge<T> * edge) const
```

AST · строки 1023–1026

```
1024 Вызывает assert(edge->GetOrgVertex() == this)
1025 Возвращает edge->GetPrev()->GetOrgVertex()
```

<a id="sym-1865996"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEOPrev

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1030 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEOPrev(const HbrVertex<T> * dest) const
```

AST · строки 1030–1068

```
1031 Объявляет — HbrHalfedge<T>* edge = GetEdge(dest);
1032 Если (edge)
1033   Если (edge->GetOpposite())
1034     Возвращает edge->GetOpposite()->GetNext()->GetDestVertex()
1035   Иначе
1036     Объявляет — HbrHalfedge<T>* start = GetIncidentEdge(), *next;
1037     Записывает в edge значение start
1038     Цикл с условием — while (edge)
1039       Записывает в next значение GetNextEdge(edge)
1040       Если (next == start)
1041         Если (next->GetDestVertex() == dest)
1042           Возвращает edge->GetDestVertex()
1043         Иначе
1044           Возвращает 0
1046       Иначе
1046         Если (!next)
1047           Если (edge->GetPrev()->GetOrgVertex() == dest)
1048             Возвращает edge->GetDestVertex()
1049           Иначе
1049             Если (start->GetDestVertex() == dest)
1050               Возвращает edge->GetPrev()->GetOrgVertex()
1051             Иначе
1052               Возвращает 0
1054         Иначе
1054           Если (next->GetDestVertex() == dest)
1055             Возвращает edge->GetDestVertex()
1056           Иначе
1057             Записывает в edge значение next
1060     Возвращает 0
1063 Записывает в edge значение dest->GetEdge(this)
1064 Если (edge)
1065   Возвращает edge->GetNext()->GetDestVertex()
1067 Возвращает 0
```

<a id="sym-1865997"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEOPrev

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1072 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQEOPrev(const HbrHalfedge<T> * edge) const
```

AST · строки 1072–1079

```
1073 Вызывает assert(edge->GetOrgVertex() == this)
1074 Если (edge->GetOpposite())
1075   Возвращает edge->GetOpposite()->GetNext()->GetDestVertex()
1076 Иначе
1077   Возвращает GetQEOPrev(edge->GetDestVertex())
```

<a id="sym-1865998"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQELNext

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1083 · function

```
HbrVertex<T> * OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::GetQELNext(const HbrVertex<T> * dest) const
```

AST · строки 1083–1093

```
1084 Объявляет — HbrHalfedge<T>* edge = GetEdge(dest);
1085 Если (edge)
1086   Возвращает edge->GetNext()->GetDestVertex()
1088 Записывает в edge значение dest->GetEdge(this)
1089 Если (edge)
1090   Возвращает edge->GetPrev()->GetOrgVertex()
1092 Возвращает 0
```

<a id="sym-1865999"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::OnBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1097 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::OnBoundary() const
```

AST · строки 1097–1101

```
1100 Возвращает GetIncidentEdge()->IsBoundary()
```

<a id="sym-1866000"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarSmooth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/hbr/vertex.h, строка 1105 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::HbrVertex::IsFVarSmooth(int datum)
```

AST · строки 1105–1107

```
1106 Возвращает (GetFVarMask(datum) == k_Smooth)
```

