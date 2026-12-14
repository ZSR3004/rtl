# RTL General Language Specification

We define a simple language comprised of only statements. The expressions are as follow.

```math
\begin{align*}
e ::= {} &\;\: \text{Var}(n) \\
         &|\; \text{Triv} \\
         &|\; \text{Num}(k) \\
         &|\; \text{Plus}(e_1,e_2) \\
         &|\; \text{Loc}(k) \\
         &|\; \text{Sequence}(e_1,e_2) \\
         &|\; \text{Set}(e_1,e_2) \\
         &|\; \text{Get}(e) \\
         &|\; \text{New}(e) \\
         &|\; \text{If}(e,e_1,e_2) \\
         &|\; \text{While}(e,e_1) \\
         &|\; \text{Let}(e_1,x.e_2) \\
         &|\; \text{Call}(n,[e_1,\ldots,e_n]) \\
         &|\; \text{Struct}(s,[(n_1,e_1),\ldots,(n_n,e_n)]) \\
         &|\; \text{ProjectField}(e,n) \\
         &|\; \text{Closure}([n_1,\ldots,n_n].b) \\
         &|\; \text{Apply}([e_1,\ldots,e_n],e)
\end{align*}
```

Each of these statements may be evaluated (or judged) to be a particular value. The values are as follow.

```math
\begin{align*}
v ::= {} &\;\: \text{Unit} \\
         &|\; \text{Num}(K) \\
         &|\; \text{Loc}(a) \\
         &|\; \text{Struct}(s,[(m_1,v_1),\ldots,(m_n,v_n)]) \\
         &|\; \text{Closure}([x_1,\ldots,x_n].b,E,\mu)
\end{align*}
```

We also introduce an environment, denoted by $E$, and a memory, denoted by $\mu$. 
The environment is a mapping from variable names to variable addresses, and the memory represents the runtime storage
of the program, a mapping between memory addresses and values.

Finally, we introduce a type system to validate programs before runtime.

```math
\begin{align*}
\tau ::= {} &\;\: \text{Unit} \\
            &|\; \text{Int} \\
            &|\; \text{Pointer}(\tau) \\
            &|\; \text{StructTyp}(s) \\
            &|\; \tau_1 \rightarrow \tau_2
\end{align*}
```

You can find the [Operation Semantics here](OperationalSemantics.md) and the [Typing Rules here](TypingRules.md).
