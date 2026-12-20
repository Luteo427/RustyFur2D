# Записи 1808001–1809000

[По модулям](README.md) · [Предыдущий том](symbols-1808.md) · [Следующий том](symbols-1810.md)

<a id="sym-1808001"></a>

## faiss::IndexIVFRaBitQFastScan::search_preassigned

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 145 · prototype

```
void faiss::IndexIVFRaBitQFastScan::search_preassigned(idx_t n,const float * x,idx_t k,const idx_t * assign,const float * centroid_dis,float * distances,idx_t * labels,bool store_pairs,const IVFSearchParameters * params=nullptr,IndexIVFStats * stats=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808002"></a>

## faiss::IndexIVFRaBitQFastScan::make_knn_handler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 158 · prototype

```
SIMDResultHandlerToFloat * faiss::IndexIVFRaBitQFastScan::make_knn_handler(bool is_max,int,idx_t n,idx_t k,float * distances,idx_t * labels,const IDSelector * sel,const FastScanDistancePostProcessing & context,const float * normalizers=nullptr) const
```

Комментарий исходника

```
Override to create RaBitQ-specific handlers
```

<a id="sym-1808003"></a>

## faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::IVFRaBitQHeapHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 207 · prototype

```
faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::IVFRaBitQHeapHandler(const IndexIVFRaBitQFastScan * idx,size_t nq_val,size_t k_val,float * distances,int64_t * labels,const FastScanDistancePostProcessing * ctx=nullptr,bool multibit=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808004"></a>

## faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::handle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 216 · prototype

```
void faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::handle(size_t q,size_t b,simd16uint16 d0,simd16uint16 d1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808005"></a>

## faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::set_list_context

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 220 · prototype

```
void faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::set_list_context(size_t list_no,const std::vector<int> & probe_map)
```

Комментарий исходника

```
Override base class virtual method to receive context information
```

<a id="sym-1808006"></a>

## faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::begin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 223 · prototype

```
void faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::begin(const float * norms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808007"></a>

## faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 225 · prototype

```
void faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808008"></a>

## faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::compute_full_multibit_distance

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 234 · prototype

```
float faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::compute_full_multibit_distance(size_t db_idx,size_t local_q,size_t global_q,size_t local_offset) const
```

Комментарий исходника

```
Compute full multi-bit distance for a candidate vector (multi-bit
only)
@param db_idx Global database vector index
@param local_q Batch-local query index (for probe_indices access)
@param global_q Global query index (for storage indexing)
@param local_offset Offset within the current inverted list
```

<a id="sym-1808009"></a>

## faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::compute_lower_bound

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFRaBitQFastScan.h, строка 244 · prototype

```
float faiss::IndexIVFRaBitQFastScan::IVFRaBitQHeapHandler::compute_lower_bound(float dist_1bit,size_t db_idx,size_t local_q,size_t global_q) const
```

Комментарий исходника

```
Compute lower bound using 1-bit distance and error bound (multi-bit
only)
@param local_q Batch-local query index (for probe_indices access)
@param global_q Global query index (for storage indexing)
```

<a id="sym-1808010"></a>

## faiss::IndexIVFSpectralHash::IndexIVFSpectralHash

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFSpectralHash.h, строка 54 · prototype

```
faiss::IndexIVFSpectralHash::IndexIVFSpectralHash(Index * quantizer,size_t d,size_t nlist,int nbit,float period,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808011"></a>

## faiss::IndexIVFSpectralHash::IndexIVFSpectralHash

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFSpectralHash.h, строка 62 · prototype

```
faiss::IndexIVFSpectralHash::IndexIVFSpectralHash()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808012"></a>

## faiss::IndexIVFSpectralHash::train_encoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFSpectralHash.h, строка 64 · prototype

```
void faiss::IndexIVFSpectralHash::train_encoder(idx_t n,const float * x,const idx_t * assign)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808013"></a>

## faiss::IndexIVFSpectralHash::encode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFSpectralHash.h, строка 66 · prototype

```
void faiss::IndexIVFSpectralHash::encode_vectors(idx_t n,const float * x,const idx_t * list_nos,uint8_t * codes,bool include_listnos=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808014"></a>

## faiss::IndexIVFSpectralHash::get_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFSpectralHash.h, строка 73 · prototype

```
InvertedListScanner * faiss::IndexIVFSpectralHash::get_InvertedListScanner(bool store_pairs,const IDSelector * sel,const IVFSearchParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808015"></a>

## faiss::IndexIVFSpectralHash::replace_vt

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFSpectralHash.h, строка 80 · prototype

```
void faiss::IndexIVFSpectralHash::replace_vt(VectorTransform * vt,bool own=false)
```

Комментарий исходника

```
replace the vector transform for an empty (and possibly untrained) index
```

<a id="sym-1808016"></a>

## faiss::IndexIVFSpectralHash::replace_vt

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexIVFSpectralHash.h, строка 84 · prototype

```
void faiss::IndexIVFSpectralHash::replace_vt(IndexPreTransform * index,bool own=false)
```

Комментарий исходника

```
convenience function to get the VT from an index constructed by an
index_factory (should end in "LSH")
```

<a id="sym-1808017"></a>

## faiss::IndexLSH::IndexLSH

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLSH.h, строка 30 · prototype

```
faiss::IndexLSH::IndexLSH(idx_t d,int nbits,bool rotate_data=true,bool train_thresholds=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808018"></a>

## faiss::IndexLSH::apply_preprocess

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLSH.h, строка 43 · prototype

```
const float * faiss::IndexLSH::apply_preprocess(idx_t n,const float * x) const
```

Комментарий исходника

```
Preprocesses and resizes the input to the size required to
binarize the data

@param x input vectors, size n * d
@return output vectors, size n * bits. May be the same pointer
        as x, otherwise it should be deleted by the caller
```

<a id="sym-1808019"></a>

## faiss::IndexLSH::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLSH.h, строка 45 · prototype

```
void faiss::IndexLSH::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808020"></a>

## faiss::IndexLSH::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLSH.h, строка 47 · prototype

```
void faiss::IndexLSH::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808021"></a>

## faiss::IndexLSH::transfer_thresholds

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLSH.h, строка 57 · prototype

```
void faiss::IndexLSH::transfer_thresholds(LinearTransform * vt)
```

Комментарий исходника

```
transfer the thresholds to a pre-processing stage (and unset
train_thresholds)
```

<a id="sym-1808022"></a>

## faiss::IndexLSH::~IndexLSH

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLSH.h, строка 59 · function

```
faiss::IndexLSH::~IndexLSH()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1808023"></a>

## faiss::IndexLSH::IndexLSH

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLSH.h, строка 61 · prototype

```
faiss::IndexLSH::IndexLSH()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808024"></a>

## faiss::IndexLSH::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLSH.h, строка 66 · prototype

```
void faiss::IndexLSH::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Комментарий исходника

```
standalone codec interface.

The vectors are decoded to +/- 1 (not 0, 1)
```

<a id="sym-1808025"></a>

## faiss::IndexLSH::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLSH.h, строка 68 · prototype

```
void faiss::IndexLSH::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808026"></a>

## faiss::IndexLattice::IndexLattice

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLattice.h, строка 34 · prototype

```
faiss::IndexLattice::IndexLattice(idx_t d,int nsq,int scale_nbit,int r2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808027"></a>

## faiss::IndexLattice::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLattice.h, строка 36 · prototype

```
void faiss::IndexLattice::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808028"></a>

## faiss::IndexLattice::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLattice.h, строка 39 · prototype

```
size_t faiss::IndexLattice::sa_code_size() const
```

Комментарий исходника

```
The standalone codec interface
```

<a id="sym-1808029"></a>

## faiss::IndexLattice::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLattice.h, строка 41 · prototype

```
void faiss::IndexLattice::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808030"></a>

## faiss::IndexLattice::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexLattice.h, строка 43 · prototype

```
void faiss::IndexLattice::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808031"></a>

## faiss::IndexNNDescent::IndexNNDescent

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNNDescent.h, строка 36 · prototype

```
faiss::IndexNNDescent::IndexNNDescent(int d=0,int K=32,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808032"></a>

## faiss::IndexNNDescent::IndexNNDescent

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNNDescent.h, строка 40 · prototype

```
faiss::IndexNNDescent::IndexNNDescent(Index * storage,int K=32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808033"></a>

## faiss::IndexNNDescent::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNNDescent.h, строка 44 · prototype

```
void faiss::IndexNNDescent::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808034"></a>

## faiss::IndexNNDescent::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNNDescent.h, строка 47 · prototype

```
void faiss::IndexNNDescent::train(idx_t n,const float * x)
```

Комментарий исходника

```
Trains the storage if needed
```

<a id="sym-1808035"></a>

## faiss::IndexNNDescent::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNNDescent.h, строка 50 · prototype

```
void faiss::IndexNNDescent::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
entry point for search
```

<a id="sym-1808036"></a>

## faiss::IndexNNDescent::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNNDescent.h, строка 58 · prototype

```
void faiss::IndexNNDescent::reconstruct(idx_t key,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808037"></a>

## faiss::IndexNNDescent::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNNDescent.h, строка 60 · prototype

```
void faiss::IndexNNDescent::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808038"></a>

## faiss::IndexNNDescentFlat::IndexNNDescentFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNNDescent.h, строка 68 · prototype

```
faiss::IndexNNDescentFlat::IndexNNDescentFlat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808039"></a>

## faiss::IndexNNDescentFlat::IndexNNDescentFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNNDescent.h, строка 69 · prototype

```
faiss::IndexNNDescentFlat::IndexNNDescentFlat(int d,int K,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808040"></a>

## faiss::IndexNSG::IndexNSG

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 51 · prototype

```
faiss::IndexNSG::IndexNSG(int d=0,int R=32,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808041"></a>

## faiss::IndexNSG::IndexNSG

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 52 · prototype

```
faiss::IndexNSG::IndexNSG(Index * storage,int R=32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808042"></a>

## faiss::IndexNSG::build

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 56 · prototype

```
void faiss::IndexNSG::build(idx_t n,const float * x,idx_t * knn_graph,int GK)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808043"></a>

## faiss::IndexNSG::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 58 · prototype

```
void faiss::IndexNSG::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808044"></a>

## faiss::IndexNSG::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 61 · prototype

```
void faiss::IndexNSG::train(idx_t n,const float * x)
```

Комментарий исходника

```
Trains the storage if needed
```

<a id="sym-1808045"></a>

## faiss::IndexNSG::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 64 · prototype

```
void faiss::IndexNSG::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
entry point for search
```

<a id="sym-1808046"></a>

## faiss::IndexNSG::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 72 · prototype

```
void faiss::IndexNSG::reconstruct(idx_t key,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808047"></a>

## faiss::IndexNSG::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 74 · prototype

```
void faiss::IndexNSG::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808048"></a>

## faiss::IndexNSG::check_knn_graph

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 76 · prototype

```
void faiss::IndexNSG::check_knn_graph(const idx_t * knn_graph,idx_t n,int K) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808049"></a>

## faiss::IndexNSGFlat::IndexNSGFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 84 · prototype

```
faiss::IndexNSGFlat::IndexNSGFlat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808050"></a>

## faiss::IndexNSGFlat::IndexNSGFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 85 · prototype

```
faiss::IndexNSGFlat::IndexNSGFlat(int d,int R,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808051"></a>

## faiss::IndexNSGPQ::IndexNSGPQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 92 · prototype

```
faiss::IndexNSGPQ::IndexNSGPQ()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808052"></a>

## faiss::IndexNSGPQ::IndexNSGPQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 93 · prototype

```
faiss::IndexNSGPQ::IndexNSGPQ(int d,int pq_m,int M,int pq_nbits=8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808053"></a>

## faiss::IndexNSGPQ::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 94 · prototype

```
void faiss::IndexNSGPQ::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808054"></a>

## faiss::IndexNSGSQ::IndexNSGSQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 101 · prototype

```
faiss::IndexNSGSQ::IndexNSGSQ()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808055"></a>

## faiss::IndexNSGSQ::IndexNSGSQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNSG.h, строка 102 · prototype

```
faiss::IndexNSGSQ::IndexNSGSQ(int d,ScalarQuantizer::QuantizerType qtype,int M,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808056"></a>

## faiss::IndexNeuralNetCodec::IndexNeuralNetCodec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNeuralNetCodec.h, строка 21 · prototype

```
faiss::IndexNeuralNetCodec::IndexNeuralNetCodec(int d=0,int M=0,int nbits=0,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808057"></a>

## faiss::IndexNeuralNetCodec::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNeuralNetCodec.h, строка 27 · prototype

```
void faiss::IndexNeuralNetCodec::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808058"></a>

## faiss::IndexNeuralNetCodec::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNeuralNetCodec.h, строка 29 · prototype

```
void faiss::IndexNeuralNetCodec::sa_encode(idx_t n,const float * x,uint8_t * codes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808059"></a>

## faiss::IndexNeuralNetCodec::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNeuralNetCodec.h, строка 30 · prototype

```
void faiss::IndexNeuralNetCodec::sa_decode(idx_t n,const uint8_t * codes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808060"></a>

## faiss::IndexNeuralNetCodec::~IndexNeuralNetCodec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNeuralNetCodec.h, строка 32 · function

```
faiss::IndexNeuralNetCodec::~IndexNeuralNetCodec()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1808061"></a>

## faiss::IndexQINCo::IndexQINCo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNeuralNetCodec.h, строка 38 · prototype

```
faiss::IndexQINCo::IndexQINCo(int d,int M,int nbits,int L,int h,MetricType metric=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808062"></a>

## faiss::IndexQINCo::~IndexQINCo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexNeuralNetCodec.h, строка 46 · function

```
faiss::IndexQINCo::~IndexQINCo()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1808063"></a>

## faiss::IndexPQ::IndexPQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 34 · prototype

```
faiss::IndexPQ::IndexPQ(int d,size_t M,size_t nbits,MetricType metric=METRIC_L2)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param M      number of subquantizers
@param nbits  number of bit per subvector index
```

<a id="sym-1808064"></a>

## faiss::IndexPQ::IndexPQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 36 · prototype

```
faiss::IndexPQ::IndexPQ()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808065"></a>

## faiss::IndexPQ::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 38 · prototype

```
void faiss::IndexPQ::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808066"></a>

## faiss::IndexPQ::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 40 · prototype

```
void faiss::IndexPQ::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808067"></a>

## faiss::IndexPQ::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 49 · prototype

```
void faiss::IndexPQ::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Комментарий исходника

```
The standalone codec interface
```

<a id="sym-1808068"></a>

## faiss::IndexPQ::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 51 · prototype

```
void faiss::IndexPQ::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808069"></a>

## faiss::IndexPQ::get_FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 53 · prototype

```
FlatCodesDistanceComputer * faiss::IndexPQ::get_FlatCodesDistanceComputer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808070"></a>

## faiss::IndexPQ::search_core_polysemous

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 83 · prototype

```
void faiss::IndexPQ::search_core_polysemous(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,int polysemous_ht,bool generalized_hamming) const
```

Комментарий исходника

```
actual polysemous search
```

<a id="sym-1808071"></a>

## faiss::IndexPQ::hamming_distance_histogram

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 96 · prototype

```
void faiss::IndexPQ::hamming_distance_histogram(idx_t n,const float * x,idx_t nb,const float * xb,int64_t * dist_histogram)
```

Комментарий исходника

```
prepare query for a polysemous search, but instead of
computing the result, just get the histogram of Hamming
distances. May be computed on a provided dataset if xb != NULL
@param dist_histogram (M * nbits + 1)
```

<a id="sym-1808072"></a>

## faiss::IndexPQ::hamming_distance_table

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 109 · prototype

```
void faiss::IndexPQ::hamming_distance_table(idx_t n,const float * x,int32_t * dis) const
```

Комментарий исходника

```
compute pairwise distances between queries and database

@param n    nb of query vectors
@param x    query vector, size n * d
@param dis  output distances, size n * ntotal
```

<a id="sym-1808073"></a>

## faiss::IndexPQStats::IndexPQStats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 126 · function

```
faiss::IndexPQStats::IndexPQStats()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–128

```
127 Вызывает reset()
```

<a id="sym-1808074"></a>

## faiss::IndexPQStats::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 129 · prototype

```
void faiss::IndexPQStats::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 127](symbols-1809.md#sym-1808073)

<a id="sym-1808075"></a>

## faiss::MultiIndexQuantizer::MultiIndexQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 139 · prototype

```
faiss::MultiIndexQuantizer::MultiIndexQuantizer(int d,size_t M,size_t nbits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808076"></a>

## faiss::MultiIndexQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 144 · prototype

```
void faiss::MultiIndexQuantizer::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808077"></a>

## faiss::MultiIndexQuantizer::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 146 · prototype

```
void faiss::MultiIndexQuantizer::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808078"></a>

## faiss::MultiIndexQuantizer::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 155 · prototype

```
void faiss::MultiIndexQuantizer::add(idx_t n,const float * x)
```

Комментарий исходника

```
add and reset will crash at runtime
```

<a id="sym-1808079"></a>

## faiss::MultiIndexQuantizer::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 157 · prototype

```
void faiss::MultiIndexQuantizer::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808080"></a>

## faiss::MultiIndexQuantizer::MultiIndexQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 159 · function

```
faiss::MultiIndexQuantizer::MultiIndexQuantizer()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1808081"></a>

## faiss::MultiIndexQuantizer::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 161 · prototype

```
void faiss::MultiIndexQuantizer::reconstruct(idx_t key,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808082"></a>

## faiss::MultiIndexQuantizer2::MultiIndexQuantizer2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 174 · prototype

```
faiss::MultiIndexQuantizer2::MultiIndexQuantizer2(int d,size_t M,size_t nbits,Index ** indexes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808083"></a>

## faiss::MultiIndexQuantizer2::MultiIndexQuantizer2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 176 · prototype

```
faiss::MultiIndexQuantizer2::MultiIndexQuantizer2(int d,size_t nbits,Index * assign_index_0,Index * assign_index_1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808084"></a>

## faiss::MultiIndexQuantizer2::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 182 · prototype

```
void faiss::MultiIndexQuantizer2::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808085"></a>

## faiss::MultiIndexQuantizer2::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQ.h, строка 184 · prototype

```
void faiss::MultiIndexQuantizer2::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808086"></a>

## faiss::IndexPQFastScan::IndexPQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQFastScan.h, строка 32 · prototype

```
faiss::IndexPQFastScan::IndexPQFastScan(int d,size_t M,size_t nbits,MetricType metric=METRIC_L2,int bbs=32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808087"></a>

## faiss::IndexPQFastScan::IndexPQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQFastScan.h, строка 39 · prototype

```
faiss::IndexPQFastScan::IndexPQFastScan()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1808088"></a>

## faiss::IndexPQFastScan::IndexPQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQFastScan.h, строка 42 · prototype

```
faiss::IndexPQFastScan::IndexPQFastScan(const IndexPQ & orig,int bbs=32)
```

Комментарий исходника

```
build from an existing IndexPQ
```

<a id="sym-1808089"></a>

## faiss::IndexPQFastScan::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQFastScan.h, строка 44 · prototype

```
void faiss::IndexPQFastScan::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808090"></a>

## faiss::IndexPQFastScan::compute_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQFastScan.h, строка 46 · prototype

```
void faiss::IndexPQFastScan::compute_codes(uint8_t * codes,idx_t n,const float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808091"></a>

## faiss::IndexPQFastScan::compute_float_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQFastScan.h, строка 48 · prototype

```
void faiss::IndexPQFastScan::compute_float_LUT(float * lut,idx_t n,const float * x,const FastScanDistancePostProcessing & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808092"></a>

## faiss::IndexPQFastScan::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPQFastScan.h, строка 54 · prototype

```
void faiss::IndexPQFastScan::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808093"></a>

## faiss::IndexPreTransform::IndexPreTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 31 · prototype

```
faiss::IndexPreTransform::IndexPreTransform(Index * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808094"></a>

## faiss::IndexPreTransform::IndexPreTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 33 · prototype

```
faiss::IndexPreTransform::IndexPreTransform()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808095"></a>

## faiss::IndexPreTransform::IndexPreTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 36 · prototype

```
faiss::IndexPreTransform::IndexPreTransform(VectorTransform * ltrans,Index * index)
```

Комментарий исходника

```
ltrans is the last transform before the index
```

<a id="sym-1808096"></a>

## faiss::IndexPreTransform::prepend_transform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 38 · prototype

```
void faiss::IndexPreTransform::prepend_transform(VectorTransform * ltrans)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808097"></a>

## faiss::IndexPreTransform::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 40 · prototype

```
void faiss::IndexPreTransform::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808098"></a>

## faiss::IndexPreTransform::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 42 · prototype

```
void faiss::IndexPreTransform::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808099"></a>

## faiss::IndexPreTransform::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 44 · prototype

```
void faiss::IndexPreTransform::add_with_ids(idx_t n,const float * x,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808100"></a>

## faiss::IndexPreTransform::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 46 · prototype

```
void faiss::IndexPreTransform::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808101"></a>

## faiss::IndexPreTransform::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 50 · prototype

```
size_t faiss::IndexPreTransform::remove_ids(const IDSelector & sel)
```

Комментарий исходника

```
removes IDs from the index. Not supported by all indexes.
```

<a id="sym-1808102"></a>

## faiss::IndexPreTransform::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 52 · prototype

```
void faiss::IndexPreTransform::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808103"></a>

## faiss::IndexPreTransform::search_subset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 60 · prototype

```
void faiss::IndexPreTransform::search_subset(idx_t n,const float * x,idx_t k_base,const idx_t * base_labels,idx_t k,float * distances,idx_t * labels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808104"></a>

## faiss::IndexPreTransform::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 70 · prototype

```
void faiss::IndexPreTransform::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
range search, no attempt is done to change the radius
```

<a id="sym-1808105"></a>

## faiss::IndexPreTransform::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 77 · prototype

```
void faiss::IndexPreTransform::reconstruct(idx_t key,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808106"></a>

## faiss::IndexPreTransform::reconstruct_n

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 79 · prototype

```
void faiss::IndexPreTransform::reconstruct_n(idx_t i0,idx_t ni,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808107"></a>

## faiss::IndexPreTransform::search_and_reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 81 · prototype

```
void faiss::IndexPreTransform::search_and_reconstruct(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,float * recons,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808108"></a>

## faiss::IndexPreTransform::apply_chain

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 92 · prototype

```
const float * faiss::IndexPreTransform::apply_chain(idx_t n,const float * x) const
```

Комментарий исходника

```
apply the transforms in the chain. The returned float * may be
equal to x, otherwise it should be deallocated.
```

<a id="sym-1808109"></a>

## faiss::IndexPreTransform::reverse_chain

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 96 · prototype

```
void faiss::IndexPreTransform::reverse_chain(idx_t n,const float * xt,float * x) const
```

Комментарий исходника

```
Reverse the transforms in the chain. May not be implemented for
all transforms in the chain or may return approximate results.
```

<a id="sym-1808110"></a>

## faiss::IndexPreTransform::get_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 98 · prototype

```
DistanceComputer * faiss::IndexPreTransform::get_distance_computer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808111"></a>

## faiss::IndexPreTransform::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 101 · prototype

```
size_t faiss::IndexPreTransform::sa_code_size() const
```

Комментарий исходника

```
standalone codec interface
```

<a id="sym-1808112"></a>

## faiss::IndexPreTransform::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 102 · prototype

```
void faiss::IndexPreTransform::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808113"></a>

## faiss::IndexPreTransform::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 103 · prototype

```
void faiss::IndexPreTransform::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808114"></a>

## faiss::IndexPreTransform::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 105 · prototype

```
void faiss::IndexPreTransform::merge_from(Index & otherIndex,idx_t add_id=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808115"></a>

## faiss::IndexPreTransform::check_compatible_for_merge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexPreTransform.h, строка 106 · prototype

```
void faiss::IndexPreTransform::check_compatible_for_merge(const Index & otherIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808116"></a>

## faiss::IndexRaBitQ::IndexRaBitQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQ.h, строка 34 · prototype

```
faiss::IndexRaBitQ::IndexRaBitQ()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808117"></a>

## faiss::IndexRaBitQ::IndexRaBitQ

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQ.h, строка 36 · prototype

```
faiss::IndexRaBitQ::IndexRaBitQ(idx_t d,MetricType metric=METRIC_L2,uint8_t nb_bits=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808118"></a>

## faiss::IndexRaBitQ::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQ.h, строка 41 · prototype

```
void faiss::IndexRaBitQ::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808119"></a>

## faiss::IndexRaBitQ::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQ.h, строка 43 · prototype

```
void faiss::IndexRaBitQ::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808120"></a>

## faiss::IndexRaBitQ::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQ.h, строка 44 · prototype

```
void faiss::IndexRaBitQ::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808121"></a>

## faiss::IndexRaBitQ::get_FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQ.h, строка 48 · prototype

```
FlatCodesDistanceComputer * faiss::IndexRaBitQ::get_FlatCodesDistanceComputer() const
```

Комментарий исходника

```
returns a quantized-to-qb bits DC if qb > 0
returns a default fp32-based DC if qb == 0
```

<a id="sym-1808122"></a>

## faiss::IndexRaBitQ::get_quantized_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQ.h, строка 52 · prototype

```
FlatCodesDistanceComputer * faiss::IndexRaBitQ::get_quantized_distance_computer(const uint8_t qb_in,bool centered) const
```

Комментарий исходника

```
returns a quantized-to-qb bits DC if qb_in > 0
returns a default fp32-based DC if qb_in == 0
```

<a id="sym-1808123"></a>

## faiss::IndexRaBitQ::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQ.h, строка 58 · prototype

```
void faiss::IndexRaBitQ::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Don't rely on sa_decode(), bcz it is good for IP, but not for L2.
As a result, use get_FlatCodesDistanceComputer() for the search.
```

<a id="sym-1808124"></a>

## faiss::IndexRaBitQ::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQ.h, строка 66 · prototype

```
void faiss::IndexRaBitQ::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808125"></a>

## faiss::IndexRaBitQFastScan::IndexRaBitQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 63 · prototype

```
faiss::IndexRaBitQFastScan::IndexRaBitQFastScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808126"></a>

## faiss::IndexRaBitQFastScan::IndexRaBitQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 65 · prototype

```
faiss::IndexRaBitQFastScan::IndexRaBitQFastScan(idx_t d,MetricType metric=METRIC_L2,int bbs=32,uint8_t nb_bits=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808127"></a>

## faiss::IndexRaBitQFastScan::IndexRaBitQFastScan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 72 · prototype

```
faiss::IndexRaBitQFastScan::IndexRaBitQFastScan(const IndexRaBitQ & orig,int bbs=32)
```

Комментарий исходника

```
build from an existing IndexRaBitQ
```

<a id="sym-1808128"></a>

## faiss::IndexRaBitQFastScan::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 74 · prototype

```
void faiss::IndexRaBitQFastScan::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808129"></a>

## faiss::IndexRaBitQFastScan::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 76 · prototype

```
void faiss::IndexRaBitQFastScan::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808130"></a>

## faiss::IndexRaBitQFastScan::compute_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 78 · prototype

```
void faiss::IndexRaBitQFastScan::compute_codes(uint8_t * codes,idx_t n,const float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808131"></a>

## faiss::IndexRaBitQFastScan::compute_per_vector_storage_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 81 · prototype

```
size_t faiss::IndexRaBitQFastScan::compute_per_vector_storage_size() const
```

Комментарий исходника

```
Compute storage size per vector in flat_storage
```

<a id="sym-1808132"></a>

## faiss::IndexRaBitQFastScan::compute_float_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 83 · prototype

```
void faiss::IndexRaBitQFastScan::compute_float_LUT(float * lut,idx_t n,const float * x,const FastScanDistancePostProcessing & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808133"></a>

## faiss::IndexRaBitQFastScan::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 89 · prototype

```
void faiss::IndexRaBitQFastScan::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808134"></a>

## faiss::IndexRaBitQFastScan::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 91 · prototype

```
void faiss::IndexRaBitQFastScan::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808135"></a>

## faiss::IndexRaBitQFastScan::make_knn_handler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 100 · prototype

```
SIMDResultHandlerToFloat * faiss::IndexRaBitQFastScan::make_knn_handler(bool is_max,int,idx_t n,idx_t k,size_t,float * distances,idx_t * labels,const IDSelector * sel,const FastScanDistancePostProcessing & context) const
```

Комментарий исходника

```
Override to create RaBitQ-specific handlers
```

<a id="sym-1808136"></a>

## faiss::RaBitQHeapHandler::RaBitQHeapHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 150 · prototype

```
faiss::RaBitQHeapHandler::RaBitQHeapHandler(const IndexRaBitQFastScan * index,size_t nq_val,size_t k_val,float * distances,int64_t * labels,const IDSelector * sel_in,const FastScanDistancePostProcessing & context,bool multi_bit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808137"></a>

## faiss::RaBitQHeapHandler::handle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 160 · prototype

```
void faiss::RaBitQHeapHandler::handle(size_t q,size_t b,simd16uint16 d0,simd16uint16 d1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808138"></a>

## faiss::RaBitQHeapHandler::begin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 162 · prototype

```
void faiss::RaBitQHeapHandler::begin(const float * norms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808139"></a>

## faiss::RaBitQHeapHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 164 · prototype

```
void faiss::RaBitQHeapHandler::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808140"></a>

## faiss::RaBitQHeapHandler::compute_full_multibit_distance

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 168 · prototype

```
float faiss::RaBitQHeapHandler::compute_full_multibit_distance(size_t db_idx,size_t q) const
```

Комментарий исходника

```
Compute full multi-bit distance for a candidate vector (multi-bit only)
```

<a id="sym-1808141"></a>

## faiss::RaBitQHeapHandler::compute_lower_bound

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRaBitQFastScan.h, строка 172 · prototype

```
float faiss::RaBitQHeapHandler::compute_lower_bound(float dist_1bit,size_t db_idx,size_t q) const
```

Комментарий исходника

```
Compute lower bound using 1-bit distance and error bound (multi-bit
only)
```

<a id="sym-1808142"></a>

## faiss::IndexRefineSearchParameters::~IndexRefineSearchParameters

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 18 · prototype

```
faiss::IndexRefineSearchParameters::~IndexRefineSearchParameters()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1808143"></a>

## faiss::IndexRefine::IndexRefine

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 39 · prototype

```
faiss::IndexRefine::IndexRefine(Index * base_index,Index * refine_index)
```

Комментарий исходника

```
initialize from empty index
```

<a id="sym-1808144"></a>

## faiss::IndexRefine::IndexRefine

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 41 · prototype

```
faiss::IndexRefine::IndexRefine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808145"></a>

## faiss::IndexRefine::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 43 · prototype

```
void faiss::IndexRefine::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808146"></a>

## faiss::IndexRefine::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 45 · prototype

```
void faiss::IndexRefine::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808147"></a>

## faiss::IndexRefine::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 47 · prototype

```
void faiss::IndexRefine::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808148"></a>

## faiss::IndexRefine::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 49 · prototype

```
void faiss::IndexRefine::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808149"></a>

## faiss::IndexRefine::range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 57 · prototype

```
void faiss::IndexRefine::range_search(idx_t n,const float * x,float radius,RangeSearchResult * result,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808150"></a>

## faiss::IndexRefine::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 65 · prototype

```
void faiss::IndexRefine::reconstruct(idx_t key,float * recons) const
```

Комментарий исходника

```
reconstruct is routed to the refine_index
```

<a id="sym-1808151"></a>

## faiss::IndexRefine::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 69 · prototype

```
size_t faiss::IndexRefine::sa_code_size() const
```

Комментарий исходника

```
standalone codec interface: the base_index codes are interleaved with the
refine_index ones
```

<a id="sym-1808152"></a>

## faiss::IndexRefine::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 71 · prototype

```
void faiss::IndexRefine::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808153"></a>

## faiss::IndexRefine::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 75 · prototype

```
void faiss::IndexRefine::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Комментарий исходника

```
The sa_decode decodes from the index_refine, which is assumed to be more
accurate
```

<a id="sym-1808154"></a>

## faiss::IndexRefineFlat::IndexRefineFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 84 · prototype

```
faiss::IndexRefineFlat::IndexRefineFlat(Index * base_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808155"></a>

## faiss::IndexRefineFlat::IndexRefineFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 85 · prototype

```
faiss::IndexRefineFlat::IndexRefineFlat(Index * base_index,const float * xb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808156"></a>

## faiss::IndexRefineFlat::IndexRefineFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 87 · prototype

```
faiss::IndexRefineFlat::IndexRefineFlat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808157"></a>

## faiss::IndexRefineFlat::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 89 · prototype

```
void faiss::IndexRefineFlat::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808158"></a>

## faiss::IndexRefinePanorama::IndexRefinePanorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 101 · function

```
faiss::IndexRefinePanorama::IndexRefinePanorama(Index * base_index,Index * refine_index)
```

AST · строки 101–102

```
102 Инициализирует — : IndexRefine(base_index, refine_index)
102 Пустое тело функции.
```

<a id="sym-1808159"></a>

## faiss::IndexRefinePanorama::IndexRefinePanorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 104 · function

```
faiss::IndexRefinePanorama::IndexRefinePanorama()
```

AST · строки 104–104

```
104 Инициализирует — : IndexRefine()
104 Пустое тело функции.
```

<a id="sym-1808160"></a>

## faiss::IndexRefinePanorama::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRefine.h, строка 106 · prototype

```
void faiss::IndexRefinePanorama::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808161"></a>

## faiss::IndexReplicasTemplate::IndexReplicasTemplate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 30 · prototype

```
faiss::IndexReplicasTemplate::IndexReplicasTemplate(bool threaded=true)
```

Комментарий исходника

```
The dimension that all sub-indices must share will be the dimension of
the first sub-index added
@param threaded do we use one thread per sub-index or do queries
sequentially?
```

<a id="sym-1808162"></a>

## faiss::IndexReplicasTemplate::IndexReplicasTemplate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 35 · prototype

```
faiss::IndexReplicasTemplate::IndexReplicasTemplate(idx_t d,bool threaded=true)
```

Комментарий исходника

```
@param d the dimension that all sub-indices must share
@param threaded do we use one thread per sub index or do queries
sequentially?
```

<a id="sym-1808163"></a>

## faiss::IndexReplicasTemplate::IndexReplicasTemplate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 39 · prototype

```
faiss::IndexReplicasTemplate::IndexReplicasTemplate(int d,bool threaded=true)
```

Комментарий исходника

```
int version due to the implicit bool conversion ambiguity of int as
dimension
```

<a id="sym-1808164"></a>

## faiss::IndexReplicasTemplate::add_replica

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 42 · function

```
void faiss::IndexReplicasTemplate::add_replica(IndexT * index)
```

Передаёт управление this->addIndex с аргументами index. Сам вызов записан как отдельная инструкция.

AST · строки 42–44

```
43 Вызывает this->addIndex(index)
```

<a id="sym-1808165"></a>

## faiss::IndexReplicasTemplate::remove_replica

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 47 · function

```
void faiss::IndexReplicasTemplate::remove_replica(IndexT * index)
```

Передаёт управление this->removeIndex с аргументами index. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает this->removeIndex(index)
```

<a id="sym-1808166"></a>

## faiss::IndexReplicasTemplate::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 53 · prototype

```
void faiss::IndexReplicasTemplate::train(idx_t n,const component_t * x)
```

Комментарий исходника

```
faiss::Index API
All indices receive the same call
```

<a id="sym-1808167"></a>

## faiss::IndexReplicasTemplate::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 57 · prototype

```
void faiss::IndexReplicasTemplate::add(idx_t n,const component_t * x)
```

Комментарий исходника

```
faiss::Index API
All indices receive the same call
```

<a id="sym-1808168"></a>

## faiss::IndexReplicasTemplate::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 62 · prototype

```
void faiss::IndexReplicasTemplate::search(idx_t n,const component_t * x,idx_t k,distance_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
faiss::Index API
Query is partitioned into a slice for each sub-index
split by ceil(n / #indices) for our sub-indices
```

<a id="sym-1808169"></a>

## faiss::IndexReplicasTemplate::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 71 · prototype

```
void faiss::IndexReplicasTemplate::reconstruct(idx_t,component_t * v) const
```

Комментарий исходника

```
reconstructs from the first index
```

<a id="sym-1808170"></a>

## faiss::IndexReplicasTemplate::syncWithSubIndexes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 75 · prototype

```
void faiss::IndexReplicasTemplate::syncWithSubIndexes()
```

Комментарий исходника

```
Synchronize the top-level index (IndexShards) with data in the
sub-indices
```

<a id="sym-1808171"></a>

## faiss::IndexReplicasTemplate::onAfterAddIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 79 · prototype

```
void faiss::IndexReplicasTemplate::onAfterAddIndex(IndexT * index)
```

Комментарий исходника

```
Called just after an index is added
```

<a id="sym-1808172"></a>

## faiss::IndexReplicasTemplate::onAfterRemoveIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexReplicas.h, строка 82 · prototype

```
void faiss::IndexReplicasTemplate::onAfterRemoveIndex(IndexT * index)
```

Комментарий исходника

```
Called just after an index is removed
```

<a id="sym-1808173"></a>

## faiss::IndexRowwiseMinMaxBase::IndexRowwiseMinMaxBase

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 48 · prototype

```
faiss::IndexRowwiseMinMaxBase::IndexRowwiseMinMaxBase(Index * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808174"></a>

## faiss::IndexRowwiseMinMaxBase::IndexRowwiseMinMaxBase

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 50 · prototype

```
faiss::IndexRowwiseMinMaxBase::IndexRowwiseMinMaxBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808175"></a>

## faiss::IndexRowwiseMinMaxBase::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 53 · prototype

```
void faiss::IndexRowwiseMinMaxBase::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808176"></a>

## faiss::IndexRowwiseMinMaxBase::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 54 · prototype

```
void faiss::IndexRowwiseMinMaxBase::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808177"></a>

## faiss::IndexRowwiseMinMaxBase::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 62 · prototype

```
void faiss::IndexRowwiseMinMaxBase::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808178"></a>

## faiss::IndexRowwiseMinMaxBase::train_inplace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 64 · prototype

```
void faiss::IndexRowwiseMinMaxBase::train_inplace(idx_t n,float * x)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808179"></a>

## faiss::IndexRowwiseMinMaxFP16::IndexRowwiseMinMaxFP16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 69 · prototype

```
faiss::IndexRowwiseMinMaxFP16::IndexRowwiseMinMaxFP16(Index * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808180"></a>

## faiss::IndexRowwiseMinMaxFP16::IndexRowwiseMinMaxFP16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 71 · prototype

```
faiss::IndexRowwiseMinMaxFP16::IndexRowwiseMinMaxFP16()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808181"></a>

## faiss::IndexRowwiseMinMaxFP16::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 73 · prototype

```
void faiss::IndexRowwiseMinMaxFP16::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808182"></a>

## faiss::IndexRowwiseMinMaxFP16::train_inplace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 74 · prototype

```
void faiss::IndexRowwiseMinMaxFP16::train_inplace(idx_t n,float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808183"></a>

## faiss::IndexRowwiseMinMaxFP16::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 76 · prototype

```
size_t faiss::IndexRowwiseMinMaxFP16::sa_code_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808184"></a>

## faiss::IndexRowwiseMinMaxFP16::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 77 · prototype

```
void faiss::IndexRowwiseMinMaxFP16::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808185"></a>

## faiss::IndexRowwiseMinMaxFP16::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 78 · prototype

```
void faiss::IndexRowwiseMinMaxFP16::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808186"></a>

## faiss::IndexRowwiseMinMax::IndexRowwiseMinMax

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 83 · prototype

```
faiss::IndexRowwiseMinMax::IndexRowwiseMinMax(Index * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808187"></a>

## faiss::IndexRowwiseMinMax::IndexRowwiseMinMax

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 85 · prototype

```
faiss::IndexRowwiseMinMax::IndexRowwiseMinMax()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808188"></a>

## faiss::IndexRowwiseMinMax::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 87 · prototype

```
void faiss::IndexRowwiseMinMax::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808189"></a>

## faiss::IndexRowwiseMinMax::train_inplace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 88 · prototype

```
void faiss::IndexRowwiseMinMax::train_inplace(idx_t n,float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808190"></a>

## faiss::IndexRowwiseMinMax::sa_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 90 · prototype

```
size_t faiss::IndexRowwiseMinMax::sa_code_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808191"></a>

## faiss::IndexRowwiseMinMax::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 91 · prototype

```
void faiss::IndexRowwiseMinMax::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808192"></a>

## faiss::IndexRowwiseMinMax::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexRowwiseMinMax.h, строка 92 · prototype

```
void faiss::IndexRowwiseMinMax::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808193"></a>

## faiss::IndexScalarQuantizer::IndexScalarQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 35 · prototype

```
faiss::IndexScalarQuantizer::IndexScalarQuantizer(int d,ScalarQuantizer::QuantizerType qtype,MetricType metric=METRIC_L2)
```

Комментарий исходника

```
Constructor.

@param d      dimensionality of the input vectors
@param qtype  type of scalar quantizer (e.g., QT_4bit)
@param metric distance metric used for search (default: METRIC_L2)
```

<a id="sym-1808194"></a>

## faiss::IndexScalarQuantizer::IndexScalarQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 40 · prototype

```
faiss::IndexScalarQuantizer::IndexScalarQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808195"></a>

## faiss::IndexScalarQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 42 · prototype

```
void faiss::IndexScalarQuantizer::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808196"></a>

## faiss::IndexScalarQuantizer::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 44 · prototype

```
void faiss::IndexScalarQuantizer::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808197"></a>

## faiss::IndexScalarQuantizer::get_FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 52 · prototype

```
FlatCodesDistanceComputer * faiss::IndexScalarQuantizer::get_FlatCodesDistanceComputer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808198"></a>

## faiss::IndexScalarQuantizer::sa_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 55 · prototype

```
void faiss::IndexScalarQuantizer::sa_encode(idx_t n,const float * x,uint8_t * bytes) const
```

Комментарий исходника

```
standalone codec interface
```

<a id="sym-1808199"></a>

## faiss::IndexScalarQuantizer::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 57 · prototype

```
void faiss::IndexScalarQuantizer::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808200"></a>

## faiss::IndexIVFScalarQuantizer::IndexIVFScalarQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 69 · prototype

```
faiss::IndexIVFScalarQuantizer::IndexIVFScalarQuantizer(Index * quantizer,size_t d,size_t nlist,ScalarQuantizer::QuantizerType qtype,MetricType metric=METRIC_L2,bool by_residual=true,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808201"></a>

## faiss::IndexIVFScalarQuantizer::IndexIVFScalarQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 78 · prototype

```
faiss::IndexIVFScalarQuantizer::IndexIVFScalarQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808202"></a>

## faiss::IndexIVFScalarQuantizer::train_encoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 80 · prototype

```
void faiss::IndexIVFScalarQuantizer::train_encoder(idx_t n,const float * x,const idx_t * assign)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808203"></a>

## faiss::IndexIVFScalarQuantizer::train_encoder_num_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 82 · prototype

```
idx_t faiss::IndexIVFScalarQuantizer::train_encoder_num_vectors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808204"></a>

## faiss::IndexIVFScalarQuantizer::encode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 84 · prototype

```
void faiss::IndexIVFScalarQuantizer::encode_vectors(idx_t n,const float * x,const idx_t * list_nos,uint8_t * codes,bool include_listnos=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808205"></a>

## faiss::IndexIVFScalarQuantizer::decode_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 91 · prototype

```
void faiss::IndexIVFScalarQuantizer::decode_vectors(idx_t n,const uint8_t * codes,const idx_t * list_nos,float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808206"></a>

## faiss::IndexIVFScalarQuantizer::add_core

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 97 · prototype

```
void faiss::IndexIVFScalarQuantizer::add_core(idx_t n,const float * x,const idx_t * xids,const idx_t * precomputed_idx,void * inverted_list_context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808207"></a>

## faiss::IndexIVFScalarQuantizer::get_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 104 · prototype

```
InvertedListScanner * faiss::IndexIVFScalarQuantizer::get_InvertedListScanner(bool store_pairs,const IDSelector * sel,const IVFSearchParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808208"></a>

## faiss::IndexIVFScalarQuantizer::reconstruct_from_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 109 · prototype

```
void faiss::IndexIVFScalarQuantizer::reconstruct_from_offset(int64_t list_no,int64_t offset,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808209"></a>

## faiss::IndexIVFScalarQuantizer::sa_decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexScalarQuantizer.h, строка 113 · prototype

```
void faiss::IndexIVFScalarQuantizer::sa_decode(idx_t n,const uint8_t * bytes,float * x) const
```

Комментарий исходника

```
standalone codec interface
```

<a id="sym-1808210"></a>

## faiss::IndexShardsTemplate::IndexShardsTemplate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 34 · prototype

```
faiss::IndexShardsTemplate::IndexShardsTemplate(bool threaded=false,bool successive_ids=true)
```

Комментарий исходника

```
The dimension that all sub-indices must share will be the dimension of
the first sub-index added

@param threaded     do we use one thread per sub_index or do
                    queries sequentially?
@param successive_ids should we shift the returned ids by
                    the size of each sub-index or return them
                    as they are?
```

<a id="sym-1808211"></a>

## faiss::IndexShardsTemplate::IndexShardsTemplate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 45 · prototype

```
faiss::IndexShardsTemplate::IndexShardsTemplate(idx_t d,bool threaded=false,bool successive_ids=true)
```

Комментарий исходника

```
@param threaded     do we use one thread per sub_index or do
                    queries sequentially?
@param successive_ids should we shift the returned ids by
                    the size of each sub-index or return them
                    as they are?
```

<a id="sym-1808212"></a>

## faiss::IndexShardsTemplate::IndexShardsTemplate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 52 · prototype

```
faiss::IndexShardsTemplate::IndexShardsTemplate(int d,bool threaded=false,bool successive_ids=true)
```

Комментарий исходника

```
int version due to the implicit bool conversion ambiguity of int as
dimension
```

<a id="sym-1808213"></a>

## faiss::IndexShardsTemplate::add_shard

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 58 · function

```
void faiss::IndexShardsTemplate::add_shard(IndexT * index)
```

Передаёт управление this->addIndex с аргументами index. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает this->addIndex(index)
```

<a id="sym-1808214"></a>

## faiss::IndexShardsTemplate::remove_shard

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 63 · function

```
void faiss::IndexShardsTemplate::remove_shard(IndexT * index)
```

Передаёт управление this->removeIndex с аргументами index. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает this->removeIndex(index)
```

<a id="sym-1808215"></a>

## faiss::IndexShardsTemplate::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 68 · prototype

```
void faiss::IndexShardsTemplate::add(idx_t n,const component_t * x)
```

Комментарий исходника

```
supported only for sub-indices that implement add_with_ids
```

<a id="sym-1808216"></a>

## faiss::IndexShardsTemplate::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 81 · prototype

```
void faiss::IndexShardsTemplate::add_with_ids(idx_t n,const component_t * x,const idx_t * xids)
```

Комментарий исходника

```
Cases (successive_ids, xids):
- true, non-NULL       ERROR: it makes no sense to pass in ids and
                       request them to be shifted
- true, NULL           OK: but should be called only once (calls add()
                       on sub-indexes).
- false, non-NULL      OK: will call add_with_ids with passed in xids
                       distributed evenly over shards
- false, NULL          OK: will call add_with_ids on each sub-index,
                       starting at ntotal
```

<a id="sym-1808217"></a>

## faiss::IndexShardsTemplate::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 84 · prototype

```
void faiss::IndexShardsTemplate::search(idx_t n,const component_t * x,idx_t k,distance_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808218"></a>

## faiss::IndexShardsTemplate::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 92 · prototype

```
void faiss::IndexShardsTemplate::train(idx_t n,const component_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808219"></a>

## faiss::IndexShardsTemplate::syncWithSubIndexes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 98 · prototype

```
void faiss::IndexShardsTemplate::syncWithSubIndexes()
```

Комментарий исходника

```
Synchronize the top-level index (IndexShards) with data in the
sub-indices
```

<a id="sym-1808220"></a>

## faiss::IndexShardsTemplate::onAfterAddIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 102 · prototype

```
void faiss::IndexShardsTemplate::onAfterAddIndex(IndexT * index)
```

Комментарий исходника

```
Called just after an index is added
```

<a id="sym-1808221"></a>

## faiss::IndexShardsTemplate::onAfterRemoveIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShards.h, строка 105 · prototype

```
void faiss::IndexShardsTemplate::onAfterRemoveIndex(IndexT * index)
```

Комментарий исходника

```
Called just after an index is removed
```

<a id="sym-1808222"></a>

## faiss::IndexShardsIVF::IndexShardsIVF

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShardsIVF.h, строка 20 · prototype

```
faiss::IndexShardsIVF::IndexShardsIVF(Index * quantizer,size_t nlist,bool threaded=false,bool successive_ids=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808223"></a>

## faiss::IndexShardsIVF::addIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShardsIVF.h, строка 26 · prototype

```
void faiss::IndexShardsIVF::addIndex(Index * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808224"></a>

## faiss::IndexShardsIVF::add_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShardsIVF.h, строка 28 · prototype

```
void faiss::IndexShardsIVF::add_with_ids(idx_t n,const component_t * x,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808225"></a>

## faiss::IndexShardsIVF::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShardsIVF.h, строка 31 · prototype

```
void faiss::IndexShardsIVF::train(idx_t n,const component_t * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808226"></a>

## faiss::IndexShardsIVF::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/IndexShardsIVF.h, строка 33 · prototype

```
void faiss::IndexShardsIVF::search(idx_t n,const component_t * x,idx_t k,distance_t * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808227"></a>

## faiss::MatrixStats::MatrixStats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MatrixStats.h, строка 26 · prototype

```
faiss::MatrixStats::MatrixStats(size_t n,size_t d,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808228"></a>

## faiss::MatrixStats::PerDimStats::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MatrixStats.h, строка 55 · prototype

```
void faiss::MatrixStats::PerDimStats::add(float x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808229"></a>

## faiss::MatrixStats::PerDimStats::compute_mean_std

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MatrixStats.h, строка 56 · prototype

```
void faiss::MatrixStats::PerDimStats::compute_mean_std()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808230"></a>

## faiss::MatrixStats::do_comment

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MatrixStats.h, строка 68 · prototype

```
void faiss::MatrixStats::do_comment(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808231"></a>

## faiss::IndexSplitVectors::IndexSplitVectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 30 · prototype

```
faiss::IndexSplitVectors::IndexSplitVectors(idx_t d,bool threaded=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808232"></a>

## faiss::IndexSplitVectors::add_sub_index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 32 · prototype

```
void faiss::IndexSplitVectors::add_sub_index(Index *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808233"></a>

## faiss::IndexSplitVectors::sync_with_sub_indexes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 33 · prototype

```
void faiss::IndexSplitVectors::sync_with_sub_indexes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808234"></a>

## faiss::IndexSplitVectors::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 35 · prototype

```
void faiss::IndexSplitVectors::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808235"></a>

## faiss::IndexSplitVectors::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 37 · prototype

```
void faiss::IndexSplitVectors::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808236"></a>

## faiss::IndexSplitVectors::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 45 · prototype

```
void faiss::IndexSplitVectors::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808237"></a>

## faiss::IndexSplitVectors::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 47 · prototype

```
void faiss::IndexSplitVectors::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808238"></a>

## faiss::IndexRandom::IndexRandom

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 58 · prototype

```
faiss::IndexRandom::IndexRandom(idx_t d,idx_t ntotal=0,int64_t seed=1234,MetricType mt=METRIC_L2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808239"></a>

## faiss::IndexRandom::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 64 · prototype

```
void faiss::IndexRandom::add(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808240"></a>

## faiss::IndexRandom::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 66 · prototype

```
void faiss::IndexRandom::search(idx_t n,const float * x,idx_t k,float * distances,idx_t * labels,const SearchParameters * params=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808241"></a>

## faiss::IndexRandom::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 74 · prototype

```
void faiss::IndexRandom::reconstruct(idx_t key,float * recons) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808242"></a>

## faiss::IndexRandom::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetaIndexes.h, строка 76 · prototype

```
void faiss::IndexRandom::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808243"></a>

## faiss::is_similarity_metric

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/MetricType.h, строка 50 · function

```
bool faiss::is_similarity_metric(MetricType metric_type)
```

AST · строки 50–53

```
51 Возвращает ((metric_type == METRIC_INNER_PRODUCT) || (metric_type == METRIC_Jaccard))
```

<a id="sym-1808244"></a>

## faiss::VectorTransform::VectorTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 29 · function

```
faiss::VectorTransform::VectorTransform(int d_in=0,int d_out=0)
```

AST · строки 29–30

```
30 Инициализирует — : d_in(d_in), d_out(d_out), is_trained(true)
30 Пустое тело функции.
```

<a id="sym-1808245"></a>

## faiss::VectorTransform::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 42 · prototype

```
void faiss::VectorTransform::train(idx_t n,const float * x)
```

Комментарий исходника

```
Perform training on a representative set of vectors. Does
nothing by default.

@param n      nb of training vectors
@param x      training vectors, size n * d
```

<a id="sym-1808246"></a>

## faiss::VectorTransform::apply

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 49 · prototype

```
float * faiss::VectorTransform::apply(idx_t n,const float * x) const
```

Комментарий исходника

```
apply the transformation and return the result in an allocated pointer
@param     n number of vectors to transform
@param     x input vectors, size n * d_in
@return    output vectors, size n * d_out
```

<a id="sym-1808247"></a>

## faiss::VectorTransform::apply_noalloc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 56 · prototype

```
void faiss::VectorTransform::apply_noalloc(idx_t n,const float * x,float * xt) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808248"></a>

## faiss::VectorTransform::reverse_transform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 60 · prototype

```
void faiss::VectorTransform::reverse_transform(idx_t n,const float * xt,float * x) const
```

Комментарий исходника

```
reverse transformation. May not be implemented or may return
approximate result
```

<a id="sym-1808249"></a>

## faiss::VectorTransform::check_identical

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 63 · prototype

```
void faiss::VectorTransform::check_identical(const VectorTransform & other) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808250"></a>

## faiss::VectorTransform::~VectorTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 65 · function

```
faiss::VectorTransform::~VectorTransform()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1808251"></a>

## faiss::LinearTransform::LinearTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 84 · prototype

```
faiss::LinearTransform::LinearTransform(int d_in=0,int d_out=0,bool have_bias=false)
```

Комментарий исходника

```
both d_in > d_out and d_out < d_in are supported
```

<a id="sym-1808252"></a>

## faiss::LinearTransform::apply_noalloc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 90 · prototype

```
void faiss::LinearTransform::apply_noalloc(idx_t n,const float * x,float * xt) const
```

Комментарий исходника

```
same as apply, but result is pre-allocated
```

<a id="sym-1808253"></a>

## faiss::LinearTransform::transform_transpose

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 94 · prototype

```
void faiss::LinearTransform::transform_transpose(idx_t n,const float * y,float * x) const
```

Комментарий исходника

```
compute x = A^T * (x - b)
is reverse transform if A has orthonormal lines
```

<a id="sym-1808254"></a>

## faiss::LinearTransform::reverse_transform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 97 · prototype

```
void faiss::LinearTransform::reverse_transform(idx_t n,const float * xt,float * x) const
```

Комментарий исходника

```
works only if is_orthonormal
```

<a id="sym-1808255"></a>

## faiss::LinearTransform::set_is_orthonormal

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 100 · prototype

```
void faiss::LinearTransform::set_is_orthonormal()
```

Комментарий исходника

```
compute A^T * A to set the is_orthonormal flag
```

<a id="sym-1808256"></a>

## faiss::LinearTransform::print_if_verbose

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 103 · prototype

```
void faiss::LinearTransform::print_if_verbose(const char * name,const std::vector<double> & mat,int n,int d) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808257"></a>

## faiss::LinearTransform::check_identical

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 109 · prototype

```
void faiss::LinearTransform::check_identical(const VectorTransform & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808258"></a>

## faiss::LinearTransform::~LinearTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 111 · function

```
faiss::LinearTransform::~LinearTransform()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1808259"></a>

## faiss::RandomRotationMatrix::RandomRotationMatrix

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 117 · function

```
faiss::RandomRotationMatrix::RandomRotationMatrix(int d_in,int d_out)
```

AST · строки 117–118

```
118 Инициализирует — : LinearTransform(d_in, d_out, false)
118 Пустое тело функции.
```

<a id="sym-1808260"></a>

## faiss::RandomRotationMatrix::init

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 121 · prototype

```
void faiss::RandomRotationMatrix::init(int seed)
```

Комментарий исходника

```
must be called before the transform is used
```

<a id="sym-1808261"></a>

## faiss::RandomRotationMatrix::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 124 · prototype

```
void faiss::RandomRotationMatrix::train(idx_t n,const float * x)
```

Комментарий исходника

```
initializes with an arbitrary seed
```

<a id="sym-1808262"></a>

## faiss::RandomRotationMatrix::RandomRotationMatrix

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 126 · function

```
faiss::RandomRotationMatrix::RandomRotationMatrix()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1808263"></a>

## faiss::PCAMatrix::PCAMatrix

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 162 · prototype

```
faiss::PCAMatrix::PCAMatrix(int d_in=0,int d_out=0,float eigen_power=0,bool random_rotation=false)
```

Комментарий исходника

```
the final matrix is computed after random rotation and/or whitening
```

<a id="sym-1808264"></a>

## faiss::PCAMatrix::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 170 · prototype

```
void faiss::PCAMatrix::train(idx_t n,const float * x)
```

Комментарий исходника

```
train on n vectors. If n < d_in then the eigenvector matrix
will be completed with 0s
```

<a id="sym-1808265"></a>

## faiss::PCAMatrix::copy_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 173 · prototype

```
void faiss::PCAMatrix::copy_from(const PCAMatrix & other)
```

Комментарий исходника

```
copy pre-trained PCA matrix
```

<a id="sym-1808266"></a>

## faiss::PCAMatrix::prepare_Ab

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 176 · prototype

```
void faiss::PCAMatrix::prepare_Ab()
```

Комментарий исходника

```
called after mean, PCAMat and eigenvalues are computed
```

<a id="sym-1808267"></a>

## faiss::ITQMatrix::ITQMatrix

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 195 · prototype

```
faiss::ITQMatrix::ITQMatrix(int d=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808268"></a>

## faiss::ITQMatrix::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 197 · prototype

```
void faiss::ITQMatrix::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808269"></a>

## faiss::ITQTransform::ITQTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 213 · prototype

```
faiss::ITQTransform::ITQTransform(int d_in=0,int d_out=0,bool do_pca=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808270"></a>

## faiss::ITQTransform::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 215 · prototype

```
void faiss::ITQTransform::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808271"></a>

## faiss::ITQTransform::apply_noalloc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 217 · prototype

```
void faiss::ITQTransform::apply_noalloc(idx_t n,const float * x,float * xt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808272"></a>

## faiss::ITQTransform::check_identical

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 219 · prototype

```
void faiss::ITQTransform::check_identical(const VectorTransform & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808273"></a>

## faiss::OPQMatrix::OPQMatrix

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 247 · prototype

```
faiss::OPQMatrix::OPQMatrix(int d=0,int M=1,int d2=-1)
```

Комментарий исходника

```
if d2 != -1, output vectors of this dimension
```

<a id="sym-1808274"></a>

## faiss::OPQMatrix::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 249 · prototype

```
void faiss::OPQMatrix::train(idx_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808275"></a>

## faiss::RemapDimensionsTransform::RemapDimensionsTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 260 · prototype

```
faiss::RemapDimensionsTransform::RemapDimensionsTransform(int d_in,int d_out,const int * map)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808276"></a>

## faiss::RemapDimensionsTransform::RemapDimensionsTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 265 · prototype

```
faiss::RemapDimensionsTransform::RemapDimensionsTransform(int d_in,int d_out,bool uniform=true)
```

Комментарий исходника

```
remap input to output, skipping or inserting dimensions as needed
if uniform: distribute dimensions uniformly
otherwise just take the d_out first ones.
```

<a id="sym-1808277"></a>

## faiss::RemapDimensionsTransform::apply_noalloc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 267 · prototype

```
void faiss::RemapDimensionsTransform::apply_noalloc(idx_t n,const float * x,float * xt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808278"></a>

## faiss::RemapDimensionsTransform::reverse_transform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 270 · prototype

```
void faiss::RemapDimensionsTransform::reverse_transform(idx_t n,const float * xt,float * x) const
```

Комментарий исходника

```
reverse transform correct only when the mapping is a permutation
```

<a id="sym-1808279"></a>

## faiss::RemapDimensionsTransform::RemapDimensionsTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 272 · function

```
faiss::RemapDimensionsTransform::RemapDimensionsTransform()
```

AST · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-1808280"></a>

## faiss::RemapDimensionsTransform::check_identical

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 274 · prototype

```
void faiss::RemapDimensionsTransform::check_identical(const VectorTransform & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808281"></a>

## faiss::NormalizationTransform::NormalizationTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 281 · prototype

```
faiss::NormalizationTransform::NormalizationTransform(int d,float norm=2.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808282"></a>

## faiss::NormalizationTransform::NormalizationTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 282 · prototype

```
faiss::NormalizationTransform::NormalizationTransform()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808283"></a>

## faiss::NormalizationTransform::apply_noalloc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 284 · prototype

```
void faiss::NormalizationTransform::apply_noalloc(idx_t n,const float * x,float * xt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808284"></a>

## faiss::NormalizationTransform::reverse_transform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 287 · prototype

```
void faiss::NormalizationTransform::reverse_transform(idx_t n,const float * xt,float * x) const
```

Комментарий исходника

```
Identity transform since norm is not revertible
```

<a id="sym-1808285"></a>

## faiss::NormalizationTransform::check_identical

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 289 · prototype

```
void faiss::NormalizationTransform::check_identical(const VectorTransform & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808286"></a>

## faiss::CenteringTransform::CenteringTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 297 · prototype

```
faiss::CenteringTransform::CenteringTransform(int d=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808287"></a>

## faiss::CenteringTransform::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 300 · prototype

```
void faiss::CenteringTransform::train(idx_t n,const float * x)
```

Комментарий исходника

```
train on n vectors.
```

<a id="sym-1808288"></a>

## faiss::CenteringTransform::apply_noalloc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 303 · prototype

```
void faiss::CenteringTransform::apply_noalloc(idx_t n,const float * x,float * xt) const
```

Комментарий исходника

```
subtract the mean
```

<a id="sym-1808289"></a>

## faiss::CenteringTransform::reverse_transform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 306 · prototype

```
void faiss::CenteringTransform::reverse_transform(idx_t n,const float * xt,float * x) const
```

Комментарий исходника

```
add the mean
```

<a id="sym-1808290"></a>

## faiss::CenteringTransform::check_identical

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/VectorTransform.h, строка 308 · prototype

```
void faiss::CenteringTransform::check_identical(const VectorTransform & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808291"></a>

## faiss::clone_index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/clone_index.h, строка 23 · prototype

```
Index * faiss::clone_index(const Index *)
```

Комментарий исходника

```
cloning functions
```

<a id="sym-1808292"></a>

## faiss::Cloner::clone_VectorTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/clone_index.h, строка 29 · prototype

```
VectorTransform * faiss::Cloner::clone_VectorTransform(const VectorTransform *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808293"></a>

## faiss::Cloner::clone_Index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/clone_index.h, строка 30 · prototype

```
Index * faiss::Cloner::clone_Index(const Index *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808294"></a>

## faiss::Cloner::clone_IndexIVF

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/clone_index.h, строка 31 · prototype

```
IndexIVF * faiss::Cloner::clone_IndexIVF(const IndexIVF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808295"></a>

## faiss::Cloner::~Cloner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/clone_index.h, строка 32 · function

```
faiss::Cloner::~Cloner()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1808296"></a>

## faiss::clone_Quantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/clone_index.h, строка 35 · prototype

```
Quantizer * faiss::clone_Quantizer(const Quantizer * quant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808297"></a>

## faiss::clone_binary_index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/clone_index.h, строка 37 · prototype

```
IndexBinary * faiss::clone_binary_index(const IndexBinary * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808298"></a>

## faiss::AdditiveQuantizer::compute_codebook_tables

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 48 · prototype

```
void faiss::AdditiveQuantizer::compute_codebook_tables()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808299"></a>

## faiss::AdditiveQuantizer::encode_norm

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 62 · prototype

```
uint64_t faiss::AdditiveQuantizer::encode_norm(float norm) const
```

Комментарий исходника

```
encode a norm into norm_bits bits
```

<a id="sym-1808300"></a>

## faiss::AdditiveQuantizer::encode_qcint

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 65 · prototype

```
uint32_t faiss::AdditiveQuantizer::encode_qcint(float x) const
```

Комментарий исходника

```
encode norm by non-uniform scalar quantization
```

<a id="sym-1808301"></a>

## faiss::AdditiveQuantizer::decode_qcint

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 68 · prototype

```
float faiss::AdditiveQuantizer::decode_qcint(uint32_t c) const
```

Комментарий исходника

```
decode norm by non-uniform scalar quantization
```

<a id="sym-1808302"></a>

## faiss::AdditiveQuantizer::AdditiveQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 88 · prototype

```
faiss::AdditiveQuantizer::AdditiveQuantizer(size_t d,const std::vector<size_t> & nbits,Search_type_t search_type=ST_decompress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808303"></a>

## faiss::AdditiveQuantizer::AdditiveQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 93 · prototype

```
faiss::AdditiveQuantizer::AdditiveQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808304"></a>

## faiss::AdditiveQuantizer::set_derived_values

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 96 · prototype

```
void faiss::AdditiveQuantizer::set_derived_values()
```

Комментарий исходника

```
< compute derived values when d, M and nbits have been set
```

<a id="sym-1808305"></a>

## faiss::AdditiveQuantizer::train_norm

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 99 · prototype

```
void faiss::AdditiveQuantizer::train_norm(size_t n,const float * norms)
```

Комментарий исходника

```
< Train the norm quantizer
```

<a id="sym-1808306"></a>

## faiss::AdditiveQuantizer::compute_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 101 · function

```
void faiss::AdditiveQuantizer::compute_codes(const float * x,uint8_t * codes,size_t n) const
```

Передаёт управление compute_codes_add_centroids с аргументами x, codes, n. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает compute_codes_add_centroids(x, codes, n)
```

<a id="sym-1808307"></a>

## faiss::AdditiveQuantizer::compute_codes_add_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 112 · prototype

```
void faiss::AdditiveQuantizer::compute_codes_add_centroids(const float * x,uint8_t * codes,size_t n,const float * centroids=nullptr) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808308"></a>

## faiss::AdditiveQuantizer::pack_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 127 · prototype

```
void faiss::AdditiveQuantizer::pack_codes(size_t n,const int32_t * codes,uint8_t * packed_codes,int64_t ld_codes=-1,const float * norms=nullptr,const float * centroids=nullptr) const
```

Комментарий исходника

```
pack a series of code to bit-compact format

@param codes        codes to be packed, size n * code_size
@param packed_codes output bit-compact codes
@param ld_codes     leading dimension of codes
@param norms        norms of the vectors (size n). Will be computed if
                    needed but not provided
@param centroids    centroids to be added to x, size n * d
```

<a id="sym-1808309"></a>

## faiss::AdditiveQuantizer::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 140 · prototype

```
void faiss::AdditiveQuantizer::decode(const uint8_t * codes,float * x,size_t n) const
```

Комментарий исходника

```
Decode a set of vectors

@param codes  codes to decode, size n * code_size
@param x      output vectors, size n * d
```

<a id="sym-1808310"></a>

## faiss::AdditiveQuantizer::decode_unpacked

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 147 · prototype

```
void faiss::AdditiveQuantizer::decode_unpacked(const int32_t * codes,float * x,size_t n,int64_t ld_codes=-1) const
```

Комментарий исходника

```
Decode a set of vectors in non-packed format

@param codes  codes to decode, size n * ld_codes
@param x      output vectors, size n * d
```

<a id="sym-1808311"></a>

## faiss::AdditiveQuantizer::compute_1_distance_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 164 · prototype

```
float faiss::AdditiveQuantizer::compute_1_distance_LUT(const uint8_t * codes,const float * LUT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808312"></a>

## faiss::AdditiveQuantizer::decode_64bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 175 · prototype

```
void faiss::AdditiveQuantizer::decode_64bit(idx_t n,float * x) const
```

Комментарий исходника

```
decoding function for a code in a 64-bit word
```

<a id="sym-1808313"></a>

## faiss::AdditiveQuantizer::compute_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 185 · prototype

```
void faiss::AdditiveQuantizer::compute_LUT(size_t n,const float * xq,float * LUT,float alpha=1.0f,long ld_lut=-1) const
```

Комментарий исходника

```
Compute inner-product look-up tables. Used in the centroid search
functions.

@param xq     query vector, size (n, d)
@param LUT    look-up table, size (n, total_codebook_size)
@param alpha  compute alpha * inner-product
@param ld_lut  leading dimension of LUT
```

<a id="sym-1808314"></a>

## faiss::AdditiveQuantizer::knn_centroids_inner_product

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 193 · prototype

```
void faiss::AdditiveQuantizer::knn_centroids_inner_product(idx_t n,const float * xq,idx_t k,float * distances,idx_t * labels) const
```

Комментарий исходника

```
exact IP search
```

<a id="sym-1808315"></a>

## faiss::AdditiveQuantizer::compute_centroid_norms

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 204 · prototype

```
void faiss::AdditiveQuantizer::compute_centroid_norms(float * norms) const
```

Комментарий исходника

```
For L2 search we need the L2 norms of the centroids

@param norms    output norms table, size total_codebook_size
```

<a id="sym-1808316"></a>

## faiss::AdditiveQuantizer::knn_centroids_L2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AdditiveQuantizer.h, строка 207 · prototype

```
void faiss::AdditiveQuantizer::knn_centroids_L2(idx_t n,const float * xq,idx_t k,float * distances,idx_t * labels,const float * centroid_norms) const
```

Комментарий исходника

```
Exact L2 search, with precomputed norms
```

<a id="sym-1808317"></a>

## faiss::RangeSearchResult::RangeSearchResult

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 40 · prototype

```
faiss::RangeSearchResult::RangeSearchResult(size_t nq,bool alloc_lims=true)
```

Комментарий исходника

```
lims must be allocated on input to range_search.
```

<a id="sym-1808318"></a>

## faiss::RangeSearchResult::do_allocation

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 44 · prototype

```
void faiss::RangeSearchResult::do_allocation()
```

Комментарий исходника

```
called when lims contains the nb of elements result entries
for each query
```

<a id="sym-1808319"></a>

## faiss::RangeSearchResult::~RangeSearchResult

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 46 · prototype

```
faiss::RangeSearchResult::~RangeSearchResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808320"></a>

## faiss::BufferList::BufferList

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 73 · prototype

```
faiss::BufferList::BufferList(size_t buffer_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808321"></a>

## faiss::BufferList::~BufferList

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 75 · prototype

```
faiss::BufferList::~BufferList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808322"></a>

## faiss::BufferList::append_buffer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 78 · prototype

```
void faiss::BufferList::append_buffer()
```

Комментарий исходника

```
create a new buffer
```

<a id="sym-1808323"></a>

## faiss::BufferList::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 81 · prototype

```
void faiss::BufferList::add(idx_t id,float dis)
```

Комментарий исходника

```
add one result, possibly appending a new buffer if needed
```

<a id="sym-1808324"></a>

## faiss::BufferList::copy_range

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 85 · prototype

```
void faiss::BufferList::copy_range(size_t ofs,size_t n,idx_t * dest_ids,float * dest_dis)
```

Комментарий исходника

```
copy elements ofs:ofs+n-1 seen as linear data in the buffers to
tables dest_ids, dest_dis
```

<a id="sym-1808325"></a>

## faiss::RangeQueryResult::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 97 · prototype

```
void faiss::RangeQueryResult::add(float dis,idx_t id)
```

Комментарий исходника

```
called by search function to report a new result
```

<a id="sym-1808326"></a>

## faiss::RangeSearchPartialResult::RangeSearchPartialResult

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 105 · prototype

```
faiss::RangeSearchPartialResult::RangeSearchPartialResult(RangeSearchResult * res_in)
```

Комментарий исходника

```
eventually the result will be stored in res_in
```

<a id="sym-1808327"></a>

## faiss::RangeSearchPartialResult::new_result

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 111 · prototype

```
RangeQueryResult & faiss::RangeSearchPartialResult::new_result(idx_t qno)
```

Комментарий исходника

```
begin a new result
```

<a id="sym-1808328"></a>

## faiss::RangeSearchPartialResult::finalize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 116 · prototype

```
void faiss::RangeSearchPartialResult::finalize()
```

Комментарий исходника

```
***************************************
functions used at the end of the search to merge the result
lists
```

<a id="sym-1808329"></a>

## faiss::RangeSearchPartialResult::set_lims

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 119 · prototype

```
void faiss::RangeSearchPartialResult::set_lims()
```

Комментарий исходника

```
called by range_search before do_allocation
```

<a id="sym-1808330"></a>

## faiss::RangeSearchPartialResult::copy_result

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 122 · prototype

```
void faiss::RangeSearchPartialResult::copy_result(bool incremental=false)
```

Комментарий исходника

```
called by range_search after do_allocation
```

<a id="sym-1808331"></a>

## faiss::RangeSearchPartialResult::merge

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 126 · prototype

```
void faiss::RangeSearchPartialResult::merge(std::vector<RangeSearchPartialResult * > & partial_results,bool do_delete=true)
```

Комментарий исходника

```
merge a set of PartialResult's into one RangeSearchResult
on output the partialresults are empty!
```

<a id="sym-1808332"></a>

## faiss::InterruptCallback::want_interrupt

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 136 · prototype

```
bool faiss::InterruptCallback::want_interrupt()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808333"></a>

## faiss::InterruptCallback::~InterruptCallback

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 137 · function

```
faiss::InterruptCallback::~InterruptCallback()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1808334"></a>

## faiss::InterruptCallback::clear_instance

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 144 · prototype

```
void faiss::InterruptCallback::clear_instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808335"></a>

## faiss::InterruptCallback::check

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 152 · prototype

```
void faiss::InterruptCallback::check()
```

Комментарий исходника

```
check if:
- an interrupt callback is set
- the callback returns true
if this is the case, then throw an exception. Should not be called
from multiple threads.
```

<a id="sym-1808336"></a>

## faiss::InterruptCallback::is_interrupted

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 156 · prototype

```
bool faiss::InterruptCallback::is_interrupted()
```

Комментарий исходника

```
same as check() but return true if is interrupted instead of
throwing. Can be called from multiple threads.
```

<a id="sym-1808337"></a>

## faiss::InterruptCallback::get_period_hint

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 161 · prototype

```
size_t faiss::InterruptCallback::get_period_hint(size_t flops)
```

Комментарий исходника

```
assuming each iteration takes a certain number of flops, what
is a reasonable interval to check for interrupts?
```

<a id="sym-1808338"></a>

## faiss::TimeoutCallback::want_interrupt

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 167 · prototype

```
bool faiss::TimeoutCallback::want_interrupt()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808339"></a>

## faiss::TimeoutCallback::set_timeout

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 168 · prototype

```
void faiss::TimeoutCallback::set_timeout(double timeout_in_seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808340"></a>

## faiss::TimeoutCallback::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 169 · prototype

```
void faiss::TimeoutCallback::reset(double timeout_in_seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808341"></a>

## faiss::VisitedTable::VisitedTable

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 177 · function

```
faiss::VisitedTable::VisitedTable(int size)
```

AST · строки 177–177

```
177 Инициализирует — : visited(size), visno(1)
177 Пустое тело функции.
```

<a id="sym-1808342"></a>

## faiss::VisitedTable::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 180 · function

```
void faiss::VisitedTable::set(int no)
```

AST · строки 180–182

```
181 Записывает в visited[no] значение visno
```

<a id="sym-1808343"></a>

## faiss::VisitedTable::get

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 185 · function

```
bool faiss::VisitedTable::get(int no) const
```

AST · строки 185–187

```
186 Возвращает visited[no] == visno
```

<a id="sym-1808344"></a>

## faiss::VisitedTable::advance

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/AuxIndexStructures.h, строка 190 · function

```
void faiss::VisitedTable::advance()
```

AST · строки 190–197

```
191 Операция — visno++
192 Если (visno == 250)
194   Вызывает memset(visited.data(), 0, sizeof(visited[0]) * visited.size())
195   Записывает в visno значение 1
```

<a id="sym-1808345"></a>

## faiss::CodePacker::pack_1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/CodePacker.h, строка 26 · prototype

```
void faiss::CodePacker::pack_1(const uint8_t * flat_code,size_t offset,uint8_t * block) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808346"></a>

## faiss::CodePacker::unpack_1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/CodePacker.h, строка 34 · prototype

```
void faiss::CodePacker::unpack_1(const uint8_t * block,size_t offset,uint8_t * flat_code) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808347"></a>

## faiss::CodePacker::pack_all

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/CodePacker.h, строка 42 · prototype

```
void faiss::CodePacker::pack_all(const uint8_t * flat_codes,uint8_t * block) const
```

Комментарий исходника

```
pack all codes in a block
```

<a id="sym-1808348"></a>

## faiss::CodePacker::unpack_all

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/CodePacker.h, строка 49 · prototype

```
void faiss::CodePacker::unpack_all(const uint8_t * block,uint8_t * flat_codes) const
```

Комментарий исходника

```
unpack all codes in a block
```

<a id="sym-1808349"></a>

## faiss::CodePacker::~CodePacker

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/CodePacker.h, строка 55 · function

```
faiss::CodePacker::~CodePacker()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1808350"></a>

## faiss::CodePackerFlat::CodePackerFlat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/CodePacker.h, строка 60 · prototype

```
faiss::CodePackerFlat::CodePackerFlat(size_t code_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808351"></a>

## faiss::CodePackerFlat::pack_1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/CodePacker.h, строка 62 · prototype

```
void faiss::CodePackerFlat::pack_1(const uint8_t * flat_code,size_t offset,uint8_t * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808352"></a>

## faiss::CodePackerFlat::unpack_1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/CodePacker.h, строка 64 · prototype

```
void faiss::CodePackerFlat::unpack_1(const uint8_t * block,size_t offset,uint8_t * flat_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808353"></a>

## faiss::CodePackerFlat::pack_all

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/CodePacker.h, строка 67 · prototype

```
void faiss::CodePackerFlat::pack_all(const uint8_t * flat_codes,uint8_t * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808354"></a>

## faiss::CodePackerFlat::unpack_all

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/CodePacker.h, строка 68 · prototype

```
void faiss::CodePackerFlat::unpack_all(const uint8_t * block,uint8_t * flat_codes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808355"></a>

## faiss::DistanceComputer::set_query

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 28 · prototype

```
void faiss::DistanceComputer::set_query(const float * x)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808356"></a>

## faiss::DistanceComputer::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 31 · prototype

```
float faiss::DistanceComputer::operator ()(idx_t i)
```

Явное объявление · строки 31–31

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1808357"></a>

## faiss::DistanceComputer::distances_batch_4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 36 · function

```
void faiss::DistanceComputer::distances_batch_4(const idx_t idx0,const idx_t idx1,const idx_t idx2,const idx_t idx3,float & dis0,float & dis1,float & dis2,float & dis3)
```

AST с фрагментами · строки 36–54

```
46 Объявляет — const float d0 = this->operator()(idx0);
47 Объявляет — const float d1 = this->operator()(idx1);
48 Объявляет — const float d2 = this->operator()(idx2);
49 Объявляет — const float d3 = this->operator()(idx3);
50 Записывает в dis0 значение d0
51 Записывает в dis1 значение d1
52 Записывает в dis2 значение d2
53 Записывает в dis3 значение d3
```

<a id="sym-1808358"></a>

## faiss::DistanceComputer::symmetric_dis

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 57 · prototype

```
float faiss::DistanceComputer::symmetric_dis(idx_t i,idx_t j)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808359"></a>

## faiss::DistanceComputer::~DistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 59 · function

```
faiss::DistanceComputer::~DistanceComputer()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1808360"></a>

## faiss::NegativeDistanceComputer::NegativeDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 69 · function

```
faiss::NegativeDistanceComputer::NegativeDistanceComputer(DistanceComputer * basedis)
```

AST · строки 69–70

```
70 Инициализирует — : basedis(basedis)
70 Пустое тело функции.
```

<a id="sym-1808361"></a>

## faiss::NegativeDistanceComputer::set_query

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 72 · function

```
void faiss::NegativeDistanceComputer::set_query(const float * x)
```

Передаёт управление basedis->set_query с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
73 Вызывает basedis->set_query(x)
```

<a id="sym-1808362"></a>

## faiss::NegativeDistanceComputer::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 77 · function

```
float faiss::NegativeDistanceComputer::operator ()(idx_t i)
```

AST · строки 77–79

```
78 Возвращает -(*basedis)(i)
```

<a id="sym-1808363"></a>

## faiss::NegativeDistanceComputer::distances_batch_4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 81 · function

```
void faiss::NegativeDistanceComputer::distances_batch_4(const idx_t idx0,const idx_t idx1,const idx_t idx2,const idx_t idx3,float & dis0,float & dis1,float & dis2,float & dis3)
```

AST · строки 81–96

```
90 Вызывает basedis->distances_batch_4( idx0, idx1, idx2, idx3, dis0, dis1, dis2, dis3)
92 Записывает в dis0 значение -dis0
93 Записывает в dis1 значение -dis1
94 Записывает в dis2 значение -dis2
95 Записывает в dis3 значение -dis3
```

<a id="sym-1808364"></a>

## faiss::NegativeDistanceComputer::symmetric_dis

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 99 · function

```
float faiss::NegativeDistanceComputer::symmetric_dis(idx_t i,idx_t j)
```

AST · строки 99–101

```
100 Возвращает -basedis->symmetric_dis(i, j)
```

<a id="sym-1808365"></a>

## faiss::NegativeDistanceComputer::~NegativeDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 103 · function

```
faiss::NegativeDistanceComputer::~NegativeDistanceComputer()
```

AST · строки 103–105

```
104 Операция — delete basedis
```

<a id="sym-1808366"></a>

## faiss::FlatCodesDistanceComputer::FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 118 · function

```
faiss::FlatCodesDistanceComputer::FlatCodesDistanceComputer(const uint8_t * codes,size_t code_size,const float * q=nullptr)
```

AST · строки 118–122

```
122 Инициализирует — : codes(codes), code_size(code_size), q(q)
122 Пустое тело функции.
```

<a id="sym-1808367"></a>

## faiss::FlatCodesDistanceComputer::FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 124 · function

```
faiss::FlatCodesDistanceComputer::FlatCodesDistanceComputer(const float * q)
```

AST · строки 124–125

```
125 Инициализирует — : codes(nullptr), code_size(0), q(q)
125 Пустое тело функции.
```

<a id="sym-1808368"></a>

## faiss::FlatCodesDistanceComputer::FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 127 · function

```
faiss::FlatCodesDistanceComputer::FlatCodesDistanceComputer()
```

AST · строки 127–127

```
127 Инициализирует — : codes(nullptr), code_size(0), q(nullptr)
127 Пустое тело функции.
```

<a id="sym-1808369"></a>

## faiss::FlatCodesDistanceComputer::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 129 · function

```
float faiss::FlatCodesDistanceComputer::operator ()(idx_t i)
```

Возвращает результат distance_to_code с аргументами codes + i * code_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает distance_to_code(codes + i * code_size)
```

<a id="sym-1808370"></a>

## faiss::FlatCodesDistanceComputer::partial_dot_product

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 161 · function

```
float faiss::FlatCodesDistanceComputer::partial_dot_product(const idx_t,const uint32_t,const uint32_t)
```

Передаёт управление FAISS_THROW_MSG с аргументами "partial_dot_product not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 161–166

```
165 Вызывает FAISS_THROW_MSG("partial_dot_product not implemented")
```

<a id="sym-1808371"></a>

## faiss::FlatCodesDistanceComputer::distance_to_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 169 · prototype

```
float faiss::FlatCodesDistanceComputer::distance_to_code(const uint8_t * code)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808372"></a>

## faiss::FlatCodesDistanceComputer::partial_dot_product_batch_4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 173 · function

```
void faiss::FlatCodesDistanceComputer::partial_dot_product_batch_4(const idx_t idx0,const idx_t idx1,const idx_t idx2,const idx_t idx3,float & dp0,float & dp1,float & dp2,float & dp3,const uint32_t offset,const uint32_t num_components)
```

AST · строки 173–197

```
185 Объявляет — const float d0 = this->partial_dot_product(idx0, offset, num_components);
187 Объявляет — const float d1 = this->partial_dot_product(idx1, offset, num_components);
189 Объявляет — const float d2 = this->partial_dot_product(idx2, offset, num_components);
191 Объявляет — const float d3 = this->partial_dot_product(idx3, offset, num_components);
193 Записывает в dp0 значение d0
194 Записывает в dp1 значение d1
195 Записывает в dp2 значение d2
196 Записывает в dp3 значение d3
```

<a id="sym-1808373"></a>

## faiss::FlatCodesDistanceComputer::~FlatCodesDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/DistanceComputer.h, строка 199 · function

```
faiss::FlatCodesDistanceComputer::~FlatCodesDistanceComputer()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1808374"></a>

## faiss::FaissException::FaissException

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/FaissException.h, строка 23 · prototype

```
faiss::FaissException::FaissException(const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808375"></a>

## faiss::FaissException::FaissException

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/FaissException.h, строка 25 · prototype

```
faiss::FaissException::FaissException(const std::string & msg,const char * funcName,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808376"></a>

## faiss::FaissException::what

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/FaissException.h, строка 32 · prototype

```
const char * faiss::FaissException::what() const
```

Комментарий исходника

```
from std::exception
```

<a id="sym-1808377"></a>

## faiss::handleExceptions

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/FaissException.h, строка 40 · prototype

```
void faiss::handleExceptions(std::vector<std::pair<int,std::exception_ptr>> & exceptions)
```

Комментарий исходника

```
Handle multiple exceptions from worker threads, throwing an appropriate
exception that aggregates the information
The pair int is the thread that generated the exception
```

<a id="sym-1808378"></a>

## faiss::TransformedVectors::TransformedVectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/FaissException.h, строка 49 · function

```
faiss::TransformedVectors::TransformedVectors(const float * x_orig,const float * x)
```

AST · строки 49–51

```
49 Инициализирует — : x(x)
50 Записывает в own_x значение x_orig != x
```

<a id="sym-1808379"></a>

## faiss::TransformedVectors::~TransformedVectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/FaissException.h, строка 53 · function

```
faiss::TransformedVectors::~TransformedVectors()
```

AST · строки 53–57

```
54 Если (own_x)
55   Операция — delete[] x
```

<a id="sym-1808380"></a>

## faiss::demangle_cpp_symbol

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/FaissException.h, строка 61 · prototype

```
std::string faiss::demangle_cpp_symbol(const char * name)
```

Комментарий исходника

```
make typeids more readable
```

<a id="sym-1808381"></a>

## faiss::FastScanDistancePostProcessing::FastScanDistancePostProcessing

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/FastScanDistancePostProcessing.h, строка 40 · prototype

```
faiss::FastScanDistancePostProcessing::FastScanDistancePostProcessing()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1808382"></a>

## faiss::FastScanDistancePostProcessing::has_norm_scaling

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/FastScanDistancePostProcessing.h, строка 43 · function

```
bool faiss::FastScanDistancePostProcessing::has_norm_scaling() const
```

Результат определяет оператор != для левого операнда norm_scaler и правого операнда nullptr.

AST · строки 43–45

```
44 Возвращает norm_scaler != nullptr
```

<a id="sym-1808383"></a>

## faiss::FastScanDistancePostProcessing::has_query_processing

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/FastScanDistancePostProcessing.h, строка 48 · function

```
bool faiss::FastScanDistancePostProcessing::has_query_processing() const
```

Результат определяет оператор != для левого операнда query_factors и правого операнда nullptr.

AST · строки 48–50

```
49 Возвращает query_factors != nullptr
```

<a id="sym-1808384"></a>

## faiss::SearchParametersHNSW::~SearchParametersHNSW

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 56 · function

```
faiss::SearchParametersHNSW::~SearchParametersHNSW()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1808385"></a>

## faiss::HNSW::MinimaxHeap::MinimaxHeap

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 79 · function

```
faiss::HNSW::MinimaxHeap::MinimaxHeap(int n)
```

AST · строки 79–79

```
79 Инициализирует — : n(n), k(0), nvalid(0), ids(n), dis(n)
79 Пустое тело функции.
```

<a id="sym-1808386"></a>

## faiss::HNSW::MinimaxHeap::push

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 81 · prototype

```
void faiss::HNSW::MinimaxHeap::push(storage_idx_t i,float v)
```

[Одноимённые определения макроса](macros.md#macro-2337)

<a id="sym-1808387"></a>

## faiss::HNSW::MinimaxHeap::max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 83 · prototype

```
float faiss::HNSW::MinimaxHeap::max() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808388"></a>

## faiss::HNSW::MinimaxHeap::size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 85 · prototype

```
int faiss::HNSW::MinimaxHeap::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808389"></a>

## faiss::HNSW::MinimaxHeap::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 87 · prototype

```
void faiss::HNSW::MinimaxHeap::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808390"></a>

## faiss::HNSW::MinimaxHeap::pop_min

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 89 · prototype

```
int faiss::HNSW::MinimaxHeap::pop_min(float * vmin_out=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808391"></a>

## faiss::HNSW::MinimaxHeap::count_below

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 91 · prototype

```
int faiss::HNSW::MinimaxHeap::count_below(float thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808392"></a>

## faiss::HNSW::NodeDistCloser::NodeDistCloser

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 98 · function

```
faiss::HNSW::NodeDistCloser::NodeDistCloser(float d,int id)
```

AST · строки 98–98

```
98 Инициализирует — : d(d), id(id)
98 Пустое тело функции.
```

<a id="sym-1808393"></a>

## faiss::HNSW::NodeDistCloser::operator <

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 99 · function

```
bool faiss::HNSW::NodeDistCloser::operator <(const NodeDistCloser & obj1) const
```

Результат определяет оператор < для левого операнда d и правого операнда obj1.d.

AST · строки 99–101

```
100 Возвращает d < obj1.d
```

<a id="sym-1808394"></a>

## faiss::HNSW::NodeDistFarther::NodeDistFarther

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 107 · function

```
faiss::HNSW::NodeDistFarther::NodeDistFarther(float d,int id)
```

AST · строки 107–107

```
107 Инициализирует — : d(d), id(id)
107 Пустое тело функции.
```

<a id="sym-1808395"></a>

## faiss::HNSW::NodeDistFarther::operator <

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 108 · function

```
bool faiss::HNSW::NodeDistFarther::operator <(const NodeDistFarther & obj1) const
```

Результат определяет оператор > для левого операнда d и правого операнда obj1.d.

AST · строки 108–110

```
109 Возвращает d > obj1.d
```

<a id="sym-1808396"></a>

## faiss::HNSW::set_default_probas

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 160 · prototype

```
void faiss::HNSW::set_default_probas(int M,float levelMult)
```

Комментарий исходника

```
initialize the assign_probas and cum_nneighbor_per_level to
have 2*M links on level 0 and M links on levels > 0
```

<a id="sym-1808397"></a>

## faiss::HNSW::set_nb_neighbors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 163 · prototype

```
void faiss::HNSW::set_nb_neighbors(int level_no,int n)
```

Комментарий исходника

```
set nb of neighbors for this level (before adding anything)
```

<a id="sym-1808398"></a>

## faiss::HNSW::nb_neighbors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 168 · prototype

```
int faiss::HNSW::nb_neighbors(int layer_no) const
```

Комментарий исходника

```
nb of neighbors for this level
```

<a id="sym-1808399"></a>

## faiss::HNSW::cum_nb_neighbors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 171 · prototype

```
int faiss::HNSW::cum_nb_neighbors(int layer_no) const
```

Комментарий исходника

```
cumulative nb up to (and excluding) this level
```

<a id="sym-1808400"></a>

## faiss::HNSW::neighbor_range

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 174 · prototype

```
void faiss::HNSW::neighbor_range(idx_t no,int layer_no,size_t * begin,size_t * end) const
```

Комментарий исходника

```
range of entries in the neighbors table of vertex no at layer_no
```

<a id="sym-1808401"></a>

## faiss::HNSW::HNSW

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 178 · prototype

```
faiss::HNSW::HNSW(int M=32)
```

Комментарий исходника

```
only mandatory parameter: nb of neighbors
```

<a id="sym-1808402"></a>

## faiss::HNSW::random_level

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 181 · prototype

```
int faiss::HNSW::random_level()
```

Комментарий исходника

```
pick a random level for a new point
```

<a id="sym-1808403"></a>

## faiss::HNSW::fill_with_random_links

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 184 · prototype

```
void faiss::HNSW::fill_with_random_links(size_t n)
```

Комментарий исходника

```
add n random levels to table (for debugging...)
```

<a id="sym-1808404"></a>

## faiss::HNSW::add_links_starting_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 186 · prototype

```
void faiss::HNSW::add_links_starting_from(DistanceComputer & ptdis,storage_idx_t pt_id,storage_idx_t nearest,float d_nearest,int level,omp_lock_t * locks,VisitedTable & vt,bool keep_max_size_level0=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808405"></a>

## faiss::HNSW::add_with_locks

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 198 · prototype

```
void faiss::HNSW::add_with_locks(DistanceComputer & ptdis,int pt_level,int pt_id,std::vector<omp_lock_t> & locks,VisitedTable & vt,bool keep_max_size_level0=false)
```

Комментарий исходника

```
add point pt_id on all levels <= pt_level and build the link
structure for them.
```

<a id="sym-1808406"></a>

## faiss::HNSW::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 212 · prototype

```
HNSWStats faiss::HNSW::search(DistanceComputer & qdis,const IndexHNSW * index,ResultHandler<C> & res,VisitedTable & vt,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
Search interface for 1 point, single thread

NOTE: We pass a reference to the index itself to allow for additional
state information to be passed (used for Panorama progressive pruning).
The alternative would be to override both HNSW::search and
HNSWIndex::search, which would be a nuisance of code duplication.
```

<a id="sym-1808407"></a>

## faiss::HNSW::search_level_0

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 220 · prototype

```
void faiss::HNSW::search_level_0(DistanceComputer & qdis,ResultHandler<C> & res,idx_t nprobe,const storage_idx_t * nearest_i,const float * nearest_d,int search_type,HNSWStats & search_stats,VisitedTable & vt,const SearchParameters * params=nullptr) const
```

Комментарий исходника

```
search only in level 0 from a given vertex
```

<a id="sym-1808408"></a>

## faiss::HNSW::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 231 · prototype

```
void faiss::HNSW::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808409"></a>

## faiss::HNSW::clear_neighbor_tables

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 233 · prototype

```
void faiss::HNSW::clear_neighbor_tables(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808410"></a>

## faiss::HNSW::print_neighbor_stats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 234 · prototype

```
void faiss::HNSW::print_neighbor_stats(int level) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808411"></a>

## faiss::HNSW::prepare_level_tab

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 236 · prototype

```
int faiss::HNSW::prepare_level_tab(size_t n,bool preset_levels=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808412"></a>

## faiss::HNSW::shrink_neighbor_list

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 238 · prototype

```
void faiss::HNSW::shrink_neighbor_list(DistanceComputer & qdis,std::priority_queue<NodeDistFarther> & input,std::vector<NodeDistFarther> & output,int max_size,bool keep_max_size_level0=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808413"></a>

## faiss::HNSW::permute_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 245 · prototype

```
void faiss::HNSW::permute_entries(const idx_t * map)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808414"></a>

## faiss::HNSWStats::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 255 · function

```
void faiss::HNSWStats::reset()
```

AST · строки 255–259

```
256 Записывает в n1 значение n2 = 0
257 Записывает в ndis значение 0
258 Записывает в nhops значение 0
```

<a id="sym-1808415"></a>

## faiss::HNSWStats::combine

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 261 · function

```
void faiss::HNSWStats::combine(const HNSWStats & other)
```

AST · строки 261–266

```
262 Обновляет n1 операцией += с other.n1
263 Обновляет n2 операцией += с other.n2
264 Обновляет ndis операцией += с other.ndis
265 Обновляет nhops операцией += с other.nhops
```

<a id="sym-1808416"></a>

## faiss::search_from_candidates

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 272 · prototype

```
int faiss::search_from_candidates(const HNSW & hnsw,DistanceComputer & qdis,ResultHandler<HNSW::C> & res,HNSW::MinimaxHeap & candidates,VisitedTable & vt,HNSWStats & stats,int level,int nres_in=0,const SearchParameters * params=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808417"></a>

## faiss::search_from_candidates_panorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 287 · prototype

```
int faiss::search_from_candidates_panorama(const HNSW & hnsw,const IndexHNSW * index,DistanceComputer & qdis,ResultHandler<HNSW::C> & res,HNSW::MinimaxHeap & candidates,VisitedTable & vt,HNSWStats & stats,int level,int nres_in=0,const SearchParameters * params=nullptr)
```

Комментарий исходника

```
Equivalent to `search_from_candidates`, but applies pruning with progressive
refinement bounds.
This is used in `IndexHNSWFlatPanorama` to improve the search performance
for higher dimensional vectors.
```

<a id="sym-1808418"></a>

## faiss::greedy_update_nearest

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 299 · prototype

```
HNSWStats faiss::greedy_update_nearest(const HNSW & hnsw,DistanceComputer & qdis,int level,HNSW::storage_idx_t & nearest,float & d_nearest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808419"></a>

## faiss::search_from_candidate_unbounded

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 306 · prototype

```
std::priority_queue<HNSW::Node> faiss::search_from_candidate_unbounded(const HNSW & hnsw,const HNSW::Node & node,DistanceComputer & qdis,int ef,VisitedTable * vt,HNSWStats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808420"></a>

## faiss::search_neighbors_to_add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/HNSW.h, строка 314 · prototype

```
void faiss::search_neighbors_to_add(HNSW & hnsw,DistanceComputer & qdis,std::priority_queue<HNSW::NodeDistCloser> & results,int entry_point,float d_entry_point,int level,VisitedTable & vt,bool reference_version=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808421"></a>

## faiss::IDSelector::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 22 · prototype

```
bool faiss::IDSelector::is_member(idx_t id) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808422"></a>

## faiss::IDSelector::~IDSelector

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 23 · function

```
faiss::IDSelector::~IDSelector()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1808423"></a>

## faiss::IDSelectorRange::IDSelectorRange

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 34 · prototype

```
faiss::IDSelectorRange::IDSelectorRange(idx_t imin,idx_t imax,bool assume_sorted=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808424"></a>

## faiss::IDSelectorRange::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 36 · prototype

```
bool faiss::IDSelectorRange::is_member(idx_t id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808425"></a>

## faiss::IDSelectorRange::find_sorted_ids_bounds

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 40 · prototype

```
void faiss::IDSelectorRange::find_sorted_ids_bounds(size_t list_size,const idx_t * ids,size_t * jmin,size_t * jmax) const
```

Комментарий исходника

```
for sorted ids, find the range of list indices where the valid ids are
stored
```

<a id="sym-1808426"></a>

## faiss::IDSelectorRange::~IDSelectorRange

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 46 · function

```
faiss::IDSelectorRange::~IDSelectorRange()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1808427"></a>

## faiss::IDSelectorArray::IDSelectorArray

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 64 · prototype

```
faiss::IDSelectorArray::IDSelectorArray(size_t n,const idx_t * ids)
```

Комментарий исходника

```
Construct with an array of ids to process

@param n number of ids to store
@param ids elements to store. The pointer should remain valid during
           IDSelectorArray's lifetime
```

<a id="sym-1808428"></a>

## faiss::IDSelectorArray::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 65 · prototype

```
bool faiss::IDSelectorArray::is_member(idx_t id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808429"></a>

## faiss::IDSelectorArray::~IDSelectorArray

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 66 · function

```
faiss::IDSelectorArray::~IDSelectorArray()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1808430"></a>

## faiss::IDSelectorBatch::IDSelectorBatch

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 94 · prototype

```
faiss::IDSelectorBatch::IDSelectorBatch(size_t n,const idx_t * indices)
```

Комментарий исходника

```
Construct with an array of ids to process

@param n number of ids to store
@param ids elements to store. The pointer can be released after
           construction
```

<a id="sym-1808431"></a>

## faiss::IDSelectorBatch::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 95 · prototype

```
bool faiss::IDSelectorBatch::is_member(idx_t id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808432"></a>

## faiss::IDSelectorBatch::~IDSelectorBatch

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 96 · function

```
faiss::IDSelectorBatch::~IDSelectorBatch()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1808433"></a>

## faiss::IDSelectorBitmap::IDSelectorBitmap

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 111 · prototype

```
faiss::IDSelectorBitmap::IDSelectorBitmap(size_t n,const uint8_t * bitmap)
```

Комментарий исходника

```
Construct with a binary mask

@param n size of the bitmap array
@param bitmap id will be selected iff id / 8 < n and bit number
              (i%8) of bitmap[floor(i / 8)] is 1.
```

<a id="sym-1808434"></a>

## faiss::IDSelectorBitmap::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 112 · prototype

```
bool faiss::IDSelectorBitmap::is_member(idx_t id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808435"></a>

## faiss::IDSelectorBitmap::~IDSelectorBitmap

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 113 · function

```
faiss::IDSelectorBitmap::~IDSelectorBitmap()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1808436"></a>

## faiss::IDSelectorNot::IDSelectorNot

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 119 · function

```
faiss::IDSelectorNot::IDSelectorNot(const IDSelector * sel)
```

AST · строки 119–119

```
119 Инициализирует — : sel(sel)
119 Пустое тело функции.
```

<a id="sym-1808437"></a>

## faiss::IDSelectorNot::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 120 · function

```
bool faiss::IDSelectorNot::is_member(idx_t id) const
```

AST · строки 120–122

```
121 Возвращает !sel->is_member(id)
```

<a id="sym-1808438"></a>

## faiss::IDSelectorNot::~IDSelectorNot

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 123 · function

```
faiss::IDSelectorNot::~IDSelectorNot()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1808439"></a>

## faiss::IDSelectorAll::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 128 · function

```
bool faiss::IDSelectorAll::is_member(idx_t id) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–130

```
129 Возвращает true
```

<a id="sym-1808440"></a>

## faiss::IDSelectorAll::~IDSelectorAll

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 131 · function

```
faiss::IDSelectorAll::~IDSelectorAll()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1808441"></a>

## faiss::IDSelectorAnd::IDSelectorAnd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 139 · function

```
faiss::IDSelectorAnd::IDSelectorAnd(const IDSelector * lhs,const IDSelector * rhs)
```

AST · строки 139–140

```
140 Инициализирует — : lhs(lhs), rhs(rhs)
140 Пустое тело функции.
```

<a id="sym-1808442"></a>

## faiss::IDSelectorAnd::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 141 · function

```
bool faiss::IDSelectorAnd::is_member(idx_t id) const
```

AST · строки 141–143

```
142 Возвращает lhs->is_member(id) && rhs->is_member(id)
```

<a id="sym-1808443"></a>

## faiss::IDSelectorAnd::~IDSelectorAnd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 144 · function

```
faiss::IDSelectorAnd::~IDSelectorAnd()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1808444"></a>

## faiss::IDSelectorOr::IDSelectorOr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 152 · function

```
faiss::IDSelectorOr::IDSelectorOr(const IDSelector * lhs,const IDSelector * rhs)
```

AST · строки 152–153

```
153 Инициализирует — : lhs(lhs), rhs(rhs)
153 Пустое тело функции.
```

<a id="sym-1808445"></a>

## faiss::IDSelectorOr::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 154 · function

```
bool faiss::IDSelectorOr::is_member(idx_t id) const
```

AST · строки 154–156

```
155 Возвращает lhs->is_member(id) || rhs->is_member(id)
```

<a id="sym-1808446"></a>

## faiss::IDSelectorOr::~IDSelectorOr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 157 · function

```
faiss::IDSelectorOr::~IDSelectorOr()
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-1808447"></a>

## faiss::IDSelectorXOr::IDSelectorXOr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 165 · function

```
faiss::IDSelectorXOr::IDSelectorXOr(const IDSelector * lhs,const IDSelector * rhs)
```

AST · строки 165–166

```
166 Инициализирует — : lhs(lhs), rhs(rhs)
166 Пустое тело функции.
```

<a id="sym-1808448"></a>

## faiss::IDSelectorXOr::is_member

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 167 · function

```
bool faiss::IDSelectorXOr::is_member(idx_t id) const
```

AST · строки 167–169

```
168 Возвращает lhs->is_member(id) ^ rhs->is_member(id)
```

<a id="sym-1808449"></a>

## faiss::IDSelectorXOr::~IDSelectorXOr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/IDSelector.h, строка 170 · function

```
faiss::IDSelectorXOr::~IDSelectorXOr()
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1808450"></a>

## faiss::LocalSearchQuantizer::LocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 66 · prototype

```
faiss::LocalSearchQuantizer::LocalSearchQuantizer(size_t d,size_t M,size_t nbits,Search_type_t search_type=ST_decompress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808451"></a>

## faiss::LocalSearchQuantizer::LocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 73 · prototype

```
faiss::LocalSearchQuantizer::LocalSearchQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808452"></a>

## faiss::LocalSearchQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 78 · prototype

```
void faiss::LocalSearchQuantizer::train(size_t n,const float * x)
```

Комментарий исходника

```
Train the local search quantizer
```

<a id="sym-1808453"></a>

## faiss::LocalSearchQuantizer::compute_codes_add_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 87 · prototype

```
void faiss::LocalSearchQuantizer::compute_codes_add_centroids(const float * x,uint8_t * codes,size_t n,const float * centroids=nullptr) const
```

Комментарий исходника

```
Encode a set of vectors

@param x      vectors to encode, size n * d
@param codes  output codes, size n * code_size
@param n      number of vectors
@param centroids  centroids to be added to x, size n * d
```

<a id="sym-1808454"></a>

## faiss::LocalSearchQuantizer::update_codebooks

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 99 · prototype

```
void faiss::LocalSearchQuantizer::update_codebooks(const float * x,const int32_t * codes,size_t n)
```

Комментарий исходника

```
Update codebooks given encodings

@param x      training vectors, size n * d
@param codes  encoded training vectors, size n * M
@param n      number of vectors
```

<a id="sym-1808455"></a>

## faiss::LocalSearchQuantizer::icm_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 108 · prototype

```
void faiss::LocalSearchQuantizer::icm_encode(int32_t * codes,const float * x,size_t n,size_t ils_iters,std::mt19937 & gen) const
```

Комментарий исходника

```
Encode vectors given codebooks using iterative conditional mode (icm).

@param codes     output codes, size n * M
@param x         vectors to encode, size n * d
@param n         number of vectors
@param ils_iters number of iterations of iterative local search
```

<a id="sym-1808456"></a>

## faiss::LocalSearchQuantizer::icm_encode_impl

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 115 · prototype

```
void faiss::LocalSearchQuantizer::icm_encode_impl(int32_t * codes,const float * x,const float * unaries,std::mt19937 & gen,size_t n,size_t ils_iters,bool verbose) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808457"></a>

## faiss::LocalSearchQuantizer::icm_encode_step

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 124 · prototype

```
void faiss::LocalSearchQuantizer::icm_encode_step(int32_t * codes,const float * unaries,const float * binaries,size_t n,size_t n_iters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808458"></a>

## faiss::LocalSearchQuantizer::perturb_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 136 · prototype

```
void faiss::LocalSearchQuantizer::perturb_codes(int32_t * codes,size_t n,std::mt19937 & gen) const
```

Комментарий исходника

```
Add some perturbation to codes

@param codes codes to be perturbed, size n * M
@param n     number of vectors
```

<a id="sym-1808459"></a>

## faiss::LocalSearchQuantizer::perturb_codebooks

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 143 · prototype

```
void faiss::LocalSearchQuantizer::perturb_codebooks(float T,const std::vector<float> & stddev,std::mt19937 & gen)
```

Комментарий исходника

```
Add some perturbation to codebooks

@param T         temperature of simulated annealing
@param stddev    standard deviations of each dimension in training data
```

<a id="sym-1808460"></a>

## faiss::LocalSearchQuantizer::compute_binary_terms

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 152 · prototype

```
void faiss::LocalSearchQuantizer::compute_binary_terms(float * binaries) const
```

Комментарий исходника

```
Compute binary terms

@param binaries binary terms, size M * M * K * K
```

<a id="sym-1808461"></a>

## faiss::LocalSearchQuantizer::compute_unary_terms

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 160 · prototype

```
void faiss::LocalSearchQuantizer::compute_unary_terms(const float * x,float * unaries,size_t n) const
```

Комментарий исходника

```
Compute unary terms

@param n       number of vectors
@param x       vectors to encode, size n * d
@param unaries unary terms, size n * M * K
```

<a id="sym-1808462"></a>

## faiss::LocalSearchQuantizer::evaluate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 170 · prototype

```
float faiss::LocalSearchQuantizer::evaluate(const int32_t * codes,const float * x,size_t n,float * objs=nullptr) const
```

Комментарий исходника

```
Helper function to compute reconstruction error

@param codes encoded codes, size n * M
@param x     vectors to encode, size n * d
@param n     number of vectors
@param objs  if it is not null, store reconstruction
error of each vector into it, size n
```

<a id="sym-1808463"></a>

## faiss::lsq::IcmEncoder::IcmEncoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 186 · prototype

```
faiss::lsq::IcmEncoder::IcmEncoder(const LocalSearchQuantizer * lsq)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808464"></a>

## faiss::lsq::IcmEncoder::~IcmEncoder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 188 · function

```
faiss::lsq::IcmEncoder::~IcmEncoder()
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1808465"></a>

## faiss::lsq::IcmEncoder::set_binary_term

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 191 · prototype

```
void faiss::lsq::IcmEncoder::set_binary_term()
```

Комментарий исходника

```
< compute binary terms
```

<a id="sym-1808466"></a>

## faiss::lsq::IcmEncoder::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 201 · prototype

```
void faiss::lsq::IcmEncoder::encode(int32_t * codes,const float * x,std::mt19937 & gen,size_t n,size_t ils_iters) const
```

Комментарий исходника

```
Encode vectors given codebooks

@param codes     output codes, size n * M
@param x         vectors to encode, size n * d
@param gen       random generator
@param n         number of vectors
@param ils_iters number of iterations of iterative local search
```

<a id="sym-1808467"></a>

## faiss::lsq::IcmEncoderFactory::get

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 210 · function

```
IcmEncoder * faiss::lsq::IcmEncoderFactory::get(const LocalSearchQuantizer * lsq)
```

AST · строки 210–212

```
211 Возвращает new IcmEncoder(lsq)
```

<a id="sym-1808468"></a>

## faiss::lsq::IcmEncoderFactory::~IcmEncoderFactory

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 213 · function

```
faiss::lsq::IcmEncoderFactory::~IcmEncoderFactory()
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-1808469"></a>

## faiss::lsq::LSQTimer::LSQTimer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 222 · function

```
faiss::lsq::LSQTimer::LSQTimer()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 222–224

```
223 Вызывает reset()
```

<a id="sym-1808470"></a>

## faiss::lsq::LSQTimer::get

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 226 · prototype

```
double faiss::lsq::LSQTimer::get(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808471"></a>

## faiss::lsq::LSQTimer::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 228 · prototype

```
void faiss::lsq::LSQTimer::add(const std::string & name,double delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808472"></a>

## faiss::lsq::LSQTimer::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 230 · prototype

```
void faiss::lsq::LSQTimer::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 223](symbols-1809.md#sym-1808469)

<a id="sym-1808473"></a>

## faiss::lsq::LSQTimerScope::LSQTimerScope

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 239 · prototype

```
faiss::lsq::LSQTimerScope::LSQTimerScope(LSQTimer * timer,std::string name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808474"></a>

## faiss::lsq::LSQTimerScope::finish

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 241 · prototype

```
void faiss::lsq::LSQTimerScope::finish()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808475"></a>

## faiss::lsq::LSQTimerScope::~LSQTimerScope

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LocalSearchQuantizer.h, строка 243 · prototype

```
faiss::lsq::LSQTimerScope::~LSQTimerScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808476"></a>

## faiss::DummyScaler::lookup

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 26 · function

```
simd32uint8 faiss::DummyScaler::lookup(const simd32uint8 &,const simd32uint8 &) const
```

AST · строки 26–29

```
27 Вызывает FAISS_THROW_MSG("DummyScaler::lookup should not be called.")
28 Возвращает simd32uint8(0)
```

<a id="sym-1808477"></a>

## faiss::DummyScaler::scale_lo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 31 · function

```
simd16uint16 faiss::DummyScaler::scale_lo(const simd32uint8 &) const
```

AST · строки 31–34

```
32 Вызывает FAISS_THROW_MSG("DummyScaler::scale_lo should not be called.")
33 Возвращает simd16uint16(0)
```

<a id="sym-1808478"></a>

## faiss::DummyScaler::scale_hi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 36 · function

```
simd16uint16 faiss::DummyScaler::scale_hi(const simd32uint8 &) const
```

AST · строки 36–39

```
37 Вызывает FAISS_THROW_MSG("DummyScaler::scale_hi should not be called.")
38 Возвращает simd16uint16(0)
```

<a id="sym-1808479"></a>

## faiss::DummyScaler::lookup

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 42 · function

```
simd64uint8 faiss::DummyScaler::lookup(const simd64uint8 &,const simd64uint8 &) const
```

AST · строки 42–45

```
43 Вызывает FAISS_THROW_MSG("DummyScaler::lookup should not be called.")
44 Возвращает simd64uint8(0)
```

<a id="sym-1808480"></a>

## faiss::DummyScaler::scale_lo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 47 · function

```
simd32uint16 faiss::DummyScaler::scale_lo(const simd64uint8 &) const
```

AST · строки 47–50

```
48 Вызывает FAISS_THROW_MSG("DummyScaler::scale_lo should not be called.")
49 Возвращает simd32uint16(0)
```

<a id="sym-1808481"></a>

## faiss::DummyScaler::scale_hi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 52 · function

```
simd32uint16 faiss::DummyScaler::scale_hi(const simd64uint8 &) const
```

AST · строки 52–55

```
53 Вызывает FAISS_THROW_MSG("DummyScaler::scale_hi should not be called.")
54 Возвращает simd32uint16(0)
```

<a id="sym-1808482"></a>

## faiss::DummyScaler::scale_one

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 59 · function

```
dist_t faiss::DummyScaler::scale_one(const dist_t &) const
```

AST · строки 59–62

```
60 Вызывает FAISS_THROW_MSG("DummyScaler::scale_one should not be called.")
61 Возвращает 0
```

<a id="sym-1808483"></a>

## faiss::NormTableScaler::NormTableScaler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 72 · function

```
faiss::NormTableScaler::NormTableScaler(int scale)
```

AST · строки 72–72

```
72 Инициализирует — : scale_int(scale), scale_simd(scale)
72 Пустое тело функции.
```

<a id="sym-1808484"></a>

## faiss::NormTableScaler::lookup

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 74 · function

```
simd32uint8 faiss::NormTableScaler::lookup(const simd32uint8 & lut,const simd32uint8 & c) const
```

Возвращает результат lut.lookup_2_lanes с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает lut.lookup_2_lanes(c)
```

<a id="sym-1808485"></a>

## faiss::NormTableScaler::scale_lo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 79 · function

```
simd16uint16 faiss::NormTableScaler::scale_lo(const simd32uint8 & res) const
```

AST · строки 79–81

```
80 Возвращает simd16uint16(res) * scale_simd
```

<a id="sym-1808486"></a>

## faiss::NormTableScaler::scale_hi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 83 · function

```
simd16uint16 faiss::NormTableScaler::scale_hi(const simd32uint8 & res) const
```

AST · строки 83–85

```
84 Возвращает (simd16uint16(res) >> 8) * scale_simd
```

<a id="sym-1808487"></a>

## faiss::NormTableScaler::lookup

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 88 · function

```
simd64uint8 faiss::NormTableScaler::lookup(const simd64uint8 & lut,const simd64uint8 & c) const
```

Возвращает результат lut.lookup_4_lanes с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает lut.lookup_4_lanes(c)
```

<a id="sym-1808488"></a>

## faiss::NormTableScaler::scale_lo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 93 · function

```
simd32uint16 faiss::NormTableScaler::scale_lo(const simd64uint8 & res) const
```

AST · строки 93–96

```
94 Объявляет — auto scale_simd_wide = simd32uint16(scale_simd, scale_simd);
95 Возвращает simd32uint16(res) * scale_simd_wide
```

<a id="sym-1808489"></a>

## faiss::NormTableScaler::scale_hi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 98 · function

```
simd32uint16 faiss::NormTableScaler::scale_hi(const simd64uint8 & res) const
```

AST · строки 98–101

```
99 Объявляет — auto scale_simd_wide = simd32uint16(scale_simd, scale_simd);
100 Возвращает (simd32uint16(res) >> 8) * scale_simd_wide
```

<a id="sym-1808490"></a>

## faiss::NormTableScaler::scale_one

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/LookupTableScaler.h, строка 106 · function

```
dist_t faiss::NormTableScaler::scale_one(const dist_t & x) const
```

AST · строки 106–108

```
107 Возвращает x * scale_int
```

<a id="sym-1808491"></a>

## faiss::nndescent::Neighbor::Neighbor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 56 · prototype

```
faiss::nndescent::Neighbor::Neighbor()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1808492"></a>

## faiss::nndescent::Neighbor::Neighbor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 57 · function

```
faiss::nndescent::Neighbor::Neighbor(int id,float distance,bool f)
```

AST · строки 57–58

```
58 Инициализирует — : id(id), distance(distance), flag(f)
58 Пустое тело функции.
```

<a id="sym-1808493"></a>

## faiss::nndescent::Neighbor::operator <

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 60 · function

```
bool faiss::nndescent::Neighbor::operator <(const Neighbor & other) const
```

Результат определяет оператор < для левого операнда distance и правого операнда other.distance.

AST · строки 60–62

```
61 Возвращает distance < other.distance
```

<a id="sym-1808494"></a>

## faiss::nndescent::Nhood::Nhood

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 75 · prototype

```
faiss::nndescent::Nhood::Nhood()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1808495"></a>

## faiss::nndescent::Nhood::Nhood

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 77 · prototype

```
faiss::nndescent::Nhood::Nhood(int l,int s,std::mt19937 & rng,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808496"></a>

## faiss::nndescent::Nhood::operator =

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 79 · prototype

```
Nhood & faiss::nndescent::Nhood::operator =(const Nhood & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808497"></a>

## faiss::nndescent::Nhood::Nhood

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 81 · prototype

```
faiss::nndescent::Nhood::Nhood(const Nhood & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808498"></a>

## faiss::nndescent::Nhood::insert

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 83 · prototype

```
void faiss::nndescent::Nhood::insert(int id,float dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808499"></a>

## faiss::nndescent::Nhood::join

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 86 · prototype

```
void faiss::nndescent::Nhood::join(C callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808500"></a>

## faiss::NNDescent::NNDescent

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 96 · prototype

```
faiss::NNDescent::NNDescent(const int d,const int K)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808501"></a>

## faiss::NNDescent::~NNDescent

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 98 · prototype

```
faiss::NNDescent::~NNDescent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808502"></a>

## faiss::NNDescent::build

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 100 · prototype

```
void faiss::NNDescent::build(DistanceComputer & qdis,const int n,bool verbose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808503"></a>

## faiss::NNDescent::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 102 · prototype

```
void faiss::NNDescent::search(DistanceComputer & qdis,const int topk,idx_t * indices,float * dists,VisitedTable & vt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808504"></a>

## faiss::NNDescent::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 109 · prototype

```
void faiss::NNDescent::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808505"></a>

## faiss::NNDescent::init_graph

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 112 · prototype

```
void faiss::NNDescent::init_graph(DistanceComputer & qdis)
```

Комментарий исходника

```
Initialize the KNN graph randomly
```

<a id="sym-1808506"></a>

## faiss::NNDescent::nndescent

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 115 · prototype

```
void faiss::NNDescent::nndescent(DistanceComputer & qdis,bool verbose)
```

Комментарий исходника

```
Perform NNDescent algorithm
```

<a id="sym-1808507"></a>

## faiss::NNDescent::join

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 118 · prototype

```
void faiss::NNDescent::join(DistanceComputer & qdis)
```

Комментарий исходника

```
Perform local join on each node
```

<a id="sym-1808508"></a>

## faiss::NNDescent::update

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 121 · prototype

```
void faiss::NNDescent::update()
```

Комментарий исходника

```
Sample new neighbors for each node to perform local join later
```

<a id="sym-1808509"></a>

## faiss::NNDescent::generate_eval_set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 124 · prototype

```
void faiss::NNDescent::generate_eval_set(DistanceComputer & qdis,std::vector<int> & c,std::vector<std::vector<int>> & v,int N)
```

Комментарий исходника

```
Sample a small number of points to evaluate the quality of KNNG built
```

<a id="sym-1808510"></a>

## faiss::NNDescent::eval_recall

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NNDescent.h, строка 131 · prototype

```
float faiss::NNDescent::eval_recall(std::vector<int> & ctrl_points,std::vector<std::vector<int>> & acc_eval_set)
```

Комментарий исходника

```
Evaluate the quality of KNNG built
```

<a id="sym-1808511"></a>

## faiss::nsg::Graph::Graph

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 62 · function

```
faiss::nsg::Graph::Graph(node_t * data,int N,int K)
```

AST · строки 62–63

```
63 Инициализирует — : data(data), K(K), N(N), own_fields(false)
63 Пустое тело функции.
```

<a id="sym-1808512"></a>

## faiss::nsg::Graph::Graph

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 67 · function

```
faiss::nsg::Graph::Graph(int N,int K)
```

AST · строки 67–69

```
67 Инициализирует — : K(K), N(N), own_fields(true)
68 Записывает в data значение new node_t[N * K]
```

<a id="sym-1808513"></a>

## faiss::nsg::Graph::Graph

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 72 · function

```
faiss::nsg::Graph::Graph(const Graph & g)
```

AST · строки 72–74

```
72 Инициализирует — : Graph(g.N, g.K)
73 Вызывает memcpy(data, g.data, N * K * sizeof(node_t))
```

<a id="sym-1808514"></a>

## faiss::nsg::Graph::~Graph

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 77 · function

```
faiss::nsg::Graph::~Graph()
```

AST · строки 77–81

```
78 Если (own_fields)
79   Операция — delete[] data
```

<a id="sym-1808515"></a>

## faiss::nsg::Graph::at

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 84 · function

```
node_t faiss::nsg::Graph::at(int i,int j) const
```

AST · строки 84–86

```
85 Возвращает data[i * K + j]
```

<a id="sym-1808516"></a>

## faiss::nsg::Graph::at

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 89 · function

```
node_t & faiss::nsg::Graph::at(int i,int j)
```

Границы Ctags · строки 89–91

```
90 Возвращает data[i * K + j]
```

<a id="sym-1808517"></a>

## faiss::nsg::Graph::get_neighbors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 94 · function

```
size_t faiss::nsg::Graph::get_neighbors(int i,node_t * neighbors) const
```

AST · строки 94–102

```
95 Цикл — for (int j = 0; j < K; j++)
96   Если (data[i * K + j] < 0)
97     Возвращает j
99   Записывает в neighbors[j] значение data[i * K + j]
101 Возвращает K
```

<a id="sym-1808518"></a>

## faiss::nsg::storage_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 105 · prototype

```
DistanceComputer * faiss::nsg::storage_distance_computer(const Index * storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808519"></a>

## faiss::NSG::NSG

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 133 · prototype

```
faiss::NSG::NSG(int R=32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808520"></a>

## faiss::NSG::build

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 136 · prototype

```
void faiss::NSG::build(Index * storage,idx_t n,const nsg::Graph<idx_t> & knn_graph,bool verbose)
```

Комментарий исходника

```
build NSG from a KNN graph
```

<a id="sym-1808521"></a>

## faiss::NSG::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 143 · prototype

```
void faiss::NSG::reset()
```

Комментарий исходника

```
reset the graph
```

<a id="sym-1808522"></a>

## faiss::NSG::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 146 · prototype

```
void faiss::NSG::search(DistanceComputer & dis,int k,idx_t * I,float * D,VisitedTable & vt) const
```

Комментарий исходника

```
search interface
```

<a id="sym-1808523"></a>

## faiss::NSG::init_graph

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 154 · prototype

```
void faiss::NSG::init_graph(Index * storage,const nsg::Graph<idx_t> & knn_graph)
```

Комментарий исходника

```
Compute the center point
```

<a id="sym-1808524"></a>

## faiss::NSG::search_on_graph

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 160 · prototype

```
void faiss::NSG::search_on_graph(const nsg::Graph<index_t> & graph,DistanceComputer & dis,VisitedTable & vt,int ep,int pool_size,std::vector<Neighbor> & retset,std::vector<Node> & fullset) const
```

Комментарий исходника

```
Search on a built graph.
If collect_fullset is true, the visited nodes will be
collected in `fullset`.
```

<a id="sym-1808525"></a>

## faiss::NSG::add_reverse_links

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 170 · prototype

```
void faiss::NSG::add_reverse_links(int q,std::vector<std::mutex> & locks,DistanceComputer & dis,nsg::Graph<Node> & graph)
```

Комментарий исходника

```
Add reverse links
```

<a id="sym-1808526"></a>

## faiss::NSG::sync_prune

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 176 · prototype

```
void faiss::NSG::sync_prune(int q,std::vector<Node> & pool,DistanceComputer & dis,VisitedTable & vt,const nsg::Graph<idx_t> & knn_graph,nsg::Graph<Node> & graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808527"></a>

## faiss::NSG::link

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 184 · prototype

```
void faiss::NSG::link(Index * storage,const nsg::Graph<idx_t> & knn_graph,nsg::Graph<Node> & graph,bool verbose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808528"></a>

## faiss::NSG::tree_grow

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 191 · prototype

```
int faiss::NSG::tree_grow(Index * storage,std::vector<int> & degrees)
```

Комментарий исходника

```
make NSG be fully connected
```

<a id="sym-1808529"></a>

## faiss::NSG::dfs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 195 · prototype

```
int faiss::NSG::dfs(VisitedTable & vt,int root,int cnt) const
```

Комментарий исходника

```
count the size of the connected component
using depth first search start by root
```

<a id="sym-1808530"></a>

## faiss::NSG::attach_unlinked

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 198 · prototype

```
int faiss::NSG::attach_unlinked(Index * storage,VisitedTable & vt,VisitedTable & vt2,std::vector<int> & degrees)
```

Комментарий исходника

```
attach one unlinked node
```

<a id="sym-1808531"></a>

## faiss::NSG::check_graph

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/NSG.h, строка 205 · prototype

```
void faiss::NSG::check_graph() const
```

Комментарий исходника

```
check the integrity of the NSG built
```

<a id="sym-1808532"></a>

## faiss::Panorama::Panorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Panorama.h, строка 51 · prototype

```
faiss::Panorama::Panorama(size_t code_size,size_t n_levels,size_t batch_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808533"></a>

## faiss::Panorama::set_derived_values

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Panorama.h, строка 53 · prototype

```
void faiss::Panorama::set_derived_values()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808534"></a>

## faiss::Panorama::copy_codes_to_level_layout

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Panorama.h, строка 57 · prototype

```
void faiss::Panorama::copy_codes_to_level_layout(uint8_t * codes,size_t offset,size_t n_entry,const uint8_t * code)
```

Комментарий исходника

```
Helper method to copy codes into level-oriented batch layout at a given
offset in the list.
```

<a id="sym-1808535"></a>

## faiss::Panorama::compute_cumulative_sums

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Panorama.h, строка 66 · prototype

```
void faiss::Panorama::compute_cumulative_sums(float * cumsum_base,size_t offset,size_t n_entry,const float * vectors)
```

Комментарий исходника

```
Helper method to compute the cumulative sums of the codes.
The cumsums also follow the level-oriented batch layout to minimize the
number of random memory accesses.
```

<a id="sym-1808536"></a>

## faiss::Panorama::compute_query_cum_sums

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Panorama.h, строка 73 · prototype

```
void faiss::Panorama::compute_query_cum_sums(const float * query,float * query_cum_sums) const
```

Комментарий исходника

```
Compute the cumulative sums of the query vector.
```

<a id="sym-1808537"></a>

## faiss::Panorama::copy_entry

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Panorama.h, строка 77 · prototype

```
void faiss::Panorama::copy_entry(uint8_t * dest_codes,uint8_t * src_codes,float * dest_cum_sums,float * src_cum_sums,size_t dest_idx,size_t src_idx) const
```

Комментарий исходника

```
Copy single entry (code and cum_sum) from one location to another.
```

<a id="sym-1808538"></a>

## faiss::Panorama::progressive_filter_batch

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Panorama.h, строка 101 · prototype

```
size_t faiss::Panorama::progressive_filter_batch(const uint8_t * codes_base,const float * cum_sums,const float * query,const float * query_cum_sums,size_t batch_no,size_t list_size,const IDSelector * sel,const idx_t * ids,bool use_sel,std::vector<uint32_t> & active_indices,std::vector<float> & exact_distances,float threshold,PanoramaStats & local_stats) const
```

[Разбор связанной реализации](symbols-1809.md#sym-1808540)

Комментарий исходника

```
Panorama's core progressive filtering algorithm:
Process vectors in batches for cache efficiency. For each batch:
1. Apply ID selection filter and initialize distances
(||y||^2 + ||x||^2).
2. Maintain an "active set" of candidate indices that haven't been
pruned yet.
3. For each level, refine distances incrementally and compact the active
set:
- Compute dot product for current level: exact_dist -= 2*<x,y>.
- Use Cauchy-Schwarz bound on remaining levels to get lower bound
- Prune candidates whose lower bound exceeds k-th best distance.
- Compact active_indices to remove pruned candidates (branchless)
4. After all levels, survivors are exact distances; update heap.
This achieves early termination while maintaining SIMD-friendly
sequential access patterns in the level-oriented storage layout.
```

<a id="sym-1808539"></a>

## faiss::Panorama::reconstruct

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Panorama.h, строка 116 · prototype

```
void faiss::Panorama::reconstruct(idx_t key,float * recons,const uint8_t * codes_base) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808540"></a>

## faiss::Panorama::progressive_filter_batch

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Panorama.h, строка 120 · function

```
size_t faiss::Panorama::progressive_filter_batch(const uint8_t * codes_base,const float * cum_sums,const float * query,const float * query_cum_sums,size_t batch_no,size_t list_size,const IDSelector * sel,const idx_t * ids,bool use_sel,std::vector<uint32_t> & active_indices,std::vector<float> & exact_distances,float threshold,PanoramaStats & local_stats) const
```

AST · строки 120–201

```
134 Объявляет — size_t batch_start = batch_no * batch_size;
135 Объявляет — size_t curr_batch_size = std::min(list_size - batch_start, batch_size);
137 Объявляет — size_t cumsum_batch_offset = batch_no * batch_size * (n_levels + 1);
138 Объявляет — const float* batch_cum_sums = cum_sums + cumsum_batch_offset;
139 Объявляет — const float* level_cum_sums = batch_cum_sums + batch_size;
140 Объявляет — float q_norm = query_cum_sums[0] * query_cum_sums[0];
142 Объявляет — size_t batch_offset = batch_no * batch_size * code_size;
143 Объявляет — const uint8_t* storage_base = codes_base + batch_offset;
146 Объявляет — size_t num_active = 0;
147 Цикл — for (size_t i = 0; i < curr_batch_size; i++)
148   Объявляет — size_t global_idx = batch_start + i;
149   Объявляет — idx_t id = (ids == nullptr) ? global_idx : ids[global_idx];
150   Объявляет — bool include = !use_sel || sel->is_member(id);
152   Записывает в active_indices[num_active] значение i
153   Объявляет — float cum_sum = batch_cum_sums[i];
154   Записывает в exact_distances[i] значение cum_sum * cum_sum + q_norm
156   Обновляет num_active операцией += с include
159 Если (num_active == 0)
160   Возвращает 0
163 Объявляет — size_t total_active = num_active;
164 Цикл — for (size_t level = 0; level < n_levels; level++)
165   Обновляет local_stats.total_dims_scanned операцией += с num_active
166   Обновляет local_stats.total_dims операцией += с total_active
168   Объявляет — float query_cum_norm = query_cum_sums[level + 1];
170   Объявляет — size_t level_offset = level * level_width * batch_size;
171   Объявляет — const float* level_storage = (const float*)(storage_base + level_offset);
174   Объявляет — size_t next_active = 0;
175   Цикл — for (size_t i = 0; i < num_active; i++)
176     Объявляет — uint32_t idx = active_indices[i];
177     Объявляет — size_t actual_level_width = std::min( level_width_floats, d - level * level_width_floats);
180     Объявляет — const float* yj = level_storage + idx * actual_level_width;
181     Объявляет — const float* query_level = query + level * level_width_floats;
183     Объявляет — float dot_product = fvec_inner_product(query_level, yj, actual_level_width);
186     Обновляет exact_distances[idx] операцией -= с 2.0f * dot_product
188     Объявляет — float cum_sum = level_cum_sums[idx];
189     Объявляет — float cauchy_schwarz_bound = 2.0f * cum_sum * query_cum_norm;
190     Объявляет — float lower_bound = exact_distances[idx] - cauchy_schwarz_bound;
192     Записывает в active_indices[next_active] значение idx
193     Обновляет next_active операцией += с C::cmp(threshold, lower_bound) ? 1 : 0
196   Записывает в num_active значение next_active
197   Обновляет level_cum_sums операцией += с batch_size
200 Возвращает num_active
```

<a id="sym-1808541"></a>

## faiss::PanoramaStats::PanoramaStats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PanoramaStats.h, строка 26 · function

```
faiss::PanoramaStats::PanoramaStats()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–28

```
27 Вызывает reset()
```

<a id="sym-1808542"></a>

## faiss::PanoramaStats::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PanoramaStats.h, строка 29 · prototype

```
void faiss::PanoramaStats::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 27](symbols-1809.md#sym-1808541)

<a id="sym-1808543"></a>

## faiss::PanoramaStats::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PanoramaStats.h, строка 30 · prototype

```
void faiss::PanoramaStats::add(const PanoramaStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808544"></a>

## faiss::SimulatedAnnealingParameters::SimulatedAnnealingParameters

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 32 · function

```
faiss::SimulatedAnnealingParameters::SimulatedAnnealingParameters()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1808545"></a>

## faiss::PermutationObjective::compute_cost

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 39 · prototype

```
double faiss::PermutationObjective::compute_cost(const int * perm) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808546"></a>

## faiss::PermutationObjective::cost_update

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 43 · prototype

```
double faiss::PermutationObjective::cost_update(const int * perm,int iw,int jw) const
```

Комментарий исходника

```
what would the cost update be if iw and jw were swapped?
default implementation just computes both and computes the difference
```

<a id="sym-1808547"></a>

## faiss::PermutationObjective::~PermutationObjective

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 45 · function

```
faiss::PermutationObjective::~PermutationObjective()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1808548"></a>

## faiss::ReproduceDistancesObjective::sqr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 51 · function

```
double faiss::ReproduceDistancesObjective::sqr(double x)
```

AST · строки 51–53

```
52 Возвращает x * x
```

<a id="sym-1808549"></a>

## faiss::ReproduceDistancesObjective::dis_weight

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 57 · prototype

```
double faiss::ReproduceDistancesObjective::dis_weight(double x) const
```

Комментарий исходника

```
weighting of distances: it is more important to reproduce small
distances well
```

<a id="sym-1808550"></a>

## faiss::ReproduceDistancesObjective::get_source_dis

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 63 · prototype

```
double faiss::ReproduceDistancesObjective::get_source_dis(int i,int j) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808551"></a>

## faiss::ReproduceDistancesObjective::compute_cost

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 66 · prototype

```
double faiss::ReproduceDistancesObjective::compute_cost(const int * perm) const
```

Комментарий исходника

```
cost = quadratic difference between actual distance and Hamming distance
```

<a id="sym-1808552"></a>

## faiss::ReproduceDistancesObjective::cost_update

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 70 · prototype

```
double faiss::ReproduceDistancesObjective::cost_update(const int * perm,int iw,int jw) const
```

Комментарий исходника

```
what would the cost update be if iw and jw were swapped?
computed in O(n) instead of O(n^2) for the full re-computation
```

<a id="sym-1808553"></a>

## faiss::ReproduceDistancesObjective::ReproduceDistancesObjective

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 72 · prototype

```
faiss::ReproduceDistancesObjective::ReproduceDistancesObjective(int n,const double * source_dis_in,const double * target_dis_in,double dis_weight_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808554"></a>

## faiss::ReproduceDistancesObjective::compute_mean_stdev

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 78 · prototype

```
void faiss::ReproduceDistancesObjective::compute_mean_stdev(const double * tab,size_t n2,double * mean_out,double * stddev_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808555"></a>

## faiss::ReproduceDistancesObjective::set_affine_target_dis

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 84 · prototype

```
void faiss::ReproduceDistancesObjective::set_affine_target_dis(const double * source_dis_in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808556"></a>

## faiss::ReproduceDistancesObjective::~ReproduceDistancesObjective

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 86 · function

```
faiss::ReproduceDistancesObjective::~ReproduceDistancesObjective()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1808557"></a>

## faiss::SimulatedAnnealingOptimizer::SimulatedAnnealingOptimizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 97 · prototype

```
faiss::SimulatedAnnealingOptimizer::SimulatedAnnealingOptimizer(PermutationObjective * obj,const SimulatedAnnealingParameters & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808558"></a>

## faiss::SimulatedAnnealingOptimizer::optimize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 107 · prototype

```
double faiss::SimulatedAnnealingOptimizer::optimize(int * perm)
```

Комментарий исходника

```
main entry point. Perform the optimization loop, starting from
and modifying permutation in-place
```

<a id="sym-1808559"></a>

## faiss::SimulatedAnnealingOptimizer::run_optimization

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 110 · prototype

```
double faiss::SimulatedAnnealingOptimizer::run_optimization(int * best_perm)
```

Комментарий исходника

```
run the optimization and return the best result in best_perm
```

<a id="sym-1808560"></a>

## faiss::SimulatedAnnealingOptimizer::~SimulatedAnnealingOptimizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 112 · prototype

```
faiss::SimulatedAnnealingOptimizer::~SimulatedAnnealingOptimizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808561"></a>

## faiss::PolysemousTraining::PolysemousTraining

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 138 · prototype

```
faiss::PolysemousTraining::PolysemousTraining()
```

Комментарий исходника

```
sets default values
```

<a id="sym-1808562"></a>

## faiss::PolysemousTraining::optimize_pq_for_hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 142 · prototype

```
void faiss::PolysemousTraining::optimize_pq_for_hamming(ProductQuantizer & pq,size_t n,const float * x) const
```

Комментарий исходника

```
reorder the centroids so that the Hamming distance becomes a
good approximation of the SDC distance (called by train)
```

<a id="sym-1808563"></a>

## faiss::PolysemousTraining::optimize_ranking

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 146 · prototype

```
void faiss::PolysemousTraining::optimize_ranking(ProductQuantizer & pq,size_t n,const float * x) const
```

Комментарий исходника

```
called by optimize_pq_for_hamming
```

<a id="sym-1808564"></a>

## faiss::PolysemousTraining::optimize_reproduce_distances

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 148 · prototype

```
void faiss::PolysemousTraining::optimize_reproduce_distances(ProductQuantizer & pq) const
```

Комментарий исходника

```
called by optimize_pq_for_hamming
```

<a id="sym-1808565"></a>

## faiss::PolysemousTraining::memory_usage_per_thread

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/PolysemousTraining.h, строка 151 · prototype

```
size_t faiss::PolysemousTraining::memory_usage_per_thread(const ProductQuantizer & pq) const
```

Комментарий исходника

```
make sure we don't blow up the memory
```

<a id="sym-1808566"></a>

## faiss::ProductAdditiveQuantizer::ProductAdditiveQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 42 · prototype

```
faiss::ProductAdditiveQuantizer::ProductAdditiveQuantizer(size_t d,const std::vector<AdditiveQuantizer * > & aqs,Search_type_t search_type=ST_decompress)
```

Комментарий исходника

```
Construct a product additive quantizer.

The additive quantizers passed in will be cloned into the
ProductAdditiveQuantizer object.

@param d      dimensionality of the input vectors
@param aqs    sub-additive quantizers
@param search_type  AQ search type
```

<a id="sym-1808567"></a>

## faiss::ProductAdditiveQuantizer::ProductAdditiveQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 47 · prototype

```
faiss::ProductAdditiveQuantizer::ProductAdditiveQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808568"></a>

## faiss::ProductAdditiveQuantizer::init

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 51 · prototype

```
void faiss::ProductAdditiveQuantizer::init(size_t d,const std::vector<AdditiveQuantizer * > & aqs,Search_type_t search_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808569"></a>

## faiss::ProductAdditiveQuantizer::subquantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 56 · prototype

```
AdditiveQuantizer * faiss::ProductAdditiveQuantizer::subquantizer(size_t m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808570"></a>

## faiss::ProductAdditiveQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 59 · prototype

```
void faiss::ProductAdditiveQuantizer::train(size_t n,const float * x)
```

Комментарий исходника

```
< Train the product additive quantizer
```

<a id="sym-1808571"></a>

## faiss::ProductAdditiveQuantizer::compute_codes_add_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 67 · prototype

```
void faiss::ProductAdditiveQuantizer::compute_codes_add_centroids(const float * x,uint8_t * codes,size_t n,const float * centroids=nullptr) const
```

Комментарий исходника

```
Encode a set of vectors

@param x      vectors to encode, size n * d
@param codes  output codes, size n * code_size
@param centroids  centroids to be added to x, size n * d
```

<a id="sym-1808572"></a>

## faiss::ProductAdditiveQuantizer::compute_unpacked_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 73 · prototype

```
void faiss::ProductAdditiveQuantizer::compute_unpacked_codes(const float * x,int32_t * codes,size_t n,const float * centroids=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808573"></a>

## faiss::ProductAdditiveQuantizer::decode_unpacked

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 84 · prototype

```
void faiss::ProductAdditiveQuantizer::decode_unpacked(const int32_t * codes,float * x,size_t n,int64_t ld_codes=-1) const
```

Комментарий исходника

```
Decode a set of vectors in non-packed format

@param codes  codes to decode, size n * ld_codes
@param x      output vectors, size n * d
```

<a id="sym-1808574"></a>

## faiss::ProductAdditiveQuantizer::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 95 · prototype

```
void faiss::ProductAdditiveQuantizer::decode(const uint8_t * codes,float * x,size_t n) const
```

Комментарий исходника

```
Decode a set of vectors

@param codes  codes to decode, size n * code_size
@param x      output vectors, size n * d
```

<a id="sym-1808575"></a>

## faiss::ProductAdditiveQuantizer::compute_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 104 · prototype

```
void faiss::ProductAdditiveQuantizer::compute_LUT(size_t n,const float * xq,float * LUT,float alpha=1.0f,long ld_lut=-1) const
```

Комментарий исходника

```
Compute inner-product look-up tables. Used in the search functions.

@param xq     query vector, size (n, d)
@param LUT    look-up table, size (n, total_codebook_size)
@param alpha  compute alpha * inner-product
@param ld_lut  leading dimension of LUT
```

<a id="sym-1808576"></a>

## faiss::ProductLocalSearchQuantizer::ProductLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 123 · prototype

```
faiss::ProductLocalSearchQuantizer::ProductLocalSearchQuantizer(size_t d,size_t nsplits,size_t Msub,size_t nbits,Search_type_t search_type=ST_decompress)
```

Комментарий исходника

```
Construct a product LSQ object.

@param d   dimensionality of the input vectors
@param nsplits  number of sub-vectors we split a vector into
@param Msub     number of codebooks of each LSQ
@param nbits    bits for each step
@param search_type  AQ search type
```

<a id="sym-1808577"></a>

## faiss::ProductLocalSearchQuantizer::ProductLocalSearchQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 130 · prototype

```
faiss::ProductLocalSearchQuantizer::ProductLocalSearchQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808578"></a>

## faiss::ProductResidualQuantizer::ProductResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 144 · prototype

```
faiss::ProductResidualQuantizer::ProductResidualQuantizer(size_t d,size_t nsplits,size_t Msub,size_t nbits,Search_type_t search_type=ST_decompress)
```

Комментарий исходника

```
Construct a product RQ object.

@param d   dimensionality of the input vectors
@param nsplits  number of sub-vectors we split a vector into
@param Msub     number of codebooks of each RQ
@param nbits    bits for each step
@param search_type  AQ search type
```

<a id="sym-1808579"></a>

## faiss::ProductResidualQuantizer::ProductResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductAdditiveQuantizer.h, строка 151 · prototype

```
faiss::ProductResidualQuantizer::ProductResidualQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808580"></a>

## faiss::PQEncoderGeneric::PQEncoderGeneric

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 12 · function

```
faiss::PQEncoderGeneric::PQEncoderGeneric(uint8_t * code,int nbits,uint8_t offset)
```

AST · строки 12–21

```
16 Инициализирует — : code(code), offset(offset), nbits(nbits), reg(0)
17 Вызывает assert(nbits <= 64)
18 Если (offset > 0)
19   Записывает в reg значение (*code & ((1 << offset) - 1))
```

<a id="sym-1808581"></a>

## faiss::PQEncoderGeneric::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 23 · function

```
void faiss::PQEncoderGeneric::encode(uint64_t x)
```

AST · строки 23–40

```
24 Обновляет reg операцией |= с (uint8_t)(x << offset)
25 Обновляет x операцией >>= с (8 - offset)
26 Если (offset + nbits >= 8)
27   Записывает в *code++ значение reg
29   Цикл — for (int i = 0; i < (nbits - (8 - offset)) / 8; ++i)
30     Записывает в *code++ значение (uint8_t)x
31     Обновляет x операцией >>= с 8
34   Обновляет offset операцией += с nbits
35   Обновляет offset операцией &= с 7
36   Записывает в reg значение (uint8_t)x
37 Иначе
38   Обновляет offset операцией += с nbits
```

<a id="sym-1808582"></a>

## faiss::PQEncoderGeneric::~PQEncoderGeneric

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 42 · function

```
faiss::PQEncoderGeneric::~PQEncoderGeneric()
```

AST · строки 42–46

```
43 Если (offset > 0)
44   Записывает в *code значение reg
```

<a id="sym-1808583"></a>

## faiss::PQEncoder8::PQEncoder8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 48 · function

```
faiss::PQEncoder8::PQEncoder8(uint8_t * code,int nbits)
```

AST · строки 48–50

```
48 Инициализирует — : code(code)
49 Вызывает assert(8 == nbits)
```

<a id="sym-1808584"></a>

## faiss::PQEncoder8::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 52 · function

```
void faiss::PQEncoder8::encode(uint64_t x)
```

AST · строки 52–54

```
53 Записывает в *code++ значение (uint8_t)x
```

<a id="sym-1808585"></a>

## faiss::PQEncoder16::PQEncoder16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 56 · function

```
faiss::PQEncoder16::PQEncoder16(uint8_t * code,int nbits)
```

AST · строки 56–59

```
57 Инициализирует — : code((uint16_t*)code)
58 Вызывает assert(16 == nbits)
```

<a id="sym-1808586"></a>

## faiss::PQEncoder16::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 61 · function

```
void faiss::PQEncoder16::encode(uint64_t x)
```

AST · строки 61–63

```
62 Записывает в *code++ значение (uint16_t)x
```

<a id="sym-1808587"></a>

## faiss::PQDecoderGeneric::PQDecoderGeneric

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 65 · function

```
faiss::PQDecoderGeneric::PQDecoderGeneric(const uint8_t * code,int nbits)
```

AST · строки 65–72

```
66 Инициализирует — : code(code), offset(0), nbits(nbits), mask((1ull << nbits) - 1), reg(0)
71 Вызывает assert(nbits <= 64)
```

<a id="sym-1808588"></a>

## faiss::PQDecoderGeneric::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 74 · function

```
uint64_t faiss::PQDecoderGeneric::decode()
```

AST · строки 74–99

```
75 Если (offset == 0)
76   Записывает в reg значение *code
78 Объявляет — uint64_t c = (reg >> offset);
80 Если (offset + nbits >= 8)
81   Объявляет — uint64_t e = 8 - offset;
82   Операция — ++code
83   Цикл — for (int i = 0; i < (nbits - (8 - offset)) / 8; ++i)
84     Обновляет c операцией |= с ((uint64_t)(*code++) << e)
85     Обновляет e операцией += с 8
88   Обновляет offset операцией += с nbits
89   Обновляет offset операцией &= с 7
90   Если (offset > 0)
91     Записывает в reg значение *code
92     Обновляет c операцией |= с ((uint64_t)reg << e)
94 Иначе
95   Обновляет offset операцией += с nbits
98 Возвращает c & mask
```

<a id="sym-1808589"></a>

## faiss::PQDecoder8::PQDecoder8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 101 · function

```
faiss::PQDecoder8::PQDecoder8(const uint8_t * code,int nbits_in)
```

AST · строки 101–103

```
101 Инициализирует — : code(code)
102 Вызывает assert(8 == nbits_in)
```

<a id="sym-1808590"></a>

## faiss::PQDecoder8::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 105 · function

```
uint64_t faiss::PQDecoder8::decode()
```

AST · строки 105–107

```
106 Возвращает (uint64_t)(*code++)
```

<a id="sym-1808591"></a>

## faiss::PQDecoder16::PQDecoder16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 109 · function

```
faiss::PQDecoder16::PQDecoder16(const uint8_t * code,int nbits_in)
```

AST · строки 109–112

```
110 Инициализирует — : code((uint16_t*)code)
111 Вызывает assert(16 == nbits_in)
```

<a id="sym-1808592"></a>

## faiss::PQDecoder16::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer-inl.h, строка 114 · function

```
uint64_t faiss::PQDecoder16::decode()
```

AST · строки 114–116

```
115 Возвращает (uint64_t)(*code++)
```

<a id="sym-1808593"></a>

## faiss::ProductQuantizer::get_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 67 · function

```
float * faiss::ProductQuantizer::get_centroids(size_t m,size_t i)
```

AST · строки 67–69

```
68 Возвращает &centroids[(m * ksub + i) * dsub]
```

<a id="sym-1808594"></a>

## faiss::ProductQuantizer::get_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 70 · function

```
const float * faiss::ProductQuantizer::get_centroids(size_t m,size_t i) const
```

AST · строки 70–72

```
71 Возвращает &centroids[(m * ksub + i) * dsub]
```

<a id="sym-1808595"></a>

## faiss::ProductQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 76 · prototype

```
void faiss::ProductQuantizer::train(size_t n,const float * x)
```

Комментарий исходника

```
Train the product quantizer on a set of points. A clustering
can be set on input to define non-default clustering parameters
```

<a id="sym-1808596"></a>

## faiss::ProductQuantizer::ProductQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 78 · prototype

```
faiss::ProductQuantizer::ProductQuantizer(size_t d,size_t M,size_t nbits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808597"></a>

## faiss::ProductQuantizer::ProductQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 83 · prototype

```
faiss::ProductQuantizer::ProductQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808598"></a>

## faiss::ProductQuantizer::set_derived_values

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 86 · prototype

```
void faiss::ProductQuantizer::set_derived_values()
```

Комментарий исходника

```
compute derived values when d, M and nbits have been set
```

<a id="sym-1808599"></a>

## faiss::ProductQuantizer::set_params

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 89 · prototype

```
void faiss::ProductQuantizer::set_params(const float * centroids,int m)
```

Комментарий исходника

```
Define the centroids for subquantizer m
```

<a id="sym-1808600"></a>

## faiss::ProductQuantizer::compute_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 92 · prototype

```
void faiss::ProductQuantizer::compute_code(const float * x,uint8_t * code) const
```

Комментарий исходника

```
Quantize one vector with the product quantizer
```

<a id="sym-1808601"></a>

## faiss::ProductQuantizer::compute_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 95 · prototype

```
void faiss::ProductQuantizer::compute_codes(const float * x,uint8_t * codes,size_t n) const
```

Комментарий исходника

```
same as compute_code for several vectors
```

<a id="sym-1808602"></a>

## faiss::ProductQuantizer::compute_codes_with_assign_index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 99 · prototype

```
void faiss::ProductQuantizer::compute_codes_with_assign_index(const float * x,uint8_t * codes,size_t n)
```

Комментарий исходника

```
speed up code assignment using assign_index
(non-const because the index is changed)
```

<a id="sym-1808603"></a>

## faiss::ProductQuantizer::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 105 · prototype

```
void faiss::ProductQuantizer::decode(const uint8_t * code,float * x) const
```

Комментарий исходника

```
decode a vector from a given code (or n vectors if third argument)
```

<a id="sym-1808604"></a>

## faiss::ProductQuantizer::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 106 · prototype

```
void faiss::ProductQuantizer::decode(const uint8_t * code,float * x,size_t n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808605"></a>

## faiss::ProductQuantizer::compute_code_from_distance_table

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 110 · prototype

```
void faiss::ProductQuantizer::compute_code_from_distance_table(const float * tab,uint8_t * code) const
```

Комментарий исходника

```
If we happen to have the distance tables precomputed, this is
more efficient to compute the codes.
```

<a id="sym-1808606"></a>

## faiss::ProductQuantizer::compute_distance_table

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 126 · prototype

```
void faiss::ProductQuantizer::compute_distance_table(const float * x,float * dis_table) const
```

Комментарий исходника

```
Compute distance table for one vector.

The distance table for x = [x_0 x_1 .. x_(M-1)] is a M * ksub
matrix that contains

  dis_table (m, j) = || x_m - c_(m, j)||^2
  for m = 0..M-1 and j = 0 .. ksub - 1

where c_(m, j) is the centroid no j of sub-quantizer m.

@param x         input vector size d
@param dis_table output table, size M * ksub
```

<a id="sym-1808607"></a>

## faiss::ProductQuantizer::compute_inner_prod_table

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 128 · prototype

```
void faiss::ProductQuantizer::compute_inner_prod_table(const float * x,float * dis_table) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808608"></a>

## faiss::ProductQuantizer::compute_distance_tables

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 135 · prototype

```
void faiss::ProductQuantizer::compute_distance_tables(size_t nx,const float * x,float * dis_tables) const
```

Комментарий исходника

```
compute distance table for several vectors
@param nx        nb of input vectors
@param x         input vector size nx * d
@param dis_table output table, size nx * M * ksub
```

<a id="sym-1808609"></a>

## faiss::ProductQuantizer::compute_inner_prod_tables

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 138 · prototype

```
void faiss::ProductQuantizer::compute_inner_prod_tables(size_t nx,const float * x,float * dis_tables) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808610"></a>

## faiss::ProductQuantizer::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 149 · prototype

```
void faiss::ProductQuantizer::search(const float * x,size_t nx,const uint8_t * codes,const size_t ncodes,float_maxheap_array_t * res,bool init_finalize_heap=true) const
```

Комментарий исходника

```
perform a search (L2 distance)
@param x        query vectors, size nx * d
@param nx       nb of queries
@param codes    database codes, size ncodes * code_size
@param ncodes   nb of nb vectors
@param res      heap array to store results (nh == nx)
@param init_finalize_heap  initialize heap (input) and sort (output)?
```

<a id="sym-1808611"></a>

## faiss::ProductQuantizer::search_ip

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 158 · prototype

```
void faiss::ProductQuantizer::search_ip(const float * x,size_t nx,const uint8_t * codes,const size_t ncodes,float_minheap_array_t * res,bool init_finalize_heap=true) const
```

Комментарий исходника

```
same as search, but with inner product similarity
```

<a id="sym-1808612"></a>

## faiss::ProductQuantizer::compute_sdc_table

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 170 · prototype

```
void faiss::ProductQuantizer::compute_sdc_table()
```

Комментарий исходника

```
initialize the SDC table from the centroids
```

<a id="sym-1808613"></a>

## faiss::ProductQuantizer::search_sdc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 172 · prototype

```
void faiss::ProductQuantizer::search_sdc(const uint8_t * qcodes,size_t nq,const uint8_t * bcodes,const size_t ncodes,float_maxheap_array_t * res,bool init_finalize_heap=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808614"></a>

## faiss::ProductQuantizer::sync_transposed_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 182 · prototype

```
void faiss::ProductQuantizer::sync_transposed_centroids()
```

Комментарий исходника

```
Sync transposed centroids with regular centroids. This call
is needed if centroids were edited directly.
```

<a id="sym-1808615"></a>

## faiss::ProductQuantizer::clear_transposed_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 185 · prototype

```
void faiss::ProductQuantizer::clear_transposed_centroids()
```

Комментарий исходника

```
Clear transposed centroids table so ones are no longer used.
```

<a id="sym-1808616"></a>

## faiss::PQEncoderGeneric::PQEncoderGeneric

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 202 · prototype

```
faiss::PQEncoderGeneric::PQEncoderGeneric(uint8_t * code,int nbits,uint8_t offset=0)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808580)

<a id="sym-1808617"></a>

## faiss::PQEncoderGeneric::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 204 · prototype

```
void faiss::PQEncoderGeneric::encode(uint64_t x)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808581)

<a id="sym-1808618"></a>

## faiss::PQEncoderGeneric::~PQEncoderGeneric

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 206 · prototype

```
faiss::PQEncoderGeneric::~PQEncoderGeneric()
```

[Разбор связанной реализации](symbols-1809.md#sym-1808582)

<a id="sym-1808619"></a>

## faiss::PQEncoder8::PQEncoder8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 211 · prototype

```
faiss::PQEncoder8::PQEncoder8(uint8_t * code,int nbits)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808583)

<a id="sym-1808620"></a>

## faiss::PQEncoder8::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 212 · prototype

```
void faiss::PQEncoder8::encode(uint64_t x)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808584)

<a id="sym-1808621"></a>

## faiss::PQEncoder16::PQEncoder16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 217 · prototype

```
faiss::PQEncoder16::PQEncoder16(uint8_t * code,int nbits)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808585)

<a id="sym-1808622"></a>

## faiss::PQEncoder16::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 218 · prototype

```
void faiss::PQEncoder16::encode(uint64_t x)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808586)

<a id="sym-1808623"></a>

## faiss::PQDecoderGeneric::PQDecoderGeneric

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 227 · prototype

```
faiss::PQDecoderGeneric::PQDecoderGeneric(const uint8_t * code,int nbits)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808587)

<a id="sym-1808624"></a>

## faiss::PQDecoderGeneric::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 228 · prototype

```
uint64_t faiss::PQDecoderGeneric::decode()
```

[Разбор связанной реализации](symbols-1809.md#sym-1808588)

<a id="sym-1808625"></a>

## faiss::PQDecoder8::PQDecoder8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 234 · prototype

```
faiss::PQDecoder8::PQDecoder8(const uint8_t * code,int nbits)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808589)

<a id="sym-1808626"></a>

## faiss::PQDecoder8::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 235 · prototype

```
uint64_t faiss::PQDecoder8::decode()
```

[Разбор связанной реализации](symbols-1809.md#sym-1808590)

<a id="sym-1808627"></a>

## faiss::PQDecoder16::PQDecoder16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 241 · prototype

```
faiss::PQDecoder16::PQDecoder16(const uint8_t * code,int nbits)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808591)

<a id="sym-1808628"></a>

## faiss::PQDecoder16::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ProductQuantizer.h, строка 242 · prototype

```
uint64_t faiss::PQDecoder16::decode()
```

[Разбор связанной реализации](symbols-1809.md#sym-1808592)

<a id="sym-1808629"></a>

## faiss::Quantizer::Quantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Quantizer.h, строка 19 · function

```
faiss::Quantizer::Quantizer(size_t d=0,size_t code_size=0)
```

AST · строки 19–20

```
20 Инициализирует — : d(d), code_size(code_size)
20 Пустое тело функции.
```

<a id="sym-1808630"></a>

## faiss::Quantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Quantizer.h, строка 26 · prototype

```
void faiss::Quantizer::train(size_t n,const float * x)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808631"></a>

## faiss::Quantizer::compute_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Quantizer.h, строка 33 · prototype

```
void faiss::Quantizer::compute_codes(const float * x,uint8_t * codes,size_t n) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808632"></a>

## faiss::Quantizer::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Quantizer.h, строка 41 · prototype

```
void faiss::Quantizer::decode(const uint8_t * code,float * x,size_t n) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808633"></a>

## faiss::Quantizer::~Quantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/Quantizer.h, строка 43 · function

```
faiss::Quantizer::~Quantizer()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1808634"></a>

## faiss::RaBitQStats::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQStats.h, строка 45 · prototype

```
void faiss::RaBitQStats::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808635"></a>

## faiss::RaBitQStats::skip_percentage

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQStats.h, строка 49 · prototype

```
double faiss::RaBitQStats::skip_percentage() const
```

Комментарий исходника

```
Compute percentage of candidates skipped (filtered out by 1-bit stage).
Returns 0 if no candidates were evaluated (including 1-bit mode).
```

<a id="sym-1808636"></a>

## faiss::rabitq_utils::compute_vector_factors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 94 · prototype

```
SignBitFactorsWithError faiss::rabitq_utils::compute_vector_factors(const float * x,size_t d,const float * centroid,MetricType metric_type,bool compute_error=true)
```

Комментарий исходника

```
Compute factors for a single database vector using RaBitQ algorithm.
This function consolidates the mathematical logic that was duplicated
between IndexRaBitQ and IndexRaBitQFastScan.

@param x             input vector (d dimensions)
@param d             dimensionality
@param centroid      database centroid (nullptr if not used)
@param metric_type   distance metric (L2 or Inner Product)
@param compute_error whether to compute f_error (false for 1-bit mode)
@return              computed factors for distance computation
```

<a id="sym-1808637"></a>

## faiss::rabitq_utils::compute_vector_intermediate_values

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 112 · prototype

```
void faiss::rabitq_utils::compute_vector_intermediate_values(const float * x,size_t d,const float * centroid,float & norm_L2sqr,float & or_L2sqr,float & dp_oO)
```

Комментарий исходника

```
Compute intermediate values needed for vector factor computation.
Separated out to allow different bit packing strategies while sharing
the core mathematical computation.

@param x             input vector (d dimensions)
@param d             dimensionality
@param centroid      database centroid (nullptr if not used)
@param norm_L2sqr    output: ||or - c||^2
@param or_L2sqr      output: ||or||^2
@param dp_oO         output: sum of |or_i - c_i| (absolute deviations)
```

<a id="sym-1808638"></a>

## faiss::rabitq_utils::compute_factors_from_intermediates

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 129 · prototype

```
SignBitFactorsWithError faiss::rabitq_utils::compute_factors_from_intermediates(float norm_L2sqr,float or_L2sqr,float dp_oO,size_t d,MetricType metric_type,bool compute_error=true)
```

Комментарий исходника

```
Compute final factors from intermediate values.
@param norm_L2sqr    ||or - c||^2
@param or_L2sqr      ||or||^2
@param dp_oO         sum of |or_i - c_i|
@param d             dimensionality
@param metric_type   distance metric
@param compute_error whether to compute f_error (false for 1-bit mode)
@return              computed factors
```

<a id="sym-1808639"></a>

## faiss::rabitq_utils::compute_query_factors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 150 · prototype

```
QueryFactorsData faiss::rabitq_utils::compute_query_factors(const float * query,size_t d,const float * centroid,uint8_t qb,bool centered,MetricType metric_type,std::vector<float> & rotated_q,std::vector<uint8_t> & rotated_qq)
```

Комментарий исходника

```
Compute query factors for RaBitQ distance computation.
This consolidates the query processing logic shared between implementations.

@param query         query vector (d dimensions)
@param d             dimensionality
@param centroid      database centroid (nullptr if not used)
@param qb            number of quantization bits (1-8)
@param centered      whether to use centered quantization
@param metric_type   distance metric
@param rotated_q     output: query - centroid
@param rotated_qq    output: quantized query values
@return              computed query factors
```

<a id="sym-1808640"></a>

## faiss::rabitq_utils::extract_bit_standard

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 167 · prototype

```
bool faiss::rabitq_utils::extract_bit_standard(const uint8_t * code,size_t bit_index)
```

Комментарий исходника

```
Extract bit value from RaBitQ code in standard format.
Used by IndexRaBitQ which stores bits sequentially.

@param code          RaBitQ code data
@param bit_index     which bit to extract (0 to d-1)
@return              bit value (true/false)
```

<a id="sym-1808641"></a>

## faiss::rabitq_utils::extract_bit_fastscan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 176 · prototype

```
bool faiss::rabitq_utils::extract_bit_fastscan(const uint8_t * code,size_t bit_index)
```

Комментарий исходника

```
Extract bit value from FastScan code format.
Used by IndexRaBitQFastScan which packs bits into 4-bit sub-quantizers.

@param code          FastScan code data
@param bit_index     which bit to extract (0 to d-1)
@return              bit value (true/false)
```

<a id="sym-1808642"></a>

## faiss::rabitq_utils::set_bit_standard

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 182 · prototype

```
void faiss::rabitq_utils::set_bit_standard(uint8_t * code,size_t bit_index)
```

Комментарий исходника

```
Set bit value in standard RaBitQ code format.
@param code          RaBitQ code data to modify
@param bit_index     which bit to set (0 to d-1)
```

<a id="sym-1808643"></a>

## faiss::rabitq_utils::set_bit_fastscan

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 188 · prototype

```
void faiss::rabitq_utils::set_bit_fastscan(uint8_t * code,size_t bit_index)
```

Комментарий исходника

```
Set bit value in FastScan code format.
@param code          FastScan code data to modify
@param bit_index     which bit to set (0 to d-1)
```

<a id="sym-1808644"></a>

## faiss::rabitq_utils::compute_1bit_adjusted_distance

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 203 · function

```
float faiss::rabitq_utils::compute_1bit_adjusted_distance(float normalized_distance,const SignBitFactors & db_factors,const QueryFactorsData & query_factors,bool centered,size_t qb,size_t d)
```

AST · строки 203–240

```
210 Объявляет — float adjusted_distance;
212 Если (centered)
216   Объявляет — int64_t int_dot = ((1 << qb) - 1) * d;
217   Обновляет int_dot операцией -= с 2 * static_cast<int64_t>(normalized_distance)
219   Записывает в adjusted_distance значение query_factors.qr_to_c_L2sqr + db_factors.or_minus_c_l2sqr - 2 * db_factors.dp_multiplier * int_dot * query_factors.int_dot_scale
223 Иначе
225   Объявляет — float final_dot = normalized_distance - query_factors.c34;
226   Записывает в adjusted_distance значение db_factors.or_minus_c_l2sqr + query_factors.qr_to_c_L2sqr - 2 * db_factors.dp_multiplier * final_dot
232 Если (query_factors.qr_norm_L2sqr != 0.0f)
233   Записывает в adjusted_distance значение -0.5f * (adjusted_distance - query_factors.qr_norm_L2sqr)
235 Иначе
236   Записывает в adjusted_distance значение std::max(0.0f, adjusted_distance)
239 Возвращает adjusted_distance
```

<a id="sym-1808645"></a>

## faiss::rabitq_utils::extract_code_inline

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 252 · function

```
int faiss::rabitq_utils::extract_code_inline(const uint8_t * ex_code,size_t index,size_t ex_bits)
```

AST · строки 252–272

```
256 Объявляет — size_t bit_pos = index * ex_bits;
257 Объявляет — int code_value = 0;
260 Цикл — for (size_t bit = 0; bit < ex_bits; bit++)
261   Объявляет — size_t byte_idx = bit_pos / 8;
262   Объявляет — size_t bit_idx = bit_pos % 8;
264   Если (ex_code[byte_idx] & (1 << bit_idx))
265     Обновляет code_value операцией |= с (1 << bit)
268   Операция — bit_pos++
271 Возвращает code_value
```

<a id="sym-1808646"></a>

## faiss::rabitq_utils::compute_full_multibit_distance

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQUtils.h, строка 291 · function

```
float faiss::rabitq_utils::compute_full_multibit_distance(const uint8_t * sign_bits,const uint8_t * ex_code,const ExtraBitsFactors & ex_fac,const float * rotated_q,float qr_to_c_L2sqr,float qr_norm_L2sqr,size_t d,size_t ex_bits,MetricType metric_type)
```

AST · строки 291–327

```
301 Объявляет — float ex_ip = 0.0f;
302 Объявляет — const float cb = -(static_cast<float>(1 << ex_bits) - 0.5f);
304 Цикл — for (size_t i = 0; i < d; i++)
305   Объявляет — const size_t byte_idx = i / 8;
306   Объявляет — const size_t bit_offset = i % 8;
307   Объявляет — const bool sign_bit = (sign_bits[byte_idx] >> bit_offset) & 1;
309   Объявляет — int ex_code_val = extract_code_inline(ex_code, i, ex_bits);
311   Объявляет — int total_code = (sign_bit ? 1 : 0) << ex_bits;
312   Обновляет total_code операцией += с ex_code_val
313   Объявляет — float reconstructed = static_cast<float>(total_code) + cb;
315   Обновляет ex_ip операцией += с rotated_q[i] * reconstructed
318 Объявляет — float dist = qr_to_c_L2sqr + ex_fac.f_add_ex + ex_fac.f_rescale_ex * ex_ip;
320 Если (metric_type == MetricType::METRIC_INNER_PRODUCT)
321   Записывает в dist значение -0.5f * (dist - qr_norm_L2sqr)
322 Иначе
323   Записывает в dist значение std::max(0.0f, dist)
326 Возвращает dist
```

<a id="sym-1808647"></a>

## faiss::RaBitQuantizer::RaBitQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 46 · prototype

```
faiss::RaBitQuantizer::RaBitQuantizer(size_t d=0,MetricType metric=MetricType::METRIC_L2,size_t nb_bits=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808648"></a>

## faiss::RaBitQuantizer::compute_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 56 · prototype

```
size_t faiss::RaBitQuantizer::compute_code_size(size_t d,size_t num_bits) const
```

Комментарий исходника

```
Compute code size based on dimensionality and number of bits
Returns: size in bytes for one encoded vector
- nb_bits=1: (d+7)/8 + 8 bytes (1-bit codes + base factors)
- nb_bits>1: (d+7)/8 + 8 + d*ex_bits/8 + 8 bytes
(1-bit codes + base factors + ex-bit codes + ex factors)
```

<a id="sym-1808649"></a>

## faiss::RaBitQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 58 · prototype

```
void faiss::RaBitQuantizer::train(size_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808650"></a>

## faiss::RaBitQuantizer::compute_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 62 · prototype

```
void faiss::RaBitQuantizer::compute_codes(const float * x,uint8_t * codes,size_t n) const
```

Комментарий исходника

```
every vector is expected to take (d + 7) / 8 + sizeof(SignBitFactors)
bytes,
```

<a id="sym-1808651"></a>

## faiss::RaBitQuantizer::compute_codes_core

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 64 · prototype

```
void faiss::RaBitQuantizer::compute_codes_core(const float * x,uint8_t * codes,size_t n,const float * centroid_in) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808652"></a>

## faiss::RaBitQuantizer::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 79 · prototype

```
void faiss::RaBitQuantizer::decode(const uint8_t * codes,float * x,size_t n) const
```

Комментарий исходника

```
The decode output is Heavily geared towards maintaining the IP, not L2.
This means that the reconstructed codes maybe less accurate than one may
expect, if one computes an L2 distance between a reconstructed code and
the corresponding original vector.
But value of the dot product between a query and the original vector
might be very close to the value of the dot product between a query and
the reconstructed code.
Basically, it seems to be related to the distributions of values, not
values.
```

<a id="sym-1808653"></a>

## faiss::RaBitQuantizer::decode_core

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 81 · prototype

```
void faiss::RaBitQuantizer::decode_core(const uint8_t * codes,float * x,size_t n,const float * centroid_in) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808654"></a>

## faiss::RaBitQuantizer::get_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 90 · prototype

```
FlatCodesDistanceComputer * faiss::RaBitQuantizer::get_distance_computer(uint8_t qb=0,const float * centroid=nullptr,bool centered=false) const
```

Комментарий исходника

```
returns the distance computer.
specify qb = 0 to get an DC that does not quantize a query
specify qb > 0 to have SQ qb-bits query
```

<a id="sym-1808655"></a>

## faiss::RaBitQDistanceComputer::symmetric_dis

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 123 · function

```
float faiss::RaBitQDistanceComputer::symmetric_dis(idx_t,idx_t)
```

Передаёт управление FAISS_THROW_MSG с аргументами "Not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает FAISS_THROW_MSG("Not implemented")
```

<a id="sym-1808656"></a>

## faiss::RaBitQDistanceComputer::distance_to_code_1bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 129 · prototype

```
float faiss::RaBitQDistanceComputer::distance_to_code_1bit(const uint8_t * code)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808657"></a>

## faiss::RaBitQDistanceComputer::distance_to_code_full

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 132 · prototype

```
float faiss::RaBitQDistanceComputer::distance_to_code_full(const uint8_t * code)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808658"></a>

## faiss::RaBitQDistanceComputer::lower_bound_distance

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 137 · prototype

```
float faiss::RaBitQDistanceComputer::lower_bound_distance(const uint8_t * code)
```

Комментарий исходника

```
Compute lower bound of distance using error bounds
Guarantees: actual_distance >= lower_bound_distance
Used for adaptive filtering in two-stage search
```

<a id="sym-1808659"></a>

## faiss::RaBitQDistanceComputer::distance_to_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizer.h, строка 141 · function

```
float faiss::RaBitQDistanceComputer::distance_to_code(const uint8_t * code)
```

Возвращает результат distance_to_code_full с аргументами code. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает distance_to_code_full(code)
```

<a id="sym-1808660"></a>

## faiss::rabitq_multibit::compute_optimal_scaling_factor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizerMultiBit.h, строка 39 · prototype

```
float faiss::rabitq_multibit::compute_optimal_scaling_factor(const float * o_abs,size_t d,size_t nb_bits)
```

Комментарий исходника

```
Compute optimal scaling factor for ex-bits quantization.

Uses priority queue-based search to find the scaling factor that
maximizes the inner product between quantized and original vectors.

@param o_abs Normalized absolute residual vector (positive values)
@param d Dimensionality
@param nb_bits Number of bits per dimension (2-9)
@return Optimal scaling factor 't'
```

<a id="sym-1808661"></a>

## faiss::rabitq_multibit::pack_multibit_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizerMultiBit.h, строка 52 · prototype

```
void faiss::rabitq_multibit::pack_multibit_codes(const int * tmp_code,uint8_t * ex_code,size_t d,size_t nb_bits)
```

Комментарий исходника

```
Pack multi-bit codes from integer array to byte array.

@param tmp_code Integer codes (length d), values in [0, 2^ex_bits - 1]
@param ex_code Output packed byte array
@param d Dimensionality
@param nb_bits Number of bits per dimension (2-9)
```

<a id="sym-1808662"></a>

## faiss::rabitq_multibit::compute_ex_factors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizerMultiBit.h, строка 71 · prototype

```
void faiss::rabitq_multibit::compute_ex_factors(const float * residual,const float * centroid,const int * tmp_code,size_t d,size_t ex_bits,float norm,double ipnorm,rabitq_utils::ExtraBitsFactors & ex_factors,MetricType metric_type)
```

Комментарий исходника

```
Compute ex-bits factors for distance computation.

@param residual Original residual vector (data - centroid)
@param centroid Centroid vector (can be nullptr for zero centroid)
@param tmp_code Quantized ex-bit codes (unpacked integers)
@param d Dimensionality
@param ex_bits Number of extra bits
@param norm L2 norm of residual
@param ipnorm Unnormalized inner product
@param ex_factors Output factors structure
@param metric_type Distance metric (L2 or IP)
```

<a id="sym-1808663"></a>

## faiss::rabitq_multibit::quantize_ex_bits

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/RaBitQuantizerMultiBit.h, строка 102 · prototype

```
void faiss::rabitq_multibit::quantize_ex_bits(const float * residual,size_t d,size_t nb_bits,uint8_t * ex_code,rabitq_utils::ExtraBitsFactors & ex_factors,MetricType metric_type,const float * centroid=nullptr)
```

Комментарий исходника

```
Main quantization function: quantize residual vector to ex-bits.

Performs the complete multi-bit quantization pipeline:
1. Normalize residual
2. Take absolute value
3. Find optimal scaling factor
4. Quantize to ex_bits
5. Handle negative dimensions by bit flipping
6. Pack codes into byte array
7. Compute factors for distance computation

@param residual Input residual vector (data - centroid), length d
@param d Dimensionality
@param nb_bits Number of bits per dimension (2-9)
@param ex_code Output packed ex-bit codes
@param ex_factors Output ex-bits factors
@param metric_type Distance metric (L2 or Inner Product)
@param centroid Optional centroid vector (needed for IP metric)
```

<a id="sym-1808664"></a>

## faiss::ResidualQuantizer::ResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResidualQuantizer.h, строка 72 · prototype

```
faiss::ResidualQuantizer::ResidualQuantizer(size_t d,const std::vector<size_t> & nbits,Search_type_t search_type=ST_decompress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808665"></a>

## faiss::ResidualQuantizer::ResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResidualQuantizer.h, строка 77 · prototype

```
faiss::ResidualQuantizer::ResidualQuantizer(size_t d,size_t M,size_t nbits,Search_type_t search_type=ST_decompress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808666"></a>

## faiss::ResidualQuantizer::ResidualQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResidualQuantizer.h, строка 83 · prototype

```
faiss::ResidualQuantizer::ResidualQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808667"></a>

## faiss::ResidualQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResidualQuantizer.h, строка 86 · prototype

```
void faiss::ResidualQuantizer::train(size_t n,const float * x)
```

Комментарий исходника

```
Train the residual quantizer
```

<a id="sym-1808668"></a>

## faiss::ResidualQuantizer::initialize_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResidualQuantizer.h, строка 89 · prototype

```
void faiss::ResidualQuantizer::initialize_from(const ResidualQuantizer & other,int skip_M=0)
```

Комментарий исходника

```
Copy the M codebook levels from other, starting from skip_M
```

<a id="sym-1808669"></a>

## faiss::ResidualQuantizer::retrain_AQ_codebook

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResidualQuantizer.h, строка 99 · prototype

```
float faiss::ResidualQuantizer::retrain_AQ_codebook(size_t n,const float * x)
```

Комментарий исходника

```
Encode the vectors and compute codebook that minimizes the quantization
error on these codes

@param x      training vectors, size n * d
@param n      nb of training vectors, n >= total_codebook_size
@return       returns quantization error for the new codebook with old
codes
```

<a id="sym-1808670"></a>

## faiss::ResidualQuantizer::compute_codes_add_centroids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResidualQuantizer.h, строка 107 · prototype

```
void faiss::ResidualQuantizer::compute_codes_add_centroids(const float * x,uint8_t * codes,size_t n,const float * centroids=nullptr) const
```

Комментарий исходника

```
Encode a set of vectors

@param x      vectors to encode, size n * d
@param codes  output codes, size n * code_size
@param centroids  centroids to be added to x, size n * d
```

<a id="sym-1808671"></a>

## faiss::ResidualQuantizer::refine_beam

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResidualQuantizer.h, строка 123 · prototype

```
void faiss::ResidualQuantizer::refine_beam(size_t n,size_t beam_size,const float * residuals,int new_beam_size,int32_t * new_codes,float * new_residuals=nullptr,float * new_distances=nullptr) const
```

Комментарий исходника

```
lower-level encode function

@param n              number of vectors to handle
@param residuals      vectors to encode, size (n, beam_size, d)
@param beam_size      input beam size
@param new_beam_size  output beam size (should be <= K * beam_size)
@param new_codes      output codes, size (n, new_beam_size, m + 1)
@param new_residuals  output residuals, size (n, new_beam_size, d)
@param new_distances  output distances, size (n, new_beam_size)
```

<a id="sym-1808672"></a>

## faiss::ResidualQuantizer::refine_beam_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResidualQuantizer.h, строка 132 · prototype

```
void faiss::ResidualQuantizer::refine_beam_LUT(size_t n,const float * query_norms,const float * query_cp,int new_beam_size,int32_t * new_codes,float * new_distances=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808673"></a>

## faiss::ResidualQuantizer::memory_per_point

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResidualQuantizer.h, строка 145 · prototype

```
size_t faiss::ResidualQuantizer::memory_per_point(int beam_size=-1) const
```

Комментарий исходника

```
Beam search can consume a lot of memory. This function estimates the
amount of mem used by refine_beam to adjust the batch size

@param beam_size  if != -1, override the beam size
```

<a id="sym-1808674"></a>

## faiss::BlockResultHandler::BlockResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 43 · function

```
faiss::BlockResultHandler::BlockResultHandler(size_t nq,const IDSelector * sel=nullptr)
```

AST · строки 43–46

```
44 Инициализирует — : nq(nq), sel(sel)
45 Вызывает assert(!use_sel || sel)
```

<a id="sym-1808675"></a>

## faiss::BlockResultHandler::begin_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 52 · function

```
void faiss::BlockResultHandler::begin_multiple(size_t i0_2,size_t i1_2)
```

AST · строки 52–55

```
53 Записывает в this->i0 значение i0_2
54 Записывает в this->i1 значение i1_2
```

<a id="sym-1808676"></a>

## faiss::BlockResultHandler::add_results

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 58 · function

```
void faiss::BlockResultHandler::add_results(size_t,size_t,const typename C::T *)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1808677"></a>

## faiss::BlockResultHandler::end_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 61 · function

```
void faiss::BlockResultHandler::end_multiple()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1808678"></a>

## faiss::BlockResultHandler::~BlockResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 63 · function

```
faiss::BlockResultHandler::~BlockResultHandler()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1808679"></a>

## faiss::BlockResultHandler::is_in_selection

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 65 · function

```
bool faiss::BlockResultHandler::is_in_selection(idx_t i) const
```

AST · строки 65–67

```
66 Возвращает !use_sel || sel->is_member(i)
```

<a id="sym-1808680"></a>

## faiss::ResultHandler::add_result

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 77 · prototype

```
bool faiss::ResultHandler::add_result(typename C::T dis,typename C::TI idx)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808681"></a>

## faiss::ResultHandler::~ResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 79 · function

```
faiss::ResultHandler::~ResultHandler()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1808682"></a>

## faiss::TopkBlockResultHandler::TopkBlockResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 95 · function

```
faiss::TopkBlockResultHandler::TopkBlockResultHandler(size_t nq,T * dis_tab,TI * ids_tab,size_t k,const IDSelector * sel=nullptr)
```

AST · строки 95–104

```
101 Инициализирует — : BlockResultHandler<C, use_sel>(nq, sel), dis_tab(dis_tab), ids_tab(ids_tab), k(k)
104 Пустое тело функции.
```

<a id="sym-1808683"></a>

## faiss::TopkBlockResultHandler::~TopkBlockResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 106 · function

```
faiss::TopkBlockResultHandler::~TopkBlockResultHandler()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1808684"></a>

## faiss::Top1BlockResultHandler::Top1BlockResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 122 · function

```
faiss::Top1BlockResultHandler::Top1BlockResultHandler(size_t nq,T * dis_tab,TI * ids_tab,const IDSelector * sel=nullptr)
```

AST · строки 122–128

```
127 Инициализирует — : TopkBlockResultHandler<C, use_sel>(nq, dis_tab, ids_tab, 1, sel)
127 Пустое тело функции.
```

<a id="sym-1808685"></a>

## faiss::Top1BlockResultHandler::SingleResultHandler::SingleResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 137 · function

```
faiss::Top1BlockResultHandler::SingleResultHandler::SingleResultHandler(Top1BlockResultHandler & hr)
```

AST · строки 137–137

```
137 Инициализирует — : hr(hr)
137 Пустое тело функции.
```

<a id="sym-1808686"></a>

## faiss::Top1BlockResultHandler::SingleResultHandler::begin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 140 · function

```
void faiss::Top1BlockResultHandler::SingleResultHandler::begin(const size_t current_idx_2)
```

AST · строки 140–144

```
141 Записывает в this->current_idx значение current_idx_2
142 Записывает в threshold значение C::neutral()
143 Записывает в min_idx значение -1
```

<a id="sym-1808687"></a>

## faiss::Top1BlockResultHandler::SingleResultHandler::add_result

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 147 · function

```
bool faiss::Top1BlockResultHandler::SingleResultHandler::add_result(T dis,TI idx)
```

AST · строки 147–154

```
148 Если (C::cmp(this->threshold, dis))
149   Записывает в threshold значение dis
150   Записывает в min_idx значение idx
151   Возвращает true
153 Возвращает false
```

<a id="sym-1808688"></a>

## faiss::Top1BlockResultHandler::SingleResultHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 157 · function

```
void faiss::Top1BlockResultHandler::SingleResultHandler::end()
```

AST · строки 157–160

```
158 Записывает в hr.dis_tab[current_idx] значение threshold
159 Записывает в hr.ids_tab[current_idx] значение min_idx
```

<a id="sym-1808689"></a>

## faiss::Top1BlockResultHandler::begin_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 164 · function

```
void faiss::Top1BlockResultHandler::begin_multiple(size_t i0,size_t i1)
```

AST · строки 164–171

```
165 Записывает в this->i0 значение i0
166 Записывает в this->i1 значение i1
168 Цикл — for (size_t i = i0; i < i1; i++)
169   Записывает в this->dis_tab[i] значение C::neutral()
```

<a id="sym-1808690"></a>

## faiss::Top1BlockResultHandler::add_results

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 174 · function

```
void faiss::Top1BlockResultHandler::add_results(size_t j0,size_t j1,const T * dis_tab_2)
```

AST · строки 174–190

```
175 Цикл — for (int64_t i = i0; i < i1; i++)
176   Объявляет — const T* dis_tab_i = dis_tab_2 + (j1 - j0) * (i - i0) - j0;
178   Объявляет — auto& min_distance = this->dis_tab[i];
179   Объявляет — auto& min_index = this->ids_tab[i];
181   Цикл — for (size_t j = j0; j < j1; j++)
182     Объявляет — const T distance = dis_tab_i[j];
184     Если (C::cmp(min_distance, distance))
185       Записывает в min_distance значение distance
186       Записывает в min_index значение j
```

<a id="sym-1808691"></a>

## faiss::Top1BlockResultHandler::add_result

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 192 · function

```
void faiss::Top1BlockResultHandler::add_result(const size_t i,const T dis,const TI idx)
```

AST · строки 192–200

```
193 Объявляет — auto& min_distance = this->dis_tab[i];
194 Объявляет — auto& min_index = this->ids_tab[i];
196 Если (C::cmp(min_distance, dis))
197   Записывает в min_distance значение dis
198   Записывает в min_index значение idx
```

<a id="sym-1808692"></a>

## faiss::HeapBlockResultHandler::HeapBlockResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 215 · function

```
faiss::HeapBlockResultHandler::HeapBlockResultHandler(size_t nq,T * dis_tab,TI * ids_tab,size_t k,const IDSelector * sel=nullptr)
```

AST · строки 215–222

```
221 Инициализирует — : TopkBlockResultHandler<C, use_sel>(nq, dis_tab, ids_tab, k, sel)
221 Пустое тело функции.
```

<a id="sym-1808693"></a>

## faiss::HeapBlockResultHandler::SingleResultHandler::SingleResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 236 · function

```
faiss::HeapBlockResultHandler::SingleResultHandler::SingleResultHandler(HeapBlockResultHandler & hr)
```

AST · строки 236–237

```
237 Инициализирует — : hr(hr), k(hr.k)
237 Пустое тело функции.
```

<a id="sym-1808694"></a>

## faiss::HeapBlockResultHandler::SingleResultHandler::begin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 240 · function

```
void faiss::HeapBlockResultHandler::SingleResultHandler::begin(size_t i)
```

AST · строки 240–245

```
241 Записывает в heap_dis значение hr.dis_tab + i * k
242 Записывает в heap_ids значение hr.ids_tab + i * k
243 Вызывает heap_heapify<C>(k, heap_dis, heap_ids)
244 Записывает в threshold значение heap_dis[0]
```

<a id="sym-1808695"></a>

## faiss::HeapBlockResultHandler::SingleResultHandler::add_result

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 248 · function

```
bool faiss::HeapBlockResultHandler::SingleResultHandler::add_result(T dis,TI idx)
```

AST · строки 248–255

```
249 Если (C::cmp(threshold, dis))
250   Вызывает heap_replace_top<C>(k, heap_dis, heap_ids, dis, idx)
251   Записывает в threshold значение heap_dis[0]
252   Возвращает true
254 Возвращает false
```

<a id="sym-1808696"></a>

## faiss::HeapBlockResultHandler::SingleResultHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 258 · function

```
void faiss::HeapBlockResultHandler::SingleResultHandler::end()
```

AST · строки 258–260

```
259 Вызывает heap_reorder<C>(k, heap_dis, heap_ids)
```

<a id="sym-1808697"></a>

## faiss::HeapBlockResultHandler::begin_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 268 · function

```
void faiss::HeapBlockResultHandler::begin_multiple(size_t i0_2,size_t i1_2)
```

AST · строки 268–275

```
269 Записывает в this->i0 значение i0_2
270 Записывает в this->i1 значение i1_2
271 Цикл — for (size_t i = i0; i < i1; i++)
272   Вызывает heap_heapify<C>( k, this->dis_tab + i * this->k, this->ids_tab + i * k)
```

<a id="sym-1808698"></a>

## faiss::HeapBlockResultHandler::add_results

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 278 · function

```
void faiss::HeapBlockResultHandler::add_results(size_t j0,size_t j1,const T * dis_tab)
```

AST · строки 278–293

```
279 Операция — #pragma omp parallel for
280 Цикл — for (int64_t i = i0; i < i1; i++)
281   Объявляет — T* heap_dis = this->dis_tab + i * k;
282   Объявляет — TI* heap_ids = this->ids_tab + i * k;
283   Объявляет — const T* dis_tab_i = dis_tab + (j1 - j0) * (i - i0) - j0;
284   Объявляет — T thresh = heap_dis[0];
285   Цикл — for (size_t j = j0; j < j1; j++)
286     Объявляет — T dis = dis_tab_i[j];
287     Если (C::cmp(thresh, dis))
288       Вызывает heap_replace_top<C>(k, heap_dis, heap_ids, dis, j)
289       Записывает в thresh значение heap_dis[0]
```

<a id="sym-1808699"></a>

## faiss::HeapBlockResultHandler::end_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 296 · function

```
void faiss::HeapBlockResultHandler::end_multiple()
```

AST · строки 296–301

```
298 Цикл — for (size_t i = i0; i < i1; i++)
299   Вызывает heap_reorder<C>(k, this->dis_tab + i * k, this->ids_tab + i * k)
```

<a id="sym-1808700"></a>

## faiss::ReservoirTopN::ReservoirTopN

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 327 · function

```
faiss::ReservoirTopN::ReservoirTopN()
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-1808701"></a>

## faiss::ReservoirTopN::ReservoirTopN

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 329 · function

```
faiss::ReservoirTopN::ReservoirTopN(size_t n,size_t capacity,T * vals,TI * ids)
```

AST · строки 329–333

```
330 Инициализирует — : vals(vals), ids(ids), i(0), n(n), capacity(capacity)
331 Вызывает assert(n < capacity)
332 Записывает в threshold значение C::neutral()
```

<a id="sym-1808702"></a>

## faiss::ReservoirTopN::add_result

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 335 · function

```
bool faiss::ReservoirTopN::add_result(T val,TI id)
```

AST · строки 335–347

```
336 Объявляет — bool updated_threshold = false;
337 Если (C::cmp(threshold, val))
338   Если (i == capacity)
339     Вызывает shrink_fuzzy()
340     Записывает в updated_threshold значение true
342   Записывает в vals[i] значение val
343   Записывает в ids[i] значение id
344   Операция — i++
346 Возвращает updated_threshold
```

<a id="sym-1808703"></a>

## faiss::ReservoirTopN::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 349 · function

```
void faiss::ReservoirTopN::add(T val,TI id)
```

Передаёт управление add_result с аргументами val, id. Сам вызов записан как отдельная инструкция.

AST · строки 349–351

```
350 Вызывает add_result(val, id)
```

<a id="sym-1808704"></a>

## faiss::ReservoirTopN::shrink_fuzzy

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 355 · function

```
void faiss::ReservoirTopN::shrink_fuzzy()
```

AST · строки 355–360

```
356 Вызывает assert(i == capacity)
358 Записывает в threshold значение partition_fuzzy<C>( vals, ids, capacity, n, (capacity + n) / 2, &i)
```

<a id="sym-1808705"></a>

## faiss::ReservoirTopN::shrink

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 362 · function

```
void faiss::ReservoirTopN::shrink()
```

AST · строки 362–365

```
363 Записывает в threshold значение partition<C>(vals, ids, i, n)
364 Записывает в i значение n
```

<a id="sym-1808706"></a>

## faiss::ReservoirTopN::to_result

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 367 · function

```
void faiss::ReservoirTopN::to_result(T * heap_dis,TI * heap_ids) const
```

AST · строки 367–381

```
368 Цикл — for (int j = 0; j < std::min(i, n); j++)
369   Вызывает heap_push<C>(j + 1, heap_dis, heap_ids, vals[j], ids[j])
372 Если (i < n)
373   Вызывает heap_reorder<C>(i, heap_dis, heap_ids)
375   Вызывает heap_heapify<C>(n - i, heap_dis + i, heap_ids + i)
376 Иначе
378   Вызывает heap_addn<C>(n, heap_dis, heap_ids, vals + n, ids + n, i - n)
379   Вызывает heap_reorder<C>(n, heap_dis, heap_ids)
```

<a id="sym-1808707"></a>

## faiss::ReservoirBlockResultHandler::ReservoirBlockResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 393 · function

```
faiss::ReservoirBlockResultHandler::ReservoirBlockResultHandler(size_t nq,T * dis_tab,TI * ids_tab,size_t k,const IDSelector * sel=nullptr)
```

AST · строки 393–402

```
399 Инициализирует — : TopkBlockResultHandler<C, use_sel>(nq, dis_tab, ids_tab, k, sel)
401 Записывает в capacity значение (2 * k + 15) & ~15
```

<a id="sym-1808708"></a>

## faiss::ReservoirBlockResultHandler::SingleResultHandler::SingleResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 415 · function

```
faiss::ReservoirBlockResultHandler::SingleResultHandler::SingleResultHandler(ReservoirBlockResultHandler & hr)
```

AST · строки 415–417

```
416 Инициализирует — : ReservoirTopN<C>(hr.k, hr.capacity, nullptr, nullptr), hr(hr)
417 Пустое тело функции.
```

<a id="sym-1808709"></a>

## faiss::ReservoirBlockResultHandler::SingleResultHandler::begin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 422 · function

```
void faiss::ReservoirBlockResultHandler::SingleResultHandler::begin(size_t qno_2)
```

AST · строки 422–430

```
423 Вызывает reservoir_dis.resize(hr.capacity)
424 Вызывает reservoir_ids.resize(hr.capacity)
425 Записывает в this->vals значение reservoir_dis.data()
426 Записывает в this->ids значение reservoir_ids.data()
427 Записывает в this->i значение 0
428 Записывает в this->threshold значение C::neutral()
429 Записывает в this->qno значение qno_2
```

<a id="sym-1808710"></a>

## faiss::ReservoirBlockResultHandler::SingleResultHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 433 · function

```
void faiss::ReservoirBlockResultHandler::SingleResultHandler::end()
```

AST · строки 433–437

```
434 Объявляет — T* heap_dis = hr.dis_tab + qno * hr.k;
435 Объявляет — TI* heap_ids = hr.ids_tab + qno * hr.k;
436 Вызывает this->to_result(heap_dis, heap_ids)
```

<a id="sym-1808711"></a>

## faiss::ReservoirBlockResultHandler::begin_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 449 · function

```
void faiss::ReservoirBlockResultHandler::begin_multiple(size_t i0_2,size_t i1_2)
```

AST · строки 449–462

```
450 Записывает в this->i0 значение i0_2
451 Записывает в this->i1 значение i1_2
452 Вызывает reservoir_dis.resize((i1 - i0) * capacity)
453 Вызывает reservoir_ids.resize((i1 - i0) * capacity)
454 Вызывает reservoirs.clear()
455 Цикл — for (size_t i = i0_2; i < i1_2; i++)
456   Вызывает reservoirs.emplace_back( this->k, capacity, reservoir_dis.data() + (i - i0_2) * capacity, reservoir_ids.data() + (i - i0_2) * capacity)
```

<a id="sym-1808712"></a>

## faiss::ReservoirBlockResultHandler::add_results

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 465 · function

```
void faiss::ReservoirBlockResultHandler::add_results(size_t j0,size_t j1,const T * dis_tab)
```

AST · строки 465–475

```
466 Операция — #pragma omp parallel for
467 Цикл — for (int64_t i = i0; i < i1; i++)
468   Объявляет — ReservoirTopN<C>& reservoir = reservoirs[i - i0];
469   Объявляет — const T* dis_tab_i = dis_tab + (j1 - j0) * (i - i0) - j0;
470   Цикл — for (size_t j = j0; j < j1; j++)
471     Объявляет — T dis = dis_tab_i[j];
472     Вызывает reservoir.add_result(dis, j)
```

<a id="sym-1808713"></a>

## faiss::ReservoirBlockResultHandler::end_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 478 · function

```
void faiss::ReservoirBlockResultHandler::end_multiple()
```

AST · строки 478–484

```
480 Цикл — for (size_t i = i0; i < i1; i++)
481   Вызывает reservoirs[i - i0].to_result( this->dis_tab + i * this->k, this->ids_tab + i * this->k)
```

<a id="sym-1808714"></a>

## faiss::RangeSearchBlockResultHandler::RangeSearchBlockResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 501 · function

```
faiss::RangeSearchBlockResultHandler::RangeSearchBlockResultHandler(RangeSearchResult * res,float radius,const IDSelector * sel=nullptr)
```

AST · строки 501–507

```
505 Инициализирует — : BlockResultHandler<C, use_sel>(res->nq, sel), res(res), radius(radius)
507 Пустое тело функции.
```

<a id="sym-1808715"></a>

## faiss::RangeSearchBlockResultHandler::SingleResultHandler::SingleResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 520 · function

```
faiss::RangeSearchBlockResultHandler::SingleResultHandler::SingleResultHandler(RangeSearchBlockResultHandler & rh)
```

AST · строки 520–523

```
521 Инициализирует — : pres(rh.res)
522 Записывает в threshold значение rh.radius
```

<a id="sym-1808716"></a>

## faiss::RangeSearchBlockResultHandler::SingleResultHandler::begin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 526 · function

```
void faiss::RangeSearchBlockResultHandler::SingleResultHandler::begin(size_t i)
```

AST · строки 526–528

```
527 Записывает в qr значение &pres.new_result(i)
```

<a id="sym-1808717"></a>

## faiss::RangeSearchBlockResultHandler::SingleResultHandler::add_result

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 531 · function

```
bool faiss::RangeSearchBlockResultHandler::SingleResultHandler::add_result(T dis,TI idx)
```

AST · строки 531–536

```
532 Если (C::cmp(threshold, dis))
533   Вызывает qr->add(dis, idx)
535 Возвращает false
```

<a id="sym-1808718"></a>

## faiss::RangeSearchBlockResultHandler::SingleResultHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 539 · function

```
void faiss::RangeSearchBlockResultHandler::SingleResultHandler::end()
```

AST · строки 539–539

```
539 Пустое тело функции.
```

<a id="sym-1808719"></a>

## faiss::RangeSearchBlockResultHandler::SingleResultHandler::~SingleResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 541 · function

```
faiss::RangeSearchBlockResultHandler::SingleResultHandler::~SingleResultHandler()
```

AST · строки 541–552

```
542 Защищённый блок — try
544   Вызывает pres.finalize()
545   Обработчик исключения — catch ([[maybe_unused]] const faiss::FaissException& e)
548     Ветка препроцессора — #ifndef NDEBUG
549       Операция — std::cerr << e.what() << std::endl
```

<a id="sym-1808720"></a>

## faiss::RangeSearchBlockResultHandler::begin_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 564 · function

```
void faiss::RangeSearchBlockResultHandler::begin_multiple(size_t i0_2,size_t i1_2)
```

AST · строки 564–567

```
565 Записывает в this->i0 значение i0_2
566 Записывает в this->i1 значение i1_2
```

<a id="sym-1808721"></a>

## faiss::RangeSearchBlockResultHandler::add_results

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 571 · function

```
void faiss::RangeSearchBlockResultHandler::add_results(size_t j0,size_t j1,const T * dis_tab)
```

AST · строки 571–603

```
572 Объявляет — RangeSearchPartialResult* pres;
578 Если (pr < j0s.size() && j0 == j0s[pr])
579   Записывает в pres значение partial_results[pr]
580   Операция — pr++
581 Иначе
581   Если (j0 == 0 && j0s.size() > 0)
582     Записывает в pr значение 0
583     Записывает в pres значение partial_results[pr]
584     Операция — pr++
585   Иначе
586     Записывает в pres значение new RangeSearchPartialResult(res)
587     Вызывает partial_results.push_back(pres)
588     Вызывает j0s.push_back(j0)
589     Записывает в pr значение partial_results.size()
592 Цикл — for (size_t i = i0; i < i1; i++)
593   Объявляет — const float* ip_line = dis_tab + (i - i0) * (j1 - j0);
594   Объявляет — RangeQueryResult& qres = pres->new_result(i);
596   Цикл — for (size_t j = j0; j < j1; j++)
597     Объявляет — float dis = *ip_line++;
598     Если (C::cmp(radius, dis))
599       Вызывает qres.add(dis, j)
```

<a id="sym-1808722"></a>

## faiss::RangeSearchBlockResultHandler::~RangeSearchBlockResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 605 · function

```
faiss::RangeSearchBlockResultHandler::~RangeSearchBlockResultHandler()
```

AST · строки 605–616

```
606 Защищённый блок — try
607   Если (partial_results.size() > 0)
608     Вызывает RangeSearchPartialResult::merge(partial_results)
610   Обработчик исключения — catch ([[maybe_unused]] const faiss::FaissException& e)
612     Ветка препроцессора — #ifndef NDEBUG
613       Операция — std::cerr << e.what() << std::endl
```

<a id="sym-1808723"></a>

## faiss::dispatch_knn_ResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 627 · function

```
Consumer::T faiss::dispatch_knn_ResultHandler(size_t nx,float * vals,int64_t * ids,size_t k,MetricType metric,const IDSelector * sel,Consumer & consumer,Types...args)
```

AST · строки 627–664

```
636 Операция — #define DISPATCH_C_SEL(C, use_sel) \ if (k == 1) { \ Top1BlockResultHandler<C, use_sel> res(nx, vals, ids, sel); \ return consumer.template f<>(res, args...); \ } else if (k < distance_compute_min_k_reservoir) { \ HeapBlockResultHandler<C, use_sel> res(nx, vals, ids, k, sel); \ return consumer.template f<>(res, args...); \ } else { \ ReservoirBlockResultHandler<C, use_sel> res(nx, vals, ids, k, sel); \ return consumer.template f<>(res, args...); \ }
648 Если (is_similarity_metric(metric))
649   Операция — using C = CMin<float, int64_t>;
650   Если (sel)
651     Вызывает DISPATCH_C_SEL(C, true)
652   Иначе
653     Вызывает DISPATCH_C_SEL(C, false)
655 Иначе
656   Операция — using C = CMax<float, int64_t>;
657   Если (sel)
658     Вызывает DISPATCH_C_SEL(C, true)
659   Иначе
660     Вызывает DISPATCH_C_SEL(C, false)
663 Операция — #undef DISPATCH_C_SEL
```

<a id="sym-1808724"></a>

## faiss::dispatch_range_ResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ResultHandler.h, строка 667 · function

```
Consumer::T faiss::dispatch_range_ResultHandler(RangeSearchResult * res,float radius,MetricType metric,const IDSelector * sel,Consumer & consumer,Types...args)
```

AST · строки 667–694

```
674 Операция — #define DISPATCH_C_SEL(C, use_sel) \ RangeSearchBlockResultHandler<C, use_sel> resb(res, radius, sel); \ return consumer.template f<>(resb, args...);
678 Если (is_similarity_metric(metric))
679   Операция — using C = CMin<float, int64_t>;
680   Если (sel)
681     Вызывает DISPATCH_C_SEL(C, true)
682   Иначе
683     Вызывает DISPATCH_C_SEL(C, false)
685 Иначе
686   Операция — using C = CMax<float, int64_t>;
687   Если (sel)
688     Вызывает DISPATCH_C_SEL(C, true)
689   Иначе
690     Вызывает DISPATCH_C_SEL(C, false)
693 Операция — #undef DISPATCH_C_SEL
```

<a id="sym-1808725"></a>

## faiss::ScalarQuantizer::ScalarQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 63 · prototype

```
faiss::ScalarQuantizer::ScalarQuantizer(size_t d,QuantizerType qtype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808726"></a>

## faiss::ScalarQuantizer::ScalarQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 64 · prototype

```
faiss::ScalarQuantizer::ScalarQuantizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808727"></a>

## faiss::ScalarQuantizer::set_derived_sizes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 67 · prototype

```
void faiss::ScalarQuantizer::set_derived_sizes()
```

Комментарий исходника

```
updates internal values based on qtype and d
```

<a id="sym-1808728"></a>

## faiss::ScalarQuantizer::train

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 69 · prototype

```
void faiss::ScalarQuantizer::train(size_t n,const float * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808729"></a>

## faiss::ScalarQuantizer::compute_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 76 · prototype

```
void faiss::ScalarQuantizer::compute_codes(const float * x,uint8_t * codes,size_t n) const
```

Комментарий исходника

```
Encode a set of vectors

@param x      vectors to encode, size n * d
@param codes  output codes, size n * code_size
```

<a id="sym-1808730"></a>

## faiss::ScalarQuantizer::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 83 · prototype

```
void faiss::ScalarQuantizer::decode(const uint8_t * code,float * x,size_t n) const
```

Комментарий исходника

```
Decode a set of vectors

@param codes  codes to decode, size n * code_size
@param x      output vectors, size n * d
```

<a id="sym-1808731"></a>

## faiss::ScalarQuantizer::SQuantizer::encode_vector

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 92 · prototype

```
void faiss::ScalarQuantizer::SQuantizer::encode_vector(const float * x,uint8_t * code) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808732"></a>

## faiss::ScalarQuantizer::SQuantizer::decode_vector

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 93 · prototype

```
void faiss::ScalarQuantizer::SQuantizer::decode_vector(const uint8_t * code,float * x) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808733"></a>

## faiss::ScalarQuantizer::SQuantizer::~SQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 95 · function

```
faiss::ScalarQuantizer::SQuantizer::~SQuantizer()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1808734"></a>

## faiss::ScalarQuantizer::select_quantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 98 · prototype

```
SQuantizer * faiss::ScalarQuantizer::select_quantizer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808735"></a>

## faiss::ScalarQuantizer::SQDistanceComputer::SQDistanceComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 101 · function

```
faiss::ScalarQuantizer::SQDistanceComputer::SQDistanceComputer()
```

AST · строки 101–101

```
101 Инициализирует — : FlatCodesDistanceComputer(nullptr)
101 Пустое тело функции.
```

<a id="sym-1808736"></a>

## faiss::ScalarQuantizer::SQDistanceComputer::query_to_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 103 · prototype

```
float faiss::ScalarQuantizer::SQDistanceComputer::query_to_code(const uint8_t * code) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808737"></a>

## faiss::ScalarQuantizer::SQDistanceComputer::distance_to_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 105 · function

```
float faiss::ScalarQuantizer::SQDistanceComputer::distance_to_code(const uint8_t * code)
```

Возвращает результат query_to_code с аргументами code. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает query_to_code(code)
```

<a id="sym-1808738"></a>

## faiss::ScalarQuantizer::get_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 110 · prototype

```
SQDistanceComputer * faiss::ScalarQuantizer::get_distance_computer(MetricType metric=METRIC_L2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808739"></a>

## faiss::ScalarQuantizer::select_InvertedListScanner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ScalarQuantizer.h, строка 113 · prototype

```
InvertedListScanner * faiss::ScalarQuantizer::select_InvertedListScanner(MetricType mt,const Index * quantizer,bool store_pairs,const IDSelector * sel,bool by_residual=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808740"></a>

## faiss::ThreadedIndex::ThreadedIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 17 · function

```
faiss::ThreadedIndex::ThreadedIndex(bool threaded)
```

AST · строки 17–19

```
19 Инициализирует — : ThreadedIndex(0, threaded)
19 Пустое тело функции.
```

<a id="sym-1808741"></a>

## faiss::ThreadedIndex::ThreadedIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 22 · function

```
faiss::ThreadedIndex::ThreadedIndex(int d,bool threaded)
```

AST · строки 22–23

```
23 Инициализирует — : IndexT(d), isThreaded_(threaded)
23 Пустое тело функции.
```

<a id="sym-1808742"></a>

## faiss::ThreadedIndex::~ThreadedIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 26 · function

```
faiss::ThreadedIndex::~ThreadedIndex()
```

AST · строки 26–44

```
27 Перебор — for (auto& p : indices_)
28   Если (isThreaded_)
30     Вызывает FAISS_ASSERT((bool)p.second)
33     Вызывает p.second->stop()
34     Вызывает p.second->waitForThreadExit()
35   Иначе
37     Вызывает FAISS_ASSERT(!(bool)p.second)
40   Если (own_indices)
41     Операция — delete p.first
```

<a id="sym-1808743"></a>

## faiss::ThreadedIndex::addIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 47 · function

```
void faiss::ThreadedIndex::addIndex(IndexT * index)
```

AST · строки 47–87

```
50 Если (indices_.empty() && this->d == 0)
51   Записывает в this->d значение index->d
55 Вызывает FAISS_THROW_IF_NOT_FMT( this->d == index->d, "addIndex: dimension mismatch for " "newly added index; expecting dim %d, " "new index has dim %d", this->d, index->d)
63 Если (!indices_.empty())
64   Объявляет — auto& existing = indices_.front().first;
66   Вызывает FAISS_THROW_IF_NOT_MSG( index->metric_type == existing->metric_type, "addIndex: newly added index is " "of different metric type than old index")
72   Перебор — for (auto& p : indices_)
73     Вызывает FAISS_THROW_IF_NOT_MSG( p.first != index, "addIndex: attempting to add index " "that is already in the collection")
80 Вызывает indices_.emplace_back( std::make_pair( index, std::unique_ptr<WorkerThread>( isThreaded_ ? new WorkerThread : nullptr)))
86 Вызывает onAfterAddIndex(index)
```

<a id="sym-1808744"></a>

## faiss::ThreadedIndex::removeIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 90 · function

```
void faiss::ThreadedIndex::removeIndex(IndexT * index)
```

AST · строки 90–118

```
91 Цикл — for (auto it = indices_.begin(); it != indices_.end(); ++it)
92   Если (it->first == index)
95     Если (isThreaded_)
97       Вызывает FAISS_ASSERT((bool)it->second)
98       Вызывает it->second->stop()
99       Вызывает it->second->waitForThreadExit()
100     Иначе
102       Вызывает FAISS_ASSERT(!(bool)it->second)
105     Вызывает indices_.erase(it)
106     Вызывает onAfterRemoveIndex(index)
108     Если (own_indices)
109       Операция — delete index
112     Завершает вызов без значения
117 Вызывает FAISS_THROW_MSG("IndexReplicas::removeIndex: index not found")
```

<a id="sym-1808745"></a>

## faiss::ThreadedIndex::runOnIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 121 · function

```
void faiss::ThreadedIndex::runOnIndex(std::function<void (int,IndexT *)> f)
```

AST · строки 121–150

```
122 Если (isThreaded_)
123   Объявляет — std::vector<std::future<bool>> v;
125   Цикл — for (int i = 0; i < this->indices_.size(); ++i)
126     Объявляет — auto& p = this->indices_[i];
127     Объявляет — auto indexPtr = p.first;
128     Вызывает v.emplace_back( p.second->add([f, i, indexPtr]() { f(i, indexPtr); }))
132   Вызывает waitAndHandleFutures(v)
133 Иначе
136   Объявляет — std::vector<std::pair<int, std::exception_ptr>> exceptions;
138   Цикл — for (int i = 0; i < this->indices_.size(); ++i)
139     Объявляет — auto& p = this->indices_[i];
140     Защищённый блок — try
141       Вызывает f(i, p.first)
142       Обработчик исключения — catch (...)
143         Вызывает exceptions.emplace_back( std::make_pair(i, std::current_exception()))
148   Вызывает handleExceptions(exceptions)
```

<a id="sym-1808746"></a>

## faiss::ThreadedIndex::runOnIndex::__anonb4ddb04d0102

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 129 · function

```
faiss::ThreadedIndex::runOnIndex::__anonb4ddb04d0102()
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [f, i, indexPtr]
129 Вызывает f(i, indexPtr)
```

<a id="sym-1808747"></a>

## faiss::ThreadedIndex::runOnIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 153 · function

```
void faiss::ThreadedIndex::runOnIndex(std::function<void (int,const IndexT *)> f) const
```

AST · строки 153–157

```
155 Вызывает const_cast<ThreadedIndex<IndexT>*>(this)->runOnIndex( [f](int i, IndexT* idx) { f(i, idx); })
```

<a id="sym-1808748"></a>

## faiss::ThreadedIndex::runOnIndex::__anonb4ddb04d0202

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 156 · function

```
faiss::ThreadedIndex::runOnIndex::__anonb4ddb04d0202(int i, IndexT* idx)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [f]
156 Вызывает f(i, idx)
```

<a id="sym-1808749"></a>

## faiss::ThreadedIndex::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 160 · function

```
void faiss::ThreadedIndex::reset()
```

AST · строки 160–164

```
161 Вызывает runOnIndex([](int, IndexT* index) { index->reset(); })
162 Записывает в this->ntotal значение 0
163 Записывает в this->is_trained значение false
```

<a id="sym-1808750"></a>

## faiss::ThreadedIndex::reset::__anonb4ddb04d0302

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 161 · function

```
faiss::ThreadedIndex::reset::__anonb4ddb04d0302(int, IndexT* index)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — []
161 Вызывает index->reset()
```

<a id="sym-1808751"></a>

## faiss::ThreadedIndex::onAfterAddIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 167 · function

```
void faiss::ThreadedIndex::onAfterAddIndex(IndexT * index)
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-1808752"></a>

## faiss::ThreadedIndex::onAfterRemoveIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 170 · function

```
void faiss::ThreadedIndex::onAfterRemoveIndex(IndexT * index)
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1808753"></a>

## faiss::ThreadedIndex::waitAndHandleFutures

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex-inl.h, строка 173 · function

```
void faiss::ThreadedIndex::waitAndHandleFutures(std::vector<std::future<bool>> & v)
```

AST · строки 173–191

```
177 Объявляет — std::vector<std::pair<int, std::exception_ptr>> exceptions;
179 Цикл — for (int i = 0; i < v.size(); ++i)
180   Объявляет — auto& fut = v[i];
182   Защищённый блок — try
183     Вызывает fut.get()
184     Обработчик исключения — catch (...)
185       Вызывает exceptions.emplace_back( std::make_pair(i, std::current_exception()))
190 Вызывает handleExceptions(exceptions)
```

<a id="sym-1808754"></a>

## faiss::ThreadedIndex::ThreadedIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 23 · prototype

```
faiss::ThreadedIndex::ThreadedIndex(bool threaded)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808740)

<a id="sym-1808755"></a>

## faiss::ThreadedIndex::ThreadedIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 24 · prototype

```
faiss::ThreadedIndex::ThreadedIndex(int d,bool threaded)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808741)

<a id="sym-1808756"></a>

## faiss::ThreadedIndex::addIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 32 · prototype

```
void faiss::ThreadedIndex::addIndex(IndexT * index)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808743)

Комментарий исходника

```
override an index that is managed by ourselves.
WARNING: once an index is added, it becomes unsafe to touch it from any
other thread than that on which is managing it, until we are shut
down. Use runOnIndex to perform work on it instead.
```

<a id="sym-1808757"></a>

## faiss::ThreadedIndex::removeIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 37 · prototype

```
void faiss::ThreadedIndex::removeIndex(IndexT * index)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808744)

Комментарий исходника

```
Remove an index that is managed by ourselves.
This will flush all pending work on that index, and then shut
down its managing thread, and will remove the index.
```

<a id="sym-1808758"></a>

## faiss::ThreadedIndex::runOnIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 42 · prototype

```
void faiss::ThreadedIndex::runOnIndex(std::function<void (int,IndexT *)> f)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808745)

Комментарий исходника

```
Run a function on all indices, in the thread that the index is
managed in.
Function arguments are (index in collection, index pointer)
```

<a id="sym-1808759"></a>

## faiss::ThreadedIndex::runOnIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 43 · prototype

```
void faiss::ThreadedIndex::runOnIndex(std::function<void (int,const IndexT *)> f) const
```

[Разбор связанной реализации](symbols-1809.md#sym-1808747)

<a id="sym-1808760"></a>

## faiss::ThreadedIndex::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 47 · prototype

```
void faiss::ThreadedIndex::reset()
```

[Разбор связанной реализации](symbols-1809.md#sym-1808749)

Комментарий исходника

```
faiss::Index API
All indices receive the same call
```

<a id="sym-1808761"></a>

## faiss::ThreadedIndex::count

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 50 · function

```
int faiss::ThreadedIndex::count() const
```

Возвращает результат indices_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает indices_.size()
```

<a id="sym-1808762"></a>

## faiss::ThreadedIndex::at

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 55 · function

```
IndexT * faiss::ThreadedIndex::at(size_t i)
```

AST · строки 55–57

```
56 Возвращает indices_[i].first
```

<a id="sym-1808763"></a>

## faiss::ThreadedIndex::at

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 60 · function

```
const IndexT * faiss::ThreadedIndex::at(size_t i) const
```

AST · строки 60–62

```
61 Возвращает indices_[i].first
```

<a id="sym-1808764"></a>

## faiss::ThreadedIndex::onAfterAddIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 69 · prototype

```
void faiss::ThreadedIndex::onAfterAddIndex(IndexT * index)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808751)

Комментарий исходника

```
Called just after an index is added
```

<a id="sym-1808765"></a>

## faiss::ThreadedIndex::onAfterRemoveIndex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 72 · prototype

```
void faiss::ThreadedIndex::onAfterRemoveIndex(IndexT * index)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808752)

Комментарий исходника

```
Called just after an index is removed
```

<a id="sym-1808766"></a>

## faiss::ThreadedIndex::waitAndHandleFutures

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/ThreadedIndex.h, строка 75 · prototype

```
void faiss::ThreadedIndex::waitAndHandleFutures(std::vector<std::future<bool>> & v)
```

[Разбор связанной реализации](symbols-1809.md#sym-1808753)

<a id="sym-1808767"></a>

## __anon9d6525ab0111::horizontal_sum

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx2.h, строка 26 · function

```
float __anon9d6525ab0111::horizontal_sum(const __m128 v)
```

AST · строки 26–32

```
27 Объявляет — const __m128 v0 = _mm_shuffle_ps(v, v, _MM_SHUFFLE(0, 0, 3, 2));
28 Объявляет — const __m128 v1 = _mm_add_ps(v, v0);
29 Объявляет — __m128 v2 = _mm_shuffle_ps(v1, v1, _MM_SHUFFLE(0, 0, 0, 1));
30 Объявляет — const __m128 v3 = _mm_add_ps(v1, v2);
31 Возвращает _mm_cvtss_f32(v3)
```

<a id="sym-1808768"></a>

## __anon9d6525ab0111::horizontal_sum

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx2.h, строка 35 · function

```
float __anon9d6525ab0111::horizontal_sum(const __m256 v)
```

AST · строки 35–39

```
36 Объявляет — const __m128 v0 = _mm_add_ps(_mm256_castps256_ps128(v), _mm256_extractf128_ps(v, 1));
38 Возвращает horizontal_sum(v0)
```

<a id="sym-1808769"></a>

## __anon9d6525ab0111::distance_single_code_avx2_pqdecoder8_m4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx2.h, строка 42 · function

```
float __anon9d6525ab0111::distance_single_code_avx2_pqdecoder8_m4(const float * sim_table,const uint8_t * code)
```

AST · строки 42–79

```
46 Объявляет — float result = 0;
48 Объявляет — const float* tab = sim_table;
49 Объявляет — constexpr size_t ksub = 1 << 8;
51 Объявляет — const __m128i vksub = _mm_set1_epi32(ksub);
52 Объявляет — __m128i offsets_0 = _mm_setr_epi32(0, 1, 2, 3);
53 Записывает в offsets_0 значение _mm_mullo_epi32(offsets_0, vksub)
56 Объявляет — __m128 partialSum;
59 Объявляет — const __m128i mm1 = _mm_cvtsi32_si128(*((const int32_t*)code));
63 Объявляет — const __m128i idx1 = _mm_cvtepu8_epi32(mm1);
66 Объявляет — const __m128i indices_to_read_from = _mm_add_epi32(idx1, offsets_0);
69 Объявляет — __m128 collected = _mm_i32gather_ps(tab, indices_to_read_from, sizeof(float));
73 Записывает в partialSum значение collected
77 Записывает в result значение horizontal_sum(partialSum)
78 Возвращает result
```

<a id="sym-1808770"></a>

## __anon9d6525ab0111::distance_single_code_avx2_pqdecoder8_m8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx2.h, строка 82 · function

```
float __anon9d6525ab0111::distance_single_code_avx2_pqdecoder8_m8(const float * sim_table,const uint8_t * code)
```

AST · строки 82–119

```
86 Объявляет — float result = 0;
88 Объявляет — const float* tab = sim_table;
89 Объявляет — constexpr size_t ksub = 1 << 8;
91 Объявляет — const __m256i vksub = _mm256_set1_epi32(ksub);
92 Объявляет — __m256i offsets_0 = _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7);
93 Записывает в offsets_0 значение _mm256_mullo_epi32(offsets_0, vksub)
96 Объявляет — __m256 partialSum;
99 Объявляет — const __m128i mm1 = _mm_loadu_si64((const __m128i_u*)code);
103 Объявляет — const __m256i idx1 = _mm256_cvtepu8_epi32(mm1);
106 Объявляет — const __m256i indices_to_read_from = _mm256_add_epi32(idx1, offsets_0);
109 Объявляет — __m256 collected = _mm256_i32gather_ps(tab, indices_to_read_from, sizeof(float));
113 Записывает в partialSum значение collected
117 Записывает в result значение horizontal_sum(partialSum)
118 Возвращает result
```

<a id="sym-1808771"></a>

## __anon9d6525ab0111::distance_four_codes_avx2_pqdecoder8_m4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx2.h, строка 122 · function

```
void __anon9d6525ab0111::distance_four_codes_avx2_pqdecoder8_m4(const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 122–176

```
135 Объявляет — constexpr intptr_t N = 4;
137 Объявляет — const float* tab = sim_table;
138 Объявляет — constexpr size_t ksub = 1 << 8;
141 Объявляет — const __m128i vksub = _mm_set1_epi32(ksub);
142 Объявляет — __m128i offsets_0 = _mm_setr_epi32(0, 1, 2, 3);
143 Записывает в offsets_0 значение _mm_mullo_epi32(offsets_0, vksub)
146 Объявляет — __m128 partialSums[N];
149 Объявляет — __m128i mm1[N];
150 Записывает в mm1[0] значение _mm_cvtsi32_si128(*((const int32_t*)code0))
151 Записывает в mm1[1] значение _mm_cvtsi32_si128(*((const int32_t*)code1))
152 Записывает в mm1[2] значение _mm_cvtsi32_si128(*((const int32_t*)code2))
153 Записывает в mm1[3] значение _mm_cvtsi32_si128(*((const int32_t*)code3))
155 Цикл — for (intptr_t j = 0; j < N; j++)
158   Объявляет — const __m128i idx1 = _mm_cvtepu8_epi32(mm1[j]);
161   Объявляет — const __m128i indices_to_read_from = _mm_add_epi32(idx1, offsets_0);
164   Объявляет — __m128 collected = _mm_i32gather_ps(tab, indices_to_read_from, sizeof(float));
168   Записывает в partialSums[j] значение collected
172 Записывает в result0 значение horizontal_sum(partialSums[0])
173 Записывает в result1 значение horizontal_sum(partialSums[1])
174 Записывает в result2 значение horizontal_sum(partialSums[2])
175 Записывает в result3 значение horizontal_sum(partialSums[3])
```

<a id="sym-1808772"></a>

## __anon9d6525ab0111::distance_four_codes_avx2_pqdecoder8_m8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx2.h, строка 179 · function

```
void __anon9d6525ab0111::distance_four_codes_avx2_pqdecoder8_m8(const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 179–233

```
192 Объявляет — constexpr intptr_t N = 4;
194 Объявляет — const float* tab = sim_table;
195 Объявляет — constexpr size_t ksub = 1 << 8;
198 Объявляет — const __m256i vksub = _mm256_set1_epi32(ksub);
199 Объявляет — __m256i offsets_0 = _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7);
200 Записывает в offsets_0 значение _mm256_mullo_epi32(offsets_0, vksub)
203 Объявляет — __m256 partialSums[N];
206 Объявляет — __m128i mm1[N];
207 Записывает в mm1[0] значение _mm_loadu_si64((const __m128i_u*)code0)
208 Записывает в mm1[1] значение _mm_loadu_si64((const __m128i_u*)code1)
209 Записывает в mm1[2] значение _mm_loadu_si64((const __m128i_u*)code2)
210 Записывает в mm1[3] значение _mm_loadu_si64((const __m128i_u*)code3)
212 Цикл — for (intptr_t j = 0; j < N; j++)
215   Объявляет — const __m256i idx1 = _mm256_cvtepu8_epi32(mm1[j]);
218   Объявляет — const __m256i indices_to_read_from = _mm256_add_epi32(idx1, offsets_0);
221   Объявляет — __m256 collected = _mm256_i32gather_ps(tab, indices_to_read_from, sizeof(float));
225   Записывает в partialSums[j] значение collected
229 Записывает в result0 значение horizontal_sum(partialSums[0])
230 Записывает в result1 значение horizontal_sum(partialSums[1])
231 Записывает в result2 значение horizontal_sum(partialSums[2])
232 Записывает в result3 значение horizontal_sum(partialSums[3])
```

<a id="sym-1808773"></a>

## faiss::distance_single_code_avx2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx2.h, строка 241 · function

```
std::enable_if<!std::is_same<PQDecoderT,PQDecoder8>::value,float>::type faiss::distance_single_code_avx2(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * code)
```

AST · строки 241–251

```
250 Возвращает distance_single_code_generic<PQDecoderT>(M, nbits, sim_table, code)
```

<a id="sym-1808774"></a>

## faiss::distance_single_code_avx2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx2.h, строка 255 · function

```
std::enable_if<std::is_same<PQDecoderT,PQDecoder8>::value,float>::type faiss::distance_single_code_avx2(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * code)
```

AST · строки 255–347

```
263 Если (M == 4)
264   Возвращает distance_single_code_avx2_pqdecoder8_m4(sim_table, code)
266 Если (M == 8)
267   Возвращает distance_single_code_avx2_pqdecoder8_m8(sim_table, code)
270 Объявляет — float result = 0;
271 Объявляет — constexpr size_t ksub = 1 << 8;
273 Объявляет — size_t m = 0;
274 Объявляет — const size_t pqM16 = M / 16;
276 Объявляет — const float* tab = sim_table;
278 Если (pqM16 > 0)
281   Объявляет — const __m256i vksub = _mm256_set1_epi32(ksub);
282   Объявляет — __m256i offsets_0 = _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7);
283   Записывает в offsets_0 значение _mm256_mullo_epi32(offsets_0, vksub)
286   Объявляет — __m256 partialSum = _mm256_setzero_ps();
289   Цикл — for (m = 0; m < pqM16 * 16; m += 16)
291     Объявляет — const __m128i mm1 = _mm_loadu_si128((const __m128i_u*)(code + m));
295     Объявляет — const __m256i idx1 = _mm256_cvtepu8_epi32(mm1);
298     Объявляет — const __m256i indices_to_read_from = _mm256_add_epi32(idx1, offsets_0);
302     Объявляет — __m256 collected = _mm256_i32gather_ps( tab, indices_to_read_from, sizeof(float));
304     Обновляет tab операцией += с ksub * 8
307     Записывает в partialSum значение _mm256_add_ps(partialSum, collected)
311     Объявляет — const __m128i mm2 = _mm_unpackhi_epi64(mm1, _mm_setzero_si128());
315     Объявляет — const __m256i idx1 = _mm256_cvtepu8_epi32(mm2);
318     Объявляет — const __m256i indices_to_read_from = _mm256_add_epi32(idx1, offsets_0);
322     Объявляет — __m256 collected = _mm256_i32gather_ps( tab, indices_to_read_from, sizeof(float));
324     Обновляет tab операцией += с ksub * 8
327     Записывает в partialSum значение _mm256_add_ps(partialSum, collected)
332   Обновляет result операцией += с horizontal_sum(partialSum)
336 Если (m < M)
338   Объявляет — PQDecoder8 decoder(code + m, nbits);
340   Цикл — for (; m < M; m++)
341     Обновляет result операцией += с tab[decoder.decode()]
342     Обновляет tab операцией += с ksub
346 Возвращает result
```

<a id="sym-1808775"></a>

## faiss::distance_four_codes_avx2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx2.h, строка 352 · function

```
std::enable_if<!std::is_same<PQDecoderT,PQDecoder8>::value,void>::type faiss::distance_four_codes_avx2(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 352–381

```
369 Вызывает distance_four_codes_generic<PQDecoderT>( M, nbits, sim_table, code0, code1, code2, code3, result0, result1, result2, result3)
```

<a id="sym-1808776"></a>

## faiss::distance_four_codes_avx2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx2.h, строка 386 · function

```
std::enable_if<std::is_same<PQDecoderT,PQDecoder8>::value,void>::type faiss::distance_four_codes_avx2(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 386–530

```
403 Если (M == 4)
404   Вызывает distance_four_codes_avx2_pqdecoder8_m4( sim_table, code0, code1, code2, code3, result0, result1, result2, result3)
414   Завершает вызов без значения
416 Если (M == 8)
417   Вызывает distance_four_codes_avx2_pqdecoder8_m8( sim_table, code0, code1, code2, code3, result0, result1, result2, result3)
427   Завершает вызов без значения
430 Записывает в result0 значение 0
431 Записывает в result1 значение 0
432 Записывает в result2 значение 0
433 Записывает в result3 значение 0
434 Объявляет — constexpr size_t ksub = 1 << 8;
436 Объявляет — size_t m = 0;
437 Объявляет — const size_t pqM16 = M / 16;
439 Объявляет — constexpr intptr_t N = 4;
441 Объявляет — const float* tab = sim_table;
443 Если (pqM16 > 0)
445   Объявляет — const __m256i vksub = _mm256_set1_epi32(ksub);
446   Объявляет — __m256i offsets_0 = _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7);
447   Записывает в offsets_0 значение _mm256_mullo_epi32(offsets_0, vksub)
450   Объявляет — __m256 partialSums[N];
451   Цикл — for (intptr_t j = 0; j < N; j++)
452     Записывает в partialSums[j] значение _mm256_setzero_ps()
456   Цикл — for (m = 0; m < pqM16 * 16; m += 16)
458     Объявляет — __m128i mm1[N];
459     Записывает в mm1[0] значение _mm_loadu_si128((const __m128i_u*)(code0 + m))
460     Записывает в mm1[1] значение _mm_loadu_si128((const __m128i_u*)(code1 + m))
461     Записывает в mm1[2] значение _mm_loadu_si128((const __m128i_u*)(code2 + m))
462     Записывает в mm1[3] значение _mm_loadu_si128((const __m128i_u*)(code3 + m))
465     Цикл — for (intptr_t j = 0; j < N; j++)
468       Объявляет — const __m256i idx1 = _mm256_cvtepu8_epi32(mm1[j]);
471       Объявляет — const __m256i indices_to_read_from = _mm256_add_epi32(idx1, offsets_0);
475       Объявляет — __m256 collected = _mm256_i32gather_ps( tab, indices_to_read_from, sizeof(float));
479       Записывает в partialSums[j] значение _mm256_add_ps(partialSums[j], collected)
481     Обновляет tab операцией += с ksub * 8
484     Цикл — for (intptr_t j = 0; j < N; j++)
486       Объявляет — const __m128i mm2 = _mm_unpackhi_epi64(mm1[j], _mm_setzero_si128());
491       Объявляет — const __m256i idx1 = _mm256_cvtepu8_epi32(mm2);
494       Объявляет — const __m256i indices_to_read_from = _mm256_add_epi32(idx1, offsets_0);
498       Объявляет — __m256 collected = _mm256_i32gather_ps( tab, indices_to_read_from, sizeof(float));
502       Записывает в partialSums[j] значение _mm256_add_ps(partialSums[j], collected)
505     Обновляет tab операцией += с ksub * 8
509   Обновляет result0 операцией += с horizontal_sum(partialSums[0])
510   Обновляет result1 операцией += с horizontal_sum(partialSums[1])
511   Обновляет result2 операцией += с horizontal_sum(partialSums[2])
512   Обновляет result3 операцией += с horizontal_sum(partialSums[3])
516 Если (m < M)
518   Объявляет — PQDecoder8 decoder0(code0 + m, nbits);
519   Объявляет — PQDecoder8 decoder1(code1 + m, nbits);
520   Объявляет — PQDecoder8 decoder2(code2 + m, nbits);
521   Объявляет — PQDecoder8 decoder3(code3 + m, nbits);
522   Цикл — for (; m < M; m++)
523     Обновляет result0 операцией += с tab[decoder0.decode()]
524     Обновляет result1 операцией += с tab[decoder1.decode()]
525     Обновляет result2 операцией += с tab[decoder2.decode()]
526     Обновляет result3 операцией += с tab[decoder3.decode()]
527     Обновляет tab операцией += с ksub
```

<a id="sym-1808777"></a>

## faiss::distance_single_code_avx512

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx512.h, строка 29 · function

```
std::enable_if<!std::is_same<PQDecoderT,PQDecoder8>::value,float>::type faiss::distance_single_code_avx512(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * code)
```

AST · строки 29–39

```
38 Возвращает distance_single_code_generic<PQDecoderT>(M, nbits, sim_table, code)
```

<a id="sym-1808778"></a>

## faiss::distance_single_code_avx512

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx512.h, строка 43 · function

```
std::enable_if<std::is_same<PQDecoderT,PQDecoder8>::value,float>::type faiss::distance_single_code_avx512(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * code0)
```

AST · строки 43–113

```
51 Объявляет — float result0 = 0;
52 Объявляет — constexpr size_t ksub = 1 << 8;
54 Объявляет — size_t m = 0;
55 Объявляет — const size_t pqM16 = M / 16;
57 Объявляет — constexpr intptr_t N = 1;
59 Объявляет — const float* tab = sim_table;
61 Если (pqM16 > 0)
63   Объявляет — const __m512i vksub = _mm512_set1_epi32(ksub);
64   Объявляет — __m512i offsets_0 = _mm512_setr_epi32( 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
66   Записывает в offsets_0 значение _mm512_mullo_epi32(offsets_0, vksub)
69   Объявляет — __m512 partialSums[N];
70   Цикл — for (intptr_t j = 0; j < N; j++)
71     Записывает в partialSums[j] значение _mm512_setzero_ps()
75   Цикл — for (m = 0; m < pqM16 * 16; m += 16)
77     Объявляет — __m128i mm1[N];
78     Записывает в mm1[0] значение _mm_loadu_si128((const __m128i_u*)(code0 + m))
81     Цикл — for (intptr_t j = 0; j < N; j++)
82       Объявляет — const __m512i idx1 = _mm512_cvtepu8_epi32(mm1[j]);
85       Объявляет — const __m512i indices_to_read_from = _mm512_add_epi32(idx1, offsets_0);
89       Объявляет — __m512 collected = _mm512_i32gather_ps( indices_to_read_from, tab, sizeof(float));
93       Записывает в partialSums[j] значение _mm512_add_ps(partialSums[j], collected)
95     Обновляет tab операцией += с ksub * 16
99   Обновляет result0 операцией += с _mm512_reduce_add_ps(partialSums[0])
103 Если (m < M)
105   Объявляет — PQDecoder8 decoder0(code0 + m, nbits);
106   Цикл — for (; m < M; m++)
107     Обновляет result0 операцией += с tab[decoder0.decode()]
108     Обновляет tab операцией += с ksub
112 Возвращает result0
```

<a id="sym-1808779"></a>

## faiss::distance_four_codes_avx512

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx512.h, строка 118 · function

```
std::enable_if<!std::is_same<PQDecoderT,PQDecoder8>::value,void>::type faiss::distance_four_codes_avx512(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 118–147

```
135 Вызывает distance_four_codes_generic<PQDecoderT>( M, nbits, sim_table, code0, code1, code2, code3, result0, result1, result2, result3)
```

<a id="sym-1808780"></a>

## faiss::distance_four_codes_avx512

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-avx512.h, строка 152 · function

```
std::enable_if<std::is_same<PQDecoderT,PQDecoder8>::value,void>::type faiss::distance_four_codes_avx512(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 152–244

```
169 Записывает в result0 значение 0
170 Записывает в result1 значение 0
171 Записывает в result2 значение 0
172 Записывает в result3 значение 0
173 Объявляет — constexpr size_t ksub = 1 << 8;
175 Объявляет — size_t m = 0;
176 Объявляет — const size_t pqM16 = M / 16;
178 Объявляет — constexpr intptr_t N = 4;
180 Объявляет — const float* tab = sim_table;
182 Если (pqM16 > 0)
184   Объявляет — const __m512i vksub = _mm512_set1_epi32(ksub);
185   Объявляет — __m512i offsets_0 = _mm512_setr_epi32( 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
187   Записывает в offsets_0 значение _mm512_mullo_epi32(offsets_0, vksub)
190   Объявляет — __m512 partialSums[N];
191   Цикл — for (intptr_t j = 0; j < N; j++)
192     Записывает в partialSums[j] значение _mm512_setzero_ps()
196   Цикл — for (m = 0; m < pqM16 * 16; m += 16)
198     Объявляет — __m128i mm1[N];
199     Записывает в mm1[0] значение _mm_loadu_si128((const __m128i_u*)(code0 + m))
200     Записывает в mm1[1] значение _mm_loadu_si128((const __m128i_u*)(code1 + m))
201     Записывает в mm1[2] значение _mm_loadu_si128((const __m128i_u*)(code2 + m))
202     Записывает в mm1[3] значение _mm_loadu_si128((const __m128i_u*)(code3 + m))
205     Цикл — for (intptr_t j = 0; j < N; j++)
206       Объявляет — const __m512i idx1 = _mm512_cvtepu8_epi32(mm1[j]);
209       Объявляет — const __m512i indices_to_read_from = _mm512_add_epi32(idx1, offsets_0);
213       Объявляет — __m512 collected = _mm512_i32gather_ps( indices_to_read_from, tab, sizeof(float));
217       Записывает в partialSums[j] значение _mm512_add_ps(partialSums[j], collected)
219     Обновляет tab операцией += с ksub * 16
223   Обновляет result0 операцией += с _mm512_reduce_add_ps(partialSums[0])
224   Обновляет result1 операцией += с _mm512_reduce_add_ps(partialSums[1])
225   Обновляет result2 операцией += с _mm512_reduce_add_ps(partialSums[2])
226   Обновляет result3 операцией += с _mm512_reduce_add_ps(partialSums[3])
230 Если (m < M)
232   Объявляет — PQDecoder8 decoder0(code0 + m, nbits);
233   Объявляет — PQDecoder8 decoder1(code1 + m, nbits);
234   Объявляет — PQDecoder8 decoder2(code2 + m, nbits);
235   Объявляет — PQDecoder8 decoder3(code3 + m, nbits);
236   Цикл — for (; m < M; m++)
237     Обновляет result0 операцией += с tab[decoder0.decode()]
238     Обновляет result1 операцией += с tab[decoder1.decode()]
239     Обновляет result2 операцией += с tab[decoder2.decode()]
240     Обновляет result3 операцией += с tab[decoder3.decode()]
241     Обновляет tab операцией += с ksub
```

<a id="sym-1808781"></a>

## faiss::distance_single_code_generic

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-generic.h, строка 17 · function

```
float faiss::distance_single_code_generic(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * code)
```

AST · строки 17–38

```
26 Объявляет — PQDecoderT decoder(code, nbits);
27 Объявляет — const size_t ksub = 1 << nbits;
29 Объявляет — const float* tab = sim_table;
30 Объявляет — float result = 0;
32 Цикл — for (size_t m = 0; m < M; m++)
33   Обновляет result операцией += с tab[decoder.decode()]
34   Обновляет tab операцией += с ksub
37 Возвращает result
```

<a id="sym-1808782"></a>

## faiss::distance_four_codes_generic

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-generic.h, строка 43 · function

```
void faiss::distance_four_codes_generic(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 43–79

```
60 Объявляет — PQDecoderT decoder0(code0, nbits);
61 Объявляет — PQDecoderT decoder1(code1, nbits);
62 Объявляет — PQDecoderT decoder2(code2, nbits);
63 Объявляет — PQDecoderT decoder3(code3, nbits);
64 Объявляет — const size_t ksub = 1 << nbits;
66 Объявляет — const float* tab = sim_table;
67 Записывает в result0 значение 0
68 Записывает в result1 значение 0
69 Записывает в result2 значение 0
70 Записывает в result3 значение 0
72 Цикл — for (size_t m = 0; m < M; m++)
73   Обновляет result0 операцией += с tab[decoder0.decode()]
74   Обновляет result1 операцией += с tab[decoder1.decode()]
75   Обновляет result2 операцией += с tab[decoder2.decode()]
76   Обновляет result3 операцией += с tab[decoder3.decode()]
77   Обновляет tab операцией += с ksub
```

<a id="sym-1808783"></a>

## faiss::distance_single_code_sve

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-sve.h, строка 23 · function

```
std::enable_if_t<!std::is_same_v<PQDecoderT,PQDecoder8>,float> faiss::distance_single_code_sve(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * code)
```

AST · строки 23–33

```
32 Возвращает distance_single_code_generic<PQDecoderT>(M, nbits, sim_table, code)
```

<a id="sym-1808784"></a>

## faiss::distance_codes_kernel

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-sve.h, строка 35 · function

```
void faiss::distance_codes_kernel(svbool_t pg,svuint32_t idx1,svuint32_t offsets_0,const float * tab,svfloat32_t & partialSum)
```

AST · строки 35–50

```
42 Объявляет — const auto indices_to_read_from = svadd_u32_x(pg, idx1, offsets_0);
45 Объявляет — const auto collected = svld1_gather_u32index_f32(pg, tab, indices_to_read_from);
49 Записывает в partialSum значение svadd_f32_m(pg, partialSum, collected)
```

<a id="sym-1808785"></a>

## faiss::distance_single_code_sve_for_small_m

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-sve.h, строка 52 · function

```
float faiss::distance_single_code_sve_for_small_m(const size_t M,const float * sim_table,const uint8_t * __restrict code)
```

AST · строки 52–72

```
59 Объявляет — constexpr size_t nbits = 8u;
61 Объявляет — const size_t ksub = 1 << nbits;
63 Объявляет — const auto offsets_0 = svindex_u32(0, static_cast<uint32_t>(ksub));
66 Объявляет — const auto pg = svwhilelt_b32_u64(0, M);
68 Объявляет — auto mm1 = svld1ub_u32(pg, code);
69 Записывает в mm1 значение svadd_u32_x(pg, mm1, offsets_0)
70 Объявляет — const auto collected0 = svld1_gather_u32index_f32(pg, sim_table, mm1);
71 Возвращает svaddv_f32(pg, collected0)
```

<a id="sym-1808786"></a>

## faiss::distance_single_code_sve

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-sve.h, строка 75 · function

```
std::enable_if_t<std::is_same_v<PQDecoderT,PQDecoder8>,float> faiss::distance_single_code_sve(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * code)
```

AST · строки 75–165

```
83 Если (M <= svcntw())
84   Возвращает distance_single_code_sve_for_small_m(M, sim_table, code)
86 Объявляет — const float* tab = sim_table;
88 Объявляет — const size_t ksub = 1 << nbits;
90 Объявляет — const auto offsets_0 = svindex_u32(0, static_cast<uint32_t>(ksub));
93 Объявляет — auto partialSum = svdup_n_f32(0.f);
95 Объявляет — const auto lanes = svcntb();
96 Объявляет — const auto quad_lanes = lanes / 4;
99 Цикл — for (std::size_t m = 0; m < M;)
100   Объявляет — const auto pg = svwhilelt_b8_u64(m, M);
102   Объявляет — const auto mm1 = svld1_u8(pg, code + m);
104   Объявляет — const auto mm1lo = svunpklo_u16(mm1);
105   Объявляет — const auto pglo = svunpklo_b(pg);
109   Объявляет — const auto idx1 = svunpklo_u32(mm1lo);
110   Объявляет — const auto pglolo = svunpklo_b(pglo);
112   Вызывает distance_codes_kernel(pglolo, idx1, offsets_0, tab, partialSum)
113   Обновляет tab операцией += с ksub * quad_lanes
116   Обновляет m операцией += с quad_lanes
117   Если (m >= M)
118     Выходит из ближайшего цикла или switch — break;
122   Объявляет — const auto idx1 = svunpkhi_u32(mm1lo);
123   Объявляет — const auto pglohi = svunpkhi_b(pglo);
125   Вызывает distance_codes_kernel(pglohi, idx1, offsets_0, tab, partialSum)
126   Обновляет tab операцией += с ksub * quad_lanes
129   Обновляет m операцией += с quad_lanes
130   Если (m >= M)
131     Выходит из ближайшего цикла или switch — break;
135   Объявляет — const auto mm1hi = svunpkhi_u16(mm1);
136   Объявляет — const auto pghi = svunpkhi_b(pg);
140   Объявляет — const auto idx1 = svunpklo_u32(mm1hi);
141   Объявляет — const auto pghilo = svunpklo_b(pghi);
143   Вызывает distance_codes_kernel(pghilo, idx1, offsets_0, tab, partialSum)
144   Обновляет tab операцией += с ksub * quad_lanes
147   Обновляет m операцией += с quad_lanes
148   Если (m >= M)
149     Выходит из ближайшего цикла или switch — break;
153   Объявляет — const auto idx1 = svunpkhi_u32(mm1hi);
154   Объявляет — const auto pghihi = svunpkhi_b(pghi);
156   Вызывает distance_codes_kernel(pghihi, idx1, offsets_0, tab, partialSum)
157   Обновляет tab операцией += с ksub * quad_lanes
160   Обновляет m операцией += с quad_lanes
164 Возвращает svaddv_f32(svptrue_b32(), partialSum)
```

<a id="sym-1808787"></a>

## faiss::distance_four_codes_sve

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-sve.h, строка 169 · function

```
std::enable_if_t<!std::is_same_v<PQDecoderT,PQDecoder8>,void> faiss::distance_four_codes_sve(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 169–198

```
186 Вызывает distance_four_codes_generic<PQDecoderT>( M, nbits, sim_table, code0, code1, code2, code3, result0, result1, result2, result3)
```

<a id="sym-1808788"></a>

## faiss::distance_four_codes_sve_for_small_m

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-sve.h, строка 200 · function

```
void faiss::distance_four_codes_sve_for_small_m(const size_t M,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 200–240

```
215 Объявляет — constexpr size_t nbits = 8u;
217 Объявляет — const size_t ksub = 1 << nbits;
219 Объявляет — const auto offsets_0 = svindex_u32(0, static_cast<uint32_t>(ksub));
222 Объявляет — const auto pg = svwhilelt_b32_u64(0, M);
224 Объявляет — auto mm10 = svld1ub_u32(pg, code0);
225 Объявляет — auto mm11 = svld1ub_u32(pg, code1);
226 Объявляет — auto mm12 = svld1ub_u32(pg, code2);
227 Объявляет — auto mm13 = svld1ub_u32(pg, code3);
228 Записывает в mm10 значение svadd_u32_x(pg, mm10, offsets_0)
229 Записывает в mm11 значение svadd_u32_x(pg, mm11, offsets_0)
230 Записывает в mm12 значение svadd_u32_x(pg, mm12, offsets_0)
231 Записывает в mm13 значение svadd_u32_x(pg, mm13, offsets_0)
232 Объявляет — const auto collected0 = svld1_gather_u32index_f32(pg, sim_table, mm10);
233 Объявляет — const auto collected1 = svld1_gather_u32index_f32(pg, sim_table, mm11);
234 Объявляет — const auto collected2 = svld1_gather_u32index_f32(pg, sim_table, mm12);
235 Объявляет — const auto collected3 = svld1_gather_u32index_f32(pg, sim_table, mm13);
236 Записывает в result0 значение svaddv_f32(pg, collected0)
237 Записывает в result1 значение svaddv_f32(pg, collected1)
238 Записывает в result2 значение svaddv_f32(pg, collected2)
239 Записывает в result3 значение svaddv_f32(pg, collected3)
```

<a id="sym-1808789"></a>

## faiss::distance_four_codes_sve

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance-sve.h, строка 245 · function

```
std::enable_if_t<std::is_same_v<PQDecoderT,PQDecoder8>,void> faiss::distance_four_codes_sve(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 245–435

```
262 Если (M <= svcntw())
263   Вызывает distance_four_codes_sve_for_small_m( M, sim_table, code0, code1, code2, code3, result0, result1, result2, result3)
274   Завершает вызов без значения
277 Объявляет — const float* tab = sim_table;
279 Объявляет — const size_t ksub = 1 << nbits;
281 Объявляет — const auto offsets_0 = svindex_u32(0, static_cast<uint32_t>(ksub));
284 Объявляет — auto partialSum0 = svdup_n_f32(0.f);
285 Объявляет — auto partialSum1 = svdup_n_f32(0.f);
286 Объявляет — auto partialSum2 = svdup_n_f32(0.f);
287 Объявляет — auto partialSum3 = svdup_n_f32(0.f);
289 Объявляет — const auto lanes = svcntb();
290 Объявляет — const auto quad_lanes = lanes / 4;
293 Цикл — for (std::size_t m = 0; m < M;)
294   Объявляет — const auto pg = svwhilelt_b8_u64(m, M);
296   Объявляет — const auto mm10 = svld1_u8(pg, code0 + m);
297   Объявляет — const auto mm11 = svld1_u8(pg, code1 + m);
298   Объявляет — const auto mm12 = svld1_u8(pg, code2 + m);
299   Объявляет — const auto mm13 = svld1_u8(pg, code3 + m);
301   Объявляет — const auto mm10lo = svunpklo_u16(mm10);
302   Объявляет — const auto mm11lo = svunpklo_u16(mm11);
303   Объявляет — const auto mm12lo = svunpklo_u16(mm12);
304   Объявляет — const auto mm13lo = svunpklo_u16(mm13);
305   Объявляет — const auto pglo = svunpklo_b(pg);
308   Объявляет — const auto pglolo = svunpklo_b(pglo);
310   Объявляет — const auto idx1 = svunpklo_u32(mm10lo);
311   Вызывает distance_codes_kernel( pglolo, idx1, offsets_0, tab, partialSum0)
315   Объявляет — const auto idx1 = svunpklo_u32(mm11lo);
316   Вызывает distance_codes_kernel( pglolo, idx1, offsets_0, tab, partialSum1)
320   Объявляет — const auto idx1 = svunpklo_u32(mm12lo);
321   Вызывает distance_codes_kernel( pglolo, idx1, offsets_0, tab, partialSum2)
325   Объявляет — const auto idx1 = svunpklo_u32(mm13lo);
326   Вызывает distance_codes_kernel( pglolo, idx1, offsets_0, tab, partialSum3)
329   Обновляет tab операцией += с ksub * quad_lanes
332   Обновляет m операцией += с quad_lanes
333   Если (m >= M)
334     Выходит из ближайшего цикла или switch — break;
337   Объявляет — const auto pglohi = svunpkhi_b(pglo);
339   Объявляет — const auto idx1 = svunpkhi_u32(mm10lo);
340   Вызывает distance_codes_kernel( pglohi, idx1, offsets_0, tab, partialSum0)
344   Объявляет — const auto idx1 = svunpkhi_u32(mm11lo);
345   Вызывает distance_codes_kernel( pglohi, idx1, offsets_0, tab, partialSum1)
349   Объявляет — const auto idx1 = svunpkhi_u32(mm12lo);
350   Вызывает distance_codes_kernel( pglohi, idx1, offsets_0, tab, partialSum2)
354   Объявляет — const auto idx1 = svunpkhi_u32(mm13lo);
355   Вызывает distance_codes_kernel( pglohi, idx1, offsets_0, tab, partialSum3)
358   Обновляет tab операцией += с ksub * quad_lanes
361   Обновляет m операцией += с quad_lanes
362   Если (m >= M)
363     Выходит из ближайшего цикла или switch — break;
367   Объявляет — const auto mm10hi = svunpkhi_u16(mm10);
368   Объявляет — const auto mm11hi = svunpkhi_u16(mm11);
369   Объявляет — const auto mm12hi = svunpkhi_u16(mm12);
370   Объявляет — const auto mm13hi = svunpkhi_u16(mm13);
371   Объявляет — const auto pghi = svunpkhi_b(pg);
374   Объявляет — const auto pghilo = svunpklo_b(pghi);
376   Объявляет — const auto idx1 = svunpklo_u32(mm10hi);
377   Вызывает distance_codes_kernel( pghilo, idx1, offsets_0, tab, partialSum0)
381   Объявляет — const auto idx1 = svunpklo_u32(mm11hi);
382   Вызывает distance_codes_kernel( pghilo, idx1, offsets_0, tab, partialSum1)
386   Объявляет — const auto idx1 = svunpklo_u32(mm12hi);
387   Вызывает distance_codes_kernel( pghilo, idx1, offsets_0, tab, partialSum2)
391   Объявляет — const auto idx1 = svunpklo_u32(mm13hi);
392   Вызывает distance_codes_kernel( pghilo, idx1, offsets_0, tab, partialSum3)
395   Обновляет tab операцией += с ksub * quad_lanes
398   Обновляет m операцией += с quad_lanes
399   Если (m >= M)
400     Выходит из ближайшего цикла или switch — break;
403   Объявляет — const auto pghihi = svunpkhi_b(pghi);
405   Объявляет — const auto idx1 = svunpkhi_u32(mm10hi);
406   Вызывает distance_codes_kernel( pghihi, idx1, offsets_0, tab, partialSum0)
410   Объявляет — const auto idx1 = svunpkhi_u32(mm11hi);
411   Вызывает distance_codes_kernel( pghihi, idx1, offsets_0, tab, partialSum1)
415   Объявляет — const auto idx1 = svunpkhi_u32(mm12hi);
416   Вызывает distance_codes_kernel( pghihi, idx1, offsets_0, tab, partialSum2)
420   Объявляет — const auto idx1 = svunpkhi_u32(mm13hi);
421   Вызывает distance_codes_kernel( pghihi, idx1, offsets_0, tab, partialSum3)
424   Обновляет tab операцией += с ksub * quad_lanes
427   Обновляет m операцией += с quad_lanes
431 Записывает в result0 значение svaddv_f32(svptrue_b32(), partialSum0)
432 Записывает в result1 значение svaddv_f32(svptrue_b32(), partialSum1)
433 Записывает в result2 значение svaddv_f32(svptrue_b32(), partialSum2)
434 Записывает в result3 значение svaddv_f32(svptrue_b32(), partialSum3)
```

<a id="sym-1808790"></a>

## faiss::distance_single_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance.h, строка 34 · function

```
float faiss::distance_single_code(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * code)
```

AST · строки 34–44

```
43 Возвращает distance_single_code_avx2<PQDecoderT>(M, nbits, sim_table, code)
```

<a id="sym-1808791"></a>

## faiss::distance_four_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance.h, строка 47 · function

```
void faiss::distance_four_codes(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 47–76

```
64 Вызывает distance_four_codes_avx2<PQDecoderT>( M, nbits, sim_table, code0, code1, code2, code3, result0, result1, result2, result3)
```

<a id="sym-1808792"></a>

## faiss::distance_single_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance.h, строка 87 · function

```
float faiss::distance_single_code(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * code)
```

AST · строки 87–97

```
96 Возвращает distance_single_code_sve<PQDecoderT>(M, nbits, sim_table, code)
```

<a id="sym-1808793"></a>

## faiss::distance_four_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance.h, строка 100 · function

```
void faiss::distance_four_codes(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 100–129

```
117 Вызывает distance_four_codes_sve<PQDecoderT>( M, nbits, sim_table, code0, code1, code2, code3, result0, result1, result2, result3)
```

<a id="sym-1808794"></a>

## faiss::distance_single_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance.h, строка 140 · function

```
float faiss::distance_single_code(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * code)
```

AST · строки 140–150

```
149 Возвращает distance_single_code_generic<PQDecoderT>(M, nbits, sim_table, code)
```

<a id="sym-1808795"></a>

## faiss::distance_four_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/code_distance/code_distance.h, строка 153 · function

```
void faiss::distance_four_codes(const size_t M,const size_t nbits,const float * sim_table,const uint8_t * __restrict code0,const uint8_t * __restrict code1,const uint8_t * __restrict code2,const uint8_t * __restrict code3,float & result0,float & result1,float & result2,float & result3)
```

AST · строки 153–182

```
170 Вызывает distance_four_codes_generic<PQDecoderT>( M, nbits, sim_table, code0, code1, code2, code3, result0, result1, result2, result3)
```

<a id="sym-1808796"></a>

## faiss::read_index_header

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/index_read_utils.h, строка 22 · prototype

```
void faiss::read_index_header(Index * idx,IOReader * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808797"></a>

## faiss::read_direct_map

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/index_read_utils.h, строка 23 · prototype

```
void faiss::read_direct_map(DirectMap * dm,IOReader * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808798"></a>

## faiss::read_ivf_header

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/index_read_utils.h, строка 24 · prototype

```
void faiss::read_ivf_header(IndexIVF * ivf,IOReader * f,std::vector<std::vector<idx_t>> * ids=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808799"></a>

## faiss::read_InvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/index_read_utils.h, строка 28 · prototype

```
void faiss::read_InvertedLists(IndexIVF * ivf,IOReader * f,int io_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808800"></a>

## faiss::set_array_invlist

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/index_read_utils.h, строка 29 · prototype

```
ArrayInvertedLists * faiss::set_array_invlist(IndexIVF * ivf,std::vector<std::vector<idx_t>> & ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808801"></a>

## faiss::read_ProductQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/index_read_utils.h, строка 32 · prototype

```
void faiss::read_ProductQuantizer(ProductQuantizer * pq,IOReader * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808802"></a>

## faiss::read_ScalarQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/index_read_utils.h, строка 33 · prototype

```
void faiss::read_ScalarQuantizer(ScalarQuantizer * ivsc,IOReader * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808803"></a>

## faiss::IOReader::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 32 · prototype

```
size_t faiss::IOReader::operator ()(void * ptr,size_t size,size_t nitems)
```

Явное объявление · строки 32–32

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1808804"></a>

## faiss::IOReader::filedescriptor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 35 · prototype

```
int faiss::IOReader::filedescriptor()
```

Комментарий исходника

```
return a file number that can be memory-mapped
```

<a id="sym-1808805"></a>

## faiss::IOReader::~IOReader

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 37 · function

```
faiss::IOReader::~IOReader()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1808806"></a>

## faiss::IOWriter::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 45 · prototype

```
size_t faiss::IOWriter::operator ()(const void * ptr,size_t size,size_t nitems)
```

Явное объявление · строки 45–45

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1808807"></a>

## faiss::IOWriter::filedescriptor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 48 · prototype

```
int faiss::IOWriter::filedescriptor()
```

Комментарий исходника

```
return a file number that can be memory-mapped
```

<a id="sym-1808808"></a>

## faiss::IOWriter::~IOWriter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 50 · function

```
faiss::IOWriter::~IOWriter()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1808809"></a>

## faiss::VectorIOReader::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 56 · prototype

```
size_t faiss::VectorIOReader::operator ()(void * ptr,size_t size,size_t nitems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808810"></a>

## faiss::VectorIOWriter::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 61 · prototype

```
size_t faiss::VectorIOWriter::operator ()(const void * ptr,size_t size,size_t nitems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808811"></a>

## faiss::FileIOReader::FileIOReader

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 68 · prototype

```
faiss::FileIOReader::FileIOReader(FILE * rf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808812"></a>

## faiss::FileIOReader::FileIOReader

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 70 · prototype

```
faiss::FileIOReader::FileIOReader(const char * fname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808813"></a>

## faiss::FileIOReader::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 74 · prototype

```
size_t faiss::FileIOReader::operator ()(void * ptr,size_t size,size_t nitems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808814"></a>

## faiss::FileIOReader::filedescriptor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 76 · prototype

```
int faiss::FileIOReader::filedescriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808815"></a>

## faiss::FileIOWriter::FileIOWriter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 83 · prototype

```
faiss::FileIOWriter::FileIOWriter(FILE * wf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808816"></a>

## faiss::FileIOWriter::FileIOWriter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 85 · prototype

```
faiss::FileIOWriter::FileIOWriter(const char * fname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808817"></a>

## faiss::FileIOWriter::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 89 · prototype

```
size_t faiss::FileIOWriter::operator ()(const void * ptr,size_t size,size_t nitems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808818"></a>

## faiss::FileIOWriter::filedescriptor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 91 · prototype

```
int faiss::FileIOWriter::filedescriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808819"></a>

## faiss::BufferedIOReader::BufferedIOReader

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 115 · prototype

```
faiss::BufferedIOReader::BufferedIOReader(IOReader * reader,size_t bsz=1024* 1024)
```

Комментарий исходника

```
@param bsz    buffer size (bytes). Reads will be done by batched of
              this size
```

<a id="sym-1808820"></a>

## faiss::BufferedIOReader::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 117 · prototype

```
size_t faiss::BufferedIOReader::operator ()(void * ptr,size_t size,size_t nitems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808821"></a>

## faiss::BufferedIOWriter::BufferedIOWriter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 128 · prototype

```
faiss::BufferedIOWriter::BufferedIOWriter(IOWriter * writer,size_t bsz=1024* 1024)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808822"></a>

## faiss::BufferedIOWriter::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 130 · prototype

```
size_t faiss::BufferedIOWriter::operator ()(const void * ptr,size_t size,size_t nitems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808823"></a>

## faiss::fourcc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 137 · prototype

```
uint32_t faiss::fourcc(const char sx[4])
```

Комментарий исходника

```
cast a 4-character string to a uint32_t that can be written and read easily
```

<a id="sym-1808824"></a>

## faiss::fourcc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 138 · prototype

```
uint32_t faiss::fourcc(const std::string & sx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808825"></a>

## faiss::fourcc_inv

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 141 · prototype

```
void faiss::fourcc_inv(uint32_t x,char str[5])
```

Комментарий исходника

```
decoding of fourcc (int32 -> string)
```

<a id="sym-1808826"></a>

## faiss::fourcc_inv

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 142 · prototype

```
std::string faiss::fourcc_inv(uint32_t x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808827"></a>

## faiss::fourcc_inv_printable

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/io.h, строка 143 · prototype

```
std::string faiss::fourcc_inv_printable(uint32_t x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808828"></a>

## faiss::smawk

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/kmeans1d.h, строка 24 · prototype

```
void faiss::smawk(const idx_t nrows,const idx_t ncols,const float * x,idx_t * argmins)
```

Комментарий исходника

```
SMAWK algorithm. Find the row minima of a monotone matrix.

Expose this for testing.

@param nrows    number of rows
@param ncols    number of columns
@param x        input matrix, size (nrows, ncols)
@param argmins  argmin of each row
```

<a id="sym-1808829"></a>

## faiss::kmeans1d

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/kmeans1d.h, строка 46 · prototype

```
double faiss::kmeans1d(const float * x,size_t n,size_t nclusters,float * centroids)
```

Комментарий исходника

```
Exact 1D K-Means by dynamic programming

From  "Fast Exact k-Means, k-Medians and Bregman Divergence Clustering in 1D"
Allan Grønlund, Kasper Green Larsen, Alexander Mathiasen, Jesper Sindahl
Nielsen, Stefan Schneider, Mingzhou Song, ArXiV'17

Section 2.2

https://arxiv.org/abs/1701.07204

@param x          input 1D array
@param n          input array length
@param nclusters  number of clusters
@param centroids  output centroids, size nclusters
@return  imbalance factor
```

<a id="sym-1808830"></a>

## faiss::ZnSphereSearch::ZnSphereSearch

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 32 · prototype

```
faiss::ZnSphereSearch::ZnSphereSearch(int dim,int r2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808831"></a>

## faiss::ZnSphereSearch::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 35 · prototype

```
float faiss::ZnSphereSearch::search(const float * x,float * c) const
```

Комментарий исходника

```
find nearest centroid. x does not need to be normalized
```

<a id="sym-1808832"></a>

## faiss::ZnSphereSearch::search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 38 · prototype

```
float faiss::ZnSphereSearch::search(const float * x,float * c,float * tmp,int * tmp_int,int * ibest_out=nullptr) const
```

Комментарий исходника

```
full call. Requires externally-allocated temp space
```

<a id="sym-1808833"></a>

## faiss::ZnSphereSearch::search_multi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 46 · prototype

```
void faiss::ZnSphereSearch::search_multi(int n,const float * x,float * c_out,float * dp_out)
```

Комментарий исходника

```
multi-threaded
```

<a id="sym-1808834"></a>

## faiss::EnumeratedVectors::EnumeratedVectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 60 · function

```
faiss::EnumeratedVectors::EnumeratedVectors(int dim)
```

AST · строки 60–60

```
60 Инициализирует — : nv(0), dim(dim)
60 Пустое тело функции.
```

<a id="sym-1808835"></a>

## faiss::EnumeratedVectors::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 63 · prototype

```
uint64_t faiss::EnumeratedVectors::encode(const float * x) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808836"></a>

## faiss::EnumeratedVectors::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 66 · prototype

```
void faiss::EnumeratedVectors::decode(uint64_t code,float * c) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808837"></a>

## faiss::EnumeratedVectors::encode_multi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 69 · prototype

```
void faiss::EnumeratedVectors::encode_multi(size_t nc,const float * c,uint64_t * codes) const
```

Комментарий исходника

```
call encode on nc vectors
```

<a id="sym-1808838"></a>

## faiss::EnumeratedVectors::decode_multi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 72 · prototype

```
void faiss::EnumeratedVectors::decode_multi(size_t nc,const uint64_t * codes,float * c) const
```

Комментарий исходника

```
call decode on nc codes
```

<a id="sym-1808839"></a>

## faiss::EnumeratedVectors::find_nn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 76 · prototype

```
void faiss::EnumeratedVectors::find_nn(size_t n,const uint64_t * codes,size_t nq,const float * xq,int64_t * idx,float * dis)
```

Комментарий исходника

```
find the nearest neighbor of each xq
(decodes and computes distances)
```

<a id="sym-1808840"></a>

## faiss::EnumeratedVectors::~EnumeratedVectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 84 · function

```
faiss::EnumeratedVectors::~EnumeratedVectors()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1808841"></a>

## faiss::Repeats::Repeats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 101 · prototype

```
faiss::Repeats::Repeats(int dim=0,const float * c=nullptr)
```

Комментарий исходника

```
initialize from a template of the atom.
```

<a id="sym-1808842"></a>

## faiss::Repeats::count

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 104 · prototype

```
uint64_t faiss::Repeats::count() const
```

Комментарий исходника

```
count number of possible codes for this atom
```

<a id="sym-1808843"></a>

## faiss::Repeats::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 106 · prototype

```
uint64_t faiss::Repeats::encode(const float * c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808844"></a>

## faiss::Repeats::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 108 · prototype

```
void faiss::Repeats::decode(uint64_t code,float * c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808845"></a>

## faiss::ZnSphereCodec::CodeSegment::CodeSegment

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 118 · function

```
faiss::ZnSphereCodec::CodeSegment::CodeSegment(const Repeats & r)
```

AST · строки 118–118

```
118 Инициализирует — : Repeats(r)
118 Пустое тело функции.
```

<a id="sym-1808846"></a>

## faiss::ZnSphereCodec::ZnSphereCodec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 127 · prototype

```
faiss::ZnSphereCodec::ZnSphereCodec(int dim,int r2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808847"></a>

## faiss::ZnSphereCodec::search_and_encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 129 · prototype

```
uint64_t faiss::ZnSphereCodec::search_and_encode(const float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808848"></a>

## faiss::ZnSphereCodec::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 131 · prototype

```
void faiss::ZnSphereCodec::decode(uint64_t code,float * c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808849"></a>

## faiss::ZnSphereCodec::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 134 · prototype

```
uint64_t faiss::ZnSphereCodec::encode(const float * x) const
```

Комментарий исходника

```
takes vectors that do not need to be centroids
```

<a id="sym-1808850"></a>

## faiss::ZnSphereCodecRec::ZnSphereCodecRec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 149 · prototype

```
faiss::ZnSphereCodecRec::ZnSphereCodecRec(int dim,int r2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808851"></a>

## faiss::ZnSphereCodecRec::encode_centroid

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 151 · prototype

```
uint64_t faiss::ZnSphereCodecRec::encode_centroid(const float * c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808852"></a>

## faiss::ZnSphereCodecRec::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 153 · prototype

```
void faiss::ZnSphereCodecRec::decode(uint64_t code,float * c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808853"></a>

## faiss::ZnSphereCodecRec::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 157 · prototype

```
uint64_t faiss::ZnSphereCodecRec::encode(const float * x) const
```

Комментарий исходника

```
vectors need to be centroids (does not work on arbitrary
vectors)
```

<a id="sym-1808854"></a>

## faiss::ZnSphereCodecRec::get_nv

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 166 · prototype

```
uint64_t faiss::ZnSphereCodecRec::get_nv(int ld,int r2a) const
```

Комментарий исходника

```
nb of vectors in the sphere in dim 2^ld with r2 radius
```

<a id="sym-1808855"></a>

## faiss::ZnSphereCodecRec::get_nv_cum

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 169 · prototype

```
uint64_t faiss::ZnSphereCodecRec::get_nv_cum(int ld,int r2t,int r2a) const
```

Комментарий исходника

```
cumulative version
```

<a id="sym-1808856"></a>

## faiss::ZnSphereCodecRec::set_nv_cum

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 170 · prototype

```
void faiss::ZnSphereCodecRec::set_nv_cum(int ld,int r2t,int r2a,uint64_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808857"></a>

## faiss::ZnSphereCodecAlt::ZnSphereCodecAlt

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 179 · prototype

```
faiss::ZnSphereCodecAlt::ZnSphereCodecAlt(int dim,int r2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808858"></a>

## faiss::ZnSphereCodecAlt::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 181 · prototype

```
uint64_t faiss::ZnSphereCodecAlt::encode(const float * x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808859"></a>

## faiss::ZnSphereCodecAlt::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/lattice_Zn.h, строка 183 · prototype

```
void faiss::ZnSphereCodecAlt::decode(uint64_t code,float * c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808860"></a>

## faiss::MaybeOwnedVectorOwner::~MaybeOwnedVectorOwner

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 21 · prototype

```
faiss::MaybeOwnedVectorOwner::~MaybeOwnedVectorOwner()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1808861"></a>

## faiss::MaybeOwnedVector::MaybeOwnedVector

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 53 · prototype

```
faiss::MaybeOwnedVector::MaybeOwnedVector()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1808862"></a>

## faiss::MaybeOwnedVector::MaybeOwnedVector

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 54 · function

```
faiss::MaybeOwnedVector::MaybeOwnedVector(const size_t initial_size)
```

AST · строки 54–60

```
55 Записывает в is_owned значение true
57 Вызывает owned_data.resize(initial_size)
58 Записывает в c_ptr значение owned_data.data()
59 Записывает в c_size значение owned_data.size()
```

<a id="sym-1808863"></a>

## faiss::MaybeOwnedVector::MaybeOwnedVector

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 62 · function

```
faiss::MaybeOwnedVector::MaybeOwnedVector(const std::vector<T> & vec)
```

AST · строки 62–67

```
63 Инициализирует — : faiss::MaybeOwnedVector<T>(vec.size())
64 Если (vec.size() > 0)
65   Вызывает memcpy(owned_data.data(), vec.data(), sizeof(T) * vec.size())
```

<a id="sym-1808864"></a>

## faiss::MaybeOwnedVector::MaybeOwnedVector

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 69 · function

```
faiss::MaybeOwnedVector::MaybeOwnedVector(const MaybeOwnedVector & other)
```

AST · строки 69–84

```
70 Записывает в is_owned значение other.is_owned
71 Записывает в owned_data значение other.owned_data
73 Записывает в view_data значение other.view_data
74 Записывает в view_size значение other.view_size
75 Записывает в owner значение other.owner
77 Если (is_owned)
78   Записывает в c_ptr значение owned_data.data()
79   Записывает в c_size значение owned_data.size()
80 Иначе
81   Записывает в c_ptr значение view_data
82   Записывает в c_size значение view_size
```

<a id="sym-1808865"></a>

## faiss::MaybeOwnedVector::MaybeOwnedVector

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 86 · function

```
faiss::MaybeOwnedVector::MaybeOwnedVector(MaybeOwnedVector && other)
```

AST · строки 86–102

```
87 Записывает в is_owned значение other.is_owned
88 Записывает в owned_data значение std::move(other.owned_data)
90 Записывает в view_data значение other.view_data
91 Записывает в view_size значение other.view_size
92 Записывает в owner значение std::move(other.owner)
93 Записывает в other.owner значение nullptr
95 Если (is_owned)
96   Записывает в c_ptr значение owned_data.data()
97   Записывает в c_size значение owned_data.size()
98 Иначе
99   Записывает в c_ptr значение view_data
100   Записывает в c_size значение view_size
```

<a id="sym-1808866"></a>

## faiss::MaybeOwnedVector::operator =

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 104 · function

```
MaybeOwnedVector & faiss::MaybeOwnedVector::operator =(const MaybeOwnedVector & other)
```

Границы Ctags · строки 104–115

```
105 Если (this == &other)
106   Возвращает *this
110 Объявляет — MaybeOwnedVector cloned(other);
112 Вызывает swap(*this, cloned)
114 Возвращает *this
```

<a id="sym-1808867"></a>

## faiss::MaybeOwnedVector::operator =

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 117 · function

```
MaybeOwnedVector & faiss::MaybeOwnedVector::operator =(MaybeOwnedVector && other)
```

Границы Ctags · строки 117–128

```
118 Если (this == &other)
119   Возвращает *this
123 Объявляет — MaybeOwnedVector moved(std::move(other));
125 Вызывает swap(*this, moved)
127 Возвращает *this
```

<a id="sym-1808868"></a>

## faiss::MaybeOwnedVector::MaybeOwnedVector

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 130 · function

```
faiss::MaybeOwnedVector::MaybeOwnedVector(std::vector<T> && other)
```

AST · строки 130–136

```
131 Записывает в is_owned значение true
133 Записывает в owned_data значение std::move(other)
134 Записывает в c_ptr значение owned_data.data()
135 Записывает в c_size значение owned_data.size()
```

<a id="sym-1808869"></a>

## faiss::MaybeOwnedVector::create_view

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 138 · function

```
MaybeOwnedVector faiss::MaybeOwnedVector::create_view(void * address,const size_t n_elements,const std::shared_ptr<MaybeOwnedVectorOwner> & owner)
```

AST · строки 138–152

```
142 Объявляет — MaybeOwnedVector vec;
143 Записывает в vec.is_owned значение false
144 Записывает в vec.view_data значение reinterpret_cast<T*>(address)
145 Записывает в vec.view_size значение n_elements
146 Записывает в vec.owner значение owner
148 Записывает в vec.c_ptr значение vec.view_data
149 Записывает в vec.c_size значение vec.view_size
151 Возвращает vec
```

<a id="sym-1808870"></a>

## faiss::MaybeOwnedVector::data

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 154 · function

```
const T * faiss::MaybeOwnedVector::data() const
```

AST · строки 154–156

```
155 Возвращает c_ptr
```

<a id="sym-1808871"></a>

## faiss::MaybeOwnedVector::data

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 158 · function

```
T * faiss::MaybeOwnedVector::data()
```

AST · строки 158–160

```
159 Возвращает c_ptr
```

<a id="sym-1808872"></a>

## faiss::MaybeOwnedVector::size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 162 · function

```
size_t faiss::MaybeOwnedVector::size() const
```

AST · строки 162–164

```
163 Возвращает c_size
```

<a id="sym-1808873"></a>

## faiss::MaybeOwnedVector::byte_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 166 · function

```
size_t faiss::MaybeOwnedVector::byte_size() const
```

AST · строки 166–168

```
167 Возвращает c_size * sizeof(T)
```

<a id="sym-1808874"></a>

## faiss::MaybeOwnedVector::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 170 · function

```
T & faiss::MaybeOwnedVector::operator [](const size_t idx)
```

Возвращает результат индексирования c_ptr значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа c_ptr.

Границы Ctags · строки 170–172

```
171 Возвращает c_ptr[idx]
```

<a id="sym-1808875"></a>

## faiss::MaybeOwnedVector::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 174 · function

```
const T & faiss::MaybeOwnedVector::operator [](const size_t idx) const
```

Возвращает результат индексирования c_ptr значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа c_ptr.

Границы Ctags · строки 174–176

```
175 Возвращает c_ptr[idx]
```

<a id="sym-1808876"></a>

## faiss::MaybeOwnedVector::at

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 178 · function

```
T & faiss::MaybeOwnedVector::at(size_type pos)
```

Границы Ctags · строки 178–184

```
179 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
183 Возвращает owned_data.at(pos)
```

<a id="sym-1808877"></a>

## faiss::MaybeOwnedVector::at

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 186 · function

```
const T & faiss::MaybeOwnedVector::at(size_type pos) const
```

Границы Ctags · строки 186–192

```
187 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
191 Возвращает owned_data.at(pos)
```

<a id="sym-1808878"></a>

## faiss::MaybeOwnedVector::begin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 194 · function

```
iterator faiss::MaybeOwnedVector::begin()
```

AST · строки 194–200

```
195 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
199 Возвращает owned_data.begin()
```

<a id="sym-1808879"></a>

## faiss::MaybeOwnedVector::begin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 202 · function

```
const_iterator faiss::MaybeOwnedVector::begin() const
```

AST · строки 202–208

```
203 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
207 Возвращает owned_data.begin()
```

<a id="sym-1808880"></a>

## faiss::MaybeOwnedVector::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 210 · function

```
iterator faiss::MaybeOwnedVector::end()
```

AST · строки 210–216

```
211 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
215 Возвращает owned_data.end()
```

<a id="sym-1808881"></a>

## faiss::MaybeOwnedVector::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 218 · function

```
const_iterator faiss::MaybeOwnedVector::end() const
```

AST · строки 218–224

```
219 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
223 Возвращает owned_data.end()
```

<a id="sym-1808882"></a>

## faiss::MaybeOwnedVector::erase

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 226 · function

```
iterator faiss::MaybeOwnedVector::erase(const_iterator begin,const_iterator end)
```

AST · строки 226–236

```
227 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
231 Объявляет — auto result = owned_data.erase(begin, end);
232 Записывает в c_ptr значение owned_data.data()
233 Записывает в c_size значение owned_data.size()
235 Возвращает result
```

<a id="sym-1808883"></a>

## faiss::MaybeOwnedVector::insert

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 239 · function

```
iterator faiss::MaybeOwnedVector::insert(const_iterator pos,InputIt first,InputIt last)
```

AST · строки 239–249

```
240 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
244 Объявляет — auto result = owned_data.insert(pos, first, last);
245 Записывает в c_ptr значение owned_data.data()
246 Записывает в c_size значение owned_data.size()
248 Возвращает result
```

<a id="sym-1808884"></a>

## faiss::MaybeOwnedVector::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 251 · function

```
void faiss::MaybeOwnedVector::clear()
```

AST · строки 251–259

```
252 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
256 Вызывает owned_data.clear()
257 Записывает в c_ptr значение owned_data.data()
258 Записывает в c_size значение owned_data.size()
```

<a id="sym-1808885"></a>

## faiss::MaybeOwnedVector::resize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 261 · function

```
void faiss::MaybeOwnedVector::resize(const size_t new_size)
```

AST · строки 261–269

```
262 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
266 Вызывает owned_data.resize(new_size)
267 Записывает в c_ptr значение owned_data.data()
268 Записывает в c_size значение owned_data.size()
```

<a id="sym-1808886"></a>

## faiss::MaybeOwnedVector::resize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 271 · function

```
void faiss::MaybeOwnedVector::resize(const size_t new_size,const value_type v)
```

AST · строки 271–279

```
272 Вызывает FAISS_ASSERT_MSG( is_owned, "This operation cannot be performed on a viewed vector")
276 Вызывает owned_data.resize(new_size, v)
277 Записывает в c_ptr значение owned_data.data()
278 Записывает в c_size значение owned_data.size()
```

<a id="sym-1808887"></a>

## faiss::swap

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 281 · function

```
void faiss::swap(self_type & a,self_type & b)
```

AST · строки 281–289

```
282 Вызывает std::swap(a.is_owned, b.is_owned)
283 Вызывает std::swap(a.owned_data, b.owned_data)
284 Вызывает std::swap(a.view_data, b.view_data)
285 Вызывает std::swap(a.view_size, b.view_size)
286 Вызывает std::swap(a.owner, b.owner)
287 Вызывает std::swap(a.c_ptr, b.c_ptr)
288 Вызывает std::swap(a.c_size, b.c_size)
```

<a id="sym-1808888"></a>

## faiss::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 309 · function

```
bool faiss::operator ==(const MaybeOwnedVector<T> & lhs,const MaybeOwnedVector<T> & rhs)
```

AST · строки 309–314

```
312 Возвращает lhs.size() == rhs.size() && !memcmp(lhs.data(), rhs.data(), lhs.byte_size())
```

<a id="sym-1808889"></a>

## faiss::operator !=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/maybe_owned_vector.h, строка 317 · function

```
bool faiss::operator !=(const MaybeOwnedVector<T> & lhs,const MaybeOwnedVector<T> & rhs)
```

AST · строки 317–321

```
320 Возвращает !(lhs == rhs)
```

<a id="sym-1808890"></a>

## __builtin_ctzll

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/platform_macros.h, строка 46 · function

```
int __builtin_ctzll(uint64_t x)
```

AST · строки 46–50

```
47 Объявляет — unsigned long ret;
48 Вызывает _BitScanForward64(&ret, x)
49 Возвращает (int)ret
```

<a id="sym-1808891"></a>

## __builtin_ctz

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/platform_macros.h, строка 55 · function

```
int __builtin_ctz(unsigned long x)
```

AST · строки 55–59

```
56 Объявляет — unsigned long ret;
57 Вызывает _BitScanForward(&ret, x)
58 Возвращает (int)ret
```

<a id="sym-1808892"></a>

## __builtin_clzll

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/platform_macros.h, строка 63 · function

```
int __builtin_clzll(uint64_t x)
```

AST · строки 63–78

```
65 Ветка препроцессора — #if defined(_M_ARM64EC) || defined(_M_ARM64)
68   Объявляет — unsigned long index;
69   Объявляет — int count = sizeof(uint64_t) * CHAR_BIT;
70   Если (_BitScanReverse64(&index, x))
71     Записывает в count значение count - 1 - index
73   Возвращает count
74   Ветка препроцессора — #elif defined(_M_X64) || defined(__x86_64__)
75     Возвращает (int)__lzcnt64(x)
```

<a id="sym-1808893"></a>

## faiss::pq4_pack_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 43 · prototype

```
void faiss::pq4_pack_codes(const uint8_t * codes,size_t ntotal,size_t M,size_t nb,size_t bbs,size_t nsq,uint8_t * blocks,size_t code_stride=0)
```

Комментарий исходника

```
Pack codes for consumption by the SIMD kernels.
 The unused bytes are set to 0.

@param codes   input codes, size (ntotal, ceil(M / 2))
@param ntotal  number of input codes
@param nb      output number of codes (ntotal rounded up to a multiple of
               bbs)
@param nsq      number of sub-quantizers (=M rounded up to a multiple of 2)
@param bbs     size of database blocks (multiple of 32)
@param blocks  output array, size nb * nsq / 2.
@param code_stride  optional stride between consecutive codes (0 = use
default (M + 1) / 2)
```

<a id="sym-1808894"></a>

## faiss::pq4_pack_codes_range

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 63 · prototype

```
void faiss::pq4_pack_codes_range(const uint8_t * codes,size_t M,size_t i0,size_t i1,size_t bbs,size_t nsq,uint8_t * blocks,size_t code_stride=0)
```

Комментарий исходника

```
Same as pack_codes but write in a given range of the output,
leaving the rest untouched. Assumes allocated entries are 0 on input.

@param codes   input codes, size (i1 - i0, ceil(M / 2))
@param i0      first output code to write
@param i1      last output code to write
@param blocks  output array, size at least ceil(i1 / bbs) * bbs * nsq / 2
@param code_stride  optional stride between consecutive codes (0 = use
default (M + 1) / 2)
```

<a id="sym-1808895"></a>

## faiss::pq4_get_packed_element

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 78 · prototype

```
uint8_t faiss::pq4_get_packed_element(const uint8_t * data,size_t bbs,size_t nsq,size_t vector_id,size_t sq)
```

Комментарий исходника

```
get a single element from a packed codes table

@param vector_id        vector id
@param sq       subquantizer (< nsq)
```

<a id="sym-1808896"></a>

## faiss::pq4_set_packed_element

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 90 · prototype

```
void faiss::pq4_set_packed_element(uint8_t * data,uint8_t code,size_t bbs,size_t nsq,size_t vector_id,size_t sq)
```

Комментарий исходника

```
set a single element "code" into a packed codes table

@param vector_id       vector id
@param sq       subquantizer (< nsq)
```

<a id="sym-1808897"></a>

## faiss::CodePackerPQ4::CodePackerPQ4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 102 · prototype

```
faiss::CodePackerPQ4::CodePackerPQ4(size_t nsq,size_t bbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808898"></a>

## faiss::CodePackerPQ4::pack_1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 104 · prototype

```
void faiss::CodePackerPQ4::pack_1(const uint8_t * flat_code,size_t offset,uint8_t * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808899"></a>

## faiss::CodePackerPQ4::unpack_1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 106 · prototype

```
void faiss::CodePackerPQ4::unpack_1(const uint8_t * block,size_t offset,uint8_t * flat_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808900"></a>

## faiss::pq4_pack_LUT

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 117 · prototype

```
void faiss::pq4_pack_LUT(int nq,int nsq,const uint8_t * src,uint8_t * dest)
```

Комментарий исходника

```
Pack Look-up table for consumption by the kernel.

@param nq      number of queries
@param nsq     number of sub-quantizers (multiple of 2)
@param src     input array, size (nq, 16)
@param dest    output array, size (nq, 16)
```

<a id="sym-1808901"></a>

## faiss::pq4_accumulate_loop

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 129 · prototype

```
void faiss::pq4_accumulate_loop(int nq,size_t nb,int bbs,int nsq,const uint8_t * codes,const uint8_t * LUT,SIMDResultHandler & res,const NormTableScaler * scaler)
```

Комментарий исходника

```
Loop over database elements and accumulate results into result handler

@param nq      number of queries
@param nb      number of database elements
@param bbs     size of database blocks (multiple of 32)
@param nsq     number of sub-quantizers (multiple of 2)
@param codes   packed codes array
@param LUT     packed look-up table
@param scaler  scaler to scale the encoded norm
```

<a id="sym-1808902"></a>

## faiss::pq4_qbs_to_nq

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 154 · prototype

```
int faiss::pq4_qbs_to_nq(int qbs)
```

Комментарий исходника

```
compute the number of queries from a base-16 decomposition
```

<a id="sym-1808903"></a>

## faiss::pq4_preferred_qbs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 157 · prototype

```
int faiss::pq4_preferred_qbs(int nq)
```

Комментарий исходника

```
return the preferred decomposition in blocks for a nb of queries.
```

<a id="sym-1808904"></a>

## faiss::pq4_pack_LUT_qbs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 168 · prototype

```
int faiss::pq4_pack_LUT_qbs(int fqbs,int nsq,const uint8_t * src,uint8_t * dest)
```

Комментарий исходника

```
Pack Look-up table for consumption by the kernel.

@param qbs     4-bit encoded number of query blocks, the total number of
               queries handled (nq) is deduced from it
@param nsq     number of sub-quantizers (multiple of 2)
@param src     input array, size (nq, 16)
@param dest    output array, size (nq, 16)
@return nq
```

<a id="sym-1808905"></a>

## faiss::pq4_pack_LUT_qbs_q_map

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 172 · prototype

```
int faiss::pq4_pack_LUT_qbs_q_map(int qbs,int nsq,const uint8_t * src,const int * q_map,uint8_t * dest)
```

Комментарий исходника

```
Same as pq4_pack_LUT_qbs, except the source vectors are remapped with q_map
```

<a id="sym-1808906"></a>

## faiss::pq4_accumulate_loop_qbs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 189 · prototype

```
void faiss::pq4_accumulate_loop_qbs(int qbs,size_t nb,int nsq,const uint8_t * codes,const uint8_t * LUT,SIMDResultHandler & res,const NormTableScaler * scaler=nullptr)
```

Комментарий исходника

```
Run accumulation loop.

@param qbs     4-bit encoded number of queries
@param nb      number of database codes (multiple of bbs)
@param nsq     number of sub-quantizers
@param codes   encoded database vectors (packed)
@param LUT     look-up table (packed)
@param res     call-back for the results
@param scaler  scaler to scale the encoded norm
```

<a id="sym-1808907"></a>

## faiss::accumulate_to_mem

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/pq4_fast_scan.h, строка 208 · prototype

```
void faiss::accumulate_to_mem(int nq,size_t ntotal2,int nsq,const uint8_t * codes,const uint8_t * LUT,uint16_t * accu)
```

Комментарий исходника

```
Wrapper of pq4_accumulate_loop_qbs using simple StoreResultHandler
 and DummyScaler

@param nq      number of queries
@param ntotal2 number of database elements (multiple of 32)
@param nsq     number of sub-quantizers (muliple of 2)
@param codes   packed codes array
@param LUT     packed look-up table
@param accu    array to store the results
```

<a id="sym-1808908"></a>

## faiss::beam_search_encode_step

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/residual_quantizer_encode_steps.h, строка 41 · prototype

```
void faiss::beam_search_encode_step(size_t d,size_t K,const float * cent,size_t n,size_t beam_size,const float * residuals,size_t m,const int32_t * codes,size_t new_beam_size,int32_t * new_codes,float * new_residuals,float * new_distances,Index * assign_index=nullptr,ApproxTopK_mode_t approx_topk=ApproxTopK_mode_t::EXACT_TOPK)
```

Комментарий исходника

```
Encode a residual by sampling from a centroid table.

This is a single encoding step the residual quantizer.
It allows low-level access to the encoding function, exposed mainly for unit
tests.

@param n              number of vectors to handle
@param residuals      vectors to encode, size (n, beam_size, d)
@param cent           centroids, size (K, d)
@param beam_size      input beam size
@param m              size of the codes for the previous encoding steps
@param codes          code array for the previous steps of the beam (n,
beam_size, m)
@param new_beam_size  output beam size (should be <= K * beam_size)
@param new_codes      output codes, size (n, new_beam_size, m + 1)
@param new_residuals  output residuals, size (n, new_beam_size, d)
@param new_distances  output distances, size (n, new_beam_size)
@param assign_index   if non-NULL, will be used to perform assignment
```

<a id="sym-1808909"></a>

## faiss::beam_search_encode_step_tab

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/residual_quantizer_encode_steps.h, строка 69 · prototype

```
void faiss::beam_search_encode_step_tab(size_t K,size_t n,size_t beam_size,const float * codebook_cross_norms,size_t ldc,const uint64_t * codebook_offsets,const float * query_cp,size_t ldqc,const float * cent_norms_i,size_t m,const int32_t * codes,const float * distances,size_t new_beam_size,int32_t * new_codes,float * new_distances,ApproxTopK_mode_t approx_topk=ApproxTopK_mode_t::EXACT_TOPK)
```

Комментарий исходника

```
Encode a set of vectors using their dot products with the codebooks

@param K           number of vectors in the codebook
@param n           nb of vectors to encode
@param beam_size   input beam size
@param codebook_cross_norms inner product of this codebook with the m
                            previously encoded codebooks
@param codebook_offsets     offsets into codebook_cross_norms for each
                            previous codebook
@param query_cp    dot products of query vectors with ???
@param cent_norms_i  norms of centroids
```

<a id="sym-1808910"></a>

## faiss::rq_encode_steps::refine_beam_mp

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/residual_quantizer_encode_steps.h, строка 109 · prototype

```
void faiss::rq_encode_steps::refine_beam_mp(const ResidualQuantizer & rq,size_t n,size_t beam_size,const float * x,int out_beam_size,int32_t * out_codes,float * out_residuals,float * out_distances,RefineBeamMemoryPool & pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808911"></a>

## faiss::rq_encode_steps::refine_beam_LUT_mp

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/residual_quantizer_encode_steps.h, строка 129 · prototype

```
void faiss::rq_encode_steps::refine_beam_LUT_mp(const ResidualQuantizer & rq,size_t n,const float * query_norms,const float * query_cp,int out_beam_size,int32_t * out_codes,float * out_distances,RefineBeamLUTMemoryPool & pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808912"></a>

## faiss::rq_encode_steps::compute_codes_add_centroids_mp_lut0

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/residual_quantizer_encode_steps.h, строка 148 · prototype

```
void faiss::rq_encode_steps::compute_codes_add_centroids_mp_lut0(const ResidualQuantizer & rq,const float * x,uint8_t * codes_out,size_t n,const float * centroids,ComputeCodesAddCentroidsLUT0MemoryPool & pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808913"></a>

## faiss::rq_encode_steps::compute_codes_add_centroids_mp_lut1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/residual_quantizer_encode_steps.h, строка 166 · prototype

```
void faiss::rq_encode_steps::compute_codes_add_centroids_mp_lut1(const ResidualQuantizer & rq,const float * x,uint8_t * codes_out,size_t n,const float * centroids,ComputeCodesAddCentroidsLUT1MemoryPool & pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808914"></a>

## faiss::SIMDResultHandler::handle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 37 · prototype

```
void faiss::SIMDResultHandler::handle(size_t q,size_t b,simd16uint16 d0,simd16uint16 d1)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808915"></a>

## faiss::SIMDResultHandler::set_block_origin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 44 · prototype

```
void faiss::SIMDResultHandler::set_block_origin(size_t i0,size_t j0)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1808916"></a>

## faiss::SIMDResultHandler::~SIMDResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 46 · function

```
faiss::SIMDResultHandler::~SIMDResultHandler()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1808917"></a>

## faiss::SIMDResultHandlerToFloat::SIMDResultHandlerToFloat

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 61 · function

```
faiss::SIMDResultHandlerToFloat::SIMDResultHandlerToFloat(size_t nq,size_t ntotal)
```

AST · строки 61–62

```
62 Инициализирует — : nq(nq), ntotal(ntotal)
62 Пустое тело функции.
```

<a id="sym-1808918"></a>

## faiss::SIMDResultHandlerToFloat::begin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 64 · function

```
void faiss::SIMDResultHandlerToFloat::begin(const float * norms)
```

Выполняет присваивание normalizers из norms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–66

```
65 Записывает в normalizers значение norms
```

<a id="sym-1808919"></a>

## faiss::SIMDResultHandlerToFloat::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 70 · function

```
void faiss::SIMDResultHandlerToFloat::end()
```

Выполняет присваивание normalizers из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–72

```
71 Записывает в normalizers значение nullptr
```

<a id="sym-1808920"></a>

## faiss::SIMDResultHandlerToFloat::num_updates

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 76 · function

```
size_t faiss::SIMDResultHandlerToFloat::num_updates()
```

AST · строки 76–78

```
77 Возвращает 0
```

<a id="sym-1808921"></a>

## faiss::SIMDResultHandlerToFloat::set_list_context

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 89 · function

```
void faiss::SIMDResultHandlerToFloat::set_list_context(size_t,const std::vector<int> &)
```

AST · строки 89–94

```
91 Пустое тело функции.
```

<a id="sym-1808922"></a>

## faiss::simd_result_handlers::DummyResultHandler::handle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 106 · function

```
void faiss::simd_result_handlers::DummyResultHandler::handle(size_t q,size_t b,simd16uint16 d0,simd16uint16 d1)
```

AST · строки 106–108

```
107 Обновляет cs операцией += с q * 123 + b * 789 + d0.get_scalar_0() + d1.get_scalar_0()
```

<a id="sym-1808923"></a>

## faiss::simd_result_handlers::DummyResultHandler::set_block_origin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 110 · function

```
void faiss::simd_result_handlers::DummyResultHandler::set_block_origin(size_t,size_t)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1808924"></a>

## faiss::simd_result_handlers::DummyResultHandler::~DummyResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 112 · function

```
faiss::simd_result_handlers::DummyResultHandler::~DummyResultHandler()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1808925"></a>

## faiss::simd_result_handlers::StoreResultHandler::StoreResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 125 · function

```
faiss::simd_result_handlers::StoreResultHandler::StoreResultHandler(uint16_t * data,size_t ld)
```

AST · строки 125–125

```
125 Инициализирует — : data(data), ld(ld)
125 Пустое тело функции.
```

<a id="sym-1808926"></a>

## faiss::simd_result_handlers::StoreResultHandler::handle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 127 · function

```
void faiss::simd_result_handlers::StoreResultHandler::handle(size_t q,size_t b,simd16uint16 d0,simd16uint16 d1)
```

AST · строки 127–131

```
128 Объявляет — size_t ofs = (q + i0) * ld + j0 + b * 32;
129 Вызывает d0.store(data + ofs)
130 Вызывает d1.store(data + ofs + 16)
```

<a id="sym-1808927"></a>

## faiss::simd_result_handlers::StoreResultHandler::set_block_origin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 133 · function

```
void faiss::simd_result_handlers::StoreResultHandler::set_block_origin(size_t i0_in,size_t j0_in)
```

AST · строки 133–136

```
134 Записывает в this->i0 значение i0_in
135 Записывает в this->j0 значение j0_in
```

<a id="sym-1808928"></a>

## faiss::simd_result_handlers::FixedStorageHandler::handle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 145 · function

```
void faiss::simd_result_handlers::FixedStorageHandler::handle(size_t q,size_t b,simd16uint16 d0,simd16uint16 d1)
```

AST · строки 145–148

```
146 Записывает в dis[q + i0][2 * b] значение d0
147 Записывает в dis[q + i0][2 * b + 1] значение d1
```

<a id="sym-1808929"></a>

## faiss::simd_result_handlers::FixedStorageHandler::set_block_origin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 150 · function

```
void faiss::simd_result_handlers::FixedStorageHandler::set_block_origin(size_t i0_in,size_t j0_in)
```

AST · строки 150–153

```
151 Записывает в this->i0 значение i0_in
152 Вызывает assert(j0_in == 0)
```

<a id="sym-1808930"></a>

## faiss::simd_result_handlers::FixedStorageHandler::to_other_handler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 156 · function

```
void faiss::simd_result_handlers::FixedStorageHandler::to_other_handler(OtherResultHandler & other) const
```

AST · строки 156–162

```
157 Цикл — for (int q = 0; q < NQ; q++)
158   Цикл — for (int b = 0; b < BB; b += 2)
159     Вызывает other.handle(q, b / 2, dis[q][b], dis[q][b + 1])
```

<a id="sym-1808931"></a>

## faiss::simd_result_handlers::FixedStorageHandler::~FixedStorageHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 164 · function

```
faiss::simd_result_handlers::FixedStorageHandler::~FixedStorageHandler()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1808932"></a>

## faiss::simd_result_handlers::ResultHandlerCompare::ResultHandlerCompare

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 179 · function

```
faiss::simd_result_handlers::ResultHandlerCompare::ResultHandlerCompare(size_t nq,size_t ntotal,const IDSelector * sel_in)
```

AST · строки 179–184

```
180 Инициализирует — : SIMDResultHandlerToFloat(nq, ntotal), sel{sel_in}
181 Записывает в this->is_CMax значение C::is_max
182 Записывает в this->sizeof_ids значение sizeof(typename C::TI)
183 Записывает в this->with_fields значение with_id_map
```

<a id="sym-1808933"></a>

## faiss::simd_result_handlers::ResultHandlerCompare::set_block_origin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 186 · function

```
void faiss::simd_result_handlers::ResultHandlerCompare::set_block_origin(size_t i0_in,size_t j0_in)
```

AST · строки 186–189

```
187 Записывает в this->i0 значение i0_in
188 Записывает в this->j0 значение j0_in
```

<a id="sym-1808934"></a>

## faiss::simd_result_handlers::ResultHandlerCompare::adjust_with_origin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 192 · function

```
void faiss::simd_result_handlers::ResultHandlerCompare::adjust_with_origin(size_t & q,simd16uint16 & d0,simd16uint16 & d1)
```

AST · строки 192–204

```
193 Обновляет q операцией += с i0
195 Если (dbias)
196   Объявляет — simd16uint16 dbias16(dbias[q]);
197   Обновляет d0 операцией += с dbias16
198   Обновляет d1 операцией += с dbias16
201 Если (with_id_map)
202   Записывает в q значение q_map[q]
```

<a id="sym-1808935"></a>

## faiss::simd_result_handlers::ResultHandlerCompare::adjust_id

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 207 · function

```
int64_t faiss::simd_result_handlers::ResultHandlerCompare::adjust_id(size_t b,size_t j)
```

AST · строки 207–213

```
208 Объявляет — int64_t idx = j0 + 32 * b + j;
209 Если (with_id_map)
210   Записывает в idx значение id_map[idx]
212 Возвращает idx
```

<a id="sym-1808936"></a>

## faiss::simd_result_handlers::ResultHandlerCompare::get_lt_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 217 · function

```
uint32_t faiss::simd_result_handlers::ResultHandlerCompare::get_lt_mask(uint16_t thr,size_t b,simd16uint16 d0,simd16uint16 d1)
```

AST · строки 217–244

```
222 Объявляет — simd16uint16 thr16(thr);
223 Объявляет — uint32_t lt_mask;
225 Объявляет — constexpr bool keep_min = C::is_max;
226 Если (keep_min)
227   Записывает в lt_mask значение ~cmp_ge32(d0, d1, thr16)
228 Иначе
229   Записывает в lt_mask значение ~cmp_le32(d0, d1, thr16)
232 Если (lt_mask == 0)
233   Возвращает 0
235 Объявляет — uint64_t idx = j0 + b * 32;
236 Если (idx + 32 > ntotal)
237   Если (idx >= ntotal)
238     Возвращает 0
240   Объявляет — int nbit = (ntotal - idx);
241   Обновляет lt_mask операцией &= с (uint32_t(1) << nbit) - 1
243 Возвращает lt_mask
```

<a id="sym-1808937"></a>

## faiss::simd_result_handlers::ResultHandlerCompare::~ResultHandlerCompare

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 246 · function

```
faiss::simd_result_handlers::ResultHandlerCompare::~ResultHandlerCompare()
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-1808938"></a>

## faiss::simd_result_handlers::SingleResultHandler::SingleResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 261 · function

```
faiss::simd_result_handlers::SingleResultHandler::SingleResultHandler(size_t nq,size_t ntotal,float * dis,int64_t * ids,const IDSelector * sel_in)
```

AST · строки 261–272

```
267 Инициализирует — : RHC(nq, ntotal, sel_in), idis(nq), dis(dis), ids(ids)
268 Цикл — for (size_t i = 0; i < nq; i++)
269   Записывает в ids[i] значение -1
270   Записывает в idis[i] значение C::neutral()
```

<a id="sym-1808939"></a>

## faiss::simd_result_handlers::SingleResultHandler::handle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 274 · function

```
void faiss::simd_result_handlers::SingleResultHandler::handle(size_t q,size_t b,simd16uint16 d0,simd16uint16 d1)
```

AST с фрагментами · строки 274–316

```
275 Если (this->disable)
276   Завершает вызов без значения
279 Вызывает this->adjust_with_origin(q, d0, d1)
281 Объявляет — uint32_t lt_mask = this->get_lt_mask(idis[q], b, d0, d1);
282 Если (!lt_mask)
283   Завершает вызов без значения
286 Вызывает ALIGNED(32)
286 Объявляет — uint16_t d32tab[32];
287 Вызывает d0.store(d32tab)
288 Вызывает d1.store(d32tab + 16)
290 Если (this->sel != nullptr)
291   Цикл с условием — while (lt_mask)
293     Объявляет — int j = __builtin_ctz(lt_mask);
294     Объявляет — auto real_idx = this->adjust_id(b, j);
295     Обновляет lt_mask операцией -= с 1 << j
296     Если (this->sel->is_member(real_idx))
297       Объявляет — T d = d32tab[j];
298       Если (C::cmp(idis[q], d))
299         Записывает в idis[q] значение d
300         Записывает в ids[q] значение real_idx
304 Иначе
305   Цикл с условием — while (lt_mask)
307     Объявляет — int j = __builtin_ctz(lt_mask);
308     Обновляет lt_mask операцией -= с 1 << j
309     Объявляет — T d = d32tab[j];
310     Если (C::cmp(idis[q], d))
311       Записывает в idis[q] значение d
312       Записывает в ids[q] значение this->adjust_id(b, j)
```

<a id="sym-1808940"></a>

## faiss::simd_result_handlers::SingleResultHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 318 · function

```
void faiss::simd_result_handlers::SingleResultHandler::end()
```

AST · строки 318–328

```
319 Цикл — for (size_t q = 0; q < this->nq; q++)
320   Если (!normalizers)
321     Записывает в dis[q] значение idis[q]
322   Иначе
323     Объявляет — float one_a = 1 / normalizers[2 * q];
324     Объявляет — float b = normalizers[2 * q + 1];
325     Записывает в dis[q] значение b + idis[q] * one_a
```

<a id="sym-1808941"></a>

## faiss::simd_result_handlers::HeapHandler::HeapHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 346 · function

```
faiss::simd_result_handlers::HeapHandler::HeapHandler(size_t nq,size_t ntotal,int64_t k,float * dis,int64_t * ids,const IDSelector * sel_in,const float * normalizers=nullptr)
```

AST · строки 346–359

```
354 Инициализирует — : RHC(nq, ntotal, sel_in), idis(nq * k, threshold_idis(dis, normalizers)), iids(nq * k, -1), dis(dis), ids(ids), k(k)
359 Пустое тело функции.
```

<a id="sym-1808942"></a>

## faiss::simd_result_handlers::HeapHandler::threshold_idis

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 361 · function

```
uint16_t faiss::simd_result_handlers::HeapHandler::threshold_idis(float * dis_in,const float * normalizers)
```

AST · строки 361–376

```
362 Если (dis_in[0] == std::numeric_limits<float>::max())
363   Возвращает std::numeric_limits<uint16_t>::max()
365 Если (dis_in[0] == std::numeric_limits<float>::lowest())
366   Возвращает 0
368 Если (normalizers)
369   Объявляет — float one_a = 1 / normalizers[0], b = normalizers[1];
370   Объявляет — float f = (dis_in[0] - b) / one_a;
371   Записывает в f значение C::is_max ? std::ceil(f) : std::floor(f)
372   Возвращает std::clamp<float>( f, 0, std::numeric_limits<uint16_t>::max())
375 Возвращает C::neutral()
```

<a id="sym-1808943"></a>

## faiss::simd_result_handlers::HeapHandler::handle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 378 · function

```
void faiss::simd_result_handlers::HeapHandler::handle(size_t q,size_t b,simd16uint16 d0,simd16uint16 d1)
```

AST с фрагментами · строки 378–430

```
379 Если (this->disable)
380   Завершает вызов без значения
383 Вызывает this->adjust_with_origin(q, d0, d1)
385 Объявляет — T* heap_dis = idis.data() + q * k;
386 Объявляет — TI* heap_ids = iids.data() + q * k;
388 Объявляет — uint16_t cur_thresh = heap_dis[0] < 65536 ? (uint16_t)(heap_dis[0]) : 0xffff;
392 Объявляет — uint32_t lt_mask = this->get_lt_mask(cur_thresh, b, d0, d1);
394 Если (!lt_mask)
395   Завершает вызов без значения
398 Вызывает ALIGNED(32)
398 Объявляет — uint16_t d32tab[32];
399 Вызывает d0.store(d32tab)
400 Вызывает d1.store(d32tab + 16)
402 Если (this->sel != nullptr)
403   Цикл с условием — while (lt_mask)
405     Объявляет — int j = __builtin_ctz(lt_mask);
406     Объявляет — auto real_idx = this->adjust_id(b, j);
407     Обновляет lt_mask операцией -= с 1 << j
408     Если (this->sel->is_member(real_idx))
409       Объявляет — T dis_2 = d32tab[j];
410       Если (C::cmp(heap_dis[0], dis_2))
411         Вызывает heap_replace_top<C>( k, heap_dis, heap_ids, dis_2, real_idx)
413         Операция — nup++
417 Иначе
418   Цикл с условием — while (lt_mask)
420     Объявляет — int j = __builtin_ctz(lt_mask);
421     Обновляет lt_mask операцией -= с 1 << j
422     Объявляет — T dis_2 = d32tab[j];
423     Если (C::cmp(heap_dis[0], dis_2))
424       Объявляет — int64_t idx = this->adjust_id(b, j);
425       Вызывает heap_replace_top<C>(k, heap_dis, heap_ids, dis_2, idx)
426       Операция — nup++
```

<a id="sym-1808944"></a>

## faiss::simd_result_handlers::HeapHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 432 · function

```
void faiss::simd_result_handlers::HeapHandler::end()
```

AST · строки 432–450

```
433 Цикл — for (size_t q = 0; q < this->nq; q++)
434   Объявляет — T* heap_dis_in = idis.data() + q * k;
435   Объявляет — TI* heap_ids_in = iids.data() + q * k;
436   Вызывает heap_reorder<C>(k, heap_dis_in, heap_ids_in)
437   Объявляет — float* heap_dis = dis + q * k;
438   Объявляет — int64_t* heap_ids = ids + q * k;
440   Объявляет — float one_a = 1.0, b = 0.0;
441   Если (normalizers)
442     Записывает в one_a значение 1 / normalizers[2 * q]
443     Записывает в b значение normalizers[2 * q + 1]
445   Цикл — for (int j = 0; j < k; j++)
446     Записывает в heap_dis[j] значение heap_dis_in[j] * one_a + b
447     Записывает в heap_ids[j] значение heap_ids_in[j]
```

<a id="sym-1808945"></a>

## faiss::simd_result_handlers::HeapHandler::num_updates

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 452 · function

```
size_t faiss::simd_result_handlers::HeapHandler::num_updates()
```

AST · строки 452–454

```
453 Возвращает nup
```

<a id="sym-1808946"></a>

## faiss::simd_result_handlers::ReservoirHandler::ReservoirHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 480 · function

```
faiss::simd_result_handlers::ReservoirHandler::ReservoirHandler(size_t nq,size_t ntotal,size_t k,size_t cap,float * dis,int64_t * ids,const IDSelector * sel_in)
```

AST · строки 480–502

```
488 Инициализирует — : RHC(nq, ntotal, sel_in), capacity((cap + 15) & ~15), dis(dis), ids(ids)
492 Вызывает assert(capacity % 16 == 0)
493 Вызывает all_ids.resize(nq * capacity)
494 Вызывает all_vals.resize(nq * capacity)
495 Цикл — for (size_t q = 0; q < nq; q++)
496   Вызывает reservoirs.emplace_back( k, capacity, all_vals.get() + q * capacity, all_ids.data() + q * capacity)
```

<a id="sym-1808947"></a>

## faiss::simd_result_handlers::ReservoirHandler::handle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 504 · function

```
void faiss::simd_result_handlers::ReservoirHandler::handle(size_t q,size_t b,simd16uint16 d0,simd16uint16 d1)
```

AST с фрагментами · строки 504–540

```
505 Если (this->disable)
506   Завершает вызов без значения
508 Вызывает this->adjust_with_origin(q, d0, d1)
510 Объявляет — ReservoirTopN<C>& res = reservoirs[q];
511 Объявляет — uint32_t lt_mask = this->get_lt_mask(res.threshold, b, d0, d1);
513 Если (!lt_mask)
514   Завершает вызов без значения
516 Вызывает ALIGNED(32)
516 Объявляет — uint16_t d32tab[32];
517 Вызывает d0.store(d32tab)
518 Вызывает d1.store(d32tab + 16)
520 Если (this->sel != nullptr)
521   Цикл с условием — while (lt_mask)
523     Объявляет — int j = __builtin_ctz(lt_mask);
524     Объявляет — auto real_idx = this->adjust_id(b, j);
525     Обновляет lt_mask операцией -= с 1 << j
526     Если (this->sel->is_member(real_idx))
527       Объявляет — T dis_2 = d32tab[j];
528       Вызывает res.add(dis_2, real_idx)
531 Иначе
532   Цикл с условием — while (lt_mask)
534     Объявляет — int j = __builtin_ctz(lt_mask);
535     Обновляет lt_mask операцией -= с 1 << j
536     Объявляет — T dis_2 = d32tab[j];
537     Вызывает res.add(dis_2, this->adjust_id(b, j))
```

<a id="sym-1808948"></a>

## faiss::simd_result_handlers::ReservoirHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 542 · function

```
void faiss::simd_result_handlers::ReservoirHandler::end()
```

AST · строки 542–579

```
543 Операция — using Cf = typename std::conditional< C::is_max, CMax<float, int64_t>, CMin<float, int64_t>>::type;
548 Объявляет — std::vector<int> perm(reservoirs[0].n);
549 Цикл — for (size_t q = 0; q < reservoirs.size(); q++)
550   Объявляет — ReservoirTopN<C>& res = reservoirs[q];
551   Объявляет — size_t n = res.n;
553   Если (res.i > res.n)
554     Вызывает res.shrink()
556   Объявляет — int64_t* heap_ids = ids + q * n;
557   Объявляет — float* heap_dis = dis + q * n;
559   Объявляет — float one_a = 1.0, b = 0.0;
560   Если (normalizers)
561     Записывает в one_a значение 1 / normalizers[2 * q]
562     Записывает в b значение normalizers[2 * q + 1]
564   Цикл — for (size_t i = 0; i < res.i; i++)
565     Записывает в perm[i] значение i
568   Вызывает std::sort(perm.begin(), perm.begin() + res.i, [&res](int i, int j) { return C::cmp(res.vals[j], res.vals[i]); })
571   Цикл — for (size_t i = 0; i < res.i; i++)
572     Записывает в heap_dis[i] значение res.vals[perm[i]] * one_a + b
573     Записывает в heap_ids[i] значение res.ids[perm[i]]
577   Вызывает heap_heapify<Cf>(n - res.i, heap_dis + res.i, heap_ids + res.i)
```

<a id="sym-1808949"></a>

## faiss::simd_result_handlers::ReservoirHandler::end::__anon8f03ea5f0102

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 568 · function

```
faiss::simd_result_handlers::ReservoirHandler::end::__anon8f03ea5f0102(int i, int j)
```

Лямбда AST · строки 568–570

```
568 Захват лямбды — [&res]
569 Возвращает C::cmp(res.vals[j], res.vals[i])
```

<a id="sym-1808950"></a>

## faiss::simd_result_handlers::RangeHandler::RangeHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 609 · function

```
faiss::simd_result_handlers::RangeHandler::RangeHandler(RangeSearchResult & rres,float radius,size_t ntotal,const IDSelector * sel_in)
```

AST · строки 609–617

```
614 Инициализирует — : RHC(rres.nq, ntotal, sel_in), rres(rres), radius(radius)
615 Вызывает thresholds.resize(nq)
616 Вызывает n_per_query.resize(nq + 1)
```

<a id="sym-1808951"></a>

## faiss::simd_result_handlers::RangeHandler::begin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 619 · function

```
void faiss::simd_result_handlers::RangeHandler::begin(const float * norms)
```

AST · строки 619–625

```
620 Записывает в normalizers значение norms
621 Цикл — for (int q = 0; q < nq; ++q)
622   Записывает в thresholds[q] значение int(normalizers[2 * q] * (radius - normalizers[2 * q + 1]))
```

<a id="sym-1808952"></a>

## faiss::simd_result_handlers::RangeHandler::handle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 627 · function

```
void faiss::simd_result_handlers::RangeHandler::handle(size_t q,size_t b,simd16uint16 d0,simd16uint16 d1)
```

AST с фрагментами · строки 627–665

```
628 Если (this->disable)
629   Завершает вызов без значения
631 Вызывает this->adjust_with_origin(q, d0, d1)
633 Объявляет — uint32_t lt_mask = this->get_lt_mask(thresholds[q], b, d0, d1);
635 Если (!lt_mask)
636   Завершает вызов без значения
638 Вызывает ALIGNED(32)
638 Объявляет — uint16_t d32tab[32];
639 Вызывает d0.store(d32tab)
640 Вызывает d1.store(d32tab + 16)
642 Если (this->sel != nullptr)
643   Цикл с условием — while (lt_mask)
645     Объявляет — int j = __builtin_ctz(lt_mask);
646     Обновляет lt_mask операцией -= с 1 << j
648     Объявляет — auto real_idx = this->adjust_id(b, j);
649     Если (this->sel->is_member(real_idx))
650       Объявляет — T dis = d32tab[j];
651       Операция — n_per_query[q]++
652       Вызывает triplets.push_back({idx_t(q + q0), real_idx, dis})
655 Иначе
656   Цикл с условием — while (lt_mask)
658     Объявляет — int j = __builtin_ctz(lt_mask);
659     Обновляет lt_mask операцией -= с 1 << j
660     Объявляет — T dis = d32tab[j];
661     Операция — n_per_query[q]++
662     Вызывает triplets.push_back({idx_t(q + q0), this->adjust_id(b, j), dis})
```

<a id="sym-1808953"></a>

## faiss::simd_result_handlers::RangeHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 667 · function

```
void faiss::simd_result_handlers::RangeHandler::end()
```

AST · строки 667–686

```
668 Вызывает memcpy(rres.lims, n_per_query.data(), sizeof(n_per_query[0]) * nq)
669 Вызывает rres.do_allocation()
670 Цикл — for (auto it = triplets.begin(); it != triplets.end(); ++it)
671   Объявляет — size_t& l = rres.lims[it->q];
672   Записывает в rres.distances[l] значение it->dis
673   Записывает в rres.labels[l] значение it->b
674   Операция — l++
676 Вызывает memmove(rres.lims + 1, rres.lims, sizeof(*rres.lims) * rres.nq)
677 Записывает в rres.lims[0] значение 0
679 Цикл — for (int q = 0; q < nq; q++)
680   Объявляет — float one_a = 1 / normalizers[2 * q];
681   Объявляет — float b = normalizers[2 * q + 1];
682   Цикл — for (size_t i = rres.lims[q]; i < rres.lims[q + 1]; i++)
683     Записывает в rres.distances[i] значение rres.distances[i] * one_a + b
```

<a id="sym-1808954"></a>

## faiss::simd_result_handlers::PartialRangeHandler::PartialRangeHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 702 · function

```
faiss::simd_result_handlers::PartialRangeHandler::PartialRangeHandler(RangeSearchPartialResult & pres,float radius,size_t ntotal,size_t q0,size_t q1,const IDSelector * sel_in)
```

AST · строки 702–713

```
709 Инициализирует — : RangeHandler<C, with_id_map>(*pres.res, radius, ntotal, sel_in), pres(pres)
711 Записывает в nq значение q1 - q0
712 Записывает в this->q0 значение q0
```

<a id="sym-1808955"></a>

## faiss::simd_result_handlers::PartialRangeHandler::shift_n_per_query

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 716 · function

```
void faiss::simd_result_handlers::PartialRangeHandler::shift_n_per_query()
```

AST · строки 716–721

```
717 Вызывает memmove(n_per_query.data() + 1, n_per_query.data(), nq * sizeof(n_per_query[0]))
720 Записывает в n_per_query[0] значение 0
```

<a id="sym-1808956"></a>

## faiss::simd_result_handlers::PartialRangeHandler::end

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 724 · function

```
void faiss::simd_result_handlers::PartialRangeHandler::end()
```

AST · строки 724–748

```
725 Объявляет — std::vector<typename RHC::Triplet> sorted_triplets(triplets.size());
726 Цикл — for (int q = 0; q < nq; q++)
727   Обновляет n_per_query[q + 1] операцией += с n_per_query[q]
729 Вызывает shift_n_per_query()
731 Цикл — for (size_t i = 0; i < triplets.size(); i++)
732   Записывает в sorted_triplets[n_per_query[triplets[i].q - q0]++] значение triplets[i]
734 Вызывает shift_n_per_query()
736 Объявляет — size_t* lims = n_per_query.data();
738 Цикл — for (int q = 0; q < nq; q++)
739   Объявляет — float one_a = 1 / normalizers[2 * q];
740   Объявляет — float b = normalizers[2 * q + 1];
741   Объявляет — RangeQueryResult& qres = pres.new_result(q + q0);
742   Цикл — for (size_t i = lims[q]; i < lims[q + 1]; i++)
743     Вызывает qres.add( sorted_triplets[i].dis * one_a + b, sorted_triplets[i].b)
```

<a id="sym-1808957"></a>

## faiss::simd_result_handlers::dispatch_SIMDResultHandler_fixedCW

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 760 · function

```
void faiss::simd_result_handlers::dispatch_SIMDResultHandler_fixedCW(SIMDResultHandler & res,Consumer & consumer,Types...args)
```

AST · строки 760–777

```
764 Если (auto resh = dynamic_cast<SingleResultHandler<C, W>*>(&res))
765   Вызывает consumer.template f<SingleResultHandler<C, W>>(*resh, args...)
766 Иначе
766   Если (auto resh_2 = dynamic_cast<HeapHandler<C, W>*>(&res))
767     Вызывает consumer.template f<HeapHandler<C, W>>(*resh_2, args...)
768   Иначе
768     Если (auto resh_2 = dynamic_cast<ReservoirHandler<C, W>*>(&res))
769       Вызывает consumer.template f<ReservoirHandler<C, W>>(*resh_2, args...)
770     Иначе
771       Вызывает FAISS_THROW_IF_NOT_FMT( simd_result_handlers_accept_virtual, "Running virtual handler for %s", typeid(res).name())
775       Вызывает consumer.template f<SIMDResultHandler>(res, args...)
```

<a id="sym-1808958"></a>

## faiss::simd_result_handlers::dispatch_SIMDResultHandler_fixedC

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 780 · function

```
void faiss::simd_result_handlers::dispatch_SIMDResultHandler_fixedC(SIMDResultHandler & res,Consumer & consumer,Types...args)
```

AST · строки 780–789

```
784 Если (res.with_fields)
785   Вызывает dispatch_SIMDResultHandler_fixedCW<C, true>(res, consumer, args...)
786 Иначе
787   Вызывает dispatch_SIMDResultHandler_fixedCW<C, false>(res, consumer, args...)
```

<a id="sym-1808959"></a>

## faiss::simd_result_handlers::dispatch_SIMDResultHandler

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/simd_result_handlers.h, строка 792 · function

```
void faiss::simd_result_handlers::dispatch_SIMDResultHandler(SIMDResultHandler & res,Consumer & consumer,Types...args)
```

AST · строки 792–827

```
796 Если (res.sizeof_ids == 0)
797   Если (auto resh = dynamic_cast<StoreResultHandler*>(&res))
798     Вызывает consumer.template f<StoreResultHandler>(*resh, args...)
799   Иначе
799     Если (auto resh_2 = dynamic_cast<DummyResultHandler*>(&res))
800       Вызывает consumer.template f<DummyResultHandler>(*resh_2, args...)
801     Иначе
802       Вызывает FAISS_THROW_IF_NOT_FMT( simd_result_handlers_accept_virtual, "Running virtual handler for %s", typeid(res).name())
806       Вызывает consumer.template f<SIMDResultHandler>(res, args...)
808 Иначе
808   Если (res.sizeof_ids == sizeof(int))
809     Если (res.is_CMax)
810       Вызывает dispatch_SIMDResultHandler_fixedC<CMax<uint16_t, int>>( res, consumer, args...)
812     Иначе
813       Вызывает dispatch_SIMDResultHandler_fixedC<CMin<uint16_t, int>>( res, consumer, args...)
816   Иначе
816     Если (res.sizeof_ids == sizeof(int64_t))
817       Если (res.is_CMax)
818         Вызывает dispatch_SIMDResultHandler_fixedC<CMax<uint16_t, int64_t>>( res, consumer, args...)
820       Иначе
821         Вызывает dispatch_SIMDResultHandler_fixedC<CMin<uint16_t, int64_t>>( res, consumer, args...)
824     Иначе
825       Вызывает FAISS_THROW_FMT("Unknown id size %d", res.sizeof_ids)
```

<a id="sym-1808960"></a>

## faiss::ZeroCopyIOReader::ZeroCopyIOReader

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/zerocopy_io.h, строка 22 · prototype

```
faiss::ZeroCopyIOReader::ZeroCopyIOReader(const uint8_t * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808961"></a>

## faiss::ZeroCopyIOReader::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/zerocopy_io.h, строка 25 · prototype

```
void faiss::ZeroCopyIOReader::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808962"></a>

## faiss::ZeroCopyIOReader::get_data_view

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/zerocopy_io.h, строка 26 · prototype

```
size_t faiss::ZeroCopyIOReader::get_data_view(void ** ptr,size_t size,size_t nitems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808963"></a>

## faiss::ZeroCopyIOReader::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/zerocopy_io.h, строка 27 · prototype

```
size_t faiss::ZeroCopyIOReader::operator ()(void * ptr,size_t size,size_t nitems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808964"></a>

## faiss::ZeroCopyIOReader::filedescriptor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/impl/zerocopy_io.h, строка 29 · prototype

```
int faiss::ZeroCopyIOReader::filedescriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808965"></a>

## faiss::index_factory

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_factory.h, строка 17 · prototype

```
Index * faiss::index_factory(int d,const char * description,MetricType metric=METRIC_L2,bool own_invlists=true)
```

Комментарий исходника

```
Build an index with the sequence of processing steps described in
 the string.
```

<a id="sym-1808966"></a>

## faiss::index_binary_factory

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_factory.h, строка 28 · prototype

```
IndexBinary * faiss::index_binary_factory(int d,const char * description,bool own_invlists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808967"></a>

## faiss::write_index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 36 · prototype

```
void faiss::write_index(const Index * idx,const char * fname,int io_flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808968"></a>

## faiss::write_index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 37 · prototype

```
void faiss::write_index(const Index * idx,FILE * f,int io_flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808969"></a>

## faiss::write_index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 38 · prototype

```
void faiss::write_index(const Index * idx,IOWriter * writer,int io_flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808970"></a>

## faiss::write_index_binary

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 40 · prototype

```
void faiss::write_index_binary(const IndexBinary * idx,const char * fname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808971"></a>

## faiss::write_index_binary

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 41 · prototype

```
void faiss::write_index_binary(const IndexBinary * idx,FILE * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808972"></a>

## faiss::write_index_binary

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 42 · prototype

```
void faiss::write_index_binary(const IndexBinary * idx,IOWriter * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808973"></a>

## faiss::read_index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 67 · prototype

```
Index * faiss::read_index(const char * fname,int io_flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808974"></a>

## faiss::read_index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 68 · prototype

```
Index * faiss::read_index(FILE * f,int io_flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808975"></a>

## faiss::read_index

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 69 · prototype

```
Index * faiss::read_index(IOReader * reader,int io_flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808976"></a>

## faiss::read_index_binary

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 71 · prototype

```
IndexBinary * faiss::read_index_binary(const char * fname,int io_flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808977"></a>

## faiss::read_index_binary

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 72 · prototype

```
IndexBinary * faiss::read_index_binary(FILE * f,int io_flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808978"></a>

## faiss::read_index_binary

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 73 · prototype

```
IndexBinary * faiss::read_index_binary(IOReader * reader,int io_flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808979"></a>

## faiss::write_VectorTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 75 · prototype

```
void faiss::write_VectorTransform(const VectorTransform * vt,const char * fname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808980"></a>

## faiss::write_VectorTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 76 · prototype

```
void faiss::write_VectorTransform(const VectorTransform * vt,IOWriter * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808981"></a>

## faiss::read_VectorTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 78 · prototype

```
VectorTransform * faiss::read_VectorTransform(const char * fname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808982"></a>

## faiss::read_VectorTransform

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 79 · prototype

```
VectorTransform * faiss::read_VectorTransform(IOReader * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808983"></a>

## faiss::read_ProductQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 81 · prototype

```
ProductQuantizer * faiss::read_ProductQuantizer(const char * fname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808984"></a>

## faiss::read_ProductQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 82 · prototype

```
ProductQuantizer * faiss::read_ProductQuantizer(IOReader * reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808985"></a>

## faiss::write_ProductQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 84 · prototype

```
void faiss::write_ProductQuantizer(const ProductQuantizer * pq,const char * fname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808986"></a>

## faiss::write_ProductQuantizer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 85 · prototype

```
void faiss::write_ProductQuantizer(const ProductQuantizer * pq,IOWriter * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808987"></a>

## faiss::write_InvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 87 · prototype

```
void faiss::write_InvertedLists(const InvertedLists * ils,IOWriter * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808988"></a>

## faiss::read_InvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/index_io.h, строка 88 · prototype

```
InvertedLists * faiss::read_InvertedLists(IOReader * reader,int io_flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808989"></a>

## faiss::BlockInvertedLists::BlockInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 43 · prototype

```
faiss::BlockInvertedLists::BlockInvertedLists(size_t nlist,size_t vec_per_block,size_t block_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808990"></a>

## faiss::BlockInvertedLists::BlockInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 44 · prototype

```
faiss::BlockInvertedLists::BlockInvertedLists(size_t nlist,const CodePacker * packer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1808991"></a>

## faiss::BlockInvertedLists::BlockInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 46 · prototype

```
faiss::BlockInvertedLists::BlockInvertedLists()
```

Реализация для этой записи пока не установлена.

<a id="sym-1808992"></a>

## faiss::BlockInvertedLists::list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 48 · prototype

```
size_t faiss::BlockInvertedLists::list_size(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808993"></a>

## faiss::BlockInvertedLists::get_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 49 · prototype

```
const uint8_t * faiss::BlockInvertedLists::get_codes(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808994"></a>

## faiss::BlockInvertedLists::get_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 50 · prototype

```
const idx_t * faiss::BlockInvertedLists::get_ids(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1808995"></a>

## faiss::BlockInvertedLists::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 52 · prototype

```
size_t faiss::BlockInvertedLists::remove_ids(const IDSelector & sel)
```

Комментарий исходника

```
remove ids from the InvertedLists
```

<a id="sym-1808996"></a>

## faiss::BlockInvertedLists::add_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 57 · prototype

```
size_t faiss::BlockInvertedLists::add_entries(size_t list_no,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Комментарий исходника

```
works only on empty BlockInvertedLists
the codes should be of size ceil(n_entry / n_per_block) * block_size
and padded with 0s
```

<a id="sym-1808997"></a>

## faiss::BlockInvertedLists::update_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 64 · prototype

```
void faiss::BlockInvertedLists::update_entries(size_t list_no,size_t offset,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Комментарий исходника

```
not implemented
```

<a id="sym-1808998"></a>

## faiss::BlockInvertedLists::resize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 72 · prototype

```
void faiss::BlockInvertedLists::resize(size_t list_no,size_t new_size)
```

Комментарий исходника

```
also pads new data with 0s
```

<a id="sym-1808999"></a>

## faiss::BlockInvertedListsIOHook::BlockInvertedListsIOHook

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 78 · prototype

```
faiss::BlockInvertedListsIOHook::BlockInvertedListsIOHook()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809000"></a>

## faiss::BlockInvertedListsIOHook::write

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 79 · prototype

```
void faiss::BlockInvertedListsIOHook::write(const InvertedLists * ils,IOWriter * f) const
```

Реализация для этой записи пока не установлена.

