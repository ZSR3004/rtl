# RTL Operational Semantics

The following are the operational semantics for RTL. These are evaluation dynamics that judge expressions to have 
particular values.

```math
  \frac{}{E;\mu \mid \text{Triv} \Downarrow E;\mu \mid \text{Triv}} \\
```

```math
  \frac{}{E;\mu \mid \text{Num}(n) \Downarrow E;\mu \mid \text{Num}(n)} \\
```

```math
  \frac
  {E;\mu \mid e_1 \Downarrow \text{Num}(n) \qquad E;\mu \mid e_1 \Downarrow \text{Num}(m) \qquad n+m = k }
  {E;\mu \mid \text{Plus}(e_1,e_2) \Downarrow E;\mu \mid \text{Num}(k)} \\

```

```math
  \frac{}{E;\mu \mid \text{Loc}(a) \Downarrow E;\mu \mid \text{Loc}(a)} \\
```

```math
  \frac
  {E;\mu \mid e_1 \Downarrow v_1 \qquad E;\mu \mid e_2 \Downarrow v_2}
  {E;\mu \mid \text{Sequence}(e_1,e_2) \Downarrow E;\mu \mid \text{Triv}} \\
```

```math
  \frac
  {E;\mu \mid e_1 \Downarrow \text{Loc}(a) \qquad E;\mu \mid e_2 \Downarrow v_2}
  {E;\mu \mid \text{Set}(e_1,e_2) \Downarrow E;\mu \mid \text{Triv}} \\
```

```math
  \frac
  {E;\mu \mid e \Downarrow v \qquad \text{allocate}(\mu) = a }
  {E;\mu \mid \text{New}(e) \Downarrow E;\mu \mid \text{Loc}(a)} \\
```

```math
  \frac
  {E;\mu \mid e \Downarrow \text{Num}(0)}
  {E;\mu \mid \text{If}(e,e_1,e_2) \Downarrow E;\mu \mid e_1 } \\
```

```math
  \frac
  {E;\mu \mid e \Downarrow \text{Num}(k) \qquad k \neq 0}
  {E;\mu \mid \text{If}(e,e_1,e_2) \Downarrow E;\mu \mid e_2 } \\
```

```math
  \frac
  {E;\mu \mid \text{If}(e,\text{While}(e,e_1),\text{Triv}) \Downarrow v}
  {E;\mu \mid \text{While}(e,e_1) \Downarrow E;\mu \mid v } \\
```

```math
  \frac
  {E;\mu \mid e_1 \Downarrow v_1 \qquad \text{allocate}(\mu) = a \qquad E,(x,a);\mu,(a,v_1) \mid e_1 \Downarrow v_2}
  {E;\mu \mid \text{Let}(e_1,x.e_2) \Downarrow E;\mu \mid v_2} \\
```

```math
  \frac
  {\text{FuncDecl}(f,[x_1,...,x_n].b) \in D \qquad E;\mu \mid e_i \Downarrow v_i \qquad \text{allocate}(\mu,v_i) = a_i \qquad E,(x_i,a_i);\mu,(a_i,v_i) \mid b \Downarrow E,(x_i,a_i));\mu,(a_i,v_i) \mid v}
  {E;\mu \mid \text{Call}(f, [e_1,...,e_n]) \Downarrow E;\mu' \mid v} \\
```

```math
  \frac
  {\text{StructDecl}(s,[(fn_1,f_1),...,(fn_n,f_n)]) \in D \qquad \qquad fn_i = n_i \qquad E;\mu \mid e_i \Downarrow v_i}
  {E;\mu \mid \text{Struct}(s, [(n_1,e_1),...,(n_n,e_n)]) \Downarrow E;\mu \mid \text{Struct}(S,[(n_1,v_1),...,(n_n,v_n)])} \\
```

```math
  \frac
  {E;\mu \mid e \Downarrow \text{Struct}(S,[(fn_1,v_1),...,(fn_n,v_n)]) \qquad i \in [1,n]}
  {E;\mu \mid \text{ProjectField}(e,fn_i) \Downarrow E;\mu \mid v_i}
```

```math
  \frac
  {}
  {E;\mu \mid \text{Closure}([x_1,...,x_n].b) \Downarrow E;\mu \mid \text{Closure}([x_1,...,x_n].b, E, \mu)}
```

```math
  \frac
  {E;\mu \mid e \Downarrow \text{Closure}([x_1,...,x_n].b, E', \mu_0) \qquad E;\mu \mid e_i \Downarrow v_i \qquad \text{allocate}(\mu_{i-1},v_{i-1}) = (\mu_i,a_i) \qquad E',(x_i,a_i);\mu_0,(a_i,v_i) \mid b \Downarrow v}
  {E;\mu \mid \text{Apply}([e_1,...,e_n], e) \Downarrow E;\mu' \mid v}
```
