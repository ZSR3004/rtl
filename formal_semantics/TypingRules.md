# RTL Typing Rules

The following are typing rules for the programming language.

```math

  \frac
  {\Gamma \vdash x_i : \tau_i \qquad \Gamma,(x_i,\tau_i) \vdash b : \tau}
  {\Gamma \vdash \text{Closure}([x_1,...,x_n].b) : [(x_i,\tau_i)] \to \tau}
```

```math
  \frac
  {\Gamma \vdash e : [(\tau,...,\tau_n)] \to \tau \qquad \Gamma \vdash e_i : \tau_i }
  {\Gamma \vdash \text{Apply}([e_1,...,e_n], e) : \tau}

```
