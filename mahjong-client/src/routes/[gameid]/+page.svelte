<script lang="ts">

import Sortable from 'sortablejs';
    import { onMount } from 'svelte';

    let {data} = $props(); 

    const socket = new WebSocket(`ws://localhost:3000/ws?room_id=${data.gameid}`);


    let example = $state<any>(null);

    let things = $state([
        "thing1",
        "thing2",
        "thing3",
        "thing4",
        "thing5",
        "thing6",
        "thing7",
    ])


    onMount(async () => {
        Sortable.create(example, {
            group: {
                name: 'example',
                put: true,

            },
            animation: 20,
            ghostClass: 'opacity-0'

        })

    }) 

</script>



<div class="bg-green-200 flex min-h-screen flex-col overflow-hidden ">


    <pre>
    game id = {data.gameid}
    </pre>


    <div class="flex-1"></div>

    <ul bind:this={example} class="flex-0 flex-row flex">
        {#each things as thing}
        <li class="hover:-translate-y-1 hover:bg-yellow-50 border-2">{thing}</li>
        {/each}
    </ul>

</div>









