# Записи 703001–704000

[По модулям](README.md) · [Предыдущий том](symbols-0703.md) · [Следующий том](symbols-0705.md)

<a id="sym-703001"></a>

## cvFlushSeqWriter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1660 · prototype

```
void cvFlushSeqWriter(CvSeqWriter * writer)
```

Комментарий исходника

```
Updates sequence header. May be useful to get access to some of previously
written elements via cvGetSeqElem or sequence reader
```

<a id="sym-703002"></a>

## cvGetSeqReaderPos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1670 · prototype

```
int cvGetSeqReaderPos(CvSeqReader * reader)
```

Комментарий исходника

```
Returns current sequence reader position (currently observed sequence element)
```

<a id="sym-703003"></a>

## cvCvtSeqToArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1679 · prototype

```
void * cvCvtSeqToArray(const CvSeq * seq,void * elements,CvSlice slice CV_DEFAULT (CV_WHOLE_SEQ))
```

Комментарий исходника

```
Copies sequence content to a continuous piece of memory
```

<a id="sym-703004"></a>

## cvMakeSeqHeaderForArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1685 · prototype

```
CvSeq * cvMakeSeqHeaderForArray(int seq_type,int header_size,int elem_size,void * elements,int total,CvSeq * seq,CvSeqBlock * block)
```

Комментарий исходника

```
Creates sequence header for array.
After that all the operations on sequences that do not alter the content
can be applied to the resultant sequence
```

<a id="sym-703005"></a>

## cvCloneSeq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1694 · function

```
CV_INLINE CvSeq * cvCloneSeq(const CvSeq * seq,CvMemStorage * storage CV_DEFAULT (NULL))
```

Возвращает результат cvSeqSlice с аргументами  seq, CV_WHOLE_SEQ, storage, 1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1694–1697

```
1696 Возвращает cvSeqSlice( seq, CV_WHOLE_SEQ, storage, 1 )
```

<a id="sym-703006"></a>

## cvSeqRemoveSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1700 · prototype

```
void cvSeqRemoveSlice(CvSeq * seq,CvSlice slice)
```

Комментарий исходника

```
Removes sequence slice
```

<a id="sym-703007"></a>

## cvSeqInsertSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1703 · prototype

```
void cvSeqInsertSlice(CvSeq * seq,int before_index,const CvArr * from_arr)
```

Комментарий исходника

```
Inserts a sequence or array into another sequence
```

<a id="sym-703008"></a>

## cvSeqSort

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1709 · prototype

```
void cvSeqSort(CvSeq * seq,CvCmpFunc func,void * userdata CV_DEFAULT (NULL))
```

Комментарий исходника

```
Sorts sequence in-place given element comparison function
```

<a id="sym-703009"></a>

## cvSeqSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1712 · prototype

```
schar * cvSeqSearch(CvSeq * seq,const void * elem,CvCmpFunc func,int is_sorted,int * elem_idx,void * userdata CV_DEFAULT (NULL))
```

Комментарий исходника

```
Finds element in a [sorted] sequence
```

<a id="sym-703010"></a>

## cvSeqInvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1717 · prototype

```
void cvSeqInvert(CvSeq * seq)
```

Комментарий исходника

```
Reverses order of sequence elements in-place
```

<a id="sym-703011"></a>

## cvSeqPartition

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1720 · prototype

```
int cvSeqPartition(const CvSeq * seq,CvMemStorage * storage,CvSeq ** labels,CvCmpFunc is_equal,void * userdata)
```

Комментарий исходника

```
Splits sequence into one or more equivalence classes using the specified criteria
```

<a id="sym-703012"></a>

## cvChangeSeqBlock

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1724 · prototype

```
void cvChangeSeqBlock(void * reader,int direction)
```

Комментарий исходника

```
********** Internal sequence functions ***********
```

<a id="sym-703013"></a>

## cvCreateSeqBlock

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1725 · prototype

```
void cvCreateSeqBlock(CvSeqWriter * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-703014"></a>

## cvCreateSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1729 · prototype

```
CvSet * cvCreateSet(int set_flags,int header_size,int elem_size,CvMemStorage * storage)
```

Комментарий исходника

```
Creates a new set
```

<a id="sym-703015"></a>

## cvSetAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1733 · prototype

```
int cvSetAdd(CvSet * set_header,CvSetElem * elem CV_DEFAULT (NULL),CvSetElem ** inserted_elem CV_DEFAULT (NULL))
```

Комментарий исходника

```
Adds new element to the set and returns pointer to it
```

<a id="sym-703016"></a>

## cvSetNew

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1737 · function

```
CV_INLINE CvSetElem * cvSetNew(CvSet * set_header)
```

AST · строки 1737–1749

```
1739 Объявляет — CvSetElem* elem = set_header->free_elems;
1740 Если ( elem )
1742   Записывает в set_header->free_elems значение elem->next_free
1743   Записывает в elem->flags значение elem->flags & CV_SET_ELEM_IDX_MASK
1744   Операция — set_header->active_count++
1746 Иначе
1747   Вызывает cvSetAdd( set_header, NULL, &elem )
1748 Возвращает elem
```

<a id="sym-703017"></a>

## cvSetRemoveByPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1752 · function

```
CV_INLINE void cvSetRemoveByPtr(CvSet * set_header,void * elem)
```

AST · строки 1752–1760

```
1754 Объявляет — CvSetElem* _elem = (CvSetElem*)elem;
1755 Вызывает assert( _elem->flags >= 0 /*&& (elem->flags & CV_SET_ELEM_IDX_MASK) < set_header->total*/ )
1756 Записывает в _elem->next_free значение set_header->free_elems
1757 Записывает в _elem->flags значение (_elem->flags & CV_SET_ELEM_IDX_MASK) | CV_SET_ELEM_FREE_FLAG
1758 Записывает в set_header->free_elems значение _elem
1759 Операция — set_header->active_count--
```

<a id="sym-703018"></a>

## cvSetRemove

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1763 · prototype

```
void cvSetRemove(CvSet * set_header,int index)
```

Комментарий исходника

```
Removes element from the set by its index
```

<a id="sym-703019"></a>

## cvGetSetElem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1767 · function

```
CV_INLINE CvSetElem * cvGetSetElem(const CvSet * set_header,int idx)
```

AST · строки 1767–1771

```
1769 Объявляет — CvSetElem* elem = (CvSetElem*)(void *)cvGetSeqElem( (CvSeq*)set_header, idx );
1770 Возвращает elem && CV_IS_SET_ELEM( elem ) ? elem : 0
```

<a id="sym-703020"></a>

## cvClearSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1774 · prototype

```
void cvClearSet(CvSet * set_header)
```

Комментарий исходника

```
Removes all the elements from the set
```

<a id="sym-703021"></a>

## cvCreateGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1777 · prototype

```
CvGraph * cvCreateGraph(int graph_flags,int header_size,int vtx_size,int edge_size,CvMemStorage * storage)
```

Комментарий исходника

```
Creates new graph
```

<a id="sym-703022"></a>

## cvGraphAddVtx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1782 · prototype

```
int cvGraphAddVtx(CvGraph * graph,const CvGraphVtx * vtx CV_DEFAULT (NULL),CvGraphVtx ** inserted_vtx CV_DEFAULT (NULL))
```

Комментарий исходника

```
Adds new vertex to the graph
```

<a id="sym-703023"></a>

## cvGraphRemoveVtx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1787 · prototype

```
int cvGraphRemoveVtx(CvGraph * graph,int index)
```

Комментарий исходника

```
Removes vertex from the graph together with all incident edges
```

<a id="sym-703024"></a>

## cvGraphRemoveVtxByPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1788 · prototype

```
int cvGraphRemoveVtxByPtr(CvGraph * graph,CvGraphVtx * vtx)
```

Реализация для этой записи пока не установлена.

<a id="sym-703025"></a>

## cvGraphAddEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1795 · prototype

```
int cvGraphAddEdge(CvGraph * graph,int start_idx,int end_idx,const CvGraphEdge * edge CV_DEFAULT (NULL),CvGraphEdge ** inserted_edge CV_DEFAULT (NULL))
```

Комментарий исходника

```
Link two vertices specified by indices or pointers if they
are not connected or return pointer to already existing edge
connecting the vertices.
Functions return 1 if a new edge was created, 0 otherwise
```

<a id="sym-703026"></a>

## cvGraphAddEdgeByPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1800 · prototype

```
int cvGraphAddEdgeByPtr(CvGraph * graph,CvGraphVtx * start_vtx,CvGraphVtx * end_vtx,const CvGraphEdge * edge CV_DEFAULT (NULL),CvGraphEdge ** inserted_edge CV_DEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-703027"></a>

## cvGraphRemoveEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1806 · prototype

```
void cvGraphRemoveEdge(CvGraph * graph,int start_idx,int end_idx)
```

Комментарий исходника

```
Remove edge connecting two vertices
```

<a id="sym-703028"></a>

## cvGraphRemoveEdgeByPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1807 · prototype

```
void cvGraphRemoveEdgeByPtr(CvGraph * graph,CvGraphVtx * start_vtx,CvGraphVtx * end_vtx)
```

Реализация для этой записи пока не установлена.

<a id="sym-703029"></a>

## cvFindGraphEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1811 · prototype

```
CvGraphEdge * cvFindGraphEdge(const CvGraph * graph,int start_idx,int end_idx)
```

Комментарий исходника

```
Find edge connecting two vertices
```

<a id="sym-703030"></a>

## cvFindGraphEdgeByPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1812 · prototype

```
CvGraphEdge * cvFindGraphEdgeByPtr(const CvGraph * graph,const CvGraphVtx * start_vtx,const CvGraphVtx * end_vtx)
```

Реализация для этой записи пока не установлена.

<a id="sym-703031"></a>

## cvClearGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1819 · prototype

```
void cvClearGraph(CvGraph * graph)
```

Комментарий исходника

```
Remove all vertices and edges from the graph
```

<a id="sym-703032"></a>

## cvGraphVtxDegree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1823 · prototype

```
int cvGraphVtxDegree(const CvGraph * graph,int vtx_idx)
```

Комментарий исходника

```
Count number of edges incident to the vertex
```

<a id="sym-703033"></a>

## cvGraphVtxDegreeByPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1824 · prototype

```
int cvGraphVtxDegreeByPtr(const CvGraph * graph,const CvGraphVtx * vtx)
```

Реализация для этой записи пока не установлена.

<a id="sym-703034"></a>

## cvCreateGraphScanner

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1874 · prototype

```
CvGraphScanner * cvCreateGraphScanner(CvGraph * graph,CvGraphVtx * vtx CV_DEFAULT (NULL),int mask CV_DEFAULT (CV_GRAPH_ALL_ITEMS))
```

Комментарий исходника

```
Creates new graph scanner.
```

<a id="sym-703035"></a>

## cvReleaseGraphScanner

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1879 · prototype

```
void cvReleaseGraphScanner(CvGraphScanner ** scanner)
```

Комментарий исходника

```
Releases graph scanner.
```

<a id="sym-703036"></a>

## cvNextGraphItem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1882 · prototype

```
int cvNextGraphItem(CvGraphScanner * scanner)
```

Комментарий исходника

```
Get next graph element
```

<a id="sym-703037"></a>

## cvCloneGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1885 · prototype

```
CvGraph * cvCloneGraph(const CvGraph * graph,CvMemStorage * storage)
```

Комментарий исходника

```
Creates a copy of graph
```

<a id="sym-703038"></a>

## cvLUT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1890 · prototype

```
void cvLUT(const CvArr * src,CvArr * dst,const CvArr * lut)
```

Комментарий исходника

```
Does look-up transformation. Elements of the source array
(that should be 8uC1 or 8sC1) are used as indexes in lutarr 256-element table
```

<a id="sym-703039"></a>

## cvInitTreeNodeIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1902 · prototype

```
void cvInitTreeNodeIterator(CvTreeNodeIterator * tree_iterator,const void * first,int max_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-703040"></a>

## cvNextTreeNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1904 · prototype

```
void * cvNextTreeNode(CvTreeNodeIterator * tree_iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-703041"></a>

## cvPrevTreeNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1905 · prototype

```
void * cvPrevTreeNode(CvTreeNodeIterator * tree_iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-703042"></a>

## cvInsertNodeIntoTree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1910 · prototype

```
void cvInsertNodeIntoTree(void * node,void * parent,void * frame)
```

Комментарий исходника

```
Inserts sequence into tree with specified "parent" sequence.
If parent is equal to frame (e.g. the most external contour),
then added contour will have null pointer to parent.
```

<a id="sym-703043"></a>

## cvRemoveNodeFromTree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1913 · prototype

```
void cvRemoveNodeFromTree(void * node,void * frame)
```

Комментарий исходника

```
Removes contour from tree (together with the contour children).
```

<a id="sym-703044"></a>

## cvTreeToNodeSeq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1917 · prototype

```
CvSeq * cvTreeToNodeSeq(const void * first,int header_size,CvMemStorage * storage)
```

Комментарий исходника

```
Gathers pointers to all the sequences,
accessible from the `first`, to the single sequence
```

<a id="sym-703045"></a>

## cvUseOptimized

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1933 · prototype

```
int cvUseOptimized(int on_off)
```

Комментарий исходника

```
Loads optimized functions from IPP, MKL etc. or switches back to pure C code
```

<a id="sym-703046"></a>

## cvSetIPLAllocators

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1959 · prototype

```
void cvSetIPLAllocators(Cv_iplCreateImageHeader create_header,Cv_iplAllocateImageData allocate_data,Cv_iplDeallocate deallocate,Cv_iplCreateROI create_roi,Cv_iplCloneImage clone_image)
```

Комментарий исходника

```
@brief Makes OpenCV use IPL functions for allocating IplImage and IplROI structures.

Normally, the function is not called directly. Instead, a simple macro
CV_TURN_ON_IPL_COMPATIBILITY() is used that calls cvSetIPLAllocators and passes there pointers
to IPL allocation functions. :
@code
...
CV_TURN_ON_IPL_COMPATIBILITY()
...
@endcode
@param create_header pointer to a function, creating IPL image header.
@param allocate_data pointer to a function, allocating IPL image data.
@param deallocate pointer to a function, deallocating IPL image.
@param create_roi pointer to a function, creating IPL image ROI (i.e. Region of Interest).
@param clone_image pointer to a function, cloning an IPL image.
```

<a id="sym-703047"></a>

## cvRelease

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2567 · prototype

```
void cvRelease(void ** struct_ptr)
```

Комментарий исходника

```
@brief Releases an object.

The function finds the type of a given object and calls release with the double pointer.
@param struct_ptr Double pointer to the object
```

<a id="sym-703048"></a>

## cvClone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2576 · prototype

```
void * cvClone(const void * struct_ptr)
```

Комментарий исходника

```
@brief Makes a clone of an object.

The function finds the type of a given object and calls clone with the passed object. Of course, if
you know the object type, for example, struct_ptr is CvMat\*, it is faster to call the specific
function, like cvCloneMat.
@param struct_ptr The object to clone
```

<a id="sym-703049"></a>

## cvGetTickCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2582 · prototype

```
int64 cvGetTickCount(void)
```

Комментарий исходника

```
helper functions for RNG initialization and accurate time measurement:
uses internal clock counter on x86
```

<a id="sym-703050"></a>

## cvGetTickFrequency

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2583 · prototype

```
double cvGetTickFrequency(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-703051"></a>

## cvCheckHardwareSupport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2587 · prototype

```
int cvCheckHardwareSupport(int feature)
```

Реализация для этой записи пока не установлена.

<a id="sym-703052"></a>

## cvGetNumThreads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2592 · prototype

```
int cvGetNumThreads(void)
```

Комментарий исходника

```
retrieve/set the number of threads used in OpenMP implementations
```

<a id="sym-703053"></a>

## cvGetThreadNum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2595 · prototype

```
int cvGetThreadNum(void)
```

Комментарий исходника

```
get index of the thread being executed
```

<a id="sym-703054"></a>

## cvGetErrStatus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2601 · prototype

```
int cvGetErrStatus(void)
```

Комментарий исходника

```
Get current OpenCV error status
```

<a id="sym-703055"></a>

## cvSetErrStatus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2604 · prototype

```
void cvSetErrStatus(int status)
```

Комментарий исходника

```
Sets error status silently
```

<a id="sym-703056"></a>

## cvGetErrMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2611 · prototype

```
int cvGetErrMode(void)
```

Комментарий исходника

```
Retrieves current error processing mode
```

<a id="sym-703057"></a>

## cvSetErrMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2614 · prototype

```
int cvSetErrMode(int mode)
```

Комментарий исходника

```
Sets error processing mode, returns previously used mode
```

<a id="sym-703058"></a>

## cvError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2619 · prototype

```
void cvError(int status,const char * func_name,const char * err_msg,const char * file_name,int line)
```

Комментарий исходника

```
Sets error status and performs some additional actions (displaying message box,
writing message to stderr, terminating application etc.)
depending on the current error mode
```

<a id="sym-703059"></a>

## cvErrorStr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2623 · prototype

```
const char * cvErrorStr(int status)
```

Комментарий исходника

```
Retrieves textual description of the error given its code
```

<a id="sym-703060"></a>

## cvGetErrInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2626 · prototype

```
int cvGetErrInfo(const char ** errcode_desc,const char ** description,const char ** filename,int * line)
```

Комментарий исходника

```
Retrieves detailed information about the last error occurred
```

<a id="sym-703061"></a>

## cvErrorFromIppStatus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2630 · prototype

```
int cvErrorFromIppStatus(int ipp_status)
```

Комментарий исходника

```
Maps IPP error codes to the counterparts from OpenCV
```

<a id="sym-703062"></a>

## cvRedirectError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2636 · prototype

```
CvErrorCallback cvRedirectError(CvErrorCallback error_handler,void * userdata CV_DEFAULT (NULL),void ** prev_userdata CV_DEFAULT (NULL))
```

Комментарий исходника

```
Assigns a new error-handling function
```

<a id="sym-703063"></a>

## cvNulDevReport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2641 · prototype

```
int cvNulDevReport(int status,const char * func_name,const char * err_msg,const char * file_name,int line,void * userdata)
```

Комментарий исходника

```
Output nothing
```

<a id="sym-703064"></a>

## cvStdErrReport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2645 · prototype

```
int cvStdErrReport(int status,const char * func_name,const char * err_msg,const char * file_name,int line,void * userdata)
```

Комментарий исходника

```
Output to console(fprintf(stderr,...))
```

<a id="sym-703065"></a>

## cvGuiBoxReport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2649 · prototype

```
int cvGuiBoxReport(int status,const char * func_name,const char * err_msg,const char * file_name,int line,void * userdata)
```

Комментарий исходника

```
Output to MessageBox(WIN32)
```

<a id="sym-703066"></a>

## cv::cvarrToMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2739 · prototype

```
CV_EXPORTS Mat cv::cvarrToMat(const CvArr * arr,bool copyData=false,bool allowND=true,int coiMode=0,AutoBuffer<double> * buf=0)
```

Комментарий исходника

```
! converts array (CvMat or IplImage) to cv::Mat
```

<a id="sym-703067"></a>

## cv::cvarrToMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2743 · function

```
Mat cv::cvarrToMatND(const CvArr * arr,bool copyData=false,int coiMode=0)
```

Возвращает результат cvarrToMat с аргументами arr, copyData, true, coiMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2743–2746

```
2745 Возвращает cvarrToMat(arr, copyData, true, coiMode)
```

<a id="sym-703068"></a>

## cv::extractImageCOI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2750 · prototype

```
CV_EXPORTS void cv::extractImageCOI(const CvArr * arr,OutputArray coiimg,int coi=-1)
```

Комментарий исходника

```
! extracts Channel of Interest from CvMat or IplImage and makes cv::Mat out of it.
```

<a id="sym-703069"></a>

## cv::insertImageCOI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2752 · prototype

```
CV_EXPORTS void cv::insertImageCOI(InputArray coiimg,CvArr * arr,int coi=-1)
```

Комментарий исходника

```
! inserts single-channel cv::Mat into a multi-channel CvMat or IplImage
```

<a id="sym-703070"></a>

## cv::DefaultDeleter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2758 · prototype

```
CV_EXPORTS void cv::DefaultDeleter::operator ()(CvMat * obj) const
```

Реализация для этой записи пока не установлена.

<a id="sym-703071"></a>

## cv::DefaultDeleter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2759 · prototype

```
CV_EXPORTS void cv::DefaultDeleter::operator ()(IplImage * obj) const
```

Реализация для этой записи пока не установлена.

<a id="sym-703072"></a>

## cv::DefaultDeleter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2760 · prototype

```
CV_EXPORTS void cv::DefaultDeleter::operator ()(CvMatND * obj) const
```

Реализация для этой записи пока не установлена.

<a id="sym-703073"></a>

## cv::DefaultDeleter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2761 · prototype

```
CV_EXPORTS void cv::DefaultDeleter::operator ()(CvSparseMat * obj) const
```

Реализация для этой записи пока не установлена.

<a id="sym-703074"></a>

## cv::DefaultDeleter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2762 · prototype

```
CV_EXPORTS void cv::DefaultDeleter::operator ()(CvMemStorage * obj) const
```

Реализация для этой записи пока не установлена.

<a id="sym-703075"></a>

## cv::Seq::Seq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2787 · prototype

```
cv::Seq::Seq()
```

[Разбор связанной реализации](symbols-0704.md#sym-703130)

Комментарий исходника

```
! the default constructor
```

<a id="sym-703076"></a>

## cv::Seq::Seq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2789 · prototype

```
cv::Seq::Seq(const CvSeq * seq)
```

[Разбор связанной реализации](symbols-0704.md#sym-703131)

Комментарий исходника

```
! the constructor for wrapping CvSeq structure. The real element type in CvSeq should match _Tp.
```

<a id="sym-703077"></a>

## cv::Seq::Seq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2791 · prototype

```
cv::Seq::Seq(MemStorage & storage,int headerSize=sizeof (CvSeq))
```

[Разбор связанной реализации](symbols-0704.md#sym-703132)

Комментарий исходника

```
! creates the empty sequence that resides in the specified storage
```

<a id="sym-703078"></a>

## cv::Seq::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2793 · prototype

```
_Tp & cv::Seq::operator [](int idx)
```

[Разбор связанной реализации](symbols-0704.md#sym-703133)

Комментарий исходника

```
! returns read-write reference to the specified element
```

<a id="sym-703079"></a>

## cv::Seq::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2795 · prototype

```
const _Tp & cv::Seq::operator [](int idx) const
```

[Разбор связанной реализации](symbols-0704.md#sym-703134)

Комментарий исходника

```
! returns read-only reference to the specified element
```

<a id="sym-703080"></a>

## cv::Seq::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2797 · prototype

```
SeqIterator<_Tp> cv::Seq::begin() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703135)

Комментарий исходника

```
! returns iterator pointing to the beginning of the sequence
```

<a id="sym-703081"></a>

## cv::Seq::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2799 · prototype

```
SeqIterator<_Tp> cv::Seq::end() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703136)

Комментарий исходника

```
! returns iterator pointing to the element following the last sequence element
```

<a id="sym-703082"></a>

## cv::Seq::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2801 · prototype

```
size_t cv::Seq::size() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703137)

Комментарий исходника

```
! returns the number of elements in the sequence
```

<a id="sym-703083"></a>

## cv::Seq::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2803 · prototype

```
int cv::Seq::type() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703138)

Комментарий исходника

```
! returns the type of sequence elements (CV_8UC1 ... CV_64FC(CV_CN_MAX) ...)
```

<a id="sym-703084"></a>

## cv::Seq::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2805 · prototype

```
int cv::Seq::depth() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703139)

Комментарий исходника

```
! returns the depth of sequence elements (CV_8U ... CV_64F)
```

<a id="sym-703085"></a>

## cv::Seq::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2807 · prototype

```
int cv::Seq::channels() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703140)

Комментарий исходника

```
! returns the number of channels in each sequence element
```

<a id="sym-703086"></a>

## cv::Seq::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2809 · prototype

```
size_t cv::Seq::elemSize() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703141)

Комментарий исходника

```
! returns the size of each sequence element
```

<a id="sym-703087"></a>

## cv::Seq::index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2811 · prototype

```
size_t cv::Seq::index(const _Tp & elem) const
```

[Разбор связанной реализации](symbols-0704.md#sym-703142)

Комментарий исходника

```
! returns index of the specified sequence element
```

<a id="sym-703088"></a>

## cv::Seq::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2813 · prototype

```
void cv::Seq::push_back(const _Tp & elem)
```

[Разбор связанной реализации](symbols-0704.md#sym-703143)

Комментарий исходника

```
! appends the specified element to the end of the sequence
```

<a id="sym-703089"></a>

## cv::Seq::push_front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2815 · prototype

```
void cv::Seq::push_front(const _Tp & elem)
```

[Разбор связанной реализации](symbols-0704.md#sym-703144)

Комментарий исходника

```
! appends the specified element to the front of the sequence
```

<a id="sym-703090"></a>

## cv::Seq::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2817 · prototype

```
void cv::Seq::push_back(const _Tp * elems,size_t count)
```

[Разбор связанной реализации](symbols-0704.md#sym-703145)

Комментарий исходника

```
! appends zero or more elements to the end of the sequence
```

<a id="sym-703091"></a>

## cv::Seq::push_front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2819 · prototype

```
void cv::Seq::push_front(const _Tp * elems,size_t count)
```

[Разбор связанной реализации](symbols-0704.md#sym-703146)

Комментарий исходника

```
! appends zero or more elements to the front of the sequence
```

<a id="sym-703092"></a>

## cv::Seq::insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2821 · prototype

```
void cv::Seq::insert(int idx,const _Tp & elem)
```

[Разбор связанной реализации](symbols-0704.md#sym-703157)

Комментарий исходника

```
! inserts the specified element to the specified position
```

<a id="sym-703093"></a>

## cv::Seq::insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2823 · prototype

```
void cv::Seq::insert(int idx,const _Tp * elems,size_t count)
```

[Разбор связанной реализации](symbols-0704.md#sym-703158)

Комментарий исходника

```
! inserts zero or more elements to the specified position
```

<a id="sym-703094"></a>

## cv::Seq::remove

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2825 · prototype

```
void cv::Seq::remove(int idx)
```

[Разбор связанной реализации](symbols-0704.md#sym-703159)

Комментарий исходника

```
! removes element at the specified position
```

<a id="sym-703095"></a>

## cv::Seq::remove

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2827 · prototype

```
void cv::Seq::remove(const Range & r)
```

[Разбор связанной реализации](symbols-0704.md#sym-703160)

Комментарий исходника

```
! removes the specified subsequence
```

<a id="sym-703096"></a>

## cv::Seq::front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2830 · prototype

```
_Tp & cv::Seq::front()
```

[Разбор связанной реализации](symbols-0704.md#sym-703149)

Комментарий исходника

```
! returns reference to the first sequence element
```

<a id="sym-703097"></a>

## cv::Seq::front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2832 · prototype

```
const _Tp & cv::Seq::front() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703150)

Комментарий исходника

```
! returns read-only reference to the first sequence element
```

<a id="sym-703098"></a>

## cv::Seq::back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2834 · prototype

```
_Tp & cv::Seq::back()
```

[Разбор связанной реализации](symbols-0704.md#sym-703147)

Комментарий исходника

```
! returns reference to the last sequence element
```

<a id="sym-703099"></a>

## cv::Seq::back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2836 · prototype

```
const _Tp & cv::Seq::back() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703148)

Комментарий исходника

```
! returns read-only reference to the last sequence element
```

<a id="sym-703100"></a>

## cv::Seq::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2838 · prototype

```
bool cv::Seq::empty() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703151)

Комментарий исходника

```
! returns true iff the sequence contains no elements
```

<a id="sym-703101"></a>

## cv::Seq::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2841 · prototype

```
void cv::Seq::clear()
```

[Разбор связанной реализации](symbols-0704.md#sym-703152)

Комментарий исходника

```
! removes all the elements from the sequence
```

<a id="sym-703102"></a>

## cv::Seq::pop_front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2843 · prototype

```
void cv::Seq::pop_front()
```

[Разбор связанной реализации](symbols-0704.md#sym-703154)

Комментарий исходника

```
! removes the first element from the sequence
```

<a id="sym-703103"></a>

## cv::Seq::pop_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2845 · prototype

```
void cv::Seq::pop_back()
```

[Разбор связанной реализации](symbols-0704.md#sym-703153)

Комментарий исходника

```
! removes the last element from the sequence
```

<a id="sym-703104"></a>

## cv::Seq::pop_front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2847 · prototype

```
void cv::Seq::pop_front(_Tp * elems,size_t count)
```

[Разбор связанной реализации](symbols-0704.md#sym-703156)

Комментарий исходника

```
! removes zero or more elements from the beginning of the sequence
```

<a id="sym-703105"></a>

## cv::Seq::pop_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2849 · prototype

```
void cv::Seq::pop_back(_Tp * elems,size_t count)
```

[Разбор связанной реализации](symbols-0704.md#sym-703155)

Комментарий исходника

```
! removes zero or more elements from the end of the sequence
```

<a id="sym-703106"></a>

## cv::Seq::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2852 · prototype

```
void cv::Seq::copyTo(std::vector<_Tp> & vec,const Range & range=Range::all ()) const
```

[Разбор связанной реализации](symbols-0704.md#sym-703161)

Комментарий исходника

```
! copies the whole sequence or the sequence slice to the specified vector
```

<a id="sym-703107"></a>

## cv::Seq::operator std::vector<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2854 · prototype

```
cv::Seq::operator std::vector<_Tp>() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703162)

Комментарий исходника

```
! returns the vector containing all the sequence elements
```

<a id="sym-703108"></a>

## cv::SeqIterator::SeqIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2867 · prototype

```
cv::SeqIterator::SeqIterator()
```

[Разбор связанной реализации](symbols-0704.md#sym-703163)

Комментарий исходника

```
! the default constructor
```

<a id="sym-703109"></a>

## cv::SeqIterator::SeqIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2869 · prototype

```
cv::SeqIterator::SeqIterator(const Seq<_Tp> & seq,bool seekEnd=false)
```

[Разбор связанной реализации](symbols-0704.md#sym-703164)

Комментарий исходника

```
! the constructor setting the iterator to the beginning or to the end of the sequence
```

<a id="sym-703110"></a>

## cv::SeqIterator::seek

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2871 · prototype

```
void cv::SeqIterator::seek(size_t pos)
```

[Разбор связанной реализации](symbols-0704.md#sym-703165)

Комментарий исходника

```
! positions the iterator within the sequence
```

<a id="sym-703111"></a>

## cv::SeqIterator::tell

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2873 · prototype

```
size_t cv::SeqIterator::tell() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703166)

Комментарий исходника

```
! reports the current iterator position
```

<a id="sym-703112"></a>

## cv::SeqIterator::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2875 · prototype

```
_Tp & cv::SeqIterator::operator *()
```

[Разбор связанной реализации](symbols-0704.md#sym-703167)

Комментарий исходника

```
! returns reference to the current sequence element
```

<a id="sym-703113"></a>

## cv::SeqIterator::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2877 · prototype

```
const _Tp & cv::SeqIterator::operator *() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703168)

Комментарий исходника

```
! returns read-only reference to the current sequence element
```

<a id="sym-703114"></a>

## cv::SeqIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2879 · prototype

```
SeqIterator & cv::SeqIterator::operator ++()
```

Комментарий исходника

```
! moves iterator to the next sequence element
```

<a id="sym-703115"></a>

## cv::SeqIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2881 · prototype

```
SeqIterator cv::SeqIterator::operator ++(int) const
```

Комментарий исходника

```
! moves iterator to the next sequence element
```

<a id="sym-703116"></a>

## cv::SeqIterator::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2883 · prototype

```
SeqIterator & cv::SeqIterator::operator --()
```

Комментарий исходника

```
! moves iterator to the previous sequence element
```

<a id="sym-703117"></a>

## cv::SeqIterator::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2885 · prototype

```
SeqIterator cv::SeqIterator::operator --(int) const
```

Комментарий исходника

```
! moves iterator to the previous sequence element
```

<a id="sym-703118"></a>

## cv::SeqIterator::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2888 · prototype

```
SeqIterator & cv::SeqIterator::operator +=(int)
```

Комментарий исходника

```
! moves iterator forward by the specified offset (possibly negative)
```

<a id="sym-703119"></a>

## cv::SeqIterator::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2890 · prototype

```
SeqIterator & cv::SeqIterator::operator -=(int)
```

Комментарий исходника

```
! moves iterator backward by the specified offset (possibly negative)
```

<a id="sym-703120"></a>

## cv::seqPush

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2900 · prototype

```
CV_EXPORTS schar * cv::seqPush(CvSeq * seq,const void * element=0)
```

Комментарий исходника

```
bridge C++ => C Seq API
```

<a id="sym-703121"></a>

## cv::seqPushFront

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2901 · prototype

```
CV_EXPORTS schar * cv::seqPushFront(CvSeq * seq,const void * element=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-703122"></a>

## cv::seqPop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2902 · prototype

```
CV_EXPORTS void cv::seqPop(CvSeq * seq,void * element=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-703123"></a>

## cv::seqPopFront

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2903 · prototype

```
CV_EXPORTS void cv::seqPopFront(CvSeq * seq,void * element=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-703124"></a>

## cv::seqPopMulti

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2904 · prototype

```
CV_EXPORTS void cv::seqPopMulti(CvSeq * seq,void * elements,int count,int in_front=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-703125"></a>

## cv::seqRemove

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2906 · prototype

```
CV_EXPORTS void cv::seqRemove(CvSeq * seq,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-703126"></a>

## cv::clearSeq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2907 · prototype

```
CV_EXPORTS void cv::clearSeq(CvSeq * seq)
```

Реализация для этой записи пока не установлена.

<a id="sym-703127"></a>

## cv::getSeqElem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2908 · prototype

```
CV_EXPORTS schar * cv::getSeqElem(const CvSeq * seq,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-703128"></a>

## cv::seqRemoveSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2909 · prototype

```
CV_EXPORTS void cv::seqRemoveSlice(CvSeq * seq,CvSlice slice)
```

Реализация для этой записи пока не установлена.

<a id="sym-703129"></a>

## cv::seqInsertSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2910 · prototype

```
CV_EXPORTS void cv::seqInsertSlice(CvSeq * seq,int before_index,const CvArr * from_arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-703130"></a>

## cv::Seq::Seq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2912 · function

```
cv::Seq::Seq()
```

AST · строки 2912–2912

```
2912 Инициализирует — : seq(0)
2912 Пустое тело функции.
```

<a id="sym-703131"></a>

## cv::Seq::Seq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2913 · function

```
cv::Seq::Seq(const CvSeq * _seq)
```

AST · строки 2913–2916

```
2913 Инициализирует — : seq((CvSeq*)_seq)
2915 Вызывает CV_Assert(!_seq || _seq->elem_size == sizeof(_Tp))
```

<a id="sym-703132"></a>

## cv::Seq::Seq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2918 · function

```
cv::Seq::Seq(MemStorage & storage,int headerSize)
```

AST · строки 2918–2923

```
2921 Вызывает CV_Assert(headerSize >= (int)sizeof(CvSeq))
2922 Записывает в seq значение cvCreateSeq(DataType<_Tp>::type, headerSize, sizeof(_Tp), storage)
```

<a id="sym-703133"></a>

## cv::Seq::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2925 · function

```
_Tp & cv::Seq::operator [](int idx)
```

Границы Ctags · строки 2925–2926

```
2926 Возвращает *(_Tp*)getSeqElem(seq, idx)
```

<a id="sym-703134"></a>

## cv::Seq::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2928 · function

```
const _Tp & cv::Seq::operator [](int idx) const
```

Границы Ctags · строки 2928–2929

```
2929 Возвращает *(_Tp*)getSeqElem(seq, idx)
```

<a id="sym-703135"></a>

## cv::Seq::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2931 · function

```
SeqIterator<_Tp> cv::Seq::begin() const
```

AST · строки 2931–2932

```
2932 Возвращает SeqIterator<_Tp>(*this)
```

<a id="sym-703136"></a>

## cv::Seq::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2934 · function

```
SeqIterator<_Tp> cv::Seq::end() const
```

AST · строки 2934–2935

```
2935 Возвращает SeqIterator<_Tp>(*this, true)
```

<a id="sym-703137"></a>

## cv::Seq::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2937 · function

```
size_t cv::Seq::size() const
```

Выбирает возвращаемое выражение по условию seq. При истинном условии вычисляется seq->total, при ложном — 0.

AST · строки 2937–2938

```
2938 Возвращает seq ? seq->total : 0
```

<a id="sym-703138"></a>

## cv::Seq::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2940 · function

```
int cv::Seq::type() const
```

AST · строки 2940–2941

```
2941 Возвращает seq ? CV_MAT_TYPE(seq->flags) : 0
```

<a id="sym-703139"></a>

## cv::Seq::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2943 · function

```
int cv::Seq::depth() const
```

AST · строки 2943–2944

```
2944 Возвращает seq ? CV_MAT_DEPTH(seq->flags) : 0
```

<a id="sym-703140"></a>

## cv::Seq::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2946 · function

```
int cv::Seq::channels() const
```

AST · строки 2946–2947

```
2947 Возвращает seq ? CV_MAT_CN(seq->flags) : 0
```

<a id="sym-703141"></a>

## cv::Seq::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2949 · function

```
size_t cv::Seq::elemSize() const
```

Выбирает возвращаемое выражение по условию seq. При истинном условии вычисляется seq->elem_size, при ложном — 0.

AST · строки 2949–2950

```
2950 Возвращает seq ? seq->elem_size : 0
```

<a id="sym-703142"></a>

## cv::Seq::index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2952 · function

```
size_t cv::Seq::index(const _Tp & elem) const
```

Возвращает результат cvSeqElemIdx с аргументами seq, &elem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2952–2953

```
2953 Возвращает cvSeqElemIdx(seq, &elem)
```

<a id="sym-703143"></a>

## cv::Seq::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2955 · function

```
void cv::Seq::push_back(const _Tp & elem)
```

Передаёт управление cvSeqPush с аргументами seq, &elem. Сам вызов записан как отдельная инструкция.

AST · строки 2955–2956

```
2956 Вызывает cvSeqPush(seq, &elem)
```

<a id="sym-703144"></a>

## cv::Seq::push_front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2958 · function

```
void cv::Seq::push_front(const _Tp & elem)
```

Передаёт управление cvSeqPushFront с аргументами seq, &elem. Сам вызов записан как отдельная инструкция.

AST · строки 2958–2959

```
2959 Вызывает cvSeqPushFront(seq, &elem)
```

<a id="sym-703145"></a>

## cv::Seq::push_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2961 · function

```
void cv::Seq::push_back(const _Tp * elem,size_t count)
```

AST · строки 2961–2962

```
2962 Вызывает cvSeqPushMulti(seq, elem, (int)count, 0)
```

<a id="sym-703146"></a>

## cv::Seq::push_front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2964 · function

```
void cv::Seq::push_front(const _Tp * elem,size_t count)
```

AST · строки 2964–2965

```
2965 Вызывает cvSeqPushMulti(seq, elem, (int)count, 1)
```

<a id="sym-703147"></a>

## cv::Seq::back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2967 · function

```
_Tp & cv::Seq::back()
```

Границы Ctags · строки 2967–2968

```
2968 Возвращает *(_Tp*)getSeqElem(seq, -1)
```

<a id="sym-703148"></a>

## cv::Seq::back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2970 · function

```
const _Tp & cv::Seq::back() const
```

Границы Ctags · строки 2970–2971

```
2971 Возвращает *(const _Tp*)getSeqElem(seq, -1)
```

<a id="sym-703149"></a>

## cv::Seq::front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2973 · function

```
_Tp & cv::Seq::front()
```

Границы Ctags · строки 2973–2974

```
2974 Возвращает *(_Tp*)getSeqElem(seq, 0)
```

<a id="sym-703150"></a>

## cv::Seq::front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2976 · function

```
const _Tp & cv::Seq::front() const
```

Границы Ctags · строки 2976–2977

```
2977 Возвращает *(const _Tp*)getSeqElem(seq, 0)
```

<a id="sym-703151"></a>

## cv::Seq::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2979 · function

```
bool cv::Seq::empty() const
```

AST · строки 2979–2980

```
2980 Возвращает !seq || seq->total == 0
```

<a id="sym-703152"></a>

## cv::Seq::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2982 · function

```
void cv::Seq::clear()
```

AST · строки 2982–2983

```
2983 Если (seq)
2983   Вызывает clearSeq(seq)
```

<a id="sym-703153"></a>

## cv::Seq::pop_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2985 · function

```
void cv::Seq::pop_back()
```

Передаёт управление seqPop с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 2985–2986

```
2986 Вызывает seqPop(seq)
```

<a id="sym-703154"></a>

## cv::Seq::pop_front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2988 · function

```
void cv::Seq::pop_front()
```

Передаёт управление seqPopFront с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 2988–2989

```
2989 Вызывает seqPopFront(seq)
```

<a id="sym-703155"></a>

## cv::Seq::pop_back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2991 · function

```
void cv::Seq::pop_back(_Tp * elem,size_t count)
```

AST · строки 2991–2992

```
2992 Вызывает seqPopMulti(seq, elem, (int)count, 0)
```

<a id="sym-703156"></a>

## cv::Seq::pop_front

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2994 · function

```
void cv::Seq::pop_front(_Tp * elem,size_t count)
```

AST · строки 2994–2995

```
2995 Вызывает seqPopMulti(seq, elem, (int)count, 1)
```

<a id="sym-703157"></a>

## cv::Seq::insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 2997 · function

```
void cv::Seq::insert(int idx,const _Tp & elem)
```

Передаёт управление seqInsert с аргументами seq, idx, &elem. Сам вызов записан как отдельная инструкция.

AST · строки 2997–2998

```
2998 Вызывает seqInsert(seq, idx, &elem)
```

<a id="sym-703158"></a>

## cv::Seq::insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3000 · function

```
void cv::Seq::insert(int idx,const _Tp * elems,size_t count)
```

AST · строки 3000–3004

```
3002 Объявляет — CvMat m = cvMat(1, count, DataType<_Tp>::type, elems);
3003 Вызывает seqInsertSlice(seq, idx, &m)
```

<a id="sym-703159"></a>

## cv::Seq::remove

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3006 · function

```
void cv::Seq::remove(int idx)
```

Передаёт управление seqRemove с аргументами seq, idx. Сам вызов записан как отдельная инструкция.

AST · строки 3006–3007

```
3007 Вызывает seqRemove(seq, idx)
```

<a id="sym-703160"></a>

## cv::Seq::remove

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3009 · function

```
void cv::Seq::remove(const Range & r)
```

AST · строки 3009–3010

```
3010 Вызывает seqRemoveSlice(seq, cvSlice(r.start, r.end))
```

<a id="sym-703161"></a>

## cv::Seq::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3012 · function

```
void cv::Seq::copyTo(std::vector<_Tp> & vec,const Range & range) const
```

AST · строки 3012–3018

```
3014 Объявляет — size_t len = !seq ? 0 : range == Range::all() ? seq->total : range.end - range.start;
3015 Вызывает vec.resize(len)
3016 Если ( seq && len )
3017   Вызывает cvCvtSeqToArray(seq, &vec[0], cvSlice(range))
```

<a id="sym-703162"></a>

## cv::Seq::operator std::vector<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3020 · function

```
cv::Seq::operator std::vector<_Tp>() const
```

Границы Ctags · строки 3020–3025

```
3022 Объявляет — std::vector<_Tp> vec;
3023 Вызывает copyTo(vec)
3024 Возвращает vec
```

<a id="sym-703163"></a>

## cv::SeqIterator::SeqIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3027 · function

```
cv::SeqIterator::SeqIterator()
```

AST · строки 3027–3028

```
3028 Вызывает memset(this, 0, sizeof(*this))
```

<a id="sym-703164"></a>

## cv::SeqIterator::SeqIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3030 · function

```
cv::SeqIterator::SeqIterator(const Seq<_Tp> & _seq,bool seekEnd)
```

AST · строки 3030–3034

```
3032 Вызывает cvStartReadSeq(_seq.seq, this)
3033 Записывает в index значение seekEnd ? _seq.seq->total : 0
```

<a id="sym-703165"></a>

## cv::SeqIterator::seek

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3036 · function

```
void cv::SeqIterator::seek(size_t pos)
```

AST · строки 3036–3040

```
3038 Вызывает cvSetSeqReaderPos(this, (int)pos, false)
3039 Записывает в index значение pos
```

<a id="sym-703166"></a>

## cv::SeqIterator::tell

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3042 · function

```
size_t cv::SeqIterator::tell() const
```

AST · строки 3042–3043

```
3043 Возвращает index
```

<a id="sym-703167"></a>

## cv::SeqIterator::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3045 · function

```
_Tp & cv::SeqIterator::operator *()
```

Границы Ctags · строки 3045–3046

```
3046 Возвращает *(_Tp*)ptr
```

<a id="sym-703168"></a>

## cv::SeqIterator::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3048 · function

```
const _Tp & cv::SeqIterator::operator *() const
```

Границы Ctags · строки 3048–3049

```
3049 Возвращает *(const _Tp*)ptr
```

<a id="sym-703169"></a>

## cv::SeqIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3051 · function

```
SeqIterator<_Tp> & cv::SeqIterator::operator ++()
```

Границы Ctags · строки 3051–3057

```
3053 Вызывает CV_NEXT_SEQ_ELEM(sizeof(_Tp), *this)
3054 Если ( ++index >= seq->total*2 )
3055   Записывает в index значение 0
3056 Возвращает *this
```

<a id="sym-703170"></a>

## cv::SeqIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3059 · function

```
SeqIterator<_Tp> cv::SeqIterator::operator ++(int) const
```

AST · строки 3059–3064

```
3061 Объявляет — SeqIterator<_Tp> it = *this;
3062 Операция — ++*this
3063 Возвращает it
```

<a id="sym-703171"></a>

## cv::SeqIterator::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3066 · function

```
SeqIterator<_Tp> & cv::SeqIterator::operator --()
```

Границы Ctags · строки 3066–3072

```
3068 Вызывает CV_PREV_SEQ_ELEM(sizeof(_Tp), *this)
3069 Если ( --index < 0 )
3070   Записывает в index значение seq->total*2-1
3071 Возвращает *this
```

<a id="sym-703172"></a>

## cv::SeqIterator::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3074 · function

```
SeqIterator<_Tp> cv::SeqIterator::operator --(int) const
```

AST · строки 3074–3079

```
3076 Объявляет — SeqIterator<_Tp> it = *this;
3077 Операция — --*this
3078 Возвращает it
```

<a id="sym-703173"></a>

## cv::SeqIterator::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3081 · function

```
SeqIterator<_Tp> & cv::SeqIterator::operator +=(int delta)
```

Границы Ctags · строки 3081–3091

```
3083 Вызывает cvSetSeqReaderPos(this, delta, 1)
3084 Обновляет index операцией += с delta
3085 Объявляет — int n = seq->total*2;
3086 Если ( index < 0 )
3087   Обновляет index операцией += с n
3088 Если ( index >= n )
3089   Обновляет index операцией -= с n
3090 Возвращает *this
```

<a id="sym-703174"></a>

## cv::SeqIterator::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3093 · function

```
SeqIterator<_Tp> & cv::SeqIterator::operator -=(int delta)
```

Границы Ctags · строки 3093–3096

```
3095 Возвращает (*this += -delta)
```

<a id="sym-703175"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3098 · function

```
ptrdiff_t cv::operator -(const SeqIterator<_Tp> & a,const SeqIterator<_Tp> & b)
```

AST · строки 3098–3105

```
3101 Объявляет — ptrdiff_t delta = a.index - b.index, n = a.seq->total;
3102 Если ( delta > n || delta < -n )
3103   Обновляет delta операцией += с delta < 0 ? n : -n
3104 Возвращает delta
```

<a id="sym-703176"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3107 · function

```
bool cv::operator ==(const SeqIterator<_Tp> & a,const SeqIterator<_Tp> & b)
```

AST · строки 3107–3111

```
3110 Возвращает a.seq == b.seq && a.index == b.index
```

<a id="sym-703177"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 3113 · function

```
bool cv::operator !=(const SeqIterator<_Tp> & a,const SeqIterator<_Tp> & b)
```

AST · строки 3113–3117

```
3116 Возвращает !(a == b)
```

<a id="sym-703178"></a>

## cv::cuda::GpuMat::Allocator::~Allocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 111 · function

```
cv::cuda::GpuMat::Allocator::~Allocator()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-703179"></a>

## cv::cuda::GpuMat::Allocator::allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 114 · prototype

```
bool cv::cuda::GpuMat::Allocator::allocate(GpuMat * mat,int rows,int cols,size_t elemSize)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-703180"></a>

## cv::cuda::GpuMat::Allocator::free

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 115 · prototype

```
void cv::cuda::GpuMat::Allocator::free(GpuMat * mat)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-703181"></a>

## cv::cuda::GpuMat::defaultAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 119 · prototype

```
CV_WRAP GpuMat::Allocator * cv::cuda::GpuMat::defaultAllocator()
```

Комментарий исходника

```
! default allocator
```

<a id="sym-703182"></a>

## cv::cuda::GpuMat::setDefaultAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 120 · prototype

```
CV_WRAP void cv::cuda::GpuMat::setDefaultAllocator(GpuMat::Allocator * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-703183"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 123 · prototype

```
CV_WRAP cv::cuda::GpuMat::GpuMat(GpuMat::Allocator * allocator=GpuMat::defaultAllocator ())
```

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

Комментарий исходника

```
! default constructor
```

<a id="sym-703184"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 126 · prototype

```
CV_WRAP cv::cuda::GpuMat::GpuMat(int rows,int cols,int type,GpuMat::Allocator * allocator=GpuMat::defaultAllocator ())
```

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

Комментарий исходника

```
! constructs GpuMat of the specified size and type
```

<a id="sym-703185"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 127 · prototype

```
CV_WRAP cv::cuda::GpuMat::GpuMat(Size size,int type,GpuMat::Allocator * allocator=GpuMat::defaultAllocator ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

<a id="sym-703186"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 130 · prototype

```
CV_WRAP cv::cuda::GpuMat::GpuMat(int rows,int cols,int type,Scalar s,GpuMat::Allocator * allocator=GpuMat::defaultAllocator ())
```

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

Комментарий исходника

```
! constructs GpuMat and fills it with the specified value _s
```

<a id="sym-703187"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 131 · prototype

```
CV_WRAP cv::cuda::GpuMat::GpuMat(Size size,int type,Scalar s,GpuMat::Allocator * allocator=GpuMat::defaultAllocator ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

<a id="sym-703188"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 134 · prototype

```
CV_WRAP cv::cuda::GpuMat::GpuMat(const GpuMat & m)
```

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

Комментарий исходника

```
! copy constructor
```

<a id="sym-703189"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 137 · prototype

```
cv::cuda::GpuMat::GpuMat(int rows,int cols,int type,void * data,size_t step=Mat::AUTO_STEP)
```

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

Комментарий исходника

```
! constructor for GpuMat headers pointing to user-allocated data
```

<a id="sym-703190"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 138 · prototype

```
cv::cuda::GpuMat::GpuMat(Size size,int type,void * data,size_t step=Mat::AUTO_STEP)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

<a id="sym-703191"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 141 · prototype

```
CV_WRAP cv::cuda::GpuMat::GpuMat(const GpuMat & m,Range rowRange,Range colRange)
```

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

Комментарий исходника

```
! creates a GpuMat header for a part of the bigger matrix
```

<a id="sym-703192"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 142 · prototype

```
CV_WRAP cv::cuda::GpuMat::GpuMat(const GpuMat & m,Rect roi)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

<a id="sym-703193"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 145 · prototype

```
CV_WRAP cv::cuda::GpuMat::GpuMat(InputArray arr,GpuMat::Allocator * allocator=GpuMat::defaultAllocator ())
```

Употребления имени в той же области · [строка 247](symbols-0704.md#sym-703442) · [строка 253](symbols-0704.md#sym-703443) · [строка 259](symbols-0704.md#sym-703444) · [строка 265](symbols-0704.md#sym-703445)

Комментарий исходника

```
! builds GpuMat from host memory (Blocking call)
```

<a id="sym-703194"></a>

## cv::cuda::GpuMat::~GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 148 · prototype

```
cv::cuda::GpuMat::~GpuMat()
```

[Разбор связанной реализации](symbols-0704.md#sym-703424)

Комментарий исходника

```
! destructor - calls release()
```

<a id="sym-703195"></a>

## cv::cuda::GpuMat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 151 · prototype

```
GpuMat & cv::cuda::GpuMat::operator =(const GpuMat & m)
```

[Разбор связанной реализации](symbols-0704.md#sym-703425)

Комментарий исходника

```
! assignment operators
```

<a id="sym-703196"></a>

## cv::cuda::GpuMat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 154 · prototype

```
CV_WRAP void cv::cuda::GpuMat::create(int rows,int cols,int type)
```

Употребления имени в той же области · [строка 67](symbols-0704.md#sym-703418) · [строка 75](symbols-0704.md#sym-703419) · [строка 84](symbols-0704.md#sym-703420) · [строка 95](symbols-0704.md#sym-703421)

Комментарий исходника

```
! allocates new GpuMat data unless the GpuMat already has specified size and type
```

<a id="sym-703197"></a>

## cv::cuda::GpuMat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 155 · prototype

```
CV_WRAP void cv::cuda::GpuMat::create(Size size,int type)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 67](symbols-0704.md#sym-703418) · [строка 75](symbols-0704.md#sym-703419) · [строка 84](symbols-0704.md#sym-703420) · [строка 95](symbols-0704.md#sym-703421)

<a id="sym-703198"></a>

## cv::cuda::GpuMat::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 158 · prototype

```
void cv::cuda::GpuMat::release()
```

Комментарий исходника

```
! decreases reference counter, deallocate the data when reference counter reaches 0
```

<a id="sym-703199"></a>

## cv::cuda::GpuMat::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 161 · prototype

```
CV_WRAP void cv::cuda::GpuMat::swap(GpuMat & mat)
```

Комментарий исходника

```
! swaps with other smart pointer
```

<a id="sym-703200"></a>

## cv::cuda::GpuMat::upload

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 168 · prototype

```
CV_WRAP void cv::cuda::GpuMat::upload(InputArray arr)
```

Комментарий исходника

```
@brief Performs data upload to GpuMat (Blocking call)

This function copies data from host memory to device memory. As being a blocking call, it is
guaranteed that the copy operation is finished when this function returns.
```

<a id="sym-703201"></a>

## cv::cuda::GpuMat::upload

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 178 · prototype

```
CV_WRAP void cv::cuda::GpuMat::upload(InputArray arr,Stream & stream)
```

Комментарий исходника

```
@brief Performs data upload to GpuMat (Non-Blocking call)

This function copies data from host memory to device memory. As being a non-blocking call, this
function may return even if the copy operation is not finished.

The copy operation may be overlapped with operations in other non-default streams if \p stream is
not the default stream and \p dst is HostMem allocated with HostMem::PAGE_LOCKED option.
```

<a id="sym-703202"></a>

## cv::cuda::GpuMat::download

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 185 · prototype

```
CV_WRAP void cv::cuda::GpuMat::download(OutputArray dst) const
```

Комментарий исходника

```
@brief Performs data download from GpuMat (Blocking call)

This function copies data from device memory to host memory. As being a blocking call, it is
guaranteed that the copy operation is finished when this function returns.
```

<a id="sym-703203"></a>

## cv::cuda::GpuMat::download

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 195 · prototype

```
CV_WRAP void cv::cuda::GpuMat::download(OutputArray dst,Stream & stream) const
```

Комментарий исходника

```
@brief Performs data download from GpuMat (Non-Blocking call)

This function copies data from device memory to host memory. As being a non-blocking call, this
function may return even if the copy operation is not finished.

The copy operation may be overlapped with operations in other non-default streams if \p stream is
not the default stream and \p dst is HostMem allocated with HostMem::PAGE_LOCKED option.
```

<a id="sym-703204"></a>

## cv::cuda::GpuMat::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 198 · prototype

```
CV_WRAP GpuMat cv::cuda::GpuMat::clone() const
```

Комментарий исходника

```
! returns deep copy of the GpuMat, i.e. the data is copied
```

<a id="sym-703205"></a>

## cv::cuda::GpuMat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 201 · prototype

```
CV_WRAP void cv::cuda::GpuMat::copyTo(OutputArray dst) const
```

Комментарий исходника

```
! copies the GpuMat content to device memory (Blocking call)
```

<a id="sym-703206"></a>

## cv::cuda::GpuMat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 204 · prototype

```
CV_WRAP void cv::cuda::GpuMat::copyTo(OutputArray dst,Stream & stream) const
```

Комментарий исходника

```
! copies the GpuMat content to device memory (Non-Blocking call)
```

<a id="sym-703207"></a>

## cv::cuda::GpuMat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 207 · prototype

```
CV_WRAP void cv::cuda::GpuMat::copyTo(OutputArray dst,InputArray mask) const
```

Комментарий исходника

```
! copies those GpuMat elements to "m" that are marked with non-zero mask elements (Blocking call)
```

<a id="sym-703208"></a>

## cv::cuda::GpuMat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 210 · prototype

```
CV_WRAP void cv::cuda::GpuMat::copyTo(OutputArray dst,InputArray mask,Stream & stream) const
```

Комментарий исходника

```
! copies those GpuMat elements to "m" that are marked with non-zero mask elements (Non-Blocking call)
```

<a id="sym-703209"></a>

## cv::cuda::GpuMat::setTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 213 · prototype

```
CV_WRAP GpuMat & cv::cuda::GpuMat::setTo(Scalar s)
```

Комментарий исходника

```
! sets some of the GpuMat elements to s (Blocking call)
```

<a id="sym-703210"></a>

## cv::cuda::GpuMat::setTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 216 · prototype

```
CV_WRAP GpuMat & cv::cuda::GpuMat::setTo(Scalar s,Stream & stream)
```

Комментарий исходника

```
! sets some of the GpuMat elements to s (Non-Blocking call)
```

<a id="sym-703211"></a>

## cv::cuda::GpuMat::setTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 219 · prototype

```
CV_WRAP GpuMat & cv::cuda::GpuMat::setTo(Scalar s,InputArray mask)
```

Комментарий исходника

```
! sets some of the GpuMat elements to s, according to the mask (Blocking call)
```

<a id="sym-703212"></a>

## cv::cuda::GpuMat::setTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 222 · prototype

```
CV_WRAP GpuMat & cv::cuda::GpuMat::setTo(Scalar s,InputArray mask,Stream & stream)
```

Комментарий исходника

```
! sets some of the GpuMat elements to s, according to the mask (Non-Blocking call)
```

<a id="sym-703213"></a>

## cv::cuda::GpuMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 225 · prototype

```
CV_WRAP void cv::cuda::GpuMat::convertTo(OutputArray dst,int rtype) const
```

Комментарий исходника

```
! converts GpuMat to another datatype (Blocking call)
```

<a id="sym-703214"></a>

## cv::cuda::GpuMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 228 · prototype

```
CV_WRAP void cv::cuda::GpuMat::convertTo(OutputArray dst,int rtype,Stream & stream) const
```

Комментарий исходника

```
! converts GpuMat to another datatype (Non-Blocking call)
```

<a id="sym-703215"></a>

## cv::cuda::GpuMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 231 · prototype

```
CV_WRAP void cv::cuda::GpuMat::convertTo(OutputArray dst,int rtype,double alpha,double beta=0.0) const
```

Комментарий исходника

```
! converts GpuMat to another datatype with scaling (Blocking call)
```

<a id="sym-703216"></a>

## cv::cuda::GpuMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 234 · prototype

```
CV_WRAP void cv::cuda::GpuMat::convertTo(OutputArray dst,int rtype,double alpha,Stream & stream) const
```

Комментарий исходника

```
! converts GpuMat to another datatype with scaling (Non-Blocking call)
```

<a id="sym-703217"></a>

## cv::cuda::GpuMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 237 · prototype

```
CV_WRAP void cv::cuda::GpuMat::convertTo(OutputArray dst,int rtype,double alpha,double beta,Stream & stream) const
```

Комментарий исходника

```
! converts GpuMat to another datatype with scaling (Non-Blocking call)
```

<a id="sym-703218"></a>

## cv::cuda::GpuMat::assignTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 239 · prototype

```
CV_WRAP void cv::cuda::GpuMat::assignTo(GpuMat & m,int type=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-703219"></a>

## cv::cuda::GpuMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 242 · prototype

```
uchar * cv::cuda::GpuMat::ptr(int y=0)
```

[Разбор связанной реализации](symbols-0704.md#sym-703436)

Комментарий исходника

```
! returns pointer to y-th row
```

<a id="sym-703220"></a>

## cv::cuda::GpuMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 243 · prototype

```
const uchar * cv::cuda::GpuMat::ptr(int y=0) const
```

[Разбор связанной реализации](symbols-0704.md#sym-703437)

<a id="sym-703221"></a>

## cv::cuda::GpuMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 246 · prototype

```
_Tp * cv::cuda::GpuMat::ptr(int y=0)
```

[Разбор связанной реализации](symbols-0704.md#sym-703438)

Комментарий исходника

```
! template version of the above method
```

<a id="sym-703222"></a>

## cv::cuda::GpuMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 247 · prototype

```
const _Tp * cv::cuda::GpuMat::ptr(int y=0) const
```

[Разбор связанной реализации](symbols-0704.md#sym-703439)

Комментарий исходника

```
! template version of the above method
```

<a id="sym-703223"></a>

## cv::cuda::GpuMat::operator PtrStepSz<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 249 · prototype

```
cv::cuda::GpuMat::operator PtrStepSz<_Tp>() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703224"></a>

## cv::cuda::GpuMat::operator PtrStep<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 250 · prototype

```
cv::cuda::GpuMat::operator PtrStep<_Tp>() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703225"></a>

## cv::cuda::GpuMat::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 253 · prototype

```
CV_WRAP GpuMat cv::cuda::GpuMat::row(int y) const
```

Комментарий исходника

```
! returns a new GpuMat header for the specified row
```

<a id="sym-703226"></a>

## cv::cuda::GpuMat::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 256 · prototype

```
CV_WRAP GpuMat cv::cuda::GpuMat::col(int x) const
```

Комментарий исходника

```
! returns a new GpuMat header for the specified column
```

<a id="sym-703227"></a>

## cv::cuda::GpuMat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 259 · prototype

```
CV_WRAP GpuMat cv::cuda::GpuMat::rowRange(int startrow,int endrow) const
```

Комментарий исходника

```
! ... for the specified row span
```

<a id="sym-703228"></a>

## cv::cuda::GpuMat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 260 · prototype

```
CV_WRAP GpuMat cv::cuda::GpuMat::rowRange(Range r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-703229"></a>

## cv::cuda::GpuMat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 263 · prototype

```
CV_WRAP GpuMat cv::cuda::GpuMat::colRange(int startcol,int endcol) const
```

Комментарий исходника

```
! ... for the specified column span
```

<a id="sym-703230"></a>

## cv::cuda::GpuMat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 264 · prototype

```
CV_WRAP GpuMat cv::cuda::GpuMat::colRange(Range r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-703231"></a>

## cv::cuda::GpuMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 267 · prototype

```
GpuMat cv::cuda::GpuMat::operator ()(Range rowRange,Range colRange) const
```

[Разбор связанной реализации](symbols-0704.md#sym-703448)

Комментарий исходника

```
! extracts a rectangular sub-GpuMat (this is a generalized form of row, rowRange etc.)
```

<a id="sym-703232"></a>

## cv::cuda::GpuMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 268 · prototype

```
GpuMat cv::cuda::GpuMat::operator ()(Rect roi) const
```

[Разбор связанной реализации](symbols-0704.md#sym-703449)

<a id="sym-703233"></a>

## cv::cuda::GpuMat::reshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 272 · prototype

```
CV_WRAP GpuMat cv::cuda::GpuMat::reshape(int cn,int rows=0) const
```

Комментарий исходника

```
! creates alternative GpuMat header for the same data, with different
! number of channels and/or different number of rows
```

<a id="sym-703234"></a>

## cv::cuda::GpuMat::locateROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 275 · prototype

```
CV_WRAP void cv::cuda::GpuMat::locateROI(Size & wholeSize,Point & ofs) const
```

Комментарий исходника

```
! locates GpuMat header within a parent GpuMat
```

<a id="sym-703235"></a>

## cv::cuda::GpuMat::adjustROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 278 · prototype

```
CV_WRAP GpuMat & cv::cuda::GpuMat::adjustROI(int dtop,int dbottom,int dleft,int dright)
```

Комментарий исходника

```
! moves/resizes the current GpuMat ROI inside the parent GpuMat
```

<a id="sym-703236"></a>

## cv::cuda::GpuMat::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 282 · prototype

```
CV_WRAP bool cv::cuda::GpuMat::isContinuous() const
```

Комментарий исходника

```
! returns true iff the GpuMat data is continuous
! (i.e. when there are no gaps between successive rows)
```

<a id="sym-703237"></a>

## cv::cuda::GpuMat::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 285 · prototype

```
CV_WRAP size_t cv::cuda::GpuMat::elemSize() const
```

Комментарий исходника

```
! returns element size in bytes
```

<a id="sym-703238"></a>

## cv::cuda::GpuMat::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 288 · prototype

```
CV_WRAP size_t cv::cuda::GpuMat::elemSize1() const
```

Комментарий исходника

```
! returns the size of element channel in bytes
```

<a id="sym-703239"></a>

## cv::cuda::GpuMat::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 291 · prototype

```
CV_WRAP int cv::cuda::GpuMat::type() const
```

Комментарий исходника

```
! returns element type
```

<a id="sym-703240"></a>

## cv::cuda::GpuMat::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 294 · prototype

```
CV_WRAP int cv::cuda::GpuMat::depth() const
```

Комментарий исходника

```
! returns element type
```

<a id="sym-703241"></a>

## cv::cuda::GpuMat::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 297 · prototype

```
CV_WRAP int cv::cuda::GpuMat::channels() const
```

Комментарий исходника

```
! returns number of channels
```

<a id="sym-703242"></a>

## cv::cuda::GpuMat::step1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 300 · prototype

```
CV_WRAP size_t cv::cuda::GpuMat::step1() const
```

Комментарий исходника

```
! returns step/elemSize1()
```

<a id="sym-703243"></a>

## cv::cuda::GpuMat::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 303 · prototype

```
CV_WRAP Size cv::cuda::GpuMat::size() const
```

Комментарий исходника

```
! returns GpuMat size : width == number of columns, height == number of rows
```

<a id="sym-703244"></a>

## cv::cuda::GpuMat::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 306 · prototype

```
CV_WRAP bool cv::cuda::GpuMat::empty() const
```

Комментарий исходника

```
! returns true if GpuMat data is NULL
```

<a id="sym-703245"></a>

## cv::cuda::GpuMat::cudaPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 309 · prototype

```
CV_WRAP void * cv::cuda::GpuMat::cudaPtr() const
```

Комментарий исходника

```
returns pointer to cuda memory
```

<a id="sym-703246"></a>

## cv::cuda::GpuMat::updateContinuityFlag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 312 · prototype

```
CV_WRAP void cv::cuda::GpuMat::updateContinuityFlag()
```

Комментарий исходника

```
! internal use method: updates the continuity flag
```

<a id="sym-703247"></a>

## cv::cuda::GpuData::GpuData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 345 · prototype

```
cv::cuda::GpuData::GpuData(size_t _size)
```

Реализация для этой записи пока не установлена.

<a id="sym-703248"></a>

## cv::cuda::GpuData::~GpuData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 346 · prototype

```
cv::cuda::GpuData::~GpuData()
```

Реализация для этой записи пока не установлена.

<a id="sym-703249"></a>

## cv::cuda::GpuData::GpuData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 348 · prototype

```
cv::cuda::GpuData::GpuData(const GpuData &)
```

Явное объявление · строки 348–348

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-703250"></a>

## cv::cuda::GpuData::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 349 · prototype

```
GpuData & cv::cuda::GpuData::operator =(const GpuData &)
```

Явное объявление · строки 349–349

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-703251"></a>

## cv::cuda::GpuData::GpuData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 351 · prototype

```
cv::cuda::GpuData::GpuData(GpuData &&)
```

Явное объявление · строки 351–351

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-703252"></a>

## cv::cuda::GpuData::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 352 · prototype

```
GpuData & cv::cuda::GpuData::operator =(GpuData &&)
```

Явное объявление · строки 352–352

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-703253"></a>

## cv::cuda::GpuMatND::~GpuMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 366 · prototype

```
cv::cuda::GpuMatND::~GpuMatND()
```

Комментарий исходника

```
! destructor
```

<a id="sym-703254"></a>

## cv::cuda::GpuMatND::GpuMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 369 · prototype

```
cv::cuda::GpuMatND::GpuMatND()
```

[Разбор связанной реализации](symbols-0704.md#sym-703465)

Комментарий исходника

```
! default constructor
```

<a id="sym-703255"></a>

## cv::cuda::GpuMatND::GpuMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 376 · prototype

```
cv::cuda::GpuMatND::GpuMatND(SizeArray size,int type)
```

[Разбор связанной реализации](symbols-0704.md#sym-703466)

Комментарий исходника

```
@overload
@param size Array of integers specifying an n-dimensional array shape.
@param type Array type. Use CV_8UC1, ..., CV_16FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
```

<a id="sym-703256"></a>

## cv::cuda::GpuMatND::GpuMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 390 · prototype

```
cv::cuda::GpuMatND::GpuMatND(SizeArray size,int type,void * data,StepArray step=StepArray ())
```

Комментарий исходника

```
@overload
@param size Array of integers specifying an n-dimensional array shape.
@param type Array type. Use CV_8UC1, ..., CV_16FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
@param data Pointer to the user data. Matrix constructors that take data and step parameters do not
allocate matrix data. Instead, they just initialize the matrix header that points to the specified
data, which means that no data is copied. This operation is very efficient and can be used to
process external data using OpenCV functions. The external data is not automatically deallocated, so
you should take care of it.
@param step Array of _size.size()-1 steps in case of a multi-dimensional array (the last step is always
set to the element size). If not specified, the matrix is assumed to be continuous.
```

<a id="sym-703257"></a>

## cv::cuda::GpuMatND::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 399 · prototype

```
void cv::cuda::GpuMatND::create(SizeArray size,int type)
```

Комментарий исходника

```
@brief Allocates GPU memory.
Suppose there is some GPU memory already allocated. In that case, this method may choose to reuse that
GPU memory under the specific condition: it must be of the same size and type, not externally allocated,
the GPU memory is continuous(i.e., isContinuous() is true), and is not a sub-matrix of another GpuMatND
(i.e., isSubmatrix() is false). In other words, this method guarantees that the GPU memory allocated by
this method is always continuous and is not a sub-region of another GpuMatND.
```

<a id="sym-703258"></a>

## cv::cuda::GpuMatND::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 401 · prototype

```
void cv::cuda::GpuMatND::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-703259"></a>

## cv::cuda::GpuMatND::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 403 · prototype

```
void cv::cuda::GpuMatND::swap(GpuMatND & m)
```

[Разбор связанной реализации](symbols-0704.md#sym-703467)

<a id="sym-703260"></a>

## cv::cuda::GpuMatND::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 410 · prototype

```
GpuMatND cv::cuda::GpuMatND::clone() const
```

Комментарий исходника

```
@brief Creates a full copy of the array and the underlying data.
The method creates a full copy of the array. It mimics the behavior of Mat::clone(), i.e.
the original step is not taken into account. So, the array copy is a continuous array
occupying total()\*elemSize() bytes.
```

<a id="sym-703261"></a>

## cv::cuda::GpuMatND::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 415 · prototype

```
GpuMatND cv::cuda::GpuMatND::clone(Stream & stream) const
```

Комментарий исходника

```
@overload
This overload is non-blocking, so it may return even if the copy operation is not finished.
```

<a id="sym-703262"></a>

## cv::cuda::GpuMatND::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 422 · prototype

```
GpuMatND cv::cuda::GpuMatND::operator ()(const std::vector<Range> & ranges) const
```

Комментарий исходника

```
@brief Extracts a sub-matrix.
The operator makes a new header for the specified sub-array of \*this.
The operator is an O(1) operation, that is, no matrix data is copied.
@param ranges Array of selected ranges along each dimension.
```

<a id="sym-703263"></a>

## cv::cuda::GpuMatND::createGpuMatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 429 · prototype

```
GpuMat cv::cuda::GpuMatND::createGpuMatHeader(IndexArray idx,Range rowRange,Range colRange) const
```

Комментарий исходника

```
@brief Creates a GpuMat header for a 2D plane part of an n-dim matrix.
@note The returned GpuMat is constructed with the constructor for user-allocated data.
That is, It does not perform reference counting.
@note This function does not increment this GpuMatND's reference counter.
```

<a id="sym-703264"></a>

## cv::cuda::GpuMatND::createGpuMatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 437 · prototype

```
GpuMat cv::cuda::GpuMatND::createGpuMatHeader() const
```

Комментарий исходника

```
@overload
Creates a GpuMat header if this GpuMatND is effectively 2D.
@note The returned GpuMat is constructed with the constructor for user-allocated data.
That is, It does not perform reference counting.
@note This function does not increment this GpuMatND's reference counter.
```

<a id="sym-703265"></a>

## cv::cuda::GpuMatND::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 444 · prototype

```
GpuMat cv::cuda::GpuMatND::operator ()(IndexArray idx,Range rowRange,Range colRange) const
```

Комментарий исходника

```
@brief Extracts a 2D plane part of an n-dim matrix.
It differs from createGpuMatHeader(IndexArray, Range, Range) in that it clones a part of this
GpuMatND to the returned GpuMat.
@note This operator does not increment this GpuMatND's reference counter;
```

<a id="sym-703266"></a>

## cv::cuda::GpuMatND::operator GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 450 · prototype

```
cv::cuda::GpuMatND::operator GpuMat() const
```

Комментарий исходника

```
@brief Extracts a 2D plane part of an n-dim matrix if this GpuMatND is effectively 2D.
It differs from createGpuMatHeader() in that it clones a part of this GpuMatND.
@note This operator does not increment this GpuMatND's reference counter;
```

<a id="sym-703267"></a>

## cv::cuda::GpuMatND::GpuMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 452 · prototype

```
cv::cuda::GpuMatND::GpuMatND(const GpuMatND &)
```

Явное объявление · строки 452–452

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-703268"></a>

## cv::cuda::GpuMatND::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 453 · prototype

```
GpuMatND & cv::cuda::GpuMatND::operator =(const GpuMatND &)
```

Явное объявление · строки 453–453

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-703269"></a>

## cv::cuda::GpuMatND::GpuMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 459 · prototype

```
cv::cuda::GpuMatND::GpuMatND(GpuMatND &&)
```

Явное объявление · строки 459–459

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-703270"></a>

## cv::cuda::GpuMatND::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 460 · prototype

```
GpuMatND & cv::cuda::GpuMatND::operator =(GpuMatND &&)
```

Явное объявление · строки 460–460

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-703271"></a>

## cv::cuda::GpuMatND::GpuMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 462 · prototype

```
cv::cuda::GpuMatND::GpuMatND(GpuMatND &&)
```

Явное объявление · строки 462–462

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-703272"></a>

## cv::cuda::GpuMatND::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 463 · prototype

```
GpuMatND & cv::cuda::GpuMatND::operator =(GpuMatND &&)
```

Явное объявление · строки 463–463

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-703273"></a>

## cv::cuda::GpuMatND::upload

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 466 · prototype

```
void cv::cuda::GpuMatND::upload(InputArray src)
```

Реализация для этой записи пока не установлена.

<a id="sym-703274"></a>

## cv::cuda::GpuMatND::upload

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 467 · prototype

```
void cv::cuda::GpuMatND::upload(InputArray src,Stream & stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-703275"></a>

## cv::cuda::GpuMatND::download

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 468 · prototype

```
void cv::cuda::GpuMatND::download(OutputArray dst) const
```

Реализация для этой записи пока не установлена.

<a id="sym-703276"></a>

## cv::cuda::GpuMatND::download

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 469 · prototype

```
void cv::cuda::GpuMatND::download(OutputArray dst,Stream & stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-703277"></a>

## cv::cuda::GpuMatND::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 473 · prototype

```
bool cv::cuda::GpuMatND::isContinuous() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703468)

Комментарий исходника

```
! returns true iff the GpuMatND data is continuous
! (i.e. when there are no gaps between successive rows)
```

<a id="sym-703278"></a>

## cv::cuda::GpuMatND::isSubmatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 476 · prototype

```
bool cv::cuda::GpuMatND::isSubmatrix() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703469)

Комментарий исходника

```
! returns true if the matrix is a sub-matrix of another matrix
```

<a id="sym-703279"></a>

## cv::cuda::GpuMatND::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 479 · prototype

```
size_t cv::cuda::GpuMatND::elemSize() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703470)

Комментарий исходника

```
! returns element size in bytes
```

<a id="sym-703280"></a>

## cv::cuda::GpuMatND::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 482 · prototype

```
size_t cv::cuda::GpuMatND::elemSize1() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703471)

Комментарий исходника

```
! returns the size of element channel in bytes
```

<a id="sym-703281"></a>

## cv::cuda::GpuMatND::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 485 · prototype

```
bool cv::cuda::GpuMatND::empty() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703472)

Комментарий исходника

```
! returns true if data is null
```

<a id="sym-703282"></a>

## cv::cuda::GpuMatND::external

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 488 · prototype

```
bool cv::cuda::GpuMatND::external() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703473)

Комментарий исходника

```
! returns true if not empty and points to external(user-allocated) gpu memory
```

<a id="sym-703283"></a>

## cv::cuda::GpuMatND::getDevicePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 491 · prototype

```
uchar * cv::cuda::GpuMatND::getDevicePtr() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703474)

Комментарий исходника

```
! returns pointer to the first byte of the GPU memory
```

<a id="sym-703284"></a>

## cv::cuda::GpuMatND::total

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 494 · prototype

```
size_t cv::cuda::GpuMatND::total() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703475)

Комментарий исходника

```
! returns the total number of array elements
```

<a id="sym-703285"></a>

## cv::cuda::GpuMatND::totalMemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 497 · prototype

```
size_t cv::cuda::GpuMatND::totalMemSize() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703476)

Комментарий исходника

```
! returns the size of underlying memory in bytes
```

<a id="sym-703286"></a>

## cv::cuda::GpuMatND::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 500 · prototype

```
int cv::cuda::GpuMatND::type() const
```

[Разбор связанной реализации](symbols-0704.md#sym-703477)

Комментарий исходника

```
! returns element type
```

<a id="sym-703287"></a>

## cv::cuda::GpuMatND::setFields

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 504 · prototype

```
void cv::cuda::GpuMatND::setFields(SizeArray size,int type,StepArray step=StepArray ())
```

Комментарий исходника

```
! internal use
```

<a id="sym-703288"></a>

## cv::cuda::createContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 557 · prototype

```
CV_EXPORTS_W void cv::cuda::createContinuous(int rows,int cols,int type,OutputArray arr)
```

Комментарий исходника

```
@brief Creates a continuous matrix.

@param rows Row count.
@param cols Column count.
@param type Type of the matrix.
@param arr Destination matrix. This parameter changes only if it has a proper type and area (
\f$\texttt{rows} \times \texttt{cols}\f$ ).

Matrix is called continuous if its elements are stored continuously, that is, without gaps at the
end of each row.
```

<a id="sym-703289"></a>

## cv::cuda::ensureSizeIsEnough

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 568 · prototype

```
CV_EXPORTS_W void cv::cuda::ensureSizeIsEnough(int rows,int cols,int type,OutputArray arr)
```

Комментарий исходника

```
@brief Ensures that the size of a matrix is big enough and the matrix has a proper type.

@param rows Minimum desired number of rows.
@param cols Minimum desired number of columns.
@param type Desired matrix type.
@param arr Destination matrix.

The function does not reallocate memory if the matrix has proper attributes already.
```

<a id="sym-703290"></a>

## cv::cuda::BufferPool::BufferPool

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 692 · prototype

```
cv::cuda::BufferPool::BufferPool(Stream & stream)
```

Комментарий исходника

```
! Gets the BufferPool for the given stream.
```

<a id="sym-703291"></a>

## cv::cuda::BufferPool::getBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 695 · prototype

```
CV_WRAP GpuMat cv::cuda::BufferPool::getBuffer(int rows,int cols,int type)
```

Комментарий исходника

```
! Allocates a new GpuMat of given size and type.
```

<a id="sym-703292"></a>

## cv::cuda::BufferPool::getBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 698 · function

```
CV_WRAP GpuMat cv::cuda::BufferPool::getBuffer(Size size,int type)
```

Возвращает результат getBuffer с аргументами size.height, size.width, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–698

```
698 Возвращает getBuffer(size.height, size.width, type)
```

<a id="sym-703293"></a>

## cv::cuda::BufferPool::getAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 701 · function

```
CV_WRAP Ptr<GpuMat::Allocator> cv::cuda::BufferPool::getAllocator() const
```

AST · строки 701–701

```
701 Возвращает allocator_
```

<a id="sym-703294"></a>

## cv::cuda::setBufferPoolUsage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 708 · prototype

```
CV_EXPORTS_W void cv::cuda::setBufferPoolUsage(bool on)
```

Комментарий исходника

```
! BufferPool management (must be called before Stream creation)
```

<a id="sym-703295"></a>

## cv::cuda::setBufferPoolConfig

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 709 · prototype

```
CV_EXPORTS_W void cv::cuda::setBufferPoolConfig(int deviceId,size_t stackSize,int stackCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-703296"></a>

## cv::cuda::HostMem::getAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 735 · prototype

```
MatAllocator * cv::cuda::HostMem::getAllocator(HostMem::AllocType alloc_type=HostMem::AllocType::PAGE_LOCKED)
```

Реализация для этой записи пока не установлена.

<a id="sym-703297"></a>

## cv::cuda::HostMem::HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 737 · prototype

```
CV_WRAP cv::cuda::HostMem::HostMem(HostMem::AllocType alloc_type=HostMem::AllocType::PAGE_LOCKED)
```

Реализация для этой записи пока не установлена.

<a id="sym-703298"></a>

## cv::cuda::HostMem::HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 739 · prototype

```
cv::cuda::HostMem::HostMem(const HostMem & m)
```

[Разбор связанной реализации](symbols-0704.md#sym-703479)

<a id="sym-703299"></a>

## cv::cuda::HostMem::HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 741 · prototype

```
CV_WRAP cv::cuda::HostMem::HostMem(int rows,int cols,int type,HostMem::AllocType alloc_type=HostMem::AllocType::PAGE_LOCKED)
```

Реализация для этой записи пока не установлена.

<a id="sym-703300"></a>

## cv::cuda::HostMem::HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 742 · prototype

```
CV_WRAP cv::cuda::HostMem::HostMem(Size size,int type,HostMem::AllocType alloc_type=HostMem::AllocType::PAGE_LOCKED)
```

Реализация для этой записи пока не установлена.

<a id="sym-703301"></a>

## cv::cuda::HostMem::HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 745 · prototype

```
CV_WRAP cv::cuda::HostMem::HostMem(InputArray arr,HostMem::AllocType alloc_type=HostMem::AllocType::PAGE_LOCKED)
```

Комментарий исходника

```
! creates from host memory with coping data
```

<a id="sym-703302"></a>

## cv::cuda::HostMem::~HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 747 · prototype

```
cv::cuda::HostMem::~HostMem()
```

[Разбор связанной реализации](symbols-0704.md#sym-703483)

<a id="sym-703303"></a>

## cv::cuda::HostMem::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 749 · prototype

```
HostMem & cv::cuda::HostMem::operator =(const HostMem & m)
```

[Разбор связанной реализации](symbols-0704.md#sym-703484)

<a id="sym-703304"></a>

## cv::cuda::HostMem::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 752 · prototype

```
CV_WRAP void cv::cuda::HostMem::swap(HostMem & b)
```

Комментарий исходника

```
! swaps with other smart pointer
```

<a id="sym-703305"></a>

## cv::cuda::HostMem::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 755 · prototype

```
CV_WRAP HostMem cv::cuda::HostMem::clone() const
```

Комментарий исходника

```
! returns deep copy of the matrix, i.e. the data is copied
```

<a id="sym-703306"></a>

## cv::cuda::HostMem::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 758 · prototype

```
CV_WRAP void cv::cuda::HostMem::create(int rows,int cols,int type)
```

Комментарий исходника

```
! allocates new matrix data unless the matrix already has specified size and type.
```

<a id="sym-703307"></a>

## cv::cuda::HostMem::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 759 · prototype

```
void cv::cuda::HostMem::create(Size size,int type)
```

[Разбор связанной реализации](symbols-0704.md#sym-703487)

<a id="sym-703308"></a>

## cv::cuda::HostMem::reshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 763 · prototype

```
CV_WRAP HostMem cv::cuda::HostMem::reshape(int cn,int rows=0) const
```

Комментарий исходника

```
! creates alternative HostMem header for the same data, with different
! number of channels and/or different number of rows
```

<a id="sym-703309"></a>

## cv::cuda::HostMem::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 766 · prototype

```
void cv::cuda::HostMem::release()
```

Комментарий исходника

```
! decrements reference counter and released memory if needed.
```

<a id="sym-703310"></a>

## cv::cuda::HostMem::createMatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 769 · prototype

```
CV_WRAP Mat cv::cuda::HostMem::createMatHeader() const
```

Комментарий исходника

```
! returns matrix header with disabled reference counting for HostMem data.
```

<a id="sym-703311"></a>

## cv::cuda::HostMem::createGpuMatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 778 · prototype

```
GpuMat cv::cuda::HostMem::createGpuMatHeader() const
```

Комментарий исходника

```
@brief Maps CPU memory to GPU address space and creates the cuda::GpuMat header without reference counting
for it.

This can be done only if memory was allocated with the SHARED flag and if it is supported by the
hardware. Laptops often share video and CPU memory, so address spaces can be mapped, which
eliminates an extra copy.
```

<a id="sym-703312"></a>

## cv::cuda::HostMem::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 781 · prototype

```
CV_WRAP bool cv::cuda::HostMem::isContinuous() const
```

Комментарий исходника

```
Please see cv::Mat for descriptions
```

<a id="sym-703313"></a>

## cv::cuda::HostMem::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 782 · prototype

```
CV_WRAP size_t cv::cuda::HostMem::elemSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703314"></a>

## cv::cuda::HostMem::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 783 · prototype

```
CV_WRAP size_t cv::cuda::HostMem::elemSize1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703315"></a>

## cv::cuda::HostMem::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 784 · prototype

```
CV_WRAP int cv::cuda::HostMem::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703316"></a>

## cv::cuda::HostMem::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 785 · prototype

```
CV_WRAP int cv::cuda::HostMem::depth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703317"></a>

## cv::cuda::HostMem::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 786 · prototype

```
CV_WRAP int cv::cuda::HostMem::channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703318"></a>

## cv::cuda::HostMem::step1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 787 · prototype

```
CV_WRAP size_t cv::cuda::HostMem::step1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703319"></a>

## cv::cuda::HostMem::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 788 · prototype

```
CV_WRAP Size cv::cuda::HostMem::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703320"></a>

## cv::cuda::HostMem::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 789 · prototype

```
CV_WRAP bool cv::cuda::HostMem::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703321"></a>

## cv::cuda::registerPageLocked

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 809 · prototype

```
CV_EXPORTS_W void cv::cuda::registerPageLocked(Mat & m)
```

Комментарий исходника

```
@brief Page-locks the memory of matrix and maps it for the device(s).

@param m Input matrix.
```

<a id="sym-703322"></a>

## cv::cuda::unregisterPageLocked

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 815 · prototype

```
CV_EXPORTS_W void cv::cuda::unregisterPageLocked(Mat & m)
```

Комментарий исходника

```
@brief Unmaps the memory of matrix and makes it pageable again.

@param m Input matrix.
```

<a id="sym-703323"></a>

## cv::cuda::Stream::this_type_does_not_support_comparisons

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 851 · function

```
void cv::cuda::Stream::this_type_does_not_support_comparisons() const
```

AST · строки 851–851

```
851 Пустое тело функции.
```

<a id="sym-703324"></a>

## cv::cuda::Stream::Stream

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 857 · prototype

```
CV_WRAP cv::cuda::Stream::Stream()
```

Комментарий исходника

```
! creates a new asynchronous stream
```

<a id="sym-703325"></a>

## cv::cuda::Stream::Stream

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 860 · prototype

```
CV_WRAP cv::cuda::Stream::Stream(const Ptr<GpuMat::Allocator> & allocator)
```

Комментарий исходника

```
! creates a new asynchronous stream with custom allocator
```

<a id="sym-703326"></a>

## cv::cuda::Stream::Stream

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 872 · prototype

```
CV_WRAP cv::cuda::Stream::Stream(const size_t cudaFlags)
```

Комментарий исходника

```
@brief creates a new Stream using the cudaFlags argument to determine the behaviors of the stream

@note The cudaFlags parameter is passed to the underlying api cudaStreamCreateWithFlags() and
supports the same parameter values.
@code
// creates an OpenCV cuda::Stream that manages an asynchronous, non-blocking,
// non-default CUDA stream
cv::cuda::Stream cvStream(cudaStreamNonBlocking);
@endcode
```

<a id="sym-703327"></a>

## cv::cuda::Stream::queryIfComplete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 876 · prototype

```
CV_WRAP bool cv::cuda::Stream::queryIfComplete() const
```

Комментарий исходника

```
@brief Returns true if the current stream queue is finished. Otherwise, it returns false.
```

<a id="sym-703328"></a>

## cv::cuda::Stream::waitForCompletion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 880 · prototype

```
CV_WRAP void cv::cuda::Stream::waitForCompletion()
```

Комментарий исходника

```
@brief Blocks the current CPU thread until all operations in the stream are complete.
```

<a id="sym-703329"></a>

## cv::cuda::Stream::waitEvent

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 884 · prototype

```
CV_WRAP void cv::cuda::Stream::waitEvent(const Event & event)
```

Комментарий исходника

```
@brief Makes a compute stream wait on an event.
```

<a id="sym-703330"></a>

## cv::cuda::Stream::enqueueHostCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 894 · prototype

```
void cv::cuda::Stream::enqueueHostCallback(StreamCallback callback,void * userData)
```

Комментарий исходника

```
@brief Adds a callback to be called on the host after all currently enqueued items in the stream have
completed.

@note Callbacks must not make any CUDA API calls. Callbacks must not perform any synchronization
that may depend on outstanding device work or other callbacks that are not mandated to run earlier.
Callbacks without a mandated order (in independent streams) execute in undefined order and may be
serialized.
```

<a id="sym-703331"></a>

## cv::cuda::Stream::Null

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 897 · prototype

```
CV_WRAP Stream & cv::cuda::Stream::Null()
```

Комментарий исходника

```
! return Stream object for default CUDA stream
```

<a id="sym-703332"></a>

## cv::cuda::Stream::operator bool_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 900 · prototype

```
cv::cuda::Stream::operator bool_type() const
```

Комментарий исходника

```
! returns true if stream object is not default (!= 0)
```

<a id="sym-703333"></a>

## cv::cuda::Stream::cudaPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 903 · prototype

```
CV_WRAP void * cv::cuda::Stream::cudaPtr() const
```

Комментарий исходника

```
! return Pointer to CUDA stream
```

<a id="sym-703334"></a>

## cv::cuda::Stream::Stream

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 909 · prototype

```
cv::cuda::Stream::Stream(const Ptr<Impl> & impl)
```

[Разбор связанной реализации](symbols-0704.md#sym-703499)

<a id="sym-703335"></a>

## cv::cuda::Event::Event

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 927 · prototype

```
CV_WRAP cv::cuda::Event::Event(Event::CreateFlags flags=Event::CreateFlags::DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-703336"></a>

## cv::cuda::Event::record

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 930 · prototype

```
CV_WRAP void cv::cuda::Event::record(Stream & stream=Stream::Null ())
```

Комментарий исходника

```
! records an event
```

<a id="sym-703337"></a>

## cv::cuda::Event::queryIfComplete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 933 · prototype

```
CV_WRAP bool cv::cuda::Event::queryIfComplete() const
```

Комментарий исходника

```
! queries an event's status
```

<a id="sym-703338"></a>

## cv::cuda::Event::waitForCompletion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 936 · prototype

```
CV_WRAP void cv::cuda::Event::waitForCompletion()
```

Комментарий исходника

```
! waits for an event to complete
```

<a id="sym-703339"></a>

## cv::cuda::Event::elapsedTime

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 939 · prototype

```
CV_WRAP float cv::cuda::Event::elapsedTime(const Event & start,const Event & end)
```

Комментарий исходника

```
! computes the elapsed time between events
```

<a id="sym-703340"></a>

## cv::cuda::Event::Event

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 945 · prototype

```
cv::cuda::Event::Event(const Ptr<Impl> & impl)
```

[Разбор связанной реализации](symbols-0704.md#sym-703500)

<a id="sym-703341"></a>

## cv::cuda::getCudaEnabledDeviceCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 965 · prototype

```
CV_EXPORTS_W int cv::cuda::getCudaEnabledDeviceCount()
```

Комментарий исходника

```
@brief Returns the number of installed CUDA-enabled devices.

Use this function before any other CUDA functions calls. If OpenCV is compiled without CUDA support,
this function returns 0. If the CUDA driver is not installed, or is incompatible, this function
returns -1.
```

<a id="sym-703342"></a>

## cv::cuda::setDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 973 · prototype

```
CV_EXPORTS_W void cv::cuda::setDevice(int device)
```

Комментарий исходника

```
@brief Sets a device and initializes it for the current thread.

@param device System index of a CUDA device starting with 0.

If the call of this function is omitted, a default device is initialized at the fist CUDA usage.
```

<a id="sym-703343"></a>

## cv::cuda::getDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 977 · prototype

```
CV_EXPORTS_W int cv::cuda::getDevice()
```

Комментарий исходника

```
@brief Returns the current device index set by cuda::setDevice or initialized by default.
```

<a id="sym-703344"></a>

## cv::cuda::resetDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 984 · prototype

```
CV_EXPORTS_W void cv::cuda::resetDevice()
```

Комментарий исходника

```
@brief Explicitly destroys and cleans up all resources associated with the current device in the current
process.

Any subsequent API call to this device will reinitialize the device.
```

<a id="sym-703345"></a>

## cv::cuda::deviceSupports

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1009 · prototype

```
CV_EXPORTS bool cv::cuda::deviceSupports(FeatureSet feature_set)
```

Комментарий исходника

```
! checks whether current device supports the given feature
```

<a id="sym-703346"></a>

## cv::cuda::TargetArchs::builtWith

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1024 · prototype

```
bool cv::cuda::TargetArchs::builtWith(FeatureSet feature_set)
```

Комментарий исходника

```
@brief The following method checks whether the module was built with the support of the given feature:

@param feature_set Features to be checked. See :ocvcuda::FeatureSet.
```

<a id="sym-703347"></a>

## cv::cuda::TargetArchs::has

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1032 · prototype

```
CV_WRAP bool cv::cuda::TargetArchs::has(int major,int minor)
```

Комментарий исходника

```
@brief There is a set of methods to check whether the module contains intermediate (PTX) or binary CUDA
code for the given architecture(s):

@param major Major compute capability version.
@param minor Minor compute capability version.
```

<a id="sym-703348"></a>

## cv::cuda::TargetArchs::hasPtx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1033 · prototype

```
CV_WRAP bool cv::cuda::TargetArchs::hasPtx(int major,int minor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 652](symbols-0704.md#sym-703501)

<a id="sym-703349"></a>

## cv::cuda::TargetArchs::hasBin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1034 · prototype

```
CV_WRAP bool cv::cuda::TargetArchs::hasBin(int major,int minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-703350"></a>

## cv::cuda::TargetArchs::hasEqualOrLessPtx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1036 · prototype

```
CV_WRAP bool cv::cuda::TargetArchs::hasEqualOrLessPtx(int major,int minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-703351"></a>

## cv::cuda::TargetArchs::hasEqualOrGreater

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1037 · prototype

```
CV_WRAP bool cv::cuda::TargetArchs::hasEqualOrGreater(int major,int minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-703352"></a>

## cv::cuda::TargetArchs::hasEqualOrGreaterPtx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1038 · prototype

```
CV_WRAP bool cv::cuda::TargetArchs::hasEqualOrGreaterPtx(int major,int minor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 658](symbols-0704.md#sym-703502)

<a id="sym-703353"></a>

## cv::cuda::TargetArchs::hasEqualOrGreaterBin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1039 · prototype

```
CV_WRAP bool cv::cuda::TargetArchs::hasEqualOrGreaterBin(int major,int minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-703354"></a>

## cv::cuda::DeviceInfo::DeviceInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1048 · prototype

```
CV_WRAP cv::cuda::DeviceInfo::DeviceInfo()
```

Комментарий исходника

```
! creates DeviceInfo object for the current GPU
```

<a id="sym-703355"></a>

## cv::cuda::DeviceInfo::DeviceInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1057 · prototype

```
CV_WRAP cv::cuda::DeviceInfo::DeviceInfo(int device_id)
```

Комментарий исходника

```
@brief The constructors.

@param device_id System index of the CUDA device starting with 0.

Constructs the DeviceInfo object for the specified device. If device_id parameter is missed, it
constructs an object for the current device.
```

<a id="sym-703356"></a>

## cv::cuda::DeviceInfo::deviceID

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1061 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::deviceID() const
```

Комментарий исходника

```
@brief Returns system index of the CUDA device starting with 0.
```

<a id="sym-703357"></a>

## cv::cuda::DeviceInfo::name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1064 · prototype

```
const char * cv::cuda::DeviceInfo::name() const
```

Комментарий исходника

```
! ASCII string identifying device
```

<a id="sym-703358"></a>

## cv::cuda::DeviceInfo::totalGlobalMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1067 · prototype

```
CV_WRAP size_t cv::cuda::DeviceInfo::totalGlobalMem() const
```

Комментарий исходника

```
! global memory available on device in bytes
```

<a id="sym-703359"></a>

## cv::cuda::DeviceInfo::sharedMemPerBlock

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1070 · prototype

```
CV_WRAP size_t cv::cuda::DeviceInfo::sharedMemPerBlock() const
```

Комментарий исходника

```
! shared memory available per block in bytes
```

<a id="sym-703360"></a>

## cv::cuda::DeviceInfo::regsPerBlock

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1073 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::regsPerBlock() const
```

Комментарий исходника

```
! 32-bit registers available per block
```

<a id="sym-703361"></a>

## cv::cuda::DeviceInfo::warpSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1076 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::warpSize() const
```

Комментарий исходника

```
! warp size in threads
```

<a id="sym-703362"></a>

## cv::cuda::DeviceInfo::memPitch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1079 · prototype

```
CV_WRAP size_t cv::cuda::DeviceInfo::memPitch() const
```

Комментарий исходника

```
! maximum pitch in bytes allowed by memory copies
```

<a id="sym-703363"></a>

## cv::cuda::DeviceInfo::maxThreadsPerBlock

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1082 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::maxThreadsPerBlock() const
```

Комментарий исходника

```
! maximum number of threads per block
```

<a id="sym-703364"></a>

## cv::cuda::DeviceInfo::maxThreadsDim

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1085 · prototype

```
CV_WRAP Vec3i cv::cuda::DeviceInfo::maxThreadsDim() const
```

Комментарий исходника

```
! maximum size of each dimension of a block
```

<a id="sym-703365"></a>

## cv::cuda::DeviceInfo::maxGridSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1088 · prototype

```
CV_WRAP Vec3i cv::cuda::DeviceInfo::maxGridSize() const
```

Комментарий исходника

```
! maximum size of each dimension of a grid
```

<a id="sym-703366"></a>

## cv::cuda::DeviceInfo::clockRate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1091 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::clockRate() const
```

Комментарий исходника

```
! clock frequency in kilohertz
```

<a id="sym-703367"></a>

## cv::cuda::DeviceInfo::totalConstMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1094 · prototype

```
CV_WRAP size_t cv::cuda::DeviceInfo::totalConstMem() const
```

Комментарий исходника

```
! constant memory available on device in bytes
```

<a id="sym-703368"></a>

## cv::cuda::DeviceInfo::majorVersion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1097 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::majorVersion() const
```

Комментарий исходника

```
! major compute capability
```

<a id="sym-703369"></a>

## cv::cuda::DeviceInfo::minorVersion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1100 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::minorVersion() const
```

Комментарий исходника

```
! minor compute capability
```

<a id="sym-703370"></a>

## cv::cuda::DeviceInfo::textureAlignment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1103 · prototype

```
CV_WRAP size_t cv::cuda::DeviceInfo::textureAlignment() const
```

Комментарий исходника

```
! alignment requirement for textures
```

<a id="sym-703371"></a>

## cv::cuda::DeviceInfo::texturePitchAlignment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1106 · prototype

```
CV_WRAP size_t cv::cuda::DeviceInfo::texturePitchAlignment() const
```

Комментарий исходника

```
! pitch alignment requirement for texture references bound to pitched memory
```

<a id="sym-703372"></a>

## cv::cuda::DeviceInfo::multiProcessorCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1109 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::multiProcessorCount() const
```

Комментарий исходника

```
! number of multiprocessors on device
```

<a id="sym-703373"></a>

## cv::cuda::DeviceInfo::kernelExecTimeoutEnabled

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1112 · prototype

```
CV_WRAP bool cv::cuda::DeviceInfo::kernelExecTimeoutEnabled() const
```

Комментарий исходника

```
! specified whether there is a run time limit on kernels
```

<a id="sym-703374"></a>

## cv::cuda::DeviceInfo::integrated

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1115 · prototype

```
CV_WRAP bool cv::cuda::DeviceInfo::integrated() const
```

Комментарий исходника

```
! device is integrated as opposed to discrete
```

<a id="sym-703375"></a>

## cv::cuda::DeviceInfo::canMapHostMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1118 · prototype

```
CV_WRAP bool cv::cuda::DeviceInfo::canMapHostMemory() const
```

Комментарий исходника

```
! device can map host memory with cudaHostAlloc/cudaHostGetDevicePointer
```

<a id="sym-703376"></a>

## cv::cuda::DeviceInfo::computeMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1129 · prototype

```
CV_WRAP DeviceInfo::ComputeMode cv::cuda::DeviceInfo::computeMode() const
```

Комментарий исходника

```
! compute mode
```

<a id="sym-703377"></a>

## cv::cuda::DeviceInfo::maxTexture1D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1132 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::maxTexture1D() const
```

Комментарий исходника

```
! maximum 1D texture size
```

<a id="sym-703378"></a>

## cv::cuda::DeviceInfo::maxTexture1DMipmap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1135 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::maxTexture1DMipmap() const
```

Комментарий исходника

```
! maximum 1D mipmapped texture size
```

<a id="sym-703379"></a>

## cv::cuda::DeviceInfo::maxTexture1DLinear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1138 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::maxTexture1DLinear() const
```

Комментарий исходника

```
! maximum size for 1D textures bound to linear memory
```

<a id="sym-703380"></a>

## cv::cuda::DeviceInfo::maxTexture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1141 · prototype

```
CV_WRAP Vec2i cv::cuda::DeviceInfo::maxTexture2D() const
```

Комментарий исходника

```
! maximum 2D texture dimensions
```

<a id="sym-703381"></a>

## cv::cuda::DeviceInfo::maxTexture2DMipmap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1144 · prototype

```
CV_WRAP Vec2i cv::cuda::DeviceInfo::maxTexture2DMipmap() const
```

Комментарий исходника

```
! maximum 2D mipmapped texture dimensions
```

<a id="sym-703382"></a>

## cv::cuda::DeviceInfo::maxTexture2DLinear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1147 · prototype

```
CV_WRAP Vec3i cv::cuda::DeviceInfo::maxTexture2DLinear() const
```

Комментарий исходника

```
! maximum dimensions (width, height, pitch) for 2D textures bound to pitched memory
```

<a id="sym-703383"></a>

## cv::cuda::DeviceInfo::maxTexture2DGather

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1150 · prototype

```
CV_WRAP Vec2i cv::cuda::DeviceInfo::maxTexture2DGather() const
```

Комментарий исходника

```
! maximum 2D texture dimensions if texture gather operations have to be performed
```

<a id="sym-703384"></a>

## cv::cuda::DeviceInfo::maxTexture3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1153 · prototype

```
CV_WRAP Vec3i cv::cuda::DeviceInfo::maxTexture3D() const
```

Комментарий исходника

```
! maximum 3D texture dimensions
```

<a id="sym-703385"></a>

## cv::cuda::DeviceInfo::maxTextureCubemap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1156 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::maxTextureCubemap() const
```

Комментарий исходника

```
! maximum Cubemap texture dimensions
```

<a id="sym-703386"></a>

## cv::cuda::DeviceInfo::maxTexture1DLayered

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1159 · prototype

```
CV_WRAP Vec2i cv::cuda::DeviceInfo::maxTexture1DLayered() const
```

Комментарий исходника

```
! maximum 1D layered texture dimensions
```

<a id="sym-703387"></a>

## cv::cuda::DeviceInfo::maxTexture2DLayered

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1162 · prototype

```
CV_WRAP Vec3i cv::cuda::DeviceInfo::maxTexture2DLayered() const
```

Комментарий исходника

```
! maximum 2D layered texture dimensions
```

<a id="sym-703388"></a>

## cv::cuda::DeviceInfo::maxTextureCubemapLayered

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1165 · prototype

```
CV_WRAP Vec2i cv::cuda::DeviceInfo::maxTextureCubemapLayered() const
```

Комментарий исходника

```
! maximum Cubemap layered texture dimensions
```

<a id="sym-703389"></a>

## cv::cuda::DeviceInfo::maxSurface1D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1168 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::maxSurface1D() const
```

Комментарий исходника

```
! maximum 1D surface size
```

<a id="sym-703390"></a>

## cv::cuda::DeviceInfo::maxSurface2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1171 · prototype

```
CV_WRAP Vec2i cv::cuda::DeviceInfo::maxSurface2D() const
```

Комментарий исходника

```
! maximum 2D surface dimensions
```

<a id="sym-703391"></a>

## cv::cuda::DeviceInfo::maxSurface3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1174 · prototype

```
CV_WRAP Vec3i cv::cuda::DeviceInfo::maxSurface3D() const
```

Комментарий исходника

```
! maximum 3D surface dimensions
```

<a id="sym-703392"></a>

## cv::cuda::DeviceInfo::maxSurface1DLayered

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1177 · prototype

```
CV_WRAP Vec2i cv::cuda::DeviceInfo::maxSurface1DLayered() const
```

Комментарий исходника

```
! maximum 1D layered surface dimensions
```

<a id="sym-703393"></a>

## cv::cuda::DeviceInfo::maxSurface2DLayered

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1180 · prototype

```
CV_WRAP Vec3i cv::cuda::DeviceInfo::maxSurface2DLayered() const
```

Комментарий исходника

```
! maximum 2D layered surface dimensions
```

<a id="sym-703394"></a>

## cv::cuda::DeviceInfo::maxSurfaceCubemap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1183 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::maxSurfaceCubemap() const
```

Комментарий исходника

```
! maximum Cubemap surface dimensions
```

<a id="sym-703395"></a>

## cv::cuda::DeviceInfo::maxSurfaceCubemapLayered

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1186 · prototype

```
CV_WRAP Vec2i cv::cuda::DeviceInfo::maxSurfaceCubemapLayered() const
```

Комментарий исходника

```
! maximum Cubemap layered surface dimensions
```

<a id="sym-703396"></a>

## cv::cuda::DeviceInfo::surfaceAlignment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1189 · prototype

```
CV_WRAP size_t cv::cuda::DeviceInfo::surfaceAlignment() const
```

Комментарий исходника

```
! alignment requirements for surfaces
```

<a id="sym-703397"></a>

## cv::cuda::DeviceInfo::concurrentKernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1192 · prototype

```
CV_WRAP bool cv::cuda::DeviceInfo::concurrentKernels() const
```

Комментарий исходника

```
! device can possibly execute multiple kernels concurrently
```

<a id="sym-703398"></a>

## cv::cuda::DeviceInfo::ECCEnabled

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1195 · prototype

```
CV_WRAP bool cv::cuda::DeviceInfo::ECCEnabled() const
```

Комментарий исходника

```
! device has ECC support enabled
```

<a id="sym-703399"></a>

## cv::cuda::DeviceInfo::pciBusID

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1198 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::pciBusID() const
```

Комментарий исходника

```
! PCI bus ID of the device
```

<a id="sym-703400"></a>

## cv::cuda::DeviceInfo::pciDeviceID

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1201 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::pciDeviceID() const
```

Комментарий исходника

```
! PCI device ID of the device
```

<a id="sym-703401"></a>

## cv::cuda::DeviceInfo::pciDomainID

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1204 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::pciDomainID() const
```

Комментарий исходника

```
! PCI domain ID of the device
```

<a id="sym-703402"></a>

## cv::cuda::DeviceInfo::tccDriver

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1207 · prototype

```
CV_WRAP bool cv::cuda::DeviceInfo::tccDriver() const
```

Комментарий исходника

```
! true if device is a Tesla device using TCC driver, false otherwise
```

<a id="sym-703403"></a>

## cv::cuda::DeviceInfo::asyncEngineCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1210 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::asyncEngineCount() const
```

Комментарий исходника

```
! number of asynchronous engines
```

<a id="sym-703404"></a>

## cv::cuda::DeviceInfo::unifiedAddressing

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1213 · prototype

```
CV_WRAP bool cv::cuda::DeviceInfo::unifiedAddressing() const
```

Комментарий исходника

```
! device shares a unified address space with the host
```

<a id="sym-703405"></a>

## cv::cuda::DeviceInfo::memoryClockRate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1216 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::memoryClockRate() const
```

Комментарий исходника

```
! peak memory clock frequency in kilohertz
```

<a id="sym-703406"></a>

## cv::cuda::DeviceInfo::memoryBusWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1219 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::memoryBusWidth() const
```

Комментарий исходника

```
! global memory bus width in bits
```

<a id="sym-703407"></a>

## cv::cuda::DeviceInfo::l2CacheSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1222 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::l2CacheSize() const
```

Комментарий исходника

```
! size of L2 cache in bytes
```

<a id="sym-703408"></a>

## cv::cuda::DeviceInfo::maxThreadsPerMultiProcessor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1225 · prototype

```
CV_WRAP int cv::cuda::DeviceInfo::maxThreadsPerMultiProcessor() const
```

Комментарий исходника

```
! maximum resident threads per multiprocessor
```

<a id="sym-703409"></a>

## cv::cuda::DeviceInfo::queryMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1228 · prototype

```
CV_WRAP void cv::cuda::DeviceInfo::queryMemory(size_t & totalMemory,size_t & freeMemory) const
```

Комментарий исходника

```
! gets free and total device memory
```

<a id="sym-703410"></a>

## cv::cuda::DeviceInfo::freeMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1229 · prototype

```
CV_WRAP size_t cv::cuda::DeviceInfo::freeMemory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703411"></a>

## cv::cuda::DeviceInfo::totalMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1230 · prototype

```
CV_WRAP size_t cv::cuda::DeviceInfo::totalMemory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-703412"></a>

## cv::cuda::DeviceInfo::supports

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1238 · prototype

```
bool cv::cuda::DeviceInfo::supports(FeatureSet feature_set) const
```

[Разбор связанной реализации](symbols-0704.md#sym-703508)

Комментарий исходника

```
@brief Provides information on CUDA feature support.

@param feature_set Features to be checked. See cuda::FeatureSet.

This function returns true if the device has the specified CUDA feature. Otherwise, it returns false
```

<a id="sym-703413"></a>

## cv::cuda::DeviceInfo::isCompatible

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1245 · prototype

```
CV_WRAP bool cv::cuda::DeviceInfo::isCompatible() const
```

Комментарий исходника

```
@brief Checks the CUDA module and device compatibility.

This function returns true if the CUDA module can be run on the specified device. Otherwise, it
returns false .
```

<a id="sym-703414"></a>

## cv::cuda::printCudaDeviceInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1251 · prototype

```
CV_EXPORTS_W void cv::cuda::printCudaDeviceInfo(int device)
```

Реализация для этой записи пока не установлена.

<a id="sym-703415"></a>

## cv::cuda::printShortCudaDeviceInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1252 · prototype

```
CV_EXPORTS_W void cv::cuda::printShortCudaDeviceInfo(int device)
```

Реализация для этой записи пока не установлена.

<a id="sym-703416"></a>

## cv::cuda::convertFp16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.hpp, строка 1261 · prototype

```
CV_EXPORTS void cv::cuda::convertFp16(InputArray _src,OutputArray _dst,Stream & stream=Stream::Null ())
```

Комментарий исходника

```
@brief Converts an array to half precision floating number.

@param _src input array.
@param _dst output array.
@param stream Stream for the asynchronous version.
@sa convertFp16
```

<a id="sym-703417"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 58 · function

```
cv::cuda::GpuMat::GpuMat(Allocator * allocator_)
```

AST · строки 58–60

```
59 Инициализирует — : flags(0), rows(0), cols(0), step(0), data(0), refcount(0), datastart(0), dataend(0), allocator(allocator_)
60 Пустое тело функции.
```

<a id="sym-703418"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 63 · function

```
cv::cuda::GpuMat::GpuMat(int rows_,int cols_,int type_,Allocator * allocator_)
```

AST · строки 63–68

```
64 Инициализирует — : flags(0), rows(0), cols(0), step(0), data(0), refcount(0), datastart(0), dataend(0), allocator(allocator_)
66 Если (rows_ > 0 && cols_ > 0)
67   Вызывает create(rows_, cols_, type_)
```

<a id="sym-703419"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 71 · function

```
cv::cuda::GpuMat::GpuMat(Size size_,int type_,Allocator * allocator_)
```

AST · строки 71–76

```
72 Инициализирует — : flags(0), rows(0), cols(0), step(0), data(0), refcount(0), datastart(0), dataend(0), allocator(allocator_)
74 Если (size_.height > 0 && size_.width > 0)
75   Вызывает create(size_.height, size_.width, type_)
```

<a id="sym-703420"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 79 · function

```
cv::cuda::GpuMat::GpuMat(int rows_,int cols_,int type_,Scalar s_,Allocator * allocator_)
```

AST · строки 79–87

```
80 Инициализирует — : flags(0), rows(0), cols(0), step(0), data(0), refcount(0), datastart(0), dataend(0), allocator(allocator_)
82 Если (rows_ > 0 && cols_ > 0)
84   Вызывает create(rows_, cols_, type_)
85   Вызывает setTo(s_)
```

<a id="sym-703421"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 90 · function

```
cv::cuda::GpuMat::GpuMat(Size size_,int type_,Scalar s_,Allocator * allocator_)
```

AST · строки 90–98

```
91 Инициализирует — : flags(0), rows(0), cols(0), step(0), data(0), refcount(0), datastart(0), dataend(0), allocator(allocator_)
93 Если (size_.height > 0 && size_.width > 0)
95   Вызывает create(size_.height, size_.width, type_)
96   Вызывает setTo(s_)
```

<a id="sym-703422"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 101 · function

```
cv::cuda::GpuMat::GpuMat(const GpuMat & m)
```

AST · строки 101–106

```
102 Инициализирует — : flags(m.flags), rows(m.rows), cols(m.cols), step(m.step), data(m.data), refcount(m.refcount), datastart(m.datastart), dataend(m.dataend), allocator(m.allocator)
104 Если (refcount)
105   Вызывает CV_XADD(refcount, 1)
```

<a id="sym-703423"></a>

## cv::cuda::GpuMat::GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 109 · function

```
cv::cuda::GpuMat::GpuMat(InputArray arr,Allocator * allocator_)
```

AST · строки 109–113

```
109 Инициализирует — : flags(0), rows(0), cols(0), step(0), data(0), refcount(0), datastart(0), dataend(0), allocator(allocator_)
112 Вызывает upload(arr)
```

<a id="sym-703424"></a>

## cv::cuda::GpuMat::~GpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 116 · function

```
cv::cuda::GpuMat::~GpuMat()
```

Передаёт управление release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает release()
```

<a id="sym-703425"></a>

## cv::cuda::GpuMat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 122 · function

```
GpuMat & cv::cuda::GpuMat::operator =(const GpuMat & m)
```

Границы Ctags · строки 122–131

```
124 Если (this != &m)
126   Объявляет — GpuMat temp(m);
127   Вызывает swap(temp)
130 Возвращает *this
```

<a id="sym-703426"></a>

## cv::cuda::GpuMat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 134 · function

```
void cv::cuda::GpuMat::create(Size size_,int type_)
```

Передаёт управление create с аргументами size_.height, size_.width, type_. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает create(size_.height, size_.width, type_)
```

<a id="sym-703427"></a>

## cv::cuda::GpuMat::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 140 · function

```
void cv::cuda::GpuMat::swap(GpuMat & b)
```

AST · строки 140–151

```
142 Вызывает std::swap(flags, b.flags)
143 Вызывает std::swap(rows, b.rows)
144 Вызывает std::swap(cols, b.cols)
145 Вызывает std::swap(step, b.step)
146 Вызывает std::swap(data, b.data)
147 Вызывает std::swap(datastart, b.datastart)
148 Вызывает std::swap(dataend, b.dataend)
149 Вызывает std::swap(refcount, b.refcount)
150 Вызывает std::swap(allocator, b.allocator)
```

<a id="sym-703428"></a>

## cv::cuda::GpuMat::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 154 · function

```
GpuMat cv::cuda::GpuMat::clone() const
```

AST · строки 154–159

```
156 Объявляет — GpuMat m;
157 Вызывает copyTo(m)
158 Возвращает m
```

<a id="sym-703429"></a>

## cv::cuda::GpuMat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 162 · function

```
void cv::cuda::GpuMat::copyTo(OutputArray dst,InputArray mask) const
```

AST · строки 162–165

```
164 Вызывает copyTo(dst, mask, Stream::Null())
```

<a id="sym-703430"></a>

## cv::cuda::GpuMat::setTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 168 · function

```
GpuMat & cv::cuda::GpuMat::setTo(Scalar s)
```

Границы Ctags · строки 168–171

```
170 Возвращает setTo(s, Stream::Null())
```

<a id="sym-703431"></a>

## cv::cuda::GpuMat::setTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 174 · function

```
GpuMat & cv::cuda::GpuMat::setTo(Scalar s,InputArray mask)
```

Границы Ctags · строки 174–177

```
176 Возвращает setTo(s, mask, Stream::Null())
```

<a id="sym-703432"></a>

## cv::cuda::GpuMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 180 · function

```
void cv::cuda::GpuMat::convertTo(OutputArray dst,int rtype) const
```

AST · строки 180–183

```
182 Вызывает convertTo(dst, rtype, Stream::Null())
```

<a id="sym-703433"></a>

## cv::cuda::GpuMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 186 · function

```
void cv::cuda::GpuMat::convertTo(OutputArray dst,int rtype,double alpha,double beta) const
```

AST · строки 186–189

```
188 Вызывает convertTo(dst, rtype, alpha, beta, Stream::Null())
```

<a id="sym-703434"></a>

## cv::cuda::GpuMat::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 192 · function

```
void cv::cuda::GpuMat::convertTo(OutputArray dst,int rtype,double alpha,Stream & stream) const
```

Передаёт управление convertTo с аргументами dst, rtype, alpha, 0.0, stream. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает convertTo(dst, rtype, alpha, 0.0, stream)
```

<a id="sym-703435"></a>

## cv::cuda::GpuMat::assignTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 198 · function

```
void cv::cuda::GpuMat::assignTo(GpuMat & m,int _type) const
```

AST · строки 198–204

```
200 Если (_type < 0)
201   Записывает в m значение *this
202 Иначе
203   Вызывает convertTo(m, _type)
```

<a id="sym-703436"></a>

## cv::cuda::GpuMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 207 · function

```
uchar * cv::cuda::GpuMat::ptr(int y)
```

AST · строки 207–211

```
209 Вызывает CV_DbgAssert( (unsigned)y < (unsigned)rows )
210 Возвращает data + step * y
```

<a id="sym-703437"></a>

## cv::cuda::GpuMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 214 · function

```
const uchar * cv::cuda::GpuMat::ptr(int y) const
```

AST · строки 214–218

```
216 Вызывает CV_DbgAssert( (unsigned)y < (unsigned)rows )
217 Возвращает data + step * y
```

<a id="sym-703438"></a>

## cv::cuda::GpuMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 221 · function

```
_Tp * cv::cuda::GpuMat::ptr(int y)
```

AST · строки 221–224

```
223 Возвращает (_Tp*)ptr(y)
```

<a id="sym-703439"></a>

## cv::cuda::GpuMat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 227 · function

```
const _Tp * cv::cuda::GpuMat::ptr(int y) const
```

AST · строки 227–230

```
229 Возвращает (const _Tp*)ptr(y)
```

<a id="sym-703440"></a>

## cv::cuda::GpuMat::operator PtrStepSz<T>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 233 · function

```
cv::cuda::GpuMat::operator PtrStepSz<T>() const
```

Границы Ctags · строки 233–236

```
235 Возвращает PtrStepSz<T>(rows, cols, (T*)data, step)
```

<a id="sym-703441"></a>

## cv::cuda::GpuMat::operator PtrStep<T>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 239 · function

```
cv::cuda::GpuMat::operator PtrStep<T>() const
```

Границы Ctags · строки 239–242

```
241 Возвращает PtrStep<T>((T*)data, step)
```

<a id="sym-703442"></a>

## cv::cuda::GpuMat::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 245 · function

```
GpuMat cv::cuda::GpuMat::row(int y) const
```

AST · строки 245–248

```
247 Возвращает GpuMat(*this, Range(y, y+1), Range::all())
```

<a id="sym-703443"></a>

## cv::cuda::GpuMat::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 251 · function

```
GpuMat cv::cuda::GpuMat::col(int x) const
```

AST · строки 251–254

```
253 Возвращает GpuMat(*this, Range::all(), Range(x, x+1))
```

<a id="sym-703444"></a>

## cv::cuda::GpuMat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 257 · function

```
GpuMat cv::cuda::GpuMat::rowRange(int startrow,int endrow) const
```

AST · строки 257–260

```
259 Возвращает GpuMat(*this, Range(startrow, endrow), Range::all())
```

<a id="sym-703445"></a>

## cv::cuda::GpuMat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 263 · function

```
GpuMat cv::cuda::GpuMat::rowRange(Range r) const
```

AST · строки 263–266

```
265 Возвращает GpuMat(*this, r, Range::all())
```

<a id="sym-703446"></a>

## cv::cuda::GpuMat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 269 · function

```
GpuMat cv::cuda::GpuMat::colRange(int startcol,int endcol) const
```

AST · строки 269–272

```
271 Возвращает GpuMat(*this, Range::all(), Range(startcol, endcol))
```

<a id="sym-703447"></a>

## cv::cuda::GpuMat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 275 · function

```
GpuMat cv::cuda::GpuMat::colRange(Range r) const
```

AST · строки 275–278

```
277 Возвращает GpuMat(*this, Range::all(), r)
```

<a id="sym-703448"></a>

## cv::cuda::GpuMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 281 · function

```
GpuMat cv::cuda::GpuMat::operator ()(Range rowRange_,Range colRange_) const
```

Возвращает результат GpuMat с аргументами *this, rowRange_, colRange_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает GpuMat(*this, rowRange_, colRange_)
```

<a id="sym-703449"></a>

## cv::cuda::GpuMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 287 · function

```
GpuMat cv::cuda::GpuMat::operator ()(Rect roi) const
```

Возвращает результат GpuMat с аргументами *this, roi. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает GpuMat(*this, roi)
```

<a id="sym-703450"></a>

## cv::cuda::GpuMat::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 293 · function

```
bool cv::cuda::GpuMat::isContinuous() const
```

AST · строки 293–296

```
295 Возвращает (flags & Mat::CONTINUOUS_FLAG) != 0
```

<a id="sym-703451"></a>

## cv::cuda::GpuMat::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 299 · function

```
size_t cv::cuda::GpuMat::elemSize() const
```

Возвращает результат CV_ELEM_SIZE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает CV_ELEM_SIZE(flags)
```

<a id="sym-703452"></a>

## cv::cuda::GpuMat::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 305 · function

```
size_t cv::cuda::GpuMat::elemSize1() const
```

Возвращает результат CV_ELEM_SIZE1 с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает CV_ELEM_SIZE1(flags)
```

<a id="sym-703453"></a>

## cv::cuda::GpuMat::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 311 · function

```
int cv::cuda::GpuMat::type() const
```

Возвращает результат CV_MAT_TYPE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает CV_MAT_TYPE(flags)
```

<a id="sym-703454"></a>

## cv::cuda::GpuMat::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 317 · function

```
int cv::cuda::GpuMat::depth() const
```

Возвращает результат CV_MAT_DEPTH с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает CV_MAT_DEPTH(flags)
```

<a id="sym-703455"></a>

## cv::cuda::GpuMat::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 323 · function

```
int cv::cuda::GpuMat::channels() const
```

Возвращает результат CV_MAT_CN с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает CV_MAT_CN(flags)
```

<a id="sym-703456"></a>

## cv::cuda::GpuMat::step1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 329 · function

```
size_t cv::cuda::GpuMat::step1() const
```

AST · строки 329–332

```
331 Возвращает step / elemSize1()
```

<a id="sym-703457"></a>

## cv::cuda::GpuMat::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 335 · function

```
Size cv::cuda::GpuMat::size() const
```

Возвращает результат Size с аргументами cols, rows. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает Size(cols, rows)
```

<a id="sym-703458"></a>

## cv::cuda::GpuMat::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 341 · function

```
bool cv::cuda::GpuMat::empty() const
```

Результат определяет оператор == для левого операнда data и правого операнда 0.

AST · строки 341–344

```
343 Возвращает data == 0
```

<a id="sym-703459"></a>

## cv::cuda::GpuMat::cudaPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 347 · function

```
void * cv::cuda::GpuMat::cudaPtr() const
```

AST · строки 347–350

```
349 Возвращает data
```

<a id="sym-703460"></a>

## cv::cuda::createContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 353 · function

```
GpuMat cv::cuda::createContinuous(int rows,int cols,int type)
```

AST · строки 353–358

```
355 Объявляет — GpuMat m;
356 Вызывает createContinuous(rows, cols, type, m)
357 Возвращает m
```

<a id="sym-703461"></a>

## cv::cuda::createContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 361 · function

```
void cv::cuda::createContinuous(Size size,int type,OutputArray arr)
```

Передаёт управление createContinuous с аргументами size.height, size.width, type, arr. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает createContinuous(size.height, size.width, type, arr)
```

<a id="sym-703462"></a>

## cv::cuda::createContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 367 · function

```
GpuMat cv::cuda::createContinuous(Size size,int type)
```

AST · строки 367–372

```
369 Объявляет — GpuMat m;
370 Вызывает createContinuous(size, type, m)
371 Возвращает m
```

<a id="sym-703463"></a>

## cv::cuda::ensureSizeIsEnough

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 375 · function

```
void cv::cuda::ensureSizeIsEnough(Size size,int type,OutputArray arr)
```

Передаёт управление ensureSizeIsEnough с аргументами size.height, size.width, type, arr. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает ensureSizeIsEnough(size.height, size.width, type, arr)
```

<a id="sym-703464"></a>

## cv::cuda::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 381 · function

```
void cv::cuda::swap(GpuMat & a,GpuMat & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает a.swap(b)
```

<a id="sym-703465"></a>

## cv::cuda::GpuMatND::GpuMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 391 · function

```
cv::cuda::GpuMatND::GpuMatND()
```

AST · строки 391–394

```
391 Инициализирует — : flags(0), dims(0), data(nullptr), offset(0)
393 Пустое тело функции.
```

<a id="sym-703466"></a>

## cv::cuda::GpuMatND::GpuMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 397 · function

```
cv::cuda::GpuMatND::GpuMatND(SizeArray _size,int _type)
```

AST · строки 397–401

```
397 Инициализирует — : flags(0), dims(0), data(nullptr), offset(0)
400 Вызывает create(std::move(_size), _type)
```

<a id="sym-703467"></a>

## cv::cuda::GpuMatND::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 404 · function

```
void cv::cuda::GpuMatND::swap(GpuMatND & m)
```

Передаёт управление std::swap с аргументами *this, m. Сам вызов записан как отдельная инструкция.

AST · строки 404–407

```
406 Вызывает std::swap(*this, m)
```

<a id="sym-703468"></a>

## cv::cuda::GpuMatND::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 410 · function

```
bool cv::cuda::GpuMatND::isContinuous() const
```

AST · строки 410–413

```
412 Возвращает (flags & Mat::CONTINUOUS_FLAG) != 0
```

<a id="sym-703469"></a>

## cv::cuda::GpuMatND::isSubmatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 416 · function

```
bool cv::cuda::GpuMatND::isSubmatrix() const
```

AST · строки 416–419

```
418 Возвращает (flags & Mat::SUBMATRIX_FLAG) != 0
```

<a id="sym-703470"></a>

## cv::cuda::GpuMatND::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 422 · function

```
size_t cv::cuda::GpuMatND::elemSize() const
```

Возвращает результат CV_ELEM_SIZE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает CV_ELEM_SIZE(flags)
```

<a id="sym-703471"></a>

## cv::cuda::GpuMatND::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 428 · function

```
size_t cv::cuda::GpuMatND::elemSize1() const
```

Возвращает результат CV_ELEM_SIZE1 с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает CV_ELEM_SIZE1(flags)
```

<a id="sym-703472"></a>

## cv::cuda::GpuMatND::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 434 · function

```
bool cv::cuda::GpuMatND::empty() const
```

Результат определяет оператор == для левого операнда data и правого операнда nullptr.

AST · строки 434–437

```
436 Возвращает data == nullptr
```

<a id="sym-703473"></a>

## cv::cuda::GpuMatND::external

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 440 · function

```
bool cv::cuda::GpuMatND::external() const
```

AST · строки 440–443

```
442 Возвращает !empty() && data_.use_count() == 0
```

<a id="sym-703474"></a>

## cv::cuda::GpuMatND::getDevicePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 446 · function

```
uchar * cv::cuda::GpuMatND::getDevicePtr() const
```

AST · строки 446–449

```
448 Возвращает data + offset
```

<a id="sym-703475"></a>

## cv::cuda::GpuMatND::total

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 452 · function

```
size_t cv::cuda::GpuMatND::total() const
```

AST · строки 452–458

```
454 Объявляет — size_t p = 1;
455 Перебор — for(auto s : size)
456   Обновляет p операцией *= с s
457 Возвращает p
```

<a id="sym-703476"></a>

## cv::cuda::GpuMatND::totalMemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 461 · function

```
size_t cv::cuda::GpuMatND::totalMemSize() const
```

AST · строки 461–464

```
463 Возвращает size[0] * step[0]
```

<a id="sym-703477"></a>

## cv::cuda::GpuMatND::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 467 · function

```
int cv::cuda::GpuMatND::type() const
```

Возвращает результат CV_MAT_TYPE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает CV_MAT_TYPE(flags)
```

<a id="sym-703478"></a>

## cv::cuda::HostMem::HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 477 · function

```
cv::cuda::HostMem::HostMem(AllocType alloc_type_)
```

AST · строки 477–480

```
478 Инициализирует — : flags(0), rows(0), cols(0), step(0), data(0), refcount(0), datastart(0), dataend(0), alloc_type(alloc_type_)
479 Пустое тело функции.
```

<a id="sym-703479"></a>

## cv::cuda::HostMem::HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 483 · function

```
cv::cuda::HostMem::HostMem(const HostMem & m)
```

AST · строки 483–488

```
484 Инициализирует — : flags(m.flags), rows(m.rows), cols(m.cols), step(m.step), data(m.data), refcount(m.refcount), datastart(m.datastart), dataend(m.dataend), alloc_type(m.alloc_type)
486 Если ( refcount )
487   Вызывает CV_XADD(refcount, 1)
```

<a id="sym-703480"></a>

## cv::cuda::HostMem::HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 491 · function

```
cv::cuda::HostMem::HostMem(int rows_,int cols_,int type_,AllocType alloc_type_)
```

AST · строки 491–496

```
492 Инициализирует — : flags(0), rows(0), cols(0), step(0), data(0), refcount(0), datastart(0), dataend(0), alloc_type(alloc_type_)
494 Если (rows_ > 0 && cols_ > 0)
495   Вызывает create(rows_, cols_, type_)
```

<a id="sym-703481"></a>

## cv::cuda::HostMem::HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 499 · function

```
cv::cuda::HostMem::HostMem(Size size_,int type_,AllocType alloc_type_)
```

AST · строки 499–504

```
500 Инициализирует — : flags(0), rows(0), cols(0), step(0), data(0), refcount(0), datastart(0), dataend(0), alloc_type(alloc_type_)
502 Если (size_.height > 0 && size_.width > 0)
503   Вызывает create(size_.height, size_.width, type_)
```

<a id="sym-703482"></a>

## cv::cuda::HostMem::HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 507 · function

```
cv::cuda::HostMem::HostMem(InputArray arr,AllocType alloc_type_)
```

AST · строки 507–511

```
508 Инициализирует — : flags(0), rows(0), cols(0), step(0), data(0), refcount(0), datastart(0), dataend(0), alloc_type(alloc_type_)
510 Вызывает arr.getMat().copyTo(*this)
```

<a id="sym-703483"></a>

## cv::cuda::HostMem::~HostMem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 514 · function

```
cv::cuda::HostMem::~HostMem()
```

Передаёт управление release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает release()
```

<a id="sym-703484"></a>

## cv::cuda::HostMem::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 520 · function

```
HostMem & cv::cuda::HostMem::operator =(const HostMem & m)
```

Границы Ctags · строки 520–529

```
522 Если (this != &m)
524   Объявляет — HostMem temp(m);
525   Вызывает swap(temp)
528 Возвращает *this
```

<a id="sym-703485"></a>

## cv::cuda::HostMem::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 532 · function

```
void cv::cuda::HostMem::swap(HostMem & b)
```

AST · строки 532–543

```
534 Вызывает std::swap(flags, b.flags)
535 Вызывает std::swap(rows, b.rows)
536 Вызывает std::swap(cols, b.cols)
537 Вызывает std::swap(step, b.step)
538 Вызывает std::swap(data, b.data)
539 Вызывает std::swap(datastart, b.datastart)
540 Вызывает std::swap(dataend, b.dataend)
541 Вызывает std::swap(refcount, b.refcount)
542 Вызывает std::swap(alloc_type, b.alloc_type)
```

<a id="sym-703486"></a>

## cv::cuda::HostMem::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 546 · function

```
HostMem cv::cuda::HostMem::clone() const
```

AST · строки 546–551

```
548 Объявляет — HostMem m(size(), type(), alloc_type);
549 Вызывает createMatHeader().copyTo(m)
550 Возвращает m
```

<a id="sym-703487"></a>

## cv::cuda::HostMem::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 554 · function

```
void cv::cuda::HostMem::create(Size size_,int type_)
```

Передаёт управление create с аргументами size_.height, size_.width, type_. Сам вызов записан как отдельная инструкция.

AST · строки 554–557

```
556 Вызывает create(size_.height, size_.width, type_)
```

<a id="sym-703488"></a>

## cv::cuda::HostMem::createMatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 560 · function

```
Mat cv::cuda::HostMem::createMatHeader() const
```

AST · строки 560–563

```
562 Возвращает Mat(size(), type(), data, step)
```

<a id="sym-703489"></a>

## cv::cuda::HostMem::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 566 · function

```
bool cv::cuda::HostMem::isContinuous() const
```

AST · строки 566–569

```
568 Возвращает (flags & Mat::CONTINUOUS_FLAG) != 0
```

<a id="sym-703490"></a>

## cv::cuda::HostMem::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 572 · function

```
size_t cv::cuda::HostMem::elemSize() const
```

Возвращает результат CV_ELEM_SIZE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает CV_ELEM_SIZE(flags)
```

<a id="sym-703491"></a>

## cv::cuda::HostMem::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 578 · function

```
size_t cv::cuda::HostMem::elemSize1() const
```

Возвращает результат CV_ELEM_SIZE1 с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает CV_ELEM_SIZE1(flags)
```

<a id="sym-703492"></a>

## cv::cuda::HostMem::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 584 · function

```
int cv::cuda::HostMem::type() const
```

Возвращает результат CV_MAT_TYPE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–587

```
586 Возвращает CV_MAT_TYPE(flags)
```

<a id="sym-703493"></a>

## cv::cuda::HostMem::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 590 · function

```
int cv::cuda::HostMem::depth() const
```

Возвращает результат CV_MAT_DEPTH с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает CV_MAT_DEPTH(flags)
```

<a id="sym-703494"></a>

## cv::cuda::HostMem::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 596 · function

```
int cv::cuda::HostMem::channels() const
```

Возвращает результат CV_MAT_CN с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–599

```
598 Возвращает CV_MAT_CN(flags)
```

<a id="sym-703495"></a>

## cv::cuda::HostMem::step1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 602 · function

```
size_t cv::cuda::HostMem::step1() const
```

AST · строки 602–605

```
604 Возвращает step / elemSize1()
```

<a id="sym-703496"></a>

## cv::cuda::HostMem::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 608 · function

```
Size cv::cuda::HostMem::size() const
```

Возвращает результат Size с аргументами cols, rows. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–611

```
610 Возвращает Size(cols, rows)
```

<a id="sym-703497"></a>

## cv::cuda::HostMem::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 614 · function

```
bool cv::cuda::HostMem::empty() const
```

Результат определяет оператор == для левого операнда data и правого операнда 0.

AST · строки 614–617

```
616 Возвращает data == 0
```

<a id="sym-703498"></a>

## cv::cuda::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 620 · function

```
void cv::cuda::swap(HostMem & a,HostMem & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 620–623

```
622 Вызывает a.swap(b)
```

<a id="sym-703499"></a>

## cv::cuda::Stream::Stream

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 630 · function

```
cv::cuda::Stream::Stream(const Ptr<Impl> & impl)
```

AST · строки 630–633

```
631 Инициализирует — : impl_(impl)
632 Пустое тело функции.
```

<a id="sym-703500"></a>

## cv::cuda::Event::Event

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 640 · function

```
cv::cuda::Event::Event(const Ptr<Impl> & impl)
```

AST · строки 640–643

```
641 Инициализирует — : impl_(impl)
642 Пустое тело функции.
```

<a id="sym-703501"></a>

## cv::cuda::TargetArchs::has

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 650 · function

```
bool cv::cuda::TargetArchs::has(int major,int minor)
```

AST · строки 650–653

```
652 Возвращает hasPtx(major, minor) || hasBin(major, minor)
```

<a id="sym-703502"></a>

## cv::cuda::TargetArchs::hasEqualOrGreater

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 656 · function

```
bool cv::cuda::TargetArchs::hasEqualOrGreater(int major,int minor)
```

AST · строки 656–659

```
658 Возвращает hasEqualOrGreaterPtx(major, minor) || hasEqualOrGreaterBin(major, minor)
```

<a id="sym-703503"></a>

## cv::cuda::DeviceInfo::DeviceInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 662 · function

```
cv::cuda::DeviceInfo::DeviceInfo()
```

AST · строки 662–665

```
664 Записывает в device_id_ значение getDevice()
```

<a id="sym-703504"></a>

## cv::cuda::DeviceInfo::DeviceInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 668 · function

```
cv::cuda::DeviceInfo::DeviceInfo(int device_id)
```

AST · строки 668–672

```
670 Вызывает CV_Assert( device_id >= 0 && device_id < getCudaEnabledDeviceCount() )
671 Записывает в device_id_ значение device_id
```

<a id="sym-703505"></a>

## cv::cuda::DeviceInfo::deviceID

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 675 · function

```
int cv::cuda::DeviceInfo::deviceID() const
```

AST · строки 675–678

```
677 Возвращает device_id_
```

<a id="sym-703506"></a>

## cv::cuda::DeviceInfo::freeMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 681 · function

```
size_t cv::cuda::DeviceInfo::freeMemory() const
```

AST · строки 681–686

```
683 Объявляет — size_t _totalMemory = 0, _freeMemory = 0;
684 Вызывает queryMemory(_totalMemory, _freeMemory)
685 Возвращает _freeMemory
```

<a id="sym-703507"></a>

## cv::cuda::DeviceInfo::totalMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 689 · function

```
size_t cv::cuda::DeviceInfo::totalMemory() const
```

AST · строки 689–694

```
691 Объявляет — size_t _totalMemory = 0, _freeMemory = 0;
692 Вызывает queryMemory(_totalMemory, _freeMemory)
693 Возвращает _totalMemory
```

<a id="sym-703508"></a>

## cv::cuda::DeviceInfo::supports

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 697 · function

```
bool cv::cuda::DeviceInfo::supports(FeatureSet feature_set) const
```

AST · строки 697–701

```
699 Объявляет — int version = majorVersion() * 10 + minorVersion();
700 Возвращает version >= feature_set
```

<a id="sym-703509"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda.inl.hpp, строка 713 · function

```
cv::Mat::Mat(const cuda::GpuMat & m)
```

AST · строки 713–717

```
714 Инициализирует — : flags(0), dims(0), rows(0), cols(0), data(0), datastart(0), dataend(0), datalimit(0), allocator(0), u(0), size(&rows)
716 Вызывает m.download(*this)
```

<a id="sym-703510"></a>

## cv::cuda::device::Block::id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 56 · function

```
__device__ __forceinline__ unsigned int cv::cuda::device::Block::id()
```

AST · строки 56–59

```
58 Возвращает blockIdx.x
```

<a id="sym-703511"></a>

## cv::cuda::device::Block::stride

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 61 · function

```
__device__ __forceinline__ unsigned int cv::cuda::device::Block::stride()
```

AST · строки 61–64

```
63 Возвращает blockDim.x * blockDim.y * blockDim.z
```

<a id="sym-703512"></a>

## cv::cuda::device::Block::sync

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 66 · function

```
__device__ __forceinline__ void cv::cuda::device::Block::sync()
```

Передаёт управление __syncthreads без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает __syncthreads()
```

<a id="sym-703513"></a>

## cv::cuda::device::Block::flattenedThreadId

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 71 · function

```
__device__ __forceinline__ int cv::cuda::device::Block::flattenedThreadId()
```

AST · строки 71–74

```
73 Возвращает threadIdx.z * blockDim.x * blockDim.y + threadIdx.y * blockDim.x + threadIdx.x
```

<a id="sym-703514"></a>

## cv::cuda::device::Block::fill

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 77 · function

```
__device__ __forceinline__ void cv::cuda::device::Block::fill(It beg,It end,const T & value)
```

AST · строки 77–84

```
79 Объявляет — int STRIDE = stride();
80 Объявляет — It t = beg + flattenedThreadId();
82 Цикл — for(; t < end; t += STRIDE)
83   Записывает в *t значение value
```

<a id="sym-703515"></a>

## cv::cuda::device::Block::yota

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 87 · function

```
__device__ __forceinline__ void cv::cuda::device::Block::yota(OutIt beg,OutIt end,T value)
```

AST · строки 87–95

```
89 Объявляет — int STRIDE = stride();
90 Объявляет — int tid = flattenedThreadId();
91 Обновляет value операцией += с tid
93 Цикл — for(OutIt t = beg + tid; t < end; t += STRIDE, value += STRIDE)
94   Записывает в *t значение value
```

<a id="sym-703516"></a>

## cv::cuda::device::Block::copy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 98 · function

```
__device__ __forceinline__ void cv::cuda::device::Block::copy(InIt beg,InIt end,OutIt out)
```

AST · строки 98–106

```
100 Объявляет — int STRIDE = stride();
101 Объявляет — InIt t = beg + flattenedThreadId();
102 Объявляет — OutIt o = out + (t - beg);
104 Цикл — for(; t < end; t += STRIDE, o += STRIDE)
105   Записывает в *o значение *t
```

<a id="sym-703517"></a>

## cv::cuda::device::Block::transform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 109 · function

```
__device__ __forceinline__ void cv::cuda::device::Block::transform(InIt beg,InIt end,OutIt out,UnOp op)
```

AST · строки 109–117

```
111 Объявляет — int STRIDE = stride();
112 Объявляет — InIt t = beg + flattenedThreadId();
113 Объявляет — OutIt o = out + (t - beg);
115 Цикл — for(; t < end; t += STRIDE, o += STRIDE)
116   Записывает в *o значение op(*t)
```

<a id="sym-703518"></a>

## cv::cuda::device::Block::transform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 120 · function

```
__device__ __forceinline__ void cv::cuda::device::Block::transform(InIt1 beg1,InIt1 end1,InIt2 beg2,OutIt out,BinOp op)
```

AST · строки 120–129

```
122 Объявляет — int STRIDE = stride();
123 Объявляет — InIt1 t1 = beg1 + flattenedThreadId();
124 Объявляет — InIt2 t2 = beg2 + flattenedThreadId();
125 Объявляет — OutIt o = out + (t1 - beg1);
127 Цикл — for(; t1 < end1; t1 += STRIDE, t2 += STRIDE, o += STRIDE)
128   Записывает в *o значение op(*t1, *t2)
```

<a id="sym-703519"></a>

## cv::cuda::device::Block::reduce

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 132 · function

```
__device__ __forceinline__ void cv::cuda::device::Block::reduce(volatile T * buffer,BinOp op)
```

AST · строки 132–151

```
134 Объявляет — int tid = flattenedThreadId();
135 Объявляет — T val = buffer[tid];
137 Если (CTA_SIZE >= 1024)
137   Если (tid < 512)
137     Записывает в buffer[tid] значение val = op(val, buffer[tid + 512])
137   Вызывает __syncthreads()
138 Если (CTA_SIZE >= 512)
138   Если (tid < 256)
138     Записывает в buffer[tid] значение val = op(val, buffer[tid + 256])
138   Вызывает __syncthreads()
139 Если (CTA_SIZE >= 256)
139   Если (tid < 128)
139     Записывает в buffer[tid] значение val = op(val, buffer[tid + 128])
139   Вызывает __syncthreads()
140 Если (CTA_SIZE >= 128)
140   Если (tid < 64)
140     Записывает в buffer[tid] значение val = op(val, buffer[tid + 64])
140   Вызывает __syncthreads()
142 Если (tid < 32)
144   Если (CTA_SIZE >= 64)
144     Записывает в buffer[tid] значение val = op(val, buffer[tid + 32])
145   Если (CTA_SIZE >= 32)
145     Записывает в buffer[tid] значение val = op(val, buffer[tid + 16])
146   Если (CTA_SIZE >= 16)
146     Записывает в buffer[tid] значение val = op(val, buffer[tid + 8])
147   Если (CTA_SIZE >= 8)
147     Записывает в buffer[tid] значение val = op(val, buffer[tid + 4])
148   Если (CTA_SIZE >= 4)
148     Записывает в buffer[tid] значение val = op(val, buffer[tid + 2])
149   Если (CTA_SIZE >= 2)
149     Записывает в buffer[tid] значение val = op(val, buffer[tid + 1])
```

<a id="sym-703520"></a>

## cv::cuda::device::Block::reduce

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 154 · function

```
__device__ __forceinline__ T cv::cuda::device::Block::reduce(volatile T * buffer,T init,BinOp op)
```

AST · строки 154–176

```
156 Объявляет — int tid = flattenedThreadId();
157 Объявляет — T val = buffer[tid] = init;
158 Вызывает __syncthreads()
160 Если (CTA_SIZE >= 1024)
160   Если (tid < 512)
160     Записывает в buffer[tid] значение val = op(val, buffer[tid + 512])
160   Вызывает __syncthreads()
161 Если (CTA_SIZE >= 512)
161   Если (tid < 256)
161     Записывает в buffer[tid] значение val = op(val, buffer[tid + 256])
161   Вызывает __syncthreads()
162 Если (CTA_SIZE >= 256)
162   Если (tid < 128)
162     Записывает в buffer[tid] значение val = op(val, buffer[tid + 128])
162   Вызывает __syncthreads()
163 Если (CTA_SIZE >= 128)
163   Если (tid < 64)
163     Записывает в buffer[tid] значение val = op(val, buffer[tid + 64])
163   Вызывает __syncthreads()
165 Если (tid < 32)
167   Если (CTA_SIZE >= 64)
167     Записывает в buffer[tid] значение val = op(val, buffer[tid + 32])
168   Если (CTA_SIZE >= 32)
168     Записывает в buffer[tid] значение val = op(val, buffer[tid + 16])
169   Если (CTA_SIZE >= 16)
169     Записывает в buffer[tid] значение val = op(val, buffer[tid + 8])
170   Если (CTA_SIZE >= 8)
170     Записывает в buffer[tid] значение val = op(val, buffer[tid + 4])
171   Если (CTA_SIZE >= 4)
171     Записывает в buffer[tid] значение val = op(val, buffer[tid + 2])
172   Если (CTA_SIZE >= 2)
172     Записывает в buffer[tid] значение val = op(val, buffer[tid + 1])
174 Вызывает __syncthreads()
175 Возвращает buffer[0]
```

<a id="sym-703521"></a>

## cv::cuda::device::Block::reduce_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/block.hpp, строка 179 · function

```
__device__ __forceinline__ void cv::cuda::device::Block::reduce_n(T * data,unsigned int n,BinOp op)
```

AST · строки 179–205

```
181 Объявляет — int ftid = flattenedThreadId();
182 Объявляет — int sft = stride();
184 Если (sft < n)
186   Цикл — for (unsigned int i = sft + ftid; i < n; i += sft)
187     Записывает в data[ftid] значение op(data[ftid], data[i])
189   Вызывает __syncthreads()
191   Записывает в n значение sft
194 Цикл с условием — while (n > 1)
196   Объявляет — unsigned int half = n/2;
198   Если (ftid < half)
199     Записывает в data[ftid] значение op(data[ftid], data[n - ftid - 1])
201   Вызывает __syncthreads()
203   Записывает в n значение n - half
```

<a id="sym-703522"></a>

## cv::cuda::device::BrdRowConstant::BrdRowConstant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 65 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdRowConstant::BrdRowConstant(int width_,const D & val_=VecTraits<D>::all (0))
```

AST · строки 65–65

```
65 Инициализирует — : width(width_), val(val_)
65 Пустое тело функции.
```

<a id="sym-703523"></a>

## cv::cuda::device::BrdRowConstant::at_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 67 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowConstant::at_low(int x,const T * data) const
```

AST · строки 67–70

```
69 Возвращает x >= 0 ? saturate_cast<D>(data[x]) : val
```

<a id="sym-703524"></a>

## cv::cuda::device::BrdRowConstant::at_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 72 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowConstant::at_high(int x,const T * data) const
```

AST · строки 72–75

```
74 Возвращает x < width ? saturate_cast<D>(data[x]) : val
```

<a id="sym-703525"></a>

## cv::cuda::device::BrdRowConstant::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 77 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowConstant::at(int x,const T * data) const
```

AST · строки 77–80

```
79 Возвращает (x >= 0 && x < width) ? saturate_cast<D>(data[x]) : val
```

<a id="sym-703526"></a>

## cv::cuda::device::BrdColConstant::BrdColConstant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 90 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdColConstant::BrdColConstant(int height_,const D & val_=VecTraits<D>::all (0))
```

AST · строки 90–90

```
90 Инициализирует — : height(height_), val(val_)
90 Пустое тело функции.
```

<a id="sym-703527"></a>

## cv::cuda::device::BrdColConstant::at_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 92 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColConstant::at_low(int y,const T * data,size_t step) const
```

AST · строки 92–95

```
94 Возвращает y >= 0 ? saturate_cast<D>(*(const T*)((const char*)data + y * step)) : val
```

<a id="sym-703528"></a>

## cv::cuda::device::BrdColConstant::at_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 97 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColConstant::at_high(int y,const T * data,size_t step) const
```

AST · строки 97–100

```
99 Возвращает y < height ? saturate_cast<D>(*(const T*)((const char*)data + y * step)) : val
```

<a id="sym-703529"></a>

## cv::cuda::device::BrdColConstant::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 102 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColConstant::at(int y,const T * data,size_t step) const
```

AST · строки 102–105

```
104 Возвращает (y >= 0 && y < height) ? saturate_cast<D>(*(const T*)((const char*)data + y * step)) : val
```

<a id="sym-703530"></a>

## cv::cuda::device::BrdConstant::BrdConstant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 115 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdConstant::BrdConstant(int height_,int width_,const D & val_=VecTraits<D>::all (0))
```

Границы Ctags · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-703531"></a>

## cv::cuda::device::BrdConstant::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 119 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdConstant::at(int y,int x,const T * data,size_t step) const
```

AST · строки 119–122

```
121 Возвращает (x >= 0 && x < width && y >= 0 && y < height) ? saturate_cast<D>(((const T*)((const uchar*)data + y * step))[x]) : val
```

<a id="sym-703532"></a>

## cv::cuda::device::BrdConstant::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 124 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdConstant::at(typename Ptr2D::index_type y,typename Ptr2D::index_type x,const Ptr2D & src) const
```

AST · строки 124–127

```
126 Возвращает (x >= 0 && x < width && y >= 0 && y < height) ? saturate_cast<D>(src(y, x)) : val
```

<a id="sym-703533"></a>

## cv::cuda::device::BrdRowReplicate::BrdRowReplicate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 141 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdRowReplicate::BrdRowReplicate(int width)
```

AST · строки 141–141

```
141 Инициализирует — : last_col(width - 1)
141 Пустое тело функции.
```

<a id="sym-703534"></a>

## cv::cuda::device::BrdRowReplicate::BrdRowReplicate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 142 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdRowReplicate::BrdRowReplicate(int width,U)
```

Границы Ctags · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-703535"></a>

## cv::cuda::device::BrdRowReplicate::idx_col_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 144 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowReplicate::idx_col_low(int x) const
```

AST · строки 144–147

```
146 Возвращает ::max(x, 0)
```

<a id="sym-703536"></a>

## cv::cuda::device::BrdRowReplicate::idx_col_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 149 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowReplicate::idx_col_high(int x) const
```

AST · строки 149–152

```
151 Возвращает ::min(x, last_col)
```

<a id="sym-703537"></a>

## cv::cuda::device::BrdRowReplicate::idx_col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 154 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowReplicate::idx_col(int x) const
```

AST · строки 154–157

```
156 Возвращает idx_col_low(idx_col_high(x))
```

<a id="sym-703538"></a>

## cv::cuda::device::BrdRowReplicate::at_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 159 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowReplicate::at_low(int x,const T * data) const
```

AST · строки 159–162

```
161 Возвращает saturate_cast<D>(data[idx_col_low(x)])
```

<a id="sym-703539"></a>

## cv::cuda::device::BrdRowReplicate::at_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 164 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowReplicate::at_high(int x,const T * data) const
```

AST · строки 164–167

```
166 Возвращает saturate_cast<D>(data[idx_col_high(x)])
```

<a id="sym-703540"></a>

## cv::cuda::device::BrdRowReplicate::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 169 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowReplicate::at(int x,const T * data) const
```

AST · строки 169–172

```
171 Возвращает saturate_cast<D>(data[idx_col(x)])
```

<a id="sym-703541"></a>

## cv::cuda::device::BrdColReplicate::BrdColReplicate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 181 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdColReplicate::BrdColReplicate(int height)
```

AST · строки 181–181

```
181 Инициализирует — : last_row(height - 1)
181 Пустое тело функции.
```

<a id="sym-703542"></a>

## cv::cuda::device::BrdColReplicate::BrdColReplicate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 182 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdColReplicate::BrdColReplicate(int height,U)
```

Границы Ctags · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-703543"></a>

## cv::cuda::device::BrdColReplicate::idx_row_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 184 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColReplicate::idx_row_low(int y) const
```

AST · строки 184–187

```
186 Возвращает ::max(y, 0)
```

<a id="sym-703544"></a>

## cv::cuda::device::BrdColReplicate::idx_row_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 189 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColReplicate::idx_row_high(int y) const
```

AST · строки 189–192

```
191 Возвращает ::min(y, last_row)
```

<a id="sym-703545"></a>

## cv::cuda::device::BrdColReplicate::idx_row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 194 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColReplicate::idx_row(int y) const
```

AST · строки 194–197

```
196 Возвращает idx_row_low(idx_row_high(y))
```

<a id="sym-703546"></a>

## cv::cuda::device::BrdColReplicate::at_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 199 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColReplicate::at_low(int y,const T * data,size_t step) const
```

AST · строки 199–202

```
201 Возвращает saturate_cast<D>(*(const T*)((const char*)data + idx_row_low(y) * step))
```

<a id="sym-703547"></a>

## cv::cuda::device::BrdColReplicate::at_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 204 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColReplicate::at_high(int y,const T * data,size_t step) const
```

AST · строки 204–207

```
206 Возвращает saturate_cast<D>(*(const T*)((const char*)data + idx_row_high(y) * step))
```

<a id="sym-703548"></a>

## cv::cuda::device::BrdColReplicate::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 209 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColReplicate::at(int y,const T * data,size_t step) const
```

AST · строки 209–212

```
211 Возвращает saturate_cast<D>(*(const T*)((const char*)data + idx_row(y) * step))
```

<a id="sym-703549"></a>

## cv::cuda::device::BrdReplicate::BrdReplicate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 221 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdReplicate::BrdReplicate(int height,int width)
```

Границы Ctags · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-703550"></a>

## cv::cuda::device::BrdReplicate::BrdReplicate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 222 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdReplicate::BrdReplicate(int height,int width,U)
```

Границы Ctags · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-703551"></a>

## cv::cuda::device::BrdReplicate::idx_row_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 224 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReplicate::idx_row_low(int y) const
```

AST · строки 224–227

```
226 Возвращает ::max(y, 0)
```

<a id="sym-703552"></a>

## cv::cuda::device::BrdReplicate::idx_row_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 229 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReplicate::idx_row_high(int y) const
```

AST · строки 229–232

```
231 Возвращает ::min(y, last_row)
```

<a id="sym-703553"></a>

## cv::cuda::device::BrdReplicate::idx_row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 234 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReplicate::idx_row(int y) const
```

AST · строки 234–237

```
236 Возвращает idx_row_low(idx_row_high(y))
```

<a id="sym-703554"></a>

## cv::cuda::device::BrdReplicate::idx_col_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 239 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReplicate::idx_col_low(int x) const
```

AST · строки 239–242

```
241 Возвращает ::max(x, 0)
```

<a id="sym-703555"></a>

## cv::cuda::device::BrdReplicate::idx_col_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 244 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReplicate::idx_col_high(int x) const
```

AST · строки 244–247

```
246 Возвращает ::min(x, last_col)
```

<a id="sym-703556"></a>

## cv::cuda::device::BrdReplicate::idx_col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 249 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReplicate::idx_col(int x) const
```

AST · строки 249–252

```
251 Возвращает idx_col_low(idx_col_high(x))
```

<a id="sym-703557"></a>

## cv::cuda::device::BrdReplicate::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 254 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdReplicate::at(int y,int x,const T * data,size_t step) const
```

AST · строки 254–257

```
256 Возвращает saturate_cast<D>(((const T*)((const char*)data + idx_row(y) * step))[idx_col(x)])
```

<a id="sym-703558"></a>

## cv::cuda::device::BrdReplicate::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 259 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdReplicate::at(typename Ptr2D::index_type y,typename Ptr2D::index_type x,const Ptr2D & src) const
```

AST · строки 259–262

```
261 Возвращает saturate_cast<D>(src(idx_row(y), idx_col(x)))
```

<a id="sym-703559"></a>

## cv::cuda::device::BrdRowReflect101::BrdRowReflect101

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 275 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdRowReflect101::BrdRowReflect101(int width)
```

AST · строки 275–275

```
275 Инициализирует — : last_col(width - 1)
275 Пустое тело функции.
```

<a id="sym-703560"></a>

## cv::cuda::device::BrdRowReflect101::BrdRowReflect101

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 276 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdRowReflect101::BrdRowReflect101(int width,U)
```

Границы Ctags · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-703561"></a>

## cv::cuda::device::BrdRowReflect101::idx_col_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 278 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowReflect101::idx_col_low(int x) const
```

AST · строки 278–281

```
280 Возвращает ::abs(x) % (last_col + 1)
```

<a id="sym-703562"></a>

## cv::cuda::device::BrdRowReflect101::idx_col_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 283 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowReflect101::idx_col_high(int x) const
```

AST · строки 283–286

```
285 Возвращает ::abs(last_col - ::abs(last_col - x)) % (last_col + 1)
```

<a id="sym-703563"></a>

## cv::cuda::device::BrdRowReflect101::idx_col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 288 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowReflect101::idx_col(int x) const
```

AST · строки 288–291

```
290 Возвращает idx_col_low(idx_col_high(x))
```

<a id="sym-703564"></a>

## cv::cuda::device::BrdRowReflect101::at_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 293 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowReflect101::at_low(int x,const T * data) const
```

AST · строки 293–296

```
295 Возвращает saturate_cast<D>(data[idx_col_low(x)])
```

<a id="sym-703565"></a>

## cv::cuda::device::BrdRowReflect101::at_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 298 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowReflect101::at_high(int x,const T * data) const
```

AST · строки 298–301

```
300 Возвращает saturate_cast<D>(data[idx_col_high(x)])
```

<a id="sym-703566"></a>

## cv::cuda::device::BrdRowReflect101::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 303 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowReflect101::at(int x,const T * data) const
```

AST · строки 303–306

```
305 Возвращает saturate_cast<D>(data[idx_col(x)])
```

<a id="sym-703567"></a>

## cv::cuda::device::BrdColReflect101::BrdColReflect101

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 315 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdColReflect101::BrdColReflect101(int height)
```

AST · строки 315–315

```
315 Инициализирует — : last_row(height - 1)
315 Пустое тело функции.
```

<a id="sym-703568"></a>

## cv::cuda::device::BrdColReflect101::BrdColReflect101

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 316 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdColReflect101::BrdColReflect101(int height,U)
```

Границы Ctags · строки 316–316

```
316 Пустое тело функции.
```

<a id="sym-703569"></a>

## cv::cuda::device::BrdColReflect101::idx_row_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 318 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColReflect101::idx_row_low(int y) const
```

AST · строки 318–321

```
320 Возвращает ::abs(y) % (last_row + 1)
```

<a id="sym-703570"></a>

## cv::cuda::device::BrdColReflect101::idx_row_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 323 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColReflect101::idx_row_high(int y) const
```

AST · строки 323–326

```
325 Возвращает ::abs(last_row - ::abs(last_row - y)) % (last_row + 1)
```

<a id="sym-703571"></a>

## cv::cuda::device::BrdColReflect101::idx_row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 328 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColReflect101::idx_row(int y) const
```

AST · строки 328–331

```
330 Возвращает idx_row_low(idx_row_high(y))
```

<a id="sym-703572"></a>

## cv::cuda::device::BrdColReflect101::at_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 333 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColReflect101::at_low(int y,const T * data,size_t step) const
```

AST · строки 333–336

```
335 Возвращает saturate_cast<D>(*(const D*)((const char*)data + idx_row_low(y) * step))
```

<a id="sym-703573"></a>

## cv::cuda::device::BrdColReflect101::at_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 338 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColReflect101::at_high(int y,const T * data,size_t step) const
```

AST · строки 338–341

```
340 Возвращает saturate_cast<D>(*(const D*)((const char*)data + idx_row_high(y) * step))
```

<a id="sym-703574"></a>

## cv::cuda::device::BrdColReflect101::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 343 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColReflect101::at(int y,const T * data,size_t step) const
```

AST · строки 343–346

```
345 Возвращает saturate_cast<D>(*(const D*)((const char*)data + idx_row(y) * step))
```

<a id="sym-703575"></a>

## cv::cuda::device::BrdReflect101::BrdReflect101

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 355 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdReflect101::BrdReflect101(int height,int width)
```

Границы Ctags · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-703576"></a>

## cv::cuda::device::BrdReflect101::BrdReflect101

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 356 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdReflect101::BrdReflect101(int height,int width,U)
```

Границы Ctags · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-703577"></a>

## cv::cuda::device::BrdReflect101::idx_row_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 358 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect101::idx_row_low(int y) const
```

AST · строки 358–361

```
360 Возвращает ::abs(y) % (last_row + 1)
```

<a id="sym-703578"></a>

## cv::cuda::device::BrdReflect101::idx_row_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 363 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect101::idx_row_high(int y) const
```

AST · строки 363–366

```
365 Возвращает ::abs(last_row - ::abs(last_row - y)) % (last_row + 1)
```

<a id="sym-703579"></a>

## cv::cuda::device::BrdReflect101::idx_row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 368 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect101::idx_row(int y) const
```

AST · строки 368–371

```
370 Возвращает idx_row_low(idx_row_high(y))
```

<a id="sym-703580"></a>

## cv::cuda::device::BrdReflect101::idx_col_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 373 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect101::idx_col_low(int x) const
```

AST · строки 373–376

```
375 Возвращает ::abs(x) % (last_col + 1)
```

<a id="sym-703581"></a>

## cv::cuda::device::BrdReflect101::idx_col_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 378 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect101::idx_col_high(int x) const
```

AST · строки 378–381

```
380 Возвращает ::abs(last_col - ::abs(last_col - x)) % (last_col + 1)
```

<a id="sym-703582"></a>

## cv::cuda::device::BrdReflect101::idx_col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 383 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect101::idx_col(int x) const
```

AST · строки 383–386

```
385 Возвращает idx_col_low(idx_col_high(x))
```

<a id="sym-703583"></a>

## cv::cuda::device::BrdReflect101::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 388 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdReflect101::at(int y,int x,const T * data,size_t step) const
```

AST · строки 388–391

```
390 Возвращает saturate_cast<D>(((const T*)((const char*)data + idx_row(y) * step))[idx_col(x)])
```

<a id="sym-703584"></a>

## cv::cuda::device::BrdReflect101::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 393 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdReflect101::at(typename Ptr2D::index_type y,typename Ptr2D::index_type x,const Ptr2D & src) const
```

AST · строки 393–396

```
395 Возвращает saturate_cast<D>(src(idx_row(y), idx_col(x)))
```

<a id="sym-703585"></a>

## cv::cuda::device::BrdRowReflect::BrdRowReflect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 409 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdRowReflect::BrdRowReflect(int width)
```

AST · строки 409–409

```
409 Инициализирует — : last_col(width - 1)
409 Пустое тело функции.
```

<a id="sym-703586"></a>

## cv::cuda::device::BrdRowReflect::BrdRowReflect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 410 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdRowReflect::BrdRowReflect(int width,U)
```

Границы Ctags · строки 410–410

```
410 Пустое тело функции.
```

<a id="sym-703587"></a>

## cv::cuda::device::BrdRowReflect::idx_col_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 412 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowReflect::idx_col_low(int x) const
```

AST · строки 412–415

```
414 Возвращает (::abs(x) - (x < 0)) % (last_col + 1)
```

<a id="sym-703588"></a>

## cv::cuda::device::BrdRowReflect::idx_col_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 417 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowReflect::idx_col_high(int x) const
```

AST · строки 417–420

```
419 Возвращает ::abs(last_col - ::abs(last_col - x) + (x > last_col)) % (last_col + 1)
```

<a id="sym-703589"></a>

## cv::cuda::device::BrdRowReflect::idx_col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 422 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowReflect::idx_col(int x) const
```

AST · строки 422–425

```
424 Возвращает idx_col_high(::abs(x) - (x < 0))
```

<a id="sym-703590"></a>

## cv::cuda::device::BrdRowReflect::at_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 427 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowReflect::at_low(int x,const T * data) const
```

AST · строки 427–430

```
429 Возвращает saturate_cast<D>(data[idx_col_low(x)])
```

<a id="sym-703591"></a>

## cv::cuda::device::BrdRowReflect::at_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 432 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowReflect::at_high(int x,const T * data) const
```

AST · строки 432–435

```
434 Возвращает saturate_cast<D>(data[idx_col_high(x)])
```

<a id="sym-703592"></a>

## cv::cuda::device::BrdRowReflect::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 437 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowReflect::at(int x,const T * data) const
```

AST · строки 437–440

```
439 Возвращает saturate_cast<D>(data[idx_col(x)])
```

<a id="sym-703593"></a>

## cv::cuda::device::BrdColReflect::BrdColReflect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 449 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdColReflect::BrdColReflect(int height)
```

AST · строки 449–449

```
449 Инициализирует — : last_row(height - 1)
449 Пустое тело функции.
```

<a id="sym-703594"></a>

## cv::cuda::device::BrdColReflect::BrdColReflect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 450 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdColReflect::BrdColReflect(int height,U)
```

Границы Ctags · строки 450–450

```
450 Пустое тело функции.
```

<a id="sym-703595"></a>

## cv::cuda::device::BrdColReflect::idx_row_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 452 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColReflect::idx_row_low(int y) const
```

AST · строки 452–455

```
454 Возвращает (::abs(y) - (y < 0)) % (last_row + 1)
```

<a id="sym-703596"></a>

## cv::cuda::device::BrdColReflect::idx_row_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 457 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColReflect::idx_row_high(int y) const
```

AST · строки 457–460

```
459 Возвращает ::abs(last_row - ::abs(last_row - y) + (y > last_row)) % (last_row + 1)
```

<a id="sym-703597"></a>

## cv::cuda::device::BrdColReflect::idx_row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 462 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColReflect::idx_row(int y) const
```

AST · строки 462–465

```
464 Возвращает idx_row_high(::abs(y) - (y < 0))
```

<a id="sym-703598"></a>

## cv::cuda::device::BrdColReflect::at_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 467 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColReflect::at_low(int y,const T * data,size_t step) const
```

AST · строки 467–470

```
469 Возвращает saturate_cast<D>(*(const D*)((const char*)data + idx_row_low(y) * step))
```

<a id="sym-703599"></a>

## cv::cuda::device::BrdColReflect::at_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 472 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColReflect::at_high(int y,const T * data,size_t step) const
```

AST · строки 472–475

```
474 Возвращает saturate_cast<D>(*(const D*)((const char*)data + idx_row_high(y) * step))
```

<a id="sym-703600"></a>

## cv::cuda::device::BrdColReflect::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 477 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColReflect::at(int y,const T * data,size_t step) const
```

AST · строки 477–480

```
479 Возвращает saturate_cast<D>(*(const D*)((const char*)data + idx_row(y) * step))
```

<a id="sym-703601"></a>

## cv::cuda::device::BrdReflect::BrdReflect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 489 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdReflect::BrdReflect(int height,int width)
```

Границы Ctags · строки 489–489

```
489 Пустое тело функции.
```

<a id="sym-703602"></a>

## cv::cuda::device::BrdReflect::BrdReflect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 490 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdReflect::BrdReflect(int height,int width,U)
```

Границы Ctags · строки 490–490

```
490 Пустое тело функции.
```

<a id="sym-703603"></a>

## cv::cuda::device::BrdReflect::idx_row_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 492 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect::idx_row_low(int y) const
```

AST · строки 492–495

```
494 Возвращает (::abs(y) - (y < 0)) % (last_row + 1)
```

<a id="sym-703604"></a>

## cv::cuda::device::BrdReflect::idx_row_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 497 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect::idx_row_high(int y) const
```

AST · строки 497–500

```
499 Возвращает /*::abs*/(last_row - ::abs(last_row - y) + (y > last_row)) /*% (last_row + 1)*/
```

<a id="sym-703605"></a>

## cv::cuda::device::BrdReflect::idx_row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 502 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect::idx_row(int y) const
```

AST · строки 502–505

```
504 Возвращает idx_row_low(idx_row_high(y))
```

<a id="sym-703606"></a>

## cv::cuda::device::BrdReflect::idx_col_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 507 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect::idx_col_low(int x) const
```

AST · строки 507–510

```
509 Возвращает (::abs(x) - (x < 0)) % (last_col + 1)
```

<a id="sym-703607"></a>

## cv::cuda::device::BrdReflect::idx_col_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 512 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect::idx_col_high(int x) const
```

AST · строки 512–515

```
514 Возвращает (last_col - ::abs(last_col - x) + (x > last_col))
```

<a id="sym-703608"></a>

## cv::cuda::device::BrdReflect::idx_col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 517 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdReflect::idx_col(int x) const
```

AST · строки 517–520

```
519 Возвращает idx_col_low(idx_col_high(x))
```

<a id="sym-703609"></a>

## cv::cuda::device::BrdReflect::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 522 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdReflect::at(int y,int x,const T * data,size_t step) const
```

AST · строки 522–525

```
524 Возвращает saturate_cast<D>(((const T*)((const char*)data + idx_row(y) * step))[idx_col(x)])
```

<a id="sym-703610"></a>

## cv::cuda::device::BrdReflect::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 527 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdReflect::at(typename Ptr2D::index_type y,typename Ptr2D::index_type x,const Ptr2D & src) const
```

AST · строки 527–530

```
529 Возвращает saturate_cast<D>(src(idx_row(y), idx_col(x)))
```

<a id="sym-703611"></a>

## cv::cuda::device::BrdRowWrap::BrdRowWrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 543 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdRowWrap::BrdRowWrap(int width_)
```

AST · строки 543–543

```
543 Инициализирует — : width(width_)
543 Пустое тело функции.
```

<a id="sym-703612"></a>

## cv::cuda::device::BrdRowWrap::BrdRowWrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 544 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdRowWrap::BrdRowWrap(int width_,U)
```

Границы Ctags · строки 544–544

```
544 Пустое тело функции.
```

<a id="sym-703613"></a>

## cv::cuda::device::BrdRowWrap::idx_col_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 546 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowWrap::idx_col_low(int x) const
```

AST · строки 546–549

```
548 Возвращает (x >= 0) * x + (x < 0) * (x - ((x - width + 1) / width) * width)
```

<a id="sym-703614"></a>

## cv::cuda::device::BrdRowWrap::idx_col_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 551 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowWrap::idx_col_high(int x) const
```

AST · строки 551–554

```
553 Возвращает (x < width) * x + (x >= width) * (x % width)
```

<a id="sym-703615"></a>

## cv::cuda::device::BrdRowWrap::idx_col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 556 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdRowWrap::idx_col(int x) const
```

AST · строки 556–559

```
558 Возвращает idx_col_high(idx_col_low(x))
```

<a id="sym-703616"></a>

## cv::cuda::device::BrdRowWrap::at_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 561 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowWrap::at_low(int x,const T * data) const
```

AST · строки 561–564

```
563 Возвращает saturate_cast<D>(data[idx_col_low(x)])
```

<a id="sym-703617"></a>

## cv::cuda::device::BrdRowWrap::at_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 566 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowWrap::at_high(int x,const T * data) const
```

AST · строки 566–569

```
568 Возвращает saturate_cast<D>(data[idx_col_high(x)])
```

<a id="sym-703618"></a>

## cv::cuda::device::BrdRowWrap::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 571 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdRowWrap::at(int x,const T * data) const
```

AST · строки 571–574

```
573 Возвращает saturate_cast<D>(data[idx_col(x)])
```

<a id="sym-703619"></a>

## cv::cuda::device::BrdColWrap::BrdColWrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 583 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdColWrap::BrdColWrap(int height_)
```

AST · строки 583–583

```
583 Инициализирует — : height(height_)
583 Пустое тело функции.
```

<a id="sym-703620"></a>

## cv::cuda::device::BrdColWrap::BrdColWrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 584 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdColWrap::BrdColWrap(int height_,U)
```

Границы Ctags · строки 584–584

```
584 Пустое тело функции.
```

<a id="sym-703621"></a>

## cv::cuda::device::BrdColWrap::idx_row_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 586 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColWrap::idx_row_low(int y) const
```

AST · строки 586–589

```
588 Возвращает (y >= 0) * y + (y < 0) * (y - ((y - height + 1) / height) * height)
```

<a id="sym-703622"></a>

## cv::cuda::device::BrdColWrap::idx_row_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 591 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColWrap::idx_row_high(int y) const
```

AST · строки 591–594

```
593 Возвращает (y < height) * y + (y >= height) * (y % height)
```

<a id="sym-703623"></a>

## cv::cuda::device::BrdColWrap::idx_row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 596 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdColWrap::idx_row(int y) const
```

AST · строки 596–599

```
598 Возвращает idx_row_high(idx_row_low(y))
```

<a id="sym-703624"></a>

## cv::cuda::device::BrdColWrap::at_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 601 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColWrap::at_low(int y,const T * data,size_t step) const
```

AST · строки 601–604

```
603 Возвращает saturate_cast<D>(*(const D*)((const char*)data + idx_row_low(y) * step))
```

<a id="sym-703625"></a>

## cv::cuda::device::BrdColWrap::at_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 606 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColWrap::at_high(int y,const T * data,size_t step) const
```

AST · строки 606–609

```
608 Возвращает saturate_cast<D>(*(const D*)((const char*)data + idx_row_high(y) * step))
```

<a id="sym-703626"></a>

## cv::cuda::device::BrdColWrap::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 611 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdColWrap::at(int y,const T * data,size_t step) const
```

AST · строки 611–614

```
613 Возвращает saturate_cast<D>(*(const D*)((const char*)data + idx_row(y) * step))
```

<a id="sym-703627"></a>

## cv::cuda::device::BrdWrap::BrdWrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 623 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdWrap::BrdWrap(int height_,int width_)
```

Границы Ctags · строки 623–626

```
625 Пустое тело функции.
```

<a id="sym-703628"></a>

## cv::cuda::device::BrdWrap::BrdWrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 628 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BrdWrap::BrdWrap(int height_,int width_,U)
```

Границы Ctags · строки 628–631

```
630 Пустое тело функции.
```

<a id="sym-703629"></a>

## cv::cuda::device::BrdWrap::idx_row_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 633 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdWrap::idx_row_low(int y) const
```

AST · строки 633–636

```
635 Возвращает (y >= 0) ? y : (y - ((y - height + 1) / height) * height)
```

<a id="sym-703630"></a>

## cv::cuda::device::BrdWrap::idx_row_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 638 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdWrap::idx_row_high(int y) const
```

AST · строки 638–641

```
640 Возвращает (y < height) ? y : (y % height)
```

<a id="sym-703631"></a>

## cv::cuda::device::BrdWrap::idx_row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 643 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdWrap::idx_row(int y) const
```

AST · строки 643–646

```
645 Возвращает idx_row_high(idx_row_low(y))
```

<a id="sym-703632"></a>

## cv::cuda::device::BrdWrap::idx_col_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 648 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdWrap::idx_col_low(int x) const
```

AST · строки 648–651

```
650 Возвращает (x >= 0) ? x : (x - ((x - width + 1) / width) * width)
```

<a id="sym-703633"></a>

## cv::cuda::device::BrdWrap::idx_col_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 653 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdWrap::idx_col_high(int x) const
```

AST · строки 653–656

```
655 Возвращает (x < width) ? x : (x % width)
```

<a id="sym-703634"></a>

## cv::cuda::device::BrdWrap::idx_col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 658 · function

```
__device__ __forceinline__ int cv::cuda::device::BrdWrap::idx_col(int x) const
```

AST · строки 658–661

```
660 Возвращает idx_col_high(idx_col_low(x))
```

<a id="sym-703635"></a>

## cv::cuda::device::BrdWrap::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 663 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdWrap::at(int y,int x,const T * data,size_t step) const
```

AST · строки 663–666

```
665 Возвращает saturate_cast<D>(((const T*)((const char*)data + idx_row(y) * step))[idx_col(x)])
```

<a id="sym-703636"></a>

## cv::cuda::device::BrdWrap::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 668 · function

```
__device__ __forceinline__ D cv::cuda::device::BrdWrap::at(typename Ptr2D::index_type y,typename Ptr2D::index_type x,const Ptr2D & src) const
```

AST · строки 668–671

```
670 Возвращает saturate_cast<D>(src(idx_row(y), idx_col(x)))
```

<a id="sym-703637"></a>

## cv::cuda::device::BorderReader::BorderReader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 685 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BorderReader::BorderReader(const Ptr2D & ptr_,const B & b_)
```

Границы Ctags · строки 685–685

```
685 Пустое тело функции.
```

<a id="sym-703638"></a>

## cv::cuda::device::BorderReader::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 687 · function

```
__device__ __forceinline__ elem_type cv::cuda::device::BorderReader::operator ()(index_type y,index_type x) const
```

Возвращает результат b.at с аргументами y, x, ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 687–690

```
689 Возвращает b.at(y, x, ptr)
```

<a id="sym-703639"></a>

## cv::cuda::device::BorderReader::BorderReader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 703 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::BorderReader::BorderReader(const Ptr2D & src_,const BrdConstant<D> & b)
```

Границы Ctags · строки 703–706

```
705 Пустое тело функции.
```

<a id="sym-703640"></a>

## cv::cuda::device::BorderReader::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/border_interpolate.hpp, строка 708 · function

```
__device__ __forceinline__ D cv::cuda::device::BorderReader::operator ()(index_type y,index_type x) const
```

Границы Ctags · строки 708–711

```
710 Возвращает (x >= 0 && x < width && y >= 0 && y < height) ? saturate_cast<D>(src(y, x)) : val
```

<a id="sym-703641"></a>

## cv::cuda::checkCudaError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/common.hpp, строка 66 · function

```
void cv::cuda::checkCudaError(cudaError_t err,const char * file,const int line,const char * func)
```

AST · строки 66–70

```
68 Если (cudaSuccess != err)
69   Вызывает cv::error(cv::Error::GpuApiCallError, cudaGetErrorString(err), func, file, line)
```

<a id="sym-703642"></a>

## cv::cuda::isAligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/common.hpp, строка 79 · function

```
bool cv::cuda::isAligned(const T * ptr,size_t size)
```

AST · строки 79–82

```
81 Возвращает reinterpret_cast<size_t>(ptr) % size == 0
```

<a id="sym-703643"></a>

## cv::cuda::isAligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/common.hpp, строка 84 · function

```
bool cv::cuda::isAligned(size_t step,size_t size)
```

AST · строки 84–87

```
86 Возвращает step % size == 0
```

<a id="sym-703644"></a>

## cv::cuda::device::divUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/common.hpp, строка 94 · function

```
__host__ __device__ __forceinline__ int cv::cuda::device::divUp(int total,int grain)
```

AST · строки 94–97

```
96 Возвращает (total + grain - 1) / grain
```

<a id="sym-703645"></a>

## cv::cuda::device::bindTexture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/common.hpp, строка 99 · function

```
void cv::cuda::device::bindTexture(const textureReference * tex,const PtrStepSz<T> & img)
```

AST · строки 99–103

```
101 Объявляет — cudaChannelFormatDesc desc = cudaCreateChannelDesc<T>();
102 Вызывает cudaSafeCall( cudaBindTexture2D(0, tex, img.ptr(), &desc, img.cols, img.rows, img.step) )
```

<a id="sym-703646"></a>

## cv::cuda::device::createTextureObjectPitch2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/common.hpp, строка 105 · function

```
void cv::cuda::device::createTextureObjectPitch2D(cudaTextureObject_t * tex,PtrStepSz<T> & img,const cudaTextureDesc & texDesc)
```

AST · строки 105–117

```
107 Объявляет — cudaResourceDesc resDesc;
108 Вызывает memset(&resDesc, 0, sizeof(resDesc))
109 Записывает в resDesc.resType значение cudaResourceTypePitch2D
110 Записывает в resDesc.res.pitch2D.devPtr значение static_cast<void*>(img.ptr())
111 Записывает в resDesc.res.pitch2D.height значение img.rows
112 Записывает в resDesc.res.pitch2D.width значение img.cols
113 Записывает в resDesc.res.pitch2D.pitchInBytes значение img.step
114 Записывает в resDesc.res.pitch2D.desc значение cudaCreateChannelDesc<T>()
116 Вызывает cudaSafeCall( cudaCreateTextureObject(tex, &resDesc, &texDesc, NULL) )
```

<a id="sym-703647"></a>

## cv::cuda::device::ForceGlob::Load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/datamov_utils.hpp, строка 61 · function

```
__device__ __forceinline__ void cv::cuda::device::ForceGlob::Load(const T * ptr,int offset,T & val)
```

AST · строки 61–61

```
61 Записывает в val значение ptr[offset]
```

<a id="sym-703648"></a>

## cv::cuda::device::color_detail::ColorChannel::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 65 · function

```
__device__ __forceinline__ T cv::cuda::device::color_detail::ColorChannel::max()
```

AST · строки 65–65

```
65 Возвращает numeric_limits<T>::max()
```

<a id="sym-703649"></a>

## cv::cuda::device::color_detail::ColorChannel::half

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 66 · function

```
__device__ __forceinline__ T cv::cuda::device::color_detail::ColorChannel::half()
```

AST · строки 66–66

```
66 Возвращает (T)(max()/2 + 1)
```

<a id="sym-703650"></a>

## cv::cuda::device::color_detail::ColorChannel::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 72 · function

```
__device__ __forceinline__ float cv::cuda::device::color_detail::ColorChannel::max()
```

AST · строки 72–72

```
72 Возвращает 1.f
```

<a id="sym-703651"></a>

## cv::cuda::device::color_detail::ColorChannel::half

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 73 · function

```
__device__ __forceinline__ float cv::cuda::device::color_detail::ColorChannel::half()
```

AST · строки 73–73

```
73 Возвращает 0.5f
```

<a id="sym-703652"></a>

## cv::cuda::device::color_detail::setAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 76 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::setAlpha(typename TypeVec<T,3>::vec_type & vec,T val)
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-703653"></a>

## cv::cuda::device::color_detail::setAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 80 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::setAlpha(typename TypeVec<T,4>::vec_type & vec,T val)
```

Выполняет присваивание vec.w из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в vec.w значение val
```

<a id="sym-703654"></a>

## cv::cuda::device::color_detail::getAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 85 · function

```
__device__ __forceinline__ T cv::cuda::device::color_detail::getAlpha(const typename TypeVec<T,3>::vec_type & vec)
```

AST · строки 85–88

```
87 Возвращает ColorChannel<T>::max()
```

<a id="sym-703655"></a>

## cv::cuda::device::color_detail::getAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 90 · function

```
__device__ __forceinline__ T cv::cuda::device::color_detail::getAlpha(const typename TypeVec<T,4>::vec_type & vec)
```

AST · строки 90–93

```
92 Возвращает vec.w
```

<a id="sym-703656"></a>

## cv::cuda::device::color_detail::RGB2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 151 · function

```
__device__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::RGB2RGB::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 151–161

```
153 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
155 Записывает в dst.x значение (&src.x)[bidx]
156 Записывает в dst.y значение src.y
157 Записывает в dst.z значение (&src.x)[bidx^2]
158 Вызывает setAlpha(dst, getAlpha<T>(src))
160 Возвращает dst
```

<a id="sym-703657"></a>

## cv::cuda::device::color_detail::RGB2RGB::RGB2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 163 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2RGB::RGB2RGB()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-703658"></a>

## cv::cuda::device::color_detail::RGB2RGB::RGB2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 164 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2RGB::RGB2RGB(const RGB2RGB &)
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-703659"></a>

## cv::cuda::device::color_detail::RGB2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 169 · function

```
__device__ uint cv::cuda::device::color_detail::RGB2RGB::operator ()(uint src) const
```

AST · строки 169–179

```
171 Объявляет — uint dst = 0;
173 Обновляет dst операцией |= с (0xffu & (src >> 16))
174 Обновляет dst операцией |= с (0xffu & (src >> 8)) << 8
175 Обновляет dst операцией |= с (0xffu & (src)) << 16
176 Обновляет dst операцией |= с (0xffu & (src >> 24)) << 24
178 Возвращает dst
```

<a id="sym-703660"></a>

## cv::cuda::device::color_detail::RGB2RGB::RGB2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 181 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2RGB::RGB2RGB()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-703661"></a>

## cv::cuda::device::color_detail::RGB2RGB::RGB2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 182 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2RGB::RGB2RGB(const RGB2RGB &)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-703662"></a>

## cv::cuda::device::color_detail::RGB2RGB5x5Converter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 203 · function

```
__device__ __forceinline__ ushort cv::cuda::device::color_detail::RGB2RGB5x5Converter::cvt(const uchar3 & src)
```

AST · строки 203–206

```
205 Возвращает (ushort)(((&src.x)[bidx] >> 3) | ((src.y & ~3) << 3) | (((&src.x)[bidx^2] & ~7) << 8))
```

<a id="sym-703663"></a>

## cv::cuda::device::color_detail::RGB2RGB5x5Converter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 208 · function

```
__device__ __forceinline__ ushort cv::cuda::device::color_detail::RGB2RGB5x5Converter::cvt(uint src)
```

AST · строки 208–214

```
210 Объявляет — uint b = 0xffu & (src >> (bidx * 8));
211 Объявляет — uint g = 0xffu & (src >> 8);
212 Объявляет — uint r = 0xffu & (src >> ((bidx ^ 2) * 8));
213 Возвращает (ushort)((b >> 3) | ((g & ~3) << 3) | ((r & ~7) << 8))
```

<a id="sym-703664"></a>

## cv::cuda::device::color_detail::RGB2RGB5x5Converter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 219 · function

```
__device__ __forceinline__ ushort cv::cuda::device::color_detail::RGB2RGB5x5Converter::cvt(const uchar3 & src)
```

AST · строки 219–222

```
221 Возвращает (ushort)(((&src.x)[bidx] >> 3) | ((src.y & ~7) << 2) | (((&src.x)[bidx^2] & ~7) << 7))
```

<a id="sym-703665"></a>

## cv::cuda::device::color_detail::RGB2RGB5x5Converter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 224 · function

```
__device__ __forceinline__ ushort cv::cuda::device::color_detail::RGB2RGB5x5Converter::cvt(uint src)
```

AST · строки 224–231

```
226 Объявляет — uint b = 0xffu & (src >> (bidx * 8));
227 Объявляет — uint g = 0xffu & (src >> 8);
228 Объявляет — uint r = 0xffu & (src >> ((bidx ^ 2) * 8));
229 Объявляет — uint a = 0xffu & (src >> 24);
230 Возвращает (ushort)((b >> 3) | ((g & ~7) << 2) | ((r & ~7) << 7) | (a * 0x8000))
```

<a id="sym-703666"></a>

## cv::cuda::device::color_detail::RGB2RGB5x5::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 238 · function

```
__device__ __forceinline__ ushort cv::cuda::device::color_detail::RGB2RGB5x5::operator ()(const uchar3 & src) const
```

AST · строки 238–241

```
240 Возвращает RGB2RGB5x5Converter<green_bits, bidx>::cvt(src)
```

<a id="sym-703667"></a>

## cv::cuda::device::color_detail::RGB2RGB5x5::RGB2RGB5x5

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 243 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2RGB5x5::RGB2RGB5x5()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-703668"></a>

## cv::cuda::device::color_detail::RGB2RGB5x5::RGB2RGB5x5

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 244 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2RGB5x5::RGB2RGB5x5(const RGB2RGB5x5 &)
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-703669"></a>

## cv::cuda::device::color_detail::RGB2RGB5x5::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 249 · function

```
__device__ __forceinline__ ushort cv::cuda::device::color_detail::RGB2RGB5x5::operator ()(uint src) const
```

AST · строки 249–252

```
251 Возвращает RGB2RGB5x5Converter<green_bits, bidx>::cvt(src)
```

<a id="sym-703670"></a>

## cv::cuda::device::color_detail::RGB2RGB5x5::RGB2RGB5x5

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 254 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2RGB5x5::RGB2RGB5x5()
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-703671"></a>

## cv::cuda::device::color_detail::RGB2RGB5x5::RGB2RGB5x5

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 255 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2RGB5x5::RGB2RGB5x5(const RGB2RGB5x5 &)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-703672"></a>

## cv::cuda::device::color_detail::RGB5x52RGBConverter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 275 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB5x52RGBConverter::cvt(uint src,uchar3 & dst)
```

AST · строки 275–280

```
277 Записывает в (&dst.x)[bidx] значение src << 3
278 Записывает в dst.y значение (src >> 2) & ~7
279 Записывает в (&dst.x)[bidx ^ 2] значение (src >> 7) & ~7
```

<a id="sym-703673"></a>

## cv::cuda::device::color_detail::RGB5x52RGBConverter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 282 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB5x52RGBConverter::cvt(uint src,uint & dst)
```

AST · строки 282–290

```
284 Записывает в dst значение 0
286 Обновляет dst операцией |= с (0xffu & (src << 3)) << (bidx * 8)
287 Обновляет dst операцией |= с (0xffu & ((src >> 2) & ~7)) << 8
288 Обновляет dst операцией |= с (0xffu & ((src >> 7) & ~7)) << ((bidx ^ 2) * 8)
289 Обновляет dst операцией |= с ((src & 0x8000) * 0xffu) << 24
```

<a id="sym-703674"></a>

## cv::cuda::device::color_detail::RGB5x52RGBConverter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 295 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB5x52RGBConverter::cvt(uint src,uchar3 & dst)
```

AST · строки 295–300

```
297 Записывает в (&dst.x)[bidx] значение src << 3
298 Записывает в dst.y значение (src >> 3) & ~3
299 Записывает в (&dst.x)[bidx ^ 2] значение (src >> 8) & ~7
```

<a id="sym-703675"></a>

## cv::cuda::device::color_detail::RGB5x52RGBConverter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 302 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB5x52RGBConverter::cvt(uint src,uint & dst)
```

AST · строки 302–309

```
304 Записывает в dst значение 0xffu << 24
306 Обновляет dst операцией |= с (0xffu & (src << 3)) << (bidx * 8)
307 Обновляет dst операцией |= с (0xffu &((src >> 3) & ~3)) << 8
308 Обновляет dst операцией |= с (0xffu & ((src >> 8) & ~7)) << ((bidx ^ 2) * 8)
```

<a id="sym-703676"></a>

## cv::cuda::device::color_detail::RGB5x52RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 316 · function

```
__device__ __forceinline__ uchar3 cv::cuda::device::color_detail::RGB5x52RGB::operator ()(ushort src) const
```

AST · строки 316–321

```
318 Объявляет — uchar3 dst;
319 Вызывает RGB5x52RGBConverter<green_bits, bidx>::cvt(src, dst)
320 Возвращает dst
```

<a id="sym-703677"></a>

## cv::cuda::device::color_detail::RGB5x52RGB::RGB5x52RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 322 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB5x52RGB::RGB5x52RGB()
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-703678"></a>

## cv::cuda::device::color_detail::RGB5x52RGB::RGB5x52RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 323 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB5x52RGB::RGB5x52RGB(const RGB5x52RGB &)
```

AST · строки 323–323

```
323 Пустое тело функции.
```

<a id="sym-703679"></a>

## cv::cuda::device::color_detail::RGB5x52RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 329 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::RGB5x52RGB::operator ()(ushort src) const
```

AST · строки 329–334

```
331 Объявляет — uint dst;
332 Вызывает RGB5x52RGBConverter<green_bits, bidx>::cvt(src, dst)
333 Возвращает dst
```

<a id="sym-703680"></a>

## cv::cuda::device::color_detail::RGB5x52RGB::RGB5x52RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 335 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB5x52RGB::RGB5x52RGB()
```

AST · строки 335–335

```
335 Пустое тело функции.
```

<a id="sym-703681"></a>

## cv::cuda::device::color_detail::RGB5x52RGB::RGB5x52RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 336 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB5x52RGB::RGB5x52RGB(const RGB5x52RGB &)
```

AST · строки 336–336

```
336 Пустое тело функции.
```

<a id="sym-703682"></a>

## cv::cuda::device::color_detail::Gray2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 356 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::Gray2RGB::operator ()(T src) const
```

Границы Ctags · строки 356–364

```
358 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
360 Записывает в dst.z значение dst.y = dst.x = src
361 Вызывает setAlpha(dst, ColorChannel<T>::max())
363 Возвращает dst
```

<a id="sym-703683"></a>

## cv::cuda::device::color_detail::Gray2RGB::Gray2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 365 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Gray2RGB::Gray2RGB()
```

AST · строки 365–365

```
365 Пустое тело функции.
```

<a id="sym-703684"></a>

## cv::cuda::device::color_detail::Gray2RGB::Gray2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 366 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Gray2RGB::Gray2RGB(const Gray2RGB &)
```

AST · строки 366–366

```
366 Пустое тело функции.
```

<a id="sym-703685"></a>

## cv::cuda::device::color_detail::Gray2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 371 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::Gray2RGB::operator ()(uint src) const
```

AST · строки 371–380

```
373 Объявляет — uint dst = 0xffu << 24;
375 Обновляет dst операцией |= с src
376 Обновляет dst операцией |= с src << 8
377 Обновляет dst операцией |= с src << 16
379 Возвращает dst
```

<a id="sym-703686"></a>

## cv::cuda::device::color_detail::Gray2RGB::Gray2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 381 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Gray2RGB::Gray2RGB()
```

AST · строки 381–381

```
381 Пустое тело функции.
```

<a id="sym-703687"></a>

## cv::cuda::device::color_detail::Gray2RGB::Gray2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 382 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Gray2RGB::Gray2RGB(const Gray2RGB &)
```

AST · строки 382–382

```
382 Пустое тело функции.
```

<a id="sym-703688"></a>

## cv::cuda::device::color_detail::Gray2RGB5x5Converter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 401 · function

```
__device__ __forceinline__ ushort cv::cuda::device::color_detail::Gray2RGB5x5Converter::cvt(uint t)
```

AST · строки 401–404

```
403 Возвращает (ushort)((t >> 3) | ((t & ~3) << 3) | ((t & ~7) << 8))
```

<a id="sym-703689"></a>

## cv::cuda::device::color_detail::Gray2RGB5x5Converter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 409 · function

```
__device__ __forceinline__ ushort cv::cuda::device::color_detail::Gray2RGB5x5Converter::cvt(uint t)
```

AST · строки 409–413

```
411 Обновляет t операцией >>= с 3
412 Возвращает (ushort)(t | (t << 5) | (t << 10))
```

<a id="sym-703690"></a>

## cv::cuda::device::color_detail::Gray2RGB5x5::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 418 · function

```
__device__ __forceinline__ ushort cv::cuda::device::color_detail::Gray2RGB5x5::operator ()(uint src) const
```

AST · строки 418–421

```
420 Возвращает Gray2RGB5x5Converter<green_bits>::cvt(src)
```

<a id="sym-703691"></a>

## cv::cuda::device::color_detail::Gray2RGB5x5::Gray2RGB5x5

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 423 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Gray2RGB5x5::Gray2RGB5x5()
```

AST · строки 423–423

```
423 Пустое тело функции.
```

<a id="sym-703692"></a>

## cv::cuda::device::color_detail::Gray2RGB5x5::Gray2RGB5x5

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 424 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Gray2RGB5x5::Gray2RGB5x5(const Gray2RGB5x5 &)
```

AST · строки 424–424

```
424 Пустое тело функции.
```

<a id="sym-703693"></a>

## cv::cuda::device::color_detail::RGB5x52GrayConverter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 445 · function

```
__device__ __forceinline__ uchar cv::cuda::device::color_detail::RGB5x52GrayConverter::cvt(uint t)
```

AST · строки 445–448

```
447 Возвращает (uchar)CV_DESCALE(((t << 3) & 0xf8) * BY15 + ((t >> 3) & 0xfc) * GY15 + ((t >> 8) & 0xf8) * RY15, gray_shift)
```

<a id="sym-703694"></a>

## cv::cuda::device::color_detail::RGB5x52GrayConverter::cvt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 453 · function

```
__device__ __forceinline__ uchar cv::cuda::device::color_detail::RGB5x52GrayConverter::cvt(uint t)
```

AST · строки 453–456

```
455 Возвращает (uchar)CV_DESCALE(((t << 3) & 0xf8) * BY15 + ((t >> 2) & 0xf8) * GY15 + ((t >> 7) & 0xf8) * RY15, gray_shift)
```

<a id="sym-703695"></a>

## cv::cuda::device::color_detail::RGB5x52Gray::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 461 · function

```
__device__ __forceinline__ uchar cv::cuda::device::color_detail::RGB5x52Gray::operator ()(uint src) const
```

AST · строки 461–464

```
463 Возвращает RGB5x52GrayConverter<green_bits>::cvt(src)
```

<a id="sym-703696"></a>

## cv::cuda::device::color_detail::RGB5x52Gray::RGB5x52Gray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 465 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB5x52Gray::RGB5x52Gray()
```

AST · строки 465–465

```
465 Пустое тело функции.
```

<a id="sym-703697"></a>

## cv::cuda::device::color_detail::RGB5x52Gray::RGB5x52Gray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 466 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB5x52Gray::RGB5x52Gray(const RGB5x52Gray &)
```

AST · строки 466–466

```
466 Пустое тело функции.
```

<a id="sym-703698"></a>

## cv::cuda::device::color_detail::RGB2GrayConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 482 · function

```
__device__ __forceinline__ T cv::cuda::device::color_detail::RGB2GrayConvert(const T * src)
```

AST · строки 482–485

```
484 Возвращает (T)CV_DESCALE((unsigned)(src[bidx] * BY15 + src[1] * GY15 + src[bidx^2] * RY15), gray_shift)
```

<a id="sym-703699"></a>

## cv::cuda::device::color_detail::RGB2GrayConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 487 · function

```
__device__ __forceinline__ uchar cv::cuda::device::color_detail::RGB2GrayConvert(uint src)
```

AST · строки 487–493

```
489 Объявляет — uint b = 0xffu & (src >> (bidx * 8));
490 Объявляет — uint g = 0xffu & (src >> 8);
491 Объявляет — uint r = 0xffu & (src >> ((bidx ^ 2) * 8));
492 Возвращает CV_DESCALE((uint)(b * BY15 + g * GY15 + r * RY15), gray_shift)
```

<a id="sym-703700"></a>

## cv::cuda::device::color_detail::RGB2GrayConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 495 · function

```
__device__ __forceinline__ float cv::cuda::device::color_detail::RGB2GrayConvert(const float * src)
```

AST · строки 495–498

```
497 Возвращает src[bidx] * B2YF + src[1] * G2YF + src[bidx^2] * R2YF
```

<a id="sym-703701"></a>

## cv::cuda::device::color_detail::RGB2Gray::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 502 · function

```
__device__ __forceinline__ T cv::cuda::device::color_detail::RGB2Gray::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

AST · строки 502–505

```
504 Возвращает RGB2GrayConvert<bidx>(&src.x)
```

<a id="sym-703702"></a>

## cv::cuda::device::color_detail::RGB2Gray::RGB2Gray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 506 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Gray::RGB2Gray()
```

AST · строки 506–506

```
506 Пустое тело функции.
```

<a id="sym-703703"></a>

## cv::cuda::device::color_detail::RGB2Gray::RGB2Gray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 507 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Gray::RGB2Gray(const RGB2Gray &)
```

AST · строки 507–507

```
507 Пустое тело функции.
```

<a id="sym-703704"></a>

## cv::cuda::device::color_detail::RGB2Gray::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 512 · function

```
__device__ __forceinline__ uchar cv::cuda::device::color_detail::RGB2Gray::operator ()(uint src) const
```

AST · строки 512–515

```
514 Возвращает RGB2GrayConvert<bidx>(src)
```

<a id="sym-703705"></a>

## cv::cuda::device::color_detail::RGB2Gray::RGB2Gray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 516 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Gray::RGB2Gray()
```

AST · строки 516–516

```
516 Пустое тело функции.
```

<a id="sym-703706"></a>

## cv::cuda::device::color_detail::RGB2Gray::RGB2Gray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 517 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Gray::RGB2Gray(const RGB2Gray &)
```

AST · строки 517–517

```
517 Пустое тело функции.
```

<a id="sym-703707"></a>

## cv::cuda::device::color_detail::RGB2YUVConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 538 · function

```
__device__ void cv::cuda::device::color_detail::RGB2YUVConvert(const T * src,D & dst)
```

AST · строки 538–549

```
540 Объявляет — const int delta = ColorChannel<T>::half() * (1 << yuv_shift);
542 Объявляет — const int Y = CV_DESCALE(src[0] * c_RGB2YUVCoeffs_i[bidx^2] + src[1] * c_RGB2YUVCoeffs_i[1] + src[2] * c_RGB2YUVCoeffs_i[bidx], yuv_shift);
543 Объявляет — const int Cr = CV_DESCALE((src[bidx^2] - Y) * c_RGB2YUVCoeffs_i[3] + delta, yuv_shift);
544 Объявляет — const int Cb = CV_DESCALE((src[bidx] - Y) * c_RGB2YUVCoeffs_i[4] + delta, yuv_shift);
546 Записывает в dst.x значение saturate_cast<T>(Y)
547 Записывает в dst.y значение saturate_cast<T>(Cr)
548 Записывает в dst.z значение saturate_cast<T>(Cb)
```

<a id="sym-703708"></a>

## cv::cuda::device::color_detail::RGB2YUVConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 551 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB2YUVConvert(const float * src,D & dst)
```

AST · строки 551–556

```
553 Записывает в dst.x значение src[0] * c_RGB2YUVCoeffs_f[bidx^2] + src[1] * c_RGB2YUVCoeffs_f[1] + src[2] * c_RGB2YUVCoeffs_f[bidx]
554 Записывает в dst.y значение (src[bidx^2] - dst.x) * c_RGB2YUVCoeffs_f[3] + ColorChannel<float>::half()
555 Записывает в dst.z значение (src[bidx] - dst.x) * c_RGB2YUVCoeffs_f[4] + ColorChannel<float>::half()
```

<a id="sym-703709"></a>

## cv::cuda::device::color_detail::RGB2YUV::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 561 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::RGB2YUV::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 561–566

```
563 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
564 Вызывает RGB2YUVConvert<bidx>(&src.x, dst)
565 Возвращает dst
```

<a id="sym-703710"></a>

## cv::cuda::device::color_detail::RGB2YUV::RGB2YUV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 567 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2YUV::RGB2YUV()
```

AST · строки 567–567

```
567 Пустое тело функции.
```

<a id="sym-703711"></a>

## cv::cuda::device::color_detail::RGB2YUV::RGB2YUV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 568 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2YUV::RGB2YUV(const RGB2YUV &)
```

AST · строки 568–568

```
568 Пустое тело функции.
```

<a id="sym-703712"></a>

## cv::cuda::device::color_detail::YUV2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 587 · function

```
__device__ void cv::cuda::device::color_detail::YUV2RGBConvert(const T & src,D * dst)
```

AST · строки 587–599

```
589 Объявляет — const int b = src.x + CV_DESCALE((src.z - ColorChannel<D>::half()) * c_YUV2RGBCoeffs_i[3], yuv_shift);
591 Объявляет — const int g = src.x + CV_DESCALE((src.z - ColorChannel<D>::half()) * c_YUV2RGBCoeffs_i[2] + (src.y - ColorChannel<D>::half()) * c_YUV2RGBCoeffs_i[1], yuv_shift);
594 Объявляет — const int r = src.x + CV_DESCALE((src.y - ColorChannel<D>::half()) * c_YUV2RGBCoeffs_i[0], yuv_shift);
596 Записывает в dst[bidx] значение saturate_cast<D>(b)
597 Записывает в dst[1] значение saturate_cast<D>(g)
598 Записывает в dst[bidx^2] значение saturate_cast<D>(r)
```

<a id="sym-703713"></a>

## cv::cuda::device::color_detail::YUV2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 601 · function

```
__device__ uint cv::cuda::device::color_detail::YUV2RGBConvert(uint src)
```

AST · строки 601–621

```
603 Объявляет — const int x = 0xff & (src);
604 Объявляет — const int y = 0xff & (src >> 8);
605 Объявляет — const int z = 0xff & (src >> 16);
607 Объявляет — const int b = x + CV_DESCALE((z - ColorChannel<uchar>::half()) * c_YUV2RGBCoeffs_i[3], yuv_shift);
609 Объявляет — const int g = x + CV_DESCALE((z - ColorChannel<uchar>::half()) * c_YUV2RGBCoeffs_i[2] + (y - ColorChannel<uchar>::half()) * c_YUV2RGBCoeffs_i[1], yuv_shift);
612 Объявляет — const int r = x + CV_DESCALE((y - ColorChannel<uchar>::half()) * c_YUV2RGBCoeffs_i[0], yuv_shift);
614 Объявляет — uint dst = 0xffu << 24;
616 Обновляет dst операцией |= с saturate_cast<uchar>(b) << (bidx * 8)
617 Обновляет dst операцией |= с saturate_cast<uchar>(g) << 8
618 Обновляет dst операцией |= с saturate_cast<uchar>(r) << ((bidx ^ 2) * 8)
620 Возвращает dst
```

<a id="sym-703714"></a>

## cv::cuda::device::color_detail::YUV2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 623 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::YUV2RGBConvert(const T & src,float * dst)
```

AST · строки 623–631

```
625 Записывает в dst[bidx] значение src.x + (src.z - ColorChannel<float>::half()) * c_YUV2RGBCoeffs_f[3]
627 Записывает в dst[1] значение src.x + (src.z - ColorChannel<float>::half()) * c_YUV2RGBCoeffs_f[2] + (src.y - ColorChannel<float>::half()) * c_YUV2RGBCoeffs_f[1]
630 Записывает в dst[bidx^2] значение src.x + (src.y - ColorChannel<float>::half()) * c_YUV2RGBCoeffs_f[0]
```

<a id="sym-703715"></a>

## cv::cuda::device::color_detail::YUV2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 636 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::YUV2RGB::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 636–644

```
638 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
640 Вызывает YUV2RGBConvert<bidx>(src, &dst.x)
641 Вызывает setAlpha(dst, ColorChannel<T>::max())
643 Возвращает dst
```

<a id="sym-703716"></a>

## cv::cuda::device::color_detail::YUV2RGB::YUV2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 645 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::YUV2RGB::YUV2RGB()
```

AST · строки 645–645

```
645 Пустое тело функции.
```

<a id="sym-703717"></a>

## cv::cuda::device::color_detail::YUV2RGB::YUV2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 646 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::YUV2RGB::YUV2RGB(const YUV2RGB &)
```

AST · строки 646–646

```
646 Пустое тело функции.
```

<a id="sym-703718"></a>

## cv::cuda::device::color_detail::YUV2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 651 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::YUV2RGB::operator ()(uint src) const
```

Границы Ctags · строки 651–654

```
653 Возвращает YUV2RGBConvert<bidx>(src)
```

<a id="sym-703719"></a>

## cv::cuda::device::color_detail::YUV2RGB::YUV2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 655 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::YUV2RGB::YUV2RGB()
```

AST · строки 655–655

```
655 Пустое тело функции.
```

<a id="sym-703720"></a>

## cv::cuda::device::color_detail::YUV2RGB::YUV2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 656 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::YUV2RGB::YUV2RGB(const YUV2RGB &)
```

AST · строки 656–656

```
656 Пустое тело функции.
```

<a id="sym-703721"></a>

## cv::cuda::device::color_detail::RGB2YCrCbConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 677 · function

```
__device__ void cv::cuda::device::color_detail::RGB2YCrCbConvert(const T * src,D & dst)
```

AST · строки 677–688

```
679 Объявляет — const int delta = ColorChannel<T>::half() * (1 << yuv_shift);
681 Объявляет — const int Y = CV_DESCALE(src[0] * c_RGB2YCrCbCoeffs_i[bidx^2] + src[1] * c_RGB2YCrCbCoeffs_i[1] + src[2] * c_RGB2YCrCbCoeffs_i[bidx], yuv_shift);
682 Объявляет — const int Cr = CV_DESCALE((src[bidx^2] - Y) * c_RGB2YCrCbCoeffs_i[3] + delta, yuv_shift);
683 Объявляет — const int Cb = CV_DESCALE((src[bidx] - Y) * c_RGB2YCrCbCoeffs_i[4] + delta, yuv_shift);
685 Записывает в dst.x значение saturate_cast<T>(Y)
686 Записывает в dst.y значение saturate_cast<T>(Cr)
687 Записывает в dst.z значение saturate_cast<T>(Cb)
```

<a id="sym-703722"></a>

## cv::cuda::device::color_detail::RGB2YCrCbConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 690 · function

```
__device__ uint cv::cuda::device::color_detail::RGB2YCrCbConvert(uint src)
```

AST · строки 690–705

```
692 Объявляет — const int delta = ColorChannel<uchar>::half() * (1 << yuv_shift);
694 Объявляет — const int Y = CV_DESCALE((0xffu & src) * c_RGB2YCrCbCoeffs_i[bidx^2] + (0xffu & (src >> 8)) * c_RGB2YCrCbCoeffs_i[1] + (0xffu & (src >> 16)) * c_RGB2YCrCbCoeffs_i[bidx], yuv_shift);
695 Объявляет — const int Cr = CV_DESCALE(((0xffu & (src >> ((bidx ^ 2) * 8))) - Y) * c_RGB2YCrCbCoeffs_i[3] + delta, yuv_shift);
696 Объявляет — const int Cb = CV_DESCALE(((0xffu & (src >> (bidx * 8))) - Y) * c_RGB2YCrCbCoeffs_i[4] + delta, yuv_shift);
698 Объявляет — uint dst = 0;
700 Обновляет dst операцией |= с saturate_cast<uchar>(Y)
701 Обновляет dst операцией |= с saturate_cast<uchar>(Cr) << 8
702 Обновляет dst операцией |= с saturate_cast<uchar>(Cb) << 16
704 Возвращает dst
```

<a id="sym-703723"></a>

## cv::cuda::device::color_detail::RGB2YCrCbConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 707 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB2YCrCbConvert(const float * src,D & dst)
```

AST · строки 707–712

```
709 Записывает в dst.x значение src[0] * c_RGB2YCrCbCoeffs_f[bidx^2] + src[1] * c_RGB2YCrCbCoeffs_f[1] + src[2] * c_RGB2YCrCbCoeffs_f[bidx]
710 Записывает в dst.y значение (src[bidx^2] - dst.x) * c_RGB2YCrCbCoeffs_f[3] + ColorChannel<float>::half()
711 Записывает в dst.z значение (src[bidx] - dst.x) * c_RGB2YCrCbCoeffs_f[4] + ColorChannel<float>::half()
```

<a id="sym-703724"></a>

## cv::cuda::device::color_detail::RGB2YCrCb::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 717 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::RGB2YCrCb::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 717–722

```
719 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
720 Вызывает RGB2YCrCbConvert<bidx>(&src.x, dst)
721 Возвращает dst
```

<a id="sym-703725"></a>

## cv::cuda::device::color_detail::RGB2YCrCb::RGB2YCrCb

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 723 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2YCrCb::RGB2YCrCb()
```

AST · строки 723–723

```
723 Пустое тело функции.
```

<a id="sym-703726"></a>

## cv::cuda::device::color_detail::RGB2YCrCb::RGB2YCrCb

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 724 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2YCrCb::RGB2YCrCb(const RGB2YCrCb &)
```

AST · строки 724–724

```
724 Пустое тело функции.
```

<a id="sym-703727"></a>

## cv::cuda::device::color_detail::RGB2YCrCb::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 729 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::RGB2YCrCb::operator ()(uint src) const
```

Границы Ctags · строки 729–732

```
731 Возвращает RGB2YCrCbConvert<bidx>(src)
```

<a id="sym-703728"></a>

## cv::cuda::device::color_detail::RGB2YCrCb::RGB2YCrCb

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 734 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2YCrCb::RGB2YCrCb()
```

AST · строки 734–734

```
734 Пустое тело функции.
```

<a id="sym-703729"></a>

## cv::cuda::device::color_detail::RGB2YCrCb::RGB2YCrCb

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 735 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2YCrCb::RGB2YCrCb(const RGB2YCrCb &)
```

AST · строки 735–735

```
735 Пустое тело функции.
```

<a id="sym-703730"></a>

## cv::cuda::device::color_detail::YCrCb2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 754 · function

```
__device__ void cv::cuda::device::color_detail::YCrCb2RGBConvert(const T & src,D * dst)
```

AST · строки 754–763

```
756 Объявляет — const int b = src.x + CV_DESCALE((src.z - ColorChannel<D>::half()) * c_YCrCb2RGBCoeffs_i[3], yuv_shift);
757 Объявляет — const int g = src.x + CV_DESCALE((src.z - ColorChannel<D>::half()) * c_YCrCb2RGBCoeffs_i[2] + (src.y - ColorChannel<D>::half()) * c_YCrCb2RGBCoeffs_i[1], yuv_shift);
758 Объявляет — const int r = src.x + CV_DESCALE((src.y - ColorChannel<D>::half()) * c_YCrCb2RGBCoeffs_i[0], yuv_shift);
760 Записывает в dst[bidx] значение saturate_cast<D>(b)
761 Записывает в dst[1] значение saturate_cast<D>(g)
762 Записывает в dst[bidx^2] значение saturate_cast<D>(r)
```

<a id="sym-703731"></a>

## cv::cuda::device::color_detail::YCrCb2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 765 · function

```
__device__ uint cv::cuda::device::color_detail::YCrCb2RGBConvert(uint src)
```

AST · строки 765–782

```
767 Объявляет — const int x = 0xff & (src);
768 Объявляет — const int y = 0xff & (src >> 8);
769 Объявляет — const int z = 0xff & (src >> 16);
771 Объявляет — const int b = x + CV_DESCALE((z - ColorChannel<uchar>::half()) * c_YCrCb2RGBCoeffs_i[3], yuv_shift);
772 Объявляет — const int g = x + CV_DESCALE((z - ColorChannel<uchar>::half()) * c_YCrCb2RGBCoeffs_i[2] + (y - ColorChannel<uchar>::half()) * c_YCrCb2RGBCoeffs_i[1], yuv_shift);
773 Объявляет — const int r = x + CV_DESCALE((y - ColorChannel<uchar>::half()) * c_YCrCb2RGBCoeffs_i[0], yuv_shift);
775 Объявляет — uint dst = 0xffu << 24;
777 Обновляет dst операцией |= с saturate_cast<uchar>(b) << (bidx * 8)
778 Обновляет dst операцией |= с saturate_cast<uchar>(g) << 8
779 Обновляет dst операцией |= с saturate_cast<uchar>(r) << ((bidx ^ 2) * 8)
781 Возвращает dst
```

<a id="sym-703732"></a>

## cv::cuda::device::color_detail::YCrCb2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 784 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::YCrCb2RGBConvert(const T & src,float * dst)
```

AST · строки 784–789

```
786 Записывает в dst[bidx] значение src.x + (src.z - ColorChannel<float>::half()) * c_YCrCb2RGBCoeffs_f[3]
787 Записывает в dst[1] значение src.x + (src.z - ColorChannel<float>::half()) * c_YCrCb2RGBCoeffs_f[2] + (src.y - ColorChannel<float>::half()) * c_YCrCb2RGBCoeffs_f[1]
788 Записывает в dst[bidx^2] значение src.x + (src.y - ColorChannel<float>::half()) * c_YCrCb2RGBCoeffs_f[0]
```

<a id="sym-703733"></a>

## cv::cuda::device::color_detail::YCrCb2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 794 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::YCrCb2RGB::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 794–802

```
796 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
798 Вызывает YCrCb2RGBConvert<bidx>(src, &dst.x)
799 Вызывает setAlpha(dst, ColorChannel<T>::max())
801 Возвращает dst
```

<a id="sym-703734"></a>

## cv::cuda::device::color_detail::YCrCb2RGB::YCrCb2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 803 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::YCrCb2RGB::YCrCb2RGB()
```

AST · строки 803–803

```
803 Пустое тело функции.
```

<a id="sym-703735"></a>

## cv::cuda::device::color_detail::YCrCb2RGB::YCrCb2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 804 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::YCrCb2RGB::YCrCb2RGB(const YCrCb2RGB &)
```

AST · строки 804–804

```
804 Пустое тело функции.
```

<a id="sym-703736"></a>

## cv::cuda::device::color_detail::YCrCb2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 809 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::YCrCb2RGB::operator ()(uint src) const
```

Границы Ctags · строки 809–812

```
811 Возвращает YCrCb2RGBConvert<bidx>(src)
```

<a id="sym-703737"></a>

## cv::cuda::device::color_detail::YCrCb2RGB::YCrCb2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 813 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::YCrCb2RGB::YCrCb2RGB()
```

AST · строки 813–813

```
813 Пустое тело функции.
```

<a id="sym-703738"></a>

## cv::cuda::device::color_detail::YCrCb2RGB::YCrCb2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 814 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::YCrCb2RGB::YCrCb2RGB(const YCrCb2RGB &)
```

AST · строки 814–814

```
814 Пустое тело функции.
```

<a id="sym-703739"></a>

## cv::cuda::device::color_detail::RGB2XYZConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 835 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB2XYZConvert(const T * src,D & dst)
```

AST · строки 835–840

```
837 Записывает в dst.z значение saturate_cast<T>(CV_DESCALE(src[bidx^2] * c_RGB2XYZ_D65i[6] + src[1] * c_RGB2XYZ_D65i[7] + src[bidx] * c_RGB2XYZ_D65i[8], xyz_shift))
838 Записывает в dst.x значение saturate_cast<T>(CV_DESCALE(src[bidx^2] * c_RGB2XYZ_D65i[0] + src[1] * c_RGB2XYZ_D65i[1] + src[bidx] * c_RGB2XYZ_D65i[2], xyz_shift))
839 Записывает в dst.y значение saturate_cast<T>(CV_DESCALE(src[bidx^2] * c_RGB2XYZ_D65i[3] + src[1] * c_RGB2XYZ_D65i[4] + src[bidx] * c_RGB2XYZ_D65i[5], xyz_shift))
```

<a id="sym-703740"></a>

## cv::cuda::device::color_detail::RGB2XYZConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 842 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::RGB2XYZConvert(uint src)
```

AST · строки 842–859

```
844 Объявляет — const uint b = 0xffu & (src >> (bidx * 8));
845 Объявляет — const uint g = 0xffu & (src >> 8);
846 Объявляет — const uint r = 0xffu & (src >> ((bidx ^ 2) * 8));
848 Объявляет — const uint x = saturate_cast<uchar>(CV_DESCALE(r * c_RGB2XYZ_D65i[0] + g * c_RGB2XYZ_D65i[1] + b * c_RGB2XYZ_D65i[2], xyz_shift));
849 Объявляет — const uint y = saturate_cast<uchar>(CV_DESCALE(r * c_RGB2XYZ_D65i[3] + g * c_RGB2XYZ_D65i[4] + b * c_RGB2XYZ_D65i[5], xyz_shift));
850 Объявляет — const uint z = saturate_cast<uchar>(CV_DESCALE(r * c_RGB2XYZ_D65i[6] + g * c_RGB2XYZ_D65i[7] + b * c_RGB2XYZ_D65i[8], xyz_shift));
852 Объявляет — uint dst = 0;
854 Обновляет dst операцией |= с x
855 Обновляет dst операцией |= с y << 8
856 Обновляет dst операцией |= с z << 16
858 Возвращает dst
```

<a id="sym-703741"></a>

## cv::cuda::device::color_detail::RGB2XYZConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 861 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB2XYZConvert(const float * src,D & dst)
```

AST · строки 861–866

```
863 Записывает в dst.x значение src[bidx^2] * c_RGB2XYZ_D65f[0] + src[1] * c_RGB2XYZ_D65f[1] + src[bidx] * c_RGB2XYZ_D65f[2]
864 Записывает в dst.y значение src[bidx^2] * c_RGB2XYZ_D65f[3] + src[1] * c_RGB2XYZ_D65f[4] + src[bidx] * c_RGB2XYZ_D65f[5]
865 Записывает в dst.z значение src[bidx^2] * c_RGB2XYZ_D65f[6] + src[1] * c_RGB2XYZ_D65f[7] + src[bidx] * c_RGB2XYZ_D65f[8]
```

<a id="sym-703742"></a>

## cv::cuda::device::color_detail::RGB2XYZ::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 871 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::RGB2XYZ::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 871–878

```
873 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
875 Вызывает RGB2XYZConvert<bidx>(&src.x, dst)
877 Возвращает dst
```

<a id="sym-703743"></a>

## cv::cuda::device::color_detail::RGB2XYZ::RGB2XYZ

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 879 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2XYZ::RGB2XYZ()
```

AST · строки 879–879

```
879 Пустое тело функции.
```

<a id="sym-703744"></a>

## cv::cuda::device::color_detail::RGB2XYZ::RGB2XYZ

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 880 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2XYZ::RGB2XYZ(const RGB2XYZ &)
```

AST · строки 880–880

```
880 Пустое тело функции.
```

<a id="sym-703745"></a>

## cv::cuda::device::color_detail::RGB2XYZ::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 885 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::RGB2XYZ::operator ()(uint src) const
```

AST · строки 885–888

```
887 Возвращает RGB2XYZConvert<bidx>(src)
```

<a id="sym-703746"></a>

## cv::cuda::device::color_detail::RGB2XYZ::RGB2XYZ

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 889 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2XYZ::RGB2XYZ()
```

AST · строки 889–889

```
889 Пустое тело функции.
```

<a id="sym-703747"></a>

## cv::cuda::device::color_detail::RGB2XYZ::RGB2XYZ

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 890 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2XYZ::RGB2XYZ(const RGB2XYZ &)
```

AST · строки 890–890

```
890 Пустое тело функции.
```

<a id="sym-703748"></a>

## cv::cuda::device::color_detail::XYZ2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 909 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::XYZ2RGBConvert(const T & src,D * dst)
```

AST · строки 909–914

```
911 Записывает в dst[bidx^2] значение saturate_cast<D>(CV_DESCALE(src.x * c_XYZ2sRGB_D65i[0] + src.y * c_XYZ2sRGB_D65i[1] + src.z * c_XYZ2sRGB_D65i[2], xyz_shift))
912 Записывает в dst[1] значение saturate_cast<D>(CV_DESCALE(src.x * c_XYZ2sRGB_D65i[3] + src.y * c_XYZ2sRGB_D65i[4] + src.z * c_XYZ2sRGB_D65i[5], xyz_shift))
913 Записывает в dst[bidx] значение saturate_cast<D>(CV_DESCALE(src.x * c_XYZ2sRGB_D65i[6] + src.y * c_XYZ2sRGB_D65i[7] + src.z * c_XYZ2sRGB_D65i[8], xyz_shift))
```

<a id="sym-703749"></a>

## cv::cuda::device::color_detail::XYZ2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 916 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::XYZ2RGBConvert(uint src)
```

AST · строки 916–933

```
918 Объявляет — const int x = 0xff & src;
919 Объявляет — const int y = 0xff & (src >> 8);
920 Объявляет — const int z = 0xff & (src >> 16);
922 Объявляет — const uint r = saturate_cast<uchar>(CV_DESCALE(x * c_XYZ2sRGB_D65i[0] + y * c_XYZ2sRGB_D65i[1] + z * c_XYZ2sRGB_D65i[2], xyz_shift));
923 Объявляет — const uint g = saturate_cast<uchar>(CV_DESCALE(x * c_XYZ2sRGB_D65i[3] + y * c_XYZ2sRGB_D65i[4] + z * c_XYZ2sRGB_D65i[5], xyz_shift));
924 Объявляет — const uint b = saturate_cast<uchar>(CV_DESCALE(x * c_XYZ2sRGB_D65i[6] + y * c_XYZ2sRGB_D65i[7] + z * c_XYZ2sRGB_D65i[8], xyz_shift));
926 Объявляет — uint dst = 0xffu << 24;
928 Обновляет dst операцией |= с b << (bidx * 8)
929 Обновляет dst операцией |= с g << 8
930 Обновляет dst операцией |= с r << ((bidx ^ 2) * 8)
932 Возвращает dst
```

<a id="sym-703750"></a>

## cv::cuda::device::color_detail::XYZ2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 935 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::XYZ2RGBConvert(const T & src,float * dst)
```

AST · строки 935–940

```
937 Записывает в dst[bidx^2] значение src.x * c_XYZ2sRGB_D65f[0] + src.y * c_XYZ2sRGB_D65f[1] + src.z * c_XYZ2sRGB_D65f[2]
938 Записывает в dst[1] значение src.x * c_XYZ2sRGB_D65f[3] + src.y * c_XYZ2sRGB_D65f[4] + src.z * c_XYZ2sRGB_D65f[5]
939 Записывает в dst[bidx] значение src.x * c_XYZ2sRGB_D65f[6] + src.y * c_XYZ2sRGB_D65f[7] + src.z * c_XYZ2sRGB_D65f[8]
```

<a id="sym-703751"></a>

## cv::cuda::device::color_detail::XYZ2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 945 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::XYZ2RGB::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 945–953

```
947 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
949 Вызывает XYZ2RGBConvert<bidx>(src, &dst.x)
950 Вызывает setAlpha(dst, ColorChannel<T>::max())
952 Возвращает dst
```

<a id="sym-703752"></a>

## cv::cuda::device::color_detail::XYZ2RGB::XYZ2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 954 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::XYZ2RGB::XYZ2RGB()
```

AST · строки 954–954

```
954 Пустое тело функции.
```

<a id="sym-703753"></a>

## cv::cuda::device::color_detail::XYZ2RGB::XYZ2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 955 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::XYZ2RGB::XYZ2RGB(const XYZ2RGB &)
```

AST · строки 955–955

```
955 Пустое тело функции.
```

<a id="sym-703754"></a>

## cv::cuda::device::color_detail::XYZ2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 960 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::XYZ2RGB::operator ()(uint src) const
```

AST · строки 960–963

```
962 Возвращает XYZ2RGBConvert<bidx>(src)
```

<a id="sym-703755"></a>

## cv::cuda::device::color_detail::XYZ2RGB::XYZ2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 964 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::XYZ2RGB::XYZ2RGB()
```

AST · строки 964–964

```
964 Пустое тело функции.
```

<a id="sym-703756"></a>

## cv::cuda::device::color_detail::XYZ2RGB::XYZ2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 965 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::XYZ2RGB::XYZ2RGB(const XYZ2RGB &)
```

AST · строки 965–965

```
965 Пустое тело функции.
```

<a id="sym-703757"></a>

## cv::cuda::device::color_detail::RGB2HSVConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 987 · function

```
__device__ void cv::cuda::device::color_detail::RGB2HSVConvert(const uchar * src,D & dst)
```

AST · строки 987–1014

```
989 Объявляет — const int hsv_shift = 12;
990 Объявляет — const int* hdiv_table = hr == 180 ? c_HsvDivTable180 : c_HsvDivTable256;
992 Объявляет — int b = src[bidx], g = src[1], r = src[bidx^2];
993 Объявляет — int h, s, v = b;
994 Объявляет — int vmin = b, diff;
995 Объявляет — int vr, vg;
997 Записывает в v значение ::max(v, g)
998 Записывает в v значение ::max(v, r)
999 Записывает в vmin значение ::min(vmin, g)
1000 Записывает в vmin значение ::min(vmin, r)
1002 Записывает в diff значение v - vmin
1003 Записывает в vr значение (v == r) * -1
1004 Записывает в vg значение (v == g) * -1
1006 Записывает в s значение (diff * c_HsvDivTable[v] + (1 << (hsv_shift-1))) >> hsv_shift
1007 Записывает в h значение (vr & (g - b)) + (~vr & ((vg & (b - r + 2 * diff)) + ((~vg) & (r - g + 4 * diff))))
1008 Записывает в h значение (h * hdiv_table[diff] + (1 << (hsv_shift-1))) >> hsv_shift
1009 Обновляет h операцией += с (h < 0) * hr
1011 Записывает в dst.x значение saturate_cast<uchar>(h)
1012 Записывает в dst.y значение (uchar)s
1013 Записывает в dst.z значение (uchar)v
```

<a id="sym-703758"></a>

## cv::cuda::device::color_detail::RGB2HSVConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1016 · function

```
__device__ uint cv::cuda::device::color_detail::RGB2HSVConvert(uint src)
```

AST · строки 1016–1050

```
1018 Объявляет — const int hsv_shift = 12;
1019 Объявляет — const int* hdiv_table = hr == 180 ? c_HsvDivTable180 : c_HsvDivTable256;
1021 Объявляет — const int b = 0xff & (src >> (bidx * 8));
1022 Объявляет — const int g = 0xff & (src >> 8);
1023 Объявляет — const int r = 0xff & (src >> ((bidx ^ 2) * 8));
1025 Объявляет — int h, s, v = b;
1026 Объявляет — int vmin = b, diff;
1027 Объявляет — int vr, vg;
1029 Записывает в v значение ::max(v, g)
1030 Записывает в v значение ::max(v, r)
1031 Записывает в vmin значение ::min(vmin, g)
1032 Записывает в vmin значение ::min(vmin, r)
1034 Записывает в diff значение v - vmin
1035 Записывает в vr значение (v == r) * -1
1036 Записывает в vg значение (v == g) * -1
1038 Записывает в s значение (diff * c_HsvDivTable[v] + (1 << (hsv_shift-1))) >> hsv_shift
1039 Записывает в h значение (vr & (g - b)) + (~vr & ((vg & (b - r + 2 * diff)) + ((~vg) & (r - g + 4 * diff))))
1040 Записывает в h значение (h * hdiv_table[diff] + (1 << (hsv_shift-1))) >> hsv_shift
1041 Обновляет h операцией += с (h < 0) * hr
1043 Объявляет — uint dst = 0;
1045 Обновляет dst операцией |= с saturate_cast<uchar>(h)
1046 Обновляет dst операцией |= с (0xffu & s) << 8
1047 Обновляет dst операцией |= с (0xffu & v) << 16
1049 Возвращает dst
```

<a id="sym-703759"></a>

## cv::cuda::device::color_detail::RGB2HSVConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1052 · function

```
__device__ void cv::cuda::device::color_detail::RGB2HSVConvert(const float * src,D & dst)
```

AST · строки 1052–1079

```
1054 Объявляет — const float hscale = hr * (1.f / 360.f);
1056 Объявляет — float b = src[bidx], g = src[1], r = src[bidx^2];
1057 Объявляет — float h, s, v;
1059 Объявляет — float vmin, diff;
1061 Записывает в v значение vmin = r
1062 Записывает в v значение fmax(v, g)
1063 Записывает в v значение fmax(v, b)
1064 Записывает в vmin значение fmin(vmin, g)
1065 Записывает в vmin значение fmin(vmin, b)
1067 Записывает в diff значение v - vmin
1068 Записывает в s значение diff / (float)(::fabs(v) + numeric_limits<float>::epsilon())
1069 Записывает в diff значение (float)(60. / (diff + numeric_limits<float>::epsilon()))
1071 Записывает в h значение (v == r) * (g - b) * diff
1072 Обновляет h операцией += с (v != r && v == g) * ((b - r) * diff + 120.f)
1073 Обновляет h операцией += с (v != r && v != g) * ((r - g) * diff + 240.f)
1074 Обновляет h операцией += с (h < 0) * 360.f
1076 Записывает в dst.x значение h * hscale
1077 Записывает в dst.y значение s
1078 Записывает в dst.z значение v
```

<a id="sym-703760"></a>

## cv::cuda::device::color_detail::RGB2HSV::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1084 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::RGB2HSV::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 1084–1091

```
1086 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
1088 Вызывает RGB2HSVConvert<bidx, hr>(&src.x, dst)
1090 Возвращает dst
```

<a id="sym-703761"></a>

## cv::cuda::device::color_detail::RGB2HSV::RGB2HSV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1092 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2HSV::RGB2HSV()
```

AST · строки 1092–1092

```
1092 Пустое тело функции.
```

<a id="sym-703762"></a>

## cv::cuda::device::color_detail::RGB2HSV::RGB2HSV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1093 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2HSV::RGB2HSV(const RGB2HSV &)
```

AST · строки 1093–1093

```
1093 Пустое тело функции.
```

<a id="sym-703763"></a>

## cv::cuda::device::color_detail::RGB2HSV::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1098 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::RGB2HSV::operator ()(uint src) const
```

AST · строки 1098–1101

```
1100 Возвращает RGB2HSVConvert<bidx, hr>(src)
```

<a id="sym-703764"></a>

## cv::cuda::device::color_detail::RGB2HSV::RGB2HSV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1102 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2HSV::RGB2HSV()
```

AST · строки 1102–1102

```
1102 Пустое тело функции.
```

<a id="sym-703765"></a>

## cv::cuda::device::color_detail::RGB2HSV::RGB2HSV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1103 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2HSV::RGB2HSV(const RGB2HSV &)
```

AST · строки 1103–1103

```
1103 Пустое тело функции.
```

<a id="sym-703766"></a>

## cv::cuda::device::color_detail::HSV2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1145 · function

```
__device__ void cv::cuda::device::color_detail::HSV2RGBConvert(const T & src,float * dst)
```

AST · строки 1145–1184

```
1147 Объявляет — const float hscale = 6.f / hr;
1149 Объявляет — float h = src.x, s = src.y, v = src.z;
1150 Объявляет — float b = v, g = v, r = v;
1152 Если (s != 0)
1154   Обновляет h операцией *= с hscale
1156   Если ( h < 0 )
1157     Тело цикла — do
1157       Обновляет h операцией += с 6
1157     Условие продолжения — ( h < 0 )
1158   Иначе
1158     Если ( h >= 6 )
1159       Тело цикла — do
1159         Обновляет h операцией -= с 6
1159       Условие продолжения — ( h >= 6 )
1161   Объявляет — int sector = __float2int_rd(h);
1162   Обновляет h операцией -= с sector
1164   Если ( (unsigned)sector >= 6u )
1166     Записывает в sector значение 0
1167     Записывает в h значение 0.f
1170   Объявляет — float tab[4];
1171   Записывает в tab[0] значение v
1172   Записывает в tab[1] значение v * (1.f - s)
1173   Записывает в tab[2] значение v * (1.f - s * h)
1174   Записывает в tab[3] значение v * (1.f - s * (1.f - h))
1176   Записывает в b значение tab[c_HsvSectorData[sector][0]]
1177   Записывает в g значение tab[c_HsvSectorData[sector][1]]
1178   Записывает в r значение tab[c_HsvSectorData[sector][2]]
1181 Записывает в dst[bidx] значение b
1182 Записывает в dst[1] значение g
1183 Записывает в dst[bidx^2] значение r
```

<a id="sym-703767"></a>

## cv::cuda::device::color_detail::HSV2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1186 · function

```
__device__ void cv::cuda::device::color_detail::HSV2RGBConvert(const T & src,uchar * dst)
```

AST · строки 1186–1199

```
1188 Объявляет — float3 buf;
1190 Записывает в buf.x значение src.x
1191 Записывает в buf.y значение src.y * (1.f / 255.f)
1192 Записывает в buf.z значение src.z * (1.f / 255.f)
1194 Вызывает HSV2RGBConvert<bidx, HR>(buf, &buf.x)
1196 Записывает в dst[0] значение saturate_cast<uchar>(buf.x * 255.f)
1197 Записывает в dst[1] значение saturate_cast<uchar>(buf.y * 255.f)
1198 Записывает в dst[2] значение saturate_cast<uchar>(buf.z * 255.f)
```

<a id="sym-703768"></a>

## cv::cuda::device::color_detail::HSV2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1201 · function

```
__device__ uint cv::cuda::device::color_detail::HSV2RGBConvert(uint src)
```

AST · строки 1201–1218

```
1203 Объявляет — float3 buf;
1205 Записывает в buf.x значение src & 0xff
1206 Записывает в buf.y значение ((src >> 8) & 0xff) * (1.f/255.f)
1207 Записывает в buf.z значение ((src >> 16) & 0xff) * (1.f/255.f)
1209 Вызывает HSV2RGBConvert<bidx, hr>(buf, &buf.x)
1211 Объявляет — uint dst = 0xffu << 24;
1213 Обновляет dst операцией |= с saturate_cast<uchar>(buf.x * 255.f)
1214 Обновляет dst операцией |= с saturate_cast<uchar>(buf.y * 255.f) << 8
1215 Обновляет dst операцией |= с saturate_cast<uchar>(buf.z * 255.f) << 16
1217 Возвращает dst
```

<a id="sym-703769"></a>

## cv::cuda::device::color_detail::HSV2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1223 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::HSV2RGB::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 1223–1231

```
1225 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
1227 Вызывает HSV2RGBConvert<bidx, hr>(src, &dst.x)
1228 Вызывает setAlpha(dst, ColorChannel<T>::max())
1230 Возвращает dst
```

<a id="sym-703770"></a>

## cv::cuda::device::color_detail::HSV2RGB::HSV2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1232 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::HSV2RGB::HSV2RGB()
```

AST · строки 1232–1232

```
1232 Пустое тело функции.
```

<a id="sym-703771"></a>

## cv::cuda::device::color_detail::HSV2RGB::HSV2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1233 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::HSV2RGB::HSV2RGB(const HSV2RGB &)
```

AST · строки 1233–1233

```
1233 Пустое тело функции.
```

<a id="sym-703772"></a>

## cv::cuda::device::color_detail::HSV2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1238 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::HSV2RGB::operator ()(uint src) const
```

AST · строки 1238–1241

```
1240 Возвращает HSV2RGBConvert<bidx, hr>(src)
```

<a id="sym-703773"></a>

## cv::cuda::device::color_detail::HSV2RGB::HSV2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1242 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::HSV2RGB::HSV2RGB()
```

AST · строки 1242–1242

```
1242 Пустое тело функции.
```

<a id="sym-703774"></a>

## cv::cuda::device::color_detail::HSV2RGB::HSV2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1243 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::HSV2RGB::HSV2RGB(const HSV2RGB &)
```

AST · строки 1243–1243

```
1243 Пустое тело функции.
```

<a id="sym-703775"></a>

## cv::cuda::device::color_detail::RGB2HLSConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1285 · function

```
__device__ void cv::cuda::device::color_detail::RGB2HLSConvert(const float * src,D & dst)
```

AST · строки 1285–1318

```
1287 Объявляет — const float hscale = hr * (1.f / 360.f);
1289 Объявляет — float b = src[bidx], g = src[1], r = src[bidx^2];
1290 Объявляет — float h = 0.f, s = 0.f, l;
1291 Объявляет — float vmin, vmax, diff;
1293 Записывает в vmax значение vmin = r
1294 Записывает в vmax значение fmax(vmax, g)
1295 Записывает в vmax значение fmax(vmax, b)
1296 Записывает в vmin значение fmin(vmin, g)
1297 Записывает в vmin значение fmin(vmin, b)
1299 Записывает в diff значение vmax - vmin
1300 Записывает в l значение (vmax + vmin) * 0.5f
1302 Если (diff > numeric_limits<float>::epsilon())
1304   Записывает в s значение (l < 0.5f) * diff / (vmax + vmin)
1305   Обновляет s операцией += с (l >= 0.5f) * diff / (2.0f - vmax - vmin)
1307   Записывает в diff значение 60.f / diff
1309   Записывает в h значение (vmax == r) * (g - b) * diff
1310   Обновляет h операцией += с (vmax != r && vmax == g) * ((b - r) * diff + 120.f)
1311   Обновляет h операцией += с (vmax != r && vmax != g) * ((r - g) * diff + 240.f)
1312   Обновляет h операцией += с (h < 0.f) * 360.f
1315 Записывает в dst.x значение h * hscale
1316 Записывает в dst.y значение l
1317 Записывает в dst.z значение s
```

<a id="sym-703776"></a>

## cv::cuda::device::color_detail::RGB2HLSConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1320 · function

```
__device__ void cv::cuda::device::color_detail::RGB2HLSConvert(const uchar * src,D & dst)
```

AST · строки 1320–1333

```
1322 Объявляет — float3 buf;
1324 Записывает в buf.x значение src[0] * (1.f / 255.f)
1325 Записывает в buf.y значение src[1] * (1.f / 255.f)
1326 Записывает в buf.z значение src[2] * (1.f / 255.f)
1328 Вызывает RGB2HLSConvert<bidx, hr>(&buf.x, buf)
1330 Записывает в dst.x значение saturate_cast<uchar>(buf.x)
1331 Записывает в dst.y значение saturate_cast<uchar>(buf.y*255.f)
1332 Записывает в dst.z значение saturate_cast<uchar>(buf.z*255.f)
```

<a id="sym-703777"></a>

## cv::cuda::device::color_detail::RGB2HLSConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1335 · function

```
__device__ uint cv::cuda::device::color_detail::RGB2HLSConvert(uint src)
```

AST · строки 1335–1352

```
1337 Объявляет — float3 buf;
1339 Записывает в buf.x значение (0xff & src) * (1.f / 255.f)
1340 Записывает в buf.y значение (0xff & (src >> 8)) * (1.f / 255.f)
1341 Записывает в buf.z значение (0xff & (src >> 16)) * (1.f / 255.f)
1343 Вызывает RGB2HLSConvert<bidx, hr>(&buf.x, buf)
1345 Объявляет — uint dst = 0xffu << 24;
1347 Обновляет dst операцией |= с saturate_cast<uchar>(buf.x)
1348 Обновляет dst операцией |= с saturate_cast<uchar>(buf.y * 255.f) << 8
1349 Обновляет dst операцией |= с saturate_cast<uchar>(buf.z * 255.f) << 16
1351 Возвращает dst
```

<a id="sym-703778"></a>

## cv::cuda::device::color_detail::RGB2HLS::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1357 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::RGB2HLS::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 1357–1364

```
1359 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
1361 Вызывает RGB2HLSConvert<bidx, hr>(&src.x, dst)
1363 Возвращает dst
```

<a id="sym-703779"></a>

## cv::cuda::device::color_detail::RGB2HLS::RGB2HLS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1365 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2HLS::RGB2HLS()
```

AST · строки 1365–1365

```
1365 Пустое тело функции.
```

<a id="sym-703780"></a>

## cv::cuda::device::color_detail::RGB2HLS::RGB2HLS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1366 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2HLS::RGB2HLS(const RGB2HLS &)
```

AST · строки 1366–1366

```
1366 Пустое тело функции.
```

<a id="sym-703781"></a>

## cv::cuda::device::color_detail::RGB2HLS::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1371 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::RGB2HLS::operator ()(uint src) const
```

AST · строки 1371–1374

```
1373 Возвращает RGB2HLSConvert<bidx, hr>(src)
```

<a id="sym-703782"></a>

## cv::cuda::device::color_detail::RGB2HLS::RGB2HLS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1375 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2HLS::RGB2HLS()
```

AST · строки 1375–1375

```
1375 Пустое тело функции.
```

<a id="sym-703783"></a>

## cv::cuda::device::color_detail::RGB2HLS::RGB2HLS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1376 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2HLS::RGB2HLS(const RGB2HLS &)
```

AST · строки 1376–1376

```
1376 Пустое тело функции.
```

<a id="sym-703784"></a>

## cv::cuda::device::color_detail::HLS2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1418 · function

```
__device__ void cv::cuda::device::color_detail::HLS2RGBConvert(const T & src,float * dst)
```

AST · строки 1418–1457

```
1420 Объявляет — const float hscale = 6.0f / hr;
1422 Объявляет — float h = src.x, l = src.y, s = src.z;
1423 Объявляет — float b = l, g = l, r = l;
1425 Если (s != 0)
1427   Объявляет — float p2 = (l <= 0.5f) * l * (1 + s);
1428   Обновляет p2 операцией += с (l > 0.5f) * (l + s - l * s)
1429   Объявляет — float p1 = 2 * l - p2;
1431   Обновляет h операцией *= с hscale
1433   Если ( h < 0 )
1434     Тело цикла — do
1434       Обновляет h операцией += с 6
1434     Условие продолжения — ( h < 0 )
1435   Иначе
1435     Если ( h >= 6 )
1436       Тело цикла — do
1436         Обновляет h операцией -= с 6
1436       Условие продолжения — ( h >= 6 )
1438   Объявляет — int sector;
1439   Записывает в sector значение __float2int_rd(h)
1441   Обновляет h операцией -= с sector
1443   Объявляет — float tab[4];
1444   Записывает в tab[0] значение p2
1445   Записывает в tab[1] значение p1
1446   Записывает в tab[2] значение p1 + (p2 - p1) * (1 - h)
1447   Записывает в tab[3] значение p1 + (p2 - p1) * h
1449   Записывает в b значение tab[c_HlsSectorData[sector][0]]
1450   Записывает в g значение tab[c_HlsSectorData[sector][1]]
1451   Записывает в r значение tab[c_HlsSectorData[sector][2]]
1454 Записывает в dst[bidx] значение b
1455 Записывает в dst[1] значение g
1456 Записывает в dst[bidx^2] значение r
```

<a id="sym-703785"></a>

## cv::cuda::device::color_detail::HLS2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1459 · function

```
__device__ void cv::cuda::device::color_detail::HLS2RGBConvert(const T & src,uchar * dst)
```

AST · строки 1459–1472

```
1461 Объявляет — float3 buf;
1463 Записывает в buf.x значение src.x
1464 Записывает в buf.y значение src.y * (1.f / 255.f)
1465 Записывает в buf.z значение src.z * (1.f / 255.f)
1467 Вызывает HLS2RGBConvert<bidx, hr>(buf, &buf.x)
1469 Записывает в dst[0] значение saturate_cast<uchar>(buf.x * 255.f)
1470 Записывает в dst[1] значение saturate_cast<uchar>(buf.y * 255.f)
1471 Записывает в dst[2] значение saturate_cast<uchar>(buf.z * 255.f)
```

<a id="sym-703786"></a>

## cv::cuda::device::color_detail::HLS2RGBConvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1474 · function

```
__device__ uint cv::cuda::device::color_detail::HLS2RGBConvert(uint src)
```

AST · строки 1474–1491

```
1476 Объявляет — float3 buf;
1478 Записывает в buf.x значение 0xff & src
1479 Записывает в buf.y значение (0xff & (src >> 8)) * (1.f / 255.f)
1480 Записывает в buf.z значение (0xff & (src >> 16)) * (1.f / 255.f)
1482 Вызывает HLS2RGBConvert<bidx, hr>(buf, &buf.x)
1484 Объявляет — uint dst = 0xffu << 24;
1486 Обновляет dst операцией |= с saturate_cast<uchar>(buf.x * 255.f)
1487 Обновляет dst операцией |= с saturate_cast<uchar>(buf.y * 255.f) << 8
1488 Обновляет dst операцией |= с saturate_cast<uchar>(buf.z * 255.f) << 16
1490 Возвращает dst
```

<a id="sym-703787"></a>

## cv::cuda::device::color_detail::HLS2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1496 · function

```
__device__ __forceinline__ typename TypeVec<T,dcn>::vec_type cv::cuda::device::color_detail::HLS2RGB::operator ()(const typename TypeVec<T,scn>::vec_type & src) const
```

Границы Ctags · строки 1496–1504

```
1498 Объявляет — typename TypeVec<T, dcn>::vec_type dst;
1500 Вызывает HLS2RGBConvert<bidx, hr>(src, &dst.x)
1501 Вызывает setAlpha(dst, ColorChannel<T>::max())
1503 Возвращает dst
```

<a id="sym-703788"></a>

## cv::cuda::device::color_detail::HLS2RGB::HLS2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1505 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::HLS2RGB::HLS2RGB()
```

AST · строки 1505–1505

```
1505 Пустое тело функции.
```

<a id="sym-703789"></a>

## cv::cuda::device::color_detail::HLS2RGB::HLS2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1506 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::HLS2RGB::HLS2RGB(const HLS2RGB &)
```

AST · строки 1506–1506

```
1506 Пустое тело функции.
```

<a id="sym-703790"></a>

## cv::cuda::device::color_detail::HLS2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1511 · function

```
__device__ __forceinline__ uint cv::cuda::device::color_detail::HLS2RGB::operator ()(uint src) const
```

AST · строки 1511–1514

```
1513 Возвращает HLS2RGBConvert<bidx, hr>(src)
```

<a id="sym-703791"></a>

## cv::cuda::device::color_detail::HLS2RGB::HLS2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1515 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::HLS2RGB::HLS2RGB()
```

AST · строки 1515–1515

```
1515 Пустое тело функции.
```

<a id="sym-703792"></a>

## cv::cuda::device::color_detail::HLS2RGB::HLS2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1516 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::HLS2RGB::HLS2RGB(const HLS2RGB &)
```

AST · строки 1516–1516

```
1516 Пустое тело функции.
```

<a id="sym-703793"></a>

## cv::cuda::device::color_detail::LabCbrt_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1570 · function

```
__device__ __forceinline__ int cv::cuda::device::color_detail::LabCbrt_b(int i)
```

AST · строки 1570–1574

```
1572 Объявляет — float x = i * (1.f / (255.f * (1 << gamma_shift)));
1573 Возвращает (1 << lab_shift2) * (x < 0.008856f ? x * 7.787f + 0.13793103448275862f : ::cbrtf(x))
```

<a id="sym-703794"></a>

## cv::cuda::device::color_detail::RGB2LabConvert_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1577 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB2LabConvert_b(const T & src,D & dst)
```

AST · строки 1577–1610

```
1579 Объявляет — const int Lscale = (116 * 255 + 50) / 100;
1580 Объявляет — const int Lshift = -((16 * 255 * (1 << lab_shift2) + 50) / 100);
1582 Объявляет — int B = blueIdx == 0 ? src.x : src.z;
1583 Объявляет — int G = src.y;
1584 Объявляет — int R = blueIdx == 0 ? src.z : src.x;
1586 Если (srgb)
1588   Записывает в B значение c_sRGBGammaTab_b[B]
1589   Записывает в G значение c_sRGBGammaTab_b[G]
1590   Записывает в R значение c_sRGBGammaTab_b[R]
1592 Иначе
1594   Обновляет B операцией <<= с 3
1595   Обновляет G операцией <<= с 3
1596   Обновляет R операцией <<= с 3
1599 Объявляет — int fX = LabCbrt_b(CV_DESCALE(B * 778 + G * 1541 + R * 1777, lab_shift));
1600 Объявляет — int fY = LabCbrt_b(CV_DESCALE(B * 296 + G * 2929 + R * 871, lab_shift));
1601 Объявляет — int fZ = LabCbrt_b(CV_DESCALE(B * 3575 + G * 448 + R * 73, lab_shift));
1603 Объявляет — int L = CV_DESCALE(Lscale * fY + Lshift, lab_shift2);
1604 Объявляет — int a = CV_DESCALE(500 * (fX - fY) + 128 * (1 << lab_shift2), lab_shift2);
1605 Объявляет — int b = CV_DESCALE(200 * (fY - fZ) + 128 * (1 << lab_shift2), lab_shift2);
1607 Записывает в dst.x значение saturate_cast<uchar>(L)
1608 Записывает в dst.y значение saturate_cast<uchar>(a)
1609 Записывает в dst.z значение saturate_cast<uchar>(b)
```

<a id="sym-703795"></a>

## cv::cuda::device::color_detail::splineInterpolate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1612 · function

```
__device__ __forceinline__ float cv::cuda::device::color_detail::splineInterpolate(float x,const float * tab,int n)
```

AST · строки 1612–1618

```
1614 Объявляет — int ix = ::min(::max(int(x), 0), n-1);
1615 Обновляет x операцией -= с ix
1616 Обновляет tab операцией += с ix * 4
1617 Возвращает ((tab[3] * x + tab[2]) * x + tab[1]) * x + tab[0]
```

<a id="sym-703796"></a>

## cv::cuda::device::color_detail::RGB2LabConvert_f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1623 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB2LabConvert_f(const T & src,D & dst)
```

AST · строки 1623–1654

```
1625 Объявляет — const float _1_3 = 1.0f / 3.0f;
1626 Объявляет — const float _a = 16.0f / 116.0f;
1628 Объявляет — float B = blueIdx == 0 ? src.x : src.z;
1629 Объявляет — float G = src.y;
1630 Объявляет — float R = blueIdx == 0 ? src.z : src.x;
1632 Если (srgb)
1634   Записывает в B значение splineInterpolate(B * GAMMA_TAB_SIZE, c_sRGBGammaTab, GAMMA_TAB_SIZE)
1635   Записывает в G значение splineInterpolate(G * GAMMA_TAB_SIZE, c_sRGBGammaTab, GAMMA_TAB_SIZE)
1636   Записывает в R значение splineInterpolate(R * GAMMA_TAB_SIZE, c_sRGBGammaTab, GAMMA_TAB_SIZE)
1639 Объявляет — float X = B * 0.189828f + G * 0.376219f + R * 0.433953f;
1640 Объявляет — float Y = B * 0.072169f + G * 0.715160f + R * 0.212671f;
1641 Объявляет — float Z = B * 0.872766f + G * 0.109477f + R * 0.017758f;
1643 Объявляет — float FX = X > 0.008856f ? ::powf(X, _1_3) : (7.787f * X + _a);
1644 Объявляет — float FY = Y > 0.008856f ? ::powf(Y, _1_3) : (7.787f * Y + _a);
1645 Объявляет — float FZ = Z > 0.008856f ? ::powf(Z, _1_3) : (7.787f * Z + _a);
1647 Объявляет — float L = Y > 0.008856f ? (116.f * FY - 16.f) : (903.3f * Y);
1648 Объявляет — float a = 500.f * (FX - FY);
1649 Объявляет — float b = 200.f * (FY - FZ);
1651 Записывает в dst.x значение L
1652 Записывает в dst.y значение a
1653 Записывает в dst.z значение b
```

<a id="sym-703797"></a>

## cv::cuda::device::color_detail::RGB2Lab::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1661 · function

```
__device__ __forceinline__ typename TypeVec<uchar,dcn>::vec_type cv::cuda::device::color_detail::RGB2Lab::operator ()(const typename TypeVec<uchar,scn>::vec_type & src) const
```

Границы Ctags · строки 1661–1668

```
1663 Объявляет — typename TypeVec<uchar, dcn>::vec_type dst;
1665 Вызывает RGB2LabConvert_b<srgb, blueIdx>(src, dst)
1667 Возвращает dst
```

<a id="sym-703798"></a>

## cv::cuda::device::color_detail::RGB2Lab::RGB2Lab

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1669 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Lab::RGB2Lab()
```

AST · строки 1669–1669

```
1669 Пустое тело функции.
```

<a id="sym-703799"></a>

## cv::cuda::device::color_detail::RGB2Lab::RGB2Lab

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1670 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Lab::RGB2Lab(const RGB2Lab &)
```

AST · строки 1670–1670

```
1670 Пустое тело функции.
```

<a id="sym-703800"></a>

## cv::cuda::device::color_detail::RGB2Lab::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1676 · function

```
__device__ __forceinline__ typename TypeVec<float,dcn>::vec_type cv::cuda::device::color_detail::RGB2Lab::operator ()(const typename TypeVec<float,scn>::vec_type & src) const
```

Границы Ctags · строки 1676–1683

```
1678 Объявляет — typename TypeVec<float, dcn>::vec_type dst;
1680 Вызывает RGB2LabConvert_f<srgb, blueIdx>(src, dst)
1682 Возвращает dst
```

<a id="sym-703801"></a>

## cv::cuda::device::color_detail::RGB2Lab::RGB2Lab

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1684 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Lab::RGB2Lab()
```

AST · строки 1684–1684

```
1684 Пустое тело функции.
```

<a id="sym-703802"></a>

## cv::cuda::device::color_detail::RGB2Lab::RGB2Lab

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1685 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Lab::RGB2Lab(const RGB2Lab &)
```

AST · строки 1685–1685

```
1685 Пустое тело функции.
```

<a id="sym-703803"></a>

## cv::cuda::device::color_detail::Lab2RGBConvert_f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1704 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::Lab2RGBConvert_f(const T & src,D & dst)
```

AST · строки 1704–1750

```
1706 Объявляет — const float lThresh = 0.008856f * 903.3f;
1707 Объявляет — const float fThresh = 7.787f * 0.008856f + 16.0f / 116.0f;
1709 Объявляет — float Y, fy;
1711 Если (src.x <= lThresh)
1713   Записывает в Y значение src.x / 903.3f
1714   Записывает в fy значение 7.787f * Y + 16.0f / 116.0f
1716 Иначе
1718   Записывает в fy значение (src.x + 16.0f) / 116.0f
1719   Записывает в Y значение fy * fy * fy
1722 Объявляет — float X = src.y / 500.0f + fy;
1723 Объявляет — float Z = fy - src.z / 200.0f;
1725 Если (X <= fThresh)
1726   Записывает в X значение (X - 16.0f / 116.0f) / 7.787f
1727 Иначе
1728   Записывает в X значение X * X * X
1730 Если (Z <= fThresh)
1731   Записывает в Z значение (Z - 16.0f / 116.0f) / 7.787f
1732 Иначе
1733   Записывает в Z значение Z * Z * Z
1735 Объявляет — float B = 0.052891f * X - 0.204043f * Y + 1.151152f * Z;
1736 Объявляет — float G = -0.921235f * X + 1.875991f * Y + 0.045244f * Z;
1737 Объявляет — float R = 3.079933f * X - 1.537150f * Y - 0.542782f * Z;
1739 Если (srgb)
1741   Записывает в B значение splineInterpolate(B * GAMMA_TAB_SIZE, c_sRGBInvGammaTab, GAMMA_TAB_SIZE)
1742   Записывает в G значение splineInterpolate(G * GAMMA_TAB_SIZE, c_sRGBInvGammaTab, GAMMA_TAB_SIZE)
1743   Записывает в R значение splineInterpolate(R * GAMMA_TAB_SIZE, c_sRGBInvGammaTab, GAMMA_TAB_SIZE)
1746 Записывает в dst.x значение blueIdx == 0 ? B : R
1747 Записывает в dst.y значение G
1748 Записывает в dst.z значение blueIdx == 0 ? R : B
1749 Вызывает setAlpha(dst, ColorChannel<float>::max())
```

<a id="sym-703804"></a>

## cv::cuda::device::color_detail::Lab2RGBConvert_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1753 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::Lab2RGBConvert_b(const T & src,D & dst)
```

AST · строки 1753–1767

```
1755 Объявляет — float3 srcf, dstf;
1757 Записывает в srcf.x значение src.x * (100.f / 255.f)
1758 Записывает в srcf.y значение src.y - 128
1759 Записывает в srcf.z значение src.z - 128
1761 Вызывает Lab2RGBConvert_f<srgb, blueIdx>(srcf, dstf)
1763 Записывает в dst.x значение saturate_cast<uchar>(dstf.x * 255.f)
1764 Записывает в dst.y значение saturate_cast<uchar>(dstf.y * 255.f)
1765 Записывает в dst.z значение saturate_cast<uchar>(dstf.z * 255.f)
1766 Вызывает setAlpha(dst, ColorChannel<uchar>::max())
```

<a id="sym-703805"></a>

## cv::cuda::device::color_detail::Lab2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1774 · function

```
__device__ __forceinline__ typename TypeVec<uchar,dcn>::vec_type cv::cuda::device::color_detail::Lab2RGB::operator ()(const typename TypeVec<uchar,scn>::vec_type & src) const
```

Границы Ctags · строки 1774–1781

```
1776 Объявляет — typename TypeVec<uchar, dcn>::vec_type dst;
1778 Вызывает Lab2RGBConvert_b<srgb, blueIdx>(src, dst)
1780 Возвращает dst
```

<a id="sym-703806"></a>

## cv::cuda::device::color_detail::Lab2RGB::Lab2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1782 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Lab2RGB::Lab2RGB()
```

AST · строки 1782–1782

```
1782 Пустое тело функции.
```

<a id="sym-703807"></a>

## cv::cuda::device::color_detail::Lab2RGB::Lab2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1783 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Lab2RGB::Lab2RGB(const Lab2RGB &)
```

AST · строки 1783–1783

```
1783 Пустое тело функции.
```

<a id="sym-703808"></a>

## cv::cuda::device::color_detail::Lab2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1789 · function

```
__device__ __forceinline__ typename TypeVec<float,dcn>::vec_type cv::cuda::device::color_detail::Lab2RGB::operator ()(const typename TypeVec<float,scn>::vec_type & src) const
```

Границы Ctags · строки 1789–1796

```
1791 Объявляет — typename TypeVec<float, dcn>::vec_type dst;
1793 Вызывает Lab2RGBConvert_f<srgb, blueIdx>(src, dst)
1795 Возвращает dst
```

<a id="sym-703809"></a>

## cv::cuda::device::color_detail::Lab2RGB::Lab2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1797 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Lab2RGB::Lab2RGB()
```

AST · строки 1797–1797

```
1797 Пустое тело функции.
```

<a id="sym-703810"></a>

## cv::cuda::device::color_detail::Lab2RGB::Lab2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1798 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Lab2RGB::Lab2RGB(const Lab2RGB &)
```

AST · строки 1798–1798

```
1798 Пустое тело функции.
```

<a id="sym-703811"></a>

## cv::cuda::device::color_detail::RGB2LuvConvert_f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1819 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB2LuvConvert_f(const T & src,D & dst)
```

AST · строки 1819–1850

```
1821 Объявляет — const float _d = 1.f / (0.950456f + 15 + 1.088754f * 3);
1822 Объявляет — const float _un = 13 * (4 * 0.950456f * _d);
1823 Объявляет — const float _vn = 13 * (9 * _d);
1825 Объявляет — float B = blueIdx == 0 ? src.x : src.z;
1826 Объявляет — float G = src.y;
1827 Объявляет — float R = blueIdx == 0 ? src.z : src.x;
1829 Если (srgb)
1831   Записывает в B значение splineInterpolate(B * GAMMA_TAB_SIZE, c_sRGBGammaTab, GAMMA_TAB_SIZE)
1832   Записывает в G значение splineInterpolate(G * GAMMA_TAB_SIZE, c_sRGBGammaTab, GAMMA_TAB_SIZE)
1833   Записывает в R значение splineInterpolate(R * GAMMA_TAB_SIZE, c_sRGBGammaTab, GAMMA_TAB_SIZE)
1836 Объявляет — float X = R * 0.412453f + G * 0.357580f + B * 0.180423f;
1837 Объявляет — float Y = R * 0.212671f + G * 0.715160f + B * 0.072169f;
1838 Объявляет — float Z = R * 0.019334f + G * 0.119193f + B * 0.950227f;
1840 Объявляет — float L = splineInterpolate(Y * (LAB_CBRT_TAB_SIZE / 1.5f), c_LabCbrtTab, LAB_CBRT_TAB_SIZE);
1841 Записывает в L значение 116.f * L - 16.f
1843 Объявляет — const float d = (4 * 13) / ::fmaxf(X + 15 * Y + 3 * Z, numeric_limits<float>::epsilon());
1844 Объявляет — float u = L * (X * d - _un);
1845 Объявляет — float v = L * ((9 * 0.25f) * Y * d - _vn);
1847 Записывает в dst.x значение L
1848 Записывает в dst.y значение u
1849 Записывает в dst.z значение v
```

<a id="sym-703812"></a>

## cv::cuda::device::color_detail::RGB2LuvConvert_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1853 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::RGB2LuvConvert_b(const T & src,D & dst)
```

AST · строки 1853–1866

```
1855 Объявляет — float3 srcf, dstf;
1857 Записывает в srcf.x значение src.x * (1.f / 255.f)
1858 Записывает в srcf.y значение src.y * (1.f / 255.f)
1859 Записывает в srcf.z значение src.z * (1.f / 255.f)
1861 Вызывает RGB2LuvConvert_f<srgb, blueIdx>(srcf, dstf)
1863 Записывает в dst.x значение saturate_cast<uchar>(dstf.x * 2.55f)
1864 Записывает в dst.y значение saturate_cast<uchar>(dstf.y * 0.72033898305084743f + 96.525423728813564f)
1865 Записывает в dst.z значение saturate_cast<uchar>(dstf.z * 0.9732824427480916f + 136.259541984732824f)
```

<a id="sym-703813"></a>

## cv::cuda::device::color_detail::RGB2Luv::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1873 · function

```
__device__ __forceinline__ typename TypeVec<uchar,dcn>::vec_type cv::cuda::device::color_detail::RGB2Luv::operator ()(const typename TypeVec<uchar,scn>::vec_type & src) const
```

Границы Ctags · строки 1873–1880

```
1875 Объявляет — typename TypeVec<uchar, dcn>::vec_type dst;
1877 Вызывает RGB2LuvConvert_b<srgb, blueIdx>(src, dst)
1879 Возвращает dst
```

<a id="sym-703814"></a>

## cv::cuda::device::color_detail::RGB2Luv::RGB2Luv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1881 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Luv::RGB2Luv()
```

AST · строки 1881–1881

```
1881 Пустое тело функции.
```

<a id="sym-703815"></a>

## cv::cuda::device::color_detail::RGB2Luv::RGB2Luv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1882 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Luv::RGB2Luv(const RGB2Luv &)
```

AST · строки 1882–1882

```
1882 Пустое тело функции.
```

<a id="sym-703816"></a>

## cv::cuda::device::color_detail::RGB2Luv::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1888 · function

```
__device__ __forceinline__ typename TypeVec<float,dcn>::vec_type cv::cuda::device::color_detail::RGB2Luv::operator ()(const typename TypeVec<float,scn>::vec_type & src) const
```

Границы Ctags · строки 1888–1895

```
1890 Объявляет — typename TypeVec<float, dcn>::vec_type dst;
1892 Вызывает RGB2LuvConvert_f<srgb, blueIdx>(src, dst)
1894 Возвращает dst
```

<a id="sym-703817"></a>

## cv::cuda::device::color_detail::RGB2Luv::RGB2Luv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1896 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Luv::RGB2Luv()
```

AST · строки 1896–1896

```
1896 Пустое тело функции.
```

<a id="sym-703818"></a>

## cv::cuda::device::color_detail::RGB2Luv::RGB2Luv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1897 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::RGB2Luv::RGB2Luv(const RGB2Luv &)
```

AST · строки 1897–1897

```
1897 Пустое тело функции.
```

<a id="sym-703819"></a>

## cv::cuda::device::color_detail::Luv2RGBConvert_f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1914 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::Luv2RGBConvert_f(const T & src,D & dst)
```

AST · строки 1914–1950

```
1916 Объявляет — const float _d = 1.f / (0.950456f + 15 + 1.088754f * 3);
1917 Объявляет — const float _un = 4 * 0.950456f * _d;
1918 Объявляет — const float _vn = 9 * _d;
1920 Объявляет — float L = src.x;
1921 Объявляет — float u = src.y;
1922 Объявляет — float v = src.z;
1924 Объявляет — float Y = (L + 16.f) * (1.f / 116.f);
1925 Записывает в Y значение Y * Y * Y
1927 Объявляет — float d = (1.f / 13.f) / L;
1928 Записывает в u значение u * d + _un
1929 Записывает в v значение v * d + _vn
1931 Объявляет — float iv = 1.f / v;
1932 Объявляет — float X = 2.25f * u * Y * iv;
1933 Объявляет — float Z = (12 - 3 * u - 20 * v) * Y * 0.25f * iv;
1935 Объявляет — float B = 0.055648f * X - 0.204043f * Y + 1.057311f * Z;
1936 Объявляет — float G = -0.969256f * X + 1.875991f * Y + 0.041556f * Z;
1937 Объявляет — float R = 3.240479f * X - 1.537150f * Y - 0.498535f * Z;
1939 Если (srgb)
1941   Записывает в B значение splineInterpolate(B * GAMMA_TAB_SIZE, c_sRGBInvGammaTab, GAMMA_TAB_SIZE)
1942   Записывает в G значение splineInterpolate(G * GAMMA_TAB_SIZE, c_sRGBInvGammaTab, GAMMA_TAB_SIZE)
1943   Записывает в R значение splineInterpolate(R * GAMMA_TAB_SIZE, c_sRGBInvGammaTab, GAMMA_TAB_SIZE)
1946 Записывает в dst.x значение blueIdx == 0 ? B : R
1947 Записывает в dst.y значение G
1948 Записывает в dst.z значение blueIdx == 0 ? R : B
1949 Вызывает setAlpha(dst, ColorChannel<float>::max())
```

<a id="sym-703820"></a>

## cv::cuda::device::color_detail::Luv2RGBConvert_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1953 · function

```
__device__ __forceinline__ void cv::cuda::device::color_detail::Luv2RGBConvert_b(const T & src,D & dst)
```

AST · строки 1953–1967

```
1955 Объявляет — float3 srcf, dstf;
1957 Записывает в srcf.x значение src.x * (100.f / 255.f)
1958 Записывает в srcf.y значение src.y * 1.388235294117647f - 134.f
1959 Записывает в srcf.z значение src.z * 1.027450980392157f - 140.f
1961 Вызывает Luv2RGBConvert_f<srgb, blueIdx>(srcf, dstf)
1963 Записывает в dst.x значение saturate_cast<uchar>(dstf.x * 255.f)
1964 Записывает в dst.y значение saturate_cast<uchar>(dstf.y * 255.f)
1965 Записывает в dst.z значение saturate_cast<uchar>(dstf.z * 255.f)
1966 Вызывает setAlpha(dst, ColorChannel<uchar>::max())
```

<a id="sym-703821"></a>

## cv::cuda::device::color_detail::Luv2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1974 · function

```
__device__ __forceinline__ typename TypeVec<uchar,dcn>::vec_type cv::cuda::device::color_detail::Luv2RGB::operator ()(const typename TypeVec<uchar,scn>::vec_type & src) const
```

Границы Ctags · строки 1974–1981

```
1976 Объявляет — typename TypeVec<uchar, dcn>::vec_type dst;
1978 Вызывает Luv2RGBConvert_b<srgb, blueIdx>(src, dst)
1980 Возвращает dst
```

<a id="sym-703822"></a>

## cv::cuda::device::color_detail::Luv2RGB::Luv2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1982 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Luv2RGB::Luv2RGB()
```

AST · строки 1982–1982

```
1982 Пустое тело функции.
```

<a id="sym-703823"></a>

## cv::cuda::device::color_detail::Luv2RGB::Luv2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1983 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Luv2RGB::Luv2RGB(const Luv2RGB &)
```

AST · строки 1983–1983

```
1983 Пустое тело функции.
```

<a id="sym-703824"></a>

## cv::cuda::device::color_detail::Luv2RGB::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1989 · function

```
__device__ __forceinline__ typename TypeVec<float,dcn>::vec_type cv::cuda::device::color_detail::Luv2RGB::operator ()(const typename TypeVec<float,scn>::vec_type & src) const
```

Границы Ctags · строки 1989–1996

```
1991 Объявляет — typename TypeVec<float, dcn>::vec_type dst;
1993 Вызывает Luv2RGBConvert_f<srgb, blueIdx>(src, dst)
1995 Возвращает dst
```

<a id="sym-703825"></a>

## cv::cuda::device::color_detail::Luv2RGB::Luv2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1997 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Luv2RGB::Luv2RGB()
```

AST · строки 1997–1997

```
1997 Пустое тело функции.
```

<a id="sym-703826"></a>

## cv::cuda::device::color_detail::Luv2RGB::Luv2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/color_detail.hpp, строка 1998 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::color_detail::Luv2RGB::Luv2RGB(const Luv2RGB &)
```

AST · строки 1998–1998

```
1998 Пустое тело функции.
```

<a id="sym-703827"></a>

## cv::cuda::device::reduce_detail::For::loadToSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 74 · function

```
__device__ void cv::cuda::device::reduce_detail::For::loadToSmem(const PointerTuple & smem,const ValTuple & val,unsigned int tid)
```

AST · строки 74–79

```
76 Записывает в thrust::get<I>(smem)[tid] значение thrust::get<I>(val)
78 Вызывает For<I + 1, N>::loadToSmem(smem, val, tid)
```

<a id="sym-703828"></a>

## cv::cuda::device::reduce_detail::For::loadFromSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 81 · function

```
__device__ void cv::cuda::device::reduce_detail::For::loadFromSmem(const PointerTuple & smem,const ValTuple & val,unsigned int tid)
```

AST · строки 81–86

```
83 Записывает в thrust::get<I>(val) значение thrust::get<I>(smem)[tid]
85 Вызывает For<I + 1, N>::loadFromSmem(smem, val, tid)
```

<a id="sym-703829"></a>

## cv::cuda::device::reduce_detail::For::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 89 · function

```
__device__ void cv::cuda::device::reduce_detail::For::merge(const PointerTuple & smem,const ValTuple & val,unsigned int tid,unsigned int delta,const OpTuple & op)
```

AST · строки 89–95

```
91 Объявляет — typename GetType<typename thrust::tuple_element<I, PointerTuple>::type>::type reg = thrust::get<I>(smem)[tid + delta];
92 Записывает в thrust::get<I>(smem)[tid] значение thrust::get<I>(val) = thrust::get<I>(op)(thrust::get<I>(val), reg)
94 Вызывает For<I + 1, N>::merge(smem, val, tid, delta, op)
```

<a id="sym-703830"></a>

## cv::cuda::device::reduce_detail::For::mergeShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 97 · function

```
__device__ void cv::cuda::device::reduce_detail::For::mergeShfl(const ValTuple & val,unsigned int delta,unsigned int width,const OpTuple & op)
```

AST · строки 97–103

```
99 Объявляет — typename GetType<typename thrust::tuple_element<I, ValTuple>::type>::type reg = shfl_down(thrust::get<I>(val), delta, width);
100 Записывает в thrust::get<I>(val) значение thrust::get<I>(op)(thrust::get<I>(val), reg)
102 Вызывает For<I + 1, N>::mergeShfl(val, delta, width, op)
```

<a id="sym-703831"></a>

## cv::cuda::device::reduce_detail::For::loadToSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 109 · function

```
__device__ void cv::cuda::device::reduce_detail::For::loadToSmem(const PointerTuple &,const ValTuple &,unsigned int)
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-703832"></a>

## cv::cuda::device::reduce_detail::For::loadFromSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 113 · function

```
__device__ void cv::cuda::device::reduce_detail::For::loadFromSmem(const PointerTuple &,const ValTuple &,unsigned int)
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-703833"></a>

## cv::cuda::device::reduce_detail::For::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 118 · function

```
__device__ void cv::cuda::device::reduce_detail::For::merge(const PointerTuple &,const ValTuple &,unsigned int,unsigned int,const OpTuple &)
```

AST · строки 118–120

```
119 Пустое тело функции.
```

<a id="sym-703834"></a>

## cv::cuda::device::reduce_detail::For::mergeShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 122 · function

```
__device__ void cv::cuda::device::reduce_detail::For::mergeShfl(const ValTuple &,unsigned int,unsigned int,const OpTuple &)
```

AST · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-703835"></a>

## cv::cuda::device::reduce_detail::loadToSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 128 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_detail::loadToSmem(volatile T * smem,T & val,unsigned int tid)
```

AST · строки 128–131

```
130 Записывает в smem[tid] значение val
```

<a id="sym-703836"></a>

## cv::cuda::device::reduce_detail::loadFromSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 133 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_detail::loadFromSmem(volatile T * smem,T & val,unsigned int tid)
```

AST · строки 133–136

```
135 Записывает в val значение smem[tid]
```

<a id="sym-703837"></a>

## cv::cuda::device::reduce_detail::loadToSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 139 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_detail::loadToSmem(const thrust::tuple<P0,P1,P2,P3,P4,P5,P6,P7,P8,P9> & smem,const thrust::tuple<R0,R1,R2,R3,R4,R5,R6,R7,R8,R9> & val,unsigned int tid)
```

AST · строки 139–144

```
143 Вызывает For<0, thrust::tuple_size<thrust::tuple<P0, P1, P2, P3, P4, P5, P6, P7, P8, P9> >::value>::loadToSmem(smem, val, tid)
```

<a id="sym-703838"></a>

## cv::cuda::device::reduce_detail::loadFromSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 147 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_detail::loadFromSmem(const thrust::tuple<P0,P1,P2,P3,P4,P5,P6,P7,P8,P9> & smem,const thrust::tuple<R0,R1,R2,R3,R4,R5,R6,R7,R8,R9> & val,unsigned int tid)
```

AST · строки 147–152

```
151 Вызывает For<0, thrust::tuple_size<thrust::tuple<P0, P1, P2, P3, P4, P5, P6, P7, P8, P9> >::value>::loadFromSmem(smem, val, tid)
```

<a id="sym-703839"></a>

## cv::cuda::device::reduce_detail::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 155 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_detail::merge(volatile T * smem,T & val,unsigned int tid,unsigned int delta,const Op & op)
```

AST · строки 155–159

```
157 Объявляет — T reg = smem[tid + delta];
158 Записывает в smem[tid] значение val = op(val, reg)
```

<a id="sym-703840"></a>

## cv::cuda::device::reduce_detail::mergeShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 161 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_detail::mergeShfl(T & val,unsigned int delta,unsigned int width,const Op & op)
```

AST · строки 161–165

```
163 Объявляет — T reg = shfl_down(val, delta, width);
164 Записывает в val значение op(val, reg)
```

<a id="sym-703841"></a>

## cv::cuda::device::reduce_detail::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 169 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_detail::merge(const thrust::tuple<P0,P1,P2,P3,P4,P5,P6,P7,P8,P9> & smem,const thrust::tuple<R0,R1,R2,R3,R4,R5,R6,R7,R8,R9> & val,unsigned int tid,unsigned int delta,const thrust::tuple<Op0,Op1,Op2,Op3,Op4,Op5,Op6,Op7,Op8,Op9> & op)
```

AST · строки 169–176

```
175 Вызывает For<0, thrust::tuple_size<thrust::tuple<P0, P1, P2, P3, P4, P5, P6, P7, P8, P9> >::value>::merge(smem, val, tid, delta, op)
```

<a id="sym-703842"></a>

## cv::cuda::device::reduce_detail::mergeShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 179 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_detail::mergeShfl(const thrust::tuple<R0,R1,R2,R3,R4,R5,R6,R7,R8,R9> & val,unsigned int delta,unsigned int width,const thrust::tuple<Op0,Op1,Op2,Op3,Op4,Op5,Op6,Op7,Op8,Op9> & op)
```

AST · строки 179–185

```
184 Вызывает For<0, thrust::tuple_size<thrust::tuple<R0, R1, R2, R3, R4, R5, R6, R7, R8, R9> >::value>::mergeShfl(val, delta, width, op)
```

<a id="sym-703843"></a>

## cv::cuda::device::reduce_detail::Generic::reduce

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 190 · function

```
__device__ void cv::cuda::device::reduce_detail::Generic::reduce(Pointer smem,Reference val,unsigned int tid,Op op)
```

AST · строки 190–245

```
192 Вызывает loadToSmem(smem, val, tid)
193 Если (N >= 32)
194   Вызывает __syncthreads()
196 Если (N >= 2048)
198   Если (tid < 1024)
199     Вызывает merge(smem, val, tid, 1024, op)
201   Вызывает __syncthreads()
203 Если (N >= 1024)
205   Если (tid < 512)
206     Вызывает merge(smem, val, tid, 512, op)
208   Вызывает __syncthreads()
210 Если (N >= 512)
212   Если (tid < 256)
213     Вызывает merge(smem, val, tid, 256, op)
215   Вызывает __syncthreads()
217 Если (N >= 256)
219   Если (tid < 128)
220     Вызывает merge(smem, val, tid, 128, op)
222   Вызывает __syncthreads()
224 Если (N >= 128)
226   Если (tid < 64)
227     Вызывает merge(smem, val, tid, 64, op)
229   Вызывает __syncthreads()
231 Если (N >= 64)
233   Если (tid < 32)
234     Вызывает merge(smem, val, tid, 32, op)
237 Если (tid < 16)
239   Вызывает merge(smem, val, tid, 16, op)
240   Вызывает merge(smem, val, tid, 8, op)
241   Вызывает merge(smem, val, tid, 4, op)
242   Вызывает merge(smem, val, tid, 2, op)
243   Вызывает merge(smem, val, tid, 1, op)
```

<a id="sym-703844"></a>

## cv::cuda::device::reduce_detail::Unroll::loopShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 251 · function

```
__device__ void cv::cuda::device::reduce_detail::Unroll::loopShfl(Reference val,Op op,unsigned int N)
```

AST · строки 251–255

```
253 Вызывает mergeShfl(val, I, N, op)
254 Вызывает Unroll<I / 2, Pointer, Reference, Op>::loopShfl(val, op, N)
```

<a id="sym-703845"></a>

## cv::cuda::device::reduce_detail::Unroll::loop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 256 · function

```
__device__ void cv::cuda::device::reduce_detail::Unroll::loop(Pointer smem,Reference val,unsigned int tid,Op op)
```

AST · строки 256–260

```
258 Вызывает merge(smem, val, tid, I, op)
259 Вызывает Unroll<I / 2, Pointer, Reference, Op>::loop(smem, val, tid, op)
```

<a id="sym-703846"></a>

## cv::cuda::device::reduce_detail::Unroll::loopShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 265 · function

```
__device__ void cv::cuda::device::reduce_detail::Unroll::loopShfl(Reference,Op,unsigned int)
```

AST · строки 265–267

```
266 Пустое тело функции.
```

<a id="sym-703847"></a>

## cv::cuda::device::reduce_detail::Unroll::loop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 268 · function

```
__device__ void cv::cuda::device::reduce_detail::Unroll::loop(Pointer,Reference,unsigned int,Op)
```

AST · строки 268–270

```
269 Пустое тело функции.
```

<a id="sym-703848"></a>

## cv::cuda::device::reduce_detail::WarpOptimized::reduce

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 276 · function

```
__device__ void cv::cuda::device::reduce_detail::WarpOptimized::reduce(Pointer smem,Reference val,unsigned int tid,Op op)
```

AST · строки 276–289

```
278 Ветка препроцессора — #if defined __CUDA_ARCH__ && __CUDA_ARCH__ >= 300
279   Вызывает CV_UNUSED(smem)
280   Вызывает CV_UNUSED(tid)
282   Вызывает Unroll<N / 2, Pointer, Reference, Op>::loopShfl(val, op, N)
283   Ветка препроцессора — #else
284     Вызывает loadToSmem(smem, val, tid)
286     Если (tid < N / 2)
287       Вызывает Unroll<N / 2, Pointer, Reference, Op>::loop(smem, val, tid, op)
```

<a id="sym-703849"></a>

## cv::cuda::device::reduce_detail::GenericOptimized32::reduce

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce.hpp, строка 297 · function

```
__device__ void cv::cuda::device::reduce_detail::GenericOptimized32::reduce(Pointer smem,Reference val,unsigned int tid,Op op)
```

AST · строки 297–330

```
299 Объявляет — const unsigned int laneId = Warp::laneId();
301 Ветка препроцессора — #if defined __CUDA_ARCH__ && __CUDA_ARCH__ >= 300
302   Вызывает Unroll<16, Pointer, Reference, Op>::loopShfl(val, op, warpSize)
304   Если (laneId == 0)
305     Вызывает loadToSmem(smem, val, tid / 32)
306   Ветка препроцессора — #else
307     Вызывает loadToSmem(smem, val, tid)
309     Если (laneId < 16)
310       Вызывает Unroll<16, Pointer, Reference, Op>::loop(smem, val, tid, op)
312     Вызывает __syncthreads()
314     Если (laneId == 0)
315       Вызывает loadToSmem(smem, val, tid / 32)
318 Вызывает __syncthreads()
320 Вызывает loadFromSmem(smem, val, tid)
322 Если (tid < 32)
324   Ветка препроцессора — #if defined __CUDA_ARCH__ && __CUDA_ARCH__ >= 300
325     Вызывает Unroll<M / 2, Pointer, Reference, Op>::loopShfl(val, op, M)
326     Ветка препроцессора — #else
327       Вызывает Unroll<M / 2, Pointer, Reference, Op>::loop(smem, val, tid, op)
```

<a id="sym-703850"></a>

## cv::cuda::device::reduce_key_val_detail::For::loadToSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 74 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::loadToSmem(const PointerTuple & smem,const ReferenceTuple & data,unsigned int tid)
```

AST · строки 74–79

```
76 Записывает в thrust::get<I>(smem)[tid] значение thrust::get<I>(data)
78 Вызывает For<I + 1, N>::loadToSmem(smem, data, tid)
```

<a id="sym-703851"></a>

## cv::cuda::device::reduce_key_val_detail::For::loadFromSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 81 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::loadFromSmem(const PointerTuple & smem,const ReferenceTuple & data,unsigned int tid)
```

AST · строки 81–86

```
83 Записывает в thrust::get<I>(data) значение thrust::get<I>(smem)[tid]
85 Вызывает For<I + 1, N>::loadFromSmem(smem, data, tid)
```

<a id="sym-703852"></a>

## cv::cuda::device::reduce_key_val_detail::For::copyShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 89 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::copyShfl(const ReferenceTuple & val,unsigned int delta,int width)
```

AST · строки 89–94

```
91 Записывает в thrust::get<I>(val) значение shfl_down(thrust::get<I>(val), delta, width)
93 Вызывает For<I + 1, N>::copyShfl(val, delta, width)
```

<a id="sym-703853"></a>

## cv::cuda::device::reduce_key_val_detail::For::copy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 96 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::copy(const PointerTuple & svals,const ReferenceTuple & val,unsigned int tid,unsigned int delta)
```

AST · строки 96–101

```
98 Записывает в thrust::get<I>(svals)[tid] значение thrust::get<I>(val) = thrust::get<I>(svals)[tid + delta]
100 Вызывает For<I + 1, N>::copy(svals, val, tid, delta)
```

<a id="sym-703854"></a>

## cv::cuda::device::reduce_key_val_detail::For::mergeShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 104 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::mergeShfl(const KeyReferenceTuple & key,const ValReferenceTuple & val,const CmpTuple & cmp,unsigned int delta,int width)
```

AST · строки 104–115

```
106 Объявляет — typename GetType<typename thrust::tuple_element<I, KeyReferenceTuple>::type>::type reg = shfl_down(thrust::get<I>(key), delta, width);
108 Если (thrust::get<I>(cmp)(reg, thrust::get<I>(key)))
110   Записывает в thrust::get<I>(key) значение reg
111   Записывает в thrust::get<I>(val) значение shfl_down(thrust::get<I>(val), delta, width)
114 Вызывает For<I + 1, N>::mergeShfl(key, val, cmp, delta, width)
```

<a id="sym-703855"></a>

## cv::cuda::device::reduce_key_val_detail::For::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 117 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::merge(const KeyPointerTuple & skeys,const KeyReferenceTuple & key,const ValPointerTuple & svals,const ValReferenceTuple & val,const CmpTuple & cmp,unsigned int tid,unsigned int delta)
```

AST · строки 117–131

```
122 Объявляет — typename GetType<typename thrust::tuple_element<I, KeyPointerTuple>::type>::type reg = thrust::get<I>(skeys)[tid + delta];
124 Если (thrust::get<I>(cmp)(reg, thrust::get<I>(key)))
126   Записывает в thrust::get<I>(skeys)[tid] значение thrust::get<I>(key) = reg
127   Записывает в thrust::get<I>(svals)[tid] значение thrust::get<I>(val) = thrust::get<I>(svals)[tid + delta]
130 Вызывает For<I + 1, N>::merge(skeys, key, svals, val, cmp, tid, delta)
```

<a id="sym-703856"></a>

## cv::cuda::device::reduce_key_val_detail::For::loadToSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 137 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::loadToSmem(const PointerTuple &,const ReferenceTuple &,unsigned int)
```

AST · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-703857"></a>

## cv::cuda::device::reduce_key_val_detail::For::loadFromSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 141 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::loadFromSmem(const PointerTuple &,const ReferenceTuple &,unsigned int)
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-703858"></a>

## cv::cuda::device::reduce_key_val_detail::For::copyShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 146 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::copyShfl(const ReferenceTuple &,unsigned int,int)
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-703859"></a>

## cv::cuda::device::reduce_key_val_detail::For::copy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 150 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::copy(const PointerTuple &,const ReferenceTuple &,unsigned int,unsigned int)
```

AST · строки 150–152

```
151 Пустое тело функции.
```

<a id="sym-703860"></a>

## cv::cuda::device::reduce_key_val_detail::For::mergeShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 155 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::mergeShfl(const KeyReferenceTuple &,const ValReferenceTuple &,const CmpTuple &,unsigned int,int)
```

AST · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-703861"></a>

## cv::cuda::device::reduce_key_val_detail::For::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 159 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::For::merge(const KeyPointerTuple &,const KeyReferenceTuple &,const ValPointerTuple &,const ValReferenceTuple &,const CmpTuple &,unsigned int,unsigned int)
```

AST · строки 159–164

```
163 Пустое тело функции.
```

<a id="sym-703862"></a>

## cv::cuda::device::reduce_key_val_detail::loadToSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 171 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::loadToSmem(volatile T * smem,T & data,unsigned int tid)
```

AST · строки 171–174

```
173 Записывает в smem[tid] значение data
```

<a id="sym-703863"></a>

## cv::cuda::device::reduce_key_val_detail::loadFromSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 176 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::loadFromSmem(volatile T * smem,T & data,unsigned int tid)
```

AST · строки 176–179

```
178 Записывает в data значение smem[tid]
```

<a id="sym-703864"></a>

## cv::cuda::device::reduce_key_val_detail::loadToSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 182 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::loadToSmem(const thrust::tuple<VP0,VP1,VP2,VP3,VP4,VP5,VP6,VP7,VP8,VP9> & smem,const thrust::tuple<VR0,VR1,VR2,VR3,VR4,VR5,VR6,VR7,VR8,VR9> & data,unsigned int tid)
```

AST · строки 182–187

```
186 Вызывает For<0, thrust::tuple_size<thrust::tuple<VP0, VP1, VP2, VP3, VP4, VP5, VP6, VP7, VP8, VP9> >::value>::loadToSmem(smem, data, tid)
```

<a id="sym-703865"></a>

## cv::cuda::device::reduce_key_val_detail::loadFromSmem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 190 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::loadFromSmem(const thrust::tuple<VP0,VP1,VP2,VP3,VP4,VP5,VP6,VP7,VP8,VP9> & smem,const thrust::tuple<VR0,VR1,VR2,VR3,VR4,VR5,VR6,VR7,VR8,VR9> & data,unsigned int tid)
```

AST · строки 190–195

```
194 Вызывает For<0, thrust::tuple_size<thrust::tuple<VP0, VP1, VP2, VP3, VP4, VP5, VP6, VP7, VP8, VP9> >::value>::loadFromSmem(smem, data, tid)
```

<a id="sym-703866"></a>

## cv::cuda::device::reduce_key_val_detail::copyValsShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 201 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::copyValsShfl(V & val,unsigned int delta,int width)
```

AST · строки 201–204

```
203 Записывает в val значение shfl_down(val, delta, width)
```

<a id="sym-703867"></a>

## cv::cuda::device::reduce_key_val_detail::copyVals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 206 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::copyVals(volatile V * svals,V & val,unsigned int tid,unsigned int delta)
```

AST · строки 206–209

```
208 Записывает в svals[tid] значение val = svals[tid + delta]
```

<a id="sym-703868"></a>

## cv::cuda::device::reduce_key_val_detail::copyValsShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 211 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::copyValsShfl(const thrust::tuple<VR0,VR1,VR2,VR3,VR4,VR5,VR6,VR7,VR8,VR9> & val,unsigned int delta,int width)
```

AST · строки 211–216

```
215 Вызывает For<0, thrust::tuple_size<thrust::tuple<VR0, VR1, VR2, VR3, VR4, VR5, VR6, VR7, VR8, VR9> >::value>::copyShfl(val, delta, width)
```

<a id="sym-703869"></a>

## cv::cuda::device::reduce_key_val_detail::copyVals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 219 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::copyVals(const thrust::tuple<VP0,VP1,VP2,VP3,VP4,VP5,VP6,VP7,VP8,VP9> & svals,const thrust::tuple<VR0,VR1,VR2,VR3,VR4,VR5,VR6,VR7,VR8,VR9> & val,unsigned int tid,unsigned int delta)
```

AST · строки 219–224

```
223 Вызывает For<0, thrust::tuple_size<thrust::tuple<VP0, VP1, VP2, VP3, VP4, VP5, VP6, VP7, VP8, VP9> >::value>::copy(svals, val, tid, delta)
```

<a id="sym-703870"></a>

## cv::cuda::device::reduce_key_val_detail::mergeShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 230 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::mergeShfl(K & key,V & val,const Cmp & cmp,unsigned int delta,int width)
```

AST · строки 230–239

```
232 Объявляет — K reg = shfl_down(key, delta, width);
234 Если (cmp(reg, key))
236   Записывает в key значение reg
237   Вызывает copyValsShfl(val, delta, width)
```

<a id="sym-703871"></a>

## cv::cuda::device::reduce_key_val_detail::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 241 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::merge(volatile K * skeys,K & key,volatile V * svals,V & val,const Cmp & cmp,unsigned int tid,unsigned int delta)
```

AST · строки 241–250

```
243 Объявляет — K reg = skeys[tid + delta];
245 Если (cmp(reg, key))
247   Записывает в skeys[tid] значение key = reg
248   Вызывает copyVals(svals, val, tid, delta)
```

<a id="sym-703872"></a>

## cv::cuda::device::reduce_key_val_detail::mergeShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 254 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::mergeShfl(K & key,const thrust::tuple<VR0,VR1,VR2,VR3,VR4,VR5,VR6,VR7,VR8,VR9> & val,const Cmp & cmp,unsigned int delta,int width)
```

AST · строки 254–266

```
259 Объявляет — K reg = shfl_down(key, delta, width);
261 Если (cmp(reg, key))
263   Записывает в key значение reg
264   Вызывает copyValsShfl(val, delta, width)
```

<a id="sym-703873"></a>

## cv::cuda::device::reduce_key_val_detail::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 271 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::merge(volatile K * skeys,K & key,const thrust::tuple<VP0,VP1,VP2,VP3,VP4,VP5,VP6,VP7,VP8,VP9> & svals,const thrust::tuple<VR0,VR1,VR2,VR3,VR4,VR5,VR6,VR7,VR8,VR9> & val,const Cmp & cmp,unsigned int tid,unsigned int delta)
```

AST · строки 271–283

```
276 Объявляет — K reg = skeys[tid + delta];
278 Если (cmp(reg, key))
280   Записывает в skeys[tid] значение key = reg
281   Вызывает copyVals(svals, val, tid, delta)
```

<a id="sym-703874"></a>

## cv::cuda::device::reduce_key_val_detail::mergeShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 287 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::mergeShfl(const thrust::tuple<KR0,KR1,KR2,KR3,KR4,KR5,KR6,KR7,KR8,KR9> & key,const thrust::tuple<VR0,VR1,VR2,VR3,VR4,VR5,VR6,VR7,VR8,VR9> & val,const thrust::tuple<Cmp0,Cmp1,Cmp2,Cmp3,Cmp4,Cmp5,Cmp6,Cmp7,Cmp8,Cmp9> & cmp,unsigned int delta,int width)
```

AST · строки 287–293

```
292 Вызывает For<0, thrust::tuple_size<thrust::tuple<KR0, KR1, KR2, KR3, KR4, KR5, KR6, KR7, KR8, KR9> >::value>::mergeShfl(key, val, cmp, delta, width)
```

<a id="sym-703875"></a>

## cv::cuda::device::reduce_key_val_detail::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 299 · function

```
__device__ __forceinline__ void cv::cuda::device::reduce_key_val_detail::merge(const thrust::tuple<KP0,KP1,KP2,KP3,KP4,KP5,KP6,KP7,KP8,KP9> & skeys,const thrust::tuple<KR0,KR1,KR2,KR3,KR4,KR5,KR6,KR7,KR8,KR9> & key,const thrust::tuple<VP0,VP1,VP2,VP3,VP4,VP5,VP6,VP7,VP8,VP9> & svals,const thrust::tuple<VR0,VR1,VR2,VR3,VR4,VR5,VR6,VR7,VR8,VR9> & val,const thrust::tuple<Cmp0,Cmp1,Cmp2,Cmp3,Cmp4,Cmp5,Cmp6,Cmp7,Cmp8,Cmp9> & cmp,unsigned int tid,unsigned int delta)
```

AST · строки 299–307

```
306 Вызывает For<0, thrust::tuple_size<thrust::tuple<VP0, VP1, VP2, VP3, VP4, VP5, VP6, VP7, VP8, VP9> >::value>::merge(skeys, key, svals, val, cmp, tid, delta)
```

<a id="sym-703876"></a>

## cv::cuda::device::reduce_key_val_detail::Generic::reduce

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 315 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::Generic::reduce(KP skeys,KR key,VP svals,VR val,unsigned int tid,Cmp cmp)
```

AST · строки 315–371

```
317 Вызывает loadToSmem(skeys, key, tid)
318 Вызывает loadValsToSmem(svals, val, tid)
319 Если (N >= 32)
320   Вызывает __syncthreads()
322 Если (N >= 2048)
324   Если (tid < 1024)
325     Вызывает merge(skeys, key, svals, val, cmp, tid, 1024)
327   Вызывает __syncthreads()
329 Если (N >= 1024)
331   Если (tid < 512)
332     Вызывает merge(skeys, key, svals, val, cmp, tid, 512)
334   Вызывает __syncthreads()
336 Если (N >= 512)
338   Если (tid < 256)
339     Вызывает merge(skeys, key, svals, val, cmp, tid, 256)
341   Вызывает __syncthreads()
343 Если (N >= 256)
345   Если (tid < 128)
346     Вызывает merge(skeys, key, svals, val, cmp, tid, 128)
348   Вызывает __syncthreads()
350 Если (N >= 128)
352   Если (tid < 64)
353     Вызывает merge(skeys, key, svals, val, cmp, tid, 64)
355   Вызывает __syncthreads()
357 Если (N >= 64)
359   Если (tid < 32)
360     Вызывает merge(skeys, key, svals, val, cmp, tid, 32)
363 Если (tid < 16)
365   Вызывает merge(skeys, key, svals, val, cmp, tid, 16)
366   Вызывает merge(skeys, key, svals, val, cmp, tid, 8)
367   Вызывает merge(skeys, key, svals, val, cmp, tid, 4)
368   Вызывает merge(skeys, key, svals, val, cmp, tid, 2)
369   Вызывает merge(skeys, key, svals, val, cmp, tid, 1)
```

<a id="sym-703877"></a>

## cv::cuda::device::reduce_key_val_detail::Unroll::loopShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 377 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::Unroll::loopShfl(KR key,VR val,Cmp cmp,unsigned int N)
```

AST · строки 377–381

```
379 Вызывает mergeShfl(key, val, cmp, I, N)
380 Вызывает Unroll<I / 2, KP, KR, VP, VR, Cmp>::loopShfl(key, val, cmp, N)
```

<a id="sym-703878"></a>

## cv::cuda::device::reduce_key_val_detail::Unroll::loop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 382 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::Unroll::loop(KP skeys,KR key,VP svals,VR val,unsigned int tid,Cmp cmp)
```

AST · строки 382–386

```
384 Вызывает merge(skeys, key, svals, val, cmp, tid, I)
385 Вызывает Unroll<I / 2, KP, KR, VP, VR, Cmp>::loop(skeys, key, svals, val, tid, cmp)
```

<a id="sym-703879"></a>

## cv::cuda::device::reduce_key_val_detail::Unroll::loopShfl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 391 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::Unroll::loopShfl(KR,VR,Cmp,unsigned int)
```

AST · строки 391–393

```
392 Пустое тело функции.
```

<a id="sym-703880"></a>

## cv::cuda::device::reduce_key_val_detail::Unroll::loop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 394 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::Unroll::loop(KP,KR,VP,VR,unsigned int,Cmp)
```

AST · строки 394–396

```
395 Пустое тело функции.
```

<a id="sym-703881"></a>

## cv::cuda::device::reduce_key_val_detail::WarpOptimized::reduce

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 402 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::WarpOptimized::reduce(KP skeys,KR key,VP svals,VR val,unsigned int tid,Cmp cmp)
```

AST · строки 402–417

```
404 Ветка препроцессора — #if 0 // __CUDA_ARCH__ >= 300
405   Вызывает CV_UNUSED(skeys)
406   Вызывает CV_UNUSED(svals)
407   Вызывает CV_UNUSED(tid)
409   Вызывает Unroll<N / 2, KP, KR, VP, VR, Cmp>::loopShfl(key, val, cmp, N)
410   Ветка препроцессора — #else
411     Вызывает loadToSmem(skeys, key, tid)
412     Вызывает loadToSmem(svals, val, tid)
414     Если (tid < N / 2)
415       Вызывает Unroll<N / 2, KP, KR, VP, VR, Cmp>::loop(skeys, key, svals, val, tid, cmp)
```

<a id="sym-703882"></a>

## cv::cuda::device::reduce_key_val_detail::GenericOptimized32::reduce

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/reduce_key_val.hpp, строка 425 · function

```
__device__ void cv::cuda::device::reduce_key_val_detail::GenericOptimized32::reduce(KP skeys,KR key,VP svals,VR val,unsigned int tid,Cmp cmp)
```

AST · строки 425–467

```
427 Объявляет — const unsigned int laneId = Warp::laneId();
429 Ветка препроцессора — #if 0 // __CUDA_ARCH__ >= 300
430   Вызывает Unroll<16, KP, KR, VP, VR, Cmp>::loopShfl(key, val, cmp, warpSize)
432   Если (laneId == 0)
434     Вызывает loadToSmem(skeys, key, tid / 32)
435     Вызывает loadToSmem(svals, val, tid / 32)
437   Ветка препроцессора — #else
438     Вызывает loadToSmem(skeys, key, tid)
439     Вызывает loadToSmem(svals, val, tid)
441     Если (laneId < 16)
442       Вызывает Unroll<16, KP, KR, VP, VR, Cmp>::loop(skeys, key, svals, val, tid, cmp)
444     Вызывает __syncthreads()
446     Если (laneId == 0)
448       Вызывает loadToSmem(skeys, key, tid / 32)
449       Вызывает loadToSmem(svals, val, tid / 32)
453 Вызывает __syncthreads()
455 Вызывает loadFromSmem(skeys, key, tid)
457 Если (tid < 32)
459   Ветка препроцессора — #if 0 // __CUDA_ARCH__ >= 300
460     Вызывает loadFromSmem(svals, val, tid)
462     Вызывает Unroll<M / 2, KP, KR, VP, VR, Cmp>::loopShfl(key, val, cmp, M)
463     Ветка препроцессора — #else
464       Вызывает Unroll<M / 2, KP, KR, VP, VR, Cmp>::loop(skeys, key, svals, val, tid, cmp)
```

<a id="sym-703883"></a>

## cv::cuda::device::transform_detail::OpUnroller::unroll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 77 · function

```
__device__ __forceinline__ void cv::cuda::device::transform_detail::OpUnroller::unroll(const T & src,D & dst,const Mask & mask,UnOp & op,int x_shifted,int y)
```

AST · строки 77–81

```
79 Если (mask(y, x_shifted))
80   Записывает в dst.x значение op(src.x)
```

<a id="sym-703884"></a>

## cv::cuda::device::transform_detail::OpUnroller::unroll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 84 · function

```
__device__ __forceinline__ void cv::cuda::device::transform_detail::OpUnroller::unroll(const T1 & src1,const T2 & src2,D & dst,const Mask & mask,BinOp & op,int x_shifted,int y)
```

AST · строки 84–88

```
86 Если (mask(y, x_shifted))
87   Записывает в dst.x значение op(src1.x, src2.x)
```

<a id="sym-703885"></a>

## cv::cuda::device::transform_detail::OpUnroller::unroll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 93 · function

```
__device__ __forceinline__ void cv::cuda::device::transform_detail::OpUnroller::unroll(const T & src,D & dst,const Mask & mask,UnOp & op,int x_shifted,int y)
```

AST · строки 93–99

```
95 Если (mask(y, x_shifted))
96   Записывает в dst.x значение op(src.x)
97 Если (mask(y, x_shifted + 1))
98   Записывает в dst.y значение op(src.y)
```

<a id="sym-703886"></a>

## cv::cuda::device::transform_detail::OpUnroller::unroll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 102 · function

```
__device__ __forceinline__ void cv::cuda::device::transform_detail::OpUnroller::unroll(const T1 & src1,const T2 & src2,D & dst,const Mask & mask,BinOp & op,int x_shifted,int y)
```

AST · строки 102–108

```
104 Если (mask(y, x_shifted))
105   Записывает в dst.x значение op(src1.x, src2.x)
106 Если (mask(y, x_shifted + 1))
107   Записывает в dst.y значение op(src1.y, src2.y)
```

<a id="sym-703887"></a>

## cv::cuda::device::transform_detail::OpUnroller::unroll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 113 · function

```
__device__ __forceinline__ void cv::cuda::device::transform_detail::OpUnroller::unroll(const T & src,D & dst,const Mask & mask,const UnOp & op,int x_shifted,int y)
```

AST · строки 113–121

```
115 Если (mask(y, x_shifted))
116   Записывает в dst.x значение op(src.x)
117 Если (mask(y, x_shifted + 1))
118   Записывает в dst.y значение op(src.y)
119 Если (mask(y, x_shifted + 2))
120   Записывает в dst.z значение op(src.z)
```

<a id="sym-703888"></a>

## cv::cuda::device::transform_detail::OpUnroller::unroll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 124 · function

```
__device__ __forceinline__ void cv::cuda::device::transform_detail::OpUnroller::unroll(const T1 & src1,const T2 & src2,D & dst,const Mask & mask,const BinOp & op,int x_shifted,int y)
```

AST · строки 124–132

```
126 Если (mask(y, x_shifted))
127   Записывает в dst.x значение op(src1.x, src2.x)
128 Если (mask(y, x_shifted + 1))
129   Записывает в dst.y значение op(src1.y, src2.y)
130 Если (mask(y, x_shifted + 2))
131   Записывает в dst.z значение op(src1.z, src2.z)
```

<a id="sym-703889"></a>

## cv::cuda::device::transform_detail::OpUnroller::unroll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 137 · function

```
__device__ __forceinline__ void cv::cuda::device::transform_detail::OpUnroller::unroll(const T & src,D & dst,const Mask & mask,const UnOp & op,int x_shifted,int y)
```

AST · строки 137–147

```
139 Если (mask(y, x_shifted))
140   Записывает в dst.x значение op(src.x)
141 Если (mask(y, x_shifted + 1))
142   Записывает в dst.y значение op(src.y)
143 Если (mask(y, x_shifted + 2))
144   Записывает в dst.z значение op(src.z)
145 Если (mask(y, x_shifted + 3))
146   Записывает в dst.w значение op(src.w)
```

<a id="sym-703890"></a>

## cv::cuda::device::transform_detail::OpUnroller::unroll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 150 · function

```
__device__ __forceinline__ void cv::cuda::device::transform_detail::OpUnroller::unroll(const T1 & src1,const T2 & src2,D & dst,const Mask & mask,const BinOp & op,int x_shifted,int y)
```

AST · строки 150–160

```
152 Если (mask(y, x_shifted))
153   Записывает в dst.x значение op(src1.x, src2.x)
154 Если (mask(y, x_shifted + 1))
155   Записывает в dst.y значение op(src1.y, src2.y)
156 Если (mask(y, x_shifted + 2))
157   Записывает в dst.z значение op(src1.z, src2.z)
158 Если (mask(y, x_shifted + 3))
159   Записывает в dst.w значение op(src1.w, src2.w)
```

<a id="sym-703891"></a>

## cv::cuda::device::transform_detail::OpUnroller::unroll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 165 · function

```
__device__ __forceinline__ void cv::cuda::device::transform_detail::OpUnroller::unroll(const T & src,D & dst,const Mask & mask,const UnOp & op,int x_shifted,int y)
```

AST · строки 165–183

```
167 Если (mask(y, x_shifted))
168   Записывает в dst.a0 значение op(src.a0)
169 Если (mask(y, x_shifted + 1))
170   Записывает в dst.a1 значение op(src.a1)
171 Если (mask(y, x_shifted + 2))
172   Записывает в dst.a2 значение op(src.a2)
173 Если (mask(y, x_shifted + 3))
174   Записывает в dst.a3 значение op(src.a3)
175 Если (mask(y, x_shifted + 4))
176   Записывает в dst.a4 значение op(src.a4)
177 Если (mask(y, x_shifted + 5))
178   Записывает в dst.a5 значение op(src.a5)
179 Если (mask(y, x_shifted + 6))
180   Записывает в dst.a6 значение op(src.a6)
181 Если (mask(y, x_shifted + 7))
182   Записывает в dst.a7 значение op(src.a7)
```

<a id="sym-703892"></a>

## cv::cuda::device::transform_detail::OpUnroller::unroll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 186 · function

```
__device__ __forceinline__ void cv::cuda::device::transform_detail::OpUnroller::unroll(const T1 & src1,const T2 & src2,D & dst,const Mask & mask,const BinOp & op,int x_shifted,int y)
```

AST · строки 186–204

```
188 Если (mask(y, x_shifted))
189   Записывает в dst.a0 значение op(src1.a0, src2.a0)
190 Если (mask(y, x_shifted + 1))
191   Записывает в dst.a1 значение op(src1.a1, src2.a1)
192 Если (mask(y, x_shifted + 2))
193   Записывает в dst.a2 значение op(src1.a2, src2.a2)
194 Если (mask(y, x_shifted + 3))
195   Записывает в dst.a3 значение op(src1.a3, src2.a3)
196 Если (mask(y, x_shifted + 4))
197   Записывает в dst.a4 значение op(src1.a4, src2.a4)
198 Если (mask(y, x_shifted + 5))
199   Записывает в dst.a5 значение op(src1.a5, src2.a5)
200 Если (mask(y, x_shifted + 6))
201   Записывает в dst.a6 значение op(src1.a6, src2.a6)
202 Если (mask(y, x_shifted + 7))
203   Записывает в dst.a7 значение op(src1.a7, src2.a7)
```

<a id="sym-703893"></a>

## cv::cuda::device::transform_detail::transformSmart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 208 · function

```
__global__ void cv::cuda::device::transform_detail::transformSmart(const PtrStepSz<T> src_,PtrStep<D> dst_,const Mask mask,const UnOp op)
```

AST · строки 208–237

```
210 Операция — typedef TransformFunctorTraits<UnOp> ft;
211 Операция — typedef typename UnaryReadWriteTraits<T, D, ft::smart_shift>::read_type read_type;
212 Операция — typedef typename UnaryReadWriteTraits<T, D, ft::smart_shift>::write_type write_type;
214 Объявляет — const int x = threadIdx.x + blockIdx.x * blockDim.x;
215 Объявляет — const int y = threadIdx.y + blockIdx.y * blockDim.y;
216 Объявляет — const int x_shifted = x * ft::smart_shift;
218 Если (y < src_.rows)
220   Объявляет — const T* src = src_.ptr(y);
221   Объявляет — D* dst = dst_.ptr(y);
223   Если (x_shifted + ft::smart_shift - 1 < src_.cols)
225     Объявляет — const read_type src_n_el = ((const read_type*)src)[x];
226     Вызывает OpUnroller<ft::smart_shift>::unroll(src_n_el, ((write_type*)dst)[x], mask, op, x_shifted, y)
228   Иначе
230     Цикл — for (int real_x = x_shifted; real_x < src_.cols; ++real_x)
232       Если (mask(y, real_x))
233         Записывает в dst[real_x] значение op(src[real_x])
```

<a id="sym-703894"></a>

## cv::cuda::device::transform_detail::transformSimple

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 240 · function

```
__global__ void cv::cuda::device::transform_detail::transformSimple(const PtrStepSz<T> src,PtrStep<D> dst,const Mask mask,const UnOp op)
```

AST · строки 240–249

```
242 Объявляет — const int x = blockDim.x * blockIdx.x + threadIdx.x;
243 Объявляет — const int y = blockDim.y * blockIdx.y + threadIdx.y;
245 Если (x < src.cols && y < src.rows && mask(y, x))
247   Записывает в dst.ptr(y)[x] значение op(src.ptr(y)[x])
```

<a id="sym-703895"></a>

## cv::cuda::device::transform_detail::transformSmart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 252 · function

```
__global__ void cv::cuda::device::transform_detail::transformSmart(const PtrStepSz<T1> src1_,const PtrStep<T2> src2_,PtrStep<D> dst_,const Mask mask,const BinOp op)
```

AST · строки 252–286

```
255 Операция — typedef TransformFunctorTraits<BinOp> ft;
256 Операция — typedef typename BinaryReadWriteTraits<T1, T2, D, ft::smart_shift>::read_type1 read_type1;
257 Операция — typedef typename BinaryReadWriteTraits<T1, T2, D, ft::smart_shift>::read_type2 read_type2;
258 Операция — typedef typename BinaryReadWriteTraits<T1, T2, D, ft::smart_shift>::write_type write_type;
260 Объявляет — const int x = threadIdx.x + blockIdx.x * blockDim.x;
261 Объявляет — const int y = threadIdx.y + blockIdx.y * blockDim.y;
262 Объявляет — const int x_shifted = x * ft::smart_shift;
264 Если (y < src1_.rows)
266   Объявляет — const T1* src1 = src1_.ptr(y);
267   Объявляет — const T2* src2 = src2_.ptr(y);
268   Объявляет — D* dst = dst_.ptr(y);
270   Если (x_shifted + ft::smart_shift - 1 < src1_.cols)
272     Объявляет — const read_type1 src1_n_el = ((const read_type1*)src1)[x];
273     Объявляет — const read_type2 src2_n_el = ((const read_type2*)src2)[x];
275     Вызывает OpUnroller<ft::smart_shift>::unroll(src1_n_el, src2_n_el, ((write_type*)dst)[x], mask, op, x_shifted, y)
277   Иначе
279     Цикл — for (int real_x = x_shifted; real_x < src1_.cols; ++real_x)
281       Если (mask(y, real_x))
282         Записывает в dst[real_x] значение op(src1[real_x], src2[real_x])
```

<a id="sym-703896"></a>

## cv::cuda::device::transform_detail::transformSimple

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 289 · function

```
__global__ void cv::cuda::device::transform_detail::transformSimple(const PtrStepSz<T1> src1,const PtrStep<T2> src2,PtrStep<D> dst,const Mask mask,const BinOp op)
```

AST · строки 289–301

```
292 Объявляет — const int x = blockDim.x * blockIdx.x + threadIdx.x;
293 Объявляет — const int y = blockDim.y * blockIdx.y + threadIdx.y;
295 Если (x < src1.cols && y < src1.rows && mask(y, x))
297   Объявляет — const T1 src1_data = src1.ptr(y)[x];
298   Объявляет — const T2 src2_data = src2.ptr(y)[x];
299   Записывает в dst.ptr(y)[x] значение op(src1_data, src2_data)
```

<a id="sym-703897"></a>

## cv::cuda::device::transform_detail::TransformDispatcher::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 307 · function

```
void cv::cuda::device::transform_detail::TransformDispatcher::call(PtrStepSz<T> src,PtrStepSz<D> dst,UnOp op,Mask mask,cudaStream_t stream)
```

AST с фрагментами · строки 307–319

```
309 Операция — typedef TransformFunctorTraits<UnOp> ft;
311 Объявляет — const dim3 threads(ft::simple_block_dim_x, ft::simple_block_dim_y, 1);
312 Объявляет — const dim3 grid(divUp(src.cols, threads.x), divUp(src.rows, threads.y), 1);
314 Операция — transformSimple<T, D><<<grid, threads, 0, stream>>>(src, dst, mask, op)
315 Вызывает cudaSafeCall( cudaGetLastError() )
317 Если (stream == 0)
318   Вызывает cudaSafeCall( cudaDeviceSynchronize() )
```

<a id="sym-703898"></a>

## cv::cuda::device::transform_detail::TransformDispatcher::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 322 · function

```
void cv::cuda::device::transform_detail::TransformDispatcher::call(PtrStepSz<T1> src1,PtrStepSz<T2> src2,PtrStepSz<D> dst,BinOp op,Mask mask,cudaStream_t stream)
```

AST с фрагментами · строки 322–334

```
324 Операция — typedef TransformFunctorTraits<BinOp> ft;
326 Объявляет — const dim3 threads(ft::simple_block_dim_x, ft::simple_block_dim_y, 1);
327 Объявляет — const dim3 grid(divUp(src1.cols, threads.x), divUp(src1.rows, threads.y), 1);
329 Операция — transformSimple<T1, T2, D><<<grid, threads, 0, stream>>>(src1, src2, dst, mask, op)
330 Вызывает cudaSafeCall( cudaGetLastError() )
332 Если (stream == 0)
333   Вызывает cudaSafeCall( cudaDeviceSynchronize() )
```

<a id="sym-703899"></a>

## cv::cuda::device::transform_detail::TransformDispatcher::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 339 · function

```
void cv::cuda::device::transform_detail::TransformDispatcher::call(PtrStepSz<T> src,PtrStepSz<D> dst,UnOp op,Mask mask,cudaStream_t stream)
```

AST с фрагментами · строки 339–360

```
341 Операция — typedef TransformFunctorTraits<UnOp> ft;
343 Вызывает CV_StaticAssert(ft::smart_shift != 1, "")
345 Если (!isAligned(src.data, ft::smart_shift * sizeof(T)) || !isAligned(src.step, ft::smart_shift * sizeof(T)) || !isAligned(dst.data, ft::smart_shift * sizeof(D)) || !isAligned(dst.step, ft::smart_shift * sizeof(D)))
348   Вызывает TransformDispatcher<false>::call(src, dst, op, mask, stream)
349   Завершает вызов без значения
352 Объявляет — const dim3 threads(ft::smart_block_dim_x, ft::smart_block_dim_y, 1);
353 Объявляет — const dim3 grid(divUp(src.cols, threads.x * ft::smart_shift), divUp(src.rows, threads.y), 1);
355 Операция — transformSmart<T, D><<<grid, threads, 0, stream>>>(src, dst, mask, op)
356 Вызывает cudaSafeCall( cudaGetLastError() )
358 Если (stream == 0)
359   Вызывает cudaSafeCall( cudaDeviceSynchronize() )
```

<a id="sym-703900"></a>

## cv::cuda::device::transform_detail::TransformDispatcher::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/transform_detail.hpp, строка 363 · function

```
void cv::cuda::device::transform_detail::TransformDispatcher::call(PtrStepSz<T1> src1,PtrStepSz<T2> src2,PtrStepSz<D> dst,BinOp op,Mask mask,cudaStream_t stream)
```

AST с фрагментами · строки 363–385

```
365 Операция — typedef TransformFunctorTraits<BinOp> ft;
367 Вызывает CV_StaticAssert(ft::smart_shift != 1, "")
369 Если (!isAligned(src1.data, ft::smart_shift * sizeof(T1)) || !isAligned(src1.step, ft::smart_shift * sizeof(T1)) || !isAligned(src2.data, ft::smart_shift * sizeof(T2)) || !isAligned(src2.step, ft::smart_shift * sizeof(T2)) || !isAligned(dst.data, ft::smart_shift * sizeof(D)) || !isAligned(dst.step, ft::smart_shift * sizeof(D)))
373   Вызывает TransformDispatcher<false>::call(src1, src2, dst, op, mask, stream)
374   Завершает вызов без значения
377 Объявляет — const dim3 threads(ft::smart_block_dim_x, ft::smart_block_dim_y, 1);
378 Объявляет — const dim3 grid(divUp(src1.cols, threads.x * ft::smart_shift), divUp(src1.rows, threads.y), 1);
380 Операция — transformSmart<T1, T2, D><<<grid, threads, 0, stream>>>(src1, src2, dst, mask, op)
381 Вызывает cudaSafeCall( cudaGetLastError() )
383 Если (stream == 0)
384   Вызывает cudaSafeCall( cudaDeviceSynchronize() )
```

<a id="sym-703901"></a>

## cv::cuda::device::vec_distance_detail::UnrollVecDiffCached::calcCheck

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/vec_distance_detail.hpp, строка 57 · function

```
__device__ void cv::cuda::device::vec_distance_detail::UnrollVecDiffCached::calcCheck(const T1 * vecCached,const T2 * vecGlob,int len,Dist & dist,int ind)
```

AST · строки 57–70

```
59 Если (ind < len)
61   Объявляет — T1 val1 = *vecCached++;
63   Объявляет — T2 val2;
64   Вызывает ForceGlob<T2>::Load(vecGlob, ind, val2)
66   Вызывает dist.reduceIter(val1, val2)
68   Вызывает UnrollVecDiffCached<THREAD_DIM, N - 1>::calcCheck(vecCached, vecGlob, len, dist, ind + THREAD_DIM)
```

<a id="sym-703902"></a>

## cv::cuda::device::vec_distance_detail::UnrollVecDiffCached::calcWithoutCheck

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/vec_distance_detail.hpp, строка 73 · function

```
__device__ void cv::cuda::device::vec_distance_detail::UnrollVecDiffCached::calcWithoutCheck(const T1 * vecCached,const T2 * vecGlob,Dist & dist)
```

AST · строки 73–84

```
75 Объявляет — T1 val1 = *vecCached++;
77 Объявляет — T2 val2;
78 Вызывает ForceGlob<T2>::Load(vecGlob, 0, val2)
79 Обновляет vecGlob операцией += с THREAD_DIM
81 Вызывает dist.reduceIter(val1, val2)
83 Вызывает UnrollVecDiffCached<THREAD_DIM, N - 1>::calcWithoutCheck(vecCached, vecGlob, dist)
```

<a id="sym-703903"></a>

## cv::cuda::device::vec_distance_detail::UnrollVecDiffCached::calcCheck

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/vec_distance_detail.hpp, строка 89 · function

```
__device__ __forceinline__ void cv::cuda::device::vec_distance_detail::UnrollVecDiffCached::calcCheck(const T1 *,const T2 *,int,Dist &,int)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-703904"></a>

## cv::cuda::device::vec_distance_detail::UnrollVecDiffCached::calcWithoutCheck

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/vec_distance_detail.hpp, строка 94 · function

```
__device__ __forceinline__ void cv::cuda::device::vec_distance_detail::UnrollVecDiffCached::calcWithoutCheck(const T1 *,const T2 *,Dist &)
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-703905"></a>

## cv::cuda::device::vec_distance_detail::VecDiffCachedCalculator::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/vec_distance_detail.hpp, строка 103 · function

```
__device__ __forceinline__ void cv::cuda::device::vec_distance_detail::VecDiffCachedCalculator::calc(const T1 * vecCached,const T2 * vecGlob,int len,Dist & dist,int tid)
```

AST · строки 103–106

```
105 Вызывает UnrollVecDiffCached<THREAD_DIM, MAX_LEN / THREAD_DIM>::calcCheck(vecCached, vecGlob, len, dist, tid)
```

<a id="sym-703906"></a>

## cv::cuda::device::vec_distance_detail::VecDiffCachedCalculator::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/detail/vec_distance_detail.hpp, строка 111 · function

```
__device__ __forceinline__ void cv::cuda::device::vec_distance_detail::VecDiffCachedCalculator::calc(const T1 * vecCached,const T2 * vecGlob,int len,Dist & dist,int tid)
```

AST · строки 111–114

```
113 Вызывает UnrollVecDiffCached<THREAD_DIM, MAX_LEN / THREAD_DIM>::calcWithoutCheck(vecCached, vecGlob + tid, dist)
```

<a id="sym-703907"></a>

## cv::cuda::device::DynamicSharedMem::operator T*

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/dynamic_smem.hpp, строка 56 · function

```
__device__ __forceinline__ cv::cuda::device::DynamicSharedMem::operator T*()
```

Границы Ctags с фрагментами · строки 56–60

```
58 Объявляет — extern __shared__ int __smem[];
59 Возвращает (T*)__smem
```

<a id="sym-703908"></a>

## cv::cuda::device::DynamicSharedMem::operator const T*

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/dynamic_smem.hpp, строка 62 · function

```
__device__ __forceinline__ cv::cuda::device::DynamicSharedMem::operator const T*() const
```

Границы Ctags с фрагментами · строки 62–66

```
64 Объявляет — extern __shared__ int __smem[];
65 Возвращает (T*)__smem
```

<a id="sym-703909"></a>

## cv::cuda::device::DynamicSharedMem::operator double*

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/dynamic_smem.hpp, строка 72 · function

```
__device__ __forceinline__ cv::cuda::device::DynamicSharedMem::operator double*()
```

Границы Ctags с фрагментами · строки 72–76

```
74 Объявляет — extern __shared__ double __smem_d[];
75 Возвращает (double*)__smem_d
```

<a id="sym-703910"></a>

## cv::cuda::device::DynamicSharedMem::operator const double*

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/dynamic_smem.hpp, строка 78 · function

```
__device__ __forceinline__ cv::cuda::device::DynamicSharedMem::operator const double*() const
```

Границы Ctags с фрагментами · строки 78–82

```
80 Объявляет — extern __shared__ double __smem_d[];
81 Возвращает (double*)__smem_d
```

<a id="sym-703911"></a>

## cv::cuda::device::Emulation::syncthreadsOr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 60 · function

```
__device__ __forceinline__ int cv::cuda::device::Emulation::syncthreadsOr(int pred)
```

AST · строки 60–68

```
62 Ветка препроцессора — #if defined (__CUDA_ARCH__) && (__CUDA_ARCH__ < 200)
64   Возвращает 0
65   Ветка препроцессора — #else
66     Возвращает __syncthreads_or(pred)
```

<a id="sym-703912"></a>

## cv::cuda::device::Emulation::Ballot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 71 · function

```
__forceinline__ __device__ int cv::cuda::device::Emulation::Ballot(int predicate)
```

AST с фрагментами · строки 71–82

```
73 Ветка препроцессора — #if defined (__CUDA_ARCH__) && (__CUDA_ARCH__ >= 200)
74   Возвращает __ballot(predicate)
75   Ветка препроцессора — #else
76     Объявляет — __shared__ volatile int cta_buffer[CTA_SIZE];
78     Объявляет — int tid = threadIdx.x;
79     Записывает в cta_buffer[tid] значение predicate ? (1 << (tid & 31)) : 0
80     Возвращает warp_reduce(cta_buffer)
```

<a id="sym-703913"></a>

## cv::cuda::device::Emulation::smem::atomicInc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 89 · function

```
__device__ __forceinline__ T cv::cuda::device::Emulation::smem::atomicInc(T * address,T val)
```

AST · строки 89–105

```
91 Ветка препроцессора — #if defined (__CUDA_ARCH__) && (__CUDA_ARCH__ < 120)
92   Объявляет — T count;
93   Объявляет — unsigned int tag = threadIdx.x << ( (sizeof(unsigned int) << 3) - 5U);
94   Тело цикла — do
96     Записывает в count значение *address & TAG_MASK
97     Записывает в count значение tag | (count + 1)
98     Записывает в *address значение count
94   Условие продолжения — (*address != count)
101   Возвращает (count & TAG_MASK) - 1
102   Ветка препроцессора — #else
103     Возвращает ::atomicInc(address, val)
```

<a id="sym-703914"></a>

## cv::cuda::device::Emulation::smem::atomicAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 108 · function

```
__device__ __forceinline__ T cv::cuda::device::Emulation::smem::atomicAdd(T * address,T val)
```

AST · строки 108–124

```
110 Ветка препроцессора — #if defined (__CUDA_ARCH__) && (__CUDA_ARCH__ < 120)
111   Объявляет — T count;
112   Объявляет — unsigned int tag = threadIdx.x << ( (sizeof(unsigned int) << 3) - 5U);
113   Тело цикла — do
115     Записывает в count значение *address & TAG_MASK
116     Записывает в count значение tag | (count + val)
117     Записывает в *address значение count
113   Условие продолжения — (*address != count)
120   Возвращает (count & TAG_MASK) - val
121   Ветка препроцессора — #else
122     Возвращает ::atomicAdd(address, val)
```

<a id="sym-703915"></a>

## cv::cuda::device::Emulation::smem::atomicMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 127 · function

```
__device__ __forceinline__ T cv::cuda::device::Emulation::smem::atomicMin(T * address,T val)
```

AST · строки 127–140

```
129 Ветка препроцессора — #if defined (__CUDA_ARCH__) && (__CUDA_ARCH__ < 120)
130   Объявляет — T count = ::min(*address, val);
131   Тело цикла — do
133     Записывает в *address значение count
131   Условие продолжения — (*address > count)
136   Возвращает count
137   Ветка препроцессора — #else
138     Возвращает ::atomicMin(address, val)
```

<a id="sym-703916"></a>

## cv::cuda::device::Emulation::glob::atomicAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 145 · function

```
__device__ __forceinline__ int cv::cuda::device::Emulation::glob::atomicAdd(int * address,int val)
```

AST · строки 145–148

```
147 Возвращает ::atomicAdd(address, val)
```

<a id="sym-703917"></a>

## cv::cuda::device::Emulation::glob::atomicAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 149 · function

```
__device__ __forceinline__ unsigned int cv::cuda::device::Emulation::glob::atomicAdd(unsigned int * address,unsigned int val)
```

AST · строки 149–152

```
151 Возвращает ::atomicAdd(address, val)
```

<a id="sym-703918"></a>

## cv::cuda::device::Emulation::glob::atomicAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 153 · function

```
__device__ __forceinline__ float cv::cuda::device::Emulation::glob::atomicAdd(float * address,float val)
```

AST · строки 153–167

```
155 Ветка препроцессора — #if __CUDA_ARCH__ >= 200
156   Возвращает ::atomicAdd(address, val)
157   Ветка препроцессора — #else
158     Объявляет — int* address_as_i = (int*) address;
159     Объявляет — int old = *address_as_i, assumed;
160     Тело цикла — do
161       Записывает в assumed значение old
162       Записывает в old значение ::atomicCAS(address_as_i, assumed, __float_as_int(val + __int_as_float(assumed)))
160     Условие продолжения — (assumed != old)
165     Возвращает __int_as_float(old)
```

<a id="sym-703919"></a>

## cv::cuda::device::Emulation::glob::atomicAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 168 · function

```
__device__ __forceinline__ double cv::cuda::device::Emulation::glob::atomicAdd(double * address,double val)
```

AST · строки 168–184

```
170 Ветка препроцессора — #if __CUDA_ARCH__ >= 130
171   Объявляет — unsigned long long int* address_as_ull = (unsigned long long int*) address;
172   Объявляет — unsigned long long int old = *address_as_ull, assumed;
173   Тело цикла — do
174     Записывает в assumed значение old
175     Записывает в old значение ::atomicCAS(address_as_ull, assumed, __double_as_longlong(val + __longlong_as_double(assumed)))
173   Условие продолжения — (assumed != old)
178   Возвращает __longlong_as_double(old)
179   Ветка препроцессора — #else
180     Вызывает CV_UNUSED(address)
181     Вызывает CV_UNUSED(val)
182     Возвращает 0.0
```

<a id="sym-703920"></a>

## cv::cuda::device::Emulation::glob::atomicMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 186 · function

```
__device__ __forceinline__ int cv::cuda::device::Emulation::glob::atomicMin(int * address,int val)
```

AST · строки 186–189

```
188 Возвращает ::atomicMin(address, val)
```

<a id="sym-703921"></a>

## cv::cuda::device::Emulation::glob::atomicMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 190 · function

```
__device__ __forceinline__ float cv::cuda::device::Emulation::glob::atomicMin(float * address,float val)
```

AST · строки 190–206

```
192 Ветка препроцессора — #if __CUDA_ARCH__ >= 120
193   Объявляет — int* address_as_i = (int*) address;
194   Объявляет — int old = *address_as_i, assumed;
195   Тело цикла — do
196     Записывает в assumed значение old
197     Записывает в old значение ::atomicCAS(address_as_i, assumed, __float_as_int(::fminf(val, __int_as_float(assumed))))
195   Условие продолжения — (assumed != old)
200   Возвращает __int_as_float(old)
201   Ветка препроцессора — #else
202     Вызывает CV_UNUSED(address)
203     Вызывает CV_UNUSED(val)
204     Возвращает 0.0f
```

<a id="sym-703922"></a>

## cv::cuda::device::Emulation::glob::atomicMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 207 · function

```
__device__ __forceinline__ double cv::cuda::device::Emulation::glob::atomicMin(double * address,double val)
```

AST · строки 207–223

```
209 Ветка препроцессора — #if __CUDA_ARCH__ >= 130
210   Объявляет — unsigned long long int* address_as_ull = (unsigned long long int*) address;
211   Объявляет — unsigned long long int old = *address_as_ull, assumed;
212   Тело цикла — do
213     Записывает в assumed значение old
214     Записывает в old значение ::atomicCAS(address_as_ull, assumed, __double_as_longlong(::fmin(val, __longlong_as_double(assumed))))
212   Условие продолжения — (assumed != old)
217   Возвращает __longlong_as_double(old)
218   Ветка препроцессора — #else
219     Вызывает CV_UNUSED(address)
220     Вызывает CV_UNUSED(val)
221     Возвращает 0.0
```

<a id="sym-703923"></a>

## cv::cuda::device::Emulation::glob::atomicMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 225 · function

```
__device__ __forceinline__ int cv::cuda::device::Emulation::glob::atomicMax(int * address,int val)
```

AST · строки 225–228

```
227 Возвращает ::atomicMax(address, val)
```

<a id="sym-703924"></a>

## cv::cuda::device::Emulation::glob::atomicMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 229 · function

```
__device__ __forceinline__ float cv::cuda::device::Emulation::glob::atomicMax(float * address,float val)
```

AST · строки 229–245

```
231 Ветка препроцессора — #if __CUDA_ARCH__ >= 120
232   Объявляет — int* address_as_i = (int*) address;
233   Объявляет — int old = *address_as_i, assumed;
234   Тело цикла — do
235     Записывает в assumed значение old
236     Записывает в old значение ::atomicCAS(address_as_i, assumed, __float_as_int(::fmaxf(val, __int_as_float(assumed))))
234   Условие продолжения — (assumed != old)
239   Возвращает __int_as_float(old)
240   Ветка препроцессора — #else
241     Вызывает CV_UNUSED(address)
242     Вызывает CV_UNUSED(val)
243     Возвращает 0.0f
```

<a id="sym-703925"></a>

## cv::cuda::device::Emulation::glob::atomicMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/emulation.hpp, строка 246 · function

```
__device__ __forceinline__ double cv::cuda::device::Emulation::glob::atomicMax(double * address,double val)
```

AST · строки 246–262

```
248 Ветка препроцессора — #if __CUDA_ARCH__ >= 130
249   Объявляет — unsigned long long int* address_as_ull = (unsigned long long int*) address;
250   Объявляет — unsigned long long int old = *address_as_ull, assumed;
251   Тело цикла — do
252     Записывает в assumed значение old
253     Записывает в old значение ::atomicCAS(address_as_ull, assumed, __double_as_longlong(::fmax(val, __longlong_as_double(assumed))))
251   Условие продолжения — (assumed != old)
256   Возвращает __longlong_as_double(old)
257   Ветка препроцессора — #else
258     Вызывает CV_UNUSED(address)
259     Вызывает CV_UNUSED(val)
260     Возвращает 0.0
```

<a id="sym-703926"></a>

## cv::cuda::device::PointFilter::PointFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 65 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::PointFilter::PointFilter(const Ptr2D & src_,float fx=0.f,float fy=0.f)
```

AST · строки 65–70

```
66 Инициализирует — : src(src_)
68 Вызывает CV_UNUSED(fx)
69 Вызывает CV_UNUSED(fy)
```

<a id="sym-703927"></a>

## cv::cuda::device::PointFilter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 72 · function

```
__device__ __forceinline__ elem_type cv::cuda::device::PointFilter::operator ()(float y,float x) const
```

Границы Ctags · строки 72–75

```
74 Возвращает src(__float2int_rz(y), __float2int_rz(x))
```

<a id="sym-703928"></a>

## cv::cuda::device::LinearFilter::LinearFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 85 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::LinearFilter::LinearFilter(const Ptr2D & src_,float fx=0.f,float fy=0.f)
```

AST · строки 85–90

```
86 Инициализирует — : src(src_)
88 Вызывает CV_UNUSED(fx)
89 Вызывает CV_UNUSED(fy)
```

<a id="sym-703929"></a>

## cv::cuda::device::LinearFilter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 91 · function

```
__device__ __forceinline__ elem_type cv::cuda::device::LinearFilter::operator ()(float y,float x) const
```

Границы Ctags · строки 91–121

```
93 Операция — typedef typename TypeVec<float, VecTraits<elem_type>::cn>::vec_type work_type;
95 Объявляет — work_type out = VecTraits<work_type>::all(0);
97 Объявляет — const int x1 = __float2int_rd(x);
98 Объявляет — const int y1 = __float2int_rd(y);
99 Если (x1 <= NPP_MIN_32S || x1 >= NPP_MAX_32S || y1 <= NPP_MIN_32S || y1 >= NPP_MAX_32S)
101   Объявляет — elem_type src_reg = src(y1, x1);
102   Записывает в out значение out + src_reg * 1.0f
103   Возвращает saturate_cast<elem_type>(out)
105 Объявляет — const int x2 = x1 + 1;
106 Объявляет — const int y2 = y1 + 1;
108 Объявляет — elem_type src_reg = src(y1, x1);
109 Записывает в out значение out + src_reg * ((x2 - x) * (y2 - y))
111 Записывает в src_reg значение src(y1, x2)
112 Записывает в out значение out + src_reg * ((x - x1) * (y2 - y))
114 Записывает в src_reg значение src(y2, x1)
115 Записывает в out значение out + src_reg * ((x2 - x) * (y - y1))
117 Записывает в src_reg значение src(y2, x2)
118 Записывает в out значение out + src_reg * ((x - x1) * (y - y1))
120 Возвращает saturate_cast<elem_type>(out)
```

<a id="sym-703930"></a>

## cv::cuda::device::CubicFilter::CubicFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 132 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::CubicFilter::CubicFilter(const Ptr2D & src_,float fx=0.f,float fy=0.f)
```

AST · строки 132–137

```
133 Инициализирует — : src(src_)
135 Вызывает CV_UNUSED(fx)
136 Вызывает CV_UNUSED(fy)
```

<a id="sym-703931"></a>

## cv::cuda::device::CubicFilter::bicubicCoeff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 139 · function

```
__device__ __forceinline__ float cv::cuda::device::CubicFilter::bicubicCoeff(float x_)
```

AST · строки 139–154

```
141 Объявляет — float x = fabsf(x_);
142 Если (x <= 1.0f)
144   Возвращает x * x * (1.5f * x - 2.5f) + 1.0f
146 Иначе
146   Если (x < 2.0f)
148     Возвращает x * (x * (-0.5f * x + 2.5f) - 4.0f) + 2.0f
150   Иначе
152     Возвращает 0.0f
```

<a id="sym-703932"></a>

## cv::cuda::device::CubicFilter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 156 · function

```
__device__ elem_type cv::cuda::device::CubicFilter::operator ()(float y,float x) const
```

Границы Ctags · строки 156–180

```
158 Объявляет — const float xmin = ::ceilf(x - 2.0f);
159 Объявляет — const float xmax = ::floorf(x + 2.0f);
161 Объявляет — const float ymin = ::ceilf(y - 2.0f);
162 Объявляет — const float ymax = ::floorf(y + 2.0f);
164 Объявляет — work_type sum = VecTraits<work_type>::all(0);
165 Объявляет — float wsum = 0.0f;
167 Цикл — for (float cy = ymin; cy <= ymax; cy += 1.0f)
169   Цикл — for (float cx = xmin; cx <= xmax; cx += 1.0f)
171     Объявляет — const float w = bicubicCoeff(x - cx) * bicubicCoeff(y - cy);
172     Записывает в sum значение sum + w * src(__float2int_rd(cy), __float2int_rd(cx))
173     Обновляет wsum операцией += с w
177 Объявляет — work_type res = (!wsum)? VecTraits<work_type>::all(0) : sum / wsum;
179 Возвращает saturate_cast<elem_type>(res)
```

<a id="sym-703933"></a>

## cv::cuda::device::IntegerAreaFilter::IntegerAreaFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 190 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::IntegerAreaFilter::IntegerAreaFilter(const Ptr2D & src_,float scale_x_,float scale_y_)
```

AST · строки 190–191

```
191 Инициализирует — : src(src_), scale_x(scale_x_), scale_y(scale_y_), scale(1.f / (scale_x * scale_y))
191 Пустое тело функции.
```

<a id="sym-703934"></a>

## cv::cuda::device::IntegerAreaFilter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 193 · function

```
__device__ __forceinline__ elem_type cv::cuda::device::IntegerAreaFilter::operator ()(float y,float x) const
```

Границы Ctags · строки 193–217

```
195 Объявляет — float fsx1 = x * scale_x;
196 Объявляет — float fsx2 = fsx1 + scale_x;
198 Объявляет — int sx1 = __float2int_ru(fsx1);
199 Объявляет — int sx2 = __float2int_rd(fsx2);
201 Объявляет — float fsy1 = y * scale_y;
202 Объявляет — float fsy2 = fsy1 + scale_y;
204 Объявляет — int sy1 = __float2int_ru(fsy1);
205 Объявляет — int sy2 = __float2int_rd(fsy2);
207 Операция — typedef typename TypeVec<float, VecTraits<elem_type>::cn>::vec_type work_type;
208 Объявляет — work_type out = VecTraits<work_type>::all(0.f);
210 Цикл — for(int dy = sy1; dy < sy2; ++dy)
211   Цикл — for(int dx = sx1; dx < sx2; ++dx)
213     Записывает в out значение out + src(dy, dx) * scale
216 Возвращает saturate_cast<elem_type>(out)
```

<a id="sym-703935"></a>

## cv::cuda::device::AreaFilter::AreaFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 228 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::AreaFilter::AreaFilter(const Ptr2D & src_,float scale_x_,float scale_y_)
```

AST · строки 228–229

```
229 Инициализирует — : src(src_), scale_x(scale_x_), scale_y(scale_y_)
229 Пустое тело функции.
```

<a id="sym-703936"></a>

## cv::cuda::device::AreaFilter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/filters.hpp, строка 231 · function

```
__device__ __forceinline__ elem_type cv::cuda::device::AreaFilter::operator ()(float y,float x) const
```

Границы Ctags · строки 231–283

```
233 Объявляет — float fsx1 = x * scale_x;
234 Объявляет — float fsx2 = fsx1 + scale_x;
236 Объявляет — int sx1 = __float2int_ru(fsx1);
237 Объявляет — int sx2 = __float2int_rd(fsx2);
239 Объявляет — float fsy1 = y * scale_y;
240 Объявляет — float fsy2 = fsy1 + scale_y;
242 Объявляет — int sy1 = __float2int_ru(fsy1);
243 Объявляет — int sy2 = __float2int_rd(fsy2);
245 Объявляет — float scale = 1.f / (fminf(scale_x, src.width - fsx1) * fminf(scale_y, src.height - fsy1));
247 Операция — typedef typename TypeVec<float, VecTraits<elem_type>::cn>::vec_type work_type;
248 Объявляет — work_type out = VecTraits<work_type>::all(0.f);
250 Цикл — for (int dy = sy1; dy < sy2; ++dy)
252   Цикл — for (int dx = sx1; dx < sx2; ++dx)
253     Записывает в out значение out + src(dy, dx) * scale
255   Если (sx1 > fsx1)
256     Записывает в out значение out + src(dy, (sx1 -1) ) * ((sx1 - fsx1) * scale)
258   Если (sx2 < fsx2)
259     Записывает в out значение out + src(dy, sx2) * ((fsx2 -sx2) * scale)
262 Если (sy1 > fsy1)
263   Цикл — for (int dx = sx1; dx < sx2; ++dx)
264     Записывает в out значение out + src( (sy1 - 1) , dx) * ((sy1 -fsy1) * scale)
266 Если (sy2 < fsy2)
267   Цикл — for (int dx = sx1; dx < sx2; ++dx)
268     Записывает в out значение out + src(sy2, dx) * ((fsy2 -sy2) * scale)
270 Если ((sy1 > fsy1) && (sx1 > fsx1))
271   Записывает в out значение out + src( (sy1 - 1) , (sx1 - 1)) * ((sy1 -fsy1) * (sx1 -fsx1) * scale)
273 Если ((sy1 > fsy1) && (sx2 < fsx2))
274   Записывает в out значение out + src( (sy1 - 1) , sx2) * ((sy1 -fsy1) * (fsx2 -sx2) * scale)
276 Если ((sy2 < fsy2) && (sx2 < fsx2))
277   Записывает в out значение out + src(sy2, sx2) * ((fsy2 -sy2) * (fsx2 -sx2) * scale)
279 Если ((sy2 < fsy2) && (sx1 > fsx1))
280   Записывает в out значение out + src(sy2, (sx1 - 1)) * ((fsy2 -sy2) * (sx1 -fsx1) * scale)
282 Возвращает saturate_cast<elem_type>(out)
```

<a id="sym-703937"></a>

## cv::cuda::device::printFuncAttrib

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/funcattrib.hpp, строка 57 · function

```
void cv::cuda::device::printFuncAttrib(Func & func)
```

AST · строки 57–74

```
60 Объявляет — cudaFuncAttributes attrs;
61 Вызывает cudaFuncGetAttributes(&attrs, func)
63 Вызывает printf("=== Function stats ===\n")
64 Вызывает printf("Name: \n")
65 Вызывает printf("sharedSizeBytes    = %d\n", attrs.sharedSizeBytes)
66 Вызывает printf("constSizeBytes     = %d\n", attrs.constSizeBytes)
67 Вызывает printf("localSizeBytes     = %d\n", attrs.localSizeBytes)
68 Вызывает printf("maxThreadsPerBlock = %d\n", attrs.maxThreadsPerBlock)
69 Вызывает printf("numRegs            = %d\n", attrs.numRegs)
70 Вызывает printf("ptxVersion         = %d\n", attrs.ptxVersion)
71 Вызывает printf("binaryVersion      = %d\n", attrs.binaryVersion)
72 Вызывает printf("\n")
73 Вызывает fflush(stdout)
```

<a id="sym-703938"></a>

## cv::cuda::device::plus::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 75 · function

```
__device__ __forceinline__ T cv::cuda::device::plus::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Границы Ctags · строки 75–79

```
78 Возвращает a + b
```

<a id="sym-703939"></a>

## cv::cuda::device::plus::plus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 80 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::plus::plus()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-703940"></a>

## cv::cuda::device::plus::plus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 81 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::plus::plus(const plus &)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-703941"></a>

## cv::cuda::device::minus::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 86 · function

```
__device__ __forceinline__ T cv::cuda::device::minus::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Границы Ctags · строки 86–90

```
89 Возвращает a - b
```

<a id="sym-703942"></a>

## cv::cuda::device::minus::minus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 91 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::minus::minus()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-703943"></a>

## cv::cuda::device::minus::minus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 92 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::minus::minus(const minus &)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-703944"></a>

## cv::cuda::device::multiplies::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 97 · function

```
__device__ __forceinline__ T cv::cuda::device::multiplies::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Границы Ctags · строки 97–101

```
100 Возвращает a * b
```

<a id="sym-703945"></a>

## cv::cuda::device::multiplies::multiplies

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 102 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::multiplies::multiplies()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-703946"></a>

## cv::cuda::device::multiplies::multiplies

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 103 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::multiplies::multiplies(const multiplies &)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-703947"></a>

## cv::cuda::device::divides::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 108 · function

```
__device__ __forceinline__ T cv::cuda::device::divides::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Границы Ctags · строки 108–112

```
111 Возвращает a / b
```

<a id="sym-703948"></a>

## cv::cuda::device::divides::divides

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 113 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::divides::divides()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-703949"></a>

## cv::cuda::device::divides::divides

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 114 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::divides::divides(const divides &)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-703950"></a>

## cv::cuda::device::modulus::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 119 · function

```
__device__ __forceinline__ T cv::cuda::device::modulus::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Границы Ctags · строки 119–123

```
122 Возвращает a % b
```

<a id="sym-703951"></a>

## cv::cuda::device::modulus::modulus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 124 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::modulus::modulus()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-703952"></a>

## cv::cuda::device::modulus::modulus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 125 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::modulus::modulus(const modulus &)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-703953"></a>

## cv::cuda::device::negate::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 130 · function

```
__device__ __forceinline__ T cv::cuda::device::negate::operator ()(typename TypeTraits<T>::ParameterType a) const
```

Границы Ctags · строки 130–133

```
132 Возвращает -a
```

<a id="sym-703954"></a>

## cv::cuda::device::negate::negate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 134 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::negate::negate()
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-703955"></a>

## cv::cuda::device::negate::negate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 135 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::negate::negate(const negate &)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-703956"></a>

## cv::cuda::device::equal_to::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 141 · function

```
__device__ __forceinline__ bool cv::cuda::device::equal_to::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Результат определяет оператор == для левого операнда a и правого операнда b.

Границы Ctags · строки 141–145

```
144 Возвращает a == b
```

<a id="sym-703957"></a>

## cv::cuda::device::equal_to::equal_to

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 146 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::equal_to::equal_to()
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-703958"></a>

## cv::cuda::device::equal_to::equal_to

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 147 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::equal_to::equal_to(const equal_to &)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-703959"></a>

## cv::cuda::device::not_equal_to::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 152 · function

```
__device__ __forceinline__ bool cv::cuda::device::not_equal_to::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Результат определяет оператор != для левого операнда a и правого операнда b.

Границы Ctags · строки 152–156

```
155 Возвращает a != b
```

<a id="sym-703960"></a>

## cv::cuda::device::not_equal_to::not_equal_to

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 157 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::not_equal_to::not_equal_to()
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-703961"></a>

## cv::cuda::device::not_equal_to::not_equal_to

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 158 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::not_equal_to::not_equal_to(const not_equal_to &)
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-703962"></a>

## cv::cuda::device::greater::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 163 · function

```
__device__ __forceinline__ bool cv::cuda::device::greater::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Результат определяет оператор > для левого операнда a и правого операнда b.

Границы Ctags · строки 163–167

```
166 Возвращает a > b
```

<a id="sym-703963"></a>

## cv::cuda::device::greater::greater

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 168 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::greater::greater()
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-703964"></a>

## cv::cuda::device::greater::greater

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 169 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::greater::greater(const greater &)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-703965"></a>

## cv::cuda::device::less::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 174 · function

```
__device__ __forceinline__ bool cv::cuda::device::less::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Результат определяет оператор < для левого операнда a и правого операнда b.

Границы Ctags · строки 174–178

```
177 Возвращает a < b
```

<a id="sym-703966"></a>

## cv::cuda::device::less::less

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 179 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::less::less()
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-703967"></a>

## cv::cuda::device::less::less

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 180 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::less::less(const less &)
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-703968"></a>

## cv::cuda::device::greater_equal::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 185 · function

```
__device__ __forceinline__ bool cv::cuda::device::greater_equal::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

Границы Ctags · строки 185–189

```
188 Возвращает a >= b
```

<a id="sym-703969"></a>

## cv::cuda::device::greater_equal::greater_equal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 190 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::greater_equal::greater_equal()
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-703970"></a>

## cv::cuda::device::greater_equal::greater_equal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 191 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::greater_equal::greater_equal(const greater_equal &)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-703971"></a>

## cv::cuda::device::less_equal::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 196 · function

```
__device__ __forceinline__ bool cv::cuda::device::less_equal::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

Границы Ctags · строки 196–200

```
199 Возвращает a <= b
```

<a id="sym-703972"></a>

## cv::cuda::device::less_equal::less_equal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 201 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::less_equal::less_equal()
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-703973"></a>

## cv::cuda::device::less_equal::less_equal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 202 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::less_equal::less_equal(const less_equal &)
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-703974"></a>

## cv::cuda::device::logical_and::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 208 · function

```
__device__ __forceinline__ bool cv::cuda::device::logical_and::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Границы Ctags · строки 208–212

```
211 Возвращает a && b
```

<a id="sym-703975"></a>

## cv::cuda::device::logical_and::logical_and

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 213 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::logical_and::logical_and()
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-703976"></a>

## cv::cuda::device::logical_and::logical_and

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 214 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::logical_and::logical_and(const logical_and &)
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-703977"></a>

## cv::cuda::device::logical_or::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 219 · function

```
__device__ __forceinline__ bool cv::cuda::device::logical_or::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Границы Ctags · строки 219–223

```
222 Возвращает a || b
```

<a id="sym-703978"></a>

## cv::cuda::device::logical_or::logical_or

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 224 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::logical_or::logical_or()
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-703979"></a>

## cv::cuda::device::logical_or::logical_or

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 225 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::logical_or::logical_or(const logical_or &)
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-703980"></a>

## cv::cuda::device::logical_not::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 230 · function

```
__device__ __forceinline__ bool cv::cuda::device::logical_not::operator ()(typename TypeTraits<T>::ParameterType a) const
```

Возвращает результат применения оператора ! к a.

Границы Ctags · строки 230–233

```
232 Возвращает !a
```

<a id="sym-703981"></a>

## cv::cuda::device::logical_not::logical_not

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 234 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::logical_not::logical_not()
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-703982"></a>

## cv::cuda::device::logical_not::logical_not

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 235 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::logical_not::logical_not(const logical_not &)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-703983"></a>

## cv::cuda::device::bit_and::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 241 · function

```
__device__ __forceinline__ T cv::cuda::device::bit_and::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Границы Ctags · строки 241–245

```
244 Возвращает a & b
```

<a id="sym-703984"></a>

## cv::cuda::device::bit_and::bit_and

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 246 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::bit_and::bit_and()
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-703985"></a>

## cv::cuda::device::bit_and::bit_and

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 247 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::bit_and::bit_and(const bit_and &)
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-703986"></a>

## cv::cuda::device::bit_or::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 252 · function

```
__device__ __forceinline__ T cv::cuda::device::bit_or::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Границы Ctags · строки 252–256

```
255 Возвращает a | b
```

<a id="sym-703987"></a>

## cv::cuda::device::bit_or::bit_or

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 257 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::bit_or::bit_or()
```

AST · строки 257–257

```
257 Пустое тело функции.
```

<a id="sym-703988"></a>

## cv::cuda::device::bit_or::bit_or

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 258 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::bit_or::bit_or(const bit_or &)
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-703989"></a>

## cv::cuda::device::bit_xor::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 263 · function

```
__device__ __forceinline__ T cv::cuda::device::bit_xor::operator ()(typename TypeTraits<T>::ParameterType a,typename TypeTraits<T>::ParameterType b) const
```

Границы Ctags · строки 263–267

```
266 Возвращает a ^ b
```

<a id="sym-703990"></a>

## cv::cuda::device::bit_xor::bit_xor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 268 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::bit_xor::bit_xor()
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-703991"></a>

## cv::cuda::device::bit_xor::bit_xor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 269 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::bit_xor::bit_xor(const bit_xor &)
```

AST · строки 269–269

```
269 Пустое тело функции.
```

<a id="sym-703992"></a>

## cv::cuda::device::bit_not::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 274 · function

```
__device__ __forceinline__ T cv::cuda::device::bit_not::operator ()(typename TypeTraits<T>::ParameterType v) const
```

Границы Ctags · строки 274–277

```
276 Возвращает ~v
```

<a id="sym-703993"></a>

## cv::cuda::device::bit_not::bit_not

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 278 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::bit_not::bit_not()
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-703994"></a>

## cv::cuda::device::bit_not::bit_not

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 279 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::bit_not::bit_not(const bit_not &)
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-703995"></a>

## cv::cuda::device::identity::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 285 · function

```
__device__ __forceinline__ typename TypeTraits<T>::ParameterType cv::cuda::device::identity::operator ()(typename TypeTraits<T>::ParameterType x) const
```

Границы Ctags · строки 285–288

```
287 Возвращает x
```

<a id="sym-703996"></a>

## cv::cuda::device::identity::identity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 289 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::identity::identity()
```

AST · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-703997"></a>

## cv::cuda::device::identity::identity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 290 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::identity::identity(const identity &)
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-703998"></a>

## cv::cuda::device::project1st::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 295 · function

```
__device__ __forceinline__ typename TypeTraits<T1>::ParameterType cv::cuda::device::project1st::operator ()(typename TypeTraits<T1>::ParameterType lhs,typename TypeTraits<T2>::ParameterType rhs) const
```

Границы Ctags · строки 295–298

```
297 Возвращает lhs
```

<a id="sym-703999"></a>

## cv::cuda::device::project1st::project1st

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 299 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::project1st::project1st()
```

AST · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-704000"></a>

## cv::cuda::device::project1st::project1st

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/cuda/functional.hpp, строка 300 · function

```
__host__ __device__ __forceinline__ cv::cuda::device::project1st::project1st(const project1st &)
```

AST · строки 300–300

```
300 Пустое тело функции.
```

